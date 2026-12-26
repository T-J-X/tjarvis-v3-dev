"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CheckCircle2Icon,
  PlusIcon,
  PowerOffIcon,
  RadioTowerIcon,
  RefreshCwIcon,
  SaveIcon,
  SendIcon,
  ShieldCheckIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";

import {
  type AdminApiResult as ApiResult,
  fetchAdminApi,
  discordChannelsQuery,
  type DiscordChannelRecord,
  isMessageChannel,
} from "@/lib/admin-api";
import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, recordStatusLabel, type ReadinessState } from "@/components/shared/status";
import { StudioLifecyclePreview, StudioWorkflowStrip } from "@/components/studio/studio-workflow";

import { hasId, postingIntent, validPostingStatus } from "./posting-intent";
import { selectedChannel, receiptState } from "./workbench-data";
import actionTable from "./posting-actions.module.css";
import styles from "./studio-workbench.module.css";

type WebhookRecord = {
  id: string;
  guild_id: string;
  channel_id: string;
  name: string;
  avatar_url?: string | null;
  discord_webhook_id?: string | null;
  status: string;
  last_checked_at?: string | null;
  last_error?: string | null;
};

type WebhookDeliveryRecord = {
  id: string;
  webhook_id?: string | null;
  guild_id: string;
  channel_id?: string;
  module_key?: string;
  status: string;
  dry_run: boolean;
  discord_message_id?: string | null;
  error?: string | null;
  created_at?: string;
  request_metadata?: unknown;
};

type WebhooksPayload = {
  webhooks?: WebhookRecord[];
};

type WebhookDeliveriesPayload = {
  deliveries?: WebhookDeliveryRecord[];
};

type WebhookCreatePayload = {
  webhook?: WebhookRecord;
  dry_run?: boolean;
  status?: string;
  blockers?: string[];
};

type WebhookCheckPayload = {
  webhook_id?: string;
  dry_run?: boolean;
  status?: string;
  latency_ms?: number | null;
  blockers?: string[];
};

type WebhookSendPayload = {
  delivery_id?: string;
  dry_run?: boolean;
  status?: string;
  discord_message_id?: string | null;
  broad_ping_detected?: boolean;
  blockers?: string[];
};

type WebhookPatchPayload = {
  webhook?: WebhookRecord;
  status?: string;
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const defaultMessage = "Week ahead is ready.\nCheck the events channel for dates, reminders, and updates.";

const statusOptions = [
  { value: "active", label: "Live" },
  { value: "dry_run", label: "Test mode" },
  { value: "disabled", label: "Disabled" },
  { value: "failed", label: "Failed" },
  { value: "blocked", label: "Blocked" },
] as const;

export function PostingIdentitiesWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const registry = usePostingIdentityData(overview.guildId);
  const publishing = usePublishingStatus();
  const { canWrite, live } = postingIntent(overview, session, publishing.state, useApiHealth().mode?.guildId);
  const [aliasName, setAliasName] = useState("TJARVIS Events");
  const [avatarUrl, setAvatarUrl] = useState("");
  const [channelId, setChannelId] = useState("");
  const [selectedWebhookId, setSelectedWebhookId] = useState("");
  const [sampleMessage, setSampleMessage] = useState(defaultMessage);
  const [editName, setEditName] = useState("");
  const [editAvatarUrl, setEditAvatarUrl] = useState("");
  const [editStatus, setEditStatus] = useState("dry_run");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const preferredChannelId = preferredPostingChannelId(registry.channelOptions);
  const effectiveChannelId = selectedChannel(channelId, registry.channelOptions, preferredChannelId);
  const createLive = live && registry.channelOptions.some((row) =>
    row.channel_id === effectiveChannelId && row.bot_can_manage_webhooks === true);
  const activeWebhook = selectedWebhookId
    ? registry.webhooks.find((webhook) => webhook.id === selectedWebhookId) ?? null
    : registry.webhooks[0] ?? null;
  const editableWebhook = selectedWebhookId ? activeWebhook : null;
  const previewName = activeWebhook?.name || aliasName || "TJARVIS Events";
  const previewAvatar = activeWebhook?.avatar_url || avatarUrl;

  function checkLive(webhook: WebhookRecord) {
    return live && webhook.guild_id === overview.guildId && hasId(webhook.discord_webhook_id)
      && webhook.status !== "disabled" && webhook.status !== "dry_run"
      && !!selectedChannel(webhook.channel_id, registry.channelOptions);
  }

  function sendLive(webhook: WebhookRecord) {
    return checkLive(webhook) && webhook.status === "active";
  }

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  function selectWebhook(webhook: WebhookRecord) {
    setSelectedWebhookId(webhook.id);
    setEditName(webhook.name);
    setEditAvatarUrl(webhook.avatar_url ?? "");
    setEditStatus(webhook.status || "dry_run");
  }

  async function refreshRegistry() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["posting-identities-workbench"] }),
      queryClient.invalidateQueries({ queryKey: discordChannelsQuery(overview.guildId).queryKey }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] }),
    ]);
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    const detail = result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`;
    setNotice({
      state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
      title: result.ok ? title : `${title} failed`,
      detail,
    });
    if (result.ok) {
      ToastBridge.success(title, { description: detail });
    } else {
      ToastBridge.error(title, { description: result.error ?? `Action failed (HTTP ${result.status})` });
    }
  }

  const createIdentity = useMutation({
    mutationFn: (dryRun: boolean) =>
      fetchAdminApi<WebhookCreatePayload>("webhooks", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          channel_id: effectiveChannelId,
          name: aliasName.trim(),
          avatar_url: avatarUrl.trim() || null,
          dry_run: dryRun,
          ...actorPayload(),
        }),
      }, (receipt) => validPostingStatus(dryRun, receipt, "active")
        && !!receipt.webhook && hasId(receipt.webhook.id)
        && receipt.webhook.guild_id === overview.guildId && receipt.webhook.channel_id === effectiveChannelId
        && receipt.webhook.name === aliasName.trim() && receipt.webhook.status === receipt.status
        && (receipt.dry_run ? receipt.webhook.discord_webhook_id == null : hasId(receipt.webhook.discord_webhook_id))),
    onSuccess: async (result) => {
      report("Posting identity created", result, (payload) => {
        const webhook = payload?.webhook;
        if (webhook?.id) {
          selectWebhook(webhook);
        }
        const mode = payload?.dry_run ? "test mode" : "live mode";
        return webhook ? `${webhook.name} is stored for ${shortChannel(webhook.channel_id)} in ${mode}.` : `Rust stored the identity in ${mode}.`;
      });
      if (result.ok) {
        await refreshRegistry();
      }
    },
  });

  const checkIdentity = useMutation({
    mutationFn: ({ id, dryRun }: { id: string; dryRun: boolean }) =>
      fetchAdminApi<WebhookCheckPayload>(`webhooks/${encodeURIComponent(id)}/check`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ dry_run: dryRun }),
      }, (receipt) => validPostingStatus(dryRun, receipt, "active") && receipt.webhook_id === id),
    onSuccess: async (result) => {
      report("Webhook checked", result, (payload) => {
        if (payload?.dry_run) {
          return "Rust recorded a test check without contacting Discord.";
        }
        return typeof payload?.latency_ms === "number"
          ? `Discord webhook responded in ${payload.latency_ms}ms.`
          : `Webhook status is ${recordStatusLabel(payload?.status)}.`;
      });
      if (result.ok) {
        await refreshRegistry();
      }
    },
  });

  const sendMessage = useMutation({
    mutationFn: ({ webhook, dryRun }: { webhook: WebhookRecord; dryRun: boolean }) =>
      fetchAdminApi<WebhookSendPayload>(`webhooks/${encodeURIComponent(webhook.id)}/send`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          content: sampleMessage,
          alias: webhook.name,
          avatar_url: webhook.avatar_url || null,
          dry_run: dryRun,
          ...actorPayload(),
        }),
      }, (receipt) => validPostingStatus(dryRun, receipt, "sent") && hasId(receipt.delivery_id)
        && (receipt.dry_run ? receipt.discord_message_id == null : hasId(receipt.discord_message_id))),
    onSuccess: async (result) => {
      report("Message delivery", result, (payload) => {
        const mode = payload?.dry_run ? "test mode" : "live";
        const id = payload?.discord_message_id || payload?.delivery_id;
        return id ? `${mode} send recorded as ${id}.` : `${mode} send recorded by Rust.`;
      });
      if (result.ok) {
        await refreshRegistry();
      }
    },
  });

  const updateIdentity = useMutation({
    mutationFn: (webhook: WebhookRecord) =>
      fetchAdminApi<WebhookPatchPayload>(`webhooks/${encodeURIComponent(webhook.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          name: editName.trim() || webhook.name,
          avatar_url: editAvatarUrl.trim() || null,
          clear_avatar_url: !editAvatarUrl.trim(),
          status: editStatus,
          ...actorPayload(),
        }),
      }, (receipt) => receipt.webhook?.id === webhook.id && receipt.webhook.guild_id === overview.guildId
        && receipt.webhook.channel_id === webhook.channel_id && receipt.webhook.status === editStatus),
    onSuccess: async (result) => {
      report("Posting identity saved", result, (payload) => {
        const webhook = payload?.webhook;
        if (webhook?.id) {
          selectWebhook(webhook);
        }
        return webhook ? `${webhook.name} is now ${recordStatusLabel(webhook.status)}.` : `Rust updated the identity.`;
      });
      if (result.ok) {
        await refreshRegistry();
      }
    },
  });

  const deactivateIdentity = useMutation({
    mutationFn: (webhook: WebhookRecord) =>
      fetchAdminApi<WebhookPatchPayload>(`webhooks/${encodeURIComponent(webhook.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          status: "disabled",
          ...actorPayload(),
        }),
      }, (receipt) => receipt.webhook?.id === webhook.id && receipt.webhook.guild_id === overview.guildId
        && receipt.webhook.channel_id === webhook.channel_id && receipt.webhook.status === "disabled"),
    onSuccess: async (result) => {
      report("Posting identity deactivated", result, (payload) => {
        const webhook = payload?.webhook;
        if (webhook?.id) {
          selectWebhook(webhook);
        }
        return webhook ? `${webhook.name} is disabled and will not send.` : "Rust disabled the identity.";
      });
      if (result.ok) {
        await refreshRegistry();
      }
    },
  });

  const busy =
    registry.isFetching ||
    createIdentity.isPending ||
    checkIdentity.isPending ||
    sendMessage.isPending ||
    updateIdentity.isPending ||
    deactivateIdentity.isPending;

  return (
    <div className={cn(styles.workbench, styles.postingWorkbench)} data-testid="posting-identities-workbench">
      <section className={cn(styles.livePanel, actionTable.region)}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Alias Poster</p>
            <h3>Posting identities</h3>
          </div>
          <StatusPill state={registry.webhooksState}>{registry.webhooksLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <IdentityStat label="Identities" value={String(registry.webhooks.length)} state={registry.webhooksState} />
          <IdentityStat label="Ready to send" value={String(registry.readyWebhookCount)} state={registry.readyWebhookCount > 0 ? "ready" : "watch"} />
          <IdentityStat label="Receipts" value={String(registry.deliveries.length)} state={registry.deliveriesState} />
        </div>

        <StudioWorkflowStrip
          label="Posting identity workflow"
          steps={[
            { label: "Configure", detail: "Name and channel", state: aliasName.trim() && effectiveChannelId ? "ready" : "watch" },
            { label: "Preview", detail: "Discord identity", state: previewName ? "ready" : "watch" },
            { label: activeWebhook && sendLive(activeWebhook) ? "Send live" : "Send test", detail: publishing.label, state: publishing.state },
            { label: "Proof", detail: registry.deliveries.length ? "Receipt saved" : "No receipts", state: registry.deliveriesState },
            { label: "Set live", detail: "Explicit status", state: activeWebhook && webhookState(activeWebhook) === "ready" ? "ready" : "needs-proof" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Create posting identity</FieldLegend>
          <FieldDescription>
            {createLive ? "Creating this identity provisions a Discord webhook in the selected channel." : "A test identity stays in Rust without creating a Discord webhook."}
          </FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="posting-alias-name">Alias name</FieldLabel>
              <Input
                id="posting-alias-name"
                value={aliasName}
                onChange={(event) => setAliasName(event.target.value)}
              />
            </Field>
            <Field>
              <FieldLabel htmlFor="posting-avatar-url">Avatar URL</FieldLabel>
              <Input
                id="posting-avatar-url"
                placeholder="https://cdn.example/avatar.png"
                value={avatarUrl}
                onChange={(event) => setAvatarUrl(event.target.value)}
              />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel>Target channel</FieldLabel>
              <ChannelSelect
                channels={registry.channelOptions}
                value={effectiveChannelId}
                onValueChange={setChannelId}
              />
              <FieldDescription>
                {channelId && !effectiveChannelId ? "The selected channel is unavailable. Choose another channel." : "Live creation requires a sendable channel and Manage Webhooks."}
              </FieldDescription>
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !aliasName.trim() || !effectiveChannelId}
              onClick={() => createIdentity.mutate(!createLive)}
            >
              <PlusIcon data-icon="inline-start" />
              {createLive ? "Create live identity" : "Create test identity"}
            </Button>
          </div>
        </FieldSet>

        {registry.webhooks.length > 0 ? (
          <Table className={cn(styles.sourceTable, actionTable.table)}>
            <TableHeader>
              <TableRow>
                <TableHead>Alias</TableHead>
                <TableHead>Channel</TableHead>
                <TableHead>Avatar</TableHead>
                <TableHead>Discord state</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {registry.webhooks.map((webhook) => (
                <TableRow data-state={webhook.id === selectedWebhookId ? "selected" : undefined} key={webhook.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectWebhook(webhook)}>
                      <strong>{webhook.name}</strong>
                      <small>Select to edit this sender</small>
                    </button>
                  </TableCell>
                  <TableCell>{channelLabelById(registry.channels, webhook.channel_id)}</TableCell>
                  <TableCell>
                    <IdentityAvatar name={webhook.name} avatarUrl={webhook.avatar_url} />
                  </TableCell>
                  <TableCell>{webhook.discord_webhook_id ? "Webhook ready" : "Test mode record"}</TableCell>
                  <TableCell>
                    <StatusPill state={webhookState(webhook)}>{recordStatusLabel(webhook.status)}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <div className={styles.actionButtons}>
                      <Button type="button" size="sm" variant="outline" onClick={() => checkIdentity.mutate({ id: webhook.id, dryRun: !checkLive(webhook) })} disabled={!canWrite || busy || webhook.status === "disabled"}>
                        <RefreshCwIcon data-icon="inline-start" />
                        {checkLive(webhook) ? "Check live" : "Test check"}
                      </Button>
                      <Button type="button" size="sm" onClick={() => sendMessage.mutate({ webhook, dryRun: !sendLive(webhook) })} disabled={!canWrite || busy || webhook.status === "disabled" || !sampleMessage.trim()}>
                        <SendIcon data-icon="inline-start" />
                        {sendLive(webhook) ? "Send live" : "Send test"}
                      </Button>
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <RadioTowerIcon />
              </EmptyMedia>
              <EmptyTitle>No posting identities yet</EmptyTitle>
              <EmptyDescription>Create the Events identity first, then reuse it from Event Studio and module builders.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            {notice.state === "blocked" ? <AlertTriangleIcon /> : <CheckCircle2Icon />}
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </section>

      <section className={styles.eventsDiscordCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Live Discord Preview</p>
            <h3>Alias output</h3>
          </span>
          <StatusPill state={publishing.state}>
            {publishing.label}
          </StatusPill>
        </div>
        <DiscordIdentityPreview name={previewName} avatarUrl={previewAvatar} content={sampleMessage} />
        <StudioLifecyclePreview
          label="Posting identity delivery preview"
          steps={[
            { label: "Sender picked", detail: previewName, state: previewName ? "ready" : "watch" },
            { label: "Channel ready", detail: effectiveChannelId ? channelLabelById(registry.channels, effectiveChannelId) : "Pick channel", state: effectiveChannelId ? "ready" : "watch" },
            { label: "Test message", detail: sampleMessage.trim() ? "Ready" : "Empty", state: sampleMessage.trim() ? "ready" : "watch" },
            { label: "Receipt stored", detail: `${registry.deliveries.length} proof(s)`, state: registry.deliveriesState },
            { label: "Live identity", detail: activeWebhook ? recordStatusLabel(activeWebhook.status) : "Not selected", state: activeWebhook ? webhookState(activeWebhook) : "needs-proof" },
          ]}
        />
        <Field className={styles.messageField}>
          <FieldLabel htmlFor="posting-test-message">Message</FieldLabel>
          <Textarea
            id="posting-test-message"
            className={styles.payloadEditor}
            value={sampleMessage}
            onChange={(event) => setSampleMessage(event.target.value)}
          />
          <FieldDescription>
            Send test records a local receipt. Send live posts this message to the channel shown in that row.
          </FieldDescription>
        </Field>
        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Edit selected identity</FieldLegend>
          <FieldDescription>
            {selectedWebhookId && !editableWebhook
              ? "The selected identity is unavailable. Select another identity to edit."
              : "Disabled identities cannot send until reactivated with stored Discord webhook material."}
          </FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="posting-edit-name">Alias name</FieldLabel>
              <Input
                id="posting-edit-name"
                value={editName}
                onChange={(event) => setEditName(event.target.value)}
                disabled={!editableWebhook}
              />
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <StatusSelect value={editStatus} onValueChange={setEditStatus} disabled={!editableWebhook} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="posting-edit-avatar">Avatar URL</FieldLabel>
              <Input
                id="posting-edit-avatar"
                placeholder="https://cdn.example/avatar.png"
                value={editAvatarUrl}
                onChange={(event) => setEditAvatarUrl(event.target.value)}
                disabled={!editableWebhook}
              />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !editableWebhook || !editName.trim()}
              onClick={() => editableWebhook && updateIdentity.mutate(editableWebhook)}
            >
              <SaveIcon data-icon="inline-start" />
              Save identity
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={!canWrite || busy || !editableWebhook || editableWebhook.status === "disabled"}
              onClick={() => editableWebhook && deactivateIdentity.mutate(editableWebhook)}
            >
              <PowerOffIcon data-icon="inline-start" />
              Deactivate
            </Button>
          </div>
        </FieldSet>
        <div className={styles.proofNote}>
          <ShieldCheckIcon />
          <p>
            {activeWebhook
              ? `${activeWebhook.name} targets ${channelLabelById(registry.channels, activeWebhook.channel_id)}. ${activeWebhook.last_error ?? "No stored webhook error."}`
              : "Create or select an identity before live posting."}
          </p>
        </div>
      </section>
    </div>
  );
}

export function PostingIdentitiesPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const registry = usePostingIdentityData(overview.guildId);
  const activeWebhook = registry.webhooks[0] ?? null;

  return (
    <div className={cn(styles.previewPanel, styles.postingPreviewPanel)}>
      <section className={styles.discordPreviewCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Alias Poster</p>
            <h3>{activeWebhook?.name ?? "TJARVIS Events"}</h3>
          </span>
          <StatusPill state={activeWebhook ? webhookState(activeWebhook) : "watch"}>
            {activeWebhook ? recordStatusLabel(activeWebhook.status) : "No alias"}
          </StatusPill>
        </div>
        <DiscordIdentityPreview
          name={activeWebhook?.name ?? "TJARVIS Events"}
          avatarUrl={activeWebhook?.avatar_url}
          content={defaultMessage}
        />
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Registry</p>
            <h3>{registry.webhooks.length} identity record(s)</h3>
          </div>
          <StatusPill state={session.authenticated ? registry.webhooksState : "needs-proof"}>
            {session.authenticated ? registry.webhooksLabel : "Login needed"}
          </StatusPill>
        </div>
        <div className={styles.itemList}>
          {registry.webhooks.slice(0, 4).map((webhook) => (
            <article className={styles.itemCard} key={webhook.id}>
              <div>
                <strong>{webhook.name}</strong>
                <StatusPill state={webhookState(webhook)}>{recordStatusLabel(webhook.status)}</StatusPill>
              </div>
              <small>{channelLabelById(registry.channels, webhook.channel_id)}</small>
            </article>
          ))}
          {registry.webhooks.length === 0 ? (
            <div className={styles.emptyCard}>Generate the Events posting identity before posting module announcements.</div>
          ) : null}
        </div>
      </section>
    </div>
  );
}

export function PostingIdentitiesProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const registry = usePostingIdentityData(overview.guildId);
  const publishing = usePublishingStatus();
  const latestDelivery = registry.deliveries[0];
  const rows = [
    {
      label: "Admin session",
      detail: session.authenticated ? `${session.username ?? "Discord user"} can manage posting identities.` : "Discord login is required.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Webhook registry",
      detail: `${registry.webhooks.length} identity record(s), ${registry.readyWebhookCount} live webhook(s), ${registry.testModeCount} test mode record(s).`,
      state: registry.webhooksState,
    },
    {
      label: "Latest receipt",
      detail: latestDelivery
        ? `${recordStatusLabel(latestDelivery.status)} ${latestDelivery.dry_run ? "test mode" : "live"} delivery for ${shortChannel(latestDelivery.channel_id)}.`
        : "No webhook delivery receipt is visible yet.",
      state: registry.deliveriesState,
    },
    {
      label: "Write mode",
      detail: publishing.detail,
      state: publishing.state,
    },
  ] as const;

  return (
    <div className={styles.proofGrid}>
      {rows.map((row) => (
        <article className={styles.proofCard} key={row.label}>
          <StatusIcon state={row.state} />
          <div>
            <strong>{row.label}</strong>
            <p>{row.detail}</p>
          </div>
          <StatusPill state={row.state}>{row.label === "Write mode" ? publishing.label : proofLabel(row.state)}</StatusPill>
        </article>
      ))}
    </div>
  );
}

function IdentityStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <small>{label}</small>
      <b>{value}</b>
      <StatusPill state={state}>{proofLabel(state)}</StatusPill>
    </span>
  );
}

function IdentityAvatar({ name, avatarUrl }: { name: string; avatarUrl?: string | null }) {
  return (
    <Avatar className={styles.identityAvatar} size="lg">
      {avatarUrl ? <AvatarImage alt="" src={avatarUrl} /> : null}
      <AvatarFallback>{initials(name)}</AvatarFallback>
    </Avatar>
  );
}

function DiscordIdentityPreview({
  name,
  avatarUrl,
  content,
}: {
  name: string;
  avatarUrl?: string | null;
  content: string;
}) {
  return (
    <div className={styles.discordMessagePreview}>
      <IdentityAvatar name={name} avatarUrl={avatarUrl} />
      <div>
        <strong>{name || "TJARVIS Events"}</strong>
        <small>BOT</small>
        <p>{content || "Write a sample message to preview the Discord output."}</p>
      </div>
    </div>
  );
}

function ChannelSelect({
  channels,
  value,
  onValueChange,
}: {
  channels: DiscordChannelRecord[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={channels.length === 0}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No synced channels"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {channels.map((channel) => (
            <SelectItem value={channel.channel_id} key={channel.channel_id}>
              {channelLabel(channel)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function StatusSelect({
  value,
  onValueChange,
  disabled,
}: {
  value: string;
  onValueChange: (value: string) => void;
  disabled?: boolean;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={disabled}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder="Select status" />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {statusOptions.map((option) => (
            <SelectItem value={option.value} key={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function usePostingIdentityData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const webhooksQuery = usePostingQuery<WebhooksPayload>(`webhooks?guild_id=${guild}`, (payload) =>
    Array.isArray(payload.webhooks) && payload.webhooks.every((row) => row?.guild_id === guildId && hasId(row.id)
      && hasId(row.channel_id) && hasId(row.name) && hasId(row.status)));
  const channelsQuery = useQuery(discordChannelsQuery(guildId));
  const deliveriesQuery = usePostingQuery<WebhookDeliveriesPayload>(`webhook-deliveries?guild_id=${guild}&limit=10`, (payload) =>
    Array.isArray(payload.deliveries) && payload.deliveries.every((row) => row?.guild_id === guildId
      && hasId(row.id) && hasId(row.status) && typeof row.dry_run === "boolean"));

  const webhooks = useMemo(
    () => (webhooksQuery.data?.ok ? webhooksQuery.data.payload?.webhooks ?? [] : []),
    [webhooksQuery.data]
  );
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const deliveries = useMemo(
    () => (deliveriesQuery.data?.ok ? deliveriesQuery.data.payload?.deliveries ?? [] : []),
    [deliveriesQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter(isMessageChannel)
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );

  return {
    webhooks,
    channels,
    channelOptions,
    deliveries,
    readyWebhookCount: webhooks.filter((webhook) => webhook.status === "active" && webhook.discord_webhook_id).length,
    testModeCount: webhooks.filter((webhook) => webhook.status === "dry_run").length,
    isFetching: webhooksQuery.isFetching || channelsQuery.isFetching || deliveriesQuery.isFetching,
    webhooksState: stateFromResult(webhooksQuery.data, webhooksQuery.isFetching),
    channelsState: stateFromResult(channelsQuery.data, channelsQuery.isFetching),
    deliveriesState: deliveriesQuery.data?.ok ? receiptState(deliveries[0]) : stateFromResult(deliveriesQuery.data, deliveriesQuery.isFetching),
    webhooksLabel: labelFromResult(webhooksQuery.data, webhooksQuery.isFetching),
    webhooksDetail: webhooksQuery.data?.ok
      ? `${webhooks.length} webhook identity record(s) are visible from Rust.`
      : protectedDetail(webhooksQuery.data, "Webhook identities have not loaded."),
    channelsDetail: channelsQuery.data?.ok
      ? `${channelOptions.length} sendable channel(s) are available.`
      : protectedDetail(channelsQuery.data, "Discord channels have not loaded."),
    deliveriesDetail: deliveriesQuery.data?.ok
      ? `${deliveries.length} delivery receipt(s) are visible.`
      : protectedDetail(deliveriesQuery.data, "Webhook receipts have not loaded."),
  };
}

function usePostingQuery<T>(path: string, validate: (payload: T) => boolean) {
  return useQuery({
    queryKey: ["posting-identities-workbench", path],
    queryFn: () => fetchAdminApi<T>(path, undefined, validate),
    staleTime: 20_000,
    retry: false,
  });
}

function stateFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean): ReadinessState {
  if (isFetching && !result) {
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

function labelFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean) {
  if (isFetching && !result) {
    return "Loading";
  }
  if (!result) {
    return "Waiting";
  }
  if (result.ok) {
    return "Rust data";
  }
  if (result.status === 401 || result.status === 403) {
    return "Session needed";
  }
  return `HTTP ${result.status}`;
}

function protectedDetail(result: ApiResult<unknown> | undefined, fallback: string) {
  if (!result) {
    return fallback;
  }
  if (result.status === 401 || result.status === 403) {
    return "Protected Rust data. Sign in once from the sidebar to inspect it.";
  }
  return result.error ?? `Rust returned HTTP ${result.status}.`;
}

function webhookState(webhook: WebhookRecord): ReadinessState {
  if (webhook.status === "active") {
    return "ready";
  }
  if (webhook.status === "dry_run") {
    return "test-mode";
  }
  if (webhook.status === "failed" || webhook.status === "blocked") {
    return "blocked";
  }
  return "watch";
}

function proofLabel(state: ReadinessState) {
  if (state === "ready") {
    return "Ready";
  }
  if (state === "needs-proof") {
    return "Locked";
  }
  if (state === "blocked") {
    return "Blocked";
  }
  if (state === "test-mode") {
    return "Test mode";
  }
  return "Watch";
}

function preferredPostingChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => /event|announce|news|general/i.test(channel.name ?? ""))?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function channelLabel(channel: DiscordChannelRecord) {
  const marker = channel.kind === "announcement" ? "announcement" : "text";
  const ready = channel.bot_can_manage_webhooks ? "webhooks" : "no webhooks";
  return `#${channel.name ?? channel.channel_id} · ${marker} · ${ready}`;
}

function channelLabelById(channels: DiscordChannelRecord[], channelId?: string | null) {
  if (!channelId) {
    return "No channel";
  }
  const channel = channels.find((item) => item.channel_id === channelId);
  return channel ? `#${channel.name ?? channel.channel_id}` : shortChannel(channelId);
}

function shortChannel(channelId?: string | null) {
  if (!channelId) {
    return "channel";
  }
  return channelId.length > 9 ? `#${channelId.slice(-6)}` : `#${channelId}`;
}

function initials(name: string) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part.charAt(0).toUpperCase())
    .join("") || "TJ";
}
