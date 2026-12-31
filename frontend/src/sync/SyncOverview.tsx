import { type Timestamp, timestampDate } from "@bufbuild/protobuf/wkt";
import { useMutation, useQuery } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { getRouteApi, Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { describeInfo } from "@/api/errors";
import { ErrorAlert } from "@/components/ErrorAlert";
import { FormSection } from "@/components/FormSection";
import { QueryStatus } from "@/components/QueryStatus";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { formatDateTime } from "@/content/dates";
import {
  type GetSyncStatusResponse,
  type Publication,
  Publication_Status as Status,
  SyncService,
} from "@/gen/denpafest/admin/v1/sync_pb";
import { describeChange } from "./labels";

const route = getRouteApi("/$year");
const MAX_NAMES = 10;

export function useSyncStatus() {
  // 自動の同期の結果を、開いたままでも見られるようにする。
  return useQuery(SyncService.method.getSyncStatus, {}, { refetchInterval: 30_000 });
}

/** 前回と次回の同期、未公開の変更、失敗の原因 */
export function SyncOverview({ linkToSettings }: { linkToSettings?: boolean }) {
  const status = useSyncStatus();
  const { data } = status;
  return (
    <FormSection title="公開の状態">
      {data ? (
        <Overview status={data} linkToSettings={linkToSettings} />
      ) : (
        <QueryStatus query={status} className="h-48 w-full" />
      )}
    </FormSection>
  );
}

type OverviewProps = { status: GetSyncStatusResponse; linkToSettings?: boolean };

function Overview({ status, linkToSettings }: OverviewProps) {
  const { year } = route.useParams();
  const { festival, settings, latest, lastSuccess, nextRunAt, changes, needsPublish } = status;
  const client = useQueryClient();
  const publish = useMutation(SyncService.method.publishNow, {
    onSettled: () => client.invalidateQueries(),
  });

  const blocked = !festival ? (
    <>
      公開中の年度がありません。
      <Link to="/$year/festivals" params={{ year }} className="underline underline-offset-4">
        年度の一覧
      </Link>
      で、公開する年度を選んでください。
    </>
  ) : !settings?.endpoint ? (
    <>
      同期先が設定されていないので、自動で公開されません。
      {linkToSettings && (
        <Link to="/$year/sync" params={{ year }} className="underline underline-offset-4">
          同期先を設定
        </Link>
      )}
    </>
  ) : undefined;

  return (
    <>
      {blocked && (
        <Alert>
          <AlertDescription className="block">{blocked}</AlertDescription>
        </Alert>
      )}
      {latest?.status === Status.FAILED && <Failure publication={latest} />}
      <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-2">
        {festival && (
          <Item label="公開中の年度">
            {festival.year}年 {festival.name}
          </Item>
        )}
        {settings?.endpoint && <Item label="同期先">{settings.bucket}</Item>}
        <Item label="前回の公開">
          {lastSuccess ? formatTimestamp(lastSuccess.finishedAt) : "まだありません"}
        </Item>
        {!blocked && nextRunAt && <Item label="次の同期">{formatTimestamp(nextRunAt)}</Item>}
      </dl>
      {festival && (
        <div className="flex flex-col gap-2">
          <h3 className="font-medium">まだ公開していない変更</h3>
          {changes.length > 0 ? (
            <ul className="flex flex-col gap-1">
              {changes.map((change) => (
                <li
                  key={`${change.document} ${change.kind}`}
                  className="grid gap-x-8 sm:grid-cols-[11rem_1fr]"
                >
                  <span>{describeChange(change)}</span>
                  <span className="wrap-anywhere text-muted-foreground">
                    {listNames(change.names)}
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-muted-foreground">
              {needsPublish && latest
                ? "ありませんが、次の同期ですべて送り直します。"
                : "ありません。"}
            </p>
          )}
        </div>
      )}
      {!!publish.error && <ErrorAlert error={publish.error} />}
      {!blocked && (
        <div className="flex flex-wrap items-center gap-3">
          <Button disabled={!needsPublish || publish.isPending} onClick={() => publish.mutate({})}>
            今すぐ公開
          </Button>
          <span role="status" className="text-sm text-muted-foreground">
            {publish.isPending && "公開しています"}
            {publish.data?.publication?.status === Status.SUCCEEDED &&
              !needsPublish &&
              "公開しました"}
          </span>
        </div>
      )}
    </>
  );
}

function Failure({ publication }: { publication: Publication }) {
  const { startedAt, finishedAt, failure } = publication;
  const [first, last] = [formatTimestamp(startedAt), formatTimestamp(finishedAt)];
  return (
    <Alert variant="destructive">
      <AlertDescription className="block">
        {first === last
          ? `${last}の公開に失敗しました。`
          : `${first}から公開に失敗しています（最後は${last}）。`}
        {failure && describeInfo(failure)}
      </AlertDescription>
    </Alert>
  );
}

function Item({ label, children }: { label: string; children: ReactNode }) {
  return (
    <>
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="wrap-anywhere">{children}</dd>
    </>
  );
}

export function formatTimestamp(timestamp?: Timestamp) {
  return timestamp ? formatDateTime(timestampDate(timestamp)) : "";
}

function listNames(names: string[]) {
  const shown = names.slice(0, MAX_NAMES).join("、");
  return names.length > MAX_NAMES ? `${shown} ほか${names.length - MAX_NAMES}件` : shown;
}
