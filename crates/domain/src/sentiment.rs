// Sentiment / narrative analysis domain models.
//
// A `SentimentItem` is one captured piece of external narrative (a news article,
// a regulatory filing, a manually imported URL, or a pasted note). A
// `SentimentScore` is a judgement about that item produced by a specific engine.
//
// Scores are deliberately kept separate from the item and from any thesis
// confidence. AlphaForge never lets a sentiment score change an investment
// thesis on its own; the user decides (AGENTS.md §15).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Where a sentiment item came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentimentSourceKind {
    Fixture,
    Url,
    Text,
    NewsApi,
    SecEdgar,
}

impl SentimentSourceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SentimentSourceKind::Fixture => "fixture",
            SentimentSourceKind::Url => "url",
            SentimentSourceKind::Text => "text",
            SentimentSourceKind::NewsApi => "news_api",
            SentimentSourceKind::SecEdgar => "sec_edgar",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "fixture" => Some(SentimentSourceKind::Fixture),
            "url" => Some(SentimentSourceKind::Url),
            "text" => Some(SentimentSourceKind::Text),
            "news_api" => Some(SentimentSourceKind::NewsApi),
            "sec_edgar" => Some(SentimentSourceKind::SecEdgar),
            _ => None,
        }
    }
}

/// Language of the narrative text. Drives local-model routing and prompt choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentimentLanguage {
    En,
    Zh,
    Unknown,
}

impl SentimentLanguage {
    pub fn as_str(&self) -> &'static str {
        match self {
            SentimentLanguage::En => "en",
            SentimentLanguage::Zh => "zh",
            SentimentLanguage::Unknown => "unknown",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "en" => Some(SentimentLanguage::En),
            "zh" => Some(SentimentLanguage::Zh),
            "unknown" => Some(SentimentLanguage::Unknown),
            _ => None,
        }
    }

    /// Coarse script-based detection. A CJK ideograph anywhere in the sample is
    /// treated as Chinese, otherwise any Latin letter means English. This is a
    /// routing hint, not a linguistic classifier, and is reported as `unknown`
    /// when neither script appears.
    pub fn detect(sample: &str) -> Self {
        let mut has_latin = false;
        for ch in sample.chars() {
            if ch.is_ascii_alphabetic() {
                has_latin = true;
            } else if matches!(ch as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF) {
                return SentimentLanguage::Zh;
            }
        }
        if has_latin {
            SentimentLanguage::En
        } else {
            SentimentLanguage::Unknown
        }
    }
}

/// Which engine produced a score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentimentEngine {
    Llm,
    Local,
    Fixture,
}

impl SentimentEngine {
    pub fn as_str(&self) -> &'static str {
        match self {
            SentimentEngine::Llm => "llm",
            SentimentEngine::Local => "local",
            SentimentEngine::Fixture => "fixture",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "llm" => Some(SentimentEngine::Llm),
            "local" => Some(SentimentEngine::Local),
            "fixture" => Some(SentimentEngine::Fixture),
            _ => None,
        }
    }
}

/// Three-way polarity, matching the label space shared by the selected
/// Apache-2.0 local models and the LLM JSON schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentimentLabel {
    Positive,
    Negative,
    Neutral,
}

impl SentimentLabel {
    pub fn as_str(&self) -> &'static str {
        match self {
            SentimentLabel::Positive => "positive",
            SentimentLabel::Negative => "negative",
            SentimentLabel::Neutral => "neutral",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "positive" => Some(SentimentLabel::Positive),
            "negative" => Some(SentimentLabel::Negative),
            "neutral" => Some(SentimentLabel::Neutral),
            _ => None,
        }
    }
}

/// One captured piece of narrative.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentimentItem {
    pub id: String,
    pub workspace_id: String,
    pub source_kind: SentimentSourceKind,
    pub source_id: Option<String>,
    pub url: Option<String>,
    pub title: String,
    pub snippet: Option<String>,
    pub content: Option<String>,
    pub language: SentimentLanguage,
    pub content_hash: String,
    pub published_at: Option<DateTime<Utc>>,
    pub retrieved_at: DateTime<Utc>,
    pub dismissed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A judgement about one item from one engine.
///
/// `rationale` is required: a score without a stated reason would turn an
/// uncertain judgement into an unexplained fact (AGENTS.md §3.3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentimentScore {
    pub id: String,
    pub item_id: String,
    pub engine: SentimentEngine,
    pub model_id: Option<String>,
    pub label: SentimentLabel,
    pub confidence: i32,
    pub rationale: String,
    pub scored_at: DateTime<Utc>,
}

/// Input for creating a sentiment item before it is scored.
#[derive(Debug, Clone)]
pub struct NewSentimentItem {
    pub workspace_id: String,
    pub source_kind: SentimentSourceKind,
    pub source_id: Option<String>,
    pub url: Option<String>,
    pub title: String,
    pub snippet: Option<String>,
    pub content: Option<String>,
    pub language: SentimentLanguage,
    pub content_hash: String,
    pub published_at: Option<DateTime<Utc>>,
}

/// Aggregate counts backing the summary cards on the sentiment page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentimentSummary {
    pub total: i64,
    pub positive: i64,
    pub negative: i64,
    pub neutral: i64,
    pub unscored: i64,
    pub today: i64,
    pub dismissed: i64,
}

/// Counts of undismissed sentiment items linked to one instrument.
///
/// This is what lets an investment thesis say "N items point at this
/// instrument" without the thesis layer reading the sentiment tables directly.
/// It is a count, never a verdict: nothing here feeds `investment_theses.confidence`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentimentAssetDigest {
    pub total: i64,
    pub positive: i64,
    pub negative: i64,
    pub neutral: i64,
    pub unscored: i64,
    /// Items retrieved at or after the `since` instant the caller supplied.
    /// Zero when no `since` was given, so the field never implies a window that
    /// was not asked for.
    pub recent: i64,
    /// Retrieval time of the most recent item, `None` when nothing matched.
    pub latest_retrieved_at: Option<DateTime<Utc>>,
}

/// A sentiment item together with its scores and linked assets, as returned
/// to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentimentItemDetail {
    pub item: SentimentItem,
    pub scores: Vec<SentimentScore>,
    pub asset_ids: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_language_from_script() {
        assert_eq!(
            SentimentLanguage::detect("Earnings beat expectations"),
            SentimentLanguage::En
        );
        assert_eq!(
            SentimentLanguage::detect("公司业绩超预期"),
            SentimentLanguage::Zh
        );
        assert_eq!(
            SentimentLanguage::detect("123 456"),
            SentimentLanguage::Unknown
        );
    }

    #[test]
    fn cjk_text_with_latin_tickers_is_still_chinese() {
        assert_eq!(
            SentimentLanguage::detect("NVDA 数据中心业务增长强劲"),
            SentimentLanguage::Zh
        );
    }

    #[test]
    fn parses_and_round_trips_labels() {
        for label in [
            SentimentLabel::Positive,
            SentimentLabel::Negative,
            SentimentLabel::Neutral,
        ] {
            assert_eq!(SentimentLabel::parse(label.as_str()), Some(label));
        }
        assert_eq!(SentimentLabel::parse("bullish"), None);
    }

    #[test]
    fn parses_and_round_trips_enums_used_by_storage() {
        for engine in [
            SentimentEngine::Llm,
            SentimentEngine::Local,
            SentimentEngine::Fixture,
        ] {
            assert_eq!(SentimentEngine::parse(engine.as_str()), Some(engine));
        }
        for kind in [
            SentimentSourceKind::Fixture,
            SentimentSourceKind::Url,
            SentimentSourceKind::Text,
            SentimentSourceKind::NewsApi,
            SentimentSourceKind::SecEdgar,
        ] {
            assert_eq!(SentimentSourceKind::parse(kind.as_str()), Some(kind));
        }
    }
}
