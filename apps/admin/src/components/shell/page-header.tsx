import { CheckIcon, CloudOffIcon } from "lucide-react";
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
        <h1 dir="auto">{title}</h1>
        {description && <p>{description}</p>}
      </div>
      <div className={styles.actions}>
        <span className={styles.connection}>
          {status === "healthy" ? <CheckIcon aria-hidden="true" /> : <CloudOffIcon aria-hidden="true" />}
          {status === "healthy" ? "Connected" : "Cached data"}
        </span>
        <StatusPill state={publishing.state} title={publishing.detail}>
          {publishing.label}
        </StatusPill>
        <OwnerMenu session={session} />
        {isFetching ? <span className={styles.syncState}>Refreshing</span> : null}
      </div>
    </header>
  );
}
