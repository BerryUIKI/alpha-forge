// Sentiment scoring adapters.
//
// `NewsProvider` answers "what narrative exists". `SentimentProvider` answers
// "how does this read". They are separate traits because their lifetimes,
// failure modes, and cost profiles differ: news fetch is network-bound and
// cacheable, scoring is model-bound and metered.
//
// Phase 1 registers `LlmSentimentProvider` (cloud, works for English and
// Chinese immediately). Phase 2 adds a local ONNX implementation routed to the
// `alphaforge-agent-worker` subprocess per ADR-0010, using Apache-2.0 models:
//   en: mrm8488/distilroberta-finetuned-financial-news-sentiment-analysis
//   zh: bardsai/finance-sentiment-zh-base
// ProsusAI/finbert is deliberately NOT used: its weights are CC BY-NC-SA 4.0
// (non-commercial) which conflicts with this repository's AGPL-3.0 licensing.

pub mod local;

use std::time::Duration;

use async_trait::async_trait;
use domain::sentiment::{SentimentEngine, SentimentLabel, SentimentLanguage};
use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::providers::ai::extract_output_text;
use crate::security::credentials::{
    load_openai_api_key, CredentialStore, OsKeychainCredentialStore,
};

const OPENAI_RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const SCORING_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_TITLE_CHARS: usize = 300;
const MAX_BODY_CHARS: usize = 4_000;

/// Text handed to an engine for scoring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreInput {
    pub title: String,
    pub body: Option<String>,
    pub language: SentimentLanguage,
}

/// Outcome of scoring one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreOutput {
    pub label: SentimentLabel,
    pub confidence: i32,
    pub rationale: String,
    pub model_id: Option<String>,
}

impl ScoreOutput {
    /// Rejects outputs that would present an unexplained or out-of-range
    /// judgement. Engines are untrusted input, including the local ones.
    pub fn validate(self) -> Result<Self, AppError> {
        if !(0..=100).contains(&self.confidence) {
            return Err(AppError::Validation(
                "Sentiment confidence must be between 0 and 100".to_string(),
            ));
        }
        if self.rationale.trim().is_empty() {
            return Err(AppError::Validation(
                "Sentiment rationale must not be empty".to_string(),
            ));
        }
        Ok(self)
    }
}

#[async_trait]
pub trait SentimentProvider: Send + Sync {
    fn engine(&self) -> SentimentEngine;

    /// Human-readable identifier of the underlying model, persisted with the
    /// score so a later change in model can be explained.
    fn model_id(&self) -> Option<String>;

    async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError>;
}

/// Cloud scoring through the OpenAI Responses API.
///
/// Reuses the canonical credential lookup (`openai.api_key`, with migration
/// from the legacy `api_key` name) so users configure one key, not one per
/// feature.
pub struct LlmSentimentProvider {
    client: Client,
    credential_store: Box<dyn CredentialStore + Send + Sync>,
    model: String,
}

impl LlmSentimentProvider {
    pub fn new() -> Result<Self, AppError> {
        let client = Client::builder()
            .timeout(SCORING_TIMEOUT)
            .build()
            .map_err(|_| AppError::Internal("Sentiment client could not be configured".into()))?;
        Ok(Self {
            client,
            credential_store: Box::new(OsKeychainCredentialStore),
            model: crate::providers::ai::DEFAULT_OPENAI_MODEL.to_string(),
        })
    }

    /// Test seam: inject a credential store and model without touching the OS
    /// keychain.
    #[cfg(test)]
    pub(crate) fn with_parts(
        credential_store: Box<dyn CredentialStore + Send + Sync>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            client: Client::new(),
            credential_store,
            model: model.into(),
        }
    }

    fn build_request(&self, input: &ScoreInput) -> Result<ResponsesRequest, AppError> {
        if input.title.trim().is_empty() {
            return Err(AppError::Validation(
                "Cannot score an item with an empty title".to_string(),
            ));
        }
        Ok(ResponsesRequest::new(&self.model, input))
    }

    async fn send(&self, request: ResponsesRequest) -> Result<ScoreOutput, AppError> {
        let api_key = load_openai_api_key(&*self.credential_store)
            .map_err(|_| AppError::Internal("Stored credential could not be read".into()))?
            .ok_or_else(|| {
                AppError::PermissionDenied(
                    "An OpenAI API key is required to score sentiment".to_string(),
                )
            })?;

        let response = self
            .client
            .post(OPENAI_RESPONSES_URL)
            .bearer_auth(api_key)
            .json(&request)
            .send()
            .await
            .map_err(|_| AppError::Timeout("Sentiment request did not complete".into()))?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(AppError::PermissionDenied(
                "The stored OpenAI API key was rejected".to_string(),
            ));
        }
        if !response.status().is_success() {
            return Err(AppError::Internal(
                "Sentiment provider returned an unsuccessful status".to_string(),
            ));
        }

        let payload: Value = response
            .json()
            .await
            .map_err(|_| AppError::Internal("Sentiment response was not valid JSON".into()))?;
        let text = extract_output_text(&payload).ok_or_else(|| {
            AppError::Internal("Sentiment response contained no output text".into())
        })?;
        parse_sentiment_completion(&text, Some(self.model.clone()))
    }
}

#[async_trait]
impl SentimentProvider for LlmSentimentProvider {
    fn engine(&self) -> SentimentEngine {
        SentimentEngine::Llm
    }

    fn model_id(&self) -> Option<String> {
        Some(self.model.clone())
    }

    async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError> {
        let request = self.build_request(input)?;
        self.send(request).await
    }
}

#[derive(Debug, Serialize)]
struct ResponsesRequest {
    model: String,
    input: String,
    max_output_tokens: u32,
    text: Value,
}

impl ResponsesRequest {
    fn new(model: &str, input: &ScoreInput) -> Self {
        Self {
            model: model.to_string(),
            input: format!(
                "{}\n\n{}",
                system_prompt(input.language),
                user_prompt(input)
            ),
            max_output_tokens: 400,
            text: json!({
                "format": {
                    "type": "json_schema",
                    "name": "sentiment_score",
                    "strict": true,
                    "schema": sentiment_score_schema()
                }
            }),
        }
    }
}

fn system_prompt(language: SentimentLanguage) -> String {
    let language_note = match language {
        SentimentLanguage::En => "The text is in English.",
        SentimentLanguage::Zh => "The text is in Chinese. Reply with the rationale in Chinese.",
        SentimentLanguage::Unknown => {
            "Detect the language of the text and reply with the rationale in that language."
        }
    };
    format!(
        "You are a financial research analyst classifying the tone of one piece of market \
         narrative. {language_note} Classify the expected effect on the referenced company's \
         fundamentals, not the tone of the writing. Use \"neutral\" when the text is factual, \
         mixed, or too thin to justify a direction. Never speculate beyond the given text. \
         The rationale must be one sentence of at most 200 characters that cites what in the \
         text drove the label."
    )
}

fn user_prompt(input: &ScoreInput) -> String {
    let body = input
        .body
        .as_deref()
        .map(|value| truncate_chars(value.trim(), MAX_BODY_CHARS))
        .unwrap_or_default();
    let title = truncate_chars(input.title.trim(), MAX_TITLE_CHARS);
    if body.is_empty() {
        format!("Title:\n{title}")
    } else {
        format!("Title:\n{title}\n\nBody:\n{body}")
    }
}

/// Truncates on a character boundary so multi-byte text is never split.
fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

fn sentiment_score_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["label", "confidence", "rationale"],
        "properties": {
            "label": { "type": "string", "enum": ["positive", "negative", "neutral"] },
            "confidence": { "type": "integer", "minimum": 0, "maximum": 100 },
            "rationale": { "type": "string", "minLength": 1, "maxLength": 200 }
        }
    })
}

/// Parses a model response into a validated score. Exposed to the crate so the
/// local-engine adapter can reuse the same contract.
pub(crate) fn parse_sentiment_completion(
    raw: &str,
    model_id: Option<String>,
) -> Result<ScoreOutput, AppError> {
    #[derive(serde::Deserialize)]
    struct Completion {
        label: String,
        confidence: i32,
        rationale: String,
    }

    let completion: Completion = serde_json::from_str(raw)
        .map_err(|_| AppError::Validation("Sentiment response was not valid JSON".to_string()))?;
    let label = SentimentLabel::parse(completion.label.trim()).ok_or_else(|| {
        AppError::Validation("Sentiment response used an unknown label".to_string())
    })?;

    ScoreOutput {
        label,
        confidence: completion.confidence,
        rationale: completion.rationale,
        model_id,
    }
    .validate()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::credentials::CredentialStore;
    use std::collections::HashMap;
    use std::sync::Mutex;

    struct FakeCredentialStore(Mutex<HashMap<String, String>>);

    impl CredentialStore for FakeCredentialStore {
        fn set(&self, name: &str, secret: &str) -> Result<(), AppError> {
            self.0.lock().unwrap().insert(name.into(), secret.into());
            Ok(())
        }

        fn get(&self, name: &str) -> Result<Option<String>, AppError> {
            Ok(self.0.lock().unwrap().get(name).cloned())
        }

        fn delete(&self, name: &str) -> Result<(), AppError> {
            self.0.lock().unwrap().remove(name);
            Ok(())
        }
    }

    fn input(title: &str, body: Option<&str>, language: SentimentLanguage) -> ScoreInput {
        ScoreInput {
            title: title.to_string(),
            body: body.map(str::to_string),
            language,
        }
    }

    #[test]
    fn parses_a_valid_score() {
        let score = parse_sentiment_completion(
            r#"{"label":"positive","confidence":78,"rationale":"Guidance was raised."}"#,
            Some("test-model".into()),
        )
        .expect("valid completion must parse");
        assert_eq!(score.label, SentimentLabel::Positive);
        assert_eq!(score.confidence, 78);
        assert_eq!(score.model_id.as_deref(), Some("test-model"));
    }

    #[test]
    fn rejects_unknown_labels_and_out_of_range_confidence() {
        assert!(parse_sentiment_completion(
            r#"{"label":"bullish","confidence":50,"rationale":"x"}"#,
            None
        )
        .is_err());
        assert!(parse_sentiment_completion(
            r#"{"label":"positive","confidence":101,"rationale":"x"}"#,
            None
        )
        .is_err());
        assert!(parse_sentiment_completion(
            r#"{"label":"positive","confidence":50,"rationale":"   "}"#,
            None
        )
        .is_err());
    }

    #[test]
    fn request_uses_a_strict_json_schema_and_bounded_tokens() {
        let request = ResponsesRequest::new(
            "test-model",
            &input("Title", Some("Body"), SentimentLanguage::En),
        );
        assert_eq!(request.model, "test-model");
        assert_eq!(request.text["format"]["type"], "json_schema");
        assert_eq!(request.text["format"]["strict"], true);
        assert_eq!(
            request.text["format"]["schema"]["properties"]["label"]["enum"],
            json!(["positive", "negative", "neutral"])
        );
        assert!(request.max_output_tokens <= 512);
    }

    #[test]
    fn chinese_prompt_requests_a_chinese_rationale() {
        let prompt = system_prompt(SentimentLanguage::Zh);
        assert!(prompt.contains("Chinese"));
    }

    #[test]
    fn long_bodies_are_truncated_on_character_boundaries() {
        let body = "数".repeat(MAX_BODY_CHARS + 50);
        let prompt = user_prompt(&input("标题", Some(&body), SentimentLanguage::Zh));
        assert_eq!(prompt.matches('数').count(), MAX_BODY_CHARS);
    }

    #[test]
    fn empty_title_is_rejected_before_any_request() {
        let provider = LlmSentimentProvider::with_parts(
            Box::new(FakeCredentialStore(Mutex::new(HashMap::new()))),
            "test-model",
        );
        let error = provider
            .build_request(&input("  ", None, SentimentLanguage::En))
            .expect_err("empty title must be rejected");
        assert_eq!(error.code(), "VALIDATION");
    }

    #[tokio::test]
    async fn missing_credentials_report_permission_denied() {
        let provider = LlmSentimentProvider::with_parts(
            Box::new(FakeCredentialStore(Mutex::new(HashMap::new()))),
            "test-model",
        );
        let request = ResponsesRequest::new(
            "test-model",
            &input("Headline", None, SentimentLanguage::En),
        );
        let error = provider
            .send(request)
            .await
            .expect_err("missing key must fail");
        assert_eq!(error.code(), "PERMISSION_DENIED");
    }

    #[test]
    fn engine_and_model_id_are_reported() {
        let provider = LlmSentimentProvider::with_parts(
            Box::new(FakeCredentialStore(Mutex::new(HashMap::new()))),
            "test-model",
        );
        assert_eq!(provider.engine(), SentimentEngine::Llm);
        assert_eq!(provider.model_id().as_deref(), Some("test-model"));
    }
}
