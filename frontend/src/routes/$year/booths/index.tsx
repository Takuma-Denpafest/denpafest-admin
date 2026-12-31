import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { cn } from "cn";
import { useState } from "react";
import { useSession } from "@/auth/session";
import { PageHeader } from "@/components/PageHeader";
import { Panel } from "@/components/Panel";
import { QueryStatus } from "@/components/QueryStatus";
import { Reorder } from "@/components/Reorder";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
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
import { BoothService, PublishStatus } from "@/gen/denpafest/admin/v1/booth_pb";

const statuses = { draft: PublishStatus.DRAFT, published: PublishStatus.PUBLISHED };

type Search = { q?: string; status?: keyof typeof statuses };

export const Route = createFileRoute("/$year/booths/")({
  validateSearch: ({ q, status }): Search => ({
    ...(typeof q === "string" && q && { q }),
    ...((status === "draft" || status === "published") && { status }),
  }),
  component: BoothList,
});

function BoothList() {
  const { q = "", status } = Route.useSearch();
  const navigate = Route.useNavigate();
  const session = useSession().data;
  const isAdmin = session?.canManageOrganizations;
  const list = useQuery(BoothService.method.listBooths, {
    organizationId: isAdmin ? "" : session?.organization?.id,
  });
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
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const shown = items.filter(({ name, organizationName, locationName, status: own }) => {
    const text = `${name}\n${organizationName}\n${locationName}`.toLowerCase();
    return words.every((word) => text.includes(word)) && (!status || own === statuses[status]);
  });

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
        {list.data?.canCreate && (
          <Link from={Route.fullPath} to="/$year/booths/new" className={cn(buttonVariants())}>
            出展を追加
          </Link>
        )}
      </PageHeader>
      {isAdmin && (
        <div className="flex flex-wrap gap-3">
          <Input
            type="search"
            aria-label="出展、団体、場所で検索"
            placeholder="出展、団体、場所で検索"
            className="max-w-xs"
            value={q}
            onChange={(event) =>
              navigate({
                search: (prev) => ({ ...prev, q: event.target.value || undefined }),
                replace: true,
              })
            }
          />
          <NativeSelect
            aria-label="状態で絞り込み"
            value={status ?? ""}
            onChange={(event) =>
              navigate({
                search: (prev) => ({
                  ...prev,
                  status: (event.target.value || undefined) as Search["status"],
                }),
                replace: true,
              })
            }
          >
            <NativeSelectOption value="">すべての状態</NativeSelectOption>
            <NativeSelectOption value="draft">下書き</NativeSelectOption>
            <NativeSelectOption value="published">公開</NativeSelectOption>
          </NativeSelect>
        </div>
      )}
      <QueryStatus query={list} />
      {list.data && items.length === 0 && <p>出展はまだありません。</p>}
      {items.length > 0 && shown.length === 0 && (
        <div className="flex flex-col items-start gap-3">
          <p>条件に合う出展はありません。</p>
          <Button variant="outline" onClick={() => navigate({ search: {}, replace: true })}>
            条件を解除
          </Button>
        </div>
      )}
      {shown.length > 0 && (
        <Panel>
          <Table className="table-fixed">
            <TableHeader>
              <TableRow>
                <TableHead>出展</TableHead>
                {isAdmin && <TableHead className="max-sm:hidden">団体</TableHead>}
                <TableHead className="w-1/5 max-sm:hidden">場所</TableHead>
                <TableHead className="w-24 sm:w-48">状態</TableHead>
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
                  {isAdmin && (
                    <TableCell className="truncate max-sm:hidden" title={booth.organizationName}>
                      {booth.organizationName}
                    </TableCell>
                  )}
                  <TableCell className="truncate max-sm:hidden" title={booth.locationName}>
                    {booth.locationName || <span className="text-muted-foreground">未定</span>}
                  </TableCell>
                  <TableCell>
                    {booth.status === PublishStatus.DRAFT ? (
                      <div className="flex items-center gap-2">
                        <Badge variant="outline">下書き</Badge>
                        {booth.missingSessions && (
                          <span className="text-sm text-muted-foreground max-sm:hidden">
                            営業時間が未入力
                          </span>
                        )}
                      </div>
                    ) : (
                      "公開"
                    )}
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
