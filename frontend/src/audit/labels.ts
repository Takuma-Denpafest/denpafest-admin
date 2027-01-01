import { AuditAction, type AuditLog, EntityType } from "@/gen/denpafest/admin/v1/audit_pb";

export const entityTypeLabels: Record<EntityType, string> = {
  [EntityType.UNSPECIFIED]: "不明",
  [EntityType.BOOTH]: "出展",
  [EntityType.EVENT]: "企画",
  [EntityType.NEWS]: "お知らせ",
  [EntityType.SPONSOR]: "協賛企業",
  [EntityType.KARAOKE]: "カラオケ",
  [EntityType.BUS]: "バス",
  [EntityType.ORGANIZATION]: "団体",
  [EntityType.LOCATION]: "場所",
  [EntityType.FESTIVAL_DAY]: "開催日",
  [EntityType.FESTIVAL]: "年度",
  [EntityType.SYNC]: "同期の設定",
  [EntityType.IMAGE]: "使われていない写真",
};

/** 「出展「たこ焼き」を変更」のように、何をしたかを1行で表す。 */
export function describeLog({ action, entityType, entityName }: AuditLog): string {
  const type = entityTypeLabels[entityType];
  const target = `${type}「${entityName}」`;
  switch (action) {
    case AuditAction.CREATE:
      return `${target}を追加`;
    case AuditAction.UPDATE:
      if (entityType === EntityType.SYNC) return "同期の設定を変更";
      return `${target}を変更`;
    case AuditAction.DELETE:
      if (entityType === EntityType.IMAGE) return `${type}を削除`;
      return `${target}を削除`;
    case AuditAction.RESTORE:
      return `${target}を前の内容に戻した`;
    case AuditAction.REORDER:
      return `${type}の表示順を変更`;
    case AuditAction.LOGIN:
      return "ログイン";
    case AuditAction.VIEW_PASSWORD:
      return entityType === EntityType.FESTIVAL
        ? "全団体のパスワードを表示"
        : `${target}のパスワードを表示`;
    case AuditAction.REISSUE_PASSWORD:
      return `${target}のパスワードを作り直し`;
    case AuditAction.PUBLISH:
      return entityType === EntityType.SYNC ? "今すぐ公開" : `${target}を公開`;
    case AuditAction.CLOSE:
      return `${target}を確定`;
    case AuditAction.UNSPECIFIED:
      return `${target}を操作`;
  }
}
