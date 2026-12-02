// RSS / Atom news provider.
//
// Real, key-free news source: reads a feed URL the user configures and maps
// entries to `RawNewsItem`. Feed URLs come from settings, never from agent
// output, and every fetch goes through `documents::web_import::fetch_text_resource`
// so HTTPS-only, public-host, size, and redirect policy all apply.
//
// Scope note: this adapter does *capture* only. It does not decide relevance.
// Symbol matching is substring-based on the entry text, which is intentionally
// conservative — the service de-duplicates and the user reviews before linking.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::sentiment::SentimentSourceKind;
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::documents::web_import::fetch_text_resource;
use crate::error::AppError;
use crate::providers::news::{
    NewsProvider, NewsProviderCapabilities, NewsQuery, NewsRateLimit, RawNewsItem,
};

/// Maximum number of feed URLs considered in one query. Bounded so a bad
/// setting cannot turn one capture into hundreds of outbound requests.
pub const MAX_FEEDS: usize = 20;

/// Maximum characters of entry body kept from a feed. Feed bodies are often
/// full articles; the provider clips them before they reach the service.
const MAX_ENTRY_CHARS: usize = 8_000;

#[derive(Debug)]
pub struct RssNewsProvider {
    feeds: Vec<String>,
}

impl RssNewsProvider {
    pub fn new(feeds: Vec<String>) -> Result<Self, AppError> {
        let feeds: Vec<String> = feeds
            .into_iter()
            .map(|feed| feed.trim().to_string())
            .filter(|feed| !feed.is_empty())
            .collect();
        if feeds.len() > MAX_FEEDS {
            return Err(AppError::Validation(format!(
                "At most {MAX_FEEDS} news feeds may be configured"
            )));
        }
        for feed in &feeds {
            crate::security::url_policy::normalize_research_url(feed)?;
        }
        Ok(Self { feeds })
    }

    pub fn is_configured(&self) -> bool {
        !self.feeds.is_empty()
    }
}

#[async_trait]
impl NewsProvider for RssNewsProvider {
    fn id(&self) -> &'static str {
        "RSS"
    }

    fn priority(&self) -> u32 {
        // Prefer a real feed over the fixture corpus when both are registered.
        0
    }

    fn capabilities(&self) -> NewsProviderCapabilities {
        NewsProviderCapabilities {
            requires_network: true,
            supports_symbol_query: true,
        }
    }

    fn rate_limit(&self) -> NewsRateLimit {
        // One request per feed per capture; keep it polite.
        NewsRateLimit::per_second(1)
    }

    async fn fetch_items(&self, query: &NewsQuery) -> Result<Vec<RawNewsItem>, AppError> {
        query.validate()?;
        if !self.is_configured() {
            return Ok(Vec::new());
        }

        let mut items: Vec<RawNewsItem> = Vec::new();
        let mut last_error: Option<AppError> = None;

        for feed in &self.feeds {
            // A single unreachable feed must not sink the whole capture, but if
            // every feed fails the caller should learn why.
            match fetch_text_resource(
                feed,
                "application/rss+xml, application/atom+xml, application/xml, text/xml;q=0.9",
                &[
                    "application/rss+xml",
                    "application/atom+xml",
                    "application/xml",
                    "text/xml",
                ],
                "News feed",
            )
            .await
            {
                Ok(resource) => {
                    let parsed = parse_feed(&resource.body, &resource.url);
                    match parsed {
                        Ok(mut entries) => items.append(&mut entries),
                        Err(error) => last_error = Some(error),
                    }
                }
                Err(error) => last_error = Some(error),
            }
        }

        if items.is_empty() {
            if let Some(error) = last_error {
                return Err(error);
            }
            return Ok(Vec::new());
        }

        items.retain(|item| matches_symbols(item, &query.symbols));
        if let Some(since) = query.since {
            items.retain(|item| item.published_at.is_none_or(|published| published >= since));
        }
        items.sort_by_key(|item| std::cmp::Reverse(item.published_at));
        items.truncate(query.limit);
        Ok(items)
    }
}

/// Case-insensitive substring match against symbol, title, and body.
/// An empty symbol list keeps everything, matching the fixture provider.
fn matches_symbols(item: &RawNewsItem, symbols: &[String]) -> bool {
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

/// Parses RSS 2.0 or Atom into raw items. Unknown elements are skipped rather
/// than rejected, because real feeds carry vendor extensions.
pub fn parse_feed(body: &str, feed_url: &str) -> Result<Vec<RawNewsItem>, AppError> {
    let trimmed = body.trim_start();
    if trimmed.is_empty() {
        return Err(AppError::Validation("News feed was empty".to_string()));
    }
    // quick-xml is lenient, so a sanity check on the root element keeps HTML
    // error pages from being parsed as feeds.
    if !(trimmed.starts_with("<?xml")
        || trimmed.starts_with("<rss")
        || trimmed.starts_with("<feed"))
    {
        return Err(AppError::Validation(
            "News feed was not XML; the URL may not point at a feed".to_string(),
        ));
    }

    let mut reader = Reader::from_str(body);

    let mut items: Vec<RawNewsItem> = Vec::new();
    let mut current: Option<PendingEntry> = None;
    let mut buf = Vec::new();
    // Tracks which element the current text belongs to (only within <item>/<entry>).
    let mut open_tag = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(event)) => {
                let name = local_name(event.name().as_ref());
                match name.as_str() {
                    "item" | "entry" => current = Some(PendingEntry::default()),
                    _ => {
                        if current.is_some() {
                            open_tag = name.clone();
                        }
                    }
                }
                // Atom links carry the URL in an attribute rather than text.
                if current.is_some() && name == "link" {
                    if let Some(href) = attribute(&event, b"href") {
                        if let Some(entry) = current.as_mut() {
                            if entry.url.is_none() {
                                entry.url = Some(href);
                            }
                        }
                    }
                }
            }
            Ok(Event::Empty(event)) => {
                // Atom links are self-closing: <link href="..."/>
                if current.is_some() && local_name(event.name().as_ref()) == "link" {
                    if let Some(href) = attribute(&event, b"href") {
                        if let Some(entry) = current.as_mut() {
                            if entry.url.is_none() {
                                entry.url = Some(href);
                            }
                        }
                    }
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                // quick-xml 0.41 emits `&amp;` as a separate GeneralRef event
                // rather than folding it into the surrounding Text event, so the
                // entity has to be resolved and appended explicitly.
                if let Some(entry) = current.as_mut() {
                    if let Ok(name) = reference.decode() {
                        if let Some(resolved) =
                            quick_xml::escape::resolve_predefined_entity(name.as_ref())
                        {
                            entry.assign(&open_tag, resolved);
                        }
                    }
                }
            }
            Ok(Event::Text(text)) => {
                if let Some(entry) = current.as_mut() {
                    // `decode` only handles encoding; entity references such as
                    // `&amp;` need `unescape` or they are silently dropped.
                    if let Ok(decoded) = text.decode() {
                        if let Ok(value) = quick_xml::escape::unescape(&decoded) {
                            entry.assign(&open_tag, value.as_ref());
                        }
                    }
                }
            }
            Ok(Event::CData(data)) => {
                if let Some(entry) = current.as_mut() {
                    if let Ok(value) = std::str::from_utf8(&data) {
                        entry.assign(&open_tag, value);
                    }
                }
            }
            Ok(Event::End(event)) => {
                let name = local_name(event.name().as_ref());
                if name == "item" || name == "entry" {
                    if let Some(entry) = current.take() {
                        if let Some(item) = entry.finish(feed_url) {
                            items.push(item);
                        }
                    }
                }
                open_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                return Err(AppError::Validation(
                    "News feed XML could not be parsed".to_string(),
                ))
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(items)
}

fn local_name(name: &[u8]) -> String {
    let full = String::from_utf8_lossy(name);
    full.rsplit(':').next().unwrap_or(&full).to_lowercase()
}

fn attribute(event: &quick_xml::events::BytesStart<'_>, key: &[u8]) -> Option<String> {
    event
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.as_ref() == key)
        .and_then(|attribute| String::from_utf8(attribute.value.into_owned()).ok())
}

#[derive(Default)]
struct PendingEntry {
    title: Option<String>,
    summary: Option<String>,
    content: Option<String>,
    url: Option<String>,
    published: Option<String>,
    guid: Option<String>,
}

impl PendingEntry {
    /// Appends rather than overwrites: XML splits text on entity boundaries, so
    /// "Company &amp; sector" arrives as three separate text events that must be
    /// rejoined.
    fn assign(&mut self, tag: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        let slot = match tag {
            "title" => &mut self.title,
            "description" | "summary" => &mut self.summary,
            "encoded" | "content" => &mut self.content,
            "pubdate" | "published" | "updated" => &mut self.published,
            "guid" | "id" => &mut self.guid,
            "link" => &mut self.url,
            _ => return,
        };
        match slot {
            Some(existing) => existing.push_str(value),
            None => *slot = Some(value.to_string()),
        }
    }

    fn finish(self, feed_url: &str) -> Option<RawNewsItem> {
        let title = self
            .title
            .map(|title| collapse_ws(&strip_markup(&title)))
            .filter(|title| !title.is_empty())?;
        let content = self
            .content
            .or_else(|| self.summary.clone())
            .map(|value| collapse_ws(&strip_markup(&value)))
            .map(|value| truncate_chars(&value, MAX_ENTRY_CHARS))
            .filter(|value| !value.is_empty());
        let snippet = self
            .summary
            .map(|value| collapse_ws(&strip_markup(&value)))
            .filter(|value| !value.is_empty())
            .map(|value| truncate_chars(&value, 500));

        Some(RawNewsItem {
            source_kind: SentimentSourceKind::NewsApi,
            source_id: self.guid.or_else(|| self.url.clone()),
            url: self.url.or_else(|| Some(feed_url.to_string())),
            title,
            snippet,
            content,
            published_at: self.published.as_deref().and_then(parse_date),
        })
    }
}

/// Feed bodies are frequently HTML or escaped markup. Strip tags so the stored
/// item is text; the score is computed from prose, not markup.
fn strip_markup(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Collapses runs of whitespace to single spaces.
fn collapse_ws(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect()
}

/// Accepts RFC 822/1123 (RSS) and RFC 3339 (Atom). Returns `None` rather than
/// failing the entry when a feed uses an unrecognised format.
fn parse_date(value: &str) -> Option<DateTime<Utc>> {
    let value = value.trim();
    if let Ok(parsed) = DateTime::parse_from_rfc3339(value) {
        return Some(parsed.with_timezone(&Utc));
    }
    // RSS 2.0 uses RFC 822/2822, which chrono parses directly. Building it from
    // a custom format string fails on locale-dependent day and month names.
    if let Ok(parsed) = DateTime::parse_from_rfc2822(value) {
        return Some(parsed.with_timezone(&Utc));
    }
    chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .ok()
        .map(|naive| naive.and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RSS: &str = r#"<?xml version="1.0"?>
<rss version="2.0"><channel><title>Feed</title>
<item>
  <title>Data-center demand stays ahead of supply</title>
  <link>https://example.com/a</link>
  <description>Hyperscaler capex was raised again.</description>
  <pubDate>Thu, 26 Nov 2026 10:00:00 +0000</pubDate>
  <guid>a-1</guid>
</item>
<item>
  <title>Company &amp; sector update</title>
  <link>https://example.com/b</link>
  <description><![CDATA[<p>Margins held <b>flat</b>.</p>]]></description>
</item>
</channel></rss>"#;

    const ATOM: &str = r#"<?xml version="1.0"?>
<feed xmlns="http://www.w3.org/2005/Atom"><title>Feed</title>
<entry>
  <title>Atom entry</title>
  <link href="https://example.com/atom"/>
  <summary>Atom summary text</summary>
  <updated>2026-11-26T10:00:00Z</updated>
  <id>urn:atom:1</id>
</entry>
</feed>"#;

    #[test]
    fn parses_rss_items() {
        let items = parse_feed(RSS, "https://example.com/feed").unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Data-center demand stays ahead of supply");
        assert_eq!(items[0].url.as_deref(), Some("https://example.com/a"));
        assert_eq!(items[0].source_id.as_deref(), Some("a-1"));
        assert!(items[0].published_at.is_some());
    }

    #[test]
    fn unescapes_entities_and_strips_markup_from_description() {
        let items = parse_feed(RSS, "https://example.com/feed").unwrap();
        assert_eq!(items[1].title, "Company & sector update");
        let content = items[1].content.as_deref().unwrap();
        assert!(!content.contains('<'), "markup must be stripped: {content}");
        assert!(content.contains("flat"));
    }

    #[test]
    fn parses_atom_entries_with_attribute_links() {
        let items = parse_feed(ATOM, "https://example.com/atom.xml").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Atom entry");
        assert_eq!(items[0].url.as_deref(), Some("https://example.com/atom"));
        assert!(items[0].published_at.is_some());
    }

    #[test]
    fn rejects_html_error_pages() {
        let error =
            parse_feed("<html><body>Not found</body></html>", "https://x.test").unwrap_err();
        assert_eq!(error.code(), "VALIDATION");
    }

    #[test]
    fn rejects_empty_body() {
        assert!(parse_feed("   ", "https://x.test").is_err());
    }

    #[test]
    fn entries_without_titles_are_dropped() {
        let feed = r#"<?xml version="1.0"?><rss><channel><item><link>https://x.test/a</link></item></channel></rss>"#;
        assert!(parse_feed(feed, "https://x.test/feed").unwrap().is_empty());
    }

    #[test]
    fn symbol_filter_is_case_insensitive_and_empty_keeps_all() {
        let items = parse_feed(RSS, "https://example.com/feed").unwrap();
        let nvda = vec!["NVDA".to_string()];
        let demand = vec!["demand".to_string()];
        assert_eq!(
            items
                .iter()
                .filter(|item| matches_symbols(item, &nvda))
                .count(),
            0
        );
        assert_eq!(
            items
                .iter()
                .filter(|item| matches_symbols(item, &demand))
                .count(),
            1
        );
        assert_eq!(
            items
                .iter()
                .filter(|item| matches_symbols(item, &[]))
                .count(),
            2
        );
    }

    #[test]
    fn rejects_more_than_the_feed_cap() {
        let feeds = (0..=MAX_FEEDS)
            .map(|i| format!("https://x.test/{i}"))
            .collect();
        assert!(RssNewsProvider::new(feeds).is_err());
    }

    #[test]
    fn rejects_non_https_feed_urls() {
        let error = RssNewsProvider::new(vec!["http://x.test/feed".to_string()]).unwrap_err();
        assert_eq!(error.code(), "VALIDATION");
    }

    #[tokio::test]
    async fn unconfigured_provider_returns_nothing() {
        let provider = RssNewsProvider::new(Vec::new()).unwrap();
        let items = provider
            .fetch_items(&NewsQuery::new(Vec::new()))
            .await
            .unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn parses_rfc822_and_rfc3339_dates() {
        // 2026-11-26 is a Thursday; RFC 2822 rejects a mismatched weekday.
        assert!(parse_date("Thu, 26 Nov 2026 10:00:00 +0000").is_some());
        assert!(parse_date("2026-11-26T10:00:00Z").is_some());
        assert!(parse_date("not a date").is_none());
    }
}
