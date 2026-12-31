import { XIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Photo } from "@/image/Photo";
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
  return (
    <div className="flex max-w-40 flex-col gap-2">
      <span className="text-sm font-medium">写真（任意）</span>
      <div className="flex items-start">
        {id ? (
          <>
            <Photo id={id} alt={`${name}の写真`} className="size-16" />
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              aria-label={`${name}の写真を外す`}
              onClick={() => onChange("")}
            >
              <XIcon />
            </Button>
          </>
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
