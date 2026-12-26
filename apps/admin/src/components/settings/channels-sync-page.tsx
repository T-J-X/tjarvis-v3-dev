"use client";

import * as React from "react";
import Link from "next/link";
import { RefreshCcwIcon, RefreshCwIcon } from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { AdminOverview } from "@/lib/admin-types";
import type { AdminSession } from "@/lib/admin-auth";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { StatusPill } from "@/components/shared/status";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { DiscordSessionButton } from "@/components/shell/discord-session";
import {
  type AdminApiResult,
  type DiscordChannelRecord,
  discordChannelsQuery,
  discordRolesQuery,
  isMessageChannel,
  syncDiscordChannels,
} from "@/lib/admin-api";

import styles from "./settings-page.module.css";

function statusFromChannels(result: AdminApiResult<unknown> | undefined, fetching: boolean) {
  if (fetching && !result) {
    return "test-mode";
  }
  if (!result) {
    return "watch";
  }
  if (result.ok) {
    return "ready";
  }
  if (result.status === 401 || result.status === 403) {
    return "needs-proof";
  }
  return "blocked";
}

function formatDate(value: string | null) {
  if (!value) {
    return "Never";
  }
  try {
    return new Intl.DateTimeFormat(undefined, {
      dateStyle: "short",
      timeStyle: "short",
    }).format(new Date(value));
  } catch {
    return value;
  }
}

function channelSummary(channel: DiscordChannelRecord) {
  if (!channel.bot_can_view) {
    return "Needs bot visibility";
  }
  if (!channel.bot_can_send_messages) {
    return "Can view only";
  }
  if (!isMessageChannel(channel)) {
    return "Not a text destination";
  }
  if (channel.bot_can_manage_webhooks) {
    return "Messaging + webhooks";
  }
  return "Messaging only";
}

export function ChannelsSyncPage({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const [search, setSearch] = React.useState("");
  const guildKey = overview.guildId;
  const channelOptions = discordChannelsQuery(guildKey);
  const roleOptions = discordRolesQuery(guildKey);
  const channelsQuery = useQuery(channelOptions);
  const rolesQuery = useQuery(roleOptions);
  const loading = channelsQuery.isFetching || rolesQuery.isFetching;
  const cacheErrors = [
    channelsQuery.data && !channelsQuery.data.ok && `Channels — ${channelsQuery.data.error}`,
    rolesQuery.data && !rolesQuery.data.ok && `Roles — ${rolesQuery.data.error}`,
  ].filter(Boolean);

  const syncMutation = useMutation({
    mutationFn: () => syncDiscordChannels(guildKey),
    onSuccess: async (result) => {
      if (result.ok && result.payload) {
        const { channels, roles } = result.payload;
        // Prevent an older GET from replacing the committed snapshot returned by the sync.
        await Promise.all([
          queryClient.cancelQueries({ queryKey: channelOptions.queryKey }),
          queryClient.cancelQueries({ queryKey: roleOptions.queryKey }),
        ]);
        queryClient.setQueryData(channelOptions.queryKey, { ...result, payload: { channels } });
        queryClient.setQueryData(roleOptions.queryKey, { ...result, payload: { roles } });
        await Promise.all([
          queryClient.invalidateQueries({
            queryKey: ["admin-overview", overview.guildId],
          }),
          queryClient.invalidateQueries({
            queryKey: ["studio-endpoint", `discord/guilds/${encodeURIComponent(guildKey)}/channels`],
          }),
        ]);
        ToastBridge.success("Discord cache synced", {
          description: `${channels.length} channels and ${roles.length} roles were refreshed from Discord.`,
        });
      } else {
        ToastBridge.error("Discord cache sync failed", {
          description: result.error ?? `Rust returned HTTP ${result.status}.`,
        });
      }
    },
  });

  const channels = React.useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const filteredChannels = React.useMemo(() => {
    const trimmed = search.trim().toLowerCase();
    if (!trimmed) {
      return channels;
    }
    return channels.filter((channel) => {
      const name = (channel.name ?? "").toLowerCase();
      const id = channel.channel_id.toLowerCase();
      const kind = channel.kind.toLowerCase();
      return name.includes(trimmed) || id.includes(trimmed) || kind.includes(trimmed);
    });
  }, [channels, search]);

  const sendableChannels = React.useMemo(
    () => channels.filter(isMessageChannel),
    [channels]
  );
  const healthyWebhooks = React.useMemo(
    () => channels.filter((channel) => channel.webhook_healthy),
    [channels]
  );
  const roles = React.useMemo(() => (rolesQuery.data?.ok ? rolesQuery.data.payload?.roles ?? [] : []), [rolesQuery.data]);
  const syncedAt = channels.reduce<string | null>((latest, channel) => {
    if (!channel.last_synced_at) {
      return latest;
    }
    return !latest || new Date(channel.last_synced_at) > new Date(latest) ? channel.last_synced_at : latest;
  }, null);

  const syncResult = syncMutation.data;
  const syncStatus = statusFromChannels(syncResult ?? channelsQuery.data, syncMutation.isPending || loading);
  const sessionStatus = session.authenticated ? "ready" : "needs-proof";
  const canSync = session.authenticated && session.guild_id === guildKey && !syncMutation.isPending
    && channelsQuery.data?.ok && rolesQuery.data?.ok;

  return (
    <div className={styles.workspace}>
      <section className={cn(styles.hero, styles.heroAccess)}>
        <div>
          <h2>Discord sync</h2>
          <p>Refresh cached channels and roles for this guild so studio selectors stay fresh.</p>
          <p>You can resync after permission edits, role changes, or webhook additions.</p>
        </div>
        <div className={styles.profileCard}>
          <span className={styles.securityMark} aria-hidden="true">
            <RefreshCcwIcon />
          </span>
          <span>
            <strong>{overview.guildName}</strong>
              <small>{session.authenticated ? "Channels and roles" : "Session needed for sync"}</small>
          </span>
          <StatusPill state={sessionStatus}>{session.authenticated ? "Session active" : "Sign in needed"}</StatusPill>
        </div>
      </section>

      <section className={styles.grid}>
        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Sync action</CardTitle>
            <CardDescription>Call Discord and refresh both channel + role cache for studios.</CardDescription>
          </CardHeader>
          <CardContent className={styles.summary}>
            <span className={styles.summaryCell}>
              <b>Status</b>
              <small>{syncMutation.isPending ? "Sync in progress" : cacheErrors.length ? "Cache unavailable" : syncStatus}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Synced channels</b>
              <small>{channelsQuery.data?.ok ? channels.length : "—"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Cached roles</b>
              <small>{rolesQuery.data?.ok ? roles.length : "—"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Last synced</b>
              <small>{channelsQuery.data?.ok ? formatDate(syncedAt) : "—"}</small>
            </span>
          </CardContent>
          <CardFooter className={cn("home-card-actions", styles.actions)}>
            <StatusPill state={cacheErrors.length ? "blocked" : syncStatus}>{loading ? "Loading cache" : "Channels"}</StatusPill>
            <Button onClick={() => syncMutation.mutate()} disabled={!canSync}>
              <RefreshCwIcon data-icon="inline-start" />
              {syncMutation.isPending ? "Syncing..." : "Sync Discord Data"}
            </Button>
            <Button
              variant="outline"
              onClick={() => void Promise.all([channelsQuery.refetch(), rolesQuery.refetch()])}
              disabled={loading || syncMutation.isPending}
            >
              Refresh cached list
            </Button>
            <DiscordSessionButton
              overview={overview}
              session={session}
              returnTo="/admin/channels"
              isFetching={syncMutation.isPending}
              compact={true}
            />
          </CardFooter>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Channel health</CardTitle>
            <CardDescription>Permission and webhook signal for cached channels.</CardDescription>
          </CardHeader>
          <CardContent className={styles.summary}>
            <span className={styles.summaryCell}>
              <b>Send-capable</b>
              <small>{channelsQuery.data?.ok ? sendableChannels.length : "—"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>With healthy webhooks</b>
              <small>{channelsQuery.data?.ok ? healthyWebhooks.length : "—"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Error rows</b>
              <small>{channelsQuery.data?.ok ? channels.filter((channel) => Boolean(channel.last_error)).length : "—"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Translation-enabled</b>
              <small>{channelsQuery.data?.ok ? channels.filter((channel) => channel.translation_enabled).length : "—"}</small>
            </span>
          </CardContent>
        </Card>

        <Card className={cn(styles.card, styles.wideCard)}>
          <CardHeader>
            <CardTitle>Cached channels</CardTitle>
            <CardDescription>
              Search and verify the channels loaded from Discord cache before using studio actions.
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <Input
              placeholder="Search channels by name, ID, or type..."
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              aria-label="Search cached channels"
              autoComplete="off"
            />
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Channel</TableHead>
                  <TableHead>Kind</TableHead>
                  <TableHead>Permission</TableHead>
                  <TableHead>Webhook</TableHead>
                  <TableHead>Last sync</TableHead>
                  <TableHead>Last error</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {filteredChannels.length > 0 ? (
                  filteredChannels.map((channel) => (
                    <TableRow key={channel.channel_id}>
                      <TableCell>
                        <div>
                          <strong>{channel.name ?? "(unnamed)"}</strong>
                          <small className="text-xs text-muted-foreground">{channel.channel_id}</small>
                        </div>
                      </TableCell>
                      <TableCell>{channel.kind}</TableCell>
                      <TableCell>{channelSummary(channel)}</TableCell>
                      <TableCell>{channel.webhook_healthy ? "Healthy" : channel.webhook_exists ? "Needs review" : "Missing"}</TableCell>
                      <TableCell>{formatDate(channel.last_synced_at)}</TableCell>
                      <TableCell className="max-w-[160px] truncate">{channel.last_error || "—"}</TableCell>
                    </TableRow>
                  ))
                ) : (
                  <TableRow>
                    <TableCell colSpan={6}>
                      <div className="py-4 text-sm text-muted-foreground">
                        {channelsQuery.isFetching ? "Loading channels…"
                          : !channelsQuery.data?.ok ? "The channel list is unavailable."
                          : channels.length ? "No matching channels. Try a broader search."
                          : "No cached channels yet. Run a sync to populate this list."}
                      </div>
                    </TableCell>
                  </TableRow>
                )}
              </TableBody>
            </Table>
          </CardContent>
          {cacheErrors.length > 0 && (
            <Alert className={styles.emptyState} role="alert" variant="destructive">
              <AlertTitle>Discord cache unavailable</AlertTitle>
              <AlertDescription>{cacheErrors.join(" ")} Refresh the cached list to retry.</AlertDescription>
            </Alert>
          )}
        </Card>
      </section>

      {channelsQuery.isFetching && (
        <Alert className={styles.saveAlert}>
          <AlertTitle>Loading channels</AlertTitle>
          <AlertDescription>Fetching the cached channel list for this guild.</AlertDescription>
        </Alert>
      )}

      <Card className={styles.card}>
        <CardHeader>
          <CardTitle>Quick next steps</CardTitle>
          <CardDescription>When sync completes, return to modules that use channel selectors.</CardDescription>
        </CardHeader>
        <CardFooter className="home-card-actions">
          <Button asChild variant="outline">
            <Link href="/admin/commands/studio">Open command studio</Link>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/roles">Open role studio</Link>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/tickets/studio">Open tickets studio</Link>
          </Button>
        </CardFooter>
      </Card>

      {syncResult && (
        <Alert className={styles.saveAlert} role={syncResult?.ok === false ? "alert" : "status"} variant={syncResult?.ok === false ? "destructive" : "default"}>
          <AlertTitle>{syncResult?.ok === false ? "Sync failed" : "Sync status"}</AlertTitle>
          <AlertDescription>
            {syncResult?.ok === false
              ? syncResult.error ?? `HTTP ${syncResult.status}`
              : `Discord cache refreshed with ${syncResult.payload?.channels.length} channels and ${syncResult.payload?.roles.length} roles.`}
          </AlertDescription>
        </Alert>
      )}
    </div>
  );
}
