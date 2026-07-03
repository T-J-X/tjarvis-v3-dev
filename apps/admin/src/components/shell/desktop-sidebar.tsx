import Link from "next/link";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { primaryAreas } from "@/components/data/modules-data";
import { primaryActive } from "@/components/data/route-helpers";
import { StatusIcon } from "@/components/shared/status";
import { DiscordSessionCard } from "@/components/shell/discord-session";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { cn } from "@/lib/utils";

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
  return (
    <aside className="desktop-sidebar">
      <Link href="/admin" className="brand-lockup" aria-label="TJARVIS admin home">
        <Avatar size="lg" className="brand-avatar">
          <AvatarFallback>TJ</AvatarFallback>
        </Avatar>
        <span>
          <strong>TJARVIS V3</strong>
          <small>{overview.guildName}</small>
        </span>
      </Link>

      <ModuleDrawer enableShortcut overview={overview} trigger="search" />

      <nav className="primary-nav" aria-label="Primary admin navigation">
        {primaryAreas.map((item) => {
          const Icon = item.icon;
          return (
            <Link
              href={item.href}
              key={item.id}
              className={cn("primary-nav-item", primaryActive(item.id, activeRoute) && "is-active")}
            >
              <Icon />
              <span>
                <strong>{item.label}</strong>
                <small>{item.hint}</small>
              </span>
            </Link>
          );
        })}
      </nav>

      <div className="sidebar-status">
        <StatusIcon state="ready" />
        <div>
          <strong>Bot connected</strong>
          <small>{overview.writeMode === "live" ? "Live mode armed" : "Dry-run protected"}</small>
        </div>
      </div>

      <DiscordSessionCard
        overview={overview}
        session={session}
        returnTo={returnTo}
        isFetching={isSessionFetching}
      />

      <Link href="/admin/user-settings" className="sidebar-account" aria-label="Open user settings">
        <Avatar className="brand-avatar">
          <AvatarFallback>TJX</AvatarFallback>
        </Avatar>
        <div>
          <strong>Owner</strong>
          <small>User settings</small>
        </div>
      </Link>
    </aside>
  );
}
