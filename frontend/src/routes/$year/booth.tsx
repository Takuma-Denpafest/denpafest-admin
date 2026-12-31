import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { BoothPage } from "@/booth/BoothPage";
import { NewBooth } from "@/booth/NewBooth";
import { PageHeader } from "@/components/PageHeader";
import { QueryStatus } from "@/components/QueryStatus";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";

export const Route = createFileRoute("/$year/booth")({ component: OwnBooth });

/** ログインした団体の出展。1つだけなので、一覧を挟まずに開く。 */
function OwnBooth() {
  const id = useSession().data?.organization?.id;
  const organization = useQuery(OrganizationService.method.getOrganization, { id });
  if (!organization.data) return <QueryStatus query={organization} />;
  const { booth, canCreateBooth } = organization.data;
  // 削除した後に読み直すと、追加する画面に変わる。
  if (booth) return <BoothPage id={booth.id} onDeleted={organization.refetch} />;
  return (
    <>
      <PageHeader title="出展" />
      <p>出展はまだありません。</p>
      {id && canCreateBooth && (
        <div>
          <NewBooth organizationId={id} />
        </div>
      )}
    </>
  );
}
