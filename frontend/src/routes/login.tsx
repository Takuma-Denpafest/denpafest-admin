import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, useRouter } from "@tanstack/react-router";
import { LoginForm } from "@/auth/LoginForm";
import { PageTitle } from "@/components/PageTitle";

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
    <main className="mx-auto flex max-w-md flex-col items-center gap-8 px-6 pt-24">
      <PageTitle>電波祭 管理</PageTitle>
      <div className="w-full rounded-2xl border bg-card p-6">
        <LoginForm onSuccess={onSuccess} />
      </div>
    </main>
  );
}
