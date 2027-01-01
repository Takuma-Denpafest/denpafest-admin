import { timestampDate, timestampFromDate } from "@bufbuild/protobuf/wkt";
import { useInfiniteQuery, useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { describeLog, entityTypeLabels } from "@/audit/labels";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDateTime } from "@/content/dates";
import { AuditService, EntityType } from "@/gen/denpafest/admin/v1/audit_pb";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";

/** 団体が変えられるもの */
const ownTypes = ["booth", "event", "news", "organization"];

const types = {
  booth: EntityType.BOOTH,
  event: EntityType.EVENT,
  news: EntityType.NEWS,
  sponsor: EntityType.SPONSOR,
  karaoke: EntityType.KARAOKE,
  bus: EntityType.BUS,
  organization: EntityType.ORGANIZATION,
  location: EntityType.LOCATION,
  day: EntityType.FESTIVAL_DAY,
  festival: EntityType.FESTIVAL,
  sync: EntityType.SYNC,
  image: EntityType.IMAGE,
};

type Search = {
  /** 操作した団体 */
  by?: string;
  type?: keyof typeof types;
  from?: string;
  until?: string;
  /** 1件の対象のID */
  entity?: string;
};

export const Route = createFileRoute("/$year/audit/")({
  validateSearch: (search): Search => {
    const text = (value: unknown, pattern: RegExp) =>
      typeof value === "string" && pattern.test(value) ? value : undefined;
    const [id, date] = [/^[\da-f-]{36}$/, /^\d{4}-\d{2}-\d{2}$/];
    const values: Search = {
      by: text(search.by, id),
      type: text(search.type, new RegExp(`^(${Object.keys(types).join("|")})$`)) as Search["type"],
      from: text(search.from, date),
      until: text(search.until, date),
      entity: text(search.entity, id),
    };
    return Object.fromEntries(Object.entries(values).filter(([, value]) => value));
  },
  component: AuditLogList,
});

const DAY = 24 * 60 * 60 * 1000;

/** 日本時間のその日の始まり */
function startOf(date: string, offset = 0) {
  return timestampFromDate(new Date(Date.parse(`${date}T00:00:00+09:00`) + offset));
}

/** 実行委員にはすべての操作を、団体には自分の団体がした操作だけを見せる。 */
function AuditLogList() {
  const session = useSession().data;
  const isAdmin = session?.canViewAuditLogs === true;
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const organizations =
    useQuery(OrganizationService.method.listOrganizations, {}, { enabled: isAdmin }).data?.items ??
    [];
  const list = useInfiniteQuery(
    AuditService.method.listAuditLogs,
    {
      organizationId: isAdmin ? search.by : session?.organization?.id,
      entityType: search.type && types[search.type],
      entityId: search.entity,
      from: search.from ? startOf(search.from) : undefined,
      until: search.until ? startOf(search.until, DAY) : undefined,
      pageToken: "",
    },
    {
      pageParamKey: "pageToken",
      getNextPageParam: ({ nextPageToken }) => nextPageToken || undefined,
    },
  );
  const items = list.data?.pages.flatMap((page) => page.items) ?? [];
  const change = (part: Search) =>
    navigate({ search: (prev) => ({ ...prev, ...part }), replace: true });
  const entityName = search.entity && items.find(({ entityName }) => entityName)?.entityName;

  return (
    <>
      <PageTitle>
        {entityName ? `「${entityName}」の変更履歴` : isAdmin ? "監査ログ" : "変更履歴"}
      </PageTitle>
      <div className="flex flex-wrap items-center gap-3">
        {isAdmin && (
          <NativeSelect
            aria-label="操作した団体"
            className="max-w-60"
            value={search.by ?? ""}
            onChange={(event) => change({ by: event.target.value || undefined })}
          >
            <NativeSelectOption value="">すべての団体の操作</NativeSelectOption>
            {organizations.map(
              ({ organization }) =>
                organization && (
                  <NativeSelectOption key={organization.id} value={organization.id}>
                    {organization.name}
                  </NativeSelectOption>
                ),
            )}
          </NativeSelect>
        )}
        {!search.entity && (
          <NativeSelect
            aria-label="対象の種類"
            value={search.type ?? ""}
            onChange={(event) =>
              change({ type: (event.target.value || undefined) as Search["type"] })
            }
          >
            <NativeSelectOption value="">すべての対象</NativeSelectOption>
            {Object.entries(types)
              .filter(([key]) => isAdmin || ownTypes.includes(key))
              .map(([key, type]) => (
                <NativeSelectOption key={key} value={key}>
                  {entityTypeLabels[type]}
                </NativeSelectOption>
              ))}
          </NativeSelect>
        )}
        <div className="flex max-w-full items-center gap-2">
          <Input
            type="date"
            aria-label="この日から"
            className="w-36"
            max={search.until}
            value={search.from ?? ""}
            onChange={(event) => change({ from: event.target.value || undefined })}
          />
          〜
          <Input
            type="date"
            aria-label="この日まで"
            className="w-36"
            min={search.from}
            value={search.until ?? ""}
            onChange={(event) => change({ until: event.target.value || undefined })}
          />
        </div>
        {Object.keys(search).length > 0 && (
          <Button variant="ghost" onClick={() => navigate({ search: {}, replace: true })}>
            条件を解除
          </Button>
        )}
      </div>
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>条件に合う記録はありません。</p>}
      {items.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead className="w-44 @max-md:w-32">日時</TableHead>
                <TableHead>操作</TableHead>
                {isAdmin && <TableHead className="w-1/4 @max-xl:hidden">操作した団体</TableHead>}
              </TableRow>
            </TableHeader>
            <TableBody>
              {items.map((log) => {
                const text = describeLog(log);
                return (
                  <TableRow key={log.id} className="relative">
                    <TableCell className="tabular-nums @max-md:whitespace-normal">
                      {log.occurredAt && formatDateTime(timestampDate(log.occurredAt))}
                    </TableCell>
                    <TableCell className="truncate @max-md:whitespace-normal" title={text}>
                      <Link
                        from={Route.fullPath}
                        to="/$year/audit/$id"
                        params={(prev) => ({ ...prev, id: log.id })}
                        className="underline decoration-border underline-offset-4 after:absolute after:inset-0"
                      >
                        {text}
                      </Link>
                    </TableCell>
                    {isAdmin && (
                      <TableCell className="truncate @max-xl:hidden" title={log.organizationName}>
                        {log.organizationName || (
                          <span className="text-muted-foreground">サーバー</span>
                        )}
                      </TableCell>
                    )}
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </Panel>
      )}
      {list.hasNextPage && (
        <Button
          variant="outline"
          className="self-start"
          disabled={list.isFetchingNextPage}
          onClick={() => list.fetchNextPage()}
        >
          続きを読み込む
        </Button>
      )}
    </>
  );
}
