import type { MessageShape } from "@bufbuild/protobuf";
import type { ReactNode } from "react";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { ConflictDialog } from "./ConflictDialog";
import type { ContentField } from "./fields";
import type { Editor, Publishable } from "./useEditor";

type Props<Desc extends Publishable, Form> = {
  editor: Editor<Desc, Form>;
  /** 同時に変更されたときに、比べて見せる項目 */
  fields: ContentField<MessageShape<Desc>>[];
  children: ReactNode;
};

/** 保存、公開、下書きに戻すボタンの付いたフォーム */
export function PublishForm<Desc extends Publishable, Form>(props: Props<Desc, Form>) {
  const { editor, fields, children } = props;
  const { schema, save, error, isDraft, dirty, uploading, busy, message } = editor;
  return (
    <form onSubmit={editor.submit} className="flex flex-col gap-6">
      {children}
      {error && !error.field && !error.notLoggedIn && <ErrorAlert error={save.error} />}
      <div className="sticky bottom-0 flex flex-wrap items-center gap-3 border-t bg-background py-4">
        {/* Enterキーでは、並びが最初のボタンが押されたことになる。公開は必ず後に置く。 */}
        {isDraft ? (
          <>
            <Button type="submit" variant="outline" disabled={busy || !dirty}>
              下書きを保存
            </Button>
            <Button type="submit" name="status" value={PublishStatus.PUBLISHED} disabled={busy}>
              公開する
            </Button>
          </>
        ) : (
          <>
            <Button type="submit" disabled={busy || !dirty}>
              保存
            </Button>
            <Button
              type="submit"
              variant="outline"
              name="status"
              value={PublishStatus.DRAFT}
              disabled={busy}
            >
              下書きに戻す
            </Button>
          </>
        )}
        <span role="status" className="text-sm text-muted-foreground">
          {error?.field
            ? "保存できませんでした。入力を確かめてください"
            : uploading
              ? "写真を送っています"
              : dirty
                ? "保存していない変更があります"
                : message}
        </span>
      </div>
      <ConflictDialog
        schema={schema}
        conflict={save.conflict}
        fields={fields}
        onResolve={editor.resolve}
        onCancel={save.reset}
      />
    </form>
  );
}
