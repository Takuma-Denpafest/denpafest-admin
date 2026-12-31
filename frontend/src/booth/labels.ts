import { PublishStatus } from "@/gen/denpafest/admin/v1/booth_pb";

export const publishStatusLabels: Record<PublishStatus, string> = {
  [PublishStatus.UNSPECIFIED]: "不明",
  [PublishStatus.DRAFT]: "下書き",
  [PublishStatus.PUBLISHED]: "公開",
};
