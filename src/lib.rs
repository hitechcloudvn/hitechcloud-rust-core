//! Shared foundation for the HiTechCloud Rust framework integrations.
//!
//! Product crates (`hitechcloud-<product>-web`) build on this crate the same way the Laravel packages build on
//! `hitechcloud/laravel-core`:
//!
//! * [`Config`] / [`ConfigLoader`]: client and webhook settings from a configuration source and the environment
//!   (`<PREFIX>_URL`, `<PREFIX>_KEY`, `<PREFIX>_SECRET`, `<PREFIX>_WEBHOOK_SECRET`, ...).
//! * [`WebhookVerifier`]: one trait implemented by every product crate with its SDK's `verify_webhook`.
//! * [`WebhookError`]: verification failures mapped to HTTP answers (401 JSON for a bad signature).
//! * feature `axum`: [`axum::VerifiedWebhook`] extractor and [`axum::SharedClient`] for a shared SDK client.
//! * feature `actix`: [`actix::VerifiedWebhook`] extractor and [`actix::SharedClient`] for actix-web 4.
//!
//! ```
//! use hitechcloud_core::{verifier_fn, WebhookError, WebhookVerifier};
//!
//! let verifier = verifier_fn(|body: &[u8], headers: &[(&str, &str)]| {
//!     let ok = headers.iter().any(|(k, v)| k.eq_ignore_ascii_case("x-signature") && *v == "valid");
//!     if ok { Ok(body.len()) } else { Err(WebhookError::invalid("signature mismatch")) }
//! });
//! assert_eq!(verifier.verify(b"{}", &[("X-Signature", "valid")]).unwrap(), 2);
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod config;
mod error;
mod webhook;

#[cfg(feature = "actix")]
pub mod actix;
#[cfg(feature = "axum")]
pub mod axum;

pub use config::{
    env_prefix_for, Config, ConfigLoader, ConfigSource, Environment, DEFAULT_MAX_RETRIES,
    DEFAULT_TIMEOUT, ENV_ENVIRONMENT, OTE_BASE_URL, USER_API_BASE_URL,
};
pub use error::{Error, MissingClient, Result, WebhookError};
pub use webhook::{find_header, verifier_fn, FnVerifier, WebhookVerifier};

/// Version of this crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
