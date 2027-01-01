import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { Row, RowList } from "@/components/RowList";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import type { MenuRow } from "./form";
import { MenuPhoto } from "./MenuPhoto";

type Props = {
  organizationId: string;
  rows: MenuRow[];
  /** 写真を送り終わるまでに入力が進むので、今の行を受け取って変える。 */
  onChange: (update: (rows: MenuRow[]) => MenuRow[]) => void;
  error?: ApiError;
};

export function MenuRows({ organizationId, rows, onChange, error }: Props) {
  const update = (key: string, change: Partial<MenuRow>) =>
    onChange((rows) => rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
  const move = (row: MenuRow, to: number) =>
    onChange((rows) => rows.filter(({ key }) => key !== row.key).toSpliced(to, 0, row));

  return (
    <>
      {rows.length > 0 && (
        <RowList>
          {rows.map((row, index) => {
            const errorOf = (field: string) =>
              error?.field === `menu.${index}.${field}` ? error.message : undefined;
            const name = row.name || `${index + 1}件目`;
            return (
              <Row
                key={row.key}
                title={`${index + 1}品目`}
                actions={
                  <>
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
                      onClick={() => onChange((rows) => rows.filter(({ key }) => key !== row.key))}
                    >
                      <XIcon />
                    </Button>
                  </>
                }
              >
                <MenuPhoto
                  organizationId={organizationId}
                  name={name}
                  id={row.imageId}
                  onChange={(imageId) => update(row.key, { imageId })}
                  error={errorOf("image_id")}
                />
                {/* 狭い幅では、写真と価格の欄（w-28）の右に並べる。 */}
                <div className="w-[calc(100%-7.75rem)] @2xl:w-auto @2xl:min-w-36 @2xl:flex-2">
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
                <div className="w-[calc(100%-7.75rem)] @2xl:w-auto @2xl:min-w-36 @2xl:flex-3">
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
              </Row>
            );
          })}
        </RowList>
      )}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        onClick={() =>
          onChange((rows) => [
            ...rows,
            { key: uuidv7(), name: "", price: "", description: "", imageId: "" },
          ])
        }
      >
        メニューを追加
      </Button>
    </>
  );
}
