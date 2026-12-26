"use client";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { PublishingModeControl } from "@/components/shared/publishing-mode-control";
import styles from "./overview-page.module.css";

export function PublishingPage({ overview, session }: { overview: AdminOverview; session: AdminSession }) {
  return (
    <div className={styles.workspace}>
      <section className={styles.hero}>
        <div>
          <h2>Publishing & Live Discord</h2>
          <p>Rust applies one publishing mode across the server. Each delivery also depends on its module and Discord permissions.</p>
        </div>
      </section>
      <PublishingModeControl overview={overview} session={session} />
    </div>
  );
}
