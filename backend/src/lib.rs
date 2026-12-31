pub mod config;
pub mod db;
pub mod error;
pub mod http;
pub mod model;
mod rpc;

/// protoから生成したコード
#[expect(
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    reason = "生成されたコードの中身は変えられない"
)]
pub mod proto {
    connectrpc::include_generated!();
}
