"use client";

import { Fragment, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { RefreshCwIcon, SearchIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { activityLimit, auditActivityQuery, filterActivity } from "./audit-activity";
import styles from "./overview-page.module.css";

export function LogsPage({ overview }: { overview: AdminOverview }) {
  return <GuildLogs key={overview.guildId} guildId={overview.guildId} />;
}

function GuildLogs({ guildId }: { guildId: string }) {
  const [search, setSearch] = useState("");
  const activity = useQuery(auditActivityQuery(guildId));
  const entries = activity.isError ? [] : activity.data ?? [];
  const matches = filterActivity(entries, search);

  return (
    <div className={styles.workspace}>
      <section className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Activity logs</h2>
          <p className="text-sm text-muted-foreground">The latest {activityLimit} audit entries for this server, newest first.</p>
        </div>
        <Button type="button" variant="outline" disabled={activity.isFetching} onClick={() => activity.refetch()}>
          <RefreshCwIcon /> {activity.isError ? "Retry" : "Refresh"}
        </Button>
      </section>

      <section aria-label="Audit entries" aria-busy={activity.isFetching} className="flex min-w-0 flex-col gap-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="relative w-full max-w-sm">
            <SearchIcon aria-hidden className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
            <Input
              type="search"
              aria-label="Search audit entries by action or module"
              placeholder="Search by action or module"
              className="h-11 pl-9"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
            />
          </div>
          {activity.isSuccess && (
            <span role="status" className="text-sm text-muted-foreground">{matches.length} of {entries.length} entries</span>
          )}
        </div>
        <div className="overflow-hidden rounded-xl border border-border bg-card">
          {activity.isError ? (
            <p role="alert" className="p-6">{activity.error.message}</p>
          ) : !matches.length ? (
            <p role="status" className="p-6 text-sm text-muted-foreground">
              {activity.isPending ? "Loading audit entries…" : entries.length ? "No entries match this search." : "No audit entries for this server yet."}
            </p>
          ) : (
            <table className="w-full table-fixed text-left text-sm">
              <thead className="border-b border-border bg-muted/30 text-xs font-semibold tracking-wider text-muted-foreground uppercase">
                <tr>
                  <th scope="col" className="px-3 py-3 sm:px-6">Action</th>
                  <th scope="col" className="hidden w-1/4 py-3 sm:table-cell">Module</th>
                  <th scope="col" className="w-24 px-2 py-3 text-right sm:w-48 sm:px-6">Time (UTC)</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border">
                {matches.map((entry) => (
                  <tr key={entry.id} className="align-top transition-colors hover:bg-muted/50">
                    <td className="px-3 py-4 font-medium wrap-anywhere sm:px-6">
                      <span>{entry.action.split(/([._-])/).map((part, index) =>
                        index % 2 ? <Fragment key={index}>{part}<wbr /></Fragment> : part
                      )}</span>
                      <span className="mt-1 block text-xs font-normal text-muted-foreground sm:hidden">
                        <span className="sr-only">Module </span>{entry.module_key ?? "Unassigned"}
                      </span>
                    </td>
                    <td className="hidden py-4 text-muted-foreground wrap-anywhere sm:table-cell">{entry.module_key ?? "Unassigned"}</td>
                    <td className="px-2 py-4 text-right text-xs text-muted-foreground tabular-nums sm:px-6">
                      <time dateTime={entry.created_at}>{entry.created_at.slice(0, 19).replace("T", " ")}</time>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </section>
    </div>
  );
}
