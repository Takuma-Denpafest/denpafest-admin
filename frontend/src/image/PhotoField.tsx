import { cn } from "cn";
import { FieldError } from "@/components/ui/field";
import { useUndoToast } from "@/components/useUndoToast";
import { RemovablePhoto } from "./RemovablePhoto";
import { UploadButton } from "./UploadButton";
import { UploadFailure } from "./UploadFailure";
import { useUpload } from "./upload";

type Props = {
  organizationId: string;
  label: string;
  /** 何の写真か。「6個入りの写真」など */
  name: string;
  id: string;
  onChange: (id: string) => void;
  error?: string;
  /** 一覧の行の中では、広い幅で小さくする */
  inRow?: boolean;
};

/** 1枚だけ付けられる写真 */
export function PhotoField(props: Props) {
  const { organizationId, label, name, id, onChange, error, inRow } = props;
  const upload = useUpload(organizationId);
  const showUndo = useUndoToast();
  return (
    <div className={cn("flex w-full flex-col gap-2", inRow && "@2xl:w-28")}>
      <span data-slot="field-label" className="text-sm leading-snug font-medium">
        {label}
      </span>
      <div className="flex">
        {id ? (
          <RemovablePhoto
            id={id}
            alt={name}
            className={cn("aspect-4/3 w-60 max-w-full", inRow && "@2xl:size-16")}
            buttonClassName={cn(inRow && "@2xl:-top-2 @2xl:-right-2")}
            onRemove={() => {
              onChange("");
              showUndo("写真を外しました", () => onChange(id));
            }}
          />
        ) : (
          <UploadButton
            label="写真を追加"
            name={`${name}を追加`}
            pending={upload.isPending}
            className={cn(inRow && "@2xl:size-16 @2xl:[&_span]:sr-only")}
            onSelect={(files) => upload.mutate({ files, onUploaded: onChange })}
          />
        )}
      </div>
      <UploadFailure error={upload.error} />
      {error && <FieldError>{error}</FieldError>}
    </div>
  );
}
