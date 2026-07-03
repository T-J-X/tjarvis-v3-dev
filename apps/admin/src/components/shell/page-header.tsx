import type { AdminOverview } from "@/lib/admin-types";
import type { ModuleItem } from "@/components/data/modules-data";
import { StatusPill, statusLabel } from "@/components/shared/status";
import { OwnerMenu } from "@/components/shell/owner-menu";
import styles from "./page-header.module.css";

export function PageHeader({
  overview,
  title,
  description,
  activeModule,
  isFetching,
}: {
  overview: AdminOverview;
  title: string;
  description: string;
  activeModule?: ModuleItem;
  isFetching: boolean;
}) {
  return (
    <header className={styles.header}>
      <div className={styles.titleBlock}>
        <p className="context-label">{overview.guildName}</p>
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      <div className={styles.actions}>
        <StatusPill state={overview.apiMode === "rust" ? "ready" : "dry-run"}>
          {overview.apiMode === "rust" ? "Server data" : "Sample data"}
        </StatusPill>
        <StatusPill state={overview.writeMode === "live" ? "blocked" : "dry-run"}>
          {overview.writeMode === "live" ? "Live armed" : "Dry-run"}
        </StatusPill>
        {activeModule ? (
          <StatusPill state={activeModule.status}>{statusLabel(activeModule.status)}</StatusPill>
        ) : null}
        <OwnerMenu />
        {isFetching ? <span className={styles.syncState}>Refreshing</span> : null}
      </div>
    </header>
  );
}
