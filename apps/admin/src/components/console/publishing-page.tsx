"use client";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { PublishingModeControl } from "@/components/shared/publishing-mode-control";
import panel from "./section-panel.module.css";
import glass from "@/components/shell/navigation-glass.module.css";

export function PublishingPage({ overview, session }: { overview: AdminOverview; session: AdminSession }) {
  return (
    <div className={panel.surface}>
      <section className={panel.split} aria-labelledby="publishing-title">
        <div className={panel.paper} data-console-banner>
          <div className={panel.headline}>
            <div>
              <h2 id="publishing-title">Discord delivery</h2>
              <p>Each delivery also depends on its module and Discord permissions.</p>
            </div>
          </div>
        </div>
        <div className={glass.seam} aria-hidden="true" />
        <PublishingModeControl overview={overview} session={session} />
      </section>
    </div>
  );
}
