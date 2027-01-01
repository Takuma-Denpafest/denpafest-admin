import { Code, ConnectError } from "@connectrpc/connect";
import { TransportProvider } from "@connectrpc/connect-query";
import { createFileRoute, notFound, Outlet } from "@tanstack/react-router";
import { transportFor } from "@/api/client";
import { SessionExpiredDialog } from "@/auth/SessionExpiredDialog";
import { loadSession, useSession } from "@/auth/session";
import { AppSidebar } from "@/components/AppSidebar";
import { LoadError } from "@/components/LoadError";
import { Page } from "@/components/Page";
import { SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { Skeleton } from "@/components/ui/skeleton";
import { ToastProvider } from "@/components/ui/toast";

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

/** ログインが必要な画面の共通部分 */
function AppLayout() {
  const session = useSession();
  if (!session.data) return null;

  return (
    <ToastProvider>
      <SidebarProvider>
        <div className="print:hidden">
          <AppSidebar />
        </div>
        <div className="min-w-0 flex-1">
          <header className="flex items-center gap-2 border-b px-4 py-2 md:hidden print:hidden">
            <SidebarTrigger />
            <span className="truncate text-sm font-medium">{session.data.festival?.name}</span>
          </header>
          <Page>
            <Outlet />
          </Page>
        </div>
        <SessionExpiredDialog />
      </SidebarProvider>
    </ToastProvider>
  );
}
