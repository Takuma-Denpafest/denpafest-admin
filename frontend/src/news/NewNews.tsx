import { useMutation } from "@connectrpc/connect-query";
import { getRouteApi } from "@tanstack/react-router";
import { NewContent } from "@/content/NewContent";
import { NewsService } from "@/gen/denpafest/admin/v1/news_pb";

const route = getRouteApi("/$year");

type Props = {
  organizationId?: string;
  /** 団体を選ぶときに、初めに選んでおく団体 */
  defaultOrganizationId?: string;
};

export function NewNews({ organizationId, defaultOrganizationId }: Props) {
  const navigate = route.useNavigate();
  const create = useMutation(NewsService.method.createNews);
  return (
    <NewContent
      title="お知らせを追加"
      nameLabel="見出し"
      nameField="title"
      organizationId={organizationId}
      defaultOrganizationId={defaultOrganizationId}
      onCreate={({ name, ...draft }) => create.mutateAsync({ ...draft, title: name })}
      onCreated={(id) => navigate({ to: "/$year/news/$id", params: (prev) => ({ ...prev, id }) })}
    />
  );
}
