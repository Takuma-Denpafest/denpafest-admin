import { cn } from "cn";
import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { MoveButtons } from "@/components/MoveButtons";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { DurationField } from "./DurationField";
import { addSeconds, schedule, toSeconds } from "./duration";
import type { EntryRow, KaraokeForm } from "./form";

type Props = {
  form: KaraokeForm;
  onChange: (rows: EntryRow[]) => void;
  error?: ApiError;
};

/** 曲と休憩の進行。時刻は、大会の開始から順に足して出す。 */
export function EntryRows({ form, onChange, error }: Props) {
  const { entries: rows, startsAt, endsAt, changeover } = form;
  const [added, setAdded] = useState("");
  const update = (key: string, change: Partial<EntryRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  const add = (isBreak: boolean) => {
    const key = uuidv7();
    setAdded(key);
    onChange([...rows, { key, isBreak, duration: "", title: "", artist: "", singers: "" }]);
  };
  const times = schedule(
    rows.map(({ duration, isBreak }) => ({ seconds: toSeconds(duration), isBreak })),
    toSeconds(changeover),
  );
  const end = startsAt && addSeconds(startsAt, times.at(-1)?.end ?? 0);
  const late = !!endsAt && end > `${endsAt}:00`;

  return (
    <>
      {rows.length > 0 && (
        <RowList>
          {rows.map((row, index) => {
            const errorOf = (field: string) =>
              error?.field === `entries.${index}.${field}` ? error.message : undefined;
            const start = startsAt && addSeconds(startsAt, times[index]?.start ?? 0);
            const name = `進行の${index + 1}件目`;
            const line = { maxLength: 100, autoComplete: "off", disabled: row.isBreak };
            return (
              <Row
                key={row.key}
                title={`${index + 1}件目`}
                added={row.key === added}
                invalid={error?.field?.startsWith(`entries.${index}.`)}
                summary={{
                  lead: start.slice(0, 5),
                  main: row.isBreak ? "休憩" : row.title,
                  tail: row.duration,
                }}
                moves={
                  <MoveButtons
                    name={name}
                    index={index}
                    count={rows.length}
                    onMove={(to) =>
                      onChange(rows.filter((other) => other !== row).toSpliced(to, 0, row))
                    }
                  />
                }
                remove={
                  <RowDelete
                    label={`${name}を削除`}
                    onClick={() => onChange(rows.filter((other) => other !== row))}
                  />
                }
              >
                <div className="w-full @2xl:w-22">
                  <TextField
                    id={`start-${row.key}`}
                    label="開始"
                    disabled
                    className="tabular-nums"
                    value={start}
                  />
                </div>
                <div className="w-full min-w-0 @2xl:w-auto @2xl:flex-1">
                  <TextField
                    {...line}
                    id={`title-${row.key}`}
                    label="曲名"
                    required
                    value={row.isBreak ? "休憩" : row.title}
                    onChange={(title) => update(row.key, { title })}
                    error={errorOf("title")}
                  />
                </div>
                {/* 休憩でも、広い幅では列をそろえるために欄を残す。 */}
                <div
                  className="w-full min-w-0 data-break:@max-2xl:hidden @2xl:w-auto @2xl:flex-1"
                  data-break={row.isBreak || undefined}
                >
                  <TextField
                    {...line}
                    id={`artist-${row.key}`}
                    label="アーティスト"
                    required
                    value={row.artist}
                    onChange={(artist) => update(row.key, { artist })}
                    error={errorOf("artist")}
                  />
                </div>
                <div
                  className="w-full min-w-0 data-break:@max-2xl:hidden @2xl:w-auto @2xl:flex-1"
                  data-break={row.isBreak || undefined}
                >
                  <TextField
                    {...line}
                    maxLength={2000}
                    id={`singers-${row.key}`}
                    label="歌う人"
                    required
                    placeholder={row.isBreak ? undefined : "山田、佐藤"}
                    value={row.singers}
                    onChange={(singers) => update(row.key, { singers })}
                    error={errorOf("singers")}
                  />
                </div>
                <div className="w-full @2xl:w-24">
                  <DurationField
                    id={`duration-${row.key}`}
                    label="長さ"
                    required
                    value={row.duration}
                    onChange={(duration) => update(row.key, { duration })}
                    error={errorOf("duration_seconds")}
                  />
                </div>
              </Row>
            );
          })}
        </RowList>
      )}
      {rows.length > 0 && end && (
        <p className={cn("tabular-nums", late && "text-warning")}>
          {end}に終わります。{late && `カラオケの終了時刻（${endsAt}）を過ぎています。`}
        </p>
      )}
      <div className="flex flex-wrap gap-3">
        <Button type="button" variant="outline" onClick={() => add(false)}>
          曲を追加
        </Button>
        <Button type="button" variant="outline" onClick={() => add(true)}>
          休憩を追加
        </Button>
      </div>
    </>
  );
}
