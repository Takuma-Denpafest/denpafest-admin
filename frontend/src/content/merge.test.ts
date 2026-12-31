import { create, type MessageInitShape } from "@bufbuild/protobuf";
import { expect, test } from "vitest";
import { BoothContentSchema } from "@/gen/denpafest/admin/v1/booth_pb";
import { changedFields, merge, take } from "./merge";

const booth = (init: MessageInitShape<typeof BoothContentSchema>) =>
  create(BoothContentSchema, { name: "たこ焼き", ...init });

test("別々の項目の変更は、どちらも残る", () => {
  const { content, conflicts } = merge(
    BoothContentSchema,
    booth({}),
    booth({ description: "外はカリッと" }),
    booth({ locationId: "中庭", menu: [{ name: "8個入り", price: 500 }] }),
  );
  expect(conflicts).toEqual([]);
  expect(content).toMatchObject({ description: "外はカリッと", locationId: "中庭" });
  expect(content.menu).toHaveLength(1);
});

test("同じ項目を違う内容に変えたときだけ、選んでもらう", () => {
  const mine = booth({ name: "A", description: "同じ文" });
  const theirs = booth({ name: "B", description: "同じ文" });
  const { content, conflicts } = merge(BoothContentSchema, booth({}), mine, theirs);
  expect(conflicts).toEqual(["name"]);
  expect(content.name).toBe("B");
  expect(take(BoothContentSchema, content, mine, conflicts).name).toBe("A");
});

test("一覧の中身や順番の違いも変更とみなす", () => {
  const [a, b] = [
    { name: "お茶", price: 100 },
    { name: "水", price: 100 },
  ];
  expect(
    changedFields(BoothContentSchema, booth({ menu: [a, b] }), booth({ menu: [b, a] })),
  ).toEqual(["menu"]);
});
