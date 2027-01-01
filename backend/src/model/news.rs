use jiff::Timestamp;
use uuid::Uuid;

use super::{Organization, PublishStatus};

/// お知らせ。写真も、この版番号でまとめて守る。
#[derive(Debug, toasty::Model)]
#[table = "news"]
pub struct News {
    #[key]
    pub id: Uuid,

    #[index]
    pub organization_id: Uuid,
    #[belongs_to]
    pub organization: toasty::Deferred<Organization>,

    pub title: String,
    /// 下書きなら空でもよい
    pub body: Option<String>,
    /// 実行委員だけが付けられる
    pub important: bool,
    pub status: PublishStatus,

    #[has_many]
    pub images: toasty::Deferred<Vec<NewsImage>>,

    /// 削除してから戻しても変わらない
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

/// お知らせの写真。先頭が代表の写真になる
#[derive(Debug, toasty::Model)]
pub struct NewsImage {
    #[key]
    pub id: Uuid,

    #[index]
    pub news_id: Uuid,
    #[belongs_to]
    pub news: toasty::Deferred<News>,

    pub image_id: Uuid,
    pub position: i32,
}
