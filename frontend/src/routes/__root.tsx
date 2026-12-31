import type { Transport } from "@connectrpc/connect";
import type { QueryClient } from "@tanstack/react-query";
import { createRootRouteWithContext, Link, Outlet } from "@tanstack/react-router";

export const Route = createRootRouteWithContext<{
  queryClient: QueryClient;
  transport: Transport;
}>()({
  component: Outlet,
  notFoundComponent: () => (
    <main className="mx-auto flex max-w-5xl flex-col gap-4 px-6 py-8">
      <h1 className="text-2xl font-semibold">ページが見つかりません</h1>
      <Link to="/" className="underline underline-offset-4">
        最初の画面に戻る
      </Link>
    </main>
  ),
});
