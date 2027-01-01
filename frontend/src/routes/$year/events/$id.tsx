import { createFileRoute } from "@tanstack/react-router";
import { BackLink } from "@/components/BackLink";
import { EventPage } from "@/event/EventPage";

export const Route = createFileRoute("/$year/events/$id")({ component: EventDetail });

function EventDetail() {
  const { id } = Route.useParams();
  const navigate = Route.useNavigate();
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/events">
        企画の一覧に戻る
      </BackLink>
      <EventPage id={id} onDeleted={() => navigate({ to: "/$year/events", ignoreBlocker: true })} />
    </>
  );
}
