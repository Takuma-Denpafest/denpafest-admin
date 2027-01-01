import { useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { cn } from "cn";
import type { ReactNode } from "react";
import { useSession } from "@/auth/session";
import { ConfirmButton } from "@/components/ConfirmButton";
import { PageHeader } from "@/components/PageHeader";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { type LiveState, PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { liveStateLabels } from "./labels";

type Props = {
  id: string;
  name: string;
  status: PublishStatus;
  liveState: LiveState;
  /** 団体が持たないデータなら渡さない */
  organization?: { id: string; name: string };
  /** 名前の下に添えるもの */
  details?: ReactNode;
  /** 削除できないときは渡さない */
  deletion?: {
    /** 一緒に消えるもの。「営業時間、写真、メニュー」など */
    parts?: string;
    onDelete: () => Promise<unknown>;
    onDeleted: () => Promise<unknown>;
  };
};

/** 出展、企画、お知らせ、協賛企業の、名前と状態と、全体に対する操作 */
export function ContentHeader(props: Props) {
  const { id, name, status, liveState, organization, details, deletion } = props;
  const session = useSession().data;
  const client = useQueryClient();
  return (
    <>
      <PageHeader
        title={
          <span className="flex flex-wrap items-center gap-3">
            {name}
            {status === PublishStatus.DRAFT && <Badge variant="outline">下書き</Badge>}
          </span>
        }
      >
        <Link
          from="/$year"
          to="/$year/audit"
          search={{ entity: id }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          変更履歴
        </Link>
        {deletion && (
          <ConfirmButton
            title={`「${name}」を削除しますか？`}
            description={`${deletion.parts ? `${deletion.parts}も一緒に削除します。` : ""}${
              session?.canViewAuditLogs
                ? "監査ログから元に戻せます。"
                : "変更履歴から元に戻せます。"
            }`}
            action="削除"
            onConfirm={async () => {
              await deletion.onDelete();
              await deletion.onDeleted();
              await client.invalidateQueries();
            }}
          >
            削除
          </ConfirmButton>
        )}
      </PageHeader>
      <div className="-mt-4 flex flex-wrap gap-x-6 text-muted-foreground empty:hidden">
        {organization && session?.canManageOrganizations && (
          <Link
            from="/$year"
            to="/$year/organizations/$id"
            params={(prev) => ({ ...prev, id: organization.id })}
            className="underline underline-offset-4"
          >
            {organization.name}
          </Link>
        )}
        {status === PublishStatus.PUBLISHED && <span>{liveStateLabels[liveState]}</span>}
        {details}
      </div>
    </>
  );
}
