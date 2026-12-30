<p align="center"><img src="docs/presentation/images/banner-en.png" alt="HiTechCloud Rust Core: Configuration, webhook verification and shared clients for axum and actix-web"></p>

# HiTechCloud Rust Core

**English** · [Tiếng Việt](README.vi.md)

The crate `hitechcloud-core` is the base of the `hitechcloud-<product>-web` crates. It loads settings, defines the verifier trait and provides extractors for axum 0.8 and actix-web 4. Applications normally get it through a product crate; add it yourself when you verify another signed webhook. It is published on crates.io.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-rust-core-en.pptx), [PDF](docs/presentation/hitechcloud-rust-core-en.pdf)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="Building blocks of the crate: Config loader; WebhookVerifier trait; axum feature; actix feature; SharedClient; WebhookError"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Request arrives → Verifier runs → Event is built → Handler or error"></p>

## What it provides

[![CI](https://github.com/hitechcloudvn/hitechcloud-rust-core/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-rust-core/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/hitechcloud-core)](https://crates.io/crates/hitechcloud-core)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

| Item | Purpose |
| --- | --- |
| `Config`, `ConfigLoader`, `ConfigSource` | Settings from a configuration file (any serde source) and `<PREFIX>_*` environment variables |
| `WebhookVerifier` | Trait implemented by each product crate with its SDK's `verify_webhook` |
| `WebhookError` | Verification failure with HTTP status and error code, answered as JSON |
| `axum::VerifiedWebhook<V>`, `axum::SharedClient<C>` | axum 0.8 extractors (feature `axum`) |
| `actix::VerifiedWebhook<V>`, `actix::SharedClient<C>` | actix-web 4 extractors (feature `actix`) |

Ready crates built on it: [Pay Connect](https://github.com/hitechcloudvn/hitechcloud-payconnect-rust-web), [Registrar](https://github.com/hitechcloudvn/hitechcloud-registrar-rust-web), [Sender](https://github.com/hitechcloudvn/hitechcloud-sender-rust-web), [Status Page](https://github.com/hitechcloudvn/hitechcloud-status-page-rust-web).

## Installation

```toml
[dependencies]
hitechcloud-core = { version = "0.1", features = ["axum"] }
```

Use `features = ["actix"]` for actix-web. Both features can be enabled together.

## Configuration

`Config::loader("HITECHCLOUD_SENDER")` reads, for every value, the environment variable first, then the optional `ConfigSource` (for example a section of your configuration file), then the default:

| Variable | Default |
| --- | --- |
| `<PREFIX>_URL` | `https://api.hitechcloud.vn/api` (User API) or the product's own base URL; `https://ote.hitechcloud.vn/api` in the OTE environment |
| `<PREFIX>_KEY`, `<PREFIX>_SECRET` | unset |
| `<PREFIX>_WEBHOOK_SECRET` | unset (webhook requests then answer 500 `webhook_secret_not_configured`) |
| `<PREFIX>_TIMEOUT` | 30 (seconds) |
| `<PREFIX>_MAX_RETRIES` | 3 |
| `<PREFIX>_ENVIRONMENT`, then `HITECHCLOUD_ENVIRONMENT` | `production` (or `ote`) |

```rust
use hitechcloud_core::{Config, ConfigSource};

let source: ConfigSource = serde_json::from_str(r#"{"timeout_secs": 10}"#)?;
let config = Config::loader("HITECHCLOUD_SENDER")
    .default_base_url("https://api-sender.hitechcloud.vn/v1")
    .ote_base_url(None)
    .source(source)
    .load()?;
```

`Debug` output of `Config` never prints secrets.

## Webhooks with axum

```rust
use axum::{routing::post, Router};
use hitechcloud_core::axum::{webhook_layer, VerifiedWebhook};

async fn handle(VerifiedWebhook(event): VerifiedWebhook<MyVerifier>) -> &'static str {
    // event is MyVerifier::Event, produced only for correctly signed deliveries
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks", post(handle))
    .layer(webhook_layer(MyVerifier::from_env()?));
```

The extractor reads the raw body (respecting `DefaultBodyLimit`), passes it with the headers to the verifier and rejects with JSON:

| Status | `error` | When |
| --- | --- | --- |
| 401 | `invalid_signature` | signature, timestamp or payload invalid |
| 500 | `webhook_secret_not_configured` | the verifier has no secret |
| 500 | `webhook_verifier_missing` | `webhook_layer` was not added |
| 413 / 400 | `invalid_body` | the body could not be read |

Share a client with every handler: `.layer(client_layer(client))` and extract `SharedClient<MyClient>`.

## Webhooks with actix-web

```rust
use actix_web::{web, App};
use hitechcloud_core::actix::{webhook_data, VerifiedWebhook};

async fn handle(VerifiedWebhook(event): VerifiedWebhook<MyVerifier>) -> &'static str {
    "ok"
}

App::new()
    .app_data(webhook_data(MyVerifier::from_env()?))
    .route("/webhooks", web::post().to(handle));
```

The answers are the same as for axum; the body limit is the route's `web::PayloadConfig`. Share a client with `.app_data(client_data(client))` and extract `SharedClient<MyClient>`.

## Writing a verifier

```rust
use hitechcloud_core::{WebhookError, WebhookVerifier};

struct MyVerifier { secret: String }

impl WebhookVerifier for MyVerifier {
    type Event = serde_json::Value;

    fn verify(&self, payload: &[u8], headers: &[(&str, &str)]) -> Result<Self::Event, WebhookError> {
        if self.secret.is_empty() {
            return Err(WebhookError::NotConfigured);
        }
        product_sdk::verify_webhook(payload, headers, &self.secret, Default::default())
            .map_err(|e| WebhookError::invalid(e.to_string()))
    }
}
```

## Examples

```bash
cargo run --example config
EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example axum_webhook --features axum
EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example actix_webhook --features actix
```

## Development

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT, see [LICENSE](LICENSE).

## Project documents

[License](LICENSE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
