<p align="center"><img src="images/banner-vi.png" alt="HiTechCloud Rust Core"></p>

# Showcase: HiTechCloud Rust Core

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Cấu hình, kiểm webhook và client dùng chung cho axum và actix-web.

Tải về: [PowerPoint](hitechcloud-rust-core-vi.pptx) · [PDF](hitechcloud-rust-core-vi.pdf)

## Để kiểu dữ liệu giữ việc kiểm tra

| Trước đây | Với dự án này |
| --- | --- |
| Handler có thể quên kiểm chữ ký | VerifiedWebhook<V> chỉ tồn tại sau khi kiểm thành công |
| Cấu hình lúc lấy từ tệp, lúc từ biến môi trường | Một loader gộp cả hai theo thứ tự cố định |
| In debug làm lộ khoá trong log | Debug của Config không in secret |

## Các khối của crate

<img src="images/features-vi.png" alt="Bộ nạp cấu hình; Trait WebhookVerifier; Feature axum; Feature actix; SharedClient; WebhookError">

## Từ yêu cầu đến sự kiện có kiểu

<img src="images/flow-vi.png" alt="Yêu cầu tới → Verifier chạy → Tạo sự kiện → Handler hoặc lỗi">

## Các phần trong crate

| Thành phần | Nhiệm vụ |
| --- | --- |
| Config, ConfigLoader, ConfigSource | Cấu hình từ tệp và từ biến <PREFIX>_* |
| WebhookVerifier, WebhookError | Trait cho việc kiểm và phản hồi khi không đạt |
| axum | VerifiedWebhook, SharedClient, webhook_layer, client_layer |
| actix | VerifiedWebhook, SharedClient, webhook_data, client_data |
| examples/ | config, axum_webhook và actix_webhook |

## Chạy thử ví dụ

1. Clone kho mã và chạy ví dụ config
2. Chạy ví dụ webhook với axum hoặc actix
3. Cài đặt WebhookVerifier cho webhook của bạn

```bash
# in your project
cargo add hitechcloud-core --features axum   # or actix

# from a clone of this repository
cargo run --example config
export EXAMPLE_WEBHOOK_SECRET=change-me
cargo run --example axum_webhook --features axum
cargo run --example actix_webhook --features actix
```

## Điều cần biết

- **Ưu tiên crate sản phẩm.** Pay Connect, Registrar, Sender, Status Page đã có sẵn crate web
- **Mặc định không kèm framework.** Hãy bật feature axum hoặc actix; có thể bật cả hai
- **Giới hạn thân do bạn đặt.** Giới hạn lấy từ DefaultBodyLimit của axum và PayloadConfig của actix-web

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-rust-core-vi.pdf)
