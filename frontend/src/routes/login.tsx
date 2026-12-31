import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, useRouter } from "@tanstack/react-router";
import { LoginForm } from "@/auth/LoginForm";

export const Route = createFileRoute("/login")({
  validateSearch: (search): { next?: string } => {
    // ほかのサイトへ飛ばされないよう、このアプリの中の場所だけを受け取る。
    const next = search.next;
    return typeof next === "string" && /^\/(?![/\\])/.test(next) ? { next } : {};
  },
  component: LoginPage,
});

function LoginPage() {
  const { next = "/" } = Route.useSearch();
  const router = useRouter();
  const client = useQueryClient();

  async function onSuccess() {
    client.clear();
    router.history.replace(next);
  }

  return (
    <main className="mx-auto flex max-w-sm flex-col gap-6 px-6 pt-24">
      <h1 className="text-2xl font-semibold">電波祭 管理</h1>
      <LoginForm onSuccess={onSuccess} />
    </main>
  );
}
