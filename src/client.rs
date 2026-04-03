//! Wistfare API client.

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::config::{
    DeployResult, FunctionInfo, FunctionMetrics, GpuTypeInfo, InvokeResult, ScaleResult, TaskResult,
};
use crate::error::{Error, Result};

const DEFAULT_BASE_URL: &str = "https://api.wistfare.com";
const SDK_VERSION: &str = "0.1.0";

/// Wistfare API client.
///
/// Uses `reqwest` for HTTP. All methods are async and return `Result<T, Error>`.
///
/// # Examples
///
/// ```rust,no_run
/// use wistfare::WistfareClient;
///
/// # async fn example() -> wistfare::error::Result<()> {
/// let client = WistfareClient::new("your-api-token");
/// let functions = client.list_functions().await?;
/// # Ok(())
/// # }
/// ```
pub struct WistfareClient {
    base_url: String,
    http: reqwest::Client,
}

impl WistfareClient {
    /// Create a new client with the given API token.
    pub fn new(token: &str) -> Self {
        Self::with_base_url(token, DEFAULT_BASE_URL)
    }

    /// Create a new client with a custom base URL.
    pub fn with_base_url(token: &str, base_url: &str) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token))
                .expect("invalid token characters"),
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(concat!("wistfare-rust/", "0.1.0")),
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");

        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http,
        }
    }

    // ── HTTP helpers ────────────────────────────────────────────

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let res = self.http.get(&url).send().await?;
        self.handle_response(res, path).await
    }

    async fn post<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let res = self
            .http
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()
            .await?;
        self.handle_response(res, path).await
    }

    async fn delete(&self, path: &str) -> Result<()> {
        let url = format!("{}{}", self.base_url, path);
        let res = self.http.delete(&url).send().await?;

        if !res.status().is_success() {
            let status = res.status().as_u16();
            let body = res.text().await.unwrap_or_default();
            return Err(self.api_error(status, &body, path));
        }
        Ok(())
    }

    async fn handle_response<T: DeserializeOwned>(
        &self,
        res: reqwest::Response,
        path: &str,
    ) -> Result<T> {
        let status = res.status();
        if !status.is_success() {
            let code = status.as_u16();
            let body = res.text().await.unwrap_or_default();
            return Err(self.api_error(code, &body, path));
        }
        let body = res.json::<T>().await?;
        Ok(body)
    }

    fn api_error(&self, status: u16, body: &str, path: &str) -> Error {
        if status == 401 || status == 403 {
            Error::Auth {
                message: body.to_string(),
            }
        } else {
            Error::Api {
                status,
                message: body.to_string(),
                path: path.to_string(),
            }
        }
    }

    // ── Functions ───────────────────────────────────────────────

    /// Create a new function.
    pub async fn create_function<B: Serialize>(&self, config: &B) -> Result<FunctionInfo> {
        self.post("/v1/functions", config).await
    }

    /// List all functions.
    pub async fn list_functions(&self) -> Result<Vec<FunctionInfo>> {
        self.get("/v1/functions").await
    }

    /// Get a function by ID.
    pub async fn get_function(&self, function_id: &str) -> Result<FunctionInfo> {
        self.get(&format!("/v1/functions/{}", function_id)).await
    }

    /// Delete a function by ID.
    pub async fn delete_function(&self, function_id: &str) -> Result<()> {
        self.delete(&format!("/v1/functions/{}", function_id)).await
    }

    // ── Deployment ──────────────────────────────────────────────

    /// Deploy a function revision.
    pub async fn deploy<B: Serialize>(
        &self,
        function_id: &str,
        payload: &B,
    ) -> Result<DeployResult> {
        self.post(&format!("/v1/functions/{}/deploy", function_id), payload)
            .await
    }

    // ── Invocation ──────────────────────────────────────────────

    /// Invoke a function synchronously.
    pub async fn invoke(
        &self,
        function_id: &str,
        input: &serde_json::Value,
    ) -> Result<InvokeResult> {
        let body = serde_json::json!({ "input": input });
        self.post(&format!("/v1/functions/{}/invoke", function_id), &body)
            .await
    }

    /// Enqueue an async task.
    pub async fn enqueue(
        &self,
        function_id: &str,
        input: &serde_json::Value,
    ) -> Result<TaskResult> {
        let body = serde_json::json!({ "input": input });
        self.post(&format!("/v1/functions/{}/enqueue", function_id), &body)
            .await
    }

    /// Get a task by ID.
    pub async fn get_task(&self, function_id: &str, task_id: &str) -> Result<TaskResult> {
        self.get(&format!("/v1/functions/{}/tasks/{}", function_id, task_id))
            .await
    }

    // ── Metrics & Scaling ───────────────────────────────────────

    /// Get function metrics.
    pub async fn get_metrics(&self, function_id: &str) -> Result<FunctionMetrics> {
        self.get(&format!("/v1/functions/{}/metrics", function_id))
            .await
    }

    /// Manually scale a function.
    pub async fn scale(&self, function_id: &str, instances: u32) -> Result<ScaleResult> {
        let body = serde_json::json!({ "instances": instances });
        self.post(&format!("/v1/functions/{}/scale", function_id), &body)
            .await
    }

    // ── GPU Types ───────────────────────────────────────────────

    /// List available GPU types.
    pub async fn gpu_types(&self) -> Result<Vec<GpuTypeInfo>> {
        self.get("/v1/gpu-types").await
    }
}
