import { ConnectError } from "@connectrpc/connect";
import { afterEach, expect, test, vi } from "vitest";
import { describeError } from "@/api/errors";
import { UploadError, uploadImage } from "./upload";

afterEach(() => vi.unstubAllGlobals());

const send = (file: File) =>
  uploadImage("2027", "org", file).then(
    () => "",
    (error) =>
      describeError(new UploadError({ name: file.name, error: ConnectError.from(error) })).message,
  );

test("大きすぎる写真は、送らずに理由を伝える", async () => {
  const fetch = vi.fn();
  vi.stubGlobal("fetch", fetch);
  expect(await send(new File([new Uint8Array(10 * 1024 * 1024 + 1)], "a.jpg"))).toContain("10MB");
  expect(fetch).not.toHaveBeenCalled();
});

test("サーバーが返した理由を伝える", async () => {
  // reason = INVALID_IMAGE, field = "image"
  const details = [{ type: "denpafest.admin.v1.ErrorInfo", value: "CBkSBWltYWdl" }];
  const body = { code: "invalid_argument", message: "", details };
  vi.stubGlobal("fetch", async () => Response.json(body, { status: 400 }));
  expect(await send(new File(["text"], "a.txt"))).toContain("JPEG");
});

test("途中の機器が返したエラーでも、つながらないことを伝える", async () => {
  vi.stubGlobal("fetch", async () => new Response("<html>", { status: 502 }));
  expect(await send(new File(["text"], "a.jpg"))).toContain("つながりません");
});
