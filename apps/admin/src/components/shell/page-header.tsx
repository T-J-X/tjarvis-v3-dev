import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";
import { StatusPill } from "@/components/shared/status";
import { OwnerMenu } from "@/components/shell/owner-menu";
import type { AdminSession } from "@/lib/admin-auth";
import styles from "./page-header.module.css";

export function PageHeader({
  session,
  title,
  description,
  isFetching,
}: {
  session: AdminSession;
  title: string;
  description: string;
  isFetching: boolean;
}) {
  const { status } = useApiHealth();
  const publishing = usePublishingStatus();

  return (
    <header className={styles.header}>
      <div className={styles.titleBlock}>
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      <div className={styles.actions}>
        <StatusPill state={status === "healthy" ? "rust-data" : "warning"}>
          {status === "healthy" ? "Connected" : "Cached"}
        </StatusPill>
        <StatusPill state={publishing.state} title={publishing.detail}>
          {publishing.label}
        </StatusPill>
        <OwnerMenu session={session} />
        {isFetching ? <span className={styles.syncState}>Refreshing</span> : null}
      </div>
    </header>
  );
}
