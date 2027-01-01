import { useEffect, useRef } from "react";
import { useToast } from "@/components/ui/toast";

/** 「元に戻す」の付いたお知らせを数秒だけ出す。使った部品がなくなると、戻す先もないので消す。 */
export function useUndoToast() {
  const { add, close } = useToast();
  const shown = useRef<string>(undefined);
  useEffect(
    () => () => {
      if (shown.current) close(shown.current);
    },
    [close],
  );
  return (title: string, undo: () => void) => {
    const id = add({
      title,
      timeout: 6000,
      actionProps: {
        children: "元に戻す",
        onClick: () => {
          undo();
          close(id);
        },
      },
    });
    shown.current = id;
  };
}
