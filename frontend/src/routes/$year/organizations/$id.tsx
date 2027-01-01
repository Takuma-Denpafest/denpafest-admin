import { create } from "@bufbuild/protobuf";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useRef, useState } from "react";
import { useSession } from "@/auth/session";
import { NewBooth } from "@/booth/NewBooth";
import { BackLink } from "@/components/BackLink";
import { ConfirmButton } from "@/components/ConfirmButton";
import { FormSection } from "@/components/FormSection";
import { PageHeader } from "@/components/PageHeader";
import { QueryStatus } from "@/components/QueryStatus";
import { SelectField } from "@/components/SelectField";
import { TextField } from "@/components/TextField";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { EditorForm } from "@/content/EditorForm";
import { ContentView, organizationFields } from "@/content/fields";
import { useEditor } from "@/content/useEditor";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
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
        <Link
          from={Route.fullPath}
          to="/$year/audit"
          search={{ entity: id }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          変更履歴
        </Link>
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
  const { refetch } = useQuery(
    OrganizationService.method.getOrganization,
    { id },
    { enabled: false },
  );
  const update = useMutation(OrganizationService.method.updateOrganization);
  const editor = useEditor({
    schema: OrganizationContentSchema,
    initial: organization,
    toForm: ({ name, type }) => ({ name, type }),
    toContent: (form) => create(OrganizationContentSchema, form),
    refetch,
    save: (value) => update.mutateAsync({ id, ...value }),
  });
  const { form, change, errorOf } = editor;

  return (
    <EditorForm editor={editor} fields={organizationFields}>
      <FormSection title="団体の情報">
        <div className="flex max-w-md flex-col gap-4">
          <TextField
            id="name"
            label="団体名"
            required
            maxLength={100}
            autoComplete="off"
            value={form.name}
            onChange={(name) => change({ name })}
            error={errorOf("name")}
          />
          {organization.canChangeType ? (
            <SelectField
              id="type"
              label="種類"
              value={form.type}
              onChange={(type) => change({ type: Number(type) })}
              error={errorOf("type")}
              options={organizationTypes.map((type) => ({
                value: String(type),
                label: organizationTypeLabels[type],
              }))}
            />
          ) : (
            <TextField id="type" label="種類" disabled value={organizationTypeLabels[form.type]} />
          )}
        </div>
      </FormSection>
    </EditorForm>
  );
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
