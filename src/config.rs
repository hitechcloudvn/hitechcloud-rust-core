//! Client and webhook configuration from a configuration source and the environment.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use serde::Deserialize;

use crate::error::{Error, Result, WebhookError};

/// Default base URL of the HiTechCloud User API.
pub const USER_API_BASE_URL: &str = "https://api.hitechcloud.vn/api";
/// Base URL of the HiTechCloud OTE (test) environment of the User API.
pub const OTE_BASE_URL: &str = "https://ote.hitechcloud.vn/api";
/// Default request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
/// Default number of retries.
pub const DEFAULT_MAX_RETRIES: u32 = 3;
/// Global environment variable selecting `production` or `ote` for every product.
pub const ENV_ENVIRONMENT: &str = "HITECHCLOUD_ENVIRONMENT";

/// Standard environment prefix for a product key: `sender` -> `HITECHCLOUD_SENDER`,
/// `status-page` -> `HITECHCLOUD_STATUS_PAGE`.
pub fn env_prefix_for(product_key: &str) -> String {
    let mut out = String::from("HITECHCLOUD_");
    for c in product_key.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push('_');
        }
    }
    out
}

/// Target environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Environment {
    /// Live environment (default).
    #[default]
    Production,
    /// OTE test environment.
    Ote,
}

impl FromStr for Environment {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "production" | "prod" | "live" => Ok(Self::Production),
            "ote" | "sandbox" | "test" => Ok(Self::Ote),
            other => Err(Error::config(format!(
                "unknown environment {other:?} (expected production or ote)"
            ))),
        }
    }
}

/// Values from a configuration file or any serde source (all optional). Environment variables override them.
///
/// ```
/// let source: hitechcloud_core::ConfigSource =
///     serde_json::from_str(r#"{"base_url": "https://api.hitechcloud.vn/api", "timeout_secs": 10}"#).unwrap();
/// assert_eq!(source.timeout_secs, Some(10.0));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConfigSource {
    /// Base URL.
    pub base_url: Option<String>,
    /// API key.
    pub api_key: Option<String>,
    /// API secret (request signing).
    pub api_secret: Option<String>,
    /// Webhook signing secret.
    pub webhook_secret: Option<String>,
    /// Request timeout in seconds.
    pub timeout_secs: Option<f64>,
    /// Maximum number of retries.
    pub max_retries: Option<u32>,
    /// `production` or `ote`.
    pub environment: Option<String>,
}

/// Resolved configuration of one product integration.
#[derive(Clone, PartialEq)]
pub struct Config {
    /// Environment variable prefix, e.g. `HITECHCLOUD_SENDER`.
    pub env_prefix: String,
    /// Selected environment.
    pub environment: Environment,
    /// Base URL without trailing slash.
    pub base_url: String,
    /// API key (`<PREFIX>_KEY`).
    pub api_key: Option<String>,
    /// API secret (`<PREFIX>_SECRET`).
    pub api_secret: Option<String>,
    /// Webhook signing secret (`<PREFIX>_WEBHOOK_SECRET`).
    pub webhook_secret: Option<String>,
    /// Request timeout (`<PREFIX>_TIMEOUT`, seconds).
    pub timeout: Duration,
    /// Maximum number of retries (`<PREFIX>_MAX_RETRIES`).
    pub max_retries: u32,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn redact(v: &Option<String>) -> &'static str {
            if v.is_some() {
                "[set]"
            } else {
                "[unset]"
            }
        }
        f.debug_struct("Config")
            .field("env_prefix", &self.env_prefix)
            .field("environment", &self.environment)
            .field("base_url", &self.base_url)
            .field("api_key", &redact(&self.api_key))
            .field("api_secret", &redact(&self.api_secret))
            .field("webhook_secret", &redact(&self.webhook_secret))
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish()
    }
}

impl Config {
    /// Load with the default User API base URLs from the process environment.
    pub fn from_env(env_prefix: impl Into<String>) -> Result<Self> {
        Self::loader(env_prefix).load()
    }

    /// Start a loader for a prefix such as `HITECHCLOUD_SENDER`.
    pub fn loader(env_prefix: impl Into<String>) -> ConfigLoader {
        ConfigLoader::new(env_prefix)
    }

    /// Full name of an environment variable of this product: `env_name("KEY")` -> `HITECHCLOUD_SENDER_KEY`.
    pub fn env_name(&self, suffix: &str) -> String {
        format!("{}_{}", self.env_prefix, suffix)
    }

    /// Webhook secret, or [`WebhookError::NotConfigured`].
    pub fn require_webhook_secret(&self) -> std::result::Result<&str, WebhookError> {
        self.webhook_secret
            .as_deref()
            .ok_or(WebhookError::NotConfigured)
    }

    /// API key, or a configuration error naming the variable to set.
    pub fn require_api_key(&self) -> Result<&str> {
        self.api_key
            .as_deref()
            .ok_or_else(|| Error::config(format!("{} is not set", self.env_name("KEY"))))
    }

    /// `true` for the OTE environment.
    pub fn is_ote(&self) -> bool {
        self.environment == Environment::Ote
    }
}

type Lookup = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Builder for [`Config`]. Precedence for every value: environment variable, then [`ConfigSource`], then default.
pub struct ConfigLoader {
    prefix: String,
    default_base_url: String,
    ote_base_url: Option<String>,
    source: ConfigSource,
    lookup: Option<Lookup>,
}

impl fmt::Debug for ConfigLoader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigLoader")
            .field("prefix", &self.prefix)
            .field("default_base_url", &self.default_base_url)
            .field("ote_base_url", &self.ote_base_url)
            .finish_non_exhaustive()
    }
}

impl ConfigLoader {
    /// Loader for a prefix (`HITECHCLOUD_SENDER`) with the User API defaults.
    pub fn new(env_prefix: impl Into<String>) -> Self {
        Self {
            prefix: env_prefix.into().trim_end_matches('_').to_string(),
            default_base_url: USER_API_BASE_URL.to_string(),
            ote_base_url: Some(OTE_BASE_URL.to_string()),
            source: ConfigSource::default(),
            lookup: None,
        }
    }

    /// Production base URL used when nothing else is configured (a product's own API host).
    pub fn default_base_url(mut self, url: impl Into<String>) -> Self {
        self.default_base_url = url.into();
        self
    }

    /// OTE base URL; `None` when the product has no OTE environment (selecting `ote` is then an error).
    pub fn ote_base_url(mut self, url: Option<String>) -> Self {
        self.ote_base_url = url;
        self
    }

    /// Values from a configuration file; environment variables still override them.
    pub fn source(mut self, source: ConfigSource) -> Self {
        self.source = source;
        self
    }

    /// Replace the process environment (tests, secret managers).
    pub fn lookup<F>(mut self, f: F) -> Self
    where
        F: Fn(&str) -> Option<String> + Send + Sync + 'static,
    {
        self.lookup = Some(Box::new(f));
        self
    }

    fn get(&self, name: &str) -> Option<String> {
        let raw = match &self.lookup {
            Some(f) => f(name),
            None => std::env::var(name).ok(),
        };
        raw.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }

    fn var(&self, suffix: &str) -> Option<String> {
        self.get(&format!("{}_{}", self.prefix, suffix))
    }

    /// Resolve the configuration.
    pub fn load(self) -> Result<Config> {
        let non_empty = |v: &Option<String>| v.clone().filter(|s| !s.trim().is_empty());
        let environment = match self
            .var("ENVIRONMENT")
            .or_else(|| self.get(ENV_ENVIRONMENT))
            .or_else(|| non_empty(&self.source.environment))
        {
            Some(v) => v.parse()?,
            None => Environment::Production,
        };
        let base_url = match self.var("URL").or_else(|| non_empty(&self.source.base_url)) {
            Some(url) => url,
            None => match environment {
                Environment::Production => self.default_base_url.clone(),
                Environment::Ote => self.ote_base_url.clone().ok_or_else(|| {
                    Error::config(format!(
                        "{} has no OTE environment; set {}_URL",
                        self.prefix, self.prefix
                    ))
                })?,
            },
        };
        let base_url = normalize_base_url(&base_url)?;
        let timeout = match self.var("TIMEOUT") {
            Some(v) => parse_seconds(&format!("{}_TIMEOUT", self.prefix), &v)?,
            None => match self.source.timeout_secs {
                Some(secs) => seconds(&format!("{}_TIMEOUT", self.prefix), secs)?,
                None => DEFAULT_TIMEOUT,
            },
        };
        let max_retries = match self.var("MAX_RETRIES") {
            Some(v) => v.parse::<u32>().map_err(|_| {
                Error::config(format!(
                    "{}_MAX_RETRIES must be a non-negative integer",
                    self.prefix
                ))
            })?,
            None => self.source.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
        };
        Ok(Config {
            api_key: self.var("KEY").or_else(|| non_empty(&self.source.api_key)),
            api_secret: self
                .var("SECRET")
                .or_else(|| non_empty(&self.source.api_secret)),
            webhook_secret: self
                .var("WEBHOOK_SECRET")
                .or_else(|| non_empty(&self.source.webhook_secret)),
            env_prefix: self.prefix,
            environment,
            base_url,
            timeout,
            max_retries,
        })
    }
}

fn normalize_base_url(url: &str) -> Result<String> {
    let url = url.trim().trim_end_matches('/');
    let lower = url.to_ascii_lowercase();
    let host = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    match host {
        Some(rest) if !rest.is_empty() => Ok(url.to_string()),
        _ => Err(Error::config(format!(
            "base URL must start with http:// or https://: {url:?}"
        ))),
    }
}

fn parse_seconds(name: &str, value: &str) -> Result<Duration> {
    let secs: f64 = value
        .parse()
        .map_err(|_| Error::config(format!("{name} must be a number of seconds")))?;
    seconds(name, secs)
}

fn seconds(name: &str, secs: f64) -> Result<Duration> {
    if !secs.is_finite() || secs <= 0.0 {
        return Err(Error::config(format!(
            "{name} must be a positive number of seconds"
        )));
    }
    Ok(Duration::from_secs_f64(secs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + Send + Sync + 'static {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn defaults_to_user_api() {
        let c = Config::loader("HITECHCLOUD_TEST")
            .lookup(env(&[]))
            .load()
            .unwrap();
        assert_eq!(c.base_url, USER_API_BASE_URL);
        assert_eq!(c.environment, Environment::Production);
        assert_eq!(c.timeout, DEFAULT_TIMEOUT);
        assert_eq!(c.max_retries, DEFAULT_MAX_RETRIES);
        assert!(c.api_key.is_none());
        assert_eq!(c.require_webhook_secret(), Err(WebhookError::NotConfigured));
        assert!(c.require_api_key().is_err());
    }

    #[test]
    fn reads_prefixed_variables() {
        let c = Config::loader("HITECHCLOUD_TEST_")
            .lookup(env(&[
                ("HITECHCLOUD_TEST_URL", "https://example.test/v1/"),
                ("HITECHCLOUD_TEST_KEY", "key"),
                ("HITECHCLOUD_TEST_SECRET", "secret"),
                ("HITECHCLOUD_TEST_WEBHOOK_SECRET", "whsec_test"),
                ("HITECHCLOUD_TEST_TIMEOUT", "2.5"),
                ("HITECHCLOUD_TEST_MAX_RETRIES", "0"),
            ]))
            .load()
            .unwrap();
        assert_eq!(c.env_prefix, "HITECHCLOUD_TEST");
        assert_eq!(c.base_url, "https://example.test/v1");
        assert_eq!(c.api_key.as_deref(), Some("key"));
        assert_eq!(c.api_secret.as_deref(), Some("secret"));
        assert_eq!(c.require_webhook_secret(), Ok("whsec_test"));
        assert_eq!(c.timeout, Duration::from_millis(2500));
        assert_eq!(c.max_retries, 0);
        assert_eq!(c.env_name("KEY"), "HITECHCLOUD_TEST_KEY");
        let debug = format!("{c:?}");
        assert!(!debug.contains("whsec_test") && !debug.contains("\"secret\""));
    }

    #[test]
    fn ote_environment() {
        let c = Config::loader("HITECHCLOUD_TEST")
            .lookup(env(&[("HITECHCLOUD_ENVIRONMENT", "ote")]))
            .load()
            .unwrap();
        assert!(c.is_ote());
        assert_eq!(c.base_url, OTE_BASE_URL);

        let err = Config::loader("HITECHCLOUD_TEST")
            .default_base_url("https://product.example.test")
            .ote_base_url(None)
            .lookup(env(&[("HITECHCLOUD_TEST_ENVIRONMENT", "ote")]))
            .load()
            .unwrap_err();
        assert!(err.to_string().contains("no OTE environment"));
    }

    #[test]
    fn product_default_and_source() {
        let source = ConfigSource {
            api_key: Some("from-file".into()),
            timeout_secs: Some(5.0),
            ..ConfigSource::default()
        };
        let c = Config::loader("HITECHCLOUD_TEST")
            .default_base_url("https://product.example.test/v1")
            .source(source)
            .lookup(env(&[("HITECHCLOUD_TEST_KEY", "from-env")]))
            .load()
            .unwrap();
        assert_eq!(c.base_url, "https://product.example.test/v1");
        assert_eq!(c.api_key.as_deref(), Some("from-env"));
        assert_eq!(c.timeout, Duration::from_secs(5));
    }

    #[test]
    fn rejects_bad_values() {
        for (name, value) in [
            ("HITECHCLOUD_TEST_URL", "ftp://example.test"),
            ("HITECHCLOUD_TEST_TIMEOUT", "soon"),
            ("HITECHCLOUD_TEST_TIMEOUT", "0"),
            ("HITECHCLOUD_TEST_MAX_RETRIES", "-1"),
            ("HITECHCLOUD_TEST_ENVIRONMENT", "staging"),
        ] {
            let result = Config::loader("HITECHCLOUD_TEST")
                .lookup(env(&[(name, value)]))
                .load();
            assert!(matches!(result, Err(Error::Config(_))), "{name}={value}");
        }
    }

    #[test]
    fn prefix_for_product_key() {
        assert_eq!(env_prefix_for("status-page"), "HITECHCLOUD_STATUS_PAGE");
        assert_eq!(env_prefix_for("sender"), "HITECHCLOUD_SENDER");
    }
}
