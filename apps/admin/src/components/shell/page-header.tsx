import { CheckIcon, CloudOffIcon } from "lucide-react";
import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";
import { OwnerMenu } from "@/components/shell/owner-menu";
import type { AdminSession } from "@/lib/admin-auth";
import styles from "./page-header.module.css";

// The desktop title line and the sticky compact bar are mutually exclusive.
export function PublishingIndicator() {
  const publishing = usePublishingStatus();

  return (
    <span
      className={styles.mode}
      data-publishing-state={publishing.state}
      role="status"
      title={publishing.detail}
    >
      <span className="sr-only">Discord publishing: </span>
      {publishing.label}
    </span>
  );
}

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

  return (
    <header className={styles.header}>
      <div className={styles.titleBlock}>
        <div className={styles.titleLine}>
          <h1 dir="auto">{title}</h1>
          <PublishingIndicator />
        </div>
        {description && <p>{description}</p>}
      </div>
      <div className={styles.actions}>
        <span className={styles.connection}>
          {status === "healthy" ? <CheckIcon aria-hidden="true" /> : <CloudOffIcon aria-hidden="true" />}
          {status === "healthy" ? "Connected" : "Cached data"}
        </span>
        <OwnerMenu session={session} />
        {isFetching ? <span className={styles.syncState}>Refreshing</span> : null}
      </div>
    </header>
  );
}
