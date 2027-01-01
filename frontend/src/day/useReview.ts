import type { MessageInitShape } from "@bufbuild/protobuf";
import { useState } from "react";
import type {
  DaySessionsSchema,
  FestivalDayContent,
  GetFestivalDayResponse,
  GetFestivalDayResponse_Use,
} from "@/gen/denpafest/admin/v1/festival_day_pb";
import { type Choice, type Hours, isValid, type Plans, plansFor, resolve, timesOf } from "./adjust";

/** 開催日を使う出展か企画の、1つの時刻 */
export type ReviewRow = {
  key: string;
  kind: "booths" | "events";
  use: GetFestivalDayResponse_Use;
  times: { startsAt: string; endsAt: string };
  plans: Plans;
  choice: Choice;
};

type Options = {
  day: GetFestivalDayResponse;
  /** 保存されている日時 */
  saved: { version: bigint; content: FestivalDayContent };
  next: Hours & { date: string };
};

/** 開場時間を変えたときに、その日を使う出展と企画の時刻をどう直すか */
export function useReview({ day, saved, next }: Options) {
  // 保存した後まで、前の選択を残さない。
  const [state, setState] = useState({
    version: saved.version,
    choices: new Map<string, Choice>(),
  });
  const choices = state.version === saved.version ? state.choices : new Map<string, Choice>();
  const from = saved.content;
  const hoursChanged =
    isValid(next) && (next.opensAt !== from.opensAt || next.closesAt !== from.closesAt);
  const dateChanged = next.date !== "" && next.date !== from.date;

  const rowsOf = (kind: ReviewRow["kind"]): ReviewRow[] =>
    day[kind].flatMap((use) =>
      (use.sessions?.times ?? []).map((times, index) => {
        // 確認した後に変わったものは、選び直してもらう。
        const key = `${use.sessions?.id} ${use.sessions?.version} ${index}`;
        const plans = hoursChanged ? plansFor(times, from, next) : { keep: times };
        return { key, kind, use, times, plans, choice: resolve(plans, choices.get(key)) };
      }),
    );
  const rows = { booths: rowsOf("booths"), events: rowsOf("events") };

  /** 保存するときに送る、新しい時刻 */
  const sessionsOf = (kind: ReviewRow["kind"]): MessageInitShape<typeof DaySessionsSchema>[] =>
    day[kind].map(({ sessions }) => ({
      id: sessions?.id,
      version: sessions?.version,
      times: rows[kind]
        .filter(({ use }) => use.sessions?.id === sessions?.id)
        .map(({ plans, choice, times }) => {
          const { startsAt, endsAt } = timesOf(plans, choice, times);
          return { startsAt, endsAt };
        }),
    }));

  return {
    hoursChanged,
    dateChanged,
    uses: [...day.booths, ...day.events],
    rows: [...rows.booths, ...rows.events],
    sessions: () => ({ booths: sessionsOf("booths"), events: sessionsOf("events") }),
    choose(keys: string[], choice: Choice) {
      const next = new Map(choices);
      for (const key of keys) next.set(key, choice);
      setState({ version: saved.version, choices: next });
    },
  };
}

export type Review = ReturnType<typeof useReview>;
