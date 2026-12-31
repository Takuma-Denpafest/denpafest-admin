import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link, Navigate } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { BoothService, PublishStatus } from "@/gen/denpafest/admin/v1/booth_pb";
import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";
import { SyncOverview } from "@/sync/SyncOverview";

export const Route = createFileRoute("/$year/")({ component: Home });

/** 実行委員にはホームを、団体には主に使う画面を開く。 */
function Home() {
  const { data } = useSession();
  if (!data?.organization) return null;
  if (data.canManageOrganizations) return <AdminHome />;
  if (data.organization.type !== OrganizationType.NO_BOOTH)
    return <Navigate from={Route.fullPath} to="/$year/booths" replace />;
  return (
    <Navigate
      from={Route.fullPath}
      to="/$year/organizations/$id"
      params={(prev) => ({ ...prev, id: data.organization?.id ?? "" })}
      replace
    />
  );
}

function AdminHome() {
  const booths = useQuery(BoothService.method.listBooths, { organizationId: "" }).data?.items ?? [];
  const drafts = booths.filter(({ status }) => status === PublishStatus.DRAFT);
  return (
    <>
      <PageTitle>ホーム</PageTitle>
      <SyncOverview linkToSettings />
      {drafts.length > 0 && (
        <p>
          <Link
            from={Route.fullPath}
            to="/$year/booths"
            search={{ status: "draft" }}
            className="underline underline-offset-4"
          >
            下書きのままの出展が{drafts.length}件
          </Link>
          あります。
        </p>
      )}
    </>
  );
}
