// Sentiment repository tests.

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use sqlx::SqlitePool;

    use crate::database::repositories::sentiment_repository::{
        SentimentFilter, SentimentRepository,
    };
    use domain::sentiment::{
        NewSentimentItem, SentimentEngine, SentimentLabel, SentimentLanguage, SentimentSourceKind,
    };

    /// Builds the minimum schema the sentiment repository touches. Migrations
    /// are covered separately in `migrations_test.rs`; these tests stay focused
    /// on query behaviour.
    async fn setup_test_db() -> SqlitePool {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        sqlx::query(
            r#"
            CREATE TABLE workspaces (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL
            );
            CREATE TABLE assets (
                id TEXT PRIMARY KEY NOT NULL
            );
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
            INSERT INTO assets (id) VALUES ('asset-2');
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();
        pool
    }

    fn item(hash: &str, title: &str) -> NewSentimentItem {
        NewSentimentItem {
            workspace_id: "ws-1".to_string(),
            source_kind: SentimentSourceKind::Fixture,
            source_id: None,
            url: None,
            title: title.to_string(),
            snippet: None,
            content: None,
            language: SentimentLanguage::En,
            content_hash: hash.to_string(),
            published_at: None,
        }
    }

    #[tokio::test]
    async fn inserts_an_item_and_reads_it_back() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let created = repo
            .insert_if_new(item("hash-1", "Demand is strong"))
            .await
            .expect("insert must succeed")
            .expect("first insert must not deduplicate");

        assert_eq!(created.title, "Demand is strong");
        assert_eq!(created.language, SentimentLanguage::En);
        assert_eq!(created.workspace_id, "ws-1");
        assert!(created.dismissed_at.is_none());

        let reloaded = repo
            .get_item(&created.id)
            .await
            .expect("get must succeed")
            .expect("item must exist");
        assert_eq!(reloaded.id, created.id);
    }

    #[tokio::test]
    async fn duplicate_content_hash_is_deduplicated() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let first = repo
            .insert_if_new(item("same-hash", "Headline"))
            .await
            .expect("insert must succeed");
        let second = repo
            .insert_if_new(item("same-hash", "Headline copy"))
            .await
            .expect("duplicate insert must not error");

        assert!(first.is_some());
        assert!(second.is_none(), "duplicate must be reported as skipped");
    }

    #[tokio::test]
    async fn rejects_items_without_a_title_or_hash() {
        let repo = SentimentRepository::new(setup_test_db().await);
        assert_eq!(
            repo.insert_if_new(item("hash", "  "))
                .await
                .expect_err("blank title must fail")
                .code(),
            "VALIDATION"
        );
        assert_eq!(
            repo.insert_if_new(item("  ", "Title"))
                .await
                .expect_err("blank hash must fail")
                .code(),
            "VALIDATION"
        );
    }

    #[tokio::test]
    async fn upsert_score_replaces_the_previous_verdict_from_the_same_engine() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let item = repo
            .insert_if_new(item("h", "Headline"))
            .await
            .unwrap()
            .unwrap();

        repo.upsert_score(
            &item.id,
            SentimentEngine::Llm,
            Some("model-a"),
            SentimentLabel::Positive,
            80,
            "Guidance raised.",
        )
        .await
        .expect("first score must store");
        repo.upsert_score(
            &item.id,
            SentimentEngine::Llm,
            Some("model-b"),
            SentimentLabel::Neutral,
            40,
            "Revised after update.",
        )
        .await
        .expect("re-score must store");

        let scores = repo.list_scores_for(&item.id).await.unwrap();
        assert_eq!(scores.len(), 1, "one row per (item, engine)");
        assert_eq!(scores[0].label, SentimentLabel::Neutral);
        assert_eq!(scores[0].model_id.as_deref(), Some("model-b"));
    }

    #[tokio::test]
    async fn keeps_one_score_per_engine_so_engines_can_coexist() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let item = repo
            .insert_if_new(item("h", "Headline"))
            .await
            .unwrap()
            .unwrap();

        repo.upsert_score(
            &item.id,
            SentimentEngine::Llm,
            Some("cloud"),
            SentimentLabel::Positive,
            80,
            "Raised guidance.",
        )
        .await
        .unwrap();
        repo.upsert_score(
            &item.id,
            SentimentEngine::Local,
            Some("local-en"),
            SentimentLabel::Neutral,
            55,
            "Mixed signals.",
        )
        .await
        .unwrap();

        let scores = repo.list_scores_for(&item.id).await.unwrap();
        assert_eq!(scores.len(), 2);

        // The UI prefers the LLM verdict.
        let best = repo.best_score_for(&item.id).await.unwrap().unwrap();
        assert_eq!(best.engine, SentimentEngine::Llm);
    }

    #[tokio::test]
    async fn rejects_out_of_range_confidence_and_blank_rationale() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let item = repo
            .insert_if_new(item("h", "Headline"))
            .await
            .unwrap()
            .unwrap();

        assert_eq!(
            repo.upsert_score(
                &item.id,
                SentimentEngine::Llm,
                None,
                SentimentLabel::Positive,
                101,
                "x"
            )
            .await
            .expect_err("confidence above 100 must fail")
            .code(),
            "VALIDATION"
        );
        assert_eq!(
            repo.upsert_score(
                &item.id,
                SentimentEngine::Llm,
                None,
                SentimentLabel::Positive,
                50,
                "   "
            )
            .await
            .expect_err("blank rationale must fail")
            .code(),
            "VALIDATION"
        );
    }

    #[tokio::test]
    async fn filters_by_asset_label_and_dismissal() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let positive = repo
            .insert_if_new(item("h1", "Positive one"))
            .await
            .unwrap()
            .unwrap();
        let negative = repo
            .insert_if_new(item("h2", "Negative one"))
            .await
            .unwrap()
            .unwrap();

        repo.upsert_score(
            &positive.id,
            SentimentEngine::Llm,
            None,
            SentimentLabel::Positive,
            90,
            "Strong demand.",
        )
        .await
        .unwrap();
        repo.upsert_score(
            &negative.id,
            SentimentEngine::Llm,
            None,
            SentimentLabel::Negative,
            70,
            "Controls widened.",
        )
        .await
        .unwrap();
        repo.link_asset(&positive.id, "asset-1").await.unwrap();

        let by_asset = repo
            .list_items(SentimentFilter::for_workspace("ws-1").with_asset("asset-1"))
            .await
            .unwrap();
        assert_eq!(by_asset.len(), 1);
        assert_eq!(by_asset[0].item.id, positive.id);

        let by_label = repo
            .list_items(SentimentFilter::for_workspace("ws-1").with_label(SentimentLabel::Negative))
            .await
            .unwrap();
        assert_eq!(by_label.len(), 1);
        assert_eq!(by_label[0].item.id, negative.id);

        repo.dismiss(&negative.id).await.unwrap();
        let visible = repo
            .list_items(SentimentFilter::for_workspace("ws-1"))
            .await
            .unwrap();
        assert_eq!(visible.len(), 1, "dismissed items leave the default list");

        let all = repo
            .list_items(SentimentFilter::for_workspace("ws-1").including_dismissed())
            .await
            .unwrap();
        assert_eq!(all.len(), 2);
    }

    #[tokio::test]
    async fn dismiss_reports_not_found_for_unknown_items() {
        let repo = SentimentRepository::new(setup_test_db().await);
        assert_eq!(
            repo.dismiss("missing")
                .await
                .expect_err("unknown item must fail")
                .code(),
            "NOT_FOUND"
        );
    }

    #[tokio::test]
    async fn summary_counts_labels_unscored_and_dismissed() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let a = repo.insert_if_new(item("a", "A")).await.unwrap().unwrap();
        let b = repo.insert_if_new(item("b", "B")).await.unwrap().unwrap();
        let c = repo.insert_if_new(item("c", "C")).await.unwrap().unwrap();
        let d = repo.insert_if_new(item("d", "D")).await.unwrap().unwrap();

        for (id, label) in [
            (&a.id, SentimentLabel::Positive),
            (&b.id, SentimentLabel::Positive),
            (&c.id, SentimentLabel::Negative),
        ] {
            repo.upsert_score(id, SentimentEngine::Llm, None, label, 60, "reason")
                .await
                .unwrap();
        }
        repo.dismiss(&d.id).await.unwrap();

        let summary = repo.summary("ws-1").await.unwrap();
        assert_eq!(summary.total, 3, "dismissed items are excluded");
        assert_eq!(summary.positive, 2);
        assert_eq!(summary.negative, 1);
        assert_eq!(summary.neutral, 0);
        assert_eq!(summary.unscored, 0);
        assert_eq!(summary.dismissed, 1);
    }

    #[tokio::test]
    async fn summary_counts_unscored_items() {
        let repo = SentimentRepository::new(setup_test_db().await);
        repo.insert_if_new(item("a", "A")).await.unwrap().unwrap();
        let summary = repo.summary("ws-1").await.unwrap();
        assert_eq!(summary.total, 1);
        assert_eq!(summary.unscored, 1);
        assert_eq!(summary.positive + summary.negative + summary.neutral, 0);
    }

    #[tokio::test]
    async fn rejects_listing_without_a_workspace() {
        let repo = SentimentRepository::new(setup_test_db().await);
        assert_eq!(
            repo.list_items(SentimentFilter::for_workspace("  "))
                .await
                .expect_err("blank workspace must fail")
                .code(),
            "VALIDATION"
        );
    }

    #[tokio::test]
    async fn digest_counts_only_items_linked_to_the_asset() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let linked = repo
            .insert_if_new(item("h1", "Linked positive"))
            .await
            .unwrap()
            .unwrap();
        let other = repo
            .insert_if_new(item("h2", "Unlinked negative"))
            .await
            .unwrap()
            .unwrap();

        repo.upsert_score(
            &linked.id,
            SentimentEngine::Llm,
            None,
            SentimentLabel::Positive,
            80,
            "Demand strong.",
        )
        .await
        .unwrap();
        repo.upsert_score(
            &other.id,
            SentimentEngine::Llm,
            None,
            SentimentLabel::Negative,
            70,
            "Guidance cut.",
        )
        .await
        .unwrap();
        repo.link_asset(&linked.id, "asset-1").await.unwrap();

        let digest = repo
            .digest_for_asset("ws-1", "asset-1", None)
            .await
            .expect("digest must succeed");

        assert_eq!(digest.total, 1, "unlinked items must not count");
        assert_eq!(digest.positive, 1);
        assert_eq!(digest.negative, 0, "another asset's item must not leak in");
        assert_eq!(digest.unscored, 0);
        assert!(digest.latest_retrieved_at.is_some());
        assert_eq!(
            digest.recent, 0,
            "no window asked for means no recent count"
        );
    }

    #[tokio::test]
    async fn digest_excludes_dismissed_items() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let kept = repo
            .insert_if_new(item("h1", "Kept"))
            .await
            .unwrap()
            .unwrap();
        let hidden = repo
            .insert_if_new(item("h2", "Dismissed"))
            .await
            .unwrap()
            .unwrap();
        repo.link_asset(&kept.id, "asset-1").await.unwrap();
        repo.link_asset(&hidden.id, "asset-1").await.unwrap();
        repo.dismiss(&hidden.id).await.unwrap();

        let digest = repo
            .digest_for_asset("ws-1", "asset-1", None)
            .await
            .unwrap();
        assert_eq!(digest.total, 1, "a dismissed item must not be resurrected");
        assert_eq!(digest.unscored, 1);
    }

    #[tokio::test]
    async fn digest_recent_only_counts_items_inside_the_window() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let old = repo
            .insert_if_new(item("h1", "Old"))
            .await
            .unwrap()
            .unwrap();
        let fresh = repo
            .insert_if_new(item("h2", "Fresh"))
            .await
            .unwrap()
            .unwrap();
        repo.link_asset(&old.id, "asset-1").await.unwrap();
        repo.link_asset(&fresh.id, "asset-1").await.unwrap();

        // Every row is inserted with retrieved_at = now, so a window that starts
        // in the future matches none and one in the past matches both.
        let future = Utc::now() + chrono::Duration::hours(1);
        let past = Utc::now() - chrono::Duration::hours(1);

        let none = repo
            .digest_for_asset("ws-1", "asset-1", Some(future))
            .await
            .unwrap();
        assert_eq!(none.recent, 0);
        assert_eq!(none.total, 2, "the window must not shrink the label counts");

        let both = repo
            .digest_for_asset("ws-1", "asset-1", Some(past))
            .await
            .unwrap();
        assert_eq!(both.recent, 2);
    }

    #[tokio::test]
    async fn digest_reports_zero_for_an_unknown_asset() {
        let repo = SentimentRepository::new(setup_test_db().await);
        let digest = repo
            .digest_for_asset("ws-1", "asset-2", None)
            .await
            .expect("an unknown asset is not an error");
        assert_eq!(digest.total, 0);
        assert!(digest.latest_retrieved_at.is_none());
    }

    #[tokio::test]
    async fn digest_rejects_blank_inputs() {
        let repo = SentimentRepository::new(setup_test_db().await);
        assert_eq!(
            repo.digest_for_asset("  ", "asset-1", None)
                .await
                .expect_err("blank workspace must fail")
                .code(),
            "VALIDATION"
        );
        assert_eq!(
            repo.digest_for_asset("ws-1", "  ", None)
                .await
                .expect_err("blank asset must fail")
                .code(),
            "VALIDATION"
        );
    }
}
