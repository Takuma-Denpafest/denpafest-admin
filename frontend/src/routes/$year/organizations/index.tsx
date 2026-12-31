import { timestampDate } from "@bufbuild/protobuf/wkt";
import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDateTime } from "@/content/dates";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";
import { organizationTypeLabels } from "@/organization/labels";

export const Route = createFileRoute("/$year/organizations/")({
  validateSearch: (search): { q?: string } =>
    typeof search.q === "string" && search.q ? { q: search.q } : {},
  component: OrganizationList,
});

function OrganizationList() {
  const { q = "" } = Route.useSearch();
  const navigate = Route.useNavigate();
  const list = useQuery(OrganizationService.method.listOrganizations);
  const search = (value: string) => navigate({ search: value ? { q: value } : {}, replace: true });

  const items = list.data?.items ?? [];
  const shown = items.filter(({ organization }) =>
    organization?.name.toLowerCase().includes(q.trim().toLowerCase()),
  );

  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <PageTitle>団体</PageTitle>
        </div>
        <Link
          from={Route.fullPath}
          to="/$year/organizations/print"
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          パスワードを印刷
        </Link>
        <Link from={Route.fullPath} to="/$year/organizations/new" className={cn(buttonVariants())}>
          団体を登録
        </Link>
      </div>
      <Input
        type="search"
        aria-label="団体名で検索"
        placeholder="団体名で検索"
        className="max-w-xs"
        value={q}
        onChange={(event) => search(event.target.value)}
      />
      {list.isError && (
        <ErrorAlert error={list.error} onRetry={() => list.refetch()} retrying={list.isFetching} />
      )}
      {list.isPending && <Skeleton className="h-64 w-full" />}
      {list.data && shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>団体名</TableHead>
                <TableHead className="w-28">種類</TableHead>
                <TableHead className="w-48 max-sm:hidden">パスワードの発行</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map(
                ({ organization, passwordIssuedAt }) =>
                  organization && (
                    <TableRow key={organization.id} className="relative">
                      <TableCell className="truncate" title={organization.name}>
                        <Link
                          from={Route.fullPath}
                          to="/$year/organizations/$id"
                          params={(prev) => ({ ...prev, id: organization.id })}
                          className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                        >
                          {organization.name}
                        </Link>
                      </TableCell>
                      <TableCell>{organizationTypeLabels[organization.type]}</TableCell>
                      <TableCell className="tabular-nums max-sm:hidden">
                        {passwordIssuedAt && formatDateTime(timestampDate(passwordIssuedAt))}
                      </TableCell>
                    </TableRow>
                  ),
              )}
            </TableBody>
          </Table>
        </Panel>
      )}
      {list.data && shown.length === 0 && (
        <div className="flex flex-col items-start gap-3">
          <p>「{q}」に合う団体はありません。</p>
          <Button variant="outline" onClick={() => search("")}>
            検索を解除
          </Button>
        </div>
      )}
    </>
  );
}
