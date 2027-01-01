import { expect, test } from "vitest";
import { type EntryRow, overlapping, splitNames } from "./form";

const row = (key: string, startsAt: string, endsAt: string): EntryRow => ({
  key,
  startsAt,
  endsAt,
  isBreak: true,
  title: "",
  artist: "",
  singers: "",
});

test("歌う人の名前を1人ずつに分ける", () => {
  expect(splitNames("山田 花子、 佐藤,鈴木、")).toEqual(["山田 花子", "佐藤", "鈴木"]);
});

test("時刻が重なる行を、入力の順によらず見つける", () => {
  const rows = [row("c", "13:20", "13:30"), row("a", "13:00", "13:25"), row("b", "13:30", "")];
  expect([...overlapping(rows)]).toEqual(["c"]);
  // 終わりと次の始まりが同じなら重ならない。
  expect(overlapping([row("a", "13:00", "13:10"), row("b", "13:10", "13:20")]).size).toBe(0);
});
