import { cn } from "cn";
import { ImagePlusIcon } from "lucide-react";
import { useRef } from "react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { ACCEPTED_TYPES } from "./upload";

type Props = {
  label: string;
  /** 文字を出さず、アイコンだけにする */
  iconOnly?: boolean;
  multiple?: boolean;
  pending: boolean;
  onSelect: (files: File[]) => void;
  className?: string;
};

export function UploadButton(props: Props) {
  const { label, iconOnly, multiple, pending, onSelect, className } = props;
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <input
        ref={input}
        type="file"
        accept={ACCEPTED_TYPES}
        multiple={multiple}
        hidden
        aria-label={label}
        onChange={({ target }) => {
          const files = [...(target.files ?? [])];
          // 同じファイルをもう一度選べるようにする。
          target.value = "";
          if (files.length > 0) onSelect(files);
        }}
      />
      <Button
        type="button"
        variant="outline"
        className={cn(className)}
        aria-label={iconOnly ? label : undefined}
        title={iconOnly ? label : undefined}
        disabled={pending}
        onClick={() => input.current?.click()}
      >
        {pending ? <Spinner /> : <ImagePlusIcon />}
        {!iconOnly && label}
      </Button>
    </>
  );
}
