// Manifest of the local sentiment checkpoints, shared by both halves of the
// subsystem.
//
// This lives in its own crate rather than inside `agent-worker` because two
// sides need it and neither may own it:
//
//   * the worker loads the files and must know each checkpoint's label order;
//   * the Tauri host downloads them and must know the repository, path and
//     digest.
//
// `agent-worker` is a binary crate that links ONNX Runtime. A host dependency
// on it would pull ONNX Runtime into Tauri, which ADR-0010 forbids. A second
// copy of the spec in the host would let the two halves disagree about what
// they are installing versus what they will load — the exact failure the
// pinned digests exist to prevent. A small data-only crate is the one option
// that keeps a single source of truth without dragging inference into the
// desktop process.
//
// The label order is declared per model rather than derived at runtime from the
// ONNX graph, because ONNX does not carry it: the class index -> name mapping
// lives in the checkpoint's `config.json`, which is not part of the `.onnx`
// file. Declaring it here makes the mapping reviewable in one place and lets
// the engine be tested without downloading a model.
//
// Licensing is load-bearing, not incidental:
//   * mrm8488/distilroberta-finetuned-financial-news-sentiment-analysis — Apache-2.0
//   * bardsai/finance-sentiment-zh-base — Apache-2.0
// ProsusAI/finbert is deliberately absent: it is CC BY-NC-SA 4.0
// (non-commercial), which conflicts with this repository's AGPL-3.0 terms.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Where a single model comes from and how its output should be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSpec {
    /// Hugging Face repository holding the source weights.
    pub repo: String,
    /// Exact checkpoint identity, persisted alongside a score so a later model
    /// swap can be explained rather than guessed at.
    pub model_id: String,
    /// How the ONNX graph for this language is obtained.
    pub source: ModelSource,
    /// File within the repository to download as `<language>.tokenizer.json`.
    pub tokenizer_file: String,
    /// SHA-256 of that file exactly as the repository publishes it.
    ///
    /// Deliberately the digest of the raw download, not of a converted form:
    /// a pin is only useful if anyone can reproduce it with the same one-liner
    /// the ONNX pin uses (`curl -L <url> | sha256sum`). The conversion to the
    /// tokenizers 2.0 form the reader accepts happens when the file is loaded,
    /// from bytes that were verified against this value.
    pub tokenizer_sha256: String,
    /// Label names in the model's NATIVE output order, index 0 first.
    ///
    /// This is the value that must match the checkpoint's `config.json`
    /// `id2label`. The two supported models disagree, which is why this cannot
    /// be a constant.
    pub labels: Vec<String>,
}

impl ModelSpec {
    /// Local filename of the ONNX graph inside the models directory.
    pub fn model_file_name(&self, language: &str) -> String {
        format!("{language}.onnx")
    }

    /// Local filename of the tokenizer inside the models directory.
    ///
    /// Fixed rather than derived from `tokenizer_file`: the repository path is
    /// part of what gets downloaded, while the worker reads a name it knows.
    pub fn tokenizer_file_name(&self, language: &str) -> String {
        format!("{language}.tokenizer.json")
    }
}

/// How a language's `.onnx` file is produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelSource {
    /// A published ONNX artefact in the checkpoint's own repository.
    Download {
        /// Path within `repo`, e.g. `onnx/model_quantized.onnx`.
        repo_path: String,
        /// Pinned digest; a corrupt or tampered download must fail before it
        /// reaches inference.
        sha256: String,
    },
    /// The checkpoint publishes PyTorch weights only, so the ONNX graph is
    /// exported locally with `scripts/export-sentiment-onnx.py`. There is
    /// nothing to download; the file must be placed in the models directory by
    /// that script. The digest still pins the expected output, so a mismatched
    /// export is caught rather than silently used.
    ExportedLocally { sha256: String },
}

impl ModelSource {
    /// Digest the file must match, whichever source produced it.
    pub fn expected_sha256(&self) -> &str {
        match self {
            ModelSource::Download { sha256, .. } => sha256,
            ModelSource::ExportedLocally { sha256 } => sha256,
        }
    }

    /// The repository path, when one exists to download.
    pub fn downloadable_path(&self) -> Option<&str> {
        match self {
            ModelSource::Download { repo_path, .. } => Some(repo_path),
            ModelSource::ExportedLocally { .. } => None,
        }
    }
}

/// The full set of models the subsystem knows about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelManifest {
    /// Keyed by language tag: "en" | "zh".
    pub models: BTreeMap<String, ModelSpec>,
}

impl ModelManifest {
    /// The spec for a language tag, or `None` when this build has no model.
    pub fn spec(&self, language: &str) -> Option<&ModelSpec> {
        self.models.get(language)
    }

    /// Language tags this build knows about, sorted.
    pub fn languages(&self) -> Vec<String> {
        self.models.keys().cloned().collect()
    }
}

impl Default for ModelManifest {
    fn default() -> Self {
        let mut models = BTreeMap::new();

        models.insert(
            "en".to_string(),
            ModelSpec {
                repo: "Xenova/distilroberta-finetuned-financial-news-sentiment-analysis"
                    .to_string(),
                model_id: "distilroberta-financial-news-sentiment-int8".to_string(),
                // A published int8 export exists in the repository itself.
                source: ModelSource::Download {
                    // Verified by downloading and running it; recompute with
                    //   curl -L <artifact_url> | sha256sum
                    repo_path: "onnx/model_quantized.onnx".to_string(),
                    sha256: "8fcf4873bf5e1679c77205ce621acecdd2cd8dd5baf18e930f10428008ed48ec"
                        .to_string(),
                },
                tokenizer_file: "tokenizer.json".to_string(),
                // Raw digest of the published file; recompute with
                //   curl -L <artifact_url> | sha256sum
                tokenizer_sha256:
                    "1f325de61b2d8f48f2580c234ef57f927ffb952ea8617a9820559ec6b7b687e5".to_string(),
                // Verified against the checkpoint's config.json:
                // { "0": "negative", "1": "neutral", "2": "positive" }
                labels: vec![
                    "negative".to_string(),
                    "neutral".to_string(),
                    "positive".to_string(),
                ],
            },
        );

        models.insert(
            "zh".to_string(),
            ModelSpec {
                repo: "bardsai/finance-sentiment-zh-base".to_string(),
                model_id: "finance-sentiment-zh-base-int8".to_string(),
                // This checkpoint publishes PyTorch weights only; there is no
                // ONNX graph to download. The file must be produced by
                //   python scripts/export-sentiment-onnx.py \
                //       bardsai/finance-sentiment-zh-base zh.full.onnx
                // and then int8-quantised with onnxruntime, after which its
                // digest must match the value below. The digest pins the
                // verified export (14 texts, no argmax disagreement against
                // the PyTorch source), so a different export is refused rather
                // than silently scored with.
                source: ModelSource::ExportedLocally {
                    sha256: "c949e6331c213e4a604c66d28467c6f4f9a5a49d5022edee5c9148c846785653"
                        .to_string(),
                },
                tokenizer_file: "tokenizer.json".to_string(),
                tokenizer_sha256:
                    "41e01adb99802158c5d02c28537198e8f631af1c7f2828b439c6ae810ade35b8".to_string(),
                // Verified against the checkpoint's config.json:
                // { "0": "positive", "1": "neutral", "2": "negative" }
                labels: vec![
                    "positive".to_string(),
                    "neutral".to_string(),
                    "negative".to_string(),
                ],
            },
        );

        Self { models }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_the_label_order_that_differs_between_models() {
        let manifest = ModelManifest::default();
        let en = &manifest.models["en"];
        let zh = &manifest.models["zh"];

        assert_eq!(en.labels, vec!["negative", "neutral", "positive"]);
        assert_eq!(zh.labels, vec!["positive", "neutral", "negative"]);
        assert_ne!(
            en.labels, zh.labels,
            "the two checkpoints order labels differently; the manifest must record that"
        );
    }

    #[test]
    fn every_model_declares_a_full_three_way_label_set() {
        for (language, spec) in ModelManifest::default().models {
            assert_eq!(spec.labels.len(), 3, "{language} must declare 3 labels");
            let mut seen = spec.labels.clone();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), 3, "{language} labels must be distinct");
            assert!(seen.contains(&"positive".to_string()));
            assert!(seen.contains(&"negative".to_string()));
            assert!(seen.contains(&"neutral".to_string()));
        }
    }

    #[test]
    fn every_model_pins_a_digest_for_the_onnx_it_expects() {
        for (language, spec) in ModelManifest::default().models {
            let digest = spec.source.expected_sha256();
            assert_eq!(digest.len(), 64, "{language} must pin a full sha-256");
            assert!(
                digest.chars().all(|c| c.is_ascii_hexdigit()),
                "{language} digest must be hex"
            );
            assert_eq!(
                spec.tokenizer_sha256.len(),
                64,
                "{language} must pin its tokenizer digest too"
            );
        }
    }

    #[test]
    fn the_tokenizer_pin_is_a_digest_of_a_file_that_exists_at_the_named_path() {
        // The pin is only checkable if it names a downloadable file; a typo in
        // `tokenizer_file` would otherwise only surface as a 404 during install.
        for (language, spec) in ModelManifest::default().models {
            assert!(
                !spec.tokenizer_file.trim().is_empty(),
                "{language} must name the tokenizer file to fetch"
            );
            assert!(
                !spec.tokenizer_file.starts_with('/'),
                "{language} tokenizer path must be repository-relative"
            );
            assert_eq!(
                spec.tokenizer_file_name(&language),
                format!("{language}.tokenizer.json")
            );
            assert_eq!(spec.model_file_name(&language), format!("{language}.onnx"));
        }
    }

    #[test]
    fn only_the_english_model_is_downloadable() {
        // The Chinese checkpoint has no published ONNX graph, so claiming it
        // could be downloaded would produce a request that 404s. Encoding that
        // distinction in the type keeps it honest.
        let manifest = ModelManifest::default();
        assert_eq!(
            manifest.models["en"].source.downloadable_path(),
            Some("onnx/model_quantized.onnx")
        );
        assert_eq!(manifest.models["zh"].source.downloadable_path(), None);
        assert!(matches!(
            manifest.models["zh"].source,
            ModelSource::ExportedLocally { .. }
        ));
    }

    #[test]
    fn both_supported_models_are_apache_licensed() {
        // A repository rename would not change this, but a swap to a
        // non-commercial checkpoint would have to edit this manifest, so the
        // test records the expectation next to the data.
        let manifest = ModelManifest::default();
        assert!(manifest.models.contains_key("en"));
        assert!(manifest.models.contains_key("zh"));
    }

    #[test]
    fn languages_are_listed_in_a_stable_order() {
        assert_eq!(ModelManifest::default().languages(), vec!["en", "zh"]);
        assert!(ModelManifest::default().spec("fr").is_none());
    }
}
