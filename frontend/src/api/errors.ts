import { Code, ConnectError } from "@connectrpc/connect";
import { type ErrorInfo, ErrorInfoSchema, ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";

export type ApiError = {
  message: string;
  /** 入力の誤りのとき、該当する項目（protoの項目名） */
  field?: string;
  reason?: ErrorReason;
  notLoggedIn: boolean;
};

/** 理由を増やしたら、ここに文章を書くまで型検査が通らない。 */
const messages: Record<ErrorReason, (info: ErrorInfo) => string> = {
  [ErrorReason.UNSPECIFIED]: () => "処理できませんでした。",
  [ErrorReason.INVALID_PASSWORD]: () =>
    "パスワードが違います。配布されたパスワードを確かめてください。",
  [ErrorReason.NOT_LOGGED_IN]: () => "ログインの期限が切れました。もう一度ログインしてください。",
  [ErrorReason.TOO_MANY_LOGIN_ATTEMPTS]: (info) =>
    `ログインの失敗が続いたため、一時的に止めています。${info.retryAfterSeconds}秒後にもう一度試してください。`,
  [ErrorReason.PERMISSION_DENIED]: () => "この操作をする権限がありません。",
  [ErrorReason.FESTIVAL_LOCKED]: () => "確定した年度なので、変更できません。",
  [ErrorReason.NOT_FOUND]: () => "見つかりません。削除された可能性があります。",
  [ErrorReason.REQUIRED]: () => "入力してください。",
  [ErrorReason.TOO_LONG]: () => "長すぎます。短くしてください。",
  [ErrorReason.INVALID_VALUE]: () => "この値は使えません。",
  [ErrorReason.ALREADY_EXISTS]: () => "すでに登録されています。",
  [ErrorReason.CONFLICT]: () =>
    "ほかの人が先に変更しました。最新の内容を確かめてから、もう一度操作してください。",
  [ErrorReason.IN_USE]: (info) => `${quote(info.related)}で使われています。`,
  [ErrorReason.MISSING_REFERENCE]: (info) =>
    `使っていた${quote(info.related)}が削除されています。ほかのものを選ぶか、先に元に戻してください。`,
  [ErrorReason.ENDS_BEFORE_START]: () => "開始より後の時刻にしてください。",
  [ErrorReason.OUTSIDE_OPENING_HOURS]: () => "開場時間の中にしてください。",
  [ErrorReason.OUTSIDE_KARAOKE_HOURS]: () => "カラオケの開始から終了までの時刻にしてください。",
  [ErrorReason.BEFORE_PREVIOUS_STOP]: () => "前の停留所より前の時刻にはできません。",
  [ErrorReason.OUTSIDE_FESTIVAL_YEAR]: () => "この年度の日付にしてください。",
  [ErrorReason.NO_FESTIVAL_DAYS]: () => "開催日がありません。先に開催日を追加してください。",
  [ErrorReason.NO_PUBLISHED_FESTIVAL]: () => "公開中の年度がありません。",
  [ErrorReason.DESTINATION_NOT_SET]: () => "同期先が設定されていません。",
  [ErrorReason.DESTINATION_FAILED]: () =>
    "同期先に書き込めません。エンドポイントとネットワークを確かめてください。",
  [ErrorReason.DESTINATION_DENIED]: () =>
    "同期先に拒否されました。鍵が正しいか、バケットに書き込む権限があるかを確かめてください。",
  [ErrorReason.BUCKET_NOT_FOUND]: () => "同期先に、このバケットがありません。",
  [ErrorReason.INVALID_DOCUMENT]: (info) =>
    `公開するデータの形が正しくありません。開発者に伝えてください。（${info.related.join(", ")}）`,
  [ErrorReason.INTERRUPTED]: () => "途中でサーバーが止まりました。次の同期で送り直します。",
  [ErrorReason.INVALID_IMAGE]: () =>
    "写真として読めません。JPEG、PNG、WebPのどれかにしてください。",
  [ErrorReason.IMAGE_TOO_LARGE]: () => "大きすぎます。10MBまでの写真にしてください。",
  [ErrorReason.IMAGE_NOT_FOUND]: () =>
    "写真が残っていません。外してから、もう一度追加してください。",
  [ErrorReason.BOOTH_EXISTS]: (info) =>
    `この団体には、すでに出展${quote(info.related)}があります。出展は1つの団体に1つだけです。`,
  [ErrorReason.SESSIONS_CHANGED]: () =>
    "確かめている間に、この日を使う出展か企画が変わりました。最新の一覧を確かめてから、もう一度保存してください。",
  [ErrorReason.SESSIONS_OUTSIDE]: (info) =>
    `${quote(info.related)}の時刻が、開場時間に収まりません。先に時刻を直してください。`,
  [ErrorReason.IMAGE_STORAGE_FAILED]: () =>
    "写真の保存先につながりません。時間をおいて、もう一度試してください。",
};

const MAX_NAMES = 5;

function quote(names: string[]) {
  if (names.length === 0) return "もの";
  const shown = names.slice(0, MAX_NAMES).map((name) => `「${name}」`);
  return shown.join("") + (names.length > MAX_NAMES ? `など${names.length}件` : "");
}

/** 履歴に残った失敗の理由 */
export function describeInfo(info: ErrorInfo) {
  return messages[info.reason](info);
}

export function describeError(error: unknown): ApiError {
  const connectError = ConnectError.from(error);
  const info = connectError.findDetails(ErrorInfoSchema)[0];
  if (info) {
    return {
      message: describeInfo(info),
      field: info.field || undefined,
      reason: info.reason,
      notLoggedIn: info.reason === ErrorReason.NOT_LOGGED_IN,
    };
  }
  if (connectError.code === Code.Internal) {
    const id = connectError.metadata.get("x-request-id");
    const suffix = id ? `問い合わせ番号: ${id}` : "";
    return {
      message: `サーバーで問題が起きました。実行委員に伝えてください。${suffix}`,
      notLoggedIn: false,
    };
  }
  return {
    message: "サーバーにつながりません。時間をおいて再試行してください。",
    notLoggedIn: false,
  };
}
