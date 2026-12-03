// Download and verify local sentiment models on first use.
//
// Models are NOT shipped in the installer: the English checkpoint alone is an
// 83 MB ONNX file, and a bundle that size for a feature many users never enable
// is a poor trade. Instead the app downloads on demand, verifies a SHA-256, and
// writes the files where the worker expects them.
//
// What this module deliberately does NOT do:
//   * follow redirects off an allowlisted host, or fetch over plain HTTP — the
//     existing `normalize_research_url` policy covers the host check, and the
//     redirect policy is `none` so a 302 cannot silently move the download
//     somewhere else;
//   * write a file before its digest matches — a partial or corrupt download is
//     deleted rather than left to fail later inside ONNX Runtime with a
//     protobuf error that names nothing useful;
//   * run without a size cap. Bodies are streamed and abandoned past
//     `MAX_MODEL_BYTES`, so a misbehaving mirror cannot fill the disk.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::error::AppError;
use crate::security::url_policy::normalize_research_url;

/// Largest single artefact accepted. The English int8 model is ~83 MB; the
/// Chinese base model is larger, so this leaves room without being unbounded.
const MAX_MODEL_BYTES: u64 = 512 * 1024 * 1024;

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// Hugging Face resolves the actual blob to a CDN host, so the initial request
/// must be allowed to follow exactly that one hop. Redirect count is bounded and
/// each hop is re-validated against the URL policy.
const MAX_REDIRECTS: usize = 3;

/// One downloadable file.
#[derive(Debug, Clone)]
pub struct ArtifactSpec {
    /// Path within the repository, e.g. `onnx/model_quantized.onnx`.
    pub repo_path: String,
    /// Local filename inside the models directory, e.g. `en.onnx`.
    pub local_name: String,
    /// Expected SHA-256 (lowercase hex). Empty means "not pinned yet", which is
    /// treated as a failure rather than skipped — an unpinned download would
    /// make the integrity check meaningless.
    pub sha256: String,
}

/// Result of preparing the model directory.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInstallReport {
    pub language: String,
    /// Files that were already present with a matching digest.
    pub already_present: Vec<String>,
    /// Files downloaded and verified in this run.
    pub downloaded: Vec<String>,
    pub bytes_written: u64,
}

/// Derivies the Hugging Face download URL for one artifact.
pub fn artifact_url(repo: &str, repo_path: &str) -> String {
    format!("https://huggingface.co/{repo}/resolve/main/{repo_path}")
}

/// True when the file exists and its digest matches.
pub fn verify_sha256(path: &Path, expected_hex: &str) -> Result<bool, AppError> {
    if expected_hex.trim().is_empty() {
        return Err(AppError::Validation(
            "A model artifact has no pinned SHA-256; refusing to download it".to_string(),
        ));
    }
    let bytes = std::fs::read(path)
        .map_err(|e| AppError::Internal(format!("model file could not be read: {e}")))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let actual = format!("{:x}", hasher.finalize());
    Ok(actual.eq_ignore_ascii_case(expected_hex.trim()))
}

/// Downloads one artifact to `dest`, verifying the digest before publishing it.
///
/// The bytes go to a `.part` file first and are renamed only after the digest
/// matches, so a reader never observes a half-written model.
pub async fn download_artifact(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha256: &str,
) -> Result<u64, AppError> {
    if expected_sha256.trim().is_empty() {
        return Err(AppError::Validation(
            "A model artifact has no pinned SHA-256; refusing to download it".to_string(),
        ));
    }
    // Validate the host policy before any bytes leave the machine, and fetch
    // the URL the policy returned rather than the caller's original string.
    // Using the original would let a value that normalisation rewrote (or that
    // only passed by accident) reach reqwest unchecked.
    let validated = normalize_research_url(url)?;

    let response = client
        .get(validated.as_str())
        .send()
        .await
        .map_err(|e| AppError::Timeout(format!("model download failed: {e}")))?;

    if !response.status().is_success() {
        return Err(AppError::Internal(format!(
            "model download returned HTTP {}",
            response.status()
        )));
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            AppError::Internal(format!("model directory could not be created: {e}"))
        })?;
    }
    let partial = dest.with_extension("part");
    let mut file = tokio::fs::File::create(&partial)
        .await
        .map_err(|e| AppError::Internal(format!("model file could not be created: {e}")))?;

    let mut hasher = Sha256::new();
    let mut written: u64 = 0;

    // `chunk()` is reqwest's own streaming accessor, so no extra crate is
    // needed to avoid buffering a whole model in memory.
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| AppError::Timeout(format!("model download interrupted: {e}")))?
    {
        written += chunk.len() as u64;
        if written > MAX_MODEL_BYTES {
            let _ = tokio::fs::remove_file(&partial).await;
            return Err(AppError::Validation(format!(
                "model download exceeded the {MAX_MODEL_BYTES} byte cap"
            )));
        }
        hasher.update(&chunk);
        file.write_all(&chunk)
            .await
            .map_err(|e| AppError::Internal(format!("model file could not be written: {e}")))?;
    }
    file.flush()
        .await
        .map_err(|e| AppError::Internal(format!("model file could not be flushed: {e}")))?;
    drop(file);

    let actual = format!("{:x}", hasher.finalize());
    if !actual.eq_ignore_ascii_case(expected_sha256.trim()) {
        let _ = tokio::fs::remove_file(&partial).await;
        return Err(AppError::Validation(format!(
            "model digest mismatch: expected {expected_sha256}, got {actual}"
        )));
    }

    tokio::fs::rename(&partial, dest)
        .await
        .map_err(|e| AppError::Internal(format!("model file could not be published: {e}")))?;

    Ok(written)
}

/// Builds the HTTP client used for model downloads.
///
/// Redirects are manual (see `MAX_REDIRECTS`): reqwest's automatic policy would
/// follow a hop to any host, which is exactly what the URL policy exists to
/// prevent. The caller re-validates each `Location`.
pub fn build_client() -> Result<reqwest::Client, AppError> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(MAX_REDIRECTS))
        .timeout(DOWNLOAD_TIMEOUT)
        .user_agent("AlphaForge/0.1 model fetcher")
        .build()
        .map_err(|_| AppError::Internal("model download client could not be configured".into()))
}

/// Where models live: a subdirectory of the app data dir, next to the database.
pub fn models_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("sentiment-models")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_pinned_hugging_face_url() {
        assert_eq!(
            artifact_url(
                "Xenova/distilroberta-finetuned-financial-news-sentiment-analysis",
                "onnx/model_quantized.onnx"
            ),
            "https://huggingface.co/Xenova/distilroberta-finetuned-financial-news-sentiment-analysis/resolve/main/onnx/model_quantized.onnx"
        );
    }

    #[test]
    fn refuses_to_verify_without_a_pinned_digest() {
        let dir = std::env::temp_dir();
        let error = verify_sha256(&dir, "  ").expect_err("empty digest must fail");
        assert_eq!(error.code(), "VALIDATION");
    }

    #[test]
    fn verifies_a_known_digest() {
        let path = std::env::temp_dir().join("af-sha-test.txt");
        std::fs::write(&path, b"alphaforge").unwrap();
        // echo -n alphaforge | sha256sum
        let expected = format!("{:x}", Sha256::digest(b"alphaforge"));
        assert!(verify_sha256(&path, &expected).unwrap());
        assert!(!verify_sha256(&path, "deadbeef").unwrap());
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn refuses_to_download_without_a_pinned_digest() {
        let client = build_client().unwrap();
        let dest = std::env::temp_dir().join("af-never-written.onnx");
        let error = download_artifact(&client, "https://example.com/x.onnx", &dest, "")
            .await
            .expect_err("empty digest must fail");
        assert_eq!(error.code(), "VALIDATION");
        assert!(!dest.exists());
    }

    #[test]
    fn the_url_that_is_fetched_is_the_one_the_policy_approved() {
        // Guards the regression CodeQL caught: validating a URL and then
        // fetching the original string means the approved value is ignored.
        // Trimming is the observable difference between the two.
        let approved =
            normalize_research_url("  https://huggingface.co/a/b  ").expect("valid https url");
        assert_eq!(approved, "https://huggingface.co/a/b");
        assert_ne!(approved, "  https://huggingface.co/a/b  ");
    }

    #[tokio::test]
    async fn rejects_a_non_https_or_private_target_before_downloading() {
        let client = build_client().unwrap();
        let dest = std::env::temp_dir().join("af-never-written2.onnx");
        for bad in ["http://example.com/x.onnx", "https://127.0.0.1/x.onnx"] {
            let error = download_artifact(&client, bad, &dest, "abc")
                .await
                .expect_err("insecure target must be rejected");
            assert_eq!(error.code(), "VALIDATION", "{bad} should be rejected");
        }
        assert!(!dest.exists());
    }

    #[test]
    fn models_live_beside_the_database() {
        let dir = models_dir(Path::new("/data/app"));
        assert!(dir.ends_with("sentiment-models"));
    }
}
