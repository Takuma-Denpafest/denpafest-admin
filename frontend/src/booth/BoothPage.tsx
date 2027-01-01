import { useMutation, useQuery } from "@connectrpc/connect-query";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { TextField } from "@/components/TextField";
import { ContentHeader } from "@/content/ContentHeader";
import { ContentView, useBoothFields } from "@/content/fields";
import { LocationField } from "@/content/LocationField";
import { PublishForm } from "@/content/PublishForm";
import { SessionRows } from "@/content/SessionRows";
import { usePublishEditor } from "@/content/usePublishEditor";
import {
  BoothContentSchema,
  BoothService,
  type GetBoothResponse,
} from "@/gen/denpafest/admin/v1/booth_pb";
import { PhotoList } from "@/image/PhotoList";
import { toContent, toForm } from "./form";
import { MenuRows } from "./MenuRows";

type Props = { id: string; onDeleted: () => Promise<unknown> };

/** 1つの出展の、編集か表示をする画面 */
export function BoothPage({ id, onDeleted }: Props) {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(BoothService.method.getBooth, { id }, { gcTime: 0 });
  const remove = useMutation(BoothService.method.deleteBooth);
  const fields = useBoothFields();
  const booth = query.data;
  if (!booth?.content) return <QueryStatus query={query} />;
  const { content, version } = booth;
  return (
    <>
      <ContentHeader
        id={id}
        name={content.name}
        status={content.status}
        liveState={booth.liveState}
        organization={{ id: content.organizationId, name: booth.organizationName }}
        deletion={
          booth.canEdit
            ? {
                parts: "営業時間、写真、メニュー",
                onDelete: () => remove.mutateAsync({ id, version }),
                onDeleted,
              }
            : undefined
        }
      />
      {booth.canEdit ? (
        <Editor key={id} id={id} booth={booth} />
      ) : (
        <ContentView
          fields={fields.filter(({ key }) => key !== "name" && key !== "status")}
          content={content}
        />
      )}
    </>
  );
}

function Editor({ id, booth }: { id: string; booth: GetBoothResponse }) {
  const { refetch } = useQuery(BoothService.method.getBooth, { id }, { enabled: false });
  const update = useMutation(BoothService.method.updateBooth);
  const editor = usePublishEditor({
    schema: BoothContentSchema,
    initial: booth,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync({ id, ...value }),
  });
  const { form, change, error, errorOf } = editor;
  return (
    <PublishForm editor={editor} fields={useBoothFields()}>
      <FormSection title="基本">
        <TextField
          id="name"
          label="名前"
          required
          maxLength={100}
          autoComplete="off"
          value={form.name}
          onChange={(name) => change({ name })}
          error={errorOf("name")}
        />
        <TextAreaField
          id="description"
          label="紹介文（任意）"
          value={form.description}
          onChange={(description) => change({ description })}
          error={errorOf("description")}
        />
        <LocationField
          value={form.locationId}
          onChange={(locationId) => change({ locationId })}
          disabled={!booth.canAssignLocation}
          error={errorOf("location_id")}
        />
      </FormSection>
      <FormSection title="営業時間">
        <SessionRows
          label="営業時間"
          rows={form.sessions}
          onChange={(sessions) => change({ sessions })}
          error={error}
        />
      </FormSection>
      <FormSection title="写真">
        <PhotoList
          organizationId={form.organizationId}
          ids={form.imageIds}
          onChange={(update) => change(({ imageIds }) => ({ imageIds: update(imageIds) }))}
          error={errorOf("image_ids")}
        />
      </FormSection>
      <FormSection title="メニュー">
        <MenuRows
          organizationId={form.organizationId}
          rows={form.menu}
          onChange={(update) => change(({ menu }) => ({ menu: update(menu) }))}
          error={error}
        />
      </FormSection>
    </PublishForm>
  );
}
