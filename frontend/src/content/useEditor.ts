import type { MessageShape } from "@bufbuild/protobuf";
import { type SubmitEvent, useState } from "react";
import { describeError } from "@/api/errors";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import type { BoothContentSchema } from "@/gen/denpafest/admin/v1/booth_pb";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import type { EventContentSchema } from "@/gen/denpafest/admin/v1/event_pb";
import type { NewsContentSchema } from "@/gen/denpafest/admin/v1/news_pb";
import { useIsUploading } from "@/image/upload";
import { changedFields } from "./merge";
import { useSave, type Versioned } from "./useSave";

/** 下書きと公開の状態を持つ内容 */
export type Publishable =
  typeof BoothContentSchema | typeof EventContentSchema | typeof NewsContentSchema;

/** APIが返す、版番号の付いた内容 */
type Response<Desc extends Publishable> = { version: bigint; content?: MessageShape<Desc> };

type Options<Desc extends Publishable, Form> = {
  schema: Desc;
  initial: Response<Desc>;
  toForm: (content: MessageShape<Desc>) => Form;
  toContent: (form: Form) => MessageShape<Desc>;
  /** 最新の内容を読み直す */
  refetch: (options: { throwOnError: true }) => Promise<{ data?: Response<Desc> }>;
  save: (value: Versioned<Desc>) => Promise<unknown>;
};

/** 開いた後にほかの人が保存しても、入力はそのまま残し、保存するときに合わせる。 */
export function useEditor<Desc extends Publishable, Form>(options: Options<Desc, Form>) {
  const { schema, toForm, toContent } = options;
  const [opened, setOpened] = useState(() => versioned(options.initial));
  const [form, setForm] = useState(() => toForm(opened.content));
  const [message, setMessage] = useState("");
  const save = useSave<Desc>({
    schema,
    load: async () => {
      const { data } = await options.refetch({ throwOnError: true });
      if (!data) throw new Error("no data");
      return versioned(data);
    },
    save: options.save,
    onSaved: (saved, withOthers) => {
      setOpened(saved);
      setForm(toForm(saved.content));
      setMessage(withOthers ? "ほかの人の変更と合わせて保存しました" : "保存しました");
    },
  });
  const uploading = useIsUploading();
  const dirty = changedFields(schema, opened.content, toContent(form)).length > 0;
  useUnsavedWarning(dirty);

  const busy = save.isPending || uploading;
  const error = save.error ? describeError(save.error) : undefined;
  const status = opened.content.status;

  return {
    schema,
    form,
    save,
    error,
    errorOf: (field: string) => (error?.field === field ? error.message : undefined),
    isDraft: status === PublishStatus.DRAFT,
    dirty,
    uploading,
    busy,
    message,
    change(part: Partial<Form> | ((form: Form) => Partial<Form>)) {
      setForm((form) => ({ ...form, ...(typeof part === "function" ? part(form) : part) }));
      setMessage("");
      // 直した後まで、前の保存の誤りを残さない。
      if (save.error) save.reset();
    },
    submit(event: SubmitEvent) {
      event.preventDefault();
      if (busy) return;
      const button = event.submitter as HTMLButtonElement | null;
      const content = toContent(form);
      content.status = button?.name === "status" ? Number(button.value) : status;
      setMessage("");
      save.mutate({ opened, content });
    },
    resolve(latest: Versioned<Desc>, content: MessageShape<Desc>) {
      setOpened(latest);
      setForm(toForm(content));
      save.mutate({ opened: latest, content });
    },
  };
}

export type Editor<Desc extends Publishable, Form> = ReturnType<typeof useEditor<Desc, Form>>;

function versioned<Desc extends Publishable>({ version, content }: Response<Desc>) {
  if (!content) throw new Error("no content");
  return { version, content };
}
