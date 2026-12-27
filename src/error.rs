//! Error types shared by the configuration loader and the webhook extractors.

use serde_json::{json, Value};

/// Result alias used by this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors raised by the configuration loader and the product integrations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Invalid or missing configuration (bad URL, number, missing secret, ...).
    #[error("configuration error: {0}")]
    Config(String),
    /// Webhook verification failed.
    #[error(transparent)]
    Webhook(#[from] WebhookError),
}

impl Error {
    /// Configuration error with a message.
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config(message.into())
    }
}

/// Why a webhook delivery was rejected. Each variant maps to an HTTP status and a stable error code that the
/// framework extractors put in the JSON answer `{"ok": false, "error": <code>, "message": <text>}`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WebhookError {
    /// Signature, timestamp or payload is invalid (HTTP 401, code `invalid_signature`).
    #[error("invalid webhook: {0}")]
    Invalid(String),
    /// No webhook secret is configured (HTTP 500, code `webhook_secret_not_configured`).
    #[error("webhook secret is not configured")]
    NotConfigured,
    /// No verifier was registered for the extractor (HTTP 500, code `webhook_verifier_missing`).
    #[error("webhook verifier is not registered")]
    VerifierMissing,
    /// The request body could not be read (status from the framework, e.g. 413; code `invalid_body`).
    #[error("could not read the request body: {message}")]
    Body {
        /// HTTP status to answer with.
        status: u16,
        /// Description from the framework.
        message: String,
    },
}

impl WebhookError {
    /// Invalid delivery with a message (signature mismatch, stale timestamp, ...).
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    /// HTTP status code for the answer.
    pub fn status(&self) -> u16 {
        match self {
            Self::Invalid(_) => 401,
            Self::NotConfigured | Self::VerifierMissing => 500,
            Self::Body { status, .. } => *status,
        }
    }

    /// Stable machine-readable error code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid_signature",
            Self::NotConfigured => "webhook_secret_not_configured",
            Self::VerifierMissing => "webhook_verifier_missing",
            Self::Body { .. } => "invalid_body",
        }
    }

    /// JSON body of the answer.
    pub fn to_json(&self) -> Value {
        let message = match self {
            Self::Invalid(message) => message.clone(),
            other => other.to_string(),
        };
        json!({ "ok": false, "error": self.code(), "message": message })
    }
}

/// Rejection used by the `SharedClient` extractors when no client was registered (HTTP 500 JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("HiTechCloud client is not registered")]
pub struct MissingClient;

impl MissingClient {
    /// HTTP status code for the answer.
    pub fn status(&self) -> u16 {
        500
    }

    /// JSON body of the answer.
    pub fn to_json(&self) -> Value {
        json!({ "ok": false, "error": "client_not_registered", "message": self.to_string() })
    }
}
