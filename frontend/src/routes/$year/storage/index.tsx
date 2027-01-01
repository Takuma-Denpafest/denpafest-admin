import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { ConfirmButton } from "@/components/ConfirmButton";
import { PageTitle } from "@/components/PageTitle";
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
import {
  type GetImageUsageResponse,
  type ImageTotal,
  StorageService,
} from "@/gen/denpafest/admin/v1/storage_pb";
import { formatSize } from "@/storage/size";

export const Route = createFileRoute("/$year/storage/")({ component: Storage });

function Storage() {
  const usage = useQuery(StorageService.method.getImageUsage);
  return (
    <>
      <PageTitle>ストレージ</PageTitle>
      <QueryStatus query={usage} />
      {usage.data && <ImageUsage usage={usage.data} />}
    </>
  );
}

function ImageUsage({ usage }: { usage: GetImageUsageResponse }) {
  const { used, recent, expired, pastYears, retentionDays } = usage;
  const client = useQueryClient();
  const remove = useMutation(StorageService.method.deleteUnusedImages, {
    onSettled: () => client.invalidateQueries(),
  });
  const count = (expired?.count ?? 0) + (pastYears?.count ?? 0);
  const size = (expired?.size ?? 0n) + (pastYears?.size ?? 0n);

  return (
    <>
      <section className="flex flex-col gap-3">
        <div className="flex min-h-9 flex-wrap items-center gap-3">
          <h2 className="mr-auto text-lg font-semibold">削除できる写真</h2>
          <span role="status" className="text-sm text-muted-foreground">
            {remove.data && `${remove.data.deleted?.count ?? 0}枚を削除しました`}
          </span>
          {count > 0 && (
            <ConfirmButton
              title={`使われていない写真${count}枚（${formatSize(size)}）を削除しますか？`}
              description="削除した写真は、変更を元に戻しても戻りません。公開中のサイトの写真は変わりません。"
              action={`${count}枚を削除`}
              onConfirm={() => remove.mutateAsync({})}
            >
              {count}枚を削除
            </ConfirmButton>
          )}
        </div>
        <Totals
          rows={[
            [`外してから${retentionDays}日が過ぎた写真`, expired],
            ["過去の年度の使われていない写真", pastYears],
          ]}
        />
      </section>
      <section className="flex flex-col gap-3">
        <h2 className="text-lg font-semibold">残す写真</h2>
        <Totals
          rows={[
            ["使用中の写真", used],
            [`外してから${retentionDays}日以内の写真`, recent],
          ]}
        />
      </section>
    </>
  );
}

function Totals({ rows }: { rows: [string, ImageTotal | undefined][] }) {
  return (
    <Panel>
      <Table className="table-fixed">
        <TableHeader>
          <TableRow>
            <TableHead>種類</TableHead>
            <TableHead className="w-24 text-right @max-md:w-20">枚数</TableHead>
            <TableHead className="w-28 text-right @max-md:w-24">容量</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map(([label, total]) => (
            <TableRow key={label}>
              <TableCell className="whitespace-normal">{label}</TableCell>
              <TableCell className="text-right tabular-nums">{total?.count ?? 0}枚</TableCell>
              <TableCell className="text-right tabular-nums">
                {formatSize(total?.size ?? 0n)}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Panel>
  );
}
