import { expect, test } from "vitest";
import { splitNames } from "./form";

test("歌う人の名前を1人ずつに分ける", () => {
  expect(splitNames("山田 花子、 佐藤,鈴木、")).toEqual(["山田 花子", "佐藤", "鈴木"]);
});
