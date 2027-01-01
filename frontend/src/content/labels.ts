import { LiveState, PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";

export const publishStatusLabels: Record<PublishStatus, string> = {
  [PublishStatus.UNSPECIFIED]: "不明",
  [PublishStatus.DRAFT]: "下書き",
  [PublishStatus.PUBLISHED]: "公開",
};

/** 公開にしたものが、公開JSONにどこまで反映されているか */
export const liveStateLabels: Record<LiveState, string> = {
  // 準備中か確定済みの年度
  [LiveState.UNSPECIFIED]: "公開",
  [LiveState.WAITING]: "公開待ち",
  [LiveState.LIVE]: "公開中",
  [LiveState.LIVE_WITH_CHANGES]: "公開中（変更あり）",
};
