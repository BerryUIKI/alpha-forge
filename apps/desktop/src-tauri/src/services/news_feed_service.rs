// News feed configuration.
//
// Feed URLs are user settings, not agent output. Storing them in the existing
// settings key-value table avoids a new migration, and keeps the list readable
// by both the settings UI and `SentimentService` when it builds providers.
//
// URLs are validated here with the same policy used for every other outbound
// request (HTTPS only, public hostname, no credentials, no custom port), so a
// bad setting fails at write time rather than at capture time.

use crate::error::AppError;
use crate::providers::news::rss::MAX_FEEDS;
use crate::security::url_policy::normalize_research_url;
use crate::services::settings_service::SettingsService;

/// Settings key holding a JSON array of feed URLs.
pub const NEWS_FEEDS_SETTING_KEY: &str = "sentiment.news_feeds";

pub struct NewsFeedService<'a> {
    settings: &'a SettingsService,
}

impl<'a> NewsFeedService<'a> {
    pub fn new(settings: &'a SettingsService) -> Self {
        Self { settings }
    }

    /// Returns the configured feeds, newest configuration first order preserved.
    /// A malformed stored value is treated as "no feeds" rather than an error so
    /// a corrupted setting cannot block the sentiment page from loading.
    pub async fn list(&self) -> Result<Vec<String>, AppError> {
        let raw = self.settings.get(NEWS_FEEDS_SETTING_KEY).await?;
        Ok(raw.as_deref().and_then(parse_feeds).unwrap_or_default())
    }

    /// Validates and persists the full feed list.
    pub async fn save(&self, feeds: Vec<String>) -> Result<Vec<String>, AppError> {
        let normalized = normalize_feeds(feeds)?;
        let json = serde_json::to_string(&normalized)
            .map_err(|_| AppError::Internal("News feeds could not be serialised".to_string()))?;
        self.settings.set(NEWS_FEEDS_SETTING_KEY, &json).await?;
        Ok(normalized)
    }
}

/// Trims, drops empties, rejects duplicates, validates each URL, and enforces
/// the cap. Returns the cleaned list so the caller can show exactly what was
/// stored.
pub fn normalize_feeds(feeds: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut out: Vec<String> = Vec::new();
    for feed in feeds {
        let trimmed = feed.trim();
        if trimmed.is_empty() {
            continue;
        }
        let normalized = normalize_research_url(trimmed)?;
        if out.iter().any(|existing| existing == &normalized) {
            return Err(AppError::Validation(
                "News feed list contains a duplicate URL".to_string(),
            ));
        }
        out.push(normalized);
    }
    if out.len() > MAX_FEEDS {
        return Err(AppError::Validation(format!(
            "At most {MAX_FEEDS} news feeds may be configured"
        )));
    }
    Ok(out)
}

fn parse_feeds(raw: &str) -> Option<Vec<String>> {
    serde_json::from_str::<Vec<String>>(raw).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_deduplicates() {
        let feeds = normalize_feeds(vec![
            " https://a.test/feed ".into(),
            String::new(),
            "https://b.test/rss".into(),
        ])
        .expect("valid list");
        assert_eq!(feeds, vec!["https://a.test/feed", "https://b.test/rss"]);
    }

    #[test]
    fn rejects_non_https_and_local_targets() {
        for bad in [
            "http://a.test/feed",
            "https://localhost/feed",
            "https://127.0.0.1/f",
        ] {
            assert_eq!(
                normalize_feeds(vec![bad.into()])
                    .expect_err("must reject")
                    .code(),
                "VALIDATION",
                "{bad} should be rejected"
            );
        }
    }

    #[test]
    fn rejects_duplicates() {
        let error = normalize_feeds(vec![
            "https://a.test/feed".into(),
            "https://a.test/feed".into(),
        ])
        .expect_err("duplicate must be rejected");
        assert_eq!(error.code(), "VALIDATION");
    }

    #[test]
    fn enforces_the_cap() {
        let feeds = (0..=MAX_FEEDS)
            .map(|i| format!("https://a.test/{i}"))
            .collect();
        assert!(normalize_feeds(feeds).is_err());
    }

    #[test]
    fn malformed_stored_value_reads_as_empty() {
        assert!(parse_feeds("not json").is_none());
        assert_eq!(parse_feeds(r#"["https://a.test/feed"]"#).unwrap().len(), 1);
    }
}
