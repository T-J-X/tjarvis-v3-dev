import Link from "next/link";
import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";
import {
  ActivityIcon,
  CalendarDaysIcon,
  HomeIcon,
  LanguagesIcon,
  ListChecksIcon,
  LogsIcon,
  MonitorCheckIcon,
  SettingsIcon,
  ShieldCheckIcon,
  TicketIcon,
  UserRoundCogIcon,
  UsersRoundIcon,
  type LucideIcon,
} from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { StatusIcon } from "@/components/shared/status";
import { DiscordSessionCard } from "@/components/shell/discord-session";
import { sessionIdentity } from "@/components/shell/session-identity";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { cn } from "@/lib/utils";
import styles from "./desktop-sidebar.module.css";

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
  const { status } = useApiHealth();
  const publishing = usePublishingStatus();
  const account = sessionIdentity(session);
  return (
    <aside className={styles.sidebar}>
      <Link href="/admin" className={styles.brand} aria-label="TJARVIS admin home">
        <Avatar size="lg" className={styles.brandAvatar}>
          <AvatarFallback>TJ</AvatarFallback>
        </Avatar>
        <span>
          <strong>TJARVIS V3</strong>
          <small>{overview.guildName}</small>
        </span>
      </Link>

      <ModuleDrawer enableShortcut overview={overview} trigger="search" />

      <nav className={styles.nav} aria-label="Primary admin navigation">
        <SidebarLink
          item={{ label: "Overview", hint: "Status", href: "/admin", icon: HomeIcon, routes: ["overview"] }}
          activeRoute={activeRoute}
        />
        {sidebarSections.map((section) => (
          <div className={styles.navSection} key={section.label}>
            <span>{section.label}</span>
            {section.items.map((item) => (
              <SidebarLink item={item} activeRoute={activeRoute} key={item.href} />
            ))}
          </div>
        ))}
      </nav>

      <div className={styles.statusCard}>
        <StatusIcon state={status === "healthy" ? "ready" : "warning"} />
        <div>
          <strong>{status === "healthy" ? "Rust API connected" : "Cached data"}</strong>
          <small title={publishing.detail}>{publishing.label}</small>
        </div>
      </div>

      <DiscordSessionCard
        overview={overview}
        session={session}
        returnTo={returnTo}
        isFetching={isSessionFetching}
      />

      {account && (
        <Link href="/admin/user-settings" className={styles.account} aria-label="Open user settings">
          <Avatar className={styles.brandAvatar} aria-hidden>
            <AvatarFallback>{account.initials}</AvatarFallback>
          </Avatar>
          <div>
            <strong>{account.role}</strong>
            <small>User settings</small>
          </div>
        </Link>
      )}
    </aside>
  );
}

type SidebarItem = {
  label: string;
  hint: string;
  href: string;
  icon: LucideIcon;
  routes: string[];
};

const sidebarSections: Array<{ label: string; items: SidebarItem[] }> = [
  {
    label: "WORKFLOW",
    items: [
      { label: "Launch Guide", hint: "Setup", href: "/admin/guide", icon: ShieldCheckIcon, routes: ["guide"] },
      { label: "Modules", hint: "Choose flow", href: "/admin/modules", icon: ListChecksIcon, routes: ["modules"] },
      { label: "Events Studio", hint: "Schedule", href: "/admin/events/studio", icon: CalendarDaysIcon, routes: ["events", "events/studio"] },
      { label: "Translation Mesh", hint: "Routes", href: "/admin/translation/studio", icon: LanguagesIcon, routes: ["translation", "translation/studio"] },
      { label: "Welcome Studio", hint: "Arrival", href: "/admin/onboarding/studio", icon: UserRoundCogIcon, routes: ["onboarding", "onboarding/studio"] },
      { label: "Tickets Studio", hint: "Support", href: "/admin/tickets/studio", icon: TicketIcon, routes: ["tickets", "tickets/studio"] },
    ],
  },
  {
    label: "OPERATE",
    items: [
      { label: "Publish Bank", hint: "Live state", href: "/admin/publishing", icon: ShieldCheckIcon, routes: ["publishing"] },
      { label: "Run Doctor", hint: "Checks", href: "/admin/doctor", icon: MonitorCheckIcon, routes: ["doctor"] },
      { label: "Proof Queue", hint: "Receipts", href: "/admin/proof-queue", icon: ListChecksIcon, routes: ["proof-queue"] },
      { label: "Logs", hint: "Activity", href: "/admin/logs", icon: LogsIcon, routes: ["logs"] },
      { label: "Analytics", hint: "Metrics", href: "/admin/analytics", icon: ActivityIcon, routes: ["analytics"] },
    ],
  },
  {
    label: "ADMIN",
    items: [
      { label: "Servers", hint: "Guilds", href: "/admin/guilds", icon: UsersRoundIcon, routes: ["guilds"] },
      { label: "Members", hint: "Roles", href: "/admin/role-panels", icon: UserRoundCogIcon, routes: ["roles", "role-panels"] },
      { label: "Settings", hint: "Owner", href: "/admin/settings", icon: SettingsIcon, routes: ["settings", "user-settings"] },
    ],
  },
];

function SidebarLink({ item, activeRoute }: { item: SidebarItem; activeRoute: string }) {
  const Icon = item.icon;
  const active = item.routes.some((route) => activeRoute === route || activeRoute.startsWith(`${route}/`));
  return (
    <Link href={item.href} className={cn(styles.navItem, active && styles.active)}>
      <Icon />
      <span>
        <strong>{item.label}</strong>
        <small>{item.hint}</small>
      </span>
    </Link>
  );
}
