import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useState } from "react";
import { NewBooth } from "@/booth/NewBooth";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Reorder } from "@/components/Reorder";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { ListFilters, matches, NoMatch, parseListSearch, StatusCell } from "@/content/list";
import { BoothService } from "@/gen/denpafest/admin/v1/booth_pb";

export const Route = createFileRoute("/$year/booths/")({
  validateSearch: parseListSearch,
  component: BoothList,
});

/** 実行委員が使う、全団体の出展 */
function BoothList() {
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const list = useQuery(BoothService.method.listBooths);
  const [reordering, setReordering] = useState(false);
  const client = useQueryClient();
  const reorder = useMutation(BoothService.method.reorderBooths, {
    onSuccess: async () => {
      // 前の順番が一瞬見えないように、読み直してから一覧に戻る。
      await client.invalidateQueries();
      setReordering(false);
    },
    onError: () => client.invalidateQueries(),
  });

  const items = list.data?.items ?? [];
  const shown = items.filter(({ name, organizationName, locationName, status }) =>
    matches(search, [name, organizationName, locationName], status),
  );

  if (reordering) {
    return (
      <>
        <PageHeader title="出展の並べ替え" />
        <Reorder
          // 追加や削除があったら、最新の一覧からやり直してもらう。
          key={items.map(({ id }) => id).join()}
          items={items.map(({ id, name, organizationName }) => ({
            id,
            name,
            note: organizationName,
          }))}
          pending={reorder.isPending}
          error={reorder.error}
          onSave={(ids) => reorder.mutate({ ids })}
          onCancel={() => setReordering(false)}
        />
      </>
    );
  }

  return (
    <>
      <PageHeader title="出展">
        {list.data?.canReorder && items.length > 1 && (
          <Button
            variant="outline"
            onClick={() => {
              reorder.reset();
              setReordering(true);
            }}
          >
            並べ替え
          </Button>
        )}
        {list.data?.canCreate && <NewBooth />}
      </PageHeader>
      <ListFilters
        search={search}
        placeholder="出展、団体、場所で検索"
        onChange={(search) => navigate({ search, replace: true })}
      />
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>出展はまだありません。</p>}
      {items.length > 0 && shown.length === 0 && (
        <NoMatch noun="出展" onClear={() => navigate({ search: {}, replace: true })} />
      )}
      {shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>出展</TableHead>
                <TableHead className="@max-lg:hidden">団体</TableHead>
                <TableHead className="w-1/5 @max-2xl:hidden">場所</TableHead>
                <TableHead className="w-24 @md:w-48">状態</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map((booth) => (
                <TableRow key={booth.id} className="relative">
                  <TableCell className="truncate" title={booth.name}>
                    <Link
                      from={Route.fullPath}
                      to="/$year/booths/$id"
                      params={(prev) => ({ ...prev, id: booth.id })}
                      className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                    >
                      {booth.name}
                    </Link>
                  </TableCell>
                  <TableCell className="truncate @max-lg:hidden" title={booth.organizationName}>
                    {booth.organizationName}
                  </TableCell>
                  <TableCell className="truncate @max-2xl:hidden" title={booth.locationName}>
                    {booth.locationName || <span className="text-muted-foreground">未定</span>}
                  </TableCell>
                  <TableCell>
                    <StatusCell
                      status={booth.status}
                      liveState={booth.liveState}
                      missing={booth.missingSessions && "営業時間が未入力"}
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
