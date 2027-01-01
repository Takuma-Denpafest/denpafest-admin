import { useMutation } from "@connectrpc/connect-query";
import { getRouteApi } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { NewContent } from "@/content/NewContent";
import { BoothService } from "@/gen/denpafest/admin/v1/booth_pb";
import { OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

const route = getRouteApi("/$year");

type Props = {
  /** 出展を持つ団体。決まっていなければ、出展がまだない団体から選ぶ。 */
  organizationId?: string;
};

export function NewBooth({ organizationId }: Props) {
  const isAdmin = useSession().data?.canManageOrganizations;
  const navigate = route.useNavigate();
  const create = useMutation(BoothService.method.createBooth);
  return (
    <NewContent
      title="出展を追加"
      nameLabel="出展の名前"
      nameField="name"
      organizationId={organizationId}
      canOwn={({ organization, booth }) =>
        !booth && organization?.type !== OrganizationType.NO_BOOTH
      }
      noCandidates="出展がまだない団体はありません。先に団体を登録してください。"
      onCreate={(draft) => create.mutateAsync(draft)}
      onCreated={async (id) => {
        // 団体の画面は、読み直すだけで編集に変わる。
        if (isAdmin) {
          await navigate({ to: "/$year/booths/$id", params: (prev) => ({ ...prev, id }) });
        }
      }}
    />
  );
}
