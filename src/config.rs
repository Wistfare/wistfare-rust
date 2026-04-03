//! Function configuration types.

use serde::{Deserialize, Serialize};

/// Resource specification for a function.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceSpec {
    /// Number of CPU cores.
    #[serde(default = "default_cpu")]
    pub cpu: u32,

    /// Memory allocation, e.g. "512Mi", "2Gi".
    #[serde(default = "default_memory")]
    pub memory: String,

    /// GPU type identifier, e.g. "a100-40gb", "l4".
    #[serde(default)]
    pub gpu: String,

    /// Number of GPUs to allocate.
    #[serde(default)]
    pub gpu_count: u32,
}

fn default_cpu() -> u32 {
    1
}
fn default_memory() -> String {
    "512Mi".to_string()
}

/// Scaling specification for a function.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScalingSpec {
    /// Minimum number of warm instances.
    #[serde(default)]
    pub min_instances: u32,

    /// Maximum number of instances.
    #[serde(default = "default_max_instances")]
    pub max_instances: u32,

    /// Seconds to keep an idle instance warm before scaling down.
    #[serde(default = "default_keep_warm")]
    pub keep_warm: u32,

    /// Number of concurrent requests per instance.
    #[serde(default = "default_concurrency")]
    pub concurrency: u32,
}

fn default_max_instances() -> u32 {
    10
}
fn default_keep_warm() -> u32 {
    60
}
fn default_concurrency() -> u32 {
    1
}

/// Invocation type for a function.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvokeType {
    Endpoint,
    Function,
    TaskQueue,
    Schedule,
}

/// Full configuration for a serverless function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionConfig {
    /// Function name.
    pub name: String,

    /// Invocation type.
    pub invoke_type: InvokeType,

    /// Resource specification.
    #[serde(default)]
    pub resources: ResourceSpec,

    /// Scaling specification.
    #[serde(default)]
    pub scaling: ScalingSpec,

    /// Function timeout in seconds.
    #[serde(default = "default_timeout")]
    pub timeout: u32,

    /// Cron expression for scheduled functions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron: Option<String>,
}

fn default_timeout() -> u32 {
    300
}

/// Function summary returned by list/get operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionInfo {
    /// Function ID.
    pub id: String,

    /// Function name.
    pub name: String,

    /// Invocation type.
    pub invoke_type: String,

    /// Current status.
    pub status: String,

    /// GPU type if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_type: Option<String>,

    /// When the function was created.
    pub created_at: String,

    /// When the function was last updated.
    pub updated_at: String,
}

/// Result of a synchronous function invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvokeResult {
    /// The return value from the function.
    pub result: serde_json::Value,

    /// Invocation duration in milliseconds.
    pub duration_ms: u64,

    /// Unique invocation ID.
    pub invocation_id: String,
}

/// Result of an async task submission.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    /// Unique task ID.
    pub task_id: String,

    /// Task status.
    pub status: String,

    /// Task result (available when completed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,

    /// Error message (available when failed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// When the task was created.
    pub created_at: String,

    /// When the task completed or failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
}

/// Function metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionMetrics {
    /// Function ID.
    pub function_id: String,

    /// Total invocations in the period.
    pub total_invocations: u64,

    /// Average duration in milliseconds.
    pub avg_duration_ms: f64,

    /// P99 duration in milliseconds.
    pub p99_duration_ms: f64,

    /// Number of errors in the period.
    pub error_count: u64,

    /// Current number of active instances.
    pub active_instances: u32,
}

/// Available GPU type info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuTypeInfo {
    /// GPU type identifier.
    pub id: String,

    /// Display name.
    pub name: String,

    /// VRAM in GB.
    pub vram_gb: u32,

    /// Price per hour in cents.
    pub price_per_hour_cents: u32,

    /// Whether currently available.
    pub available: bool,
}

/// Deployment result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployResult {
    /// Unique deployment ID.
    pub deployment_id: String,

    /// Deployment status.
    pub status: String,
}

/// Scale result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleResult {
    /// Current number of instances after scaling.
    pub current_instances: u32,
}
