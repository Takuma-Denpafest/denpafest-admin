import type { ReactNode } from "react";

/** 同じ項目を1行ずつ入力する一覧。広い幅では、項目名を最初の行だけに出す。幅は画面ではなく、この一覧の幅で見る。 */
export function RowList({ children }: { children: ReactNode }) {
  return (
    <ul className="@container flex flex-col *:border-b *:py-3 *:first:pt-0 *:last:border-b-0 *:last:pb-0 @2xl:*:not-first:[&_[data-slot=field-label]]:sr-only">
      {children}
    </ul>
  );
}

type RowProps = {
  /** 狭い幅で、行の見出しにする */
  title: string;
  /** 削除や並べ替えのボタン */
  actions: ReactNode;
  children: ReactNode;
};

/** 一覧の1行。ボタンは、狭い幅では見出しの右に、広い幅では行の右端にまとめる。 */
export function Row({ title, actions, children }: RowProps) {
  return (
    <li className="group/row relative flex flex-wrap items-start gap-3">
      <div className="flex w-full items-center @2xl:order-1 @2xl:w-auto @2xl:group-first/row:pt-7">
        <span className="mr-auto text-sm font-medium text-muted-foreground @2xl:sr-only">
          {title}
        </span>
        {actions}
      </div>
      {children}
    </li>
  );
}
