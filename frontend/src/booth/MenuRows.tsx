import { useState } from "react";
import { v7 as uuidv7 } from "uuid";
import type { ApiError } from "@/api/errors";
import { MoveButtons } from "@/components/MoveButtons";
import { Row, RowDelete, RowList } from "@/components/RowList";
import { TextField } from "@/components/TextField";
import { Button } from "@/components/ui/button";
import { PhotoField } from "@/image/PhotoField";
import type { MenuRow } from "./form";

type Props = {
  organizationId: string;
  rows: MenuRow[];
  /** 写真を送り終わるまでに入力が進むので、今の行を受け取って変える。 */
  onChange: (update: (rows: MenuRow[]) => MenuRow[]) => void;
  error?: ApiError;
};

export function MenuRows({ organizationId, rows, onChange, error }: Props) {
  const [added, setAdded] = useState("");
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
                added={row.key === added}
                invalid={error?.field?.startsWith(`menu.${index}.`)}
                summary={{ main: row.name, tail: row.price && `${row.price}円` }}
                moves={
                  <MoveButtons
                    name={name}
                    index={index}
                    count={rows.length}
                    onMove={(to) => move(row, to)}
                  />
                }
                remove={
                  <RowDelete
                    label={`${name}を削除`}
                    onClick={() => onChange((rows) => rows.filter(({ key }) => key !== row.key))}
                  />
                }
              >
                <PhotoField
                  inRow
                  organizationId={organizationId}
                  label="写真（任意）"
                  name={`${name}の写真`}
                  id={row.imageId}
                  onChange={(imageId) => update(row.key, { imageId })}
                  error={errorOf("image_id")}
                />
                <div className="w-full @2xl:w-auto @2xl:min-w-36 @2xl:flex-2">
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
                <div className="w-full @2xl:w-28">
                  <TextField
                    id={`menu-price-${row.key}`}
                    label="価格（円）"
                    type="number"
                    required
                    min={0}
                    max={1000000}
                    step={1}
                    className="tabular-nums @2xl:text-right"
                    value={row.price}
                    onChange={(price) => update(row.key, { price })}
                    error={errorOf("price")}
                  />
                </div>
                <div className="w-full @2xl:w-auto @2xl:min-w-36 @2xl:flex-3">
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
        onClick={() => {
          const key = uuidv7();
          setAdded(key);
          onChange((rows) => [...rows, { key, name: "", price: "", description: "", imageId: "" }]);
        }}
      >
        メニューを追加
      </Button>
    </>
  );
}
