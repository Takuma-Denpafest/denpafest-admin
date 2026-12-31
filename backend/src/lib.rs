pub mod config;
pub mod db;
pub mod error;
pub mod http;
pub mod model;
mod rpc;

/// protoから生成したコード
#[allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub mod proto {
    connectrpc::include_generated!();
}
