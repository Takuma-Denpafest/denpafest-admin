import { cn } from "cn";
import { useImageUrl } from "./upload";

/** 写真の全体が見えるように、切り抜かずに枠へ収める。 */
export function Photo({ id, alt, className }: { id: string; alt: string; className?: string }) {
  const url = useImageUrl();
  return (
    <img
      src={url(id)}
      alt={alt}
      loading="lazy"
      className={cn("rounded-md border bg-muted object-contain", className)}
    />
  );
}
