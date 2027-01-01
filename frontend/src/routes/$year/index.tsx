import { createFileRoute, Navigate } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { FestivalStatus } from "@/gen/denpafest/admin/v1/festival_pb";
import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";
import { Attention } from "@/home/Attention";
import { SyncOverview } from "@/sync/SyncOverview";

export const Route = createFileRoute("/$year/")({ component: Home });

/** 実行委員にはホームを、団体には主に使う画面を開く。 */
function Home() {
  const { data } = useSession();
  if (!data?.organization) return null;
  if (data.canManageOrganizations) {
    return <AdminHome closed={data.festival?.status === FestivalStatus.CLOSED} />;
  }
  if (data.organization.type !== OrganizationType.NO_BOOTH)
    return <Navigate from={Route.fullPath} to="/$year/booth" replace />;
  return <Navigate from={Route.fullPath} to="/$year/events" replace />;
}

function AdminHome({ closed }: { closed: boolean }) {
  return (
    <>
      <PageTitle>ホーム</PageTitle>
      {/* 確定した年度は変更できないので、対応するものもない。 */}
      {!closed && <Attention />}
      <SyncOverview linkToSettings />
    </>
  );
}
