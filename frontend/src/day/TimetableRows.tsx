import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { ColorChip } from "@/components/ColorChip";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { sorted, type TimetableRow } from "./form";

type Props = {
  rows: TimetableRow[];
  onChange: (rows: TimetableRow[]) => void;
  error?: ApiError;
};

/** 1日の流れ。保存すると早い順に並ぶ */
export function TimetableRows({ rows, onChange, error }: Props) {
  const [added, setAdded] = useState("");
  const update = (key: string, change: Partial<TimetableRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  // サーバーの誤りは、早い順に並べたときの番号で返る。
  const [, index, field] = error?.field?.match(/^timetable\.(\d+)\.(\w+)$/) ?? [];
  const failedKey = index && sorted(rows)[Number(index)]?.key;

  return (
    <>
      {rows.length > 0 && (
        <RowList>
          {rows.map((row, index) => {
            const errorOf = (name: string) =>
              row.key === failedKey && field === name ? error?.message : undefined;
            return (
              <Row
                key={row.key}
                title={`${index + 1}件目`}
                added={row.key === added}
                invalid={row.key === failedKey}
                summary={{
                  lead: (
                    <span className="flex items-center gap-2">
                      <ColorChip color={row.color} />
                      {row.startsAt}
                    </span>
                  ),
                  main: row.label,
                }}
                remove={
                  <RowDelete
                    label={`タイムテーブルの${index + 1}件目を削除`}
                    onClick={() => onChange(rows.filter((other) => other !== row))}
                  />
                }
              >
                <div className="w-full @2xl:w-32">
                  <TextField
                    id={`time-${row.key}`}
                    label="時刻"
                    type="time"
                    required
                    value={row.startsAt}
                    onChange={(startsAt) => update(row.key, { startsAt })}
                    error={errorOf("starts_at")}
                  />
                </div>
                <div className="w-full min-w-0 @2xl:w-auto @2xl:flex-1">
                  <TextField
                    id={`label-${row.key}`}
                    label="内容"
                    required
                    maxLength={100}
                    autoComplete="off"
                    value={row.label}
                    onChange={(label) => update(row.key, { label })}
                    error={errorOf("label")}
                  />
                </div>
                <div className="w-full @2xl:w-14">
                  <TextField
                    id={`color-${row.key}`}
                    label="色"
                    type="color"
                    className="p-1"
                    value={row.color}
                    onChange={(color) => update(row.key, { color })}
                    error={errorOf("color")}
                  />
                </div>
              </Row>
            );
          })}
        </RowList>
      )}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        onClick={() => {
          const key = uuidv7();
          setAdded(key);
          onChange([
            ...rows,
            // 続けて入れるときは、同じ色のことが多い。
            { key, startsAt: "", label: "", color: rows.at(-1)?.color ?? "#ffffff" },
          ]);
        }}
      >
        タイムテーブルに追加
      </Button>
    </>
  );
}
