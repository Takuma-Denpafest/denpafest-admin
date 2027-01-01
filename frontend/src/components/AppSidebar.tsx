import { getRouteApi, Link } from "@tanstack/react-router";
import {
  ArchiveIcon,
  BusIcon,
  CalendarDaysIcon,
  ChevronsUpDownIcon,
  FileTextIcon,
  HandshakeIcon,
  HardDriveIcon,
  HistoryIcon,
  HouseIcon,
  MapPinIcon,
  MegaphoneIcon,
  MicIcon,
  RefreshCwIcon,
  StoreIcon,
  TicketIcon,
  UsersIcon,
} from "lucide-react";
import { LogoutButton } from "@/auth/LogoutButton";
import { useSession } from "@/auth/session";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar";
import { festivalStatusLabels } from "@/festival/labels";
import type { Festival } from "@/gen/denpafest/admin/v1/festival_pb";
import { type Organization, OrganizationType } from "@/gen/denpafest/admin/v1/organization_pb";

const route = getRouteApi("/$year");

const adminPages = [
  { to: "/$year", label: "ホーム", icon: HouseIcon, exact: true },
  { to: "/$year/organizations", label: "団体", icon: UsersIcon },
  { to: "/$year/booths", label: "出展", icon: StoreIcon },
  { to: "/$year/events", label: "企画", icon: TicketIcon },
  { to: "/$year/news", label: "お知らせ", icon: MegaphoneIcon },
  { to: "/$year/karaoke", label: "カラオケ", icon: MicIcon },
  { to: "/$year/bus", label: "バス", icon: BusIcon },
  { to: "/$year/sponsors", label: "協賛企業", icon: HandshakeIcon },
  { to: "/$year/locations", label: "場所", icon: MapPinIcon },
  { to: "/$year/info", label: "基本情報", icon: FileTextIcon },
  { to: "/$year/days", label: "開催日", icon: CalendarDaysIcon },
  { to: "/$year/festivals", label: "年度", icon: ArchiveIcon },
  { to: "/$year/sync", label: "同期", icon: RefreshCwIcon },
  { to: "/$year/storage", label: "ストレージ", icon: HardDriveIcon },
  { to: "/$year/audit", label: "監査ログ", icon: HistoryIcon },
] as const;

/** 団体の人が使う画面。自分の団体のデータだけを扱う */
function memberPages({ id, type }: Organization) {
  return [
    ...(type === OrganizationType.NO_BOOTH
      ? []
      : [{ to: "/$year/booth", label: "出展", icon: StoreIcon } as const]),
    { to: "/$year/events", label: "企画", icon: TicketIcon } as const,
    { to: "/$year/news", label: "お知らせ", icon: MegaphoneIcon } as const,
    { to: "/$year/organizations/$id", id, label: "団体の情報", icon: UsersIcon } as const,
    { to: "/$year/audit", label: "変更履歴", icon: HistoryIcon } as const,
  ];
}

export function AppSidebar() {
  const session = useSession().data;
  const { year } = route.useParams();
  const { setOpenMobile } = useSidebar();
  if (!session?.festival || !session.organization) return null;
  const pages = session.canManageOrganizations ? adminPages : memberPages(session.organization);

  return (
    <Sidebar>
      <SidebarHeader>
        <YearSwitcher current={session.festival} festivals={session.festivals} />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <nav>
            <SidebarMenu>
              {pages.map(({ label, icon: Icon, ...link }) => (
                <SidebarMenuItem key={link.to}>
                  <SidebarMenuButton
                    className="aria-[current=page]:bg-sidebar-accent"
                    render={
                      <Link
                        to={link.to}
                        params={{ year, id: "id" in link ? link.id : "" }}
                        activeOptions={{ exact: "exact" in link }}
                        onClick={() => setOpenMobile(false)}
                      />
                    }
                  >
                    <Icon />
                    {label}
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </nav>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter className="flex-row items-center justify-between border-t p-3">
        <span className="truncate pl-1 text-sm" title={session.organization?.name}>
          {session.organization?.name}
        </span>
        <LogoutButton />
      </SidebarFooter>
    </Sidebar>
  );
}

type YearSwitcherProps = { current: Festival; festivals: Festival[] };

/** 開いている年度。ほかにも開ける年度があれば、ここで切り替える。 */
function YearSwitcher({ current, festivals }: YearSwitcherProps) {
  const { setOpenMobile } = useSidebar();
  if (festivals.length < 2) {
    return (
      <div className="p-2">
        <FestivalName festival={current} />
      </div>
    );
  }
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<SidebarMenuButton size="lg" className="border bg-card" title="年度を切り替え" />}
      >
        <FestivalName festival={current} />
        <ChevronsUpDownIcon className="ml-auto" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        {festivals.map((festival) => (
          <DropdownMenuItem
            key={festival.year}
            render={
              <Link
                to="/$year"
                params={{ year: String(festival.year) }}
                onClick={() => setOpenMobile(false)}
              />
            }
          >
            <FestivalName festival={festival} />
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function FestivalName({ festival }: { festival: Festival }) {
  return (
    <span className="flex min-w-0 flex-col text-left">
      <span className="truncate text-sm font-medium" title={festival.name}>
        {festival.name}
      </span>
      <span className="flex gap-2 text-xs text-muted-foreground">
        <span>{festival.year}年</span>
        <span>{festivalStatusLabels[festival.status]}</span>
      </span>
    </span>
  );
}
