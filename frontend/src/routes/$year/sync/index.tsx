import { useInfiniteQuery } from "@connectrpc/connect-query";
import { createFileRoute } from "@tanstack/react-router";
import { describeInfo } from "@/api/errors";
import { PageTitle } from "@/components/PageTitle";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { SyncService } from "@/gen/denpafest/admin/v1/sync_pb";
import { publicationStatusLabels } from "@/sync/labels";
import { formatTimestamp, SyncOverview, useSyncStatus } from "@/sync/SyncOverview";
import { SyncSettings } from "@/sync/SyncSettings";

export const Route = createFileRoute("/$year/sync/")({ component: Sync });

function Sync() {
  const status = useSyncStatus();
  return (
    <>
      <PageTitle>同期</PageTitle>
      <SyncOverview />
      {status.data && <SyncSettings status={status.data} />}
      <History />
    </>
  );
}

function History() {
  const list = useInfiniteQuery(
    SyncService.method.listPublications,
    { pageToken: "" },
    {
      pageParamKey: "pageToken",
      getNextPageParam: ({ nextPageToken }) => nextPageToken || undefined,
      refetchInterval: 30_000,
    },
  );
  const items = list.data?.pages.flatMap((page) => page.items) ?? [];
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-lg font-semibold">公開の履歴</h2>
      <QueryStatus query={list} />
      {list.data && items.length === 0 && (
        <p className="text-muted-foreground">まだ公開していません。</p>
      )}
      {items.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead className="w-44 @max-md:w-32">日時</TableHead>
                <TableHead className="w-44 @max-xl:hidden">操作した団体</TableHead>
                <TableHead className="w-44 @max-3xl:hidden">同期先</TableHead>
                <TableHead>結果</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {items.map((item) => (
                <TableRow key={item.id} className="align-top">
                  <TableCell className="align-top tabular-nums @max-md:whitespace-normal">
                    {formatTimestamp(item.finishedAt ?? item.startedAt)}
                  </TableCell>
                  <TableCell
                    className="truncate align-top @max-xl:hidden"
                    title={item.organizationName}
                  >
                    {item.organizationName || <span className="text-muted-foreground">自動</span>}
                  </TableCell>
                  <TableCell
                    className="truncate align-top @max-3xl:hidden"
                    title={`${item.endpoint} ${item.bucket}`}
                  >
                    {item.bucket}
                  </TableCell>
                  <TableCell className="align-top whitespace-normal">
                    {item.failure ? (
                      <>
                        <span className="font-medium text-destructive">失敗</span>
                        <span className="block text-sm wrap-anywhere">
                          {describeInfo(item.failure)}
                        </span>
                      </>
                    ) : (
                      publicationStatusLabels[item.status]
                    )}
                  </TableCell>
                </TableRow>
              ))}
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
    </section>
  );
}
