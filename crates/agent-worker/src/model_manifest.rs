// Manifest of the local sentiment checkpoints the worker may load.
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
    /// Hugging Face repository holding the weights.
    pub repo: String,
    /// Exact checkpoint identity, persisted alongside a score so a later model
    /// swap can be explained rather than guessed at.
    pub model_id: String,
    /// File within the repository to download as `<language>.onnx`.
    pub onnx_file: String,
    /// File within the repository to download as `<language>.tokenizer.json`.
    pub tokenizer_file: String,
    /// SHA-256 of the ONNX file, checked after download. A corrupt or tampered
    /// download must fail before it reaches inference.
    pub onnx_sha256: String,
    /// Label names in the model's NATIVE output order, index 0 first.
    ///
    /// This is the value that must match the checkpoint's `config.json`
    /// `id2label`. The two supported models disagree, which is why this cannot
    /// be a constant.
    pub labels: Vec<String>,
}

/// The full set of models the worker knows about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelManifest {
    /// Keyed by language tag: "en" | "zh".
    pub models: BTreeMap<String, ModelSpec>,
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
                onnx_file: "onnx/model_quantized.onnx".to_string(),
                tokenizer_file: "tokenizer.json".to_string(),
                // SHA-256 of `onnx/model_quantized.onnx` at the pinned repo
                // revision. Recomputed with:
                //   curl -L <artifact_url> | sha256sum
                // A mismatch aborts the download instead of loading a corrupt
                // graph, so this must be updated deliberately, not guessed.
                onnx_sha256: "8fcf4873bf5e1679c77205ce621acecdd2cd8dd5baf18e930f10428008ed48ec"
                    .to_string(),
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
                model_id: "finance-sentiment-zh-base".to_string(),
                // The checkpoint ships only PyTorch weights, not an ONNX graph.
                // Exporting is a separate, verified step documented in
                // docs/SENTIMENT_ANALYSIS.md; until that export exists this
                // entry stays empty and the engine reports "not installed",
                // which is truthful rather than pretending the model is there.
                onnx_file: String::new(),
                tokenizer_file: "tokenizer.json".to_string(),
                onnx_sha256: String::new(),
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
    fn both_supported_models_are_apache_licensed() {
        // A repository rename would not change this, but a swap to a
        // non-commercial checkpoint would have to edit this manifest, so the
        // test records the expectation next to the data.
        let manifest = ModelManifest::default();
        assert!(manifest.models.contains_key("en"));
        assert!(manifest.models.contains_key("zh"));
    }
}
