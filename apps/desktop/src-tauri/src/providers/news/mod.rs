// News provider adapters.
//
// A `NewsProvider` answers one question: "what narrative exists about these
// symbols right now?". It returns raw, unpersisted items. Persistence,
// de-duplication, language detection, and scoring all belong to
// `services::sentiment_service`, so a provider stays a thin, testable adapter.
//
// The trait mirrors `market_data::provider::traits::MarketDataProvider`
// (id / priority / capabilities / rate_limit + async fetch) so both provider
// families read the same way.
//
// Phase 1 ships `FixtureNewsProvider` only. Real sources (news APIs, SEC EDGAR)
// implement the same trait and are registered later; nothing downstream changes.

pub mod rss;

pub use rss::RssNewsProvider;

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::sentiment::SentimentSourceKind;

use crate::error::AppError;

/// What to look for. Symbols are canonical instrument symbols, not tickers of a
/// specific exchange.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsQuery {
    pub symbols: Vec<String>,
    pub since: Option<DateTime<Utc>>,
    pub limit: usize,
}

impl NewsQuery {
    /// Upper bound on items a single fetch may return, protecting the UI and the
    /// scoring budget from a misbehaving provider.
    pub const MAX_LIMIT: usize = 200;

    pub fn new(symbols: Vec<String>) -> Self {
        Self {
            symbols,
            since: None,
            limit: 50,
        }
    }

    pub fn with_since(mut self, since: DateTime<Utc>) -> Self {
        self.since = Some(since);
        self
    }

    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit.clamp(1, Self::MAX_LIMIT);
        self
    }

    pub fn validate(&self) -> Result<(), AppError> {
        if self.symbols.len() > 50 {
            return Err(AppError::Validation(
                "A news query may reference at most 50 symbols".to_string(),
            ));
        }
        if self.symbols.iter().any(|symbol| symbol.trim().is_empty()) {
            return Err(AppError::Validation(
                "News query symbols must not be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// One raw narrative item as returned by a provider, before persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawNewsItem {
    pub source_kind: SentimentSourceKind,
    pub source_id: Option<String>,
    pub url: Option<String>,
    pub title: String,
    pub snippet: Option<String>,
    pub content: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
}

/// What a provider can do. Kept explicit so the service can degrade gracefully
/// instead of guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsProviderCapabilities {
    /// True when the provider needs network access and can therefore fail offline.
    pub requires_network: bool,
    /// True when the provider supports per-symbol queries.
    pub supports_symbol_query: bool,
}

/// A conservative client-side rate limit, expressed as minimum spacing between
/// requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewsRateLimit {
    pub min_interval: Duration,
}

impl NewsRateLimit {
    pub const UNLIMITED: Self = Self {
        min_interval: Duration::from_millis(0),
    };

    pub const fn per_second(request_per_second: u32) -> Self {
        if request_per_second == 0 {
            return Self::UNLIMITED;
        }
        Self {
            min_interval: Duration::from_millis(1000 / request_per_second as u64),
        }
    }
}

#[async_trait]
pub trait NewsProvider: Send + Sync {
    /// Stable identifier persisted alongside items, e.g. "FIXTURE".
    fn id(&self) -> &'static str;

    /// Lower is preferred when several providers are registered.
    fn priority(&self) -> u32;

    fn capabilities(&self) -> NewsProviderCapabilities;

    fn rate_limit(&self) -> NewsRateLimit;

    /// Fetch raw items. Must never panic; failures surface as `AppError`.
    async fn fetch_items(&self, query: &NewsQuery) -> Result<Vec<RawNewsItem>, AppError>;
}

/// Deterministic offline provider backing tests, demos, and first-run
/// experience. Returns the same items for the same query so snapshots and
/// assertions stay stable.
pub struct FixtureNewsProvider {
    items: Vec<RawNewsItem>,
}

impl FixtureNewsProvider {
    pub fn new() -> Self {
        Self {
            items: Self::seed_items(),
        }
    }

    /// Replace the fixture corpus, used by tests that need a specific shape.
    pub fn with_items(items: Vec<RawNewsItem>) -> Self {
        Self { items }
    }

    fn seed_items() -> Vec<RawNewsItem> {
        vec![
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-en-1".to_string()),
                url: Some("https://example.com/news/data-center-demand".to_string()),
                title: "Data-center demand stays ahead of supply".to_string(),
                snippet: Some(
                    "Hyperscaler capital expenditure guidance was raised again, keeping accelerator lead times extended."
                        .to_string(),
                ),
                content: Some(
                    "Hyperscaler capital expenditure guidance was raised again this quarter, keeping accelerator lead times extended into the next fiscal year. Suppliers reported firm backlog coverage and limited ability to shorten delivery windows."
                        .to_string(),
                ),
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-en-2".to_string()),
                url: Some("https://example.com/news/export-controls".to_string()),
                title: "Export controls widen to additional accelerator parts".to_string(),
                snippet: Some(
                    "New restrictions cover a broader set of components, and compliance review is expected to slow shipments."
                        .to_string(),
                ),
                content: Some(
                    "New restrictions cover a broader set of components. Compliance review is expected to slow shipments in the near term while distributors reclassify inventory and customers requalify part numbers."
                        .to_string(),
                ),
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-en-3".to_string()),
                url: Some("https://example.com/news/margin-outlook".to_string()),
                title: "Management guides gross margin flat to slightly lower".to_string(),
                snippet: Some(
                    "Margin guidance was unchanged at the midpoint but the mix shift toward systems carries a lower margin."
                        .to_string(),
                ),
                content: Some(
                    "Margin guidance was unchanged at the midpoint, but management noted that a mix shift toward full systems carries a structurally lower margin than standalone components. No change to the full-year revenue outlook."
                        .to_string(),
                ),
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-zh-1".to_string()),
                url: Some("https://example.com/news/zh-demand".to_string()),
                title: "数据中心需求持续超预期".to_string(),
                snippet: Some(
                    "主要云厂商上调资本开支指引，加速卡交付周期继续拉长。"
                        .to_string(),
                ),
                content: Some(
                    "主要云厂商在本季度再次上调资本开支指引，加速卡交付周期继续拉长。供应链厂商表示订单能见度已覆盖至下一财年，短期内难以进一步压缩交付时间。"
                        .to_string(),
                ),
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-zh-2".to_string()),
                url: Some("https://example.com/news/zh-controls".to_string()),
                title: "出口管制范围扩大至更多零部件".to_string(),
                snippet: Some("新增限制覆盖范围更广，合规审查预计将拖慢出货节奏。".to_string()),
                content: Some(
                    "新增限制覆盖的零部件范围更广。合规审查预计将在短期内拖慢出货节奏，分销商需要重新归类库存，客户也需要重新认证料号。"
                        .to_string(),
                ),
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: Some("fixture-zh-3".to_string()),
                url: None,
                title: "管理层维持全年营收指引不变".to_string(),
                snippet: Some(
                    "毛利率指引中值未变，但产品结构变化带来一定压力。".to_string(),
                ),
                content: Some(
                    "毛利率指引中值未发生变化，但管理层指出产品结构向整机系统倾斜会带来一定的结构性压力。全年营收指引维持不变。"
                        .to_string(),
                ),
                published_at: None,
            },
        ]
    }

    /// Items whose title, snippet, or content mention any requested symbol.
    /// Matching is case-insensitive and script-agnostic; an empty symbol list
    /// returns the whole corpus so the page has something to show on first run.
    fn matches(item: &RawNewsItem, symbols: &[String]) -> bool {
        if symbols.is_empty() {
            return true;
        }
        let haystack = [
            item.title.as_str(),
            item.snippet.as_deref().unwrap_or_default(),
            item.content.as_deref().unwrap_or_default(),
        ]
        .join(" ")
        .to_lowercase();
        symbols
            .iter()
            .any(|symbol| haystack.contains(&symbol.trim().to_lowercase()))
    }
}

impl Default for FixtureNewsProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl NewsProvider for FixtureNewsProvider {
    fn id(&self) -> &'static str {
        "FIXTURE"
    }

    fn priority(&self) -> u32 {
        1
    }

    fn capabilities(&self) -> NewsProviderCapabilities {
        NewsProviderCapabilities {
            requires_network: false,
            supports_symbol_query: true,
        }
    }

    fn rate_limit(&self) -> NewsRateLimit {
        NewsRateLimit::UNLIMITED
    }

    async fn fetch_items(&self, query: &NewsQuery) -> Result<Vec<RawNewsItem>, AppError> {
        query.validate()?;
        let mut items: Vec<RawNewsItem> = self
            .items
            .iter()
            .filter(|item| Self::matches(item, &query.symbols))
            .take(query.limit)
            .cloned()
            .collect();
        // Stable ordering keeps fixtures deterministic for tests and snapshots.
        items.sort_by(|left, right| left.title.cmp(&right.title));
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_symbol_list_returns_the_whole_corpus() {
        let provider = FixtureNewsProvider::new();
        let items = provider
            .fetch_items(&NewsQuery::new(Vec::new()))
            .await
            .expect("fixture fetch must succeed");
        assert_eq!(items.len(), 6);
    }

    #[tokio::test]
    async fn symbol_filter_is_case_insensitive() {
        let provider = FixtureNewsProvider::with_items(vec![
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: None,
                url: None,
                title: "NVDA raises guidance".to_string(),
                snippet: None,
                content: None,
                published_at: None,
            },
            RawNewsItem {
                source_kind: SentimentSourceKind::Fixture,
                source_id: None,
                url: None,
                title: "Unrelated headline".to_string(),
                snippet: None,
                content: None,
                published_at: None,
            },
        ]);

        let items = provider
            .fetch_items(&NewsQuery::new(vec!["nvda".to_string()]))
            .await
            .expect("fixture fetch must succeed");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "NVDA raises guidance");
    }

    #[tokio::test]
    async fn limit_is_applied_and_clamped() {
        let provider = FixtureNewsProvider::new();
        let items = provider
            .fetch_items(&NewsQuery::new(Vec::new()).with_limit(2))
            .await
            .expect("fixture fetch must succeed");
        assert_eq!(items.len(), 2);
    }

    #[tokio::test]
    async fn query_validation_rejects_empty_symbols() {
        let provider = FixtureNewsProvider::new();
        let error = provider
            .fetch_items(&NewsQuery::new(vec!["  ".to_string()]))
            .await
            .expect_err("empty symbol must be rejected");
        assert_eq!(error.code(), "VALIDATION");
    }

    #[test]
    fn fixture_corpus_covers_both_languages() {
        use domain::sentiment::SentimentLanguage;
        let items = FixtureNewsProvider::new().items;
        let has_en = items
            .iter()
            .any(|item| SentimentLanguage::detect(&item.title) == SentimentLanguage::En);
        let has_zh = items
            .iter()
            .any(|item| SentimentLanguage::detect(&item.title) == SentimentLanguage::Zh);
        assert!(has_en && has_zh, "fixture must exercise both languages");
    }
}
