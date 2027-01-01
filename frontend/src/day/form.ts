import { create } from "@bufbuild/protobuf";
import { v7 as uuidv7 } from "uuid";
import {
  type FestivalDayContent,
  FestivalDayContentSchema,
} from "@/gen/denpafest/admin/v1/festival_day_pb";

export type TimetableRow = { key: string; startsAt: string; label: string; color: string };

export type DayForm = {
  date: string;
  opensAt: string;
  closesAt: string;
  timetable: TimetableRow[];
};

export function toForm({ date, opensAt, closesAt, timetable }: FestivalDayContent): DayForm {
  return {
    date,
    opensAt,
    closesAt,
    timetable: timetable.map(({ startsAt, label, color }) => ({
      key: uuidv7(),
      startsAt,
      label,
      color,
    })),
  };
}

export function toContent({ timetable, ...day }: DayForm): FestivalDayContent {
  return create(FestivalDayContentSchema, {
    ...day,
    timetable: sorted(timetable).map(({ key: _, ...item }) => item),
  });
}

/** サーバーと同じ順に並べる。入力の途中の並びは変えない。 */
export function sorted(rows: TimetableRow[]) {
  return rows.toSorted((a, b) => (a.startsAt < b.startsAt ? -1 : a.startsAt > b.startsAt ? 1 : 0));
}
