import { getRouteApi, Link } from "@tanstack/react-router";
import { CalendarDaysIcon, ChevronsUpDownIcon, UsersIcon } from "lucide-react";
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

const route = getRouteApi("/$year");

const pages = [
  { to: "/$year/organizations", label: "団体", icon: UsersIcon },
  { to: "/$year/festivals", label: "年度", icon: CalendarDaysIcon },
] as const;

export function AppSidebar() {
  const session = useSession().data;
  const { year } = route.useParams();
  const { setOpenMobile } = useSidebar();
  if (!session?.festival) return null;

  return (
    <Sidebar>
      <SidebarHeader>
        <YearSwitcher current={session.festival} festivals={session.festivals} />
      </SidebarHeader>
      <SidebarContent>
        {session.canManageOrganizations && (
          <SidebarGroup>
            <nav>
              <SidebarMenu>
                {pages.map(({ to, label, icon: Icon }) => (
                  <SidebarMenuItem key={to}>
                    <SidebarMenuButton
                      className="aria-[current=page]:bg-sidebar-accent"
                      render={
                        <Link to={to} params={{ year }} onClick={() => setOpenMobile(false)} />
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
        )}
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
