/// 出展、企画、お知らせなどを公開するか
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, toasty::Embed,
)]
#[serde(rename_all = "snake_case")]
pub enum PublishStatus {
    /// 下書き。公開されない
    Draft,
    Published,
}
