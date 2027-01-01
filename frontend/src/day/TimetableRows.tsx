import { XIcon } from "lucide-react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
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
  const update = (key: string, change: Partial<TimetableRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  // サーバーの誤りは、早い順に並べたときの番号で返る。
  const [, index, field] = error?.field?.match(/^timetable\.(\d+)\.(\w+)$/) ?? [];
  const failedKey = index && sorted(rows)[Number(index)]?.key;

  return (
    <>
      {rows.map((row, index) => {
        const errorOf = (name: string) =>
          row.key === failedKey && field === name ? error?.message : undefined;
        return (
          <div key={row.key} className="flex flex-wrap items-end gap-3">
            <div className="w-32">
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
            <div className="min-w-0 flex-1 basis-48 max-sm:order-last max-sm:basis-full">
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
            <div className="w-14">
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
            <Button
              type="button"
              variant="ghost"
              size="icon"
              aria-label={`タイムテーブルの${index + 1}件目を削除`}
              onClick={() => onChange(rows.filter((other) => other !== row))}
            >
              <XIcon />
            </Button>
          </div>
        );
      })}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        onClick={() =>
          onChange([
            ...rows,
            // 続けて入れるときは、同じ色のことが多い。
            { key: uuidv7(), startsAt: "", label: "", color: rows.at(-1)?.color ?? "#ffffff" },
          ])
        }
      >
        タイムテーブルに追加
      </Button>
    </>
  );
}
