import { useQuery } from "@connectrpc/connect-query";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { FestivalDayService } from "@/gen/denpafest/admin/v1/festival_day_pb";
import { formatDay } from "./dates";
import type { SessionRow } from "./sessions";

type Props = {
  /** 「営業時間」か「日程」 */
  label: string;
  rows: SessionRow[];
  onChange: (rows: SessionRow[]) => void;
  error?: ApiError;
};

/** 開催日ごとの時刻。1日を複数に分けてもよい */
export function SessionRows({ label, rows, onChange, error }: Props) {
  const [added, setAdded] = useState("");
  const list = useQuery(FestivalDayService.method.listFestivalDays);
  const days = (list.data?.items ?? []).flatMap(({ id, content }) =>
    content ? [{ id, ...content }] : [],
  );
  const update = (key: string, change: Partial<SessionRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));

  function add() {
    // まだ入力していない日を、開場時間のまま入れる。
    const day = days.find(({ id }) => !rows.some((row) => row.festivalDayId === id)) ?? days[0];
    if (!day) return;
    const key = uuidv7();
    setAdded(key);
    onChange([
      ...rows,
      { key, festivalDayId: day.id, startsAt: day.opensAt, endsAt: day.closesAt },
    ]);
  }

  return (
    <>
      {rows.length > 0 && (
        <RowList>
          {rows.map((row, index) => {
            const day = days.find(({ id }) => id === row.festivalDayId);
            const outside =
              day &&
              row.startsAt &&
              row.endsAt &&
              (row.startsAt < day.opensAt || row.endsAt > day.closesAt);
            const failed = error?.field?.startsWith(`sessions.${index}.`) ? error : undefined;
            return (
              <Row
                key={row.key}
                title={`${index + 1}件目`}
                added={row.key === added}
                invalid={!!outside || !!failed}
                summary={{
                  main: day && formatDay(day.date),
                  tail: row.startsAt && row.endsAt && `${row.startsAt}〜${row.endsAt}`,
                }}
                remove={
                  <RowDelete
                    label={`${index + 1}件目の${label}を削除`}
                    onClick={() => onChange(rows.filter((other) => other !== row))}
                  />
                }
              >
                <div className="w-full @2xl:w-40">
                  <SelectField
                    id={`day-${row.key}`}
                    label="開催日"
                    value={row.festivalDayId}
                    onChange={(festivalDayId) => update(row.key, { festivalDayId })}
                    options={days.map(({ id, date }) => ({ value: id, label: formatDay(date) }))}
                  />
                </div>
                <div className="min-w-0 flex-1 @2xl:w-32 @2xl:flex-none">
                  <TextField
                    id={`start-${row.key}`}
                    label="開始"
                    type="time"
                    required
                    min={day?.opensAt}
                    max={day?.closesAt}
                    aria-invalid={!!outside && row.startsAt < day.opensAt}
                    value={row.startsAt}
                    onChange={(startsAt) => update(row.key, { startsAt })}
                  />
                </div>
                <div className="min-w-0 flex-1 @2xl:w-32 @2xl:flex-none">
                  <TextField
                    id={`end-${row.key}`}
                    label="終了"
                    type="time"
                    required
                    min={day?.opensAt}
                    max={day?.closesAt}
                    aria-invalid={outside ? row.endsAt > day.closesAt : !!failed}
                    value={row.endsAt}
                    onChange={(endsAt) => update(row.key, { endsAt })}
                  />
                </div>
                {outside ? (
                  <FieldError className="w-full @2xl:order-2">
                    開場時間（{day.opensAt}〜{day.closesAt}）の中にしてください。
                  </FieldError>
                ) : (
                  failed && (
                    <FieldError className="w-full @2xl:order-2">{failed.message}</FieldError>
                  )
                )}
              </Row>
            );
          })}
        </RowList>
      )}
      {error?.field === "sessions" && (
        <FieldError>公開するには、{label}を1つ以上入れてください。</FieldError>
      )}
      {list.data && days.length === 0 ? (
        <p className="text-muted-foreground">
          開催日がまだ決まっていないため、{label}は入力できません。
        </p>
      ) : (
        <Button type="button" variant="outline" className="self-start" onClick={add}>
          {label}を追加
        </Button>
      )}
    </>
  );
}
