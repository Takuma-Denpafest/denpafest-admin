import { ArrowLeftIcon, ArrowRightIcon } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { useUndoToast } from "@/components/useUndoToast";
import { RemovablePhoto } from "@/image/RemovablePhoto";
import { UploadButton } from "@/image/UploadButton";
import { UploadFailure } from "@/image/UploadFailure";
import { MAX_IMAGES, useUpload } from "@/image/upload";

type Props = {
  organizationId: string;
  ids: string[];
  /** 送り終わるまでに並びが変わることがあるので、今の並びを受け取って変える。 */
  onChange: (update: (ids: string[]) => string[]) => void;
  error?: string;
};

/** 1件に付ける写真。先頭が代表の写真になる。 */
export function PhotoList({ organizationId, ids, onChange, error }: Props) {
  const upload = useUpload(organizationId);
  const showUndo = useUndoToast();
  const [tooMany, setTooMany] = useState(false);
  const move = (id: string, to: number) =>
    onChange((ids) => ids.filter((other) => other !== id).toSpliced(to, 0, id));

  const remove = (id: string, index: number) => {
    onChange((ids) => ids.filter((other) => other !== id));
    showUndo("写真を外しました", () =>
      onChange((ids) => (ids.includes(id) ? ids : ids.toSpliced(index, 0, id))),
    );
  };

  return (
    <>
      {ids.length > 0 && (
        <ul className="grid grid-cols-2 gap-4 sm:grid-cols-[repeat(auto-fill,minmax(9rem,1fr))]">
          {ids.map((id, index) => (
            <li key={id} className="flex flex-col gap-1">
              <RemovablePhoto
                id={id}
                alt={`${index + 1}枚目の写真`}
                className="aspect-4/3 w-full"
                onRemove={() => remove(id, index)}
              />
              <div className="flex items-center">
                <span className="flex-1 text-sm">{index === 0 && "代表の写真"}</span>
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  aria-label={`${index + 1}枚目の写真を前へ`}
                  disabled={index === 0}
                  onClick={() => move(id, index - 1)}
                >
                  <ArrowLeftIcon />
                </Button>
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  aria-label={`${index + 1}枚目の写真を後ろへ`}
                  disabled={index === ids.length - 1}
                  onClick={() => move(id, index + 1)}
                >
                  <ArrowRightIcon />
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
      {(tooMany || ids.length > MAX_IMAGES) && (
        <FieldError>写真は{MAX_IMAGES}枚までです。</FieldError>
      )}
      <UploadFailure error={upload.error} />
      {error && <FieldError>{error}</FieldError>}
      {ids.length < MAX_IMAGES && (
        <div>
          <UploadButton
            label="写真を追加"
            multiple
            pending={upload.isPending}
            onSelect={(files) => {
              const fits = ids.length + files.length <= MAX_IMAGES;
              setTooMany(!fits);
              if (!fits) return;
              upload.mutate({ files, onUploaded: (id) => onChange((ids) => [...ids, id]) });
            }}
          />
        </div>
      )}
    </>
  );
}
