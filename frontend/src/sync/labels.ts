import {
  Document,
  PendingChange_Kind as Kind,
  type PendingChange,
  type Publication,
  Publication_Status as Status,
} from "@/gen/denpafest/admin/v1/sync_pb";

const documentLabels: Record<Document, string> = {
  [Document.UNSPECIFIED]: "不明",
  [Document.FESTIVAL]: "基本情報",
  [Document.LOCATIONS]: "場所",
  [Document.BOOTHS]: "出展",
  [Document.EVENTS]: "企画",
  [Document.KARAOKE]: "カラオケ",
  [Document.BUS]: "バス",
  [Document.NEWS]: "お知らせ",
  [Document.SPONSORS]: "協賛企業",
};

/** 「出展を追加」のように、何が変わるかを表す。 */
export function describeChange({ document, kind }: PendingChange) {
  const label = documentLabels[document];
  switch (kind) {
    case Kind.ADDED:
      return `${label}を追加`;
    case Kind.REMOVED:
      return `${label}を取り下げ`;
    case Kind.REORDERED:
      return `${label}の表示順を変更`;
    case Kind.CHANGED:
    case Kind.UNSPECIFIED:
      return `${label}を変更`;
  }
}

export const publicationStatusLabels: Record<Publication["status"], string> = {
  [Status.UNSPECIFIED]: "不明",
  [Status.RUNNING]: "実行中",
  [Status.SUCCEEDED]: "成功",
  [Status.FAILED]: "失敗",
};
