import { expect, test } from "vitest";
import { markChanged, splitChanged } from "./diff";

test("文は、違う単語だけに印を付ける", () => {
  expect(splitChanged("営業は11時から", "営業は10時から")).toEqual([
    { text: "営業は", changed: false },
    { text: "11", changed: true },
    { text: "時から", changed: false },
  ]);
  expect(splitChanged("同じ", "同じ")).toEqual([{ text: "同じ", changed: false }]);
  expect(splitChanged("追加", "")).toEqual([{ text: "追加", changed: true }]);
});

test("一覧は、相手にない行だけに印を付ける", () => {
  expect(markChanged(["a", "c", "b"], ["a", "b"])).toEqual([false, true, false]);
  expect(markChanged(["b", "a"], ["a", "b"]).filter(Boolean)).toHaveLength(1);
});
