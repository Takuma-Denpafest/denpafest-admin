import { type ErrorComponentProps, useRouter } from "@tanstack/react-router";
import { ErrorAlert } from "./ErrorAlert";
import { Page } from "./Page";

/** 画面を開く前の読み込みに失敗したとき */
export function LoadError({ error }: ErrorComponentProps) {
  const router = useRouter();
  return (
    <Page>
      <ErrorAlert error={error} onRetry={() => router.invalidate()} />
    </Page>
  );
}
