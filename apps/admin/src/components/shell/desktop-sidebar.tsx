import Link from "next/link";
import { useEffect, useRef } from "react";
import {
  ActivityIcon, CalendarDaysIcon, ClipboardCheckIcon, DatabaseIcon, HomeIcon,
  LanguagesIcon, LayoutGridIcon, LogsIcon, MonitorCheckIcon, RadioTowerIcon,
  SettingsIcon, ShieldCheckIcon, TicketIcon, UserRoundCogIcon, UsersRoundIcon,
  UserPlusIcon, type LucideIcon,
} from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { baseRouteForStudio, routeFromPath } from "@/components/data/route-helpers";
import { DiscordSessionCard } from "@/components/shell/discord-session";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { cn } from "@/lib/utils";
import glass from "./navigation-glass.module.css";
import styles from "./desktop-sidebar.module.css";

type SidebarItem = { label: string; href: string; icon: LucideIcon };
const sections: { label: string; items: SidebarItem[] }[] = [
  {
    label: "Workspace",
    items: [
      { label: "Overview", href: "/admin", icon: HomeIcon },
      { label: "Launch Guide", href: "/admin/guide", icon: ShieldCheckIcon },
      { label: "Modules", href: "/admin/modules", icon: LayoutGridIcon },
    ],
  },
  {
    label: "Studios",
    items: [
      { label: "Events Studio", href: "/admin/events/studio", icon: CalendarDaysIcon },
      { label: "Translation Mesh", href: "/admin/translation/studio", icon: LanguagesIcon },
      { label: "Welcome Studio", href: "/admin/onboarding/studio", icon: UserPlusIcon },
      { label: "Tickets Studio", href: "/admin/tickets/studio", icon: TicketIcon },
    ],
  },
  {
    label: "Operations",
    items: [
      { label: "Publishing Bank", href: "/admin/publishing", icon: RadioTowerIcon },
      { label: "Run Doctor", href: "/admin/doctor", icon: MonitorCheckIcon },
      { label: "Proof Queue", href: "/admin/proof-queue", icon: ClipboardCheckIcon },
      { label: "Logs", href: "/admin/logs", icon: LogsIcon },
      { label: "Analytics", href: "/admin/analytics", icon: ActivityIcon },
    ],
  },
  {
    label: "Administration",
    items: [
      { label: "Servers", href: "/admin/guilds", icon: UsersRoundIcon },
      { label: "Discord Sync", href: "/admin/channels", icon: DatabaseIcon },
      { label: "Members", href: "/admin/role-panels", icon: UserRoundCogIcon },
      { label: "Settings", href: "/admin/settings", icon: SettingsIcon },
    ],
  },
];

export function DesktopSidebar({
  overview,
  activeRoute,
  session,
  returnTo,
  isSessionFetching,
}: {
  overview: AdminOverview;
  activeRoute: string;
  session: AdminSession;
  returnTo: string;
  isSessionFetching: boolean;
}) {
  const navigation = useRef<HTMLElement>(null);
  const base = baseRouteForStudio(activeRoute);
  const current = base === "user-settings" || sections.some(({ items }) =>
    items.some(({ href }) => baseRouteForStudio(routeFromPath(href)) === base)
  ) ? base : "modules";
  // Scroll only the sidebar. Navigating to a studio must not move the main page.
  useEffect(() => {
    const nav = navigation.current;
    const active = nav?.querySelector("[aria-current]");
    if (!nav || !active) return;
    const bounds = nav.getBoundingClientRect();
    const item = active.getBoundingClientRect();
    if (item.top < bounds.top) nav.scrollTop += item.top - bounds.top - 8;
    if (item.bottom > bounds.bottom) nav.scrollTop += item.bottom - bounds.bottom + 8;
  }, [current]);

  return (
    <aside className={cn(styles.sidebar, glass.pane, glass.edge)}>
      <Link href="/admin" className={styles.brand} aria-label="TJARVIS admin home">
        <span className={styles.mark} aria-hidden="true">TJ</span>
        <span className={styles.identity}>
          <strong>TJARVIS <span>V3</span></strong>
          <small dir="auto" title={overview.guildName}>{overview.guildName}</small>
        </span>
      </Link>
      <ModuleDrawer overview={overview} trigger="search" />

      <nav ref={navigation} className={styles.nav} aria-label="Primary admin navigation">
        {sections.map((section) => (
          <div className={styles.group} key={section.label}>
            <span>{section.label}</span>
            {section.items.map(({ href, label, icon: Icon }) => {
              const target = routeFromPath(href);
              const selected = current === baseRouteForStudio(target);
              return (
                <Link key={href} href={href} className={styles.item}
                  aria-current={selected ? (activeRoute === target ? "page" : "location") : undefined}>
                  <Icon aria-hidden="true" />
                  {label}
                </Link>
              );
            })}
          </div>
        ))}
      </nav>
      <DiscordSessionCard overview={overview} session={session} returnTo={returnTo} isFetching={isSessionFetching} />
    </aside>
  );
}
