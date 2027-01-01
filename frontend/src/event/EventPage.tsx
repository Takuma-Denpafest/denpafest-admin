import { create } from "@bufbuild/protobuf";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextAreaField } from "@/components/TextAreaField";
import { TextField } from "@/components/TextField";
import { ContentHeader } from "@/content/ContentHeader";
import { ContentView, useEventFields } from "@/content/fields";
import { LocationField } from "@/content/LocationField";
import { PublishForm } from "@/content/PublishForm";
import { SessionRows } from "@/content/SessionRows";
import { fromRows, type SessionRow, toRows } from "@/content/sessions";
import { usePublishEditor } from "@/content/usePublishEditor";
import {
  type EventContent,
  EventContentSchema,
  EventService,
  type GetEventResponse,
} from "@/gen/denpafest/admin/v1/event_pb";
import { PhotoList } from "@/image/PhotoList";

type Props = { id: string; onDeleted: () => Promise<unknown> };

/** 1つの企画の、編集か表示をする画面 */
export function EventPage({ id, onDeleted }: Props) {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(EventService.method.getEvent, { id }, { gcTime: 0 });
  const remove = useMutation(EventService.method.deleteEvent);
  const fields = useEventFields();
  const event = query.data;
  if (!event?.content) return <QueryStatus query={query} />;
  const { content, version } = event;
  return (
    <>
      <ContentHeader
        id={id}
        name={content.title}
        status={content.status}
        liveState={event.liveState}
        organization={{ id: content.organizationId, name: event.organizationName }}
        deletion={
          event.canEdit
            ? {
                parts: "日程と写真",
                onDelete: () => remove.mutateAsync({ id, version }),
                onDeleted,
              }
            : undefined
        }
      />
      {event.canEdit ? (
        <Editor key={id} id={id} event={event} />
      ) : (
        <ContentView
          fields={fields.filter(({ key }) => key !== "title" && key !== "status")}
          content={content}
        />
      )}
    </>
  );
}

type EventForm = Omit<EventContent, "sessions"> & { sessions: SessionRow[] };

function toForm(content: EventContent): EventForm {
  return { ...content, sessions: toRows(content.sessions) };
}

function toContent(form: EventForm) {
  const { organizationId, title, description, locationId, status, imageIds } = form;
  return create(EventContentSchema, {
    organizationId,
    title,
    description,
    locationId,
    status,
    imageIds,
    sessions: fromRows(form.sessions),
  });
}

function Editor({ id, event }: { id: string; event: GetEventResponse }) {
  const { refetch } = useQuery(EventService.method.getEvent, { id }, { enabled: false });
  const update = useMutation(EventService.method.updateEvent);
  const editor = usePublishEditor({
    schema: EventContentSchema,
    initial: event,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync({ id, ...value }),
  });
  const { form, change, error, errorOf } = editor;
  return (
    <PublishForm editor={editor} fields={useEventFields()}>
      <FormSection title="基本">
        <TextField
          id="title"
          label="企画名"
          required
          maxLength={100}
          autoComplete="off"
          value={form.title}
          onChange={(title) => change({ title })}
          error={errorOf("title")}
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
          canAssign={event.canAssignLocation}
          error={errorOf("location_id")}
        />
      </FormSection>
      <FormSection title="日程">
        <SessionRows
          label="日程"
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
    </PublishForm>
  );
}
