import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { useSession } from "@/auth/session";
import { FormDialog } from "@/components/FormDialog";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { EditorForm } from "@/content/EditorForm";
import { ContentView, useKaraokeFields } from "@/content/fields";
import { LocationField } from "@/content/LocationField";
import { SingleHeader } from "@/content/SingleHeader";
import { useEditor } from "@/content/useEditor";
import {
  type GetKaraokeResponse,
  KaraokeContentSchema,
  KaraokeService,
} from "@/gen/denpafest/admin/v1/karaoke_pb";
import { BasicFields, type Basics } from "@/karaoke/BasicFields";
import { toDuration, toSeconds } from "@/karaoke/duration";
import { EntryRows } from "@/karaoke/EntryRows";
import { toContent, toForm } from "@/karaoke/form";

export const Route = createFileRoute("/$year/karaoke")({ component: KaraokePage });

function KaraokePage() {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(KaraokeService.method.getKaraoke, {}, { gcTime: 0 });
  const remove = useMutation(KaraokeService.method.deleteKaraoke);
  const fields = useKaraokeFields();
  const karaoke = query.data;
  const content = karaoke?.content;
  return (
    <>
      <SingleHeader
        title="カラオケ"
        type="karaoke"
        liveState={content && karaoke.liveState}
        parts="進行"
        onDelete={
          content && karaoke.canEdit
            ? () => remove.mutateAsync({ version: karaoke.version })
            : undefined
        }
      >
        {karaoke?.canEdit && !content && <NewKaraoke />}
      </SingleHeader>
      <QueryStatus query={query} />
      {karaoke && !content && <p>カラオケはまだありません。</p>}
      {content &&
        (karaoke.canEdit ? (
          <Editor karaoke={karaoke} />
        ) : (
          <ContentView fields={fields} content={content} />
        ))}
    </>
  );
}

function NewKaraoke() {
  const own = useSession().data?.organization?.id ?? "";
  const empty = {
    title: "",
    organizationId: own,
    date: "",
    startsAt: "",
    endsAt: "",
    changeover: toDuration(0),
  };
  const [value, setValue] = useState<Basics>(empty);
  const client = useQueryClient();
  const create = useMutation(KaraokeService.method.createKaraoke, {
    onSuccess: () => client.invalidateQueries(),
  });
  return (
    <FormDialog
      trigger="カラオケを追加"
      title="カラオケを追加"
      action="追加"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        setValue(empty);
        create.reset();
      }}
      onSubmit={() => {
        const { changeover, ...content } = value;
        return create.mutateAsync({
          content: { ...content, changeoverSeconds: toSeconds(changeover) },
        });
      }}
    >
      {(errorOf) => (
        <BasicFields
          value={value}
          onChange={(change) => setValue((value) => ({ ...value, ...change }))}
          errorOf={errorOf}
        />
      )}
    </FormDialog>
  );
}

function Editor({ karaoke }: { karaoke: GetKaraokeResponse }) {
  const { refetch } = useQuery(KaraokeService.method.getKaraoke, {}, { enabled: false });
  const update = useMutation(KaraokeService.method.updateKaraoke);
  const editor = useEditor({
    schema: KaraokeContentSchema,
    initial: karaoke,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync(value),
  });
  const { form, change, error, errorOf } = editor;
  return (
    <EditorForm editor={editor} fields={useKaraokeFields()}>
      <FormSection title="基本">
        <BasicFields value={form} onChange={change} errorOf={errorOf} />
        <LocationField
          value={form.locationId}
          onChange={(locationId) => change({ locationId })}
          canAssign
          error={errorOf("location_id")}
        />
        <TextAreaField
          id="description"
          label="紹介文（任意）"
          value={form.description}
          onChange={(description) => change({ description })}
          error={errorOf("description")}
        />
      </FormSection>
      <FormSection title="進行">
        <EntryRows form={form} onChange={(entries) => change({ entries })} error={error} />
      </FormSection>
    </EditorForm>
  );
}
