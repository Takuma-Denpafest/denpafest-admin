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
    <div className="flex w-full flex-col gap-2 @2xl:w-28">
      <span data-slot="field-label" className="text-sm leading-snug font-medium">
        写真（任意）
      </span>
      <div className="flex">
        {id ? (
          <RemovablePhoto
            id={id}
            alt={`${name}の写真`}
            className="aspect-4/3 w-60 max-w-full @2xl:size-16"
            buttonClassName="@2xl:-top-2 @2xl:-right-2"
            onRemove={() => {
              onChange("");
              showUndo("写真を外しました", () => onChange(id));
            }}
          />
        ) : (
          <UploadButton
            label="写真を追加"
            name={`${name}の写真を追加`}
            pending={upload.isPending}
            className="@2xl:size-16 @2xl:[&_span]:sr-only"
            onSelect={(files) => upload.mutate({ files, onUploaded: onChange })}
          />
        )}
      </div>
      <UploadFailure error={upload.error} />
      {error && <FieldError>{error}</FieldError>}
    </div>
  );
}
