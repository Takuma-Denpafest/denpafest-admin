import { useQuery } from "@connectrpc/connect-query";
import { Link, type LinkProps } from "@tanstack/react-router";
import { cn } from "cn";
import { ChevronRightIcon, CircleAlertIcon, type LucideIcon, PencilLineIcon } from "lucide-react";
import { QueryStatus } from "@/components/QueryStatus";
import { formatDay } from "@/content/dates";
import { PublishStatus } from "@/gen/denpafest/admin/v1/content_pb";
import { EventService } from "@/gen/denpafest/admin/v1/event_pb";
import { FestivalDayService } from "@/gen/denpafest/admin/v1/festival_day_pb";
import { NewsService } from "@/gen/denpafest/admin/v1/news_pb";
import { OrganizationService } from "@/gen/denpafest/admin/v1/organization_pb";
import { SponsorService } from "@/gen/denpafest/admin/v1/sponsor_pb";
import { isMissingBooth } from "@/organization/booth";

/** 実行委員が確かめて、対応するもの。押すと、その一覧を開く。 */
export function Attention() {
  const organizations = useQuery(OrganizationService.method.listOrganizations);
  const events = useQuery(EventService.method.listEvents);
  const news = useQuery(NewsService.method.listNews);
  const days = useQuery(FestivalDayService.method.listFestivalDays);
  const sponsors = useQuery(SponsorService.method.listSponsors);
  const queries = [organizations, events, news, days, sponsors];
  // 一部だけを見て「なし」と出さないように、すべてそろうまで待つ。
  const waiting = queries.find(({ isError }) => isError) ?? queries.find(({ data }) => !data);

  const items = organizations.data?.items ?? [];
  const isDraft = ({ status }: { status: PublishStatus }) => status === PublishStatus.DRAFT;
  const draft = { search: { status: "draft" }, icon: PencilLineIcon } as const;
  const rows: RowProps[] = [
    {
      to: "/$year/organizations",
      search: { booth: "missing" },
      icon: CircleAlertIcon,
      warning: true,
      label: "出展がまだない団体",
      names: items.filter(isMissingBooth).map(({ organization }) => organization?.name ?? ""),
    },
    {
      to: "/$year/days",
      icon: CircleAlertIcon,
      warning: true,
      label: "タイムテーブルが未入力の開催日",
      names: (days.data?.items ?? [])
        .flatMap(({ content }) => content ?? [])
        .filter(({ timetable }) => timetable.length === 0)
        .map(({ date }) => formatDay(date)),
    },
    {
      ...draft,
      to: "/$year/booths",
      label: "下書きのままの出展",
      names: items
        .flatMap(({ booth }) => booth ?? [])
        .filter(isDraft)
        .map(({ name }) => name),
    },
    {
      ...draft,
      to: "/$year/events",
      label: "下書きのままの企画",
      names: (events.data?.items ?? []).filter(isDraft).map(({ title }) => title),
    },
    {
      ...draft,
      to: "/$year/news",
      label: "下書きのままのお知らせ",
      names: (news.data?.items ?? []).filter(isDraft).map(({ title }) => title),
    },
    {
      ...draft,
      to: "/$year/sponsors",
      label: "下書きのままの協賛企業",
      names: (sponsors.data?.items ?? []).filter(isDraft).map(({ name }) => name),
    },
  ];
  const shown = rows.filter(({ names }) => names.length > 0);

  return (
    <section className="overflow-hidden rounded-xl border bg-card">
      <h2 className="p-5 pb-4 text-lg font-semibold">対応が必要なもの</h2>
      {waiting ? (
        <div className="p-5 pt-0">
          <QueryStatus query={waiting} className="h-32 w-full" />
        </div>
      ) : shown.length > 0 ? (
        <ul>
          {shown.map((row) => (
            <Row key={row.label} {...row} />
          ))}
        </ul>
      ) : (
        <p className="p-5 pt-0 text-muted-foreground">なし</p>
      )}
    </section>
  );
}

type RowProps = Pick<LinkProps, "to" | "search"> & {
  icon: LucideIcon;
  /** 下書きより先に対応してほしいもの */
  warning?: boolean;
  label: string;
  names: string[];
};

function Row({ to, search, icon: Icon, warning, label, names }: RowProps) {
  return (
    <li className="border-t">
      <Link
        from="/$year"
        to={to}
        search={search}
        className="flex items-center gap-4 px-5 py-3 outline-none hover:bg-accent/60 focus-visible:bg-accent"
      >
        <span
          className={cn(
            "flex size-9 shrink-0 items-center justify-center rounded-lg",
            warning ? "bg-warning/15 text-warning" : "bg-muted text-muted-foreground",
          )}
        >
          <Icon className="size-5" />
        </span>
        <span className="min-w-0 flex-1">
          <span className="block font-medium">{label}</span>
          <span className="block truncate text-sm text-muted-foreground">{names.join("、")}</span>
        </span>
        <span className="shrink-0 tabular-nums">
          <span className="text-lg font-semibold">{names.length}</span>件
        </span>
        <ChevronRightIcon className="size-4 shrink-0 text-muted-foreground" />
      </Link>
    </li>
  );
}
