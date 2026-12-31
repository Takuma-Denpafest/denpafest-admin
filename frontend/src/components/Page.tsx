import type { ReactNode } from "react";

export function Page({ children }: { children: ReactNode }) {
  return (
    <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8 print:max-w-none print:p-0">
      {children}
    </main>
  );
}
