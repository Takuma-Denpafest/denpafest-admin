import type { UseQueryResult } from "@tanstack/react-query";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Skeleton } from "@/components/ui/skeleton";

type Props = {
  query: Pick<UseQueryResult, "isPending" | "isError" | "isFetching" | "error" | "refetch">;
  /** 読み込んだ後と同じくらいの大きさ */
  className?: string;
};

/** 読み込み中と、読み込みに失敗したときの表示 */
export function QueryStatus({ query, className = "h-64 w-full" }: Props) {
  if (query.isPending) return <Skeleton className={className} />;
  if (!query.isError) return null;
  return (
    <ErrorAlert error={query.error} onRetry={() => query.refetch()} retrying={query.isFetching} />
  );
}
