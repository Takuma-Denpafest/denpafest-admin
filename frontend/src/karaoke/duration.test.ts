import { expect, test } from "vitest";
import { addSeconds, formatDuration, schedule, toDuration, toSeconds } from "./duration";

test("交代時間は曲と曲の間だけに入る", () => {
  const entries = [
    { seconds: 272, isBreak: false },
    { seconds: 200, isBreak: false },
    { seconds: 600, isBreak: true },
    { seconds: 180, isBreak: false },
  ];
  const times = schedule(entries, 90).map(({ start, end }) => [
    addSeconds("13:00", start),
    addSeconds("13:00", end),
  ]);
  expect(times).toEqual([
    ["13:00:00", "13:04:32"],
    ["13:06:02", "13:09:22"],
    ["13:09:22", "13:19:22"],
    ["13:19:22", "13:22:22"],
  ]);
});

test("長さの入力を秒数にする", () => {
  const seconds = ["5:30", "５：３０", "530", "5", "0:45", "12:05", ""].map(toSeconds);
  expect(seconds).toEqual([330, 330, 330, 300, 45, 725, 0]);
  // 読めないもの
  expect(["5:3", "5:60", "590", "abc"].map(toSeconds)).toEqual([0, 0, 0, 0]);
  expect([330, 600, 45, 0].map(toDuration)).toEqual(["5:30", "10:00", "0:45", ""]);
  expect([272, 600, 45, 0].map(formatDuration)).toEqual(["4分32秒", "10分", "45秒", ""]);
});
