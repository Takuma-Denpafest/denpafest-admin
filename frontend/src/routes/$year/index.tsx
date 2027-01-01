import { useQuery } from "@connectrpc/connect-query";
import { createFileRoute, Link, Navigate } from "@tanstack/react-router";
import { useSession } from "@/auth/session";
import { PageTitle } from "@/components/PageTitle";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { EventService } from "@/gen/denpafest/admin/v1/event_pb";
import { NewsService } from "@/gen/denpafest/admin/v1/news_pb";
import { OrganizationService, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";
import { isMissingBooth } from "@/organization/booth";
import { SyncOverview } from "@/sync/SyncOverview";

export const Route = createFileRoute("/$year/")({ component: Home });

/** 実行委員にはホームを、団体には主に使う画面を開く。 */
function Home() {
  const { data } = useSession();
  if (!data?.organization) return null;
  if (data.canManageOrganizations) return <AdminHome />;
  if (data.organization.type !== OrganizationType.NO_BOOTH)
    return <Navigate from={Route.fullPath} to="/$year/booth" replace />;
  return <Navigate from={Route.fullPath} to="/$year/events" replace />;
}

function AdminHome() {
  const items = useQuery(OrganizationService.method.listOrganizations).data?.items ?? [];
  const events = useQuery(EventService.method.listEvents).data?.items ?? [];
  const news = useQuery(NewsService.method.listNews).data?.items ?? [];
  const count = (items: { status?: PublishStatus }[]) =>
    items.filter(({ status }) => status === PublishStatus.DRAFT).length;
  const drafts = [
    { to: "/$year/booths", noun: "出展", count: count(items.flatMap(({ booth }) => booth ?? [])) },
    { to: "/$year/events", noun: "企画", count: count(events) },
    { to: "/$year/news", noun: "お知らせ", count: count(news) },
  ] as const;
  const missing = items.filter(isMissingBooth);
  return (
    <>
      <PageTitle>ホーム</PageTitle>
      <SyncOverview linkToSettings />
      {missing.length > 0 && (
        <p>
          <Link
            from={Route.fullPath}
            to="/$year/organizations"
            search={{ booth: "missing" }}
            className="underline underline-offset-4"
          >
            出展がまだない団体が{missing.length}件
          </Link>
          あります。
        </p>
      )}
      {drafts.map(
        ({ to, noun, count }) =>
          count > 0 && (
            <p key={to}>
              <Link
                from={Route.fullPath}
                to={to}
                search={{ status: "draft" }}
                className="underline underline-offset-4"
              >
                下書きのままの{noun}が{count}件
              </Link>
              あります。
            </p>
          ),
      )}
    </>
  );
}
