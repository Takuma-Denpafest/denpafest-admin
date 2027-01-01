import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { type EntryRow, overlapping, sorted } from "./form";

type Props = {
  rows: EntryRow[];
  /** 大会の開始。最初の行の開始に使う */
  startsAt: string;
  onChange: (rows: EntryRow[]) => void;
  error?: ApiError;
};

/** 曲と休憩の進行。保存すると早い順に並ぶ */
export function EntryRows({ rows, startsAt, onChange, error }: Props) {
  const update = (key: string, change: Partial<EntryRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  const add = (isBreak: boolean) =>
    onChange([
      ...rows,
      {
        key: uuidv7(),
        startsAt: rows.at(-1)?.endsAt || startsAt,
        endsAt: "",
        isBreak,
        title: "",
        artist: "",
        singers: "",
      },
    ]);
  // サーバーの誤りは、早い順に並べたときの番号で返る。
  const [, index, field] = error?.field?.match(/^entries\.(\d+)\.(\w+)$/) ?? [];
  const failedKey = index && sorted(rows)[Number(index)]?.key;
  const overlaps = overlapping(rows);

  return (
    <>
      {rows.length > 0 && (
        <RowList>
          {rows.map((row, index) => {
            const errorOf = (name: string) =>
              row.key === failedKey && field === name ? error?.message : undefined;
            const line = { maxLength: 100, autoComplete: "off", disabled: row.isBreak };
            return (
              <Row
                key={row.key}
                title={`${index + 1}件目`}
                actions={
                  <RowDelete
                    label={`進行の${index + 1}件目を削除`}
                    onClick={() => onChange(rows.filter((other) => other !== row))}
                  />
                }
              >
                <div className="min-w-0 flex-1 @2xl:w-28 @2xl:flex-none">
                  <TextField
                    id={`start-${row.key}`}
                    label="開始"
                    type="time"
                    required
                    value={row.startsAt}
                    onChange={(startsAt) => update(row.key, { startsAt })}
                    error={errorOf("starts_at")}
                  />
                </div>
                <div className="min-w-0 flex-1 @2xl:w-28 @2xl:flex-none">
                  <TextField
                    id={`end-${row.key}`}
                    label="終了"
                    type="time"
                    required
                    value={row.endsAt}
                    onChange={(endsAt) => update(row.key, { endsAt })}
                    error={errorOf("ends_at")}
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
                {overlaps.has(row.key) && (
                  <p className="w-full text-sm text-warning @2xl:order-2">
                    ほかの項目と時刻が重なっています。
                  </p>
                )}
              </Row>
            );
          })}
        </RowList>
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
