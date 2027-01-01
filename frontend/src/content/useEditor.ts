import type { DescMessage, MessageShape } from "@bufbuild/protobuf";
import { type SubmitEvent, useState } from "react";
import { describeError } from "@/api/errors";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { useIsUploading } from "@/image/upload";
import { changedFields } from "./merge";
import { useSave, type Versioned } from "./useSave";

/** APIが返す、版番号の付いた内容 */
type Response<Desc extends DescMessage> = { version: bigint; content?: MessageShape<Desc> };

export type EditorOptions<Desc extends DescMessage, Form> = {
  schema: Desc;
  initial: Response<Desc>;
  toForm: (content: MessageShape<Desc>) => Form;
  toContent: (form: Form) => MessageShape<Desc>;
  /** 最新の内容を読み直す */
  refetch: (options: { throwOnError: true }) => Promise<{ data?: Response<Desc> }>;
  save: (value: Versioned<Desc>) => Promise<unknown>;
  /** ほかの人の変更とぶつかった項目を選んだ後、すぐには保存せず、画面で確かめてもらう */
  confirmResolved?: boolean;
};

/** 開いた後にほかの人が保存しても、入力はそのまま残し、保存するときに合わせる。 */
export function useEditor<Desc extends DescMessage, Form>(options: EditorOptions<Desc, Form>) {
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

  return {
    schema,
    confirmResolved: options.confirmResolved,
    opened,
    form,
    save,
    error,
    errorOf: (field: string) => (error?.field === field ? error.message : undefined),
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
    /** `adjust` で、押したボタンに応じて内容を変えてから保存できる。 */
    submit(event: SubmitEvent, adjust?: (content: MessageShape<Desc>) => void) {
      event.preventDefault();
      if (busy) return;
      const content = toContent(form);
      adjust?.(content);
      setMessage("");
      save.mutate({ opened, content });
    },
    resolve(latest: Versioned<Desc>, content: MessageShape<Desc>) {
      setOpened(latest);
      setForm(toForm(content));
      if (options.confirmResolved) {
        save.reset();
        setMessage("最新の内容と合わせました");
      } else {
        save.mutate({ opened: latest, content });
      }
    },
  };
}

export type Editor<Desc extends DescMessage, Form> = ReturnType<typeof useEditor<Desc, Form>>;

function versioned<Desc extends DescMessage>({ version, content }: Response<Desc>) {
  if (!content) throw new Error("no content");
  return { version, content };
}
