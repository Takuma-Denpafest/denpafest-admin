import { cn } from "cn";
import { ChevronRightIcon, XIcon } from "lucide-react";
import { type ReactNode, useId, useState } from "react";
import { flushSync } from "react-dom";
import { Button } from "@/components/ui/button";

/** 同じ項目を1行ずつ入力する一覧。広い幅では、項目名を最初の行だけに出す。幅は画面ではなく、この一覧の幅で見る。 */
export function RowList({ children }: { children: ReactNode }) {
  return (
    <ul className="@container flex flex-col *:border-b *:py-1 *:last:border-b-0 @2xl:*:py-3 @2xl:*:first:pt-0 @2xl:*:last:pb-0 @2xl:*:not-first:[&_[data-slot=field-label]]:sr-only">
      {children}
    </ul>
  );
}

type RowProps = {
  /** 何件目か。要約に出すものが、まだないときに使う */
  title: string;
  /** 狭い幅で、たたんだときに見せる要約。中身が1項目だけの行では渡さず、たたまない。 */
  summary?: { lead?: ReactNode; main: ReactNode; tail?: ReactNode };
  /** 追加したばかりなら、開いて始める */
  added?: boolean;
  /** 直すところがあれば、たたませない */
  invalid?: boolean;
  /** 並べ替えのボタン。たたんでも使える */
  moves?: ReactNode;
  /** 削除のボタン */
  remove: ReactNode;
  /** 広い幅で、収まらなくても折り返さない */
  nowrap?: boolean;
  children: ReactNode;
};

/** 一覧の1行。狭い幅では1行の要約にたたみ、押すと入力欄を縦に並べて開く。広い幅では横に並べ、ボタンを右端に置く。 */
export function Row(props: RowProps) {
  const { title, summary, added = false, invalid, moves, remove, nowrap, children } = props;
  const [open, setOpen] = useState(added);
  // 直した後も、入力の途中で閉じないように、開いたことを覚えておく。
  if (invalid && !open) setOpen(true);
  const fieldsId = useId();

  if (!summary) {
    return (
      <li
        data-compact
        className="group/row flex items-center gap-1 @2xl:items-start @2xl:gap-3 [&_[data-slot=field-label]]:sr-only"
      >
        {children}
        {moves}
        {remove}
      </li>
    );
  }
  return (
    <li
      className={cn(
        "group/row relative @2xl:flex @2xl:flex-wrap @2xl:items-start @2xl:gap-3",
        nowrap && "@2xl:flex-nowrap",
      )}
      // たたんだ中に足りない入力があると、保存を押しても何も起きないように見えるので、開いて見せる。
      onInvalidCapture={() => flushSync(() => setOpen(true))}
    >
      <div className="flex items-center @2xl:hidden">
        <button
          type="button"
          aria-expanded={open}
          aria-controls={fieldsId}
          onClick={() => setOpen(!open)}
          className="flex min-h-11 min-w-0 flex-1 items-center gap-2 rounded-md text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
        >
          <ChevronRightIcon
            className={cn("size-4 shrink-0 text-muted-foreground", open && "rotate-90")}
          />
          {summary.lead && <span className="shrink-0 tabular-nums">{summary.lead}</span>}
          <span className="min-w-0 flex-1 truncate font-medium">
            {summary.main || (
              <span className="font-normal text-muted-foreground">{title}（未入力）</span>
            )}
          </span>
          {summary.tail && (
            <span className="shrink-0 text-muted-foreground tabular-nums">{summary.tail}</span>
          )}
        </button>
        {moves}
      </div>
      <div
        id={fieldsId}
        className={cn(
          "flex flex-wrap items-start gap-4 pt-2 pb-3 @2xl:contents",
          !open && "@max-2xl:hidden",
        )}
      >
        {children}
        <div className="flex w-full items-center justify-end @2xl:order-1 @2xl:w-auto @2xl:group-first/row:pt-7">
          {moves && <div className="flex @max-2xl:hidden">{moves}</div>}
          {remove}
        </div>
      </div>
    </li>
  );
}

/** 行を削除するボタン。広い幅ではアイコンだけにする。 */
export function RowDelete({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button
      type="button"
      variant="ghost"
      aria-label={label}
      onClick={onClick}
      className="group-data-compact/row:size-10 group-data-compact/row:px-0 @2xl:size-8 @2xl:px-0 @2xl:group-data-compact/row:size-8"
    >
      <XIcon />
      <span className="group-data-compact/row:sr-only @2xl:hidden">削除</span>
    </Button>
  );
}
