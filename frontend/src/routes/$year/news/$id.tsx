import { createFileRoute } from "@tanstack/react-router";
import { BackLink } from "@/components/BackLink";
import { NewsPage } from "@/news/NewsPage";

export const Route = createFileRoute("/$year/news/$id")({ component: NewsDetail });

function NewsDetail() {
  const { id } = Route.useParams();
  const navigate = Route.useNavigate();
  return (
    <>
      <BackLink from={Route.fullPath} to="/$year/news">
        お知らせの一覧に戻る
      </BackLink>
      <NewsPage id={id} onDeleted={() => navigate({ to: "/$year/news", ignoreBlocker: true })} />
    </>
  );
}
