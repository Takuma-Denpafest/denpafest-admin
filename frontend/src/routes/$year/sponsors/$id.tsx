import { createFileRoute } from "@tanstack/react-router";
import { BackLink } from "@/components/BackLink";
import { SponsorPage } from "@/sponsor/SponsorPage";

export const Route = createFileRoute("/$year/sponsors/$id")({ component: SponsorDetail });

function SponsorDetail() {
  const { id } = Route.useParams();
  const navigate = Route.useNavigate();
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/sponsors">
        協賛企業の一覧に戻る
      </BackLink>
      <SponsorPage
        id={id}
        onDeleted={() => navigate({ to: "/$year/sponsors", ignoreBlocker: true })}
      />
    </>
  );
}
