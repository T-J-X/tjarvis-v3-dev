import * as React from "react";
import type { AdminOverview } from "@/lib/admin-types";
import { ShieldAlertIcon, CheckCircle2Icon, SearchIcon } from "lucide-react";
import styles from "./overview-page.module.css";

export function LogsPage({ overview }: { overview: AdminOverview }) {
  const mockLogs = [
    { id: 1, action: "Translation Mesh Node updated", status: "success", reason: null, time: "2 min ago" },
    { id: 2, action: "Published Welcome Event", status: "success", reason: null, time: "15 min ago" },
    { id: 3, action: "Webhook Sync failed", status: "failed", reason: "Discord API returned 403 Forbidden. The bot role lacks the Manage Webhooks permission in the target channel.", time: "1 hour ago" },
    { id: 4, action: "RBAC Setting changed", status: "success", reason: null, time: "3 hours ago" },
    { id: 5, action: "Ticket Channel creation", status: "failed", reason: "Missing category ID in Rust payload. Check the Tickets Studio configuration.", time: "1 day ago" },
  ];

  return (
    <div className={styles.workspace}>
      <section className={styles.hero}>
        <div>
          <h2>Activity & Error Logs</h2>
          <p>
            Monitor executed actions, failed API calls, and broken webhooks. Hover over failures for exact reasons.
          </p>
        </div>
      </section>

      <section className="flex flex-col gap-4">
        <div className="flex items-center gap-2 rounded-lg border border-input bg-transparent px-3 py-2 w-full max-w-sm focus-within:ring-[3px] focus-within:ring-ring/50 focus-within:border-ring transition-all">
          <SearchIcon className="size-4 text-muted-foreground" />
          <input
            type="text"
            placeholder="Search logs by action or error..."
            className="bg-transparent outline-none border-none text-sm w-full placeholder:text-muted-foreground"
          />
        </div>

        <div className="rounded-xl border border-border bg-card overflow-hidden">
          <div className="grid grid-cols-[auto_1fr_auto] items-center gap-4 border-b border-border bg-muted/30 px-6 py-3 text-xs font-semibold text-muted-foreground uppercase tracking-wider">
            <span>Status</span>
            <span>Action & Reason</span>
            <span>Time</span>
          </div>
          <div className="divide-y divide-border">
            {mockLogs.map((log) => (
              <div key={log.id} className="grid grid-cols-[auto_1fr_auto] items-start gap-4 px-6 py-4 transition-colors hover:bg-muted/50">
                <div className="mt-0.5">
                  {log.status === "success" ? (
                    <CheckCircle2Icon className="size-5 text-teal-500" />
                  ) : (
                    <ShieldAlertIcon className="size-5 text-red-500" />
                  )}
                </div>
                <div className="flex flex-col gap-1">
                  <span className="text-sm font-medium">{log.action}</span>
                  {log.status === "failed" && (
                    <span className="text-xs text-red-400/90 font-mono bg-red-500/10 border border-red-500/20 p-2 rounded-md mt-1 max-w-3xl">
                      <strong>Reason: </strong>{log.reason}
                    </span>
                  )}
                </div>
                <span className="text-xs text-muted-foreground whitespace-nowrap">{log.time}</span>
              </div>
            ))}
          </div>
        </div>
      </section>
    </div>
  );
}
