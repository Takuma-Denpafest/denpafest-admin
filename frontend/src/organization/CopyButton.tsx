import { type RefObject, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";

type Props = { target: RefObject<HTMLElement | null>; label: string };

/**
 * 表示中の文字をコピーする。
 *
 * HTTPで公開するため navigator.clipboard は使えない。文字を選択してからコピーし、
 * 失敗しても選択が残るので手でコピーできる。
 */
export function CopyButton({ target, label }: Props) {
  const [result, setResult] = useState<"copied" | "failed">();

  useEffect(() => {
    if (!result) return;
    const timer = setTimeout(() => setResult(undefined), 3000);
    return () => clearTimeout(timer);
  }, [result]);

  function copy() {
    if (!target.current) return;
    getSelection()?.selectAllChildren(target.current);
    const copied = document.execCommand("copy");
    if (copied) getSelection()?.removeAllRanges();
    setResult(copied ? "copied" : "failed");
  }

  return (
    <div className="flex items-center gap-3">
      <Button type="button" variant="outline" onClick={copy}>
        {label}
      </Button>
      <span role="status" className="text-sm text-muted-foreground">
        {result === "copied" && "コピーしました"}
        {result === "failed" && "コピーできません。選択した文字を手でコピーしてください"}
      </span>
    </div>
  );
}
