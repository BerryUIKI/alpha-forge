use serde::{Deserialize, Serialize};

/// Normalized provider token and cost metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_cost_usd: Option<f64>,
}

/// Progress update streamed by worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunProgress {
    pub step: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
    pub message: String,
}

/// Worker paused waiting for human interactive input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunWaitingForInput {
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
}

/// Brokered model invocation request from worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRequest {
    pub request_id: String,
    pub provider: String,
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}

/// Brokered tool call request from worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolRequest {
    pub request_id: String,
    pub tool_name: String,
    pub parameters: serde_json::Value,
}

/// Human-reviewed mutation or research proposal created by worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalCreated {
    pub proposal_type: String,
    pub title: String,
    pub content: serde_json::Value,
}

/// Terminal structured result produced by worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub schema_id: String,
    pub schema_version: u32,
    pub result: serde_json::Value,
}

/// Terminal or fatal execution failure from worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunFailure {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

/// Periodic heartbeat from worker to host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerHeartbeat {
    pub timestamp_millis: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_usage_bytes: Option<u64>,
}

/// Brokered model invocation response from host.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderResponse {
    pub request_id: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<ProviderUsage>,
}

/// Brokered tool call response from host.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResponse {
    pub request_id: String,
    pub result: serde_json::Value,
}

/// Human input provided by user via host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputResponse {
    pub user_input: String,
}

/// Dynamic budget update sent to worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetUpdated {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_cost_usd: Option<f64>,
}

/// Cancellation directive from host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunCancel {
    pub reason: String,
}

/// Graceful worker shutdown command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerShutdown {
    pub grace_period_ms: u64,
}

/// Request from the host asking the worker to classify one piece of text.
///
/// Local sentiment scoring lives in the worker because it pulls a native
/// inference runtime in, which must not be linked into the Tauri host
/// (ADR-0010). The host never sends text it has not already captured and
/// bounded: `text` is the concatenation of an item's title and body, truncated
/// by the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentRequest {
    pub request_id: String,
    /// Reuses the domain language tag: "en" | "zh" | "unknown".
    pub language: String,
    pub text: String,
}

/// A worker's classification of one piece of text.
///
/// `probs` always has exactly three entries ordered
/// `[positive, negative, neutral]`, normalised to sum to 1. The ordering is
/// fixed here rather than following the model's native label order, because the
/// selected models disagree on it and a silent mix-up would invert every
/// verdict. `model_id` names the checkpoint that produced the numbers so a
/// stored score can be explained later.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentResponse {
    pub request_id: String,
    pub probs: [f32; 3],
    pub model_id: String,
}

/// Failure to classify, reported per request rather than as a run failure so a
/// missing model degrades one item instead of killing the worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentimentError {
    pub request_id: String,
    /// Stable, machine-readable reason such as "model_not_found".
    pub code: String,
    pub message: String,
}
