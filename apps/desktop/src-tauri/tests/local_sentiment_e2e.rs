// End-to-end: drive the real alphaforge-agent-worker binary in sentiment mode.
//
// This test is the only place the host and worker halves are exercised
// together against a real ONNX model. It is `#[ignore]` by default because it
// requires model files that are deliberately NOT in the repository (they are
// downloaded on first use, see docs/SENTIMENT_ANALYSIS.md). Run it explicitly:
//
//   SENTIMENT_MODELS_DIR=/path/to/models \
//     cargo test -p alpha-forge --test local_sentiment_e2e -- --ignored --nocapture
//
// Without that variable the test reports why it was skipped rather than
// pretending to pass.

use std::path::PathBuf;

use alpha_forge_lib::providers::sentiment::local::LocalSentimentProvider;
use alpha_forge_lib::providers::sentiment::{ScoreInput, SentimentProvider};
use domain::sentiment::{SentimentEngine, SentimentLabel, SentimentLanguage};

fn models_dir() -> Option<PathBuf> {
    let dir = std::env::var("SENTIMENT_MODELS_DIR").ok()?;
    let path = PathBuf::from(dir);
    if path.join("en.onnx").is_file() {
        Some(path)
    } else {
        println!(
            "SKIP: SENTIMENT_MODELS_DIR={} has no en.onnx",
            path.display()
        );
        None
    }
}

/// Locates the worker binary this test drives, building it if needed.
///
/// Same reasoning as the supervisor tests: the binary may be absent in a fresh
/// checkout or occupy its usual path as a zero-byte staging placeholder. An
/// explicitly built artefact in an isolated target dir avoids both.
fn worker_exe() -> PathBuf {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let out_dir = workspace
        .join("target")
        .join("test-fixtures")
        .join("local-sentiment-e2e");
    let name = if cfg!(windows) {
        "alphaforge-agent-worker.exe"
    } else {
        "alphaforge-agent-worker"
    };
    let built = out_dir.join("debug").join(name);

    if !is_executable(&built) {
        let status = std::process::Command::new(env!("CARGO"))
            .current_dir(&workspace)
            .env("CARGO_TARGET_DIR", &out_dir)
            .args([
                "build",
                "-p",
                "agent-worker",
                "--bin",
                "alphaforge-agent-worker",
            ])
            .status()
            .expect("cargo build must start");
        assert!(status.success(), "building alphaforge-agent-worker failed");
    }

    assert!(
        is_executable(&built),
        "no runnable worker at {}",
        built.display()
    );
    built
}

fn is_executable(path: &std::path::Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() == 0 {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[tokio::test]
#[ignore = "needs downloaded ONNX models; set SENTIMENT_MODELS_DIR"]
async fn scores_real_text_through_the_supervised_worker() {
    let Some(models) = models_dir() else { return };

    let provider = LocalSentimentProvider::new(worker_exe(), models);
    assert_eq!(provider.engine(), SentimentEngine::Local);
    assert!(provider.is_available_for(SentimentLanguage::En));

    let positive = provider
        .score(&ScoreInput {
            title: "Tesla raises full-year guidance after record deliveries".to_string(),
            body: None,
            language: SentimentLanguage::En,
        })
        .await
        .expect("positive text must score");

    println!(
        "positive -> {:?} conf={} rationale={}",
        positive.label, positive.confidence, positive.rationale
    );
    assert_eq!(positive.label, SentimentLabel::Positive);
    assert!(positive.confidence > 50);
    // A score must always carry a stated reason (AGENTS.md §3.3).
    assert!(!positive.rationale.trim().is_empty());
    assert!(positive.model_id.is_some());

    let negative = provider
        .score(&ScoreInput {
            title: "Company warns of severe revenue decline and layoffs".to_string(),
            body: None,
            language: SentimentLanguage::En,
        })
        .await
        .expect("negative text must score");
    println!(
        "negative -> {:?} conf={}",
        negative.label, negative.confidence
    );
    assert_eq!(negative.label, SentimentLabel::Negative);

    let neutral = provider
        .score(&ScoreInput {
            title: "The quarterly report was published on Tuesday".to_string(),
            body: None,
            language: SentimentLanguage::En,
        })
        .await
        .expect("neutral text must score");
    println!("neutral -> {:?} conf={}", neutral.label, neutral.confidence);
    assert_eq!(neutral.label, SentimentLabel::Neutral);
}

#[tokio::test]
#[ignore = "needs downloaded ONNX models; set SENTIMENT_MODELS_DIR"]
async fn reuses_one_worker_across_many_items() {
    let Some(models) = models_dir() else { return };
    let provider = LocalSentimentProvider::new(worker_exe(), models);

    // Scoring repeatedly must not re-spawn: the second call should be fast
    // because the model stays loaded. A per-item process would make a twenty
    // item capture run spend almost all its time loading.
    let started = std::time::Instant::now();
    for _ in 0..5 {
        provider
            .score(&ScoreInput {
                title: "Revenue grew modestly".to_string(),
                body: None,
                language: SentimentLanguage::En,
            })
            .await
            .expect("repeat scoring must succeed");
    }
    let elapsed = started.elapsed();
    println!("5 sequential scores in {elapsed:?}");
    // Generous, but far below what five cold starts would cost.
    assert!(
        elapsed < std::time::Duration::from_secs(20),
        "repeated scoring took {elapsed:?}; the worker is likely restarting per item"
    );
}

#[tokio::test]
#[ignore = "needs downloaded ONNX models; set SENTIMENT_MODELS_DIR"]
async fn a_language_without_a_model_reports_unavailable() {
    let Some(models) = models_dir() else { return };
    let provider = LocalSentimentProvider::new(worker_exe(), models);

    let error = provider
        .score(&ScoreInput {
            title: "公司业绩超预期".to_string(),
            body: None,
            language: SentimentLanguage::Zh,
        })
        .await
        .expect_err("zh model is not present in the test fixture dir");
    println!("zh without model -> code={}", error.code());
    // INTERNAL is the host's stable code; the message names the reason.
    assert_eq!(error.code(), "INTERNAL");
    assert!(format!("{error}").to_lowercase().contains("local"));
}
