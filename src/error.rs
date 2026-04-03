//! Error types for the Wistfare SDK.

/// Errors that can occur when using the Wistfare SDK.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An error returned by the Wistfare API.
    #[error("API error {status}: {message} (path: {path})")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Error message from the API.
        message: String,
        /// API path that returned the error.
        path: String,
    },

    /// A network-level error (DNS, timeout, connection refused, etc.).
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    /// Authentication failed (invalid or expired token).
    #[error("Authentication error: {message}")]
    Auth {
        /// Descriptive message.
        message: String,
    },

    /// Request validation failed before sending.
    #[error("Validation error: {message}")]
    Validation {
        /// Descriptive message.
        message: String,
    },

    /// JSON serialization/deserialization error.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Convenience alias for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;
