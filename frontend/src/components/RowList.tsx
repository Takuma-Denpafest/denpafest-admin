import { cn } from "cn";
import { XIcon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";

/** 同じ項目を1行ずつ入力する一覧。広い幅では、項目名を最初の行だけに出す。幅は画面ではなく、この一覧の幅で見る。 */
export function RowList({ children }: { children: ReactNode }) {
  return (
    <ul className="@container flex flex-col *:border-b *:py-3 *:first:pt-0 *:last:border-b-0 *:last:pb-0 @max-2xl:*:py-5 @2xl:*:not-first:[&_[data-slot=field-label]]:sr-only">
      {children}
    </ul>
  );
}

type RowProps = {
  /** 狭い幅で、行の見出しにする */
  title: string;
  /** 並べ替えと削除のボタン */
  actions: ReactNode;
  /** 広い幅で、収まらなくても折り返さない */
  nowrap?: boolean;
  children: ReactNode;
};

/** 一覧の1行。狭い幅では、見出し、入力欄、ボタンの順に縦に並べる。広い幅では横に並べ、ボタンを右端に置く。 */
export function Row({ title, actions, nowrap, children }: RowProps) {
  return (
    <li
      className={cn(
        "group/row relative flex flex-wrap items-start gap-4 @2xl:gap-3",
        nowrap && "@2xl:flex-nowrap",
      )}
    >
      <span className="w-full text-sm font-medium text-muted-foreground @2xl:sr-only">{title}</span>
      {children}
      <div className="flex w-full items-center justify-end gap-1 @2xl:order-1 @2xl:w-auto @2xl:gap-0 @2xl:group-first/row:pt-7">
        {actions}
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
      className="@2xl:size-8 @2xl:px-0"
    >
      <XIcon />
      <span className="@2xl:hidden">削除</span>
    </Button>
  );
}
