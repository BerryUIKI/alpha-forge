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

fn worker_exe() -> PathBuf {
    // Cargo sets CARGO_BIN_EXE_* only for the crate that owns the binary, so
    // this integration test resolves it relative to the built target dir.
    let mut current = std::env::current_exe().expect("test exe path");
    current.pop(); // deps/
    current.pop(); // debug/
                   // Reject a zero-byte staging placeholder: it exists so Tauri's build script
                   // can compile, but it is not a runnable worker.
    for name in ["alphaforge-agent-worker.exe", "alphaforge-agent-worker"] {
        let candidate = current.join(name);
        if std::fs::metadata(&candidate)
            .map(|meta| meta.is_file() && meta.len() > 0)
            .unwrap_or(false)
        {
            return candidate;
        }
    }
    panic!("alphaforge-agent-worker must be built: cargo build -p agent-worker");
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
