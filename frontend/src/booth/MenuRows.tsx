import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import type { MenuRow } from "./form";

type Props = {
  rows: MenuRow[];
  onChange: (rows: MenuRow[]) => void;
  error?: ApiError;
};

export function MenuRows({ rows, onChange, error }: Props) {
  const update = (key: string, change: Partial<MenuRow>) =>
    onChange(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  const move = (row: MenuRow, to: number) =>
    onChange(rows.filter((other) => other !== row).toSpliced(to, 0, row));

  return (
    <>
      {rows.length > 0 && (
        <ul className="flex flex-col gap-4">
          {rows.map((row, index) => {
            const errorOf = (field: string) =>
              error?.field === `menu.${index}.${field}` ? error.message : undefined;
            const name = row.name || `${index + 1}件目`;
            return (
              <li
                key={row.key}
                className="flex flex-wrap items-start gap-3 border-b pb-4 last:border-b-0 last:pb-0"
              >
                <div className="min-w-40 flex-2">
                  <TextField
                    id={`menu-name-${row.key}`}
                    label="名前"
                    required
                    maxLength={100}
                    autoComplete="off"
                    value={row.name}
                    onChange={(name) => update(row.key, { name })}
                    error={errorOf("name")}
                  />
                </div>
                <div className="w-28">
                  <TextField
                    id={`menu-price-${row.key}`}
                    label="価格（円）"
                    type="number"
                    required
                    min={0}
                    max={1000000}
                    step={1}
                    className="text-right tabular-nums"
                    value={row.price}
                    onChange={(price) => update(row.key, { price })}
                    error={errorOf("price")}
                  />
                </div>
                <div className="min-w-40 flex-3">
                  <TextField
                    id={`menu-description-${row.key}`}
                    label="説明（任意）"
                    maxLength={2000}
                    autoComplete="off"
                    value={row.description}
                    onChange={(description) => update(row.key, { description })}
                    error={errorOf("description")}
                  />
                </div>
                <div className="flex self-end">
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`${name}を上へ`}
                    disabled={index === 0}
                    onClick={() => move(row, index - 1)}
                  >
                    <ArrowUpIcon />
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`${name}を下へ`}
                    disabled={index === rows.length - 1}
                    onClick={() => move(row, index + 1)}
                  >
                    <ArrowDownIcon />
                  </Button>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`${name}を削除`}
                    onClick={() => onChange(rows.filter((other) => other !== row))}
                  >
                    <XIcon />
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        onClick={() => onChange([...rows, { key: uuidv7(), name: "", price: "", description: "" }])}
      >
        メニューを追加
      </Button>
    </>
  );
}
