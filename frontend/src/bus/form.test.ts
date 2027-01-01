import { create } from "@bufbuild/protobuf";
import { expect, test } from "vitest";
import { BusContentSchema } from "@/gen/denpafest/admin/v1/bus_pb";
import { toContent, toForm } from "./form";

test("停留所を並べ替えても、時刻は停留所に付いていく", () => {
  const content = create(BusContentSchema, {
    name: "シャトルバス",
    outbound: {
      stops: ["駅", "公園", "学校"],
      trips: [{ festivalDayId: "a", times: ["08:30", "08:40", "08:50"] }],
    },
    inbound: { stops: ["学校", "駅"] },
  });
  const form = toForm(content);
  expect(toContent(form)).toEqual(content);

  form.outbound.stops = form.outbound.stops.slice(1).toReversed();
  form.outbound.stops.push({ key: "new", name: "病院" });
  const { outbound } = toContent(form);
  expect(outbound?.stops).toEqual(["学校", "公園", "病院"]);
  expect(outbound?.trips[0]?.times).toEqual(["08:50", "08:40", ""]);
});
