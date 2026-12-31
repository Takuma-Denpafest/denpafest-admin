import type { ReactNode } from "react";

export function PageTitle({ children }: { children: ReactNode }) {
  return <h1 className="font-serif text-3xl font-medium wrap-anywhere">{children}</h1>;
}
