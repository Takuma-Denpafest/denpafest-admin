import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { type SubmitEvent, useState } from "react";
import { describeError } from "@/api/errors";
import { useSession } from "@/auth/session";
import { type BoothForm, toContent, toForm } from "@/booth/form";
import { liveStateLabels } from "@/booth/labels";
import { MenuRows } from "@/booth/MenuRows";
import { PhotoList } from "@/booth/PhotoList";
import { SessionRows } from "@/booth/SessionRows";
import { BackLink } from "@/components/BackLink";
import { ConfirmButton } from "@/components/ConfirmButton";
import { ErrorAlert } from "@/components/ErrorAlert";
import { FormSection } from "@/components/FormSection";
import { PageHeader } from "@/components/PageHeader";
import { QueryStatus } from "@/components/QueryStatus";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Textarea } from "@/components/ui/textarea";
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { ConflictDialog } from "@/content/ConflictDialog";
import { ContentView, useBoothFields } from "@/content/fields";
import { changedFields } from "@/content/merge";
import { useSave, type Versioned } from "@/content/useSave";
import {
  BoothContentSchema,
  BoothService,
  type GetBoothResponse,
  PublishStatus,
} from "@/gen/denpafest/admin/v1/booth_pb";
import { LocationService } from "@/gen/denpafest/admin/v1/location_pb";
import { useIsUploading } from "@/image/upload";

export const Route = createFileRoute("/$year/booths/$id")({ component: BoothDetail });

function BoothDetail() {
  const { id } = Route.useParams();
  // 編集は必ず最新の内容から始める。
  const booth = useQuery(BoothService.method.getBooth, { id }, { gcTime: 0 });
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/booths">
        出展の一覧に戻る
      </BackLink>
      {booth.data ? <BoothPage key={id} booth={booth.data} /> : <QueryStatus query={booth} />}
    </>
  );
}

function BoothPage({ booth }: { booth: GetBoothResponse }) {
  const { id } = Route.useParams();
  const isAdmin = useSession().data?.canManageOrganizations;
  const canViewLogs = useSession().data?.canViewAuditLogs;
  const fields = useBoothFields();
  const { content } = booth;
  if (!content) return null;
  return (
    <>
      <PageHeader
        title={
          <span className="flex flex-wrap items-center gap-3">
            {content.name}
            {content.status === PublishStatus.DRAFT && <Badge variant="outline">下書き</Badge>}
          </span>
        }
      >
        {canViewLogs && (
          <Link
            from={Route.fullPath}
            to="/$year/audit"
            search={{ entity: id }}
            className={cn(buttonVariants({ variant: "outline" }))}
          >
            変更履歴
          </Link>
        )}
        {booth.canEdit && <DeleteBooth id={id} name={content.name} />}
      </PageHeader>
      <div className="-mt-4 flex flex-wrap gap-x-6 text-muted-foreground empty:hidden">
        {isAdmin && <span>{booth.organizationName}</span>}
        {content.status === PublishStatus.PUBLISHED && (
          <span>{liveStateLabels[booth.liveState]}</span>
        )}
      </div>
      {booth.canEdit ? (
        <Editor booth={booth} />
      ) : (
        <ContentView
          fields={fields.filter(({ key }) => key !== "name" && key !== "status")}
          content={content}
        />
      )}
    </>
  );
}

/** 開いた後にほかの人が保存しても、入力はそのまま残し、保存するときに合わせる。 */
function Editor({ booth }: { booth: GetBoothResponse }) {
  const { id } = Route.useParams();
  const [opened, setOpened] = useState(() => versioned(booth));
  const [form, setForm] = useState(() => toForm(opened.content));
  const [message, setMessage] = useState("");
  const query = useQuery(BoothService.method.getBooth, { id }, { enabled: false });
  const locations = useQuery(
    LocationService.method.listLocations,
    {},
    { enabled: booth.canAssignLocation },
  );
  const fields = useBoothFields();
  const update = useMutation(BoothService.method.updateBooth);
  const save = useSave({
    schema: BoothContentSchema,
    load: async () => {
      const { data } = await query.refetch({ throwOnError: true });
      if (!data) throw new Error("no data");
      return versioned(data);
    },
    save: (value) => update.mutateAsync({ id, ...value }),
    onSaved: (saved, withOthers) => {
      setOpened(saved);
      setForm(toForm(saved.content));
      setMessage(withOthers ? "ほかの人の変更と合わせて保存しました" : "保存しました");
    },
  });

  const content = toContent(form);
  const dirty = changedFields(BoothContentSchema, opened.content, content).length > 0;
  useUnsavedWarning(dirty);

  const uploading = useIsUploading();
  const busy = save.isPending || uploading;

  const error = save.error ? describeError(save.error) : undefined;
  const errorOf = (field: string) => (error?.field === field ? error.message : undefined);
  const isDraft = opened.content.status === PublishStatus.DRAFT;

  function change(part: Partial<BoothForm> | ((form: BoothForm) => Partial<BoothForm>)) {
    setForm((form) => ({ ...form, ...(typeof part === "function" ? part(form) : part) }));
    setMessage("");
    // 直した後まで、前の保存の誤りを残さない。
    if (save.error) save.reset();
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    const button = event.submitter as HTMLButtonElement | null;
    const status = button?.name === "status" ? Number(button.value) : opened.content.status;
    setMessage("");
    save.mutate({ opened, content: { ...content, status } });
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-6">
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
        <Field data-invalid={!!errorOf("description")}>
          <FieldLabel htmlFor="description">紹介文（任意）</FieldLabel>
          <Textarea
            id="description"
            maxLength={2000}
            value={form.description}
            onChange={(event) => change({ description: event.target.value })}
          />
          {errorOf("description") && <FieldError>{errorOf("description")}</FieldError>}
        </Field>
        {booth.canAssignLocation ? (
          <div className="max-w-xs">
            <SelectField
              id="location"
              label="場所"
              value={form.locationId}
              onChange={(locationId) => change({ locationId })}
              error={errorOf("location_id")}
              options={[
                { value: "", label: "未定" },
                ...(locations.data?.items ?? []).map(({ id, content }) => ({
                  value: id,
                  label: content?.name ?? "",
                })),
              ]}
            />
          </div>
        ) : (
          <div className="flex flex-col gap-1 text-sm">
            <span className="font-medium">場所</span>
            <span>
              {fields.find(({ key }) => key === "locationId")?.show(opened.content)}
              <span className="text-muted-foreground">（実行委員が決めます）</span>
            </span>
          </div>
        )}
      </FormSection>
      <FormSection title="営業時間">
        <SessionRows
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
        schema={BoothContentSchema}
        conflict={save.conflict}
        fields={fields}
        onResolve={(latest, resolved) => {
          setOpened(latest);
          setForm(toForm(resolved));
          save.mutate({ opened: latest, content: resolved });
        }}
        onCancel={save.reset}
      />
    </form>
  );
}

function versioned({ version, content }: GetBoothResponse): Versioned<typeof BoothContentSchema> {
  if (!content) throw new Error("no content");
  return { version, content };
}

function DeleteBooth({ id, name }: { id: string; name: string }) {
  const canViewLogs = useSession().data?.canViewAuditLogs;
  const latest = useQuery(BoothService.method.getBooth, { id }, { enabled: false });
  const remove = useMutation(BoothService.method.deleteBooth);
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  return (
    <ConfirmButton
      title={`「${name}」を削除しますか？`}
      description={
        canViewLogs
          ? "営業時間、写真、メニューも一緒に削除します。監査ログから元に戻せます。"
          : "営業時間、写真、メニューも一緒に削除します。元に戻せるのは実行委員だけです。"
      }
      action="削除"
      onConfirm={async () => {
        await remove.mutateAsync({ id, version: latest.data?.version });
        await navigate({ to: "/$year/booths", ignoreBlocker: true });
        await client.invalidateQueries();
      }}
    >
      削除
    </ConfirmButton>
  );
}
