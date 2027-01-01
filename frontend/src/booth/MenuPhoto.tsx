import { FieldError } from "@/components/ui/field";
import { useUndoToast } from "@/components/useUndoToast";
import { RemovablePhoto } from "@/image/RemovablePhoto";
import { UploadButton } from "@/image/UploadButton";
import { UploadFailure } from "@/image/UploadFailure";
import { useUpload } from "@/image/upload";

type Props = {
  organizationId: string;
  /** メニューの名前 */
  name: string;
  id: string;
  onChange: (id: string) => void;
  error?: string;
};

/** メニューの写真。1品に1枚だけ付けられる。 */
export function MenuPhoto({ organizationId, name, id, onChange, error }: Props) {
  const upload = useUpload(organizationId);
  const showUndo = useUndoToast();
  return (
    <div className="flex w-28 flex-col gap-2">
      <span data-slot="field-label" className="text-sm leading-snug font-medium">
        写真（任意）
      </span>
      <div className="flex">
        {id ? (
          <RemovablePhoto
            id={id}
            alt={`${name}の写真`}
            className="size-16"
            buttonClassName="-top-2 -right-2"
            onRemove={() => {
              onChange("");
              showUndo("写真を外しました", () => onChange(id));
            }}
          />
        ) : (
          <UploadButton
            label={`${name}の写真を追加`}
            iconOnly
            pending={upload.isPending}
            className="size-16"
            onSelect={(files) => upload.mutate({ files, onUploaded: onChange })}
          />
        )}
      </div>
      <UploadFailure error={upload.error} />
      {error && <FieldError>{error}</FieldError>}
    </div>
  );
}
