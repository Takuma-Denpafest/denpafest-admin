mod status;

use std::sync::Arc;

use connectrpc::Router;
use toasty::Db;

/// すべてのRPCをまとめる。
pub fn router(db: Db) -> Router {
    Router::new().add_service(Arc::new(status::Status { db }))
}
