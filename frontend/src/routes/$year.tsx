import { Code, ConnectError } from "@connectrpc/connect";
import { TransportProvider, useMutation } from "@connectrpc/connect-query";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link, notFound, Outlet } from "@tanstack/react-router";
import { transportFor } from "@/api/client";
import { SessionExpiredDialog } from "@/auth/SessionExpiredDialog";
import { loadSession, useSession } from "@/auth/session";
import { LoadError } from "@/components/LoadError";
import { Page } from "@/components/Page";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { festivalStatusLabels } from "@/festival/labels";
import { AuthService } from "@/gen/denpafest/admin/v1/auth_pb";
import { FestivalStatus } from "@/gen/denpafest/admin/v1/festival_pb";

export const Route = createFileRoute("/$year")({
  beforeLoad: async ({ context: { queryClient }, params: { year }, location }) => {
    if (!/^\d{4}$/.test(year)) throw notFound();
    try {
      await loadSession(queryClient, transportFor(year), location.href);
    } catch (error) {
      if (error instanceof ConnectError && error.code === Code.NotFound) throw notFound();
      throw error;
    }
  },
  pendingComponent: () => (
    <Page>
      <Skeleton className="h-8 w-60" />
    </Page>
  ),
  errorComponent: LoadError,
  component: YearLayout,
});

/** この中の画面は、URLの年度のデータだけを読み書きする。 */
function YearLayout() {
  const { year } = Route.useParams();
  return (
    <TransportProvider transport={transportFor(year)}>
      <AppLayout />
    </TransportProvider>
  );
}

const navLink =
  "whitespace-nowrap text-sm text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground";

/** ログインが必要な画面の共通部分 */
function AppLayout() {
  const session = useSession();
  if (!session.data) return null;
  const { festival } = session.data;

  return (
    <>
      <header className="border-b print:hidden">
        <div className="mx-auto flex max-w-5xl items-center gap-4 px-6 py-3">
          <Link
            from={Route.fullPath}
            to="/$year"
            className="truncate font-semibold"
            title={festival?.name}
          >
            {festival?.name}
          </Link>
          {festival && festival.status !== FestivalStatus.PUBLISHED && (
            <Badge variant="outline">{festivalStatusLabels[festival.status]}</Badge>
          )}
          {session.data.canManageOrganizations && (
            <nav className="flex gap-4">
              <Link from={Route.fullPath} to="/$year/organizations" className={navLink}>
                団体
              </Link>
              <Link from={Route.fullPath} to="/$year/festivals" className={navLink}>
                年度
              </Link>
            </nav>
          )}
          <span className="ml-auto truncate text-sm max-sm:hidden">
            {session.data.organization?.name}
          </span>
          <div className="max-sm:ml-auto">
            <LogoutButton />
          </div>
        </div>
      </header>
      <Page>
        <Outlet />
      </Page>
      <SessionExpiredDialog />
    </>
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
