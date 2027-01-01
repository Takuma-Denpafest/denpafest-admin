use jiff::Timestamp;
use uuid::Uuid;

/// アップロードした写真。本体はストレージに置く。書き換えず、差し替えるときは新しく作る。
#[derive(Debug, toasty::Model)]
pub struct Image {
    #[key]
    pub id: Uuid,

    /// この写真を使える団体。団体を削除しても、元に戻せるように残す
    #[index]
    pub organization_id: Uuid,

    pub width: i32,
    pub height: i32,
    /// バイト数
    pub size: i32,
    pub created_at: Timestamp,

    /// 一度でもデータに付けて保存したか。付けた写真は、監査ログから戻せるようにしばらく残す
    pub used: bool,
    /// 最後にデータから外した日時。ほかのデータがまだ使っていることもある
    pub removed_at: Option<Timestamp>,
}

impl Image {
    /// ストレージと公開JSONで使うキー
    pub fn key(id: Uuid) -> String {
        format!("images/{id}.webp")
    }
}
