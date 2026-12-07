// Local sentiment inference for the supervised worker.
//
// This module is the reason sentiment scoring has a subprocess at all: it links
// ONNX Runtime in, which must not reach the Tauri host (ADR-0010). The worker
// owns the model files, the tokenizer, and the inference session; the host only
// ever sees `[positive, negative, neutral]` probabilities.
//
// Two decisions worth stating up front:
//
//  * The label order of the underlying checkpoints is NOT trusted. The English
//    model is `[negative, neutral, positive]`, the Chinese model is
//    `[positive, neutral, negative]`. Remapping from each `config.json` is
//    mandatory; guessing would invert every verdict for one language while
//    still looking plausible.
//  * Every failure is per-request. A missing or corrupt model returns a
//    `SentimentError` for that item, so one bad import degrades one row instead
//    of killing the worker and with it the whole capture run.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::session::Session;
use ort::value::Tensor;
use tokenizers::from_json_file;
use tokenizers::pipeline::{EncodeOptions, Tokenizer};
use tracing::{debug, warn};

use crate::model_manifest::ModelManifest;

/// Model inputs/outputs this implementation requires. Anything else means the
/// downloaded artefact is not the model the manifest promised.
const INPUT_IDS: &str = "input_ids";
const ATTENTION_MASK: &str = "attention_mask";
const LOGITS: &str = "logits";

/// Upper bound on tokens per request. Matches the models' `max_position_embeddings`
/// minus the two special tokens; going over would silently truncate inside the
/// tokenizer and score text the caller never intended to be cut.
pub const MAX_TOKENS: usize = 510;

/// Everything that can go wrong while scoring one item.
#[derive(Debug)]
pub enum InferenceError {
    /// No model is installed for this language. Recoverable: the host falls
    /// back to the LLM engine.
    ModelNotInstalled { language: String },
    /// The model exists but could not be prepared.
    LoadFailed(String),
    /// Tokenisation or tensor construction failed.
    PreprocessFailed(String),
    /// The session ran but the output shape is not three-way classification.
    BadOutput(String),
    /// Text was empty or produced no tokens.
    EmptyInput,
}

impl InferenceError {
    /// Stable code the host can branch on without parsing messages.
    pub fn code(&self) -> &'static str {
        match self {
            InferenceError::ModelNotInstalled { .. } => "model_not_installed",
            InferenceError::LoadFailed(_) => "model_load_failed",
            InferenceError::PreprocessFailed(_) => "preprocess_failed",
            InferenceError::BadOutput(_) => "bad_output",
            InferenceError::EmptyInput => "empty_input",
        }
    }

    pub fn message(&self) -> String {
        match self {
            InferenceError::ModelNotInstalled { language } => {
                format!("No local sentiment model is installed for language '{language}'")
            }
            InferenceError::LoadFailed(m)
            | InferenceError::PreprocessFailed(m)
            | InferenceError::BadOutput(m) => m.clone(),
            InferenceError::EmptyInput => "The text produced no tokens".to_string(),
        }
    }
}

/// A classification result in the fixed `[positive, negative, neutral]` order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SentimentProbs {
    pub probs: [f32; 3],
}

impl SentimentProbs {
    /// Rejects vectors that are not a distribution. A model that emits NaN or
    /// an unnormalised vector is broken, and storing a label derived from it
    /// would be worse than reporting the failure.
    fn validate(self) -> Result<Self, InferenceError> {
        if self.probs.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(InferenceError::BadOutput(
                "Model produced a non-finite or negative probability".to_string(),
            ));
        }
        let sum: f32 = self.probs.iter().sum();
        if (sum - 1.0).abs() > 1e-3 {
            return Err(InferenceError::BadOutput(format!(
                "Model probabilities sum to {sum}, not 1"
            )));
        }
        Ok(self)
    }
}

/// Softmax over three logits, in the model's native order.
fn softmax3(logits: [f32; 3]) -> [f32; 3] {
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps = logits.map(|v| (v - max).exp());
    let sum: f32 = exps.iter().sum();
    exps.map(|e| e / sum)
}

/// Maps a model's native label order onto `[positive, negative, neutral]`.
///
/// `native` holds the label name for each output index as declared by the
/// checkpoint's `config.json`. This is a pure function so the mapping is
/// testable without a model file, which matters because a silent inversion here
/// produces confident, wrong scores.
pub fn remap_to_canonical(native: &[String], probs: [f32; 3]) -> Result<[f32; 3], InferenceError> {
    if native.len() != 3 {
        return Err(InferenceError::BadOutput(format!(
            "Expected 3 labels, model declared {}",
            native.len()
        )));
    }
    let mut out = [0.0f32; 3];
    for (index, label) in native.iter().enumerate() {
        let slot = match label.as_str() {
            "positive" => 0,
            "negative" => 1,
            "neutral" => 2,
            other => {
                return Err(InferenceError::BadOutput(format!(
                    "Model declared an unknown label '{other}'"
                )))
            }
        };
        // A duplicated label would leave one slot at zero and silently produce a
        // probability vector that is not a permutation of the model's output.
        if out[slot] != 0.0 {
            return Err(InferenceError::BadOutput(format!(
                "Model declared the label '{label}' more than once"
            )));
        }
        out[slot] = probs[index];
    }
    Ok(out)
}

/// One loaded model, ready to score text.
struct LoadedModel {
    session: Session,
    tokenizer: Tokenizer,
    /// Label names in the model's native output order.
    native_labels: Vec<String>,
}

/// Holds at most one loaded session per language.
///
/// Sessions are expensive to build (model parse + graph optimisation), so they
/// are cached for the life of the worker process. `MAX_CACHED_LANGUAGES` bounds
/// memory: loading every language's model would cost hundreds of megabytes.
pub struct LocalSentimentEngine {
    models_dir: PathBuf,
    manifest: ModelManifest,
    loaded: HashMap<String, LoadedModel>,
    /// ONNX Runtime environment. Held for the engine's lifetime because every
    /// `Session` is created against it and must not outlive it.
    environment: ort::environment::Environment,
}

/// Two languages are supported; the cap exists so a future language list cannot
/// quietly grow memory without a decision.
const MAX_CACHED_LANGUAGES: usize = 2;

impl LocalSentimentEngine {
    pub fn new(models_dir: impl Into<PathBuf>, manifest: ModelManifest) -> Self {
        // `init()` is idempotent and cheap once an environment exists; the
        // fallback keeps the engine constructible in tests that never score.
        let environment = ort::init()
            .with_name("alphaforge-local-sentiment")
            .build()
            .unwrap_or_else(|_| {
                ort::init()
                    .with_name("alphaforge-local-sentiment-fallback")
                    .build()
                    .expect("ONNX Runtime environment is required for local scoring")
            });
        Self {
            models_dir: models_dir.into(),
            manifest,
            loaded: HashMap::new(),
            environment,
        }
    }

    /// Languages that have both a manifest entry and a model file on disk.
    pub fn installed_languages(&self) -> Vec<String> {
        self.manifest
            .models
            .keys()
            .filter(|language| self.model_path(language).is_file())
            .cloned()
            .collect()
    }

    fn model_path(&self, language: &str) -> PathBuf {
        self.models_dir.join(format!("{language}.onnx"))
    }

    fn tokenizer_path(&self, language: &str) -> PathBuf {
        self.models_dir.join(format!("{language}.tokenizer.json"))
    }

    /// Scores one piece of text.
    pub fn score(&mut self, language: &str, text: &str) -> Result<SentimentProbs, InferenceError> {
        if text.trim().is_empty() {
            return Err(InferenceError::EmptyInput);
        }
        self.ensure_loaded(language)?;
        let model = self
            .loaded
            .get_mut(language)
            .ok_or_else(|| InferenceError::LoadFailed("Model unloaded after load".to_string()))?;

        let encoding = model
            .tokenizer
            .encode(text, &EncodeOptions::default())
            .wait()
            .map_err(|e| InferenceError::PreprocessFailed(format!("Tokenisation failed: {e}")))?
            .into_iter()
            .next()
            .ok_or(InferenceError::EmptyInput)?;

        let ids: Vec<i64> = encoding
            .ids()
            .iter()
            .take(MAX_TOKENS)
            .map(|token| token.id() as i64)
            .collect();
        let len = ids.len();
        if len == 0 {
            return Err(InferenceError::EmptyInput);
        }
        let mask = vec![1i64; len];

        let ids_tensor = Tensor::from_array((vec![1usize, len], ids))
            .map_err(|e| InferenceError::PreprocessFailed(format!("Input tensor failed: {e}")))?;
        let mask_tensor = Tensor::from_array((vec![1usize, len], mask))
            .map_err(|e| InferenceError::PreprocessFailed(format!("Mask tensor failed: {e}")))?;

        let outputs = model
            .session
            .run(ort::inputs![
                INPUT_IDS => ids_tensor,
                ATTENTION_MASK => mask_tensor
            ])
            .map_err(|e| InferenceError::LoadFailed(format!("Inference failed: {e}")))?;

        let logits_value = outputs
            .get(LOGITS)
            .ok_or_else(|| InferenceError::BadOutput("Model produced no logits".to_string()))?;
        let array = logits_value
            .try_extract_array::<f32>()
            .map_err(|e| InferenceError::BadOutput(format!("Logits not f32: {e}")))?;

        let shape = array.shape();
        let values = array
            .as_slice()
            .ok_or_else(|| InferenceError::BadOutput("Logits not contiguous".to_string()))?;
        // Sequence classification: [batch=1, labels=3].
        if shape.len() != 2 || shape[0] != 1 || shape[1] != 3 {
            return Err(InferenceError::BadOutput(format!(
                "Expected logits shaped [1, 3], got {shape:?}"
            )));
        }

        let native = softmax3([values[0], values[1], values[2]]);
        let canonical = remap_to_canonical(&model.native_labels, native)?;
        SentimentProbs { probs: canonical }.validate()
    }

    fn ensure_loaded(&mut self, language: &str) -> Result<(), InferenceError> {
        if self.loaded.contains_key(language) {
            return Ok(());
        }
        if self.loaded.len() >= MAX_CACHED_LANGUAGES {
            // Evict rather than grow without bound; the next request reloads.
            warn!(
                cached = self.loaded.len(),
                "Evicting a cached sentiment model to stay within the memory cap"
            );
            self.loaded.clear();
        }

        let spec = self.manifest.models.get(language).ok_or_else(|| {
            InferenceError::ModelNotInstalled {
                language: language.to_string(),
            }
        })?;

        let model_path = self.model_path(language);
        let tokenizer_path = self.tokenizer_path(language);
        if !model_path.is_file() || !tokenizer_path.is_file() {
            return Err(InferenceError::ModelNotInstalled {
                language: language.to_string(),
            });
        }

        // Built step by step rather than chained: `ort`'s error type is generic
        // over the builder, so `and_then` cannot unify the intermediate types.
        let builder = Session::builder(&self.environment)
            .map_err(|e| InferenceError::LoadFailed(format!("Session builder failed: {e}")))?;
        let mut builder = builder
            .with_intra_threads(1)
            .map_err(|e| InferenceError::LoadFailed(format!("Thread config failed: {e}")))?;
        let session = builder
            .commit_from_file(&model_path)
            .map_err(|e| InferenceError::LoadFailed(format!("Model could not be loaded: {e}")))?;

        let tokenizer = from_json_file(&tokenizer_path).map_err(|e| {
            InferenceError::LoadFailed(format!("Tokenizer could not be loaded: {e}"))
        })?;

        debug!(language, model = %spec.model_id, "Loaded local sentiment model");
        self.loaded.insert(
            language.to_string(),
            LoadedModel {
                session,
                tokenizer,
                native_labels: spec.labels.clone(),
            },
        );
        Ok(())
    }

    /// The checkpoint id for a language, used to label a stored score.
    pub fn model_id(&self, language: &str) -> Option<&str> {
        self.manifest
            .models
            .get(language)
            .map(|s| s.model_id.as_str())
    }
}

/// Validates a model directory without loading a session, so the host's
/// health check can answer "is local scoring usable" cheaply.
pub fn check_models(models_dir: &Path, manifest: &ModelManifest) -> Vec<missing_model::Missing> {
    let mut missing = Vec::new();
    for (language, spec) in &manifest.models {
        let model = models_dir.join(format!("{language}.onnx"));
        let tokenizer = models_dir.join(format!("{language}.tokenizer.json"));

        if !model.is_file() {
            missing.push(missing_model::Missing {
                language: language.clone(),
                model_id: spec.model_id.clone(),
                reason: "model file is absent".to_string(),
            });
            continue;
        }
        if !tokenizer.is_file() {
            missing.push(missing_model::Missing {
                language: language.clone(),
                model_id: spec.model_id.clone(),
                reason: "tokenizer file is absent".to_string(),
            });
            continue;
        }

        // Presence is not enough: a truncated download, a different export, or
        // a file that happens to share the name would load and then either fail
        // inside ONNX Runtime or score with weights nobody verified. The
        // manifest pins a digest, so compare against it and report a mismatch
        // the same way as a missing file.
        let expected = spec.source.expected_sha256();
        match file_sha256(&model) {
            Ok(actual) if actual.eq_ignore_ascii_case(expected) => {}
            Ok(actual) => missing.push(missing_model::Missing {
                language: language.clone(),
                model_id: spec.model_id.clone(),
                reason: format!(
                    "model digest mismatch: expected {expected}, got {actual};                      re-export with scripts/export-sentiment-onnx.py"
                ),
            }),
            Err(error) => missing.push(missing_model::Missing {
                language: language.clone(),
                model_id: spec.model_id.clone(),
                reason: error,
            }),
        }
    }
    missing
}

/// Hex SHA-256 of a file, streamed so a 400 MB artefact is not held in memory.
fn file_sha256(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let mut file =
        std::fs::File::open(path).map_err(|e| format!("model file could not be read: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| format!("model file could not be read: {e}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub mod missing_model {
    /// One language whose model cannot be used, with the reason.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Missing {
        pub language: String,
        pub model_id: String,
        pub reason: String,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_manifest::ModelSource;

    fn labels(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn remaps_when_the_model_order_matches_canonical() {
        let mapped = remap_to_canonical(
            &labels(&["positive", "negative", "neutral"]),
            [0.7, 0.2, 0.1],
        )
        .expect("valid mapping");
        assert_eq!(mapped, [0.7, 0.2, 0.1]);
    }

    #[test]
    fn remaps_the_english_checkpoint_order() {
        // distilroberta-financial declares [negative, neutral, positive].
        let mapped = remap_to_canonical(
            &labels(&["negative", "neutral", "positive"]),
            [0.8, 0.15, 0.05],
        )
        .expect("valid mapping");
        // positive=0.05 (from index 2), negative=0.8 (from index 0), neutral=0.15
        assert_eq!(mapped, [0.05, 0.8, 0.15]);
    }

    #[test]
    fn remaps_the_chinese_checkpoint_order() {
        // bardsai zh declares [positive, neutral, negative].
        let mapped = remap_to_canonical(
            &labels(&["positive", "neutral", "negative"]),
            [0.9, 0.08, 0.02],
        )
        .expect("valid mapping");
        assert_eq!(mapped, [0.9, 0.02, 0.08]);
    }

    #[test]
    fn rejects_unknown_duplicate_or_wrong_arity_labels() {
        assert!(remap_to_canonical(
            &labels(&["bullish", "neutral", "negative"]),
            [0.3, 0.3, 0.4]
        )
        .is_err());
        assert!(remap_to_canonical(
            &labels(&["positive", "positive", "neutral"]),
            [0.3, 0.3, 0.4]
        )
        .is_err());
        assert!(remap_to_canonical(&labels(&["positive", "neutral"]), [0.5, 0.5, 0.0]).is_err());
    }

    #[test]
    fn softmax_is_normalised_and_order_preserving() {
        let probs = softmax3([-2.0, 5.0, 0.5]);
        assert!((probs.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        assert!(probs[1] > probs[2] && probs[2] > probs[0]);
    }

    #[test]
    fn rejects_non_distributions() {
        assert!(SentimentProbs {
            probs: [0.5, 0.5, 0.5]
        }
        .validate()
        .is_err());
        assert!(SentimentProbs {
            probs: [f32::NAN, 0.5, 0.5]
        }
        .validate()
        .is_err());
        assert!(SentimentProbs {
            probs: [-0.1, 0.6, 0.5]
        }
        .validate()
        .is_err());
        assert!(SentimentProbs {
            probs: [0.5, 0.3, 0.2]
        }
        .validate()
        .is_ok());
    }

    #[test]
    fn empty_text_is_rejected_before_loading_a_model() {
        let manifest = ModelManifest::default();
        let mut engine = LocalSentimentEngine::new("does-not-exist", manifest);
        assert!(matches!(
            engine.score("en", "   "),
            Err(InferenceError::EmptyInput)
        ));
    }

    #[test]
    fn a_language_without_a_manifest_entry_is_reported_as_not_installed() {
        let manifest = ModelManifest::default();
        let mut engine = LocalSentimentEngine::new("does-not-exist", manifest);
        match engine.score("de", "Gewinne steigen") {
            Err(InferenceError::ModelNotInstalled { language }) => assert_eq!(language, "de"),
            other => panic!("expected ModelNotInstalled, got {other:?}"),
        }
    }

    #[test]
    fn a_present_file_with_the_wrong_digest_is_reported_not_loaded() {
        // Presence alone is not acceptance: an unverified export must be
        // refused with a message that names the fix.
        use sha2::{Digest, Sha256};

        let dir = std::env::temp_dir().join(format!("af-digest-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("en.onnx"), b"not a real model").unwrap();
        std::fs::write(dir.join("en.tokenizer.json"), b"{}").unwrap();

        let missing = check_models(&dir, &ModelManifest::default());
        let en = missing
            .iter()
            .find(|m| m.language == "en")
            .expect("a mismatched model must be reported");
        assert!(en.reason.contains("digest mismatch"), "got: {}", en.reason);
        assert!(
            en.reason.contains("export-sentiment-onnx"),
            "must name the fix"
        );

        // And a file whose digest does match is not reported.
        let digest = format!("{:x}", Sha256::digest(b"not a real model"));
        let mut manifest = ModelManifest::default();
        manifest.models.get_mut("en").unwrap().source =
            ModelSource::ExportedLocally { sha256: digest };
        let missing = check_models(&dir, &manifest);
        assert!(
            !missing.iter().any(|m| m.language == "en"),
            "a matching digest must pass"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn instability_reports_every_missing_file() {
        let manifest = ModelManifest::default();
        let missing = check_models(Path::new("does-not-exist"), &manifest);
        assert_eq!(missing.len(), manifest.models.len());
        assert!(missing.iter().all(|m| m.reason.contains("absent")));
    }
}
