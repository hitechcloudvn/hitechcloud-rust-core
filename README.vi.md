# HiTechCloud Rust Core

[English](README.md)

Nền tảng dùng chung cho các gói tích hợp framework Rust của HiTechCloud (crate `hitechcloud-<sản phẩm>-web` cho axum và actix-web). Vai trò giống [`hitechcloud/laravel-core`](https://github.com/hitechcloudvn/hitechcloud-laravel-core) với các gói Laravel: ứng dụng thường chỉ khai báo crate của sản phẩm, crate đó tự kéo crate này.

| Thành phần | Công dụng |
| --- | --- |
| `Config`, `ConfigLoader`, `ConfigSource` | Cấu hình từ tệp cấu hình (mọi nguồn serde) và biến môi trường `<PREFIX>_*` |
| `WebhookVerifier` | Trait mà mỗi crate sản phẩm cài đặt bằng `verify_webhook` của SDK |
| `WebhookError` | Lỗi xác minh kèm mã HTTP và mã lỗi, trả về dạng JSON |
| `axum::VerifiedWebhook<V>`, `axum::SharedClient<C>` | Extractor cho axum 0.8 (feature `axum`) |
| `actix::VerifiedWebhook<V>`, `actix::SharedClient<C>` | Extractor cho actix-web 4 (feature `actix`) |

## Cài đặt (trong khi crate chưa lên crates.io)

```toml
[dependencies]
hitechcloud-core = { git = "https://github.com/hitechcloudvn/hitechcloud-rust-core", tag = "v0.1.0", features = ["axum"] }
```

Dùng `features = ["actix"]` cho actix-web. Có thể bật cả hai.

## Cấu hình

`Config::loader("HITECHCLOUD_SENDER")` đọc mỗi giá trị theo thứ tự: biến môi trường, rồi `ConfigSource` (ví dụ một mục trong tệp cấu hình của bạn), rồi giá trị mặc định:

| Biến | Mặc định |
| --- | --- |
| `<PREFIX>_URL` | `https://api.hitechcloud.vn/api` (User API) hoặc địa chỉ API riêng của sản phẩm; `https://ote.hitechcloud.vn/api` ở môi trường OTE |
| `<PREFIX>_KEY`, `<PREFIX>_SECRET` | không đặt |
| `<PREFIX>_WEBHOOK_SECRET` | không đặt (khi đó webhook trả 500 `webhook_secret_not_configured`) |
| `<PREFIX>_TIMEOUT` | 30 (giây) |
| `<PREFIX>_MAX_RETRIES` | 3 |
| `<PREFIX>_ENVIRONMENT`, sau đó `HITECHCLOUD_ENVIRONMENT` | `production` (hoặc `ote`) |

```rust
use hitechcloud_core::{Config, ConfigSource};

let source: ConfigSource = serde_json::from_str(r#"{"timeout_secs": 10}"#)?;
let config = Config::loader("HITECHCLOUD_SENDER")
    .default_base_url("https://api-sender.hitechcloud.vn/v1")
    .ote_base_url(None)
    .source(source)
    .load()?;
```

Kết quả `Debug` của `Config` không bao giờ in khoá bí mật.

## Webhook với axum

```rust
use axum::{routing::post, Router};
use hitechcloud_core::axum::{webhook_layer, VerifiedWebhook};

async fn handle(VerifiedWebhook(event): VerifiedWebhook<MyVerifier>) -> &'static str {
    // event là MyVerifier::Event, chỉ có khi chữ ký hợp lệ
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks", post(handle))
    .layer(webhook_layer(MyVerifier::from_env()?));
```

Extractor đọc nguyên văn body (theo giới hạn `DefaultBodyLimit`), chuyển cùng header cho verifier và từ chối bằng JSON:

| Mã | `error` | Khi nào |
| --- | --- | --- |
| 401 | `invalid_signature` | chữ ký, timestamp hoặc payload không hợp lệ |
| 500 | `webhook_secret_not_configured` | verifier chưa có secret |
| 500 | `webhook_verifier_missing` | chưa thêm `webhook_layer` |
| 413 / 400 | `invalid_body` | không đọc được body |

Dùng chung một client cho mọi handler: `.layer(client_layer(client))` rồi lấy bằng `SharedClient<MyClient>`.

## Webhook với actix-web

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

Các mã trả về giống axum; giới hạn body là `web::PayloadConfig` của route. Dùng chung client bằng `.app_data(client_data(client))` và `SharedClient<MyClient>`.

## Tự viết verifier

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

## Ví dụ

```bash
cargo run --example config
EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example axum_webhook --features axum
EXAMPLE_WEBHOOK_SECRET=change-me cargo run --example actix_webhook --features actix
```

## Phát triển

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## Giấy phép

MIT, xem [LICENSE](LICENSE).
