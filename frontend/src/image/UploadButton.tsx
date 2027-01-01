import { cn } from "cn";
import { ImagePlusIcon } from "lucide-react";
import { useRef } from "react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { ACCEPTED_TYPES } from "./upload";

type Props = {
  label: string;
  /** 何の写真かを含む名前。同じボタンが並ぶときに付ける */
  name?: string;
  multiple?: boolean;
  pending: boolean;
  onSelect: (files: File[]) => void;
  className?: string;
};

export function UploadButton(props: Props) {
  const { label, name = label, multiple, pending, onSelect, className } = props;
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <input
        ref={input}
        type="file"
        accept={ACCEPTED_TYPES}
        multiple={multiple}
        hidden
        aria-label={name}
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
        aria-label={name}
        title={name === label ? undefined : name}
        disabled={pending}
        onClick={() => input.current?.click()}
      >
        {pending ? <Spinner /> : <ImagePlusIcon />}
        <span>{label}</span>
      </Button>
    </>
  );
}
