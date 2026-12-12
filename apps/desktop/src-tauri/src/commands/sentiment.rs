// Sentiment / narrative analysis Tauri commands.
//
// Thin by design (AGENTS.md §10): validate input shape here, delegate to
// `SentimentService`, convert domain models to camelCase DTOs for the IPC
// boundary. No SQL and no business rules in this file.

use chrono::{DateTime, Utc};
use domain::sentiment::{
    SentimentEngine, SentimentLabel, SentimentLanguage, SentimentScore, SentimentSourceKind,
    SentimentSummary,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::app::state::AppState;
use crate::database::repositories::sentiment_repository::SentimentFilter;
use crate::error::AppError;
use crate::services::local_model_service;
use crate::services::model_download_service::ModelInstallReport;
use crate::services::news_feed_service::NewsFeedService;
use crate::services::sentiment_service::CaptureReport;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentScoreDto {
    pub id: String,
    pub item_id: String,
    pub engine: SentimentEngine,
    pub model_id: Option<String>,
    pub label: SentimentLabel,
    pub confidence: i32,
    pub rationale: String,
    pub scored_at: String,
}

impl From<SentimentScore> for SentimentScoreDto {
    fn from(score: SentimentScore) -> Self {
        Self {
            id: score.id,
            item_id: score.item_id,
            engine: score.engine,
            model_id: score.model_id,
            label: score.label,
            confidence: score.confidence,
            rationale: score.rationale,
            scored_at: score.scored_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentItemDto {
    pub id: String,
    pub workspace_id: String,
    pub source_kind: SentimentSourceKind,
    pub source_id: Option<String>,
    pub url: Option<String>,
    pub title: String,
    pub snippet: Option<String>,
    pub content: Option<String>,
    pub language: SentimentLanguage,
    pub published_at: Option<String>,
    pub retrieved_at: String,
    pub dismissed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<domain::sentiment::SentimentItem> for SentimentItemDto {
    fn from(item: domain::sentiment::SentimentItem) -> Self {
        let time = |value: DateTime<Utc>| value.to_rfc3339();
        Self {
            id: item.id,
            workspace_id: item.workspace_id,
            source_kind: item.source_kind,
            source_id: item.source_id,
            url: item.url,
            title: item.title,
            snippet: item.snippet,
            content: item.content,
            language: item.language,
            published_at: item.published_at.map(time),
            retrieved_at: time(item.retrieved_at),
            dismissed_at: item.dismissed_at.map(time),
            created_at: time(item.created_at),
            updated_at: time(item.updated_at),
        }
    }
}

/// A list row: the item plus the score the UI should show (may be absent).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentListItemDto {
    pub item: SentimentItemDto,
    pub score: Option<SentimentScoreDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentItemDetailDto {
    pub item: SentimentItemDto,
    pub scores: Vec<SentimentScoreDto>,
    pub asset_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSentimentReportDto {
    pub fetched: usize,
    pub stored: usize,
    pub duplicates: usize,
    pub scored: usize,
    pub score_failures: usize,
}

impl From<CaptureReport> for CaptureSentimentReportDto {
    fn from(report: CaptureReport) -> Self {
        Self {
            fetched: report.fetched,
            stored: report.stored,
            duplicates: report.duplicates,
            scored: report.scored,
            score_failures: report.score_failures,
        }
    }
}

/// Optional filters for `list_sentiment_items`. Every field is optional so the
/// frontend can send `{}` and receive the default view.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListSentimentInput {
    pub asset_id: Option<String>,
    pub engine: Option<SentimentEngine>,
    pub label: Option<SentimentLabel>,
    pub include_dismissed: bool,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Counts of undismissed items linked to one instrument.
///
/// Shaped for the thesis page prompt: counts plus a timestamp, never a score
/// that could be mistaken for a recommendation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentAssetDigestDto {
    pub total: i64,
    pub positive: i64,
    pub negative: i64,
    pub neutral: i64,
    pub unscored: i64,
    /// Items retrieved at or after the requested window; zero when no window
    /// was asked for.
    pub recent: i64,
    pub latest_retrieved_at: Option<String>,
}

impl From<domain::sentiment::SentimentAssetDigest> for SentimentAssetDigestDto {
    fn from(digest: domain::sentiment::SentimentAssetDigest) -> Self {
        Self {
            total: digest.total,
            positive: digest.positive,
            negative: digest.negative,
            neutral: digest.neutral,
            unscored: digest.unscored,
            recent: digest.recent,
            latest_retrieved_at: digest.latest_retrieved_at.map(|value| value.to_rfc3339()),
        }
    }
}

fn to_dto(detail: domain::sentiment::SentimentItemDetail) -> SentimentItemDetailDto {
    SentimentItemDetailDto {
        item: detail.item.into(),
        scores: detail.scores.into_iter().map(Into::into).collect(),
        asset_ids: detail.asset_ids,
    }
}

#[tauri::command]
pub async fn capture_sentiment(
    workspace_id: String,
    symbols: Option<Vec<String>>,
    score_new_items: Option<bool>,
    state: State<'_, AppState>,
) -> Result<CaptureSentimentReportDto, AppError> {
    let report = state
        .sentiment_service
        .capture(
            &workspace_id,
            symbols.unwrap_or_default(),
            score_new_items.unwrap_or(true),
        )
        .await?;
    Ok(report.into())
}

#[tauri::command]
pub async fn list_sentiment_items(
    workspace_id: String,
    filter: Option<ListSentimentInput>,
    state: State<'_, AppState>,
) -> Result<Vec<SentimentListItemDto>, AppError> {
    let input = filter.unwrap_or_default();
    let mut query = SentimentFilter::for_workspace(workspace_id);
    query.asset_id = input.asset_id;
    query.engine = input.engine;
    query.label = input.label;
    query.include_dismissed = input.include_dismissed;
    if let Some(limit) = input.limit {
        query.limit = limit;
    }
    if let Some(offset) = input.offset {
        query.offset = offset;
    }

    let rows = state.sentiment_service.list(query).await?;
    Ok(rows
        .into_iter()
        .map(|row| SentimentListItemDto {
            item: row.item.into(),
            score: row.score.map(Into::into),
        })
        .collect())
}

#[tauri::command]
pub async fn get_sentiment_item(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<SentimentItemDetailDto, AppError> {
    Ok(to_dto(state.sentiment_service.detail(&item_id).await?))
}

#[tauri::command]
pub async fn get_sentiment_summary(
    workspace_id: String,
    state: State<'_, AppState>,
) -> Result<SentimentSummary, AppError> {
    state.sentiment_service.summary(&workspace_id).await
}

/// Counts of undismissed sentiment items linked to one instrument.
///
/// `recent_since` (RFC 3339) restricts only the `recent` count; passing `None`
/// returns `recent: 0` rather than guessing a window. Read-only, and the only
/// sentiment call the thesis surface makes.
#[tauri::command]
pub async fn get_sentiment_asset_digest(
    workspace_id: String,
    asset_id: String,
    recent_since: Option<String>,
    state: State<'_, AppState>,
) -> Result<SentimentAssetDigestDto, AppError> {
    let since = match recent_since
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(raw) => Some(DateTime::parse_from_rfc3339(raw).map_err(|_| {
            AppError::Validation("recent_since must be an RFC 3339 timestamp".to_string())
        })?),
        None => None,
    };
    let digest = state
        .sentiment_service
        .asset_digest(
            &workspace_id,
            &asset_id,
            since.map(|value| value.with_timezone(&Utc)),
        )
        .await?;
    Ok(digest.into())
}

/// Imports a web page by URL. The URL is fetched through the existing hardened
/// importer (HTTPS only, public hosts only, size and redirect limits), never by
/// the WebView.
#[tauri::command]
pub async fn import_sentiment_url(
    workspace_id: String,
    url: String,
    score_new_item: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Option<SentimentItemDetailDto>, AppError> {
    let detail = state
        .sentiment_service
        .import_url(&workspace_id, &url, score_new_item.unwrap_or(true))
        .await?;
    Ok(detail.map(to_dto))
}

#[tauri::command]
pub async fn import_sentiment_text(
    workspace_id: String,
    title: String,
    body: String,
    score_new_item: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Option<SentimentItemDetailDto>, AppError> {
    let detail = state
        .sentiment_service
        .import_text(&workspace_id, &title, &body, score_new_item.unwrap_or(true))
        .await?;
    Ok(detail.map(to_dto))
}

#[tauri::command]
pub async fn rescore_sentiment_item(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<SentimentItemDetailDto, AppError> {
    Ok(to_dto(state.sentiment_service.rescore(&item_id).await?))
}

#[tauri::command]
pub async fn link_sentiment_asset(
    item_id: String,
    asset_id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    state
        .sentiment_service
        .link_asset(&item_id, &asset_id)
        .await
}

#[tauri::command]
pub async fn unlink_sentiment_asset(
    item_id: String,
    asset_id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    state
        .sentiment_service
        .unlink_asset(&item_id, &asset_id)
        .await
}

#[tauri::command]
pub async fn dismiss_sentiment_item(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    state.sentiment_service.dismiss(&item_id).await
}

#[tauri::command]
pub async fn list_news_feeds(state: State<'_, AppState>) -> Result<Vec<String>, AppError> {
    NewsFeedService::new(&state.settings_service).list().await
}

#[tauri::command]
pub async fn save_news_feeds(
    feeds: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<String>, AppError> {
    NewsFeedService::new(&state.settings_service)
        .save(feeds)
        .await
}

/// Which provider would be used for the next capture, so the UI can tell the
/// user whether they are seeing a real feed or the offline fixture.
#[tauri::command]
pub async fn get_news_provider_status(state: State<'_, AppState>) -> Result<String, AppError> {
    Ok(state
        .sentiment_service
        .active_news_provider_id()
        .await?
        .unwrap_or("NONE")
        .to_string())
}

// --- Local model management -------------------------------------------------

/// Whether local scoring can run, and what it would need.
///
/// Reported to the settings surface so a user can see, without reading logs,
/// whether the app is scoring on-device or sending text to a provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelStatusDto {
    /// True when a worker binary was found.
    pub worker_available: bool,
    /// Language tags with a model file present, e.g. ["en"].
    pub installed_languages: Vec<String>,
    /// Absolute directory the engine reads from.
    pub models_dir: String,
    /// Languages this build knows about but has no model for yet.
    pub missing_languages: Vec<String>,
    /// Of `missing_languages`, the ones this build can fetch by itself.
    ///
    /// A language missing here has no published ONNX graph and must be exported
    /// locally; the settings panel must not offer a download button for it,
    /// because there is nothing to download.
    pub installable_languages: Vec<String>,
}

/// Reports local scoring readiness without spawning the worker.
///
/// `installed_languages` is presence-based rather than digest-based: this is a
/// status read on a settings page, and hashing an 83 MB graph on every render
/// would cost more than the information is worth. `install_local_model`
/// verifies the digest before deciding a file is usable, so a corrupt file is
/// re-fetched there rather than reported as ready here.
#[tauri::command]
pub async fn get_local_model_status(
    state: State<'_, AppState>,
) -> Result<LocalModelStatusDto, AppError> {
    let dir = state.sentiment_models_dir.clone();
    let worker_available = state.local_worker_available;
    let manifest = local_model_service::manifest();
    let installable = local_model_service::installable_languages(&manifest);

    let mut installed = Vec::new();
    let mut missing = Vec::new();
    for language in ["en", "zh"] {
        if dir.join(format!("{language}.onnx")).is_file() {
            installed.push(language.to_string());
        } else {
            missing.push(language.to_string());
        }
    }

    let installable_missing = installable
        .into_iter()
        .filter(|language| missing.contains(language))
        .collect();

    Ok(LocalModelStatusDto {
        worker_available,
        installed_languages: installed,
        models_dir: dir.display().to_string(),
        missing_languages: missing,
        installable_languages: installable_missing,
    })
}

/// Downloads and installs the files local scoring needs for one language.
///
/// Long by nature: the English graph is 83 MB. The UI shows a pending state for
/// the duration rather than the command trying to stream progress — a settings
/// button that resolves once is simpler than a progress channel, and the
/// download service already enforces a timeout.
///
/// Idempotent: calling it for a complete, verified install fetches nothing and
/// returns the files as already present. Calling it for `zh` fails with an
/// explanation rather than attempting a request that cannot succeed.
#[tauri::command]
pub async fn install_local_model(
    language: String,
    state: State<'_, AppState>,
) -> Result<ModelInstallReport, AppError> {
    let language = language.trim().to_lowercase();
    if language.is_empty() {
        return Err(AppError::Validation(
            "A language tag is required, e.g. 'en'".to_string(),
        ));
    }

    local_model_service::install(
        &state.sentiment_models_dir,
        &local_model_service::manifest(),
        &language,
    )
    .await
}
