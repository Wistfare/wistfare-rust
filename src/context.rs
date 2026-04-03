//! Execution context passed to function handlers.

use std::any::Any;
use std::collections::HashMap;

/// Context object passed to function handlers inside a running container.
///
/// Carries the result of the on-start hook (if any), along with invocation
/// metadata and environment variables.
pub struct Context {
    /// Result from the on-start hook (e.g., a loaded model).
    /// Use `downcast_ref::<T>()` to access the concrete type.
    pub on_start_result: Option<Box<dyn Any + Send + Sync>>,

    /// Unique function identifier.
    pub function_id: String,

    /// Unique invocation identifier.
    pub invocation_id: String,

    /// Container running this invocation.
    pub container_id: String,

    /// Function timeout in seconds.
    pub timeout: u32,

    /// Environment variables available to the function.
    pub env: HashMap<String, String>,
}

impl Context {
    /// Create a new context with the given metadata.
    pub fn new(function_id: String, invocation_id: String) -> Self {
        Self {
            on_start_result: None,
            function_id,
            invocation_id,
            container_id: String::new(),
            timeout: 300,
            env: HashMap::new(),
        }
    }

    /// Get a typed reference to the on-start result.
    ///
    /// Returns `None` if there is no on-start result or if the type doesn't match.
    pub fn on_start_ref<T: 'static>(&self) -> Option<&T> {
        self.on_start_result
            .as_ref()
            .and_then(|r| r.downcast_ref::<T>())
    }
}
