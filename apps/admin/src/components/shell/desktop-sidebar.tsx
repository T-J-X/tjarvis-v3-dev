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
        {primaryAreas.map((item) => {
          const Icon = item.icon;
          return (
            <Link
              href={item.href}
              key={item.id}
              className={cn(styles.navItem, primaryActive(item.id, activeRoute) && styles.active)}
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

      <div className={styles.statusCard}>
        <StatusIcon state="ready" />
        <div>
          <strong>Bot connected</strong>
          <small>{overview.writeMode === "live" ? "Live Discord armed" : "Test mode protected"}</small>
        </div>
      </div>

      <DiscordSessionCard
        overview={overview}
        session={session}
        returnTo={returnTo}
        isFetching={isSessionFetching}
      />

      <Link href="/admin/user-settings" className={styles.account} aria-label="Open user settings">
        <Avatar className={styles.brandAvatar}>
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
