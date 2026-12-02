// SentimentService — orchestrates capture and scoring.
//
// Flow: fetch (NewsProvider) -> normalise -> hash -> dedupe (repository) ->
// persist -> score (SentimentProvider) -> persist score.
//
// Two deliberate boundaries:
//  * Providers are injected as trait objects so tests use deterministic doubles
//    and so the local-model engine can be added without touching this file.
//  * This service never writes to `investment_theses`. A score is information;
//    changing a thesis stays a user action (AGENTS.md §15).

use std::sync::Arc;

use chrono::Utc;
use domain::sentiment::{
    NewSentimentItem, SentimentAssetDigest, SentimentEngine, SentimentItem, SentimentItemDetail,
    SentimentLanguage, SentimentSourceKind, SentimentSummary,
};
use sha2::{Digest, Sha256};

use crate::database::repositories::sentiment_repository::{
    SentimentFilter, SentimentListRow, SentimentRepository,
};
use crate::documents::web_import::fetch_web_page;
use crate::error::AppError;
use crate::providers::news::{NewsProvider, NewsQuery, RawNewsItem, RssNewsProvider};
use crate::providers::sentiment::{ScoreInput, SentimentProvider};

/// Maximum characters of body text kept for scoring and display. Providers can
/// return long articles; persisting all of them would bloat the database and
/// inflate token cost without improving the verdict.
const MAX_STORED_CONTENT_CHARS: usize = 20_000;

/// Result of one capture run.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureReport {
    pub fetched: usize,
    pub stored: usize,
    pub duplicates: usize,
    pub scored: usize,
    pub score_failures: usize,
}

/// Internal outcome of storing one item.
struct StoreOutcome {
    /// `None` when the item was a duplicate and nothing was written.
    detail: Option<SentimentItemDetail>,
    /// `None` when scoring was not requested, otherwise whether it succeeded.
    scored: Option<bool>,
}

impl StoreOutcome {
    fn duplicate() -> Self {
        Self {
            detail: None,
            scored: None,
        }
    }
}

pub struct SentimentService {
    repository: Arc<SentimentRepository>,
    news_providers: Vec<Arc<dyn NewsProvider>>,
    sentiment_provider: Arc<dyn SentimentProvider>,
    /// Optional dynamic source of feed URLs (the user setting). When present,
    /// an RSS provider is rebuilt per capture so a settings change applies
    /// without restarting the application.
    feed_source: Option<Arc<dyn FeedUrlSource>>,
}

/// Supplies the currently configured feed URLs.
///
/// A trait rather than a concrete type so tests can inject a fixed list and so
/// the service layer does not depend on the settings repository.
#[async_trait::async_trait]
pub trait FeedUrlSource: Send + Sync {
    async fn feed_urls(&self) -> Result<Vec<String>, AppError>;
}

impl SentimentService {
    pub fn new(
        repository: Arc<SentimentRepository>,
        news_providers: Vec<Arc<dyn NewsProvider>>,
        sentiment_provider: Arc<dyn SentimentProvider>,
    ) -> Self {
        let mut news_providers = news_providers;
        // Lowest priority value wins, matching the market-data registry contract.
        news_providers.sort_by_key(|provider| provider.priority());
        Self {
            repository,
            news_providers,
            sentiment_provider,
            feed_source: None,
        }
    }

    /// Attaches a dynamic feed source. When the configured list is non-empty it
    /// takes precedence over the static providers passed to `new`.
    pub fn with_feed_source(mut self, source: Arc<dyn FeedUrlSource>) -> Self {
        self.feed_source = Some(source);
        self
    }

    /// Resolves the providers for one capture. Configured feeds win because a
    /// user who entered a feed expects that feed, not the fixture corpus.
    async fn resolve_news_providers(&self) -> Result<Vec<Arc<dyn NewsProvider>>, AppError> {
        if let Some(source) = &self.feed_source {
            let feeds = source.feed_urls().await?;
            if !feeds.is_empty() {
                let provider = RssNewsProvider::new(feeds)?;
                if provider.is_configured() {
                    return Ok(vec![Arc::new(provider)]);
                }
            }
        }
        Ok(self.news_providers.clone())
    }

    /// Provider id that would be used for the next capture, for diagnostics.
    pub async fn active_news_provider_id(&self) -> Result<Option<&'static str>, AppError> {
        Ok(self
            .resolve_news_providers()
            .await?
            .first()
            .map(|provider| provider.id()))
    }

    /// The provider that will be used for the next fetch.
    pub fn active_news_provider(&self) -> Option<&Arc<dyn NewsProvider>> {
        self.news_providers.first()
    }

    pub fn sentiment_engine(&self) -> SentimentEngine {
        self.sentiment_provider.engine()
    }

    /// Fetches from the preferred news provider and stores new items.
    ///
    /// Scoring is intentionally a separate step: capture must keep working when
    /// no API key is configured, and a scoring failure must not discard news
    /// that was already retrieved. The UI shows unscored items and lets the user
    /// retry.
    pub async fn capture(
        &self,
        workspace_id: &str,
        symbols: Vec<String>,
        score_new_items: bool,
    ) -> Result<CaptureReport, AppError> {
        let workspace_id = require_workspace(workspace_id)?;
        let providers = self.resolve_news_providers().await?;
        let provider = providers
            .first()
            .ok_or_else(|| AppError::Internal("No news provider is registered".to_string()))?;

        let query = NewsQuery::new(symbols).with_limit(NewsQuery::MAX_LIMIT);
        query.validate()?;
        let raw_items = provider.fetch_items(&query).await?;
        self.store_items(workspace_id, raw_items, score_new_items)
            .await
    }

    /// Stores an already-imported web page as a sentiment item.
    ///
    /// Reuses the existing hardened fetcher (HTTPS only, public hosts only,
    /// 5 MB cap, limited redirects) rather than adding new network code.
    pub async fn import_url(
        &self,
        workspace_id: &str,
        url: &str,
        score_new_item: bool,
    ) -> Result<Option<SentimentItemDetail>, AppError> {
        let workspace_id = require_workspace(workspace_id)?;
        let page = fetch_web_page(url).await?;
        let raw = RawNewsItem {
            source_kind: SentimentSourceKind::Url,
            source_id: None,
            url: Some(page.url),
            title: page.title,
            snippet: None,
            content: Some(page.content),
            published_at: None,
        };
        Ok(self
            .store_single(workspace_id, raw, score_new_item)
            .await?
            .detail)
    }

    /// Stores pasted text as a sentiment item. `title` is required because every
    /// surface in the product lists items by headline.
    pub async fn import_text(
        &self,
        workspace_id: &str,
        title: &str,
        body: &str,
        score_new_item: bool,
    ) -> Result<Option<SentimentItemDetail>, AppError> {
        let workspace_id = require_workspace(workspace_id)?;
        if title.trim().is_empty() {
            return Err(AppError::Validation(
                "A sentiment title is required".to_string(),
            ));
        }
        let raw = RawNewsItem {
            source_kind: SentimentSourceKind::Text,
            source_id: None,
            url: None,
            title: title.trim().to_string(),
            snippet: None,
            content: Some(body.to_string()),
            published_at: None,
        };
        Ok(self
            .store_single(workspace_id, raw, score_new_item)
            .await?
            .detail)
    }

    /// Re-scores one item, replacing the current engine's previous verdict.
    pub async fn rescore(&self, item_id: &str) -> Result<SentimentItemDetail, AppError> {
        let item = self
            .repository
            .get_item(item_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Sentiment item not found".to_string()))?;
        self.score_item(&item).await?;
        self.detail(&item.id).await
    }

    pub async fn list(&self, filter: SentimentFilter) -> Result<Vec<SentimentListRow>, AppError> {
        self.repository.list_items(filter).await
    }

    pub async fn summary(&self, workspace_id: &str) -> Result<SentimentSummary, AppError> {
        self.repository.summary(workspace_id).await
    }

    /// Counts of items linked to one instrument, for the thesis page prompt.
    ///
    /// `since` limits the `recent` count only. This is deliberately the only
    /// sentiment read the thesis surface is allowed: it returns counts and a
    /// timestamp, so the thesis UI can say "N items point here" without ever
    /// importing a score into a confidence calculation (AGENTS.md §15).
    pub async fn asset_digest(
        &self,
        workspace_id: &str,
        asset_id: &str,
        since: Option<chrono::DateTime<Utc>>,
    ) -> Result<SentimentAssetDigest, AppError> {
        self.repository
            .digest_for_asset(workspace_id, asset_id, since)
            .await
    }

    pub async fn detail(&self, item_id: &str) -> Result<SentimentItemDetail, AppError> {
        let item = self
            .repository
            .get_item(item_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Sentiment item not found".to_string()))?;
        let scores = self.repository.list_scores_for(&item.id).await?;
        let asset_ids = self.repository.list_asset_ids_for(&item.id).await?;
        Ok(SentimentItemDetail {
            item,
            scores,
            asset_ids,
        })
    }

    pub async fn dismiss(&self, item_id: &str) -> Result<(), AppError> {
        self.repository.dismiss(item_id).await
    }

    pub async fn link_asset(&self, item_id: &str, asset_id: &str) -> Result<(), AppError> {
        if item_id.trim().is_empty() || asset_id.trim().is_empty() {
            return Err(AppError::Validation(
                "Both a sentiment item and an asset are required".to_string(),
            ));
        }
        self.repository.link_asset(item_id, asset_id).await
    }

    pub async fn unlink_asset(&self, item_id: &str, asset_id: &str) -> Result<(), AppError> {
        self.repository.unlink_asset(item_id, asset_id).await
    }

    async fn store_items(
        &self,
        workspace_id: &str,
        raw_items: Vec<RawNewsItem>,
        score_new_items: bool,
    ) -> Result<CaptureReport, AppError> {
        let mut report = CaptureReport {
            fetched: raw_items.len(),
            ..Default::default()
        };
        for raw in raw_items {
            let outcome = self
                .store_single(workspace_id, raw, score_new_items)
                .await?;
            match outcome.detail {
                Some(_) => {
                    report.stored += 1;
                    match outcome.scored {
                        Some(true) => report.scored += 1,
                        Some(false) => report.score_failures += 1,
                        None => {}
                    }
                }
                None => report.duplicates += 1,
            }
        }
        Ok(report)
    }

    /// Stores one raw item.
    ///
    /// Returns the created detail, if any (`None` means it was a duplicate), and
    /// whether scoring was attempted and whether it succeeded. Keeping those
    /// distinct lets `capture` report honest counts instead of inferring them.
    async fn store_single(
        &self,
        workspace_id: &str,
        raw: RawNewsItem,
        score_new_item: bool,
    ) -> Result<StoreOutcome, AppError> {
        let title = raw.title.trim();
        if title.is_empty() {
            return Err(AppError::Validation(
                "A sentiment item must have a title".to_string(),
            ));
        }
        let content = raw
            .content
            .as_deref()
            .map(|value| truncate_chars(value.trim(), MAX_STORED_CONTENT_CHARS));
        let language = SentimentLanguage::detect(&format!(
            "{} {}",
            title,
            raw.snippet.as_deref().unwrap_or_default()
        ));
        let hash = content_hash(workspace_id, title, raw.url.as_deref());
        let input = NewSentimentItem {
            workspace_id: workspace_id.to_string(),
            source_kind: raw.source_kind,
            source_id: raw.source_id,
            url: raw.url,
            title: title.to_string(),
            snippet: raw.snippet,
            content,
            language,
            content_hash: hash,
            published_at: raw.published_at,
        };

        let Some(stored) = self.repository.insert_if_new(input).await? else {
            return Ok(StoreOutcome::duplicate());
        };

        let mut outcome = StoreOutcome {
            detail: None,
            scored: None,
        };
        if score_new_item {
            // A scoring failure must not fail the import: the item stays visible
            // as "unscored" and can be retried from the UI.
            outcome.scored = Some(self.score_item(&stored).await.is_ok());
        }
        outcome.detail = Some(self.detail(&stored.id).await?);
        Ok(outcome)
    }

    async fn score_item(&self, item: &SentimentItem) -> Result<(), AppError> {
        let input = ScoreInput {
            title: item.title.clone(),
            body: item.content.clone(),
            language: item.language,
        };
        let output = self.sentiment_provider.score(&input).await?.validate()?;
        self.repository
            .upsert_score(
                &item.id,
                self.sentiment_provider.engine(),
                output.model_id.as_deref(),
                output.label,
                output.confidence,
                &output.rationale,
            )
            .await?;
        Ok(())
    }
}

fn require_workspace(workspace_id: &str) -> Result<&str, AppError> {
    let trimmed = workspace_id.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "A workspace id is required".to_string(),
        ));
    }
    Ok(trimmed)
}

/// Stable identity for de-duplication: workspace + normalised title + URL.
///
/// Deliberately excludes the body. Two captures of the same headline from the
/// same source are the same narrative even if the article text was edited, and
/// body-based hashing would re-insert on every refresh.
pub(crate) fn content_hash(workspace_id: &str, title: &str, url: Option<&str>) -> String {
    let normalised_title = title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let normalised_url = url.unwrap_or_default().trim().to_lowercase();
    let mut hasher = Sha256::new();
    hasher.update(workspace_id.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(normalised_title.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(normalised_url.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Truncates on a character boundary so multi-byte text is never split.
fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

/// Marks the service's capture start time so reports can state when the run
/// happened without the caller threading a clock through.
pub fn capture_started_at() -> chrono::DateTime<Utc> {
    Utc::now()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_hash_is_stable_and_whitespace_insensitive() {
        let a = content_hash("ws", "Data  Center Demand", Some("https://x.test/a"));
        let b = content_hash("ws", " data center demand ", Some("HTTPS://X.TEST/A"));
        let c = content_hash("other", "Data  Center Demand", Some("https://x.test/a"));
        assert_eq!(a, b, "case and whitespace must not change identity");
        assert_ne!(a, c, "workspaces must not share identity");
    }

    #[test]
    fn content_hash_ignores_body_edits() {
        // The signature takes no body, so an edited article keeps its identity.
        let before = content_hash("ws", "Headline", Some("https://x.test/a"));
        let after = content_hash("ws", "Headline", Some("https://x.test/a"));
        assert_eq!(before, after);
    }

    #[test]
    fn truncates_on_character_boundaries() {
        assert_eq!(truncate_chars("abcdef", 3), "abc");
        assert_eq!(truncate_chars("你好世界", 2), "你好");
        assert_eq!(truncate_chars("short", 10), "short");
    }

    #[test]
    fn rejects_blank_workspaces() {
        assert_eq!(
            require_workspace("   ")
                .expect_err("blank must fail")
                .code(),
            "VALIDATION"
        );
        assert_eq!(require_workspace(" ws ").unwrap(), "ws");
    }
}
