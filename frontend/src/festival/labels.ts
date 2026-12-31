import { FestivalStatus } from "@/gen/denpafest/admin/v1/festival_pb";

export const festivalStatusLabels: Record<FestivalStatus, string> = {
  [FestivalStatus.UNSPECIFIED]: "不明",
  [FestivalStatus.PREPARING]: "準備中",
  [FestivalStatus.PUBLISHED]: "公開中",
  [FestivalStatus.CLOSED]: "確定済み",
};
