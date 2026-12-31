import { createRootRoute, Link, Outlet } from "@tanstack/react-router";

export const Route = createRootRoute({
  component: () => (
    <main className="page">
      <Outlet />
    </main>
  ),
  notFoundComponent: () => (
    <>
      <h1>ページが見つかりません</h1>
      <p>
        <Link to="/">最初の画面に戻る</Link>
      </p>
    </>
  ),
});
