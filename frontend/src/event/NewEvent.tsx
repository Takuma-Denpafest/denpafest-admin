import { useMutation } from "@connectrpc/connect-query";
import { getRouteApi } from "@tanstack/react-router";
import { NewContent } from "@/content/NewContent";
import { EventService } from "@/gen/denpafest/admin/v1/event_pb";

const route = getRouteApi("/$year");

/** `organizationId` がなければ、団体も選んでもらう。 */
export function NewEvent({ organizationId }: { organizationId?: string }) {
  const navigate = route.useNavigate();
  const create = useMutation(EventService.method.createEvent);
  return (
    <NewContent
      title="企画を追加"
      nameLabel="企画名"
      nameField="title"
      organizationId={organizationId}
      onCreate={({ name, ...draft }) => create.mutateAsync({ ...draft, title: name })}
      onCreated={(id) => navigate({ to: "/$year/events/$id", params: (prev) => ({ ...prev, id }) })}
    />
  );
}
