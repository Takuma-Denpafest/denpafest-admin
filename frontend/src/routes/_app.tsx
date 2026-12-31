import { createQueryOptions, useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import {
  createFileRoute,
  type ErrorComponentProps,
  Link,
  Outlet,
  redirect,
  useRouter,
} from "@tanstack/react-router";
import { describeError } from "@/api/errors";
import { SessionExpiredDialog } from "@/auth/SessionExpiredDialog";
import { useSession } from "@/auth/session";
import { ErrorAlert } from "@/components/ErrorAlert";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";

export const Route = createFileRoute("/_app")({
  beforeLoad: async ({ context: { queryClient, transport }, location }) => {
    try {
      await queryClient.ensureQueryData(
        createQueryOptions(AuthService.method.getSession, {}, { transport }),
      );
    } catch (error) {
      if (!describeError(error).notLoggedIn) throw error;
      const next = location.href;
      throw redirect({ to: "/login", search: next === "/" ? {} : { next }, replace: true });
    }
  },
  pendingComponent: () => (
    <Page>
      <Skeleton className="h-8 w-60" />
    </Page>
  ),
  errorComponent: LoadError,
  component: AppLayout,
});

function LoadError({ error }: ErrorComponentProps) {
  const router = useRouter();
  return (
    <Page>
      <ErrorAlert error={error} onRetry={() => router.invalidate()} />
    </Page>
  );
}

/** ログインが必要な画面の共通部分 */
function AppLayout() {
  const session = useSession();
  if (!session.data) return null;

  return (
    <>
      <header className="border-b print:hidden">
        <div className="mx-auto flex max-w-5xl items-center gap-6 px-6 py-3">
          <Link to="/" className="font-semibold whitespace-nowrap">
            {session.data.festivalName}
          </Link>
          {session.data.canManageOrganizations && (
            <nav>
              <Link
                to="/organizations"
                className="whitespace-nowrap text-sm text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground"
              >
                団体
              </Link>
            </nav>
          )}
          <span className="ml-auto truncate text-sm">{session.data.organization?.name}</span>
          <LogoutButton />
        </div>
      </header>
      <Page>
        <Outlet />
      </Page>
      <SessionExpiredDialog />
    </>
  );
}

function Page({ children }: { children: React.ReactNode }) {
  return (
    <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8 print:max-w-none print:p-0">
      {children}
    </main>
  );
}

function LogoutButton() {
  const client = useQueryClient();
  const navigate = Route.useNavigate();
  const logout = useMutation(AuthService.method.logout, {
    onSuccess: async () => {
      await navigate({ to: "/login" });
      // 次にログインした人へ、前の人のデータを見せない。
      client.clear();
    },
  });
  return (
    <Button variant="ghost" size="sm" disabled={logout.isPending} onClick={() => logout.mutate({})}>
      {logout.isError ? "ログアウトを再試行" : "ログアウト"}
    </Button>
  );
}
