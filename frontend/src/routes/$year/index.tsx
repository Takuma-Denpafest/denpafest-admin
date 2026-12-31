import { createFileRoute, Navigate } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

export const Route = createFileRoute("/$year/")({ component: Home });

/** その人が主に使う画面を開く。 */
function Home() {
  const { data } = useSession();
  if (!data?.organization) return null;
  if (data.canManageOrganizations)
    return <Navigate from={Route.fullPath} to="/$year/organizations" replace />;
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
