mod access;
pub mod bucket;
pub mod change;
pub mod config;
pub mod credential;
pub mod db;
pub mod entity;
pub mod error;
pub mod festival;
pub mod http;
pub mod images;
mod login_limiter;
pub mod model;
mod opening_hours;
pub mod publish;
pub mod restore_images;
mod rpc;
pub mod secret;
pub mod unused_images;

/// protoから生成したコード
#[expect(
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    reason = "生成されたコードの中身は変えられない"
)]
pub mod proto {
    connectrpc::include_generated!();
}
