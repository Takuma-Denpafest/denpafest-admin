import { createFileRoute } from "@tanstack/react-router";
import { BoothPage } from "@/booth/BoothPage";
import { BackLink } from "@/components/BackLink";

export const Route = createFileRoute("/$year/booths/$id")({ component: BoothDetail });

function BoothDetail() {
  const { id } = Route.useParams();
  const navigate = Route.useNavigate();
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/booths">
        出展の一覧に戻る
      </BackLink>
      <BoothPage id={id} onDeleted={() => navigate({ to: "/$year/booths", ignoreBlocker: true })} />
    </>
  );
}
