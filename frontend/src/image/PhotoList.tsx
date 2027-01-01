import { ArrowLeftIcon, ArrowRightIcon, XIcon } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Photo } from "@/image/Photo";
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
  const [tooMany, setTooMany] = useState(false);
  const move = (id: string, to: number) =>
    onChange((ids) => ids.filter((other) => other !== id).toSpliced(to, 0, id));

  return (
    <>
      {ids.length > 0 && (
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-4">
          {ids.map((id, index) => (
            <li key={id} className="flex flex-col gap-1">
              <Photo id={id} alt={`${index + 1}枚目の写真`} className="aspect-4/3 w-full" />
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
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-sm"
                  aria-label={`${index + 1}枚目の写真を外す`}
                  onClick={() => onChange((ids) => ids.filter((other) => other !== id))}
                >
                  <XIcon />
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
      {tooMany && <FieldError>写真は{MAX_IMAGES}枚までです。</FieldError>}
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
