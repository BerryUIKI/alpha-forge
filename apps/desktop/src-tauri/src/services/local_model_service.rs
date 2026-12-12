// Installs the local sentiment models the worker loads.
//
// `model_download_service` owns the mechanics — pinned digest, HTTPS-only
// policy, `.part` then rename, size cap. This module owns the decisions:
// what a language needs, which of it is already on disk, and what to do about
// the one checkpoint that cannot be downloaded at all.
//
// Why the tokenizer is converted here rather than read as published: the
// worker's reader accepts only the canonical tokenizers 2.0 spelling, and the
// published file is 1.0. Converting at install time means a bad download fails
// while the user is looking at the install button, not on the first item they
// try to score. The pinned digest is over the *downloaded* bytes, so anyone can
// reproduce it with the same `curl | sha256sum` the ONNX pin uses; the
// conversion is a local, deterministic post-step on verified input.
//
// The specification itself lives in `crates/sentiment-models`, shared with the
// worker. Keeping a second copy here would let the installer fetch one file
// while the worker loads another.

use std::path::{Path, PathBuf};

use sentiment_models::{ModelManifest, ModelSpec};

use crate::error::AppError;
use crate::services::model_download_service::{
    artifact_url, build_client, download_artifact, verify_sha256, ModelInstallReport,
};

/// What installing one language will fetch.
///
/// For a downloadable checkpoint that is the graph and the tokenizer. The
/// exported-locally checkpoint has no plan at all — see `plan_for`.
#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub language: String,
    /// Repository the files come from.
    pub repo: String,
    /// Path inside `repo` of the `.onnx` graph.
    pub model_repo_path: String,
    /// Pinned digest of that graph.
    pub model_sha256: String,
    /// Path inside `repo` of the tokenizer.
    pub tokenizer_repo_path: String,
    /// Pinned digest of the tokenizer *as published*.
    pub tokenizer_sha256: String,
    /// When this was downloaded, the graph was this many bytes.
    pub expected_model_bytes: Option<u64>,
}

/// Describes how to install one language, or why it cannot be installed.
///
/// A model this build does not know and a model that must be exported locally
/// are both user-visible rather than internal: neither is a transient failure,
/// and both have an action attached.
pub fn plan_for(manifest: &ModelManifest, language: &str) -> Result<InstallPlan, AppError> {
    let spec = manifest.spec(language).ok_or_else(|| {
        AppError::Validation(format!(
            "Unknown sentiment model language '{}'; this build supports {}",
            language,
            manifest.languages().join(", ")
        ))
    })?;

    let repo_path = spec
        .source
        .downloadable_path()
        .ok_or_else(|| AppError::Validation(export_required_message(language, spec)))?;

    if spec.source.expected_sha256().trim().is_empty() {
        return Err(AppError::Validation(format!(
            "The {language} model has no pinned digest in this build; refusing to install it"
        )));
    }
    if spec.tokenizer_sha256.trim().is_empty() {
        return Err(AppError::Validation(format!(
            "The {language} tokenizer has no pinned digest in this build; refusing to install it"
        )));
    }

    Ok(InstallPlan {
        language: language.to_string(),
        repo: spec.repo.clone(),
        model_repo_path: repo_path.to_string(),
        model_sha256: spec.source.expected_sha256().to_string(),
        tokenizer_repo_path: spec.tokenizer_file.clone(),
        tokenizer_sha256: spec.tokenizer_sha256.clone(),
        expected_model_bytes: None,
    })
}

/// The message a user sees for the checkpoint that has no published ONNX graph.
///
/// Names the command rather than only stating that downloading is unsupported:
/// "not available" leaves the user to guess, and the guess that occurs to most
/// people (reinstall, try again) cannot work.
fn export_required_message(language: &str, spec: &ModelSpec) -> String {
    format!(
        "The {language} model ({repo}) publishes PyTorch weights only, so it has no ONNX graph to \
         download. Export it locally with `python scripts/export-sentiment-onnx.py {repo} \
         {language}.onnx --quantize {language}.onnx`, then place the result in the models \
         directory.",
        repo = spec.repo,
        language = language
    )
}

/// Language tags this build can download without a local export step.
pub fn installable_languages(manifest: &ModelManifest) -> Vec<String> {
    manifest
        .languages()
        .into_iter()
        .filter(|language| {
            manifest
                .spec(language)
                .and_then(|spec| spec.source.downloadable_path())
                .is_some()
        })
        .collect()
}

/// Local paths for one language's two files.
pub fn artifact_paths(models_dir: &Path, language: &str) -> (PathBuf, PathBuf) {
    (
        models_dir.join(format!("{language}.onnx")),
        models_dir.join(format!("{language}.tokenizer.json")),
    )
}

/// Which files for this language are already on disk and verified.
///
/// The graph is checked against its pin every time: a truncated earlier
/// download or a hand-edited file must not be reported as installed. The
/// tokenizer is checked by presence only — its on-disk form is the converted
/// one, which deliberately does not match the digest of the published file, and
/// it is only ever written after that published bytes were verified.
pub fn installed_state(
    models_dir: &Path,
    language: &str,
    plan: &InstallPlan,
) -> Result<InstalledState, AppError> {
    let (model_path, tokenizer_path) = artifact_paths(models_dir, language);

    let model_ok = model_path.is_file() && verify_sha256(&model_path, &plan.model_sha256)?;
    let tokenizer_ok = tokenizer_path.is_file() && !is_empty(&tokenizer_path);

    Ok(InstalledState {
        model_ok,
        tokenizer_ok,
    })
}

/// Which of the two files an install would still have to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstalledState {
    pub model_ok: bool,
    pub tokenizer_ok: bool,
}

impl InstalledState {
    pub fn is_complete(self) -> bool {
        self.model_ok && self.tokenizer_ok
    }
}

fn is_empty(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.len() == 0)
        .unwrap_or(true)
}

/// Installs one language into `models_dir`, returning what was done.
///
/// Idempotent: a complete, verified install performs no network request. That
/// matters for a settings button a user may press twice, and for a second
/// press after a failure partway through — the graph already fetched should not
/// be fetched again.
pub async fn install(
    models_dir: &Path,
    manifest: &ModelManifest,
    language: &str,
) -> Result<ModelInstallReport, AppError> {
    let plan = plan_for(manifest, language)?;
    let (model_path, tokenizer_path) = artifact_paths(models_dir, language);
    let state = installed_state(models_dir, language, &plan)?;

    let mut report = ModelInstallReport {
        language: language.to_string(),
        already_present: Vec::new(),
        downloaded: Vec::new(),
        bytes_written: 0,
    };

    if state.model_ok {
        report
            .already_present
            .push(file_label(models_dir, &model_path));
    }
    if state.tokenizer_ok {
        report
            .already_present
            .push(file_label(models_dir, &tokenizer_path));
    }
    if state.is_complete() {
        return Ok(report);
    }

    std::fs::create_dir_all(models_dir)
        .map_err(|e| AppError::Internal(format!("model directory could not be created: {e}")))?;

    let client = build_client()?;

    if !state.model_ok {
        let url = artifact_url(&plan.repo, &plan.model_repo_path);
        let written = download_artifact(&client, &url, &model_path, &plan.model_sha256).await?;
        report.bytes_written += written;
        report.downloaded.push(file_label(models_dir, &model_path));
    }

    if !state.tokenizer_ok {
        let url = artifact_url(&plan.repo, &plan.tokenizer_repo_path);
        let written =
            install_tokenizer(&client, &url, models_dir, language, &plan.tokenizer_sha256).await?;
        report.bytes_written += written;
        report
            .downloaded
            .push(file_label(models_dir, &tokenizer_path));
    }

    Ok(report)
}

/// Fetches the published tokenizer, verifies it, converts it, and publishes it.
///
/// The raw file lands in a scratch name inside the models directory (same
/// filesystem, so the final rename cannot cross a device) and is removed
/// afterwards: what the worker reads is the converted form, and leaving a
/// second 2 MB copy of a file nobody reads would be clutter with no owner.
async fn install_tokenizer(
    client: &reqwest::Client,
    url: &str,
    models_dir: &Path,
    language: &str,
    expected_sha256: &str,
) -> Result<u64, AppError> {
    let scratch = models_dir.join(format!(".{language}.tokenizer.raw.json"));
    let dest = models_dir.join(format!("{language}.tokenizer.json"));

    let written = download_artifact(client, url, &scratch, expected_sha256).await?;

    let converted = convert_verified_tokenizer(&scratch, expected_sha256, &dest);
    let cleanup = std::fs::remove_file(&scratch);

    // The conversion already read and verified the file; the scratch copy is
    // removed whether or not the conversion succeeded, so a failure cannot
    // leave both a partial artefact and a stray download behind.
    converted?;
    if cleanup.is_err() {
        tracing::warn!(
            path = %scratch.display(),
            "downloaded tokenizer scratch file could not be removed"
        );
    }

    Ok(written)
}

/// Verifies `raw` against `expected_sha256`, converts it for the worker, and
/// writes it to `dest`.
///
/// Split out from the download so the conversion is testable without network
/// access, which is the part more likely to break: the conversion pass is a
/// dependency that has changed its recognised version before.
pub fn convert_verified_tokenizer(
    raw: &Path,
    expected_sha256: &str,
    dest: &Path,
) -> Result<(), AppError> {
    if expected_sha256.trim().is_empty() {
        return Err(AppError::Validation(
            "A tokenizer has no pinned SHA-256; refusing to install it".to_string(),
        ));
    }
    if !verify_sha256(raw, expected_sha256)? {
        return Err(AppError::Validation(format!(
            "tokenizer digest mismatch: expected {expected_sha256}"
        )));
    }

    let text = std::fs::read_to_string(raw)
        .map_err(|e| AppError::Internal(format!("downloaded tokenizer could not be read: {e}")))?;

    let converted = canonicalize_for_worker(&text)?;

    // Write beside the destination and rename, so a reader never sees a
    // half-written tokenizer — the same guarantee the graph download gives.
    let partial = dest.with_extension("json.part");
    std::fs::write(&partial, &converted)
        .map_err(|e| AppError::Internal(format!("tokenizer could not be written: {e}")))?;
    std::fs::rename(&partial, dest)
        .map_err(|e| AppError::Internal(format!("tokenizer could not be published: {e}")))?;
    Ok(())
}

/// Turns a published tokenizer into the canonical form the worker's reader
/// accepts, with padding cleared.
///
/// Padding is cleared because the two checkpoints pad to a fixed 512 tokens in
/// their published configs. The worker sets its own per-request input shape, so
/// a tokenizer that pads would hand ONNX Runtime a 512-token sequence for a
/// twelve-token headline: slower, and not the shape the model was verified
/// against.
pub fn canonicalize_for_worker(published: &str) -> Result<String, AppError> {
    let canonical = tk_convert::canonicalize_str(published).map_err(|e| {
        AppError::Validation(format!(
            "tokenizer could not be converted to the format the local worker reads: {e}"
        ))
    })?;

    let mut value: serde_json::Value = serde_json::from_str(&canonical)
        .map_err(|e| AppError::Internal(format!("converted tokenizer is not valid JSON: {e}")))?;
    let object = value.as_object_mut().ok_or_else(|| {
        AppError::Internal("converted tokenizer is not a JSON object".to_string())
    })?;
    object.insert("padding".to_string(), serde_json::Value::Null);

    serde_json::to_string_pretty(&value)
        .map_err(|e| AppError::Internal(format!("converted tokenizer could not be written: {e}")))
}

/// A file's name relative to the models directory, for the report.
fn file_label(models_dir: &Path, path: &Path) -> String {
    path.strip_prefix(models_dir)
        .map(|rest| rest.display().to_string())
        .unwrap_or_else(|_| path.display().to_string())
}

/// The manifest this build ships.
pub fn manifest() -> ModelManifest {
    ModelManifest::default()
}

#[cfg(test)]
mod local_model_service_tests {
    use super::*;
    use sentiment_models::ModelSource;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("af-local-model-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_language_this_build_does_not_know_names_what_it_supports() {
        let error = plan_for(&manifest(), "fr").expect_err("unknown language must fail");
        assert_eq!(error.code(), "VALIDATION");
        assert!(error.to_string().contains("en, zh"), "{error}");
    }

    #[test]
    fn the_english_model_plans_a_graph_and_a_tokenizer_download() {
        let plan = plan_for(&manifest(), "en").expect("english is downloadable");
        assert_eq!(plan.model_repo_path, "onnx/model_quantized.onnx");
        assert_eq!(plan.tokenizer_repo_path, "tokenizer.json");
        assert_eq!(plan.model_sha256.len(), 64);
        assert_eq!(plan.tokenizer_sha256.len(), 64);
        assert!(artifact_url(&plan.repo, &plan.model_repo_path).starts_with("https://"));
    }

    #[test]
    fn the_chinese_model_is_refused_with_the_export_command_rather_than_downloaded() {
        // The failure this guards is a download that looks plausible and 404s:
        // the checkpoint has no ONNX graph, so the only honest answer names the
        // export step.
        let error = plan_for(&manifest(), "zh").expect_err("zh has nothing to download");
        assert_eq!(error.code(), "VALIDATION");
        let message = error.to_string();
        assert!(message.contains("export-sentiment-onnx.py"), "{message}");
        assert!(
            message.contains("bardsai/finance-sentiment-zh-base"),
            "{message}"
        );
    }

    #[test]
    fn only_languages_with_a_published_graph_are_offered_for_download() {
        assert_eq!(installable_languages(&manifest()), vec!["en"]);
    }

    #[test]
    fn a_missing_digest_stops_an_install_before_any_request_is_made() {
        let mut manifest = manifest();
        let spec = manifest.models.get_mut("en").expect("en exists");
        spec.source = ModelSource::Download {
            repo_path: "onnx/model_quantized.onnx".to_string(),
            sha256: "  ".to_string(),
        };

        let error = plan_for(&manifest, "en").expect_err("unpinned digest must fail");
        assert_eq!(error.code(), "VALIDATION");
        assert!(error.to_string().contains("no pinned digest"), "{error}");
    }

    #[test]
    fn an_unpinned_tokenizer_is_refused_too() {
        let mut manifest = manifest();
        manifest.models.get_mut("en").unwrap().tokenizer_sha256 = String::new();
        let error = plan_for(&manifest, "en").expect_err("unpinned tokenizer must fail");
        assert_eq!(error.code(), "VALIDATION");
        assert!(error.to_string().contains("tokenizer"), "{error}");
    }

    #[test]
    fn a_verified_install_is_reported_as_already_present_and_fetches_nothing() {
        // The whole point of the check: a second press of the button must not
        // re-download 83 MB.
        let dir = temp_dir("skip");
        let plan = plan_for(&manifest(), "en").unwrap();

        let graph = dir.join("en.onnx");
        std::fs::write(&graph, b"already-here").unwrap();
        let graph_digest = {
            use sha2::{Digest, Sha256};
            format!("{:x}", Sha256::digest(b"already-here"))
        };
        let mut pinned = plan.clone();
        pinned.model_sha256 = graph_digest;

        std::fs::write(dir.join("en.tokenizer.json"), b"{\"version\":\"2.0\"}").unwrap();

        let state = installed_state(&dir, "en", &pinned).expect("state must be readable");
        assert!(state.is_complete());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_graph_whose_digest_does_not_match_is_not_treated_as_installed() {
        let dir = temp_dir("mismatch");
        let plan = plan_for(&manifest(), "en").unwrap();
        std::fs::write(dir.join("en.onnx"), b"corrupt").unwrap();
        std::fs::write(dir.join("en.tokenizer.json"), b"{\"version\":\"2.0\"}").unwrap();

        let state = installed_state(&dir, "en", &plan).expect("state must be readable");
        assert!(
            !state.model_ok,
            "a wrong digest must not count as installed"
        );
        assert!(state.tokenizer_ok);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zero_byte_tokenizer_is_not_treated_as_installed() {
        let dir = temp_dir("empty-tokenizer");
        let plan = plan_for(&manifest(), "en").unwrap();
        std::fs::write(dir.join("en.tokenizer.json"), b"").unwrap();

        let state = installed_state(&dir, "en", &plan).expect("state must be readable");
        assert!(!state.tokenizer_ok);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_published_tokenizer_is_converted_and_its_padding_cleared() {
        // The published file is tokenizers 1.0 with a fixed 512-token pad. The
        // worker's reader accepts only 2.0 and must not inherit that padding.
        let published = serde_json::json!({
            "version": "1.0",
            "truncation": {"direction": "Right", "max_length": 512, "strategy": "LongestFirst", "stride": 0},
            "padding": {"strategy": {"Fixed": 512}, "direction": "Right", "pad_to_multiple_of": null, "pad_id": 0, "pad_type_id": 0, "pad_token": "[PAD]"},
            "added_tokens": [],
            "normalizer": null,
            "pre_tokenizer": {"type": "Whitespace"},
            "post_processor": null,
            "decoder": null,
            "model": {"type": "WordLevel", "vocab": {"[UNK]": 0, "a": 1}, "unk_token": "[UNK]"}
        })
        .to_string();

        let converted = canonicalize_for_worker(&published).expect("conversion must succeed");
        let value: serde_json::Value = serde_json::from_str(&converted).unwrap();

        assert_eq!(value["version"], "2.0");
        assert_eq!(value["padding"], serde_json::Value::Null);
    }

    #[test]
    fn a_file_that_is_not_a_tokenizer_is_rejected_rather_than_written() {
        let dir = temp_dir("bad-tokenizer");
        let raw = dir.join("raw.json");
        std::fs::write(&raw, b"<html>not a tokenizer</html>").unwrap();
        let digest = {
            use sha2::{Digest, Sha256};
            format!("{:x}", Sha256::digest(std::fs::read(&raw).unwrap()))
        };
        let dest = dir.join("en.tokenizer.json");

        let error =
            convert_verified_tokenizer(&raw, &digest, &dest).expect_err("non-JSON must be refused");
        assert_eq!(error.code(), "VALIDATION");
        assert!(!dest.exists(), "nothing may be published on failure");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_tokenizer_that_fails_its_digest_is_never_converted() {
        let dir = temp_dir("tokenizer-digest");
        let raw = dir.join("raw.json");
        std::fs::write(&raw, serde_json::json!({"version": "1.0"}).to_string()).unwrap();
        let dest = dir.join("en.tokenizer.json");

        let error = convert_verified_tokenizer(&raw, &"0".repeat(64), &dest)
            .expect_err("wrong digest must fail");
        assert_eq!(error.code(), "VALIDATION");
        assert!(!dest.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn artifact_paths_are_the_names_the_worker_reads() {
        let dir = Path::new("/models");
        let (model, tokenizer) = artifact_paths(dir, "en");
        assert!(model.ends_with("en.onnx"));
        assert!(tokenizer.ends_with("en.tokenizer.json"));
    }

    #[test]
    fn the_report_labels_files_by_name_not_by_absolute_path() {
        let dir = Path::new("/models");
        assert_eq!(file_label(dir, &dir.join("en.onnx")), "en.onnx");
    }
}
