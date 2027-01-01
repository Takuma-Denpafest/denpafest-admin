use uuid::Uuid;

use super::PublishStatus;

/// 協賛企業。必須は企業名だけ
#[derive(Debug, toasty::Model)]
pub struct Sponsor {
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,

    pub name: String,
    pub name_en: Option<String>,
    /// 企業サイト
    pub url: Option<String>,
    /// 事業内容
    pub business: Option<String>,
    pub banner_image_id: Option<Uuid>,

    // ここから下は、企業からのメッセージ
    pub person_name: Option<String>,
    pub person_role: Option<String>,
    pub person_photo_id: Option<Uuid>,
    /// 見出しの一言
    pub catch: Option<String>,
    /// 原体験
    pub origin: Option<String>,
    /// 事業紹介
    pub business_intro: Option<String>,
    /// 大切にしていること
    pub belief: Option<String>,
    /// 学生への一言
    pub to_students: Option<String>,

    pub status: PublishStatus,
    /// 年度の中での表示順
    pub position: i32,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}
