import { useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { cn } from "cn";
import type { ReactNode } from "react";
import { ConfirmButton } from "@/components/ConfirmButton";
import { PageHeader } from "@/components/PageHeader";
import { buttonVariants } from "@/components/ui/button";
import { LiveState } from "@/gen/denpafest/admin/v1/content_pb";
import { liveStateLabels } from "./labels";

type Props = {
  title: string;
  /** 監査ログを絞り込む種類 */
  type: "karaoke" | "bus";
  liveState?: LiveState;
  /** 一緒に消えるもの */
  parts: string;
  /** 削除できないか、まだなければ渡さない */
  onDelete?: () => Promise<unknown>;
  children?: ReactNode;
};

/** 年度に1つだけのデータの、状態と、全体に対する操作 */
export function SingleHeader(props: Props) {
  const { title, type, liveState, parts, onDelete, children } = props;
  const client = useQueryClient();
  return (
    <>
      <PageHeader title={title}>
        <Link
          from="/$year"
          to="/$year/audit"
          search={{ type }}
          className={cn(buttonVariants({ variant: "outline" }))}
        >
          変更履歴
        </Link>
        {onDelete && (
          <ConfirmButton
            title={`${title}を削除しますか？`}
            description={`${parts}も一緒に削除します。監査ログから元に戻せます。`}
            action="削除"
            onConfirm={async () => {
              await onDelete();
              await client.invalidateQueries();
            }}
          >
            削除
          </ConfirmButton>
        )}
        {children}
      </PageHeader>
      {liveState !== undefined && liveState !== LiveState.UNSPECIFIED && (
        <p className="-mt-4 text-muted-foreground">{liveStateLabels[liveState]}</p>
      )}
    </>
  );
}
