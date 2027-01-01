import type { DescMessage, MessageShape } from "@bufbuild/protobuf";
import type { ReactNode } from "react";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";
import { ConflictDialog } from "./ConflictDialog";
import type { ContentField } from "./fields";
import type { Editor } from "./useEditor";

type Props<Desc extends DescMessage, Form> = {
  editor: Editor<Desc, Form>;
  /** 同時に変更されたときに、比べて見せる項目 */
  fields: ContentField<MessageShape<Desc>>[];
  /** 「保存」だけでないときの、送信のボタン */
  buttons?: ReactNode;
  children: ReactNode;
};

/** 画面の下に、保存のボタンと状態をいつも出すフォーム */
export function EditorForm<Desc extends DescMessage, Form>(props: Props<Desc, Form>) {
  const { editor, fields, buttons, children } = props;
  const { schema, save, error, dirty, uploading, busy, message } = editor;
  return (
    <form onSubmit={(event) => editor.submit(event)} className="flex flex-col gap-6">
      {children}
      {error && !error.field && !error.notLoggedIn && <ErrorAlert error={save.error} />}
      <div className="sticky bottom-0 z-10 flex flex-wrap items-center gap-3 border-t bg-background py-4">
        {buttons ?? (
          <Button type="submit" disabled={busy || !dirty}>
            保存
          </Button>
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
        action={editor.confirmResolved ? "選んだ内容で編集を続ける" : "選んだ内容で保存"}
        onResolve={editor.resolve}
        onCancel={save.reset}
      />
    </form>
  );
}
