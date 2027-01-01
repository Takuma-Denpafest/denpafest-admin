import type { ReactNode } from "react";

type Props = {
  /** タブの名前などで分かるなら付けない */
  title?: string;
  children: ReactNode;
};

/** 入力のまとまり */
export function FormSection({ title, children }: Props) {
  return (
    <section className="flex flex-col gap-4 rounded-xl border bg-card p-5">
      {title && <h2 className="text-lg font-semibold">{title}</h2>}
      {children}
    </section>
  );
}
