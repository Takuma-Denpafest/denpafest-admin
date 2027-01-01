import type { ReactNode } from "react";

/** 一覧やまとまりを載せる白い面。横にサイドバーがあるので、表の列は画面ではなくこの面の幅で出し分ける。 */
export function Panel({ children }: { children: ReactNode }) {
  return (
    <div className="@container overflow-hidden rounded-xl border bg-card [&_td]:px-4 [&_td]:py-3 [&_th]:px-4 [&_th]:font-normal [&_th]:text-muted-foreground">
      {children}
    </div>
  );
}
