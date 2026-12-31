import { Code, ConnectError } from "@connectrpc/connect";
import { expect, test } from "vitest";
import { ErrorInfoSchema, ErrorReason } from "@/gen/denpafest/admin/v1/error_pb";
import { describeError } from "./errors";

test("理由ごとの文章と、該当する項目を返す", () => {
  const error = new ConnectError("invalid input", Code.InvalidArgument, undefined, [
    { desc: ErrorInfoSchema, value: { reason: ErrorReason.REQUIRED, field: "name" } },
  ]);
  expect(describeError(error)).toEqual({
    message: "入力してください。",
    field: "name",
    reason: ErrorReason.REQUIRED,
    notLoggedIn: false,
  });
});

test("サーバー内部のエラーには問い合わせ番号を付ける", () => {
  const error = new ConnectError("internal error", Code.Internal, { "x-request-id": "abc-123" });
  expect(describeError(error).message).toContain("問い合わせ番号: abc-123");
});

test("つながらないときは再試行を促す", () => {
  expect(describeError(new TypeError("Failed to fetch")).message).toContain("再試行");
});
