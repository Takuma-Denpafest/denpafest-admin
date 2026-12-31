import { createConnectQueryKey, useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useRef, useState } from "react";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { CredentialService } from "@/gen/denpafest/admin/v1/credential_pb";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";
import { CopyButton } from "@/organization/CopyButton";
import { organizationTypeLabels } from "@/organization/labels";

export const Route = createFileRoute("/$year/organizations/$id")({ component: OrganizationDetail });

function OrganizationDetail() {
  const { id } = Route.useParams();
  const result = useQuery(OrganizationService.method.getOrganization, { id });
  const organization = result.data?.organization;

  return (
    <>
      <Link
        from={Route.fullPath}
        to="/$year/organizations"
        className="text-sm underline underline-offset-4"
      >
        団体の一覧に戻る
      </Link>
      {result.isPending && <Skeleton className="h-48 max-w-md" />}
      {result.isError && (
        <ErrorAlert
          error={result.error}
          onRetry={() => result.refetch()}
          retrying={result.isFetching}
        />
      )}
      {organization && (
        <>
          <PageTitle>{organization.name}</PageTitle>
          <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-2">
            <dt className="text-muted-foreground">種類</dt>
            <dd>{organizationTypeLabels[organization.type]}</dd>
          </dl>
          <Password id={id} name={organization.name} />
        </>
      )}
    </>
  );
}

function Password({ id, name }: { id: string; name: string }) {
  const result = useQuery(CredentialService.method.listPasswords, { organizationIds: [id] });
  const password = result.data?.items[0]?.password;
  const target = useRef<HTMLElement>(null);

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-lg font-semibold">パスワード</h2>
      {result.isPending && <Skeleton className="h-24 max-w-md" />}
      {result.isError && (
        <ErrorAlert
          error={result.error}
          onRetry={() => result.refetch()}
          retrying={result.isFetching}
        />
      )}
      {password && (
        <>
          <code ref={target} className="self-start font-mono text-xl">
            {password}
          </code>
          <CopyButton target={target} label="パスワードをコピー" />
          <div className="flex flex-wrap gap-3 pt-3">
            <Link
              from={Route.fullPath}
              to="/$year/organizations/print"
              search={{ id }}
              className={cn(buttonVariants({ variant: "outline" }))}
            >
              配布用紙を印刷
            </Link>
            <ReissueButton id={id} name={name} />
          </div>
        </>
      )}
    </section>
  );
}

function ReissueButton({ id, name }: { id: string; name: string }) {
  const [open, setOpen] = useState(false);
  const client = useQueryClient();
  const reissue = useMutation(CredentialService.method.reissuePassword, {
    onSuccess: async () => {
      await Promise.all(
        [CredentialService, OrganizationService].map((schema) =>
          client.invalidateQueries({
            queryKey: createConnectQueryKey({ schema, cardinality: undefined }),
          }),
        ),
      );
      setOpen(false);
    },
  });

  return (
    <AlertDialog open={open} onOpenChange={setOpen}>
      <AlertDialogTrigger render={<Button variant="outline" />}>
        パスワードを作り直す
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle className="wrap-anywhere">
            「{name}」のパスワードを作り直しますか？
          </AlertDialogTitle>
          <AlertDialogDescription>
            今のパスワードはすぐに使えなくなり、ログイン中の人はログアウトされます。新しいパスワードを団体に伝え直してください。元には戻せません。
          </AlertDialogDescription>
        </AlertDialogHeader>
        {reissue.isError && <ErrorAlert error={reissue.error} />}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={reissue.isPending}>やめる</AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={reissue.isPending}
            onClick={() => reissue.mutate({ organizationId: id })}
          >
            作り直す
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
