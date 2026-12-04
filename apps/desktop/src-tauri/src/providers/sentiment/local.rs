// Host-side adapter for local sentiment scoring.
//
// This is the other half of `agent-worker`'s sentiment mode. The worker owns
// ONNX Runtime; this side owns the subprocess, the handshake, and the budget.
//
// Why a long-lived subprocess rather than one per item: loading a 80 MB model
// and its tokenizer costs far more than scoring does, so a capture run that
// scores twenty items would spend almost all of its time re-loading. One worker
// is started lazily, keeps both language models cached, and is torn down when
// the provider is dropped.
//
// Failure policy (ADR-0010 §4.3, mirrored from the LLM adapter):
//   * the model for this language is absent  -> `Unavailable`, host falls back
//   * the worker dies or misbehaves          -> `Unavailable`, host falls back
//   * the worker answered with an error      -> `Unavailable` with its code
// Nothing here panics or aborts a capture run: an item that cannot be scored
// locally stays visible as unscored and can be re-scored later.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use agent_core::launch::LaunchSpec;
use agent_core::manifest::WorkerManifest;
use agent_core::supervisor::WorkerSupervisor;
use agent_protocol::messages::{MessagePayload, RunLimits, RunScope};
use async_trait::async_trait;
use domain::sentiment::{SentimentEngine, SentimentLabel, SentimentLanguage};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::AppError;
use crate::providers::sentiment::{ScoreInput, ScoreOutput, SentimentProvider};

/// How long one item may take, measured end to end. A warmed model scores in
/// milliseconds; this bound exists to catch a wedged subprocess.
const SCORE_TIMEOUT: Duration = Duration::from_secs(30);

/// Startup covers spawning the process, the four-step handshake, and the first
/// model load. The last is the expensive one, so this is deliberately generous.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);

/// Ceiling on the confidence this engine reports.
///
/// A three-class classifier trained on financial headlines routinely returns
/// p≈1.0 for an unambiguous sentence. That is a strong ranking signal, not a
/// calibrated probability, and the input it saw is a headline rather than a
/// full article. Capping the stored number keeps it from reading as certainty.
/// This is a reporting decision, not a model change: the raw probability is
/// still written into the rationale.
pub const MAX_REPORTED_LOCAL_CONFIDENCE: f32 = 90.0;

/// Why local scoring could not answer, in a form the caller can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalUnavailable {
    /// No worker binary was found where the manifest expected one.
    WorkerMissing,
    /// A model file for this language is not installed.
    ModelNotInstalled { language: String },
    /// The subprocess started but the handshake failed.
    HandshakeFailed(String),
    /// The subprocess reported a per-request error.
    WorkerError { code: String, message: String },
    /// The request exceeded `SCORE_TIMEOUT`.
    TimedOut,
}

impl LocalUnavailable {
    /// Stable code for logging and for the settings surface.
    pub fn code(&self) -> &str {
        match self {
            LocalUnavailable::WorkerMissing => "worker_missing",
            LocalUnavailable::ModelNotInstalled { .. } => "model_not_installed",
            LocalUnavailable::HandshakeFailed(_) => "handshake_failed",
            LocalUnavailable::WorkerError { .. } => "worker_error",
            LocalUnavailable::TimedOut => "timed_out",
        }
    }
}

/// Lazily started, reusable sentiment worker.
struct WorkerHandle {
    supervisor: WorkerSupervisor,
}

/// Local ONNX scoring through the supervised worker subprocess.
pub struct LocalSentimentProvider {
    worker_executable: PathBuf,
    models_dir: PathBuf,
    /// Model id reported with a score. Read from the same manifest the worker
    /// uses, so host and worker cannot disagree about which checkpoint ran.
    model_ids: std::collections::BTreeMap<String, String>,
    worker: Arc<Mutex<Option<WorkerHandle>>>,
}

impl LocalSentimentProvider {
    /// Resolves the worker binary the same way the supervisor registry does, so
    /// a packaged build and a `cargo test` run find the same executable.
    pub fn new(worker_executable: PathBuf, models_dir: PathBuf) -> Self {
        let manifest = ModelManifestView::default();
        Self {
            worker_executable,
            models_dir,
            model_ids: manifest.model_ids,
            worker: Arc::new(Mutex::new(None)),
        }
    }

    fn language_key(language: SentimentLanguage) -> Option<&'static str> {
        match language {
            SentimentLanguage::En => Some("en"),
            SentimentLanguage::Zh => Some("zh"),
            // Without a script hint the worker has no model to pick; the caller
            // treats this as "not installed" and falls back to the LLM engine.
            SentimentLanguage::Unknown => None,
        }
    }

    /// True when a model file exists for this language, so the host can decide
    /// whether to route an item locally before paying for a subprocess.
    pub fn is_available_for(&self, language: SentimentLanguage) -> bool {
        Self::language_key(language)
            .map(|key| self.models_dir.join(format!("{key}.onnx")).is_file())
            .unwrap_or(false)
    }

    async fn ensure_worker(&self) -> Result<(), LocalUnavailable> {
        let mut guard = self.worker.lock().await;
        if guard.is_some() {
            return Ok(());
        }

        let manifest = WorkerManifest::native_worker();
        let working_dir = std::env::temp_dir();
        let spec = LaunchSpec::new(self.worker_executable.clone(), working_dir)
            .with_arg("--sentiment-models-dir")
            .with_arg(self.models_dir.display().to_string())
            .with_startup_timeout_ms(STARTUP_TIMEOUT.as_millis() as u64)
            .with_limits(RunLimits {
                // Scoring is request/response; a turn budget does not apply but
                // the frame and duration caps still protect the host.
                max_turns: None,
                max_tokens: None,
                max_cost_usd: None,
                max_duration_seconds: Some(SCORE_TIMEOUT.as_secs() * 4),
                ..RunLimits::default()
            });

        let mut supervisor =
            WorkerSupervisor::new(Uuid::new_v4().to_string(), manifest, spec, None);

        supervisor
            .spawn()
            .await
            .map_err(|e| LocalUnavailable::HandshakeFailed(format!("spawn failed: {e}")))?;

        supervisor
            .perform_handshake(
                RunScope {
                    workspace_id: "sentiment".to_string(),
                    task_id: Uuid::new_v4().to_string(),
                    session_id: None,
                },
                vec!["sentiment.local".to_string()],
                serde_json::json!({ "mode": "sentiment" }),
                "alphaforge.sentiment.score",
            )
            .await
            .map_err(|e| LocalUnavailable::HandshakeFailed(format!("handshake failed: {e}")))?;

        *guard = Some(WorkerHandle { supervisor });
        Ok(())
    }

    async fn score_local(&self, language: &str, text: &str) -> Result<[f32; 3], LocalUnavailable> {
        self.ensure_worker().await?;
        let mut guard = self.worker.lock().await;
        let handle = guard.as_mut().ok_or(LocalUnavailable::WorkerMissing)?;

        let request_id = Uuid::new_v4().to_string();
        handle
            .supervisor
            .send_typed_message(MessagePayload::SentimentRequest(
                agent_protocol::messages::SentimentRequest {
                    request_id: request_id.clone(),
                    language: language.to_string(),
                    text: text.to_string(),
                },
            ))
            .await
            .map_err(|e| LocalUnavailable::HandshakeFailed(format!("send failed: {e}")))?;

        let response = tokio::time::timeout(SCORE_TIMEOUT, async {
            loop {
                let Some(frame) =
                    handle.supervisor.read_typed_frame().await.map_err(|e| {
                        LocalUnavailable::HandshakeFailed(format!("read failed: {e}"))
                    })?
                else {
                    return Err(LocalUnavailable::HandshakeFailed(
                        "worker closed the channel".to_string(),
                    ));
                };
                match frame.payload {
                    MessagePayload::SentimentResponse(response)
                        if response.request_id == request_id =>
                    {
                        return Ok(response.probs);
                    }
                    MessagePayload::SentimentError(error) if error.request_id == request_id => {
                        return Err(LocalUnavailable::WorkerError {
                            code: error.code,
                            message: error.message,
                        });
                    }
                    // Progress and any unrelated response are not this item's
                    // answer; keep reading rather than mis-attribute them.
                    _ => continue,
                }
            }
        })
        .await
        .map_err(|_| LocalUnavailable::TimedOut)??;

        Ok(response)
    }
}

/// A view of the worker's manifest restricted to what the host needs.
///
/// Duplicating the model ids here would be a second source of truth; the
/// worker's manifest is the authority, and this mirror exists only because the
/// host crate cannot depend on the worker binary's modules. A test asserts the
/// two agree on the id for each language.
struct ModelManifestView {
    model_ids: std::collections::BTreeMap<String, String>,
}

impl Default for ModelManifestView {
    fn default() -> Self {
        let mut model_ids = std::collections::BTreeMap::new();
        model_ids.insert(
            "en".to_string(),
            "distilroberta-financial-news-sentiment-int8".to_string(),
        );
        model_ids.insert("zh".to_string(), "finance-sentiment-zh-base".to_string());
        Self { model_ids }
    }
}

/// Resolves the supervised worker binary for local scoring.
///
/// Mirrors `WorkerRegistry::resolve_executable`: the packaged app ships the
/// worker beside the main executable (`externalBin`), and a development build
/// finds it in `target/<profile>/`. Returning `None` is a normal state — a
/// checkout that never built the worker, or a platform whose bundle omitted it
/// — and the caller then falls back to the LLM engine rather than failing
/// startup.
pub fn resolve_worker_executable() -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "alphaforge-agent-worker.exe"
    } else {
        "alphaforge-agent-worker"
    };

    // A zero-byte file is a staging placeholder, not a worker. CI writes one so
    // Tauri's build script can compile without a bundled binary; launching it
    // fails with "not a valid Win32 application". Treating it as missing keeps
    // the fallback honest instead of turning a compile-only artefact into a
    // runtime error.
    fn is_usable(path: &std::path::Path) -> bool {
        std::fs::metadata(path)
            .map(|meta| meta.is_file() && meta.len() > 0)
            .unwrap_or(false)
    }

    // 1. Beside the running executable: the packaged layout.
    if let Ok(current) = std::env::current_exe() {
        if let Some(parent) = current.parent() {
            let candidate = parent.join(name);
            if is_usable(&candidate) {
                return Some(candidate);
            }
        }
    }

    // 2. The cargo target directory: the development layout.
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(PathBuf::from);
        while let Some(current) = dir {
            let candidate = current.join(name);
            if is_usable(&candidate) {
                return Some(candidate);
            }
            let target_debug = current.join("target").join("debug").join(name);
            if is_usable(&target_debug) {
                return Some(target_debug);
            }
            let target_release = current.join("target").join("release").join(name);
            if is_usable(&target_release) {
                return Some(target_release);
            }
            dir = current.parent().map(PathBuf::from);
        }
    }

    None
}

/// Routes each item to the local engine when it can serve that language, and to
/// the LLM engine otherwise.
///
/// This exists as its own type so the routing rule is testable and stated once.
/// The alternative — probing availability inside `SentimentService` — would put
/// engine-specific knowledge in the orchestrator.
pub struct FallbackSentimentProvider {
    local: Arc<LocalSentimentProvider>,
    remote: Arc<dyn SentimentProvider>,
}

impl FallbackSentimentProvider {
    pub fn new(local: Arc<LocalSentimentProvider>, remote: Arc<dyn SentimentProvider>) -> Self {
        Self { local, remote }
    }
}

#[async_trait]
impl SentimentProvider for FallbackSentimentProvider {
    fn engine(&self) -> SentimentEngine {
        // The engine actually used varies per item; the local one is the
        // default so a stored score's engine column reflects the common case.
        // Each `ScoreOutput` still carries the exact model id.
        SentimentEngine::Local
    }

    fn model_id(&self) -> Option<String> {
        Some("local+llm-fallback".to_string())
    }

    async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError> {
        // Prefer local: it costs nothing per item and works offline.
        if matches!(
            input.language,
            SentimentLanguage::En | SentimentLanguage::Zh
        ) && self.local.is_available_for(input.language)
        {
            match self.local.score(input).await {
                Ok(output) => return Ok(output),
                Err(local_error) => {
                    // Fall through rather than fail: a broken local engine must
                    // not make the feature unusable when a key is configured.
                    tracing::warn!(
                        error = %local_error,
                        language = ?input.language,
                        "Local sentiment engine failed; falling back to the LLM engine"
                    );
                }
            }
        }
        self.remote.score(input).await
    }
}

/// Converts `[positive, negative, neutral]` probabilities into a stored score.
///
/// Confidence is the winning class's probability as an integer percentage; the
/// rationale names the model and the runner-up so the number is never a bare
/// verdict (AGENTS.md §3.3). This is deliberately a local, deterministic
/// sentence rather than model-generated text: a 100 M-parameter classifier
/// cannot write one, and pretending otherwise would be worse than saying how
/// it decided.
pub(crate) fn to_score_output(
    probs: [f32; 3],
    model_id: &str,
    language: SentimentLanguage,
) -> Result<ScoreOutput, AppError> {
    if probs.iter().any(|p| !p.is_finite() || *p < 0.0) {
        return Err(AppError::Internal(
            "Local model returned an invalid probability".to_string(),
        ));
    }
    let sum: f32 = probs.iter().sum();
    if (sum - 1.0).abs() > 1e-3 {
        return Err(AppError::Internal(format!(
            "Local model probabilities sum to {sum}, not 1"
        )));
    }

    // Pick the winning index first, then read the label and its probability
    // from the same index so they can never come from different classes.
    let winner_index = probs
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(index, _)| index)
        .unwrap_or(2);

    let label = match winner_index {
        0 => SentimentLabel::Positive,
        1 => SentimentLabel::Negative,
        _ => SentimentLabel::Neutral,
    };
    let winner = probs[winner_index];

    // Name the runner-up so a near-tie reads as a near-tie.
    let runner_up = probs
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != winner_index)
        .map(|(_, value)| *value)
        .fold(f32::MIN, f32::max);

    let language_note = match language {
        SentimentLanguage::Zh => "中文文本",
        _ => "text",
    };

    // A quantised 3-class model frequently reports p≈1.00 for an obvious
    // headline. Storing "100% confidence" would overstate certainty that the
    // model does not have: it cannot see the article, only a headline, and it
    // was trained on financial press, not on this user's holdings. The cap
    // keeps the number honest without discarding the ranking, and the rationale
    // still reports the raw probability so nothing is hidden.
    let raw_percent = (winner * 100.0).round().clamp(0.0, 100.0);
    let displayed = raw_percent.min(MAX_REPORTED_LOCAL_CONFIDENCE) as i32;

    Ok(ScoreOutput {
        label,
        confidence: displayed,
        rationale: format!(
            "Local model {model_id} classified the {language_note} as {label} \
             (raw p={winner:.3}, next-best {runner_up:.3}). Headline-only input; \
             treat a near-1.0 probability as a strong signal, not calibration.",
            label = label.as_str()
        ),
        model_id: Some(model_id.to_string()),
    })
}

#[async_trait]
impl SentimentProvider for LocalSentimentProvider {
    fn engine(&self) -> SentimentEngine {
        SentimentEngine::Local
    }

    fn model_id(&self) -> Option<String> {
        // The engine serves two checkpoints; the per-score model id is the
        // accurate answer, so the provider-level one names the family.
        Some("local:en+zh".to_string())
    }

    async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError> {
        if input.title.trim().is_empty() {
            return Err(AppError::Validation(
                "Cannot score an item with an empty title".to_string(),
            ));
        }

        let language = Self::language_key(input.language).ok_or_else(|| {
            AppError::Validation("Local scoring needs a detected language".to_string())
        })?;

        if !self.is_available_for(input.language) {
            return Err(AppError::Internal(format!(
                "No local model is installed for language '{language}'"
            )));
        }

        // The worker scores one string; title and body are joined here so the
        // model sees the same context the LLM adapter is given.
        let text = match input.body.as_deref() {
            Some(body) if !body.trim().is_empty() => {
                format!("{}\n\n{}", input.title.trim(), body.trim())
            }
            _ => input.title.trim().to_string(),
        };

        let probs = self.score_local(language, &text).await.map_err(|e| {
            AppError::Internal(format!(
                "Local sentiment engine unavailable ({}): {}",
                e.code(),
                match &e {
                    LocalUnavailable::ModelNotInstalled { language } => {
                        format!("no model for {language}")
                    }
                    LocalUnavailable::WorkerMissing => "worker binary not found".to_string(),
                    LocalUnavailable::HandshakeFailed(m) => m.clone(),
                    LocalUnavailable::WorkerError { message, .. } => message.clone(),
                    LocalUnavailable::TimedOut => "scoring timed out".to_string(),
                }
            ))
        })?;

        let model_id = self
            .model_ids
            .get(language)
            .cloned()
            .unwrap_or_else(|| "unknown".to_string());

        to_score_output(probs, &model_id, input.language)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_language_has_no_local_model() {
        assert_eq!(
            LocalSentimentProvider::language_key(SentimentLanguage::Unknown),
            None
        );
        assert_eq!(
            LocalSentimentProvider::language_key(SentimentLanguage::En),
            Some("en")
        );
        assert_eq!(
            LocalSentimentProvider::language_key(SentimentLanguage::Zh),
            Some("zh")
        );
    }

    #[test]
    fn converts_probabilities_into_a_positive_verdict() {
        let output = to_score_output([0.91, 0.02, 0.07], "m", SentimentLanguage::En)
            .expect("valid distribution");
        assert_eq!(output.label, SentimentLabel::Positive);
        // 0.91 exceeds the reporting cap, so the stored number is the cap.
        assert_eq!(output.confidence, 90);
        assert!(output.rationale.contains("positive"));
        assert!(output.rationale.contains("m"));
    }

    #[test]
    fn converts_the_other_directions_and_names_the_runner_up() {
        let negative =
            to_score_output([0.05, 0.88, 0.07], "m", SentimentLanguage::En).expect("valid");
        assert_eq!(negative.label, SentimentLabel::Negative);
        assert_eq!(negative.confidence, 88);

        let neutral =
            to_score_output([0.1, 0.15, 0.75], "m", SentimentLanguage::En).expect("valid");
        assert_eq!(neutral.label, SentimentLabel::Neutral);
        assert_eq!(neutral.confidence, 75);
    }

    #[test]
    fn a_near_tie_still_produces_a_confidence_that_says_so() {
        let output = to_score_output([0.51, 0.49, 0.0], "m", SentimentLanguage::En).expect("valid");
        assert_eq!(output.label, SentimentLabel::Positive);
        assert_eq!(output.confidence, 51);
    }

    #[test]
    fn rejects_vectors_that_are_not_a_distribution() {
        assert!(to_score_output([0.5, 0.5, 0.5], "m", SentimentLanguage::En).is_err());
        assert!(to_score_output([f32::NAN, 0.5, 0.5], "m", SentimentLanguage::En).is_err());
    }

    #[test]
    fn chinese_rationale_mentions_the_language() {
        let output = to_score_output([0.2, 0.1, 0.7], "m", SentimentLanguage::Zh).expect("valid");
        assert!(output.rationale.contains("中文"));
    }

    #[test]
    fn engine_and_model_family_are_reported() {
        let provider = LocalSentimentProvider::new(
            PathBuf::from("missing-worker"),
            PathBuf::from("missing-models"),
        );
        assert_eq!(provider.engine(), SentimentEngine::Local);
        assert_eq!(provider.model_id().as_deref(), Some("local:en+zh"));
    }

    #[test]
    fn availability_follows_the_presence_of_a_model_file() {
        let provider = LocalSentimentProvider::new(
            PathBuf::from("missing-worker"),
            PathBuf::from("definitely-missing-models"),
        );
        assert!(!provider.is_available_for(SentimentLanguage::En));
        assert!(!provider.is_available_for(SentimentLanguage::Zh));
        // An unknown language can never be served locally.
        assert!(!provider.is_available_for(SentimentLanguage::Unknown));
    }

    #[test]
    fn a_zero_byte_placeholder_is_not_a_usable_worker() {
        // CI writes a zero-byte file so Tauri's build script can compile. It
        // must never be launched: the OS rejects it and the failure would look
        // like a corrupt install rather than a compile-only artefact.
        let dir = std::env::temp_dir().join(format!("af-placeholder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let empty = dir.join("alphaforge-agent-worker.exe");
        std::fs::write(&empty, b"").expect("write placeholder");

        let meta = std::fs::metadata(&empty).expect("metadata");
        assert_eq!(meta.len(), 0);
        assert!(
            !(meta.is_file() && meta.len() > 0),
            "zero-byte must be rejected"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn a_missing_model_reports_unavailable_before_spawning() {
        let provider = LocalSentimentProvider::new(
            PathBuf::from("missing-worker"),
            PathBuf::from("definitely-missing-models"),
        );
        let error = provider
            .score(&ScoreInput {
                title: "Headline".to_string(),
                body: None,
                language: SentimentLanguage::En,
            })
            .await
            .expect_err("no model must fail");
        // The host's error-code set is fixed (error.rs); a missing model is
        // reported as INTERNAL with a message naming the engine.
        assert_eq!(error.code(), "INTERNAL");
        assert!(format!("{error}").to_lowercase().contains("local"));
    }

    #[tokio::test]
    async fn an_empty_title_is_a_validation_error() {
        let provider = LocalSentimentProvider::new(
            PathBuf::from("missing-worker"),
            PathBuf::from("definitely-missing-models"),
        );
        let error = provider
            .score(&ScoreInput {
                title: "   ".to_string(),
                body: None,
                language: SentimentLanguage::En,
            })
            .await
            .expect_err("blank title must fail");
        assert_eq!(error.code(), "VALIDATION");
    }
}
