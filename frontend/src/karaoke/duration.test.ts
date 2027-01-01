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

test("長さを分と秒に分け、元に戻す", () => {
  expect(toDuration(272)).toEqual({ minutes: "4", seconds: "32" });
  expect(toSeconds(toDuration(272))).toBe(272);
  expect(toSeconds({ minutes: "", seconds: "45" })).toBe(45);
  expect([formatDuration(272), formatDuration(600), formatDuration(45), formatDuration(0)]).toEqual(
    ["4分32秒", "10分", "45秒", ""],
  );
});
