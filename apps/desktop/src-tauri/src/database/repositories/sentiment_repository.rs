// Sentiment repository — all SQL for sentiment_items, sentiment_scores, and
// sentiment_item_assets.
//
// Rules (see database/repositories/mod.rs):
// - no SQL outside this module for the sentiment tables
// - timestamps are stored as RFC 3339 TEXT, matching the rest of the schema
// - failures map to `AppError`, never panic

use chrono::{DateTime, Utc};
use domain::sentiment::{
    NewSentimentItem, SentimentAssetDigest, SentimentEngine, SentimentItem, SentimentLabel,
    SentimentLanguage, SentimentScore, SentimentSourceKind, SentimentSummary,
};
use sqlx::SqlitePool;

use crate::error::AppError;

/// Timestamps are stored as RFC 3339 TEXT. A value that fails to parse is
/// treated as absent rather than fabricated as "now", which is what the item
/// rows did; a digest must not claim a freshness it cannot prove.
fn parse_rfc3339(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.with_timezone(&Utc))
}

/// Filters accepted by `list_items`. All fields are optional and combine with AND.
#[derive(Debug, Clone, Default)]
pub struct SentimentFilter {
    pub workspace_id: String,
    /// Only items linked to this canonical asset.
    pub asset_id: Option<String>,
    /// Only items carrying this engine's score.
    pub engine: Option<SentimentEngine>,
    /// Only items carrying this label.
    pub label: Option<SentimentLabel>,
    pub include_dismissed: bool,
    /// Restrict to items retrieved on or after this instant.
    pub retrieved_since: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

impl SentimentFilter {
    pub const DEFAULT_LIMIT: i64 = 50;
    pub const MAX_LIMIT: i64 = 200;

    pub fn for_workspace(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            limit: Self::DEFAULT_LIMIT,
            ..Default::default()
        }
    }

    pub fn normalised(mut self) -> Self {
        self.limit = self.limit.clamp(1, Self::MAX_LIMIT);
        self.offset = self.offset.max(0);
        self
    }

    pub fn with_asset(mut self, asset_id: impl Into<String>) -> Self {
        self.asset_id = Some(asset_id.into());
        self
    }

    pub fn with_label(mut self, label: SentimentLabel) -> Self {
        self.label = Some(label);
        self
    }

    pub fn with_engine(mut self, engine: SentimentEngine) -> Self {
        self.engine = Some(engine);
        self
    }

    pub fn including_dismissed(mut self) -> Self {
        self.include_dismissed = true;
        self
    }

    pub fn with_limit(mut self, limit: i64) -> Self {
        self.limit = limit;
        self
    }

    pub fn with_offset(mut self, offset: i64) -> Self {
        self.offset = offset;
        self
    }
}

/// A list row: the item, its best available score, and its linked asset count.
#[derive(Debug, Clone)]
pub struct SentimentListRow {
    pub item: SentimentItem,
    pub score: Option<SentimentScore>,
}

pub struct SentimentRepository {
    pool: SqlitePool,
}

impl SentimentRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Inserts an item unless an item with the same `content_hash` already
    /// exists in the workspace. Returns `None` for a duplicate so the caller can
    /// count de-duplications instead of treating them as errors.
    pub async fn insert_if_new(
        &self,
        input: NewSentimentItem,
    ) -> Result<Option<SentimentItem>, AppError> {
        if input.content_hash.trim().is_empty() {
            return Err(AppError::Validation(
                "Sentiment content hash must not be empty".to_string(),
            ));
        }
        if input.title.trim().is_empty() {
            return Err(AppError::Validation(
                "Sentiment item title must not be empty".to_string(),
            ));
        }

        let existing = sqlx::query_scalar::<_, String>(
            "SELECT id FROM sentiment_items WHERE workspace_id = ? AND content_hash = ?",
        )
        .bind(&input.workspace_id)
        .bind(&input.content_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to check for duplicate sentiment: {e}")))?;

        if existing.is_some() {
            return Ok(None);
        }

        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO sentiment_items (
                id, workspace_id, source_kind, source_id, url, title, snippet, content,
                language, content_hash, published_at, retrieved_at, created_at, updated_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&input.workspace_id)
        .bind(input.source_kind.as_str())
        .bind(&input.source_id)
        .bind(&input.url)
        .bind(input.title.trim())
        .bind(&input.snippet)
        .bind(&input.content)
        .bind(input.language.as_str())
        .bind(&input.content_hash)
        .bind(input.published_at.map(|value| value.to_rfc3339()))
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to insert sentiment item: {e}")))?;

        let created = self.get_item(&id).await?.ok_or_else(|| {
            AppError::Internal("Sentiment item vanished after insert".to_string())
        })?;
        Ok(Some(created))
    }

    pub async fn get_item(&self, id: &str) -> Result<Option<SentimentItem>, AppError> {
        let row = sqlx::query_as::<_, ItemRow>(ITEM_SELECT_BY_ID)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to load sentiment item: {e}")))?;
        Ok(row.map(SentimentItem::from))
    }

    /// Items matching the filter, newest first, each joined with the highest
    /// confidence score available.
    pub async fn list_items(
        &self,
        filter: SentimentFilter,
    ) -> Result<Vec<SentimentListRow>, AppError> {
        let filter = filter.normalised();
        if filter.workspace_id.trim().is_empty() {
            return Err(AppError::Validation(
                "A workspace id is required to list sentiment".to_string(),
            ));
        }

        let mut sql = String::from(
            "SELECT i.id, i.workspace_id, i.source_kind, i.source_id, i.url, i.title, \
                    i.snippet, i.content, i.language, i.content_hash, i.published_at, \
                    i.retrieved_at, i.dismissed_at, i.created_at, i.updated_at \
             FROM sentiment_items i WHERE i.workspace_id = ?",
        );
        if !filter.include_dismissed {
            sql.push_str(" AND i.dismissed_at IS NULL");
        }
        if filter.asset_id.is_some() {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM sentiment_item_assets lia \
                   WHERE lia.item_id = i.id AND lia.asset_id = ?)",
            );
        }
        if filter.engine.is_some() || filter.label.is_some() {
            let mut conditions = Vec::new();
            if filter.engine.is_some() {
                conditions.push("sc.engine = ?");
            }
            if filter.label.is_some() {
                conditions.push("sc.label = ?");
            }
            sql.push_str(&format!(
                " AND EXISTS (SELECT 1 FROM sentiment_scores sc WHERE sc.item_id = i.id AND {})",
                conditions.join(" AND ")
            ));
        }
        if filter.retrieved_since.is_some() {
            sql.push_str(" AND i.retrieved_at >= ?");
        }
        sql.push_str(" ORDER BY COALESCE(i.published_at, i.retrieved_at) DESC LIMIT ? OFFSET ?");

        let mut query = sqlx::query_as::<_, ItemRow>(&sql).bind(&filter.workspace_id);
        if let Some(asset_id) = filter.asset_id.as_deref() {
            query = query.bind(asset_id);
        }
        if let Some(engine) = filter.engine {
            query = query.bind(engine.as_str());
        }
        if let Some(label) = filter.label {
            query = query.bind(label.as_str());
        }
        if let Some(since) = filter.retrieved_since {
            query = query.bind(since.to_rfc3339());
        }
        query = query.bind(filter.limit).bind(filter.offset);

        let rows = query
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to list sentiment items: {e}")))?;

        let mut results = Vec::with_capacity(rows.len());
        for row in rows {
            let item = SentimentItem::from(row);
            let score = self.best_score_for(&item.id).await?;
            results.push(SentimentListRow { item, score });
        }
        Ok(results)
    }

    /// The score the UI should prefer: LLM first, then local, then fixture.
    pub async fn best_score_for(&self, item_id: &str) -> Result<Option<SentimentScore>, AppError> {
        let row = sqlx::query_as::<_, ScoreRow>(
            "SELECT id, item_id, engine, model_id, label, confidence, rationale, scored_at \
             FROM sentiment_scores WHERE item_id = ? \
             ORDER BY CASE engine WHEN 'llm' THEN 0 WHEN 'local' THEN 1 ELSE 2 END \
             LIMIT 1",
        )
        .bind(item_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load sentiment score: {e}")))?;
        Ok(row.map(SentimentScore::from))
    }

    pub async fn list_scores_for(&self, item_id: &str) -> Result<Vec<SentimentScore>, AppError> {
        let rows = sqlx::query_as::<_, ScoreRow>(
            "SELECT id, item_id, engine, model_id, label, confidence, rationale, scored_at \
             FROM sentiment_scores WHERE item_id = ? ORDER BY scored_at DESC",
        )
        .bind(item_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list sentiment scores: {e}")))?;
        Ok(rows.into_iter().map(SentimentScore::from).collect())
    }

    /// Upserts a score for (item, engine). Re-scoring replaces the previous
    /// verdict from the same engine rather than accumulating contradictory rows.
    pub async fn upsert_score(
        &self,
        item_id: &str,
        engine: SentimentEngine,
        model_id: Option<&str>,
        label: SentimentLabel,
        confidence: i32,
        rationale: &str,
    ) -> Result<SentimentScore, AppError> {
        if !(0..=100).contains(&confidence) {
            return Err(AppError::Validation(
                "Sentiment confidence must be between 0 and 100".to_string(),
            ));
        }
        if rationale.trim().is_empty() {
            return Err(AppError::Validation(
                "Sentiment rationale must not be empty".to_string(),
            ));
        }

        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO sentiment_scores (id, item_id, engine, model_id, label, confidence, rationale, scored_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(item_id, engine) DO UPDATE SET \
               model_id = excluded.model_id, \
               label = excluded.label, \
               confidence = excluded.confidence, \
               rationale = excluded.rationale, \
               scored_at = excluded.scored_at",
        )
        .bind(&id)
        .bind(item_id)
        .bind(engine.as_str())
        .bind(model_id)
        .bind(label.as_str())
        .bind(confidence)
        .bind(rationale.trim())
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to store sentiment score: {e}")))?;

        sqlx::query_as::<_, ScoreRow>(
            "SELECT id, item_id, engine, model_id, label, confidence, rationale, scored_at \
             FROM sentiment_scores WHERE item_id = ? AND engine = ?",
        )
        .bind(item_id)
        .bind(engine.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to reload sentiment score: {e}")))?
        .map(SentimentScore::from)
        .ok_or_else(|| AppError::Internal("Sentiment score vanished after upsert".to_string()))
    }

    pub async fn link_asset(&self, item_id: &str, asset_id: &str) -> Result<(), AppError> {
        let now = Utc::now();
        sqlx::query(
            "INSERT INTO sentiment_item_assets (item_id, asset_id, linked_at) VALUES (?, ?, ?) \
             ON CONFLICT(item_id, asset_id) DO NOTHING",
        )
        .bind(item_id)
        .bind(asset_id)
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to link sentiment to asset: {e}")))?;
        Ok(())
    }

    pub async fn unlink_asset(&self, item_id: &str, asset_id: &str) -> Result<(), AppError> {
        sqlx::query("DELETE FROM sentiment_item_assets WHERE item_id = ? AND asset_id = ?")
            .bind(item_id)
            .bind(asset_id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                AppError::Internal(format!("Failed to unlink sentiment from asset: {e}"))
            })?;
        Ok(())
    }

    pub async fn list_asset_ids_for(&self, item_id: &str) -> Result<Vec<String>, AppError> {
        sqlx::query_scalar::<_, String>(
            "SELECT asset_id FROM sentiment_item_assets WHERE item_id = ? ORDER BY linked_at",
        )
        .bind(item_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list linked assets: {e}")))
    }

    /// Soft-dismisses an item. Dismissed items stay reviewable but drop out of
    /// the default list and of the summary counts.
    pub async fn dismiss(&self, item_id: &str) -> Result<(), AppError> {
        let now = Utc::now().to_rfc3339();
        let result =
            sqlx::query("UPDATE sentiment_items SET dismissed_at = ?, updated_at = ? WHERE id = ?")
                .bind(&now)
                .bind(&now)
                .bind(item_id)
                .execute(&self.pool)
                .await
                .map_err(|e| {
                    AppError::Internal(format!("Failed to dismiss sentiment item: {e}"))
                })?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Sentiment item not found".to_string()));
        }
        Ok(())
    }

    /// Aggregate counts for the items linked to one instrument.
    ///
    /// Dismissed items are excluded everywhere: a dismissed item is one the user
    /// decided is noise, and counting it in a thesis prompt would resurrect it.
    /// `since` only affects `recent`; the label counts always cover all time.
    pub async fn digest_for_asset(
        &self,
        workspace_id: &str,
        asset_id: &str,
        since: Option<DateTime<Utc>>,
    ) -> Result<SentimentAssetDigest, AppError> {
        let workspace_id = workspace_id.trim();
        if workspace_id.is_empty() {
            return Err(AppError::Validation(
                "A workspace id is required for a sentiment digest".to_string(),
            ));
        }
        if asset_id.trim().is_empty() {
            return Err(AppError::Validation(
                "An asset id is required for a sentiment digest".to_string(),
            ));
        }

        let since = since.map(|value| value.to_rfc3339());
        let row = sqlx::query_as::<_, DigestRow>(
            "SELECT \
               COUNT(*) AS total, \
               COALESCE(SUM(CASE WHEN s.label = 'positive' THEN 1 ELSE 0 END), 0) AS positive, \
               COALESCE(SUM(CASE WHEN s.label = 'negative' THEN 1 ELSE 0 END), 0) AS negative, \
               COALESCE(SUM(CASE WHEN s.label = 'neutral' THEN 1 ELSE 0 END), 0) AS neutral, \
               COALESCE(SUM(CASE WHEN s.item_id IS NULL THEN 1 ELSE 0 END), 0) AS unscored, \
               COALESCE(SUM(CASE WHEN ? IS NOT NULL AND i.retrieved_at >= ? THEN 1 ELSE 0 END), 0) AS recent, \
               MAX(i.retrieved_at) AS latest_retrieved_at \
             FROM sentiment_items i \
             JOIN sentiment_item_assets lia ON lia.item_id = i.id AND lia.asset_id = ? \
             LEFT JOIN sentiment_scores s ON s.id = ( \
               SELECT id FROM sentiment_scores WHERE item_id = i.id \
               ORDER BY CASE engine WHEN 'llm' THEN 0 WHEN 'local' THEN 1 ELSE 2 END LIMIT 1) \
             WHERE i.workspace_id = ? AND i.dismissed_at IS NULL",
        )
        .bind(&since)
        .bind(&since)
        .bind(asset_id.trim())
        .bind(workspace_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to build sentiment digest: {e}")))?;

        Ok(SentimentAssetDigest {
            total: row.total,
            positive: row.positive,
            negative: row.negative,
            neutral: row.neutral,
            unscored: row.unscored,
            recent: row.recent,
            latest_retrieved_at: row.latest_retrieved_at.as_deref().and_then(parse_rfc3339),
        })
    }

    pub async fn summary(&self, workspace_id: &str) -> Result<SentimentSummary, AppError> {
        if workspace_id.trim().is_empty() {
            return Err(AppError::Validation(
                "A workspace id is required for a sentiment summary".to_string(),
            ));
        }

        let row = sqlx::query_as::<_, SummaryRow>(
            "SELECT \
               COUNT(*) AS total, \
               COALESCE(SUM(CASE WHEN s.label = 'positive' THEN 1 ELSE 0 END), 0) AS positive, \
               COALESCE(SUM(CASE WHEN s.label = 'negative' THEN 1 ELSE 0 END), 0) AS negative, \
               COALESCE(SUM(CASE WHEN s.label = 'neutral' THEN 1 ELSE 0 END), 0) AS neutral, \
               COALESCE(SUM(CASE WHEN s.item_id IS NULL THEN 1 ELSE 0 END), 0) AS unscored, \
               COALESCE(SUM(CASE WHEN date(i.retrieved_at) = date('now') THEN 1 ELSE 0 END), 0) AS today \
             FROM sentiment_items i \
             LEFT JOIN sentiment_scores s ON s.id = ( \
               SELECT id FROM sentiment_scores WHERE item_id = i.id \
               ORDER BY CASE engine WHEN 'llm' THEN 0 WHEN 'local' THEN 1 ELSE 2 END LIMIT 1) \
             WHERE i.workspace_id = ? AND i.dismissed_at IS NULL",
        )
        .bind(workspace_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to summarize sentiment: {e}")))?;

        let dismissed = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM sentiment_items WHERE workspace_id = ? AND dismissed_at IS NOT NULL",
        )
        .bind(workspace_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to count dismissed sentiment: {e}")))?;

        Ok(SentimentSummary {
            total: row.total,
            positive: row.positive,
            negative: row.negative,
            neutral: row.neutral,
            unscored: row.unscored,
            today: row.today,
            dismissed,
        })
    }
}

const ITEM_SELECT_BY_ID: &str =
    "SELECT id, workspace_id, source_kind, source_id, url, title, snippet, content, language, \
            content_hash, published_at, retrieved_at, dismissed_at, created_at, updated_at \
     FROM sentiment_items WHERE id = ?";

#[derive(sqlx::FromRow)]
struct ItemRow {
    id: String,
    workspace_id: String,
    source_kind: String,
    source_id: Option<String>,
    url: Option<String>,
    title: String,
    snippet: Option<String>,
    content: Option<String>,
    language: String,
    content_hash: String,
    published_at: Option<String>,
    retrieved_at: String,
    dismissed_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<ItemRow> for SentimentItem {
    fn from(row: ItemRow) -> Self {
        let parse_time = |value: &str| {
            DateTime::parse_from_rfc3339(value)
                .map(|parsed| parsed.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now())
        };
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            source_kind: SentimentSourceKind::parse(&row.source_kind)
                .unwrap_or(SentimentSourceKind::Text),
            source_id: row.source_id,
            url: row.url,
            title: row.title,
            snippet: row.snippet,
            content: row.content,
            language: SentimentLanguage::parse(&row.language).unwrap_or(SentimentLanguage::Unknown),
            content_hash: row.content_hash,
            published_at: row.published_at.as_deref().map(parse_time),
            retrieved_at: parse_time(&row.retrieved_at),
            dismissed_at: row.dismissed_at.as_deref().map(parse_time),
            created_at: parse_time(&row.created_at),
            updated_at: parse_time(&row.updated_at),
        }
    }
}

#[derive(sqlx::FromRow)]
struct ScoreRow {
    id: String,
    item_id: String,
    engine: String,
    model_id: Option<String>,
    label: String,
    confidence: i64,
    rationale: String,
    scored_at: String,
}

impl From<ScoreRow> for SentimentScore {
    fn from(row: ScoreRow) -> Self {
        Self {
            id: row.id,
            item_id: row.item_id,
            engine: SentimentEngine::parse(&row.engine).unwrap_or(SentimentEngine::Fixture),
            model_id: row.model_id,
            label: SentimentLabel::parse(&row.label).unwrap_or(SentimentLabel::Neutral),
            confidence: row.confidence.clamp(0, 100) as i32,
            rationale: row.rationale,
            scored_at: DateTime::parse_from_rfc3339(&row.scored_at)
                .map(|parsed| parsed.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

#[derive(sqlx::FromRow)]
struct SummaryRow {
    total: i64,
    positive: i64,
    negative: i64,
    neutral: i64,
    unscored: i64,
    today: i64,
}

#[derive(sqlx::FromRow)]
struct DigestRow {
    total: i64,
    positive: i64,
    negative: i64,
    neutral: i64,
    unscored: i64,
    recent: i64,
    latest_retrieved_at: Option<String>,
}
