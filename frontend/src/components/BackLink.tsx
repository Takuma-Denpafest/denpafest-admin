import { createLink } from "@tanstack/react-router";
import type { ComponentProps } from "react";

/** 一覧などの、1つ上の画面へ戻るリンク */
export const BackLink = createLink((props: ComponentProps<"a">) => (
  <a {...props} className="self-start text-sm underline underline-offset-4" />
));
