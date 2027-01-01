import { cn } from "cn";
import { useState } from "react";
import { useImageUrl } from "./upload";

/** 写真の全体が見えるように、切り抜かずに枠へ収める。 */
export function Photo({ id, alt, className }: { id: string; alt: string; className?: string }) {
  const url = useImageUrl()(id);
  const [failure, setFailure] = useState<{ url: string; text: string }>();
  const frame = cn("rounded-md border bg-muted object-contain", className);

  if (failure?.url === url) {
    return (
      <span
        role="img"
        aria-label={`${alt}（${failure.text}）`}
        className={cn(
          frame,
          "flex items-center justify-center text-center text-[10px] leading-tight text-muted-foreground",
        )}
      >
        {failure.text}
      </span>
    );
  }
  return (
    <img
      src={url}
      alt={alt}
      loading="lazy"
      className={frame}
      onError={async () => {
        // 変更履歴には、ストレージから消した写真も出てくる。
        const response = await fetch(url, { method: "HEAD" }).catch(() => undefined);
        const text = response?.status === 404 ? "削除された写真" : "表示できない写真";
        setFailure({ url, text });
      }}
    />
  );
}
