import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useDayName } from "@/content/fields";
import { ListFilters, matches, NoMatch, parseListSearch, StatusCell } from "@/content/list";
import { NewEvent } from "@/event/NewEvent";
import { EventService } from "@/gen/denpafest/admin/v1/event_pb";

export const Route = createFileRoute("/$year/events/")({
  validateSearch: parseListSearch,
  component: EventList,
});

/** 実行委員には全団体の、団体には自分の企画を出す。 */
function EventList() {
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const session = useSession().data;
  const isAdmin = session?.canManageOrganizations ?? false;
  const organizationId = isAdmin ? undefined : session?.organization?.id;
  const list = useQuery(EventService.method.listEvents, { organizationId });
  const dayName = useDayName();

  const items = list.data?.items ?? [];
  const shown = items.filter(({ title, organizationName, locationName, status }) =>
    matches(search, [title, organizationName, locationName], status),
  );
  return (
    <>
      <PageHeader title="企画">
        {list.data?.canCreate && <NewEvent organizationId={organizationId} />}
      </PageHeader>
      {isAdmin && (
        <ListFilters
          search={search}
          placeholder="企画、団体、場所で検索"
          onChange={(search) => navigate({ search, replace: true })}
        />
      )}
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>企画はまだありません。</p>}
      {items.length > 0 && shown.length === 0 && (
        <NoMatch noun="企画" onClear={() => navigate({ search: {}, replace: true })} />
      )}
      {shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>企画</TableHead>
                {isAdmin && <TableHead className="w-1/5 @max-3xl:hidden">団体</TableHead>}
                <TableHead className="w-60 @max-xl:hidden">日程</TableHead>
                <TableHead className="w-1/6 @max-4xl:hidden">場所</TableHead>
                <TableHead className="w-24 @md:w-44">状態</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map(({ id, title, sessions: [first, ...others], ...event }) => (
                <TableRow key={id} className="relative">
                  <TableCell className="truncate" title={title}>
                    <Link
                      from={Route.fullPath}
                      to="/$year/events/$id"
                      params={(prev) => ({ ...prev, id })}
                      className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                    >
                      {title}
                    </Link>
                  </TableCell>
                  {isAdmin && (
                    <TableCell className="truncate @max-3xl:hidden" title={event.organizationName}>
                      {event.organizationName}
                    </TableCell>
                  )}
                  <TableCell className="truncate tabular-nums @max-xl:hidden">
                    {first ? (
                      <>
                        {dayName(first.festivalDayId)} {first.startsAt}
                        {others.length > 0 && (
                          <span className="ml-2 text-muted-foreground">ほか{others.length}回</span>
                        )}
                      </>
                    ) : (
                      <span className="text-muted-foreground">未定</span>
                    )}
                  </TableCell>
                  <TableCell className="truncate @max-4xl:hidden" title={event.locationName}>
                    {event.locationName || <span className="text-muted-foreground">未定</span>}
                  </TableCell>
                  <TableCell>
                    <StatusCell status={event.status} liveState={event.liveState} />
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
