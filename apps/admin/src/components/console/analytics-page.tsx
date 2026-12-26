"use client";

import { useQuery } from "@tanstack/react-query";
import { ActivityIcon, BlocksIcon, ListIcon, RefreshCwIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { activityLimit, auditActivityQuery, summarizeActivity } from "./audit-activity";
import styles from "./overview-page.module.css";

export function AnalyticsPage({ overview }: { overview: AdminOverview }) {
  const activity = useQuery(auditActivityQuery(overview.guildId));
  const summary = activity.isSuccess ? summarizeActivity(activity.data) : null;
  const stats = [
    { label: "Audit entries", value: summary?.total, icon: ActivityIcon },
    { label: "Distinct actions", value: summary?.actions, icon: ListIcon },
    { label: "Modules with activity", value: summary?.modules, icon: BlocksIcon },
  ];

  return (
    <div className={styles.workspace}>
      <section className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Audit analytics</h2>
          <p className="text-sm text-muted-foreground">Counts from the latest {activityLimit} audit entries for this server.</p>
        </div>
        <Button type="button" variant="outline" disabled={activity.isFetching} onClick={() => activity.refetch()}>
          <RefreshCwIcon /> {activity.isError ? "Retry" : "Refresh"}
        </Button>
      </section>

      <section aria-label="Activity totals" aria-busy={activity.isFetching} className="grid grid-cols-1 gap-4 md:grid-cols-3">
        {stats.map((stat) => (
          <Card key={stat.label} className="border-border bg-card shadow-sm">
            <CardHeader className="flex flex-row items-center justify-between pb-2">
              <CardTitle className="text-sm font-medium text-muted-foreground">{stat.label}</CardTitle>
              <stat.icon aria-hidden className="size-4 text-muted-foreground" />
            </CardHeader>
            <CardContent>
              <div className="font-heading text-3xl font-bold tabular-nums">{stat.value ?? "—"}</div>
            </CardContent>
          </Card>
        ))}
      </section>

      <section className="min-w-0 rounded-xl border border-border bg-card p-4 sm:p-6">
        <h3 className="mb-4 text-base font-medium">Audit entries by module</h3>
        {activity.isError ? (
          <p role="alert">{activity.error.message}</p>
        ) : summary?.total ? (
          <ul className="grid gap-4 text-sm">
            {summary.breakdown.map(([name, count]) => (
              <li key={name ?? ""}>
                <div className="mb-1 flex justify-between gap-3">
                  <span className="wrap-anywhere">{name ?? "Unassigned"}</span>
                  <span className="font-medium tabular-nums">{count}</span>
                </div>
                <div aria-hidden className="h-1.5 overflow-hidden rounded-full bg-muted">
                  <div className="h-full rounded-full bg-primary" style={{ width: `${(count / summary.total) * 100}%` }} />
                </div>
              </li>
            ))}
          </ul>
        ) : (
          <p role="status" className="text-sm text-muted-foreground">
            {activity.isPending ? "Loading audit entries…" : "No audit entries for this server yet."}
          </p>
        )}
      </section>
    </div>
  );
}
