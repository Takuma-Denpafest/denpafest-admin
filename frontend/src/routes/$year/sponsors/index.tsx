import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { useState } from "react";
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
import { SponsorService } from "@/gen/denpafest/admin/v1/sponsor_pb";
import { NewSponsor } from "@/sponsor/NewSponsor";

export const Route = createFileRoute("/$year/sponsors/")({
  validateSearch: parseListSearch,
  component: SponsorList,
});

function SponsorList() {
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const list = useQuery(SponsorService.method.listSponsors);
  const [reordering, setReordering] = useState(false);
  const client = useQueryClient();
  const reorder = useMutation(SponsorService.method.reorderSponsors, {
    onSuccess: async () => {
      // 前の順番が一瞬見えないように、読み直してから一覧に戻る。
      await client.invalidateQueries();
      setReordering(false);
    },
    onError: () => client.invalidateQueries(),
  });
  const items = list.data?.items ?? [];
  const shown = items.filter(({ name, url, status }) => matches(search, [name, url], status));

  if (reordering) {
    return (
      <>
        <PageHeader title="協賛企業の並べ替え" />
        <Reorder
          // 追加や削除があったら、最新の一覧からやり直してもらう。
          key={items.map(({ id }) => id).join()}
          items={items.map(({ id, name }) => ({ id, name }))}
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
      <PageHeader title="協賛企業">
        {list.data?.canEdit && (
          <>
            {items.length > 1 && (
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
            <NewSponsor />
          </>
        )}
      </PageHeader>
      {items.length > 0 && (
        <ListFilters
          search={search}
          placeholder="企業名、サイトで検索"
          onChange={(search) => navigate({ search, replace: true })}
        />
      )}
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>協賛企業はまだありません。</p>}
      {items.length > 0 && shown.length === 0 && (
        <NoMatch noun="協賛企業" onClear={() => navigate({ search: {}, replace: true })} />
      )}
      {shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>企業名</TableHead>
                <TableHead className="@max-lg:hidden">企業サイト</TableHead>
                <TableHead className="w-24 @md:w-48">状態</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {shown.map(({ id, name, url, status, liveState }) => (
                <TableRow key={id} className="relative">
                  <TableCell className="truncate" title={name}>
                    <Link
                      from={Route.fullPath}
                      to="/$year/sponsors/$id"
                      params={(prev) => ({ ...prev, id })}
                      className="font-medium underline decoration-border underline-offset-4 after:absolute after:inset-0"
                    >
                      {name}
                    </Link>
                  </TableCell>
                  <TableCell className="truncate @max-lg:hidden" title={url}>
                    {url || <span className="text-muted-foreground">なし</span>}
                  </TableCell>
                  <TableCell>
                    <StatusCell status={status} liveState={liveState} />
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
