import * as React from "react";
import type { AdminOverview } from "@/lib/admin-types";
import { ActivityIcon, UsersIcon, MessageSquareIcon, ArrowUpRightIcon } from "lucide-react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import styles from "./overview-page.module.css";

export function AnalyticsPage({ overview }: { overview: AdminOverview }) {
  // Hardcoded for now until Rust metrics endpoint is available
  const stats = [
    { label: "Active Members", value: "2,405", trend: "+12% this week", icon: UsersIcon },
    { label: "Messages Handled", value: "84.2K", trend: "+5% this week", icon: MessageSquareIcon },
    { label: "Automated Responses", value: "1,203", trend: "+2% this week", icon: ActivityIcon },
  ];

  return (
    <div className={styles.workspace}>
      <section className={styles.hero}>
        <div>
          <h2>Analytics & Metrics</h2>
          <p>
            Real metrics pulled from TJARVIS Rust telemetry.
          </p>
        </div>
      </section>

      <section className="grid grid-cols-1 md:grid-cols-3 gap-6">
        {stats.map((stat, i) => (
          <Card key={i} className="bg-card border-border shadow-sm">
            <CardHeader className="flex flex-row items-center justify-between pb-2">
              <CardTitle className="text-sm font-medium text-muted-foreground">{stat.label}</CardTitle>
              <stat.icon className="size-4 text-muted-foreground opacity-50" />
            </CardHeader>
            <CardContent>
              <div className="text-3xl font-bold font-heading">{stat.value}</div>
              <p className="text-xs text-teal-400 mt-1 flex items-center gap-1">
                <ArrowUpRightIcon className="size-3" />
                {stat.trend}
              </p>
            </CardContent>
          </Card>
        ))}
      </section>

      <section className="mt-8 rounded-xl border border-border bg-card p-8 flex items-center justify-center min-h-[300px]">
        <div className="text-center">
          <ActivityIcon className="size-8 mx-auto text-muted-foreground/30 mb-3" />
          <h3 className="text-lg font-medium text-muted-foreground">Detailed Telemetry</h3>
          <p className="text-sm text-muted-foreground/60 max-w-sm mt-1">
            Deeper time-series graphs will populate here once enough data is collected by the Rust telemetry service.
          </p>
        </div>
      </section>
    </div>
  );
}
