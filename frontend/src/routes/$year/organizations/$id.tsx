import { create } from "@bufbuild/protobuf";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { type SubmitEvent, useRef, useState } from "react";
import { describeError } from "@/api/errors";
import { useSession } from "@/auth/session";
import { NewBooth } from "@/booth/NewBooth";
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
import { useUnsavedWarning } from "@/components/useUnsavedWarning";
import { ConflictDialog } from "@/content/ConflictDialog";
import { ContentView, organizationFields } from "@/content/fields";
import { changedFields } from "@/content/merge";
import { useSave, type Versioned } from "@/content/useSave";
import { PublishStatus } from "@/gen/denpafest/admin/v1/booth_pb";
import { CredentialService } from "@/gen/denpafest/admin/v1/credential_pb";
import {
  type GetOrganizationResponse,
  OrganizationContentSchema,
  OrganizationService,
} from "@/gen/denpafest/admin/v1/organization_pb";
import { CopyButton } from "@/organization/CopyButton";
import { organizationTypeLabels, organizationTypes } from "@/organization/labels";

export const Route = createFileRoute("/$year/organizations/$id")({
  /** 登録した直後は、伝えるためのパスワードを初めから出す。 */
  validateSearch: (search): { registered?: true } =>
    search.registered === true ? { registered: true } : {},
  component: OrganizationDetail,
});

function OrganizationDetail() {
  const { id } = Route.useParams();
  const isAdmin = useSession().data?.canManageOrganizations;
  // 編集は必ず最新の内容から始める。
  const result = useQuery(OrganizationService.method.getOrganization, { id }, { gcTime: 0 });
  return (
    <>
      {isAdmin && (
        <BackLink from={Route.fullPath} to="/$year/organizations">
          団体の一覧に戻る
        </BackLink>
      )}
      {result.data ? (
        <OrganizationPage key={id} organization={result.data} />
      ) : (
        <QueryStatus query={result} className="h-48 max-w-md" />
      )}
    </>
  );
}

function OrganizationPage({ organization }: { organization: GetOrganizationResponse }) {
  const { id } = Route.useParams();
  const { registered } = Route.useSearch();
  const session = useSession().data;
  const { content, version } = organization;
  if (!content) return null;
  return (
    <>
      <PageHeader title={content.name}>
        {session?.canViewAuditLogs && (
          <Link
            from={Route.fullPath}
            to="/$year/audit"
            search={{ entity: id }}
            className={cn(buttonVariants({ variant: "outline" }))}
          >
            変更履歴
          </Link>
        )}
        {organization.canDelete && (
          <DeleteOrganization id={id} name={content.name} version={version} />
        )}
      </PageHeader>
      {session?.canManageOrganizations && (
        <Password id={id} name={content.name} initiallyShown={registered === true} />
      )}
      {session?.canManageOrganizations && <Booth id={id} organization={organization} />}
      {organization.canEdit ? (
        <Editor organization={organization} />
      ) : (
        <ContentView fields={organizationFields} content={content} />
      )}
    </>
  );
}

function Editor({ organization }: { organization: GetOrganizationResponse }) {
  const { id } = Route.useParams();
  const [opened, setOpened] = useState(() => versioned(organization));
  const [content, setContent] = useState(opened.content);
  const [message, setMessage] = useState("");
  const query = useQuery(OrganizationService.method.getOrganization, { id }, { enabled: false });
  const update = useMutation(OrganizationService.method.updateOrganization);
  const save = useSave({
    schema: OrganizationContentSchema,
    load: async () => {
      const { data } = await query.refetch({ throwOnError: true });
      if (!data) throw new Error("no data");
      return versioned(data);
    },
    save: (value) => update.mutateAsync({ id, ...value }),
    onSaved: (saved, withOthers) => {
      setOpened(saved);
      setContent(saved.content);
      setMessage(withOthers ? "ほかの人の変更と合わせて保存しました" : "保存しました");
    },
  });
  const dirty = changedFields(OrganizationContentSchema, opened.content, content).length > 0;
  useUnsavedWarning(dirty);

  const error = save.error ? describeError(save.error) : undefined;

  function change(part: Partial<typeof content>) {
    setContent(create(OrganizationContentSchema, { ...content, ...part }));
    setMessage("");
    if (save.error) save.reset();
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!save.isPending) save.mutate({ opened, content });
  }

  return (
    <form onSubmit={submit}>
      <FormSection title="団体の情報">
        <div className="flex max-w-md flex-col gap-4">
          <TextField
            id="name"
            label="団体名"
            required
            maxLength={100}
            autoComplete="off"
            value={content.name}
            onChange={(name) => change({ name })}
            error={error?.field === "name" ? error.message : undefined}
          />
          {organization.canChangeType ? (
            <SelectField
              id="type"
              label="種類"
              value={content.type}
              onChange={(type) => change({ type: Number(type) })}
              error={error?.field === "type" ? error.message : undefined}
              options={organizationTypes.map((type) => ({
                value: String(type),
                label: organizationTypeLabels[type],
              }))}
            />
          ) : (
            <div className="flex flex-col gap-1 text-sm">
              <span className="font-medium">種類</span>
              <span>{organizationTypeLabels[content.type]}</span>
            </div>
          )}
        </div>
        {error && !error.field && !error.notLoggedIn && <ErrorAlert error={save.error} />}
        <div className="flex flex-wrap items-center gap-3">
          <Button type="submit" disabled={save.isPending || !dirty}>
            保存
          </Button>
          <span role="status" className="text-sm text-muted-foreground">
            {dirty ? "保存していない変更があります" : message}
          </span>
        </div>
      </FormSection>
      <ConflictDialog
        schema={OrganizationContentSchema}
        conflict={save.conflict}
        fields={organizationFields}
        onResolve={(latest, resolved) => {
          setOpened(latest);
          setContent(resolved);
          save.mutate({ opened: latest, content: resolved });
        }}
        onCancel={save.reset}
      />
    </form>
  );
}

function versioned(response: GetOrganizationResponse): Versioned<typeof OrganizationContentSchema> {
  if (!response.content) throw new Error("no content");
  return { version: response.version, content: response.content };
}

function DeleteOrganization(props: { id: string; name: string; version: bigint }) {
  const { id, name, version } = props;
  const remove = useMutation(OrganizationService.method.deleteOrganization);
  const navigate = Route.useNavigate();
  const client = useQueryClient();
  return (
    <ConfirmButton
      title={`「${name}」を削除しますか？`}
      description="パスワードもすぐに使えなくなります。監査ログから元に戻せますが、パスワードは新しくなります。"
      action="削除"
      onConfirm={async () => {
        await remove.mutateAsync({ id, version });
        await navigate({ to: "/$year/organizations", ignoreBlocker: true });
        await client.invalidateQueries();
      }}
    >
      削除
    </ConfirmButton>
  );
}

/** 団体の人は、メニューから自分の出展を直接開く。 */
function Booth({ id, organization }: { id: string; organization: GetOrganizationResponse }) {
  const { booth, canCreateBooth } = organization;
  if (!booth && !canCreateBooth) return null;
  return (
    <FormSection title="出展">
      {booth ? (
        <div className="flex flex-wrap items-center gap-3">
          <Link
            from={Route.fullPath}
            to="/$year/booths/$id"
            params={(prev) => ({ ...prev, id: booth.id })}
            className="font-medium wrap-anywhere underline underline-offset-4"
          >
            {booth.name}
          </Link>
          {booth.status === PublishStatus.DRAFT && <Badge variant="outline">下書き</Badge>}
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-3">
          <span className="text-muted-foreground">まだありません。</span>
          <NewBooth organizationId={id} />
        </div>
      )}
    </FormSection>
  );
}

type PasswordProps = { id: string; name: string; initiallyShown: boolean };

/** パスワードを見たことも記録に残るので、押すまで読み込まない。 */
function Password({ id, name, initiallyShown }: PasswordProps) {
  const [shown, setShown] = useState(initiallyShown);
  const result = useQuery(
    CredentialService.method.listPasswords,
    { organizationIds: [id] },
    { enabled: shown, gcTime: 0, refetchOnWindowFocus: false, refetchOnReconnect: false },
  );
  const password = result.data?.items[0]?.password;
  const target = useRef<HTMLElement>(null);

  return (
    <FormSection title="パスワード">
      {shown && <QueryStatus query={result} className="h-16 max-w-md" />}
      {shown && password && (
        <>
          <code ref={target} className="self-start font-mono text-xl">
            {password}
          </code>
          <CopyButton target={target} label="パスワードをコピー" />
        </>
      )}
      <div className="flex flex-wrap gap-3">
        {!shown && (
          <Button variant="outline" onClick={() => setShown(true)}>
            パスワードを表示
          </Button>
        )}
        <Link
          from={Route.fullPath}
          to="/$year/organizations/print"
          search={{ id }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          配布用紙を印刷
        </Link>
        <ReissuePassword id={id} name={name} onReissued={() => setShown(true)} />
      </div>
    </FormSection>
  );
}

function ReissuePassword(props: { id: string; name: string; onReissued: () => void }) {
  const { id, name, onReissued } = props;
  const client = useQueryClient();
  const reissue = useMutation(CredentialService.method.reissuePassword);
  return (
    <ConfirmButton
      title={`「${name}」のパスワードを作り直しますか？`}
      description="今のパスワードはすぐに使えなくなり、ログイン中の人はログアウトされます。新しいパスワードを団体に伝え直してください。元には戻せません。"
      action="作り直す"
      onConfirm={async () => {
        await reissue.mutateAsync({ organizationId: id });
        onReissued();
        await client.invalidateQueries();
      }}
    >
      パスワードを作り直す
    </ConfirmButton>
  );
}
