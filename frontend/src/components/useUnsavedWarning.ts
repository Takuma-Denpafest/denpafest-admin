import { useBlocker } from "@tanstack/react-router";

/** 保存していない入力があるときだけ、画面を離れる前に確かめる。 */
export function useUnsavedWarning(dirty: boolean) {
  useBlocker({
    // 同じ画面の中でタブなどを切り替えても、入力は消えない。
    shouldBlockFn: ({ current, next }) =>
      dirty &&
      current.pathname !== next.pathname &&
      !confirm("入力した内容は保存されていません。移動しますか？"),
    enableBeforeUnload: dirty,
  });
}
