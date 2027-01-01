import { timestampDate } from "@bufbuild/protobuf/wkt";
import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Badge } from "@/components/ui/badge";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { formatDateTime } from "@/content/dates";
import { ListFilters, matches, NoMatch, parseListSearch, StatusCell } from "@/content/list";
import { NewsService } from "@/gen/denpafest/admin/v1/news_pb";
import { NewNews } from "@/news/NewNews";

export const Route = createFileRoute("/$year/news/")({
  validateSearch: parseListSearch,
  component: NewsList,
});

/** 実行委員には全団体の、団体には自分のお知らせを出す。 */
function NewsList() {
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const session = useSession().data;
  const isAdmin = session?.canManageOrganizations ?? false;
  const own = session?.organization?.id;
  const organizationId = isAdmin ? undefined : own;
  const list = useQuery(NewsService.method.listNews, { organizationId });

  const items = list.data?.items ?? [];
  const shown = items.filter(({ title, organizationName, status }) =>
    matches(search, [title, organizationName], status),
  );
  return (
    <>
      <PageHeader title="お知らせ">
        {list.data?.canCreate && (
          <NewNews organizationId={organizationId} defaultOrganizationId={own} />
        )}
      </PageHeader>
      {isAdmin && (
        <ListFilters
          search={search}
          placeholder="見出し、団体で検索"
          onChange={(search) => navigate({ search, replace: true })}
        />
      )}
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>お知らせはまだありません。</p>}
      {items.length > 0 && shown.length === 0 && (
        <NoMatch noun="お知らせ" onClear={() => navigate({ search: {}, replace: true })} />
      )}
      {shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>見出し</TableHead>
                {isAdmin && <TableHead className="w-1/5 @max-2xl:hidden">団体</TableHead>}
                <TableHead className="w-44 @max-xl:hidden">作成日時</TableHead>
                <TableHead className="w-24 @md:w-44">状態</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map(({ id, title, ...news }) => (
                <TableRow key={id} className="relative">
                  <TableCell title={title}>
                    <div className="flex items-center gap-2">
                      <Link
                        from={Route.fullPath}
                        to="/$year/news/$id"
                        params={(prev) => ({ ...prev, id })}
                        className="truncate font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                      >
                        {title}
                      </Link>
                      {news.important && <Badge>重要</Badge>}
                    </div>
                  </TableCell>
                  {isAdmin && (
                    <TableCell className="truncate @max-2xl:hidden" title={news.organizationName}>
                      {news.organizationName}
                    </TableCell>
                  )}
                  <TableCell className="tabular-nums @max-xl:hidden">
                    {news.createdAt && formatDateTime(timestampDate(news.createdAt))}
                  </TableCell>
                  <TableCell>
                    <StatusCell
                      status={news.status}
                      liveState={news.liveState}
                      missing={news.missingBody && "本文が未入力"}
                    />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Panel>
      )}
    </>
  );
}
