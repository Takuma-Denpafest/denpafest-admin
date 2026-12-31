import { useQuery } from "@connectrpc/connect-query";
import { StatusService } from "../gen/denpafest/admin/v1/status_pb";

export function StatusView() {
  const status = useQuery(StatusService.method.getStatus, {}, { retry: false });
  const festival = status.data?.publishedFestival;

  return (
    <>
      <h1>電波祭 管理</h1>
      {status.isPending && <p role="status">読み込み中</p>}
      {status.isError && (
        <div role="alert">
          <p>サーバーまたはデータベースにつながりません。時間をおいて再試行してください。</p>
          <button type="button" disabled={status.isFetching} onClick={() => status.refetch()}>
            再試行
          </button>
        </div>
      )}
      {status.isSuccess && (
        <dl>
          <dt>公開中の年度</dt>
          <dd>{festival ? `${festival.year}年 ${festival.name}` : "まだありません"}</dd>
          <dt>サーバーの版</dt>
          <dd>{status.data.serverVersion}</dd>
        </dl>
      )}
    </>
  );
}
