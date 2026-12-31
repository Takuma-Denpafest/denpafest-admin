import { createFileRoute, Navigate } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { organizationTypeLabels } from "@/organization/labels";

export const Route = createFileRoute("/$year/")({ component: Home });

function Home() {
  const { data } = useSession();
  if (data?.canManageOrganizations)
    return <Navigate from={Route.fullPath} to="/$year/organizations" replace />;
  if (!data?.organization) return null;
  return (
    <>
      <PageTitle>{data.organization.name}</PageTitle>
      <dl className="grid grid-cols-[max-content_1fr] gap-x-8 gap-y-2">
        <dt className="text-muted-foreground">種類</dt>
        <dd>{organizationTypeLabels[data.organization.type]}</dd>
      </dl>
    </>
  );
}
