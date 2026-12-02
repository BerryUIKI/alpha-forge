// Sentiment service tests.
//
// These exercise the orchestration path against a real in-memory SQLite schema
// and deterministic provider doubles, so they cover de-duplication, capture
// accounting, and the "scoring failure must not lose the item" rule.

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use domain::sentiment::{SentimentEngine, SentimentLabel, SentimentSourceKind};
    use sqlx::SqlitePool;

    use crate::database::repositories::sentiment_repository::{
        SentimentFilter, SentimentRepository,
    };
    use crate::error::AppError;
    use crate::providers::news::{
        NewsProvider, NewsProviderCapabilities, NewsQuery, NewsRateLimit, RawNewsItem,
    };
    use crate::providers::sentiment::{ScoreInput, ScoreOutput, SentimentProvider};
    use crate::services::sentiment_service::{FeedUrlSource, SentimentService};

    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        sqlx::query(
            r#"
            CREATE TABLE workspaces (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL);
            CREATE TABLE assets (id TEXT PRIMARY KEY NOT NULL);
            CREATE TABLE sentiment_items (
                id TEXT PRIMARY KEY NOT NULL,
                workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
                source_kind TEXT NOT NULL,
                source_id TEXT,
                url TEXT,
                title TEXT NOT NULL,
                snippet TEXT,
                content TEXT,
                language TEXT NOT NULL DEFAULT 'unknown',
                content_hash TEXT NOT NULL,
                published_at TEXT,
                retrieved_at TEXT NOT NULL,
                dismissed_at TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                UNIQUE (workspace_id, content_hash)
            );
            CREATE TABLE sentiment_scores (
                id TEXT PRIMARY KEY NOT NULL,
                item_id TEXT NOT NULL REFERENCES sentiment_items(id) ON DELETE CASCADE,
                engine TEXT NOT NULL,
                model_id TEXT,
                label TEXT NOT NULL,
                confidence INTEGER NOT NULL,
                rationale TEXT NOT NULL,
                scored_at TEXT NOT NULL,
                UNIQUE (item_id, engine)
            );
            CREATE TABLE sentiment_item_assets (
                item_id TEXT NOT NULL REFERENCES sentiment_items(id) ON DELETE CASCADE,
                asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
                linked_at TEXT NOT NULL,
                PRIMARY KEY (item_id, asset_id)
            );
            INSERT INTO workspaces (id, name) VALUES ('ws-1', 'Workspace');
            INSERT INTO assets (id) VALUES ('asset-1');
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();
        pool
    }

    struct StubNewsProvider {
        items: Vec<RawNewsItem>,
    }

    #[async_trait]
    impl NewsProvider for StubNewsProvider {
        fn id(&self) -> &'static str {
            "STUB"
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
        async fn fetch_items(&self, _query: &NewsQuery) -> Result<Vec<RawNewsItem>, AppError> {
            Ok(self.items.clone())
        }
    }

    struct StubSentimentProvider {
        fail: bool,
    }

    #[async_trait]
    impl SentimentProvider for StubSentimentProvider {
        fn engine(&self) -> SentimentEngine {
            SentimentEngine::Fixture
        }
        fn model_id(&self) -> Option<String> {
            Some("stub-model".to_string())
        }
        async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError> {
            if self.fail {
                return Err(AppError::Timeout("stub timed out".to_string()));
            }
            let text = format!(
                "{} {}",
                input.title,
                input.body.as_deref().unwrap_or_default()
            )
            .to_lowercase();
            let (label, confidence) = if text.contains("demand") || text.contains("需求") {
                (SentimentLabel::Positive, 80)
            } else if text.contains("control") || text.contains("管制") {
                (SentimentLabel::Negative, 75)
            } else {
                (SentimentLabel::Neutral, 50)
            };
            Ok(ScoreOutput {
                label,
                confidence,
                rationale: "stub rationale".to_string(),
                model_id: Some("stub-model".to_string()),
            })
        }
    }

    fn raw(title: &str, url: &str) -> RawNewsItem {
        RawNewsItem {
            source_kind: SentimentSourceKind::Fixture,
            source_id: None,
            url: Some(url.to_string()),
            title: title.to_string(),
            snippet: None,
            content: Some(format!("{title} body")),
            published_at: None,
        }
    }

    fn service(pool: SqlitePool, items: Vec<RawNewsItem>, scoring_fails: bool) -> SentimentService {
        SentimentService::new(
            Arc::new(SentimentRepository::new(pool)),
            vec![Arc::new(StubNewsProvider { items })],
            Arc::new(StubSentimentProvider {
                fail: scoring_fails,
            }),
        )
    }

    #[tokio::test]
    async fn capture_stores_and_scores_new_items() {
        let service = service(
            setup_test_db().await,
            vec![
                raw("Demand stays strong", "https://example.com/a"),
                raw("Export controls widen", "https://example.com/b"),
            ],
            false,
        );

        let report = service
            .capture("ws-1", Vec::new(), true)
            .await
            .expect("capture must succeed");

        assert_eq!(report.fetched, 2);
        assert_eq!(report.stored, 2);
        assert_eq!(report.duplicates, 0);
        assert_eq!(report.scored, 2);
        assert_eq!(report.score_failures, 0);

        let items = service
            .list(SentimentFilter::for_workspace("ws-1"))
            .await
            .unwrap();
        assert_eq!(items.len(), 2);
        let labels: Vec<_> = items
            .iter()
            .filter_map(|row| row.score.as_ref().map(|score| score.label))
            .collect();
        assert!(labels.contains(&SentimentLabel::Positive));
        assert!(labels.contains(&SentimentLabel::Negative));
    }

    #[tokio::test]
    async fn capture_is_idempotent_across_runs() {
        let pool = setup_test_db().await;
        let items = vec![raw("Demand stays strong", "https://example.com/a")];

        let first = service(pool.clone(), items.clone(), false)
            .capture("ws-1", Vec::new(), false)
            .await
            .unwrap();
        assert_eq!((first.stored, first.duplicates), (1, 0));

        let second = service(pool, items, false)
            .capture("ws-1", Vec::new(), false)
            .await
            .unwrap();
        assert_eq!(second.fetched, 1);
        assert_eq!(second.stored, 0);
        assert_eq!(second.duplicates, 1);
    }

    #[tokio::test]
    async fn capture_without_scoring_leaves_items_unscored() {
        let service = service(
            setup_test_db().await,
            vec![raw("Demand stays strong", "https://example.com/a")],
            false,
        );

        let report = service.capture("ws-1", Vec::new(), false).await.unwrap();
        assert_eq!(report.stored, 1);
        assert_eq!(report.scored, 0);

        let summary = service.summary("ws-1").await.unwrap();
        assert_eq!(summary.unscored, 1);
    }

    #[tokio::test]
    async fn scoring_failure_keeps_the_item_and_is_reported() {
        let service = service(
            setup_test_db().await,
            vec![raw("Demand stays strong", "https://example.com/a")],
            true,
        );

        let report = service
            .capture("ws-1", Vec::new(), true)
            .await
            .expect("a scoring failure must not fail capture");

        assert_eq!(report.stored, 1, "the item must still be persisted");
        assert_eq!(report.scored, 0);
        assert_eq!(report.score_failures, 1);

        let summary = service.summary("ws-1").await.unwrap();
        assert_eq!(summary.total, 1);
        assert_eq!(summary.unscored, 1);
    }

    #[tokio::test]
    async fn rescore_replaces_the_previous_verdict() {
        let service = service(
            setup_test_db().await,
            vec![raw("Demand stays strong", "https://example.com/a")],
            false,
        );
        service.capture("ws-1", Vec::new(), false).await.unwrap();

        let items = service
            .list(SentimentFilter::for_workspace("ws-1"))
            .await
            .unwrap();
        let id = items[0].item.id.clone();
        assert!(items[0].score.is_none());

        let detail = service.rescore(&id).await.expect("rescore must succeed");
        assert_eq!(detail.scores.len(), 1);
        assert_eq!(detail.scores[0].label, SentimentLabel::Positive);
    }

    #[tokio::test]
    async fn rescore_reports_not_found_for_unknown_items() {
        let service = service(setup_test_db().await, Vec::new(), false);
        assert_eq!(
            service
                .rescore("missing")
                .await
                .expect_err("unknown item must fail")
                .code(),
            "NOT_FOUND"
        );
    }

    #[tokio::test]
    async fn import_text_requires_a_title() {
        let service = service(setup_test_db().await, Vec::new(), false);
        assert_eq!(
            service
                .import_text("ws-1", "  ", "body", false)
                .await
                .expect_err("blank title must fail")
                .code(),
            "VALIDATION"
        );
    }

    #[tokio::test]
    async fn import_text_stores_and_scores() {
        let service = service(setup_test_db().await, Vec::new(), false);
        let detail = service
            .import_text("ws-1", "数据中心需求强劲", "云厂商上调资本开支", true)
            .await
            .expect("import must succeed")
            .expect("first import is not a duplicate");

        assert_eq!(detail.item.source_kind, SentimentSourceKind::Text);
        assert_eq!(detail.scores.len(), 1);
        assert_eq!(detail.scores[0].label, SentimentLabel::Positive);

        // Same title and no URL: treated as a duplicate.
        let again = service
            .import_text("ws-1", "数据中心需求强劲", "不同的正文", false)
            .await
            .unwrap();
        assert!(again.is_none());
    }

    #[tokio::test]
    async fn capture_rejects_a_blank_workspace() {
        let service = service(setup_test_db().await, Vec::new(), false);
        assert_eq!(
            service
                .capture("  ", Vec::new(), false)
                .await
                .expect_err("blank workspace must fail")
                .code(),
            "VALIDATION"
        );
    }

    #[tokio::test]
    async fn linking_assets_requires_both_ids_and_is_idempotent() {
        let service = service(
            setup_test_db().await,
            vec![raw("Demand stays strong", "https://example.com/a")],
            false,
        );
        service.capture("ws-1", Vec::new(), false).await.unwrap();
        let id = service
            .list(SentimentFilter::for_workspace("ws-1"))
            .await
            .unwrap()[0]
            .item
            .id
            .clone();

        service.link_asset(&id, "asset-1").await.unwrap();
        service.link_asset(&id, "asset-1").await.unwrap();

        let detail = service.detail(&id).await.unwrap();
        assert_eq!(detail.asset_ids, vec!["asset-1".to_string()]);

        assert_eq!(
            service
                .link_asset(&id, "  ")
                .await
                .expect_err("blank asset must fail")
                .code(),
            "VALIDATION"
        );

        service.unlink_asset(&id, "asset-1").await.unwrap();
        assert!(service.detail(&id).await.unwrap().asset_ids.is_empty());
    }

    #[tokio::test]
    async fn detail_reports_not_found_for_unknown_items() {
        let service = service(setup_test_db().await, Vec::new(), false);
        assert_eq!(
            service
                .detail("missing")
                .await
                .expect_err("unknown item must fail")
                .code(),
            "NOT_FOUND"
        );
    }

    #[tokio::test]
    async fn active_provider_and_engine_are_exposed() {
        let service = service(setup_test_db().await, Vec::new(), false);
        assert_eq!(
            service.active_news_provider().map(|provider| provider.id()),
            Some("STUB")
        );
        assert_eq!(service.sentiment_engine(), SentimentEngine::Fixture);
    }

    #[tokio::test]
    async fn capture_uses_the_lowest_priority_provider() {
        let pool = setup_test_db().await;
        let service = SentimentService::new(
            Arc::new(SentimentRepository::new(pool)),
            vec![Arc::new(StubNewsProvider {
                items: vec![raw("Second provider", "https://example.com/2")],
            })],
            Arc::new(StubSentimentProvider { fail: false }),
        );
        assert_eq!(
            service
                .active_news_provider()
                .map(|provider| provider.priority()),
            Some(1)
        );
    }

    struct FixedFeedSource(Vec<String>);

    #[async_trait]
    impl FeedUrlSource for FixedFeedSource {
        async fn feed_urls(&self) -> Result<Vec<String>, AppError> {
            Ok(self.0.clone())
        }
    }

    #[tokio::test]
    async fn configured_feeds_take_precedence_over_the_static_provider() {
        let pool = setup_test_db().await;
        let service = SentimentService::new(
            Arc::new(SentimentRepository::new(pool)),
            vec![Arc::new(StubNewsProvider { items: Vec::new() })],
            Arc::new(StubSentimentProvider { fail: false }),
        )
        .with_feed_source(Arc::new(FixedFeedSource(vec![
            "https://example.com/feed.xml".to_string(),
        ])));

        assert_eq!(
            service.active_news_provider_id().await.unwrap(),
            Some("RSS"),
            "a configured feed must win over the fixture corpus"
        );
    }

    #[tokio::test]
    async fn empty_feed_configuration_falls_back_to_the_static_provider() {
        let pool = setup_test_db().await;
        let service = SentimentService::new(
            Arc::new(SentimentRepository::new(pool)),
            vec![Arc::new(StubNewsProvider { items: Vec::new() })],
            Arc::new(StubSentimentProvider { fail: false }),
        )
        .with_feed_source(Arc::new(FixedFeedSource(Vec::new())));

        assert_eq!(
            service.active_news_provider_id().await.unwrap(),
            Some("STUB")
        );
    }

    #[tokio::test]
    async fn invalid_stored_feed_surfaces_a_validation_error() {
        let pool = setup_test_db().await;
        let service = SentimentService::new(
            Arc::new(SentimentRepository::new(pool)),
            vec![Arc::new(StubNewsProvider { items: Vec::new() })],
            Arc::new(StubSentimentProvider { fail: false }),
        )
        .with_feed_source(Arc::new(FixedFeedSource(vec![
            "http://insecure.test/feed".to_string()
        ])));

        let error = service
            .active_news_provider_id()
            .await
            .expect_err("an invalid stored feed must be reported");
        assert_eq!(error.code(), "VALIDATION");
    }
}
