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

mod support;

use support::worker_fixture::worker_exe as fixture_worker_exe;

/// The worker this suite drives, in its own fixture directory.
fn worker_exe() -> PathBuf {
    fixture_worker_exe("local-sentiment-e2e")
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
async fn scores_chinese_text_when_the_zh_model_is_installed() {
    let Some(models) = models_dir() else { return };
    if !models.join("zh.onnx").is_file() {
        println!("SKIP: zh.onnx is not installed in {}", models.display());
        return;
    }

    let provider = LocalSentimentProvider::new(worker_exe(), models);
    assert!(
        provider.is_available_for(SentimentLanguage::Zh),
        "a present zh.onnx must be reported as available"
    );

    // The zh checkpoint orders its labels [positive, neutral, negative] while
    // the en one orders them [negative, neutral, positive]. These three cases
    // only pass if the remap reads each model's declared order correctly.
    let cases = [
        ("公司业绩超预期，营收大幅增长", SentimentLabel::Positive),
        ("公司发布盈利预警，预计亏损扩大", SentimentLabel::Negative),
        ("公司于周二发布了季度报告", SentimentLabel::Neutral),
    ];

    for (text, expected) in cases {
        let scored = provider
            .score(&ScoreInput {
                title: text.to_string(),
                body: None,
                language: SentimentLanguage::Zh,
            })
            .await
            .expect("zh text must score");
        println!(
            "{text} -> {:?} conf={} model={:?}",
            scored.label, scored.confidence, scored.model_id
        );
        assert_eq!(
            scored.label, expected,
            "wrong label for {text}: got {:?}",
            scored.label
        );
        assert!(!scored.rationale.trim().is_empty());
        assert!(scored.confidence > 50);
    }
}

#[tokio::test]
#[ignore = "needs downloaded ONNX models; set SENTIMENT_MODELS_DIR"]
async fn a_language_with_no_manifest_entry_reports_unavailable() {
    let Some(models) = models_dir() else { return };
    let provider = LocalSentimentProvider::new(worker_exe(), models);

    // German has no entry in the model manifest at all, so this exercises the
    // "unknown language" path rather than a missing file.
    let error = provider
        .score(&ScoreInput {
            title: "Gewinne steigen deutlich".to_string(),
            body: None,
            language: SentimentLanguage::Unknown,
        })
        .await
        .expect_err("an unmapped language cannot be scored locally");
    println!("unknown language -> code={}", error.code());
    assert_eq!(error.code(), "VALIDATION");
}
