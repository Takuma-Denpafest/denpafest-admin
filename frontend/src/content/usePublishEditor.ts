import type { SubmitEvent } from "react";
import type { BoothContentSchema } from "@/gen/denpafest/admin/v1/booth_pb";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import type { EventContentSchema } from "@/gen/denpafest/admin/v1/event_pb";
import type { NewsContentSchema } from "@/gen/denpafest/admin/v1/news_pb";
import type { SponsorContentSchema } from "@/gen/denpafest/admin/v1/sponsor_pb";
import { type EditorOptions, useEditor } from "./useEditor";

/** 下書きと公開の状態を持つ内容 */
export type Publishable =
  | typeof BoothContentSchema
  | typeof EventContentSchema
  | typeof NewsContentSchema
  | typeof SponsorContentSchema;

/** 保存と同時に、公開したり下書きに戻したりできる編集 */
export function usePublishEditor<Desc extends Publishable, Form>(
  options: EditorOptions<Desc, Form>,
) {
  const editor = useEditor(options);
  const { status } = editor.opened.content;
  return {
    ...editor,
    isDraft: status === PublishStatus.DRAFT,
    submit(event: SubmitEvent) {
      const button = event.submitter as HTMLButtonElement | null;
      editor.submit(event, (content) => {
        content.status = button?.name === "status" ? Number(button.value) : status;
      });
    },
  };
}

export type PublishEditor<Desc extends Publishable, Form> = ReturnType<
  typeof usePublishEditor<Desc, Form>
>;
