import { timestampDate } from "@bufbuild/protobuf/wkt";
import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { ErrorAlert } from "@/components/ErrorAlert";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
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
import { isMissingBooth } from "@/organization/booth";
import { organizationTypeLabels } from "@/organization/labels";
import { NewOrganization } from "@/organization/NewOrganization";

type Search = { q?: string; booth?: "missing" };

export const Route = createFileRoute("/$year/organizations/")({
  validateSearch: ({ q, booth }): Search => ({
    ...(typeof q === "string" && q && { q }),
    ...(booth === "missing" && { booth }),
  }),
  component: OrganizationList,
});

function OrganizationList() {
  const { q = "", booth } = Route.useSearch();
  const navigate = Route.useNavigate();
  const list = useQuery(OrganizationService.method.listOrganizations);
  const search = (change: Search) =>
    navigate({ search: (prev) => ({ ...prev, ...change }), replace: true });

  const items = list.data?.items ?? [];
  const word = q.trim().toLowerCase();
  const shown = items.filter(
    (item) =>
      `${item.organization?.name}\n${item.booth?.name ?? ""}`.toLowerCase().includes(word) &&
      (!booth || isMissingBooth(item)),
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
        <NewOrganization />
      </div>
      <div className="flex flex-wrap gap-3">
        <Input
          type="search"
          aria-label="団体、出展で検索"
          placeholder="団体、出展で検索"
          className="sm:max-w-xs"
          value={q}
          onChange={(event) => search({ q: event.target.value || undefined })}
        />
        <NativeSelect
          aria-label="出展の有無で絞り込み"
          value={booth ?? ""}
          onChange={(event) => search({ booth: event.target.value ? "missing" : undefined })}
        >
          <NativeSelectOption value="">すべての団体</NativeSelectOption>
          <NativeSelectOption value="missing">出展がまだない団体</NativeSelectOption>
        </NativeSelect>
      </div>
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
                <TableHead className="@max-md:hidden">出展</TableHead>
                <TableHead className="w-28">種類</TableHead>
                <TableHead className="w-48 @max-2xl:hidden">パスワードの発行</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map(
                ({ organization, booth, passwordIssuedAt }) =>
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
                      <TableCell className="truncate @max-md:hidden" title={booth?.name}>
                        {booth?.name ?? <span className="text-muted-foreground">なし</span>}
                      </TableCell>
                      <TableCell>{organizationTypeLabels[organization.type]}</TableCell>
                      <TableCell className="tabular-nums @max-2xl:hidden">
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
          <p>条件に合う団体はありません。</p>
          <Button variant="outline" onClick={() => navigate({ search: {}, replace: true })}>
            条件を解除
          </Button>
        </div>
      )}
    </>
  );
}
