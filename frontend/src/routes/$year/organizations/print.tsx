import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { CredentialService } from "@/gen/denpafest/admin/v1/credential_pb";

export const Route = createFileRoute("/$year/organizations/print")({
  validateSearch: (search): { id?: string } =>
    typeof search.id === "string" ? { id: search.id } : {},
  component: PrintPasswords,
});

/** 団体に渡す用紙。1団体ずつ切り離して配る。 */
function PrintPasswords() {
  const { id } = Route.useSearch();
  const session = useSession().data;
  const result = useQuery(CredentialService.method.listPasswords, {
    organizationIds: id ? [id] : [],
  });
  // まとめて印刷するときは、配らない自分たちの分を除く。
  const items = result.data?.items.filter(
    (item) => id || item.organizationId !== session?.organization?.id,
  );

  return (
    <>
      <div className="flex flex-wrap items-center gap-3 print:hidden">
        <div className="mr-auto">
          <PageTitle>パスワードの配布用紙{items && `（${items.length}団体）`}</PageTitle>
        </div>
        <Button disabled={!items?.length} onClick={() => print()}>
          印刷
        </Button>
      </div>
      {result.isPending && <Skeleton className="h-64 w-full" />}
      {result.isError && (
        <ErrorAlert
          error={result.error}
          onRetry={() => result.refetch()}
          retrying={result.isFetching}
        />
      )}
      {items?.length === 0 && (
        <p>
          配布する団体がまだありません。先に登録してください。
          <Link
            from={Route.fullPath}
            to="/$year/organizations"
            className="underline underline-offset-4"
          >
            団体の一覧
          </Link>
        </p>
      )}
      <div>
        {items?.map((item) => (
          <section
            key={item.organizationId}
            className="flex break-inside-avoid flex-col gap-4 border-b border-dashed border-foreground/40 py-8"
          >
            <h2 className="text-xl font-semibold wrap-anywhere">{item.organizationName}</h2>
            <dl className="grid grid-cols-[max-content_1fr] items-baseline gap-x-8 gap-y-2">
              <dt>URL</dt>
              <dd className="font-mono">{location.origin}</dd>
              <dt>パスワード</dt>
              <dd className="font-mono text-2xl">{item.password}</dd>
            </dl>
            <p className="text-sm">
              {session?.festival?.name}
              の管理アプリです。学内のネットワークから開いてください。パスワードは団体の外に教えないでください。
            </p>
          </section>
        ))}
      </div>
    </>
  );
}
