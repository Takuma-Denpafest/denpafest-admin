import { expect, test } from "vitest";
import { type Hours, plansFor, resolve } from "./adjust";

const from: Hours = { opensAt: "10:00", closesAt: "16:00" };
const times = (startsAt: string, endsAt: string) => ({ startsAt, endsAt });

test("はみ出すものは、縮める案を初めから選ぶ", () => {
  const to = { opensAt: "10:00", closesAt: "15:00" };
  const plans = plansFor(times("10:00", "16:00"), from, to);
  expect(plans).toEqual({ trim: times("10:00", "15:00") });
  expect(resolve(plans)).toEqual({ plan: "trim" });
  expect(plansFor(times("11:00", "12:00"), from, to)).toEqual({ keep: times("11:00", "12:00") });
});

test("広げる案は、前の開場や閉場と同じ時刻のものだけに出し、選ぶまで使わない", () => {
  const to = { opensAt: "09:00", closesAt: "17:00" };
  const plans = plansFor(times("10:00", "15:00"), from, to);
  expect(plans).toEqual({ keep: times("10:00", "15:00"), stretch: times("09:00", "15:00") });
  expect(resolve(plans)).toEqual({ plan: "keep" });
  expect(plansFor(times("11:00", "15:00"), from, to).stretch).toBeUndefined();
});

test("片方を縮めて片方を広げるときは、縮めるだけの案を先に選ぶ", () => {
  const to = { opensAt: "09:00", closesAt: "15:00" };
  const plans = plansFor(times("10:00", "16:00"), from, to);
  expect(plans).toEqual({ trim: times("10:00", "15:00"), stretch: times("09:00", "15:00") });
  expect(resolve(plans)).toEqual({ plan: "trim" });
});

test("まったく重ならないものは、手で入力してもらう", () => {
  const plans = plansFor(times("15:00", "16:00"), from, { opensAt: "10:00", closesAt: "15:00" });
  expect(plans).toEqual({});
  expect(resolve(plans, { plan: "trim" }).plan).toBe("manual");
});

test("開場時間を戻して直す必要がなくなったら、手で入力した時刻も使わない", () => {
  const manual = { plan: "manual", times: times("10:00", "11:00") } as const;
  const narrow = plansFor(times("15:00", "16:00"), from, { opensAt: "10:00", closesAt: "15:00" });
  expect(resolve(narrow, manual)).toEqual(manual);
  expect(resolve(plansFor(times("15:00", "16:00"), from, from), manual)).toEqual({ plan: "keep" });
});
