import Link from "next/link";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { primaryAreas } from "@/components/data/modules-data";
import { primaryActive } from "@/components/data/route-helpers";
import { StatusPill } from "@/components/shared/status";
import { DiscordSessionButton } from "@/components/shell/discord-session";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { OwnerMenu } from "@/components/shell/owner-menu";
import { cn } from "@/lib/utils";
import styles from "./mobile-nav.module.css";

export function MobileAppBar({
  overview,
  session,
  returnTo,
  isSessionFetching,
}: {
  overview: AdminOverview;
  session: AdminSession;
  returnTo: string;
  isSessionFetching: boolean;
}) {
  return (
    <header className={styles.appBar}>
      <ModuleDrawer overview={overview} trigger="menu" />
      <Link href="/admin" className={styles.title}>
        <strong>TJARVIS V3</strong>
        <span>{overview.guildName}</span>
      </Link>
      <StatusPill state={overview.writeMode === "live" ? "blocked" : "dry-run"}>
        {overview.writeMode === "live" ? "Live" : "Dry-run"}
      </StatusPill>
      <DiscordSessionButton
        overview={overview}
        session={session}
        returnTo={returnTo}
        isFetching={isSessionFetching}
        compact
      />
      <OwnerMenu />
    </header>
  );
}

export function MobileBottomNav({ activeRoute }: { activeRoute: string }) {
  return (
    <nav className={styles.bottomNav} aria-label="Primary mobile navigation">
      {primaryAreas.map((item) => {
        const Icon = item.icon;
        return (
          <Link
            href={item.href}
            key={item.id}
            className={cn(styles.bottomItem, primaryActive(item.id, activeRoute) && styles.bottomItemActive)}
          >
            <Icon />
            <span>{item.label}</span>
          </Link>
        );
      })}
    </nav>
  );
}
