import { cn } from "cn";
import { XIcon } from "lucide-react";
import { Photo } from "./Photo";

type Props = {
  id: string;
  alt: string;
  className?: string;
  /** バツの位置。既定は写真の右上の内側 */
  buttonClassName?: string;
  onRemove: () => void;
};

/** 右上のバツで外せる写真。確認は挟まないので、使う側で `useUndoToast` を出す。 */
export function RemovablePhoto(props: Props) {
  const { id, alt, className, buttonClassName, onRemove } = props;
  return (
    <div className="relative">
      <Photo id={id} alt={alt} className={cn("block", className)} />
      <button
        type="button"
        aria-label={`${alt}を外す`}
        onClick={onRemove}
        className={cn(
          // 見た目より広い範囲（44px）で、指でも押せるようにする。
          "absolute top-1.5 right-1.5 flex size-7 items-center justify-center rounded-full bg-black/60 text-white outline-none after:absolute after:-inset-2 hover:bg-black/80 focus-visible:ring-3 focus-visible:ring-ring",
          buttonClassName,
        )}
      >
        <XIcon className="size-4" />
      </button>
    </div>
  );
}
