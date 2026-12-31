import type { ReactNode } from "react";
import { PageTitle } from "@/components/PageTitle";

/** 画面の名前と、画面全体に対する操作 */
export function PageHeader({ title, children }: { title: ReactNode; children?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <div className="mr-auto min-w-0">
        <PageTitle>{title}</PageTitle>
      </div>
      {children}
    </div>
  );
}
