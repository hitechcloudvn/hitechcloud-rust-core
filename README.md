# HiTechCloud Rust Core

[Tiếng Việt](README.vi.md)

Shared foundation for the HiTechCloud Rust framework integrations (`hitechcloud-<product>-web` crates for axum and actix-web). It plays the same role as [`hitechcloud/laravel-core`](https://github.com/hitechcloudvn/hitechcloud-laravel-core) for the Laravel packages: applications normally depend on a product crate, which depends on this one.

| Item | Purpose |
| --- | --- |
| `Config`, `ConfigLoader`, `ConfigSource` | Settings from a configuration file (any serde source) and `<PREFIX>_*` environment variables |
| `WebhookVerifier` | Trait implemented by each product crate with its SDK's `verify_webhook` |
| `WebhookError` | Verification failure with HTTP status and error code, answered as JSON |
| `axum::VerifiedWebhook<V>`, `axum::SharedClient<C>` | axum 0.8 extractors (feature `axum`) |
| `actix::VerifiedWebhook<V>`, `actix::SharedClient<C>` | actix-web 4 extractors (feature `actix`) |

## Installation (until the crate is on crates.io)

```toml
[dependencies]
hitechcloud-core = { git = "https://github.com/hitechcloudvn/hitechcloud-rust-core", tag = "v0.1.0", features = ["axum"] }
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
