import { describeError } from "@/api/errors";
import { FieldError } from "@/components/ui/field";
import type { UploadError } from "./upload";

export function UploadFailure({ error }: { error: UploadError | null }) {
  // ログインが切れたときは、ログインし直す画面が出る。
  if (!error || describeError(error).notLoggedIn) return null;
  return (
    <FieldError className="wrap-anywhere">
      <ul className="flex flex-col gap-1">
        {error.failures.map(({ name, error }, index) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: 同じ名前のことがあり、並びは変わらない
          <li key={index}>
            「{name}」を追加できませんでした。{describeError(error).message}
          </li>
        ))}
      </ul>
    </FieldError>
  );
}
