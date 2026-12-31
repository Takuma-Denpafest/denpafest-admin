import { ArrowDownIcon, ArrowUpIcon, GripVerticalIcon } from "lucide-react";
import { useState } from "react";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";

type Item = { id: string; name: string; note?: string };

type Props = {
  items: Item[];
  pending: boolean;
  error: unknown;
  onSave: (ids: string[]) => void;
  onCancel: () => void;
};

/** 表示順の変更。つかんで動かすか、矢印のボタンで1つずつ動かす。 */
export function Reorder({ items, pending, error, onSave, onCancel }: Props) {
  const [order, setOrder] = useState(items);
  const [dragging, setDragging] = useState<string>();

  function move(id: string, to: number) {
    const item = order.find((item) => item.id === id);
    if (!item || to < 0 || to >= order.length) return;
    setOrder(order.filter((other) => other !== item).toSpliced(to, 0, item));
  }

  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <Button disabled={pending} onClick={() => onSave(order.map(({ id }) => id))}>
          この順番で保存
        </Button>
        <Button variant="outline" disabled={pending} onClick={onCancel}>
          やめる
        </Button>
      </div>
      {error !== null && <ErrorAlert error={error} />}
      <ol className="overflow-hidden rounded-xl border bg-card">
        {order.map(({ id, name, note }, index) => (
          <li
            key={id}
            draggable
            onDragStart={(event) => {
              event.dataTransfer.effectAllowed = "move";
              setDragging(id);
            }}
            onDragOver={(event) => {
              if (!dragging) return;
              event.preventDefault();
              if (dragging !== id) move(dragging, index);
            }}
            onDragEnd={() => setDragging(undefined)}
            className="flex cursor-grab items-center gap-3 border-b px-4 py-2 last:border-b-0 data-dragging:bg-muted"
            data-dragging={dragging === id || undefined}
          >
            <GripVerticalIcon className="size-4 shrink-0 text-muted-foreground" />
            <span className="min-w-0 flex-1 truncate" title={name}>
              {name}
            </span>
            <span className="truncate text-sm text-muted-foreground max-sm:hidden">{note}</span>
            <Button
              variant="ghost"
              size="icon"
              aria-label={`${name}を上へ`}
              disabled={index === 0}
              onClick={() => move(id, index - 1)}
            >
              <ArrowUpIcon />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label={`${name}を下へ`}
              disabled={index === order.length - 1}
              onClick={() => move(id, index + 1)}
            >
              <ArrowDownIcon />
            </Button>
          </li>
        ))}
      </ol>
    </>
  );
}
