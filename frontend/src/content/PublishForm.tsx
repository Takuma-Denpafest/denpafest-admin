import type { MessageShape } from "@bufbuild/protobuf";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { EditorForm } from "./EditorForm";
import type { ContentField } from "./fields";
import type { Publishable, PublishEditor } from "./usePublishEditor";

type Props<Desc extends Publishable, Form> = {
  editor: PublishEditor<Desc, Form>;
  fields: ContentField<MessageShape<Desc>>[];
  children: ReactNode;
};

/** 保存、公開、下書きに戻すボタンの付いたフォーム */
export function PublishForm<Desc extends Publishable, Form>(props: Props<Desc, Form>) {
  const { editor, fields, children } = props;
  const { isDraft, dirty, busy } = editor;
  return (
    <EditorForm
      editor={editor}
      fields={fields}
      buttons={
        // Enterキーでは、並びが最初のボタンが押されたことになる。公開は必ず後に置く。
        isDraft ? (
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
        )
      }
    >
      {children}
    </EditorForm>
  );
}
