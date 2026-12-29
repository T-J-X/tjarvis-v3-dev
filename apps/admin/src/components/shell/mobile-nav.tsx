import Link from "next/link";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { primaryAreas } from "@/components/data/modules-data";
import { primaryActive } from "@/components/data/route-helpers";
import { StatusPill } from "@/components/shared/status";
import { usePublishingStatus } from "@/components/shared/api-health-provider";
import { DiscordSessionButton } from "@/components/shell/discord-session";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { OwnerMenu } from "@/components/shell/owner-menu";
import { cn } from "@/lib/utils";
import glass from "./navigation-glass.module.css";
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
  const publishing = usePublishingStatus();
  return (
    <header className={cn(styles.appBar, glass.pane)}>
      <ModuleDrawer overview={overview} trigger="menu" />
      <Link href="/admin" className={styles.title}>
        <strong>TJARVIS V3</strong>
        <span dir="auto">{overview.guildName}</span>
      </Link>
      <StatusPill state={publishing.state} title={publishing.detail}>
        {publishing.state === "live" ? "Live" : publishing.state === "test-mode" ? "Test" : publishing.label}
      </StatusPill>
      <DiscordSessionButton
        overview={overview}
        session={session}
        returnTo={returnTo}
        isFetching={isSessionFetching}
        compact
      />
      <OwnerMenu session={session} compact />
    </header>
  );
}

export function MobileBottomNav({ activeRoute }: { activeRoute: string }) {
  return (
    <nav className={cn(styles.bottomNav, glass.pane)} aria-label="Primary mobile navigation">
      {primaryAreas.map((item) => {
        const Icon = item.icon;
        const active = primaryActive(item.id, activeRoute);
        return (
          <Link
            href={item.href}
            key={item.id}
            className={styles.bottomItem}
            aria-current={active ? "location" : undefined}
          >
            <Icon aria-hidden="true" />
            <span>{item.label}</span>
          </Link>
        );
      })}
    </nav>
  );
}
