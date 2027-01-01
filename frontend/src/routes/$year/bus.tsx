import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";
import { DirectionFields } from "@/bus/DirectionFields";
import { toContent, toForm } from "@/bus/form";
import { FormDialog } from "@/components/FormDialog";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { TextField } from "@/components/TextField";
import { EditorForm } from "@/content/EditorForm";
import { ContentView, useBusFields } from "@/content/fields";
import { SingleHeader } from "@/content/SingleHeader";
import { useEditor } from "@/content/useEditor";
import { BusContentSchema, BusService, type GetBusResponse } from "@/gen/denpafest/admin/v1/bus_pb";

export const Route = createFileRoute("/$year/bus")({ component: BusPage });

function BusPage() {
  // 編集は必ず最新の内容から始める。
  const query = useQuery(BusService.method.getBus, {}, { gcTime: 0 });
  const remove = useMutation(BusService.method.deleteBus);
  const fields = useBusFields();
  const bus = query.data;
  const content = bus?.content;
  return (
    <>
      <SingleHeader
        title="バス"
        type="bus"
        liveState={content && bus.liveState}
        parts="停留所と便"
        onDelete={
          content && bus.canEdit ? () => remove.mutateAsync({ version: bus.version }) : undefined
        }
      >
        {bus?.canEdit && !content && <NewBus />}
      </SingleHeader>
      <QueryStatus query={query} />
      {bus && !content && <p>バスはまだありません。</p>}
      {content &&
        (bus.canEdit ? <Editor bus={bus} /> : <ContentView fields={fields} content={content} />)}
    </>
  );
}

const empty = { name: "", first: "", last: "" };

/** 路線の両端だけを決めて作る。途中の停留所と便は、編集画面で足す。 */
function NewBus() {
  const [{ name, first, last }, setValue] = useState(empty);
  const change = (part: Partial<typeof empty>) => setValue((value) => ({ ...value, ...part }));
  const client = useQueryClient();
  const create = useMutation(BusService.method.createBus, {
    onSuccess: () => client.invalidateQueries(),
  });
  const line = { required: true, maxLength: 100, autoComplete: "off" };
  return (
    <FormDialog
      trigger="バスを追加"
      title="バスを追加"
      action="追加"
      pending={create.isPending}
      error={create.error}
      onOpen={() => {
        setValue(empty);
        create.reset();
      }}
      onSubmit={() =>
        create.mutateAsync({
          content: { name, outbound: { stops: [first, last] }, inbound: { stops: [last, first] } },
        })
      }
    >
      {(errorOf) => (
        <>
          <TextField
            {...line}
            id="name"
            label="路線名"
            value={name}
            onChange={(name) => change({ name })}
            error={errorOf("name")}
          />
          <TextField
            {...line}
            id="first"
            label="往路の始発"
            value={first}
            onChange={(first) => change({ first })}
            error={errorOf("outbound.stops.0")}
          />
          <TextField
            {...line}
            id="last"
            label="往路の終点"
            value={last}
            onChange={(last) => change({ last })}
            error={errorOf("outbound.stops.1")}
          />
        </>
      )}
    </FormDialog>
  );
}

function Editor({ bus }: { bus: GetBusResponse }) {
  const { refetch } = useQuery(BusService.method.getBus, {}, { enabled: false });
  const update = useMutation(BusService.method.updateBus);
  const editor = useEditor({
    schema: BusContentSchema,
    initial: bus,
    toForm,
    toContent,
    refetch,
    save: (value) => update.mutateAsync(value),
  });
  const { form, change, error, errorOf } = editor;
  return (
    <EditorForm editor={editor} fields={useBusFields()}>
      <FormSection title="路線">
        <TextField
          id="name"
          label="路線名"
          required
          maxLength={100}
          autoComplete="off"
          value={form.name}
          onChange={(name) => change({ name })}
          error={errorOf("name")}
        />
      </FormSection>
      {(["outbound", "inbound"] as const).map((name) => (
        <DirectionFields
          key={name}
          name={name}
          label={name === "outbound" ? "往路" : "復路"}
          value={form[name]}
          onChange={(part) => change((form) => ({ [name]: { ...form[name], ...part } }))}
          error={error}
        />
      ))}
    </EditorForm>
  );
}
