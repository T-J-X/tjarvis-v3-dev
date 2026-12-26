"use client";

import Link from "next/link";
import { useMemo, useState } from "react";
import {
  CalendarClockIcon,
  EyeIcon,
  LockKeyholeIcon,
  PlusIcon,
  SendIcon,
  UploadIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { usePublishingStatus } from "@/components/shared/api-health-provider";

import {
  type AdminApiResult as ApiResult,
  fetchAdminApi,
  discordChannelsQuery,
  type DiscordChannelRecord,
  isMessageChannel,
} from "@/lib/admin-api";
import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Textarea } from "@/components/ui/textarea";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, type ReadinessState } from "@/components/shared/status";
import {
  DiscordPreviewCard,
  GlassPanel,
  LiveDiscordCard,
  MetricTile,
  ProofChecklist,
  StudioStepper,
  type ProofItem,
  type StudioStep,
} from "@/components/dashboard/dashboard-kit";

import styles from "./studio-workbench.module.css";
import { eventTime } from "./event-time";

type EventRecord = Record<string, unknown>;
type EventSourceRecord = {
  id: string;
  guild_id: string;
  source_kind: "json" | "ics";
  name: string;
  config: Record<string, unknown>;
  enabled: boolean;
  created_at?: string;
  updated_at?: string;
};
type EventSeriesRecord = EventRecord;
type EventReminderRecord = EventRecord;

type EventsPayload = {
  events?: EventRecord[];
};

type EventSourceKind = "manual" | "json" | "ics" | "discord_sync";

type EventSourcesPayload = {
  sources: EventSourceRecord[];
};

type EventSeriesPayload = {
  series?: EventSeriesRecord[];
};

type EventRemindersPayload = {
  reminders?: EventReminderRecord[];
};

type EventFeedPayload = {
  source_id: string;
  count: number;
  events: EventRecord[];
};

type EventFeedPreviewPayload = EventFeedPayload & {
  previews: Array<{ content: string }>;
};

type EventFeedIngestPayload = EventFeedPayload & {
  run_id: string;
};

type EventAnnouncePayload = {
  event_id: string;
  event_post_id: string;
  dry_run: boolean;
  job_id: string;
  delivery_id: string;
  preview: { content: string };
};

function nonblankString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function validSource(source: EventSourceRecord, guildId: string) {
  return source?.guild_id === guildId && typeof source.id === "string"
    && /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(source.id)
    && (source.source_kind === "json" || source.source_kind === "ics")
    && nonblankString(source.name) && typeof source.enabled === "boolean"
    && source.config !== null && typeof source.config === "object" && !Array.isArray(source.config)
    && (!("announcement_channel_id" in source.config) || nonblankString(source.config.announcement_channel_id));
}

function validSourceReceipt(source: EventSourceRecord, guildId: string) {
  return validSource(source, guildId)
    && nonblankString(source.created_at) && Number.isFinite(Date.parse(source.created_at))
    && nonblankString(source.updated_at) && Number.isFinite(Date.parse(source.updated_at));
}

function validFeed(payload: EventFeedPayload, sourceId: string, guildId: string) {
  return payload.source_id === sourceId
    && (!("guild_id" in payload) || payload.guild_id === guildId)
    && Array.isArray(payload.events) && payload.count === payload.events.length
    && payload.events.every((event) =>
      nonblankString(event?.title) && nonblankString(event.starts_at)
      && (!("guild_id" in event) || event.guild_id === guildId)
      && (!("event_source_id" in event) || event.event_source_id === sourceId));
}

function validIngest(payload: EventFeedIngestPayload, sourceId: string, guildId: string) {
  return validFeed(payload, sourceId, guildId) && nonblankString(payload.run_id)
    && payload.events.every((event) => {
      // Rust inserts EventRecord.id and lists EventSummaryRecord.event_id.
      const id = eventId(event);
      return id !== null && (!("id" in event) || event.id === id)
        && (!("event_id" in event) || event.event_id === id)
        && event.guild_id === guildId && event.event_source_id === sourceId;
    });
}

function validAnnouncement(payload: EventAnnouncePayload, id: string, guildId: string, dryRun: boolean) {
  return payload.event_id === id && (!("guild_id" in payload) || payload.guild_id === guildId)
    && nonblankString(payload.job_id) && nonblankString(payload.event_post_id)
    && nonblankString(payload.delivery_id) && typeof payload.dry_run === "boolean"
    && (!dryRun || payload.dry_run)
    && nonblankString(payload.preview?.content);
}

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const eventSteps = [
  { id: "source", label: "Source", detail: "Manual, JSON, or ICS" },
  { id: "schedule", label: "Schedule", detail: "Time and channel" },
  { id: "preview", label: "Preview", detail: "Discord message" },
  { id: "publish", label: "Test / Publish", detail: "Proof before live" },
] satisfies StudioStep[];

function EventChannelSelect({ id, channels, value, onChange, loading, error, placeholder }: {
  id: string;
  channels: DiscordChannelRecord[];
  value: string;
  onChange: (id: string) => void;
  loading: boolean;
  error?: string;
  placeholder: string;
}) {
  const missing = value && !channels.some((channel) => channel.channel_id === value);
  const hint = loading ? "Loading channels…" : error || (missing ? `Channel ${value} is unavailable.` : "No sendable channels.");
  return (
    <>
      <Select value={missing ? "" : value} onValueChange={(id) => onChange(id === "none" ? "" : id)}
        disabled={loading || channels.length === 0}>
        <SelectTrigger id={id} className={styles.selectTrigger}>
          <SelectValue placeholder={placeholder} />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="none">{placeholder}</SelectItem>
          {channels.map((channel) => (
            <SelectItem key={channel.channel_id} value={channel.channel_id}>
              #{channel.name ?? channel.channel_id} · {channel.kind}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {(missing || channels.length === 0) && (
        <p className="text-sm text-muted-foreground">
          {hint} {!loading && <Link className="underline" href="/admin/channels">Sync channels</Link>}
        </p>
      )}
    </>
  );
}

export function EventsCalendarWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const calendar = useEventsCalendarData(overview.guildId);
  const channelsQuery = useQuery(discordChannelsQuery(overview.guildId));
  const channels = channelsQuery.data?.payload?.channels.filter(isMessageChannel) ?? [];
  const canWrite = session.authenticated && session.guild_id === overview.guildId;
  const publishing = usePublishingStatus();
  const publishLive = publishing.state === "live" && overview.writeMode === "live";
  const [activeStep, setActiveStep] = useState("source");
  const [sourceName, setSourceName] = useState("Manual event draft");
  const [sourceKind, setSourceKind] = useState<EventSourceKind>("manual");
  const [sourceChannelId, setSourceChannelId] = useState("");
  // Only the initial view may choose the first enabled source. A paused selection stays empty.
  const [selectedSourceId, setSelectedSourceId] = useState<string | null>(null);
  const [feedPayload, setFeedPayload] = useState(() => createSampleEventPayload());
  const [selectedEventId, setSelectedEventId] = useState("");
  const [announceChannelId, setAnnounceChannelId] = useState<string | null>(null);
  const [draftTitle, setDraftTitle] = useState("Community night");
  const [draftDescription, setDraftDescription] = useState("Join us in Discord for the next scheduled community event.");
  const [draftStartDate, setDraftStartDate] = useState(() => dateInputValue(Date.now() + 24 * 60 * 60 * 1000));
  const [draftStartTime, setDraftStartTime] = useState("19:00");
  const [draftEndDate, setDraftEndDate] = useState(() => dateInputValue(Date.now() + 24 * 60 * 60 * 1000));
  const [draftEndTime, setDraftEndTime] = useState("20:00");
  const [draftTimezone, setDraftTimezone] = useState("Europe/London");
  const [postingIdentity, setPostingIdentity] = useState("TJARVIS Events");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const sourceKindForApi = sourceKind === "ics" ? "ics" : "json";
  const sources = calendar.sources.filter((source) => source.source_kind === sourceKindForApi);
  const activeSource = sources.find((source) =>
    (selectedSourceId === null || source.id === selectedSourceId) && source.enabled
  ) ?? null;
  const activeSourceId = activeSource?.id ?? "";
  // Never substitute an unrelated event or channel if a selection disappears during a refresh.
  const activeEvent = calendar.events.find((event) => eventId(event) === selectedEventId) ?? null;
  const activeEventId = eventId(activeEvent) ?? "";
  const targetId = announceChannelId ?? sourceChannelIdFromConfig(activeSource) ?? "";
  const target = channels.find((channel) => channel.channel_id === targetId);
  const effectiveAnnounceChannelId = target?.channel_id ?? "";
  const startsAt = useMemo(() => eventTime(draftStartDate, draftStartTime, draftTimezone), [draftStartDate, draftStartTime, draftTimezone]);
  const endsAt = useMemo(() => eventTime(draftEndDate, draftEndTime, draftTimezone), [draftEndDate, draftEndTime, draftTimezone]);
  const scheduleError = sourceKind !== "manual" ? null
    : !startsAt || !endsAt ? "Enter valid dates, times and a timezone. Choose another time if the clock changes at that hour."
    : startsAt >= endsAt ? "End time must be after start time." : null;
  const manualEvent = {
    title: draftTitle.trim(),
    description: draftDescription.trim(),
    starts_at: startsAt,
    ends_at: endsAt,
    location: "Discord",
    metadata: { timezone: draftTimezone.trim(), source: "events-studio-manual" },
  };
  const eventPayload = sourceKind === "manual"
    ? scheduleError || !manualEvent.title ? "" : JSON.stringify({ events: [manualEvent] }, null, 2)
    : feedPayload;

  async function refreshCalendar() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["events-calendar-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] }),
    ]);
  }

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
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
      ToastBridge.error("Event action failed", { description: detail });
    }
  }

  function selectSource(id: string | null) {
    setSelectedSourceId(id);
    setSelectedEventId("");
    setAnnounceChannelId(null);
    setNotice(null);
    previewFeed.reset();
  }

  function updateSourceKind(value: EventSourceKind) {
    selectSource(null);
    setSourceKind(value);
    if (value === "ics") {
      setFeedPayload(createSampleIcsPayload());
      setSourceName("Admin ICS event feed");
    }
    if (value === "json") {
      setFeedPayload(createSampleEventPayload());
      setSourceName("Admin JSON event feed");
    }
    if (value === "manual") {
      setSourceName("Manual event draft");
    }
  }

  const createSource = useMutation({
    mutationFn: () =>
      fetchAdminApi<EventSourceRecord>("events/sources", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          source_kind: sourceKindForApi,
          name: sourceName.trim(),
          config: sourceChannelId.trim() ? { announcement_channel_id: sourceChannelId.trim() } : {},
          // Adding a paused source is never a request to provision a live identity.
          dry_run: true,
          ...actorPayload(),
        }),
      }, (source) => validSourceReceipt(source, overview.guildId) && !source.enabled
        && source.source_kind === sourceKindForApi && source.name === sourceName.trim()
        && Object.keys(source.config).length === (sourceChannelId.trim() ? 1 : 0)
        && source.config.announcement_channel_id === (sourceChannelId.trim() || undefined)),
    onSuccess: async (result) => {
      if (result.ok) selectSource("");
      report("Event source created", result, (source) =>
        `“${source?.name}” starts paused. Choose Enable to use it.`);
      // The write may have committed even if the receipt was lost. Never replay it.
      await refreshCalendar();
    },
  });

  const setSourceEnabled = useMutation({
    mutationFn: (source: EventSourceRecord) =>
      fetchAdminApi<EventSourceRecord>(`events/sources/${encodeURIComponent(source.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled: !source.enabled,
          ...actorPayload(),
        }),
      }, (updated) => validSourceReceipt(updated, overview.guildId)
        && updated.id === source.id && updated.enabled === !source.enabled
        && updated.source_kind === source.source_kind && updated.name === source.name
        && updated.config.announcement_channel_id === source.config.announcement_channel_id),
    onSuccess: async (result, source) => {
      if (activeSourceId === source.id || !activeSourceId) {
        selectSource(result.ok && result.payload?.enabled ? source.id : "");
      } else if (activeEvent?.event_source_id === source.id) {
        selectSource(activeSourceId);
      } else {
        // Enabling a different source must not silently switch an implicit selection.
        setSelectedSourceId(activeSourceId);
      }
      report("Event source updated", result, (updated) =>
        `“${source.name}” is ${updated?.enabled ? "enabled" : "paused"}.`);
      await refreshCalendar();
    },
  });

  const deleteSource = useMutation({
    mutationFn: (id: string) =>
      fetchAdminApi<EventSourceRecord>(`events/sources/${encodeURIComponent(id)}`, {
        method: "DELETE",
      }),
    onSuccess: async (result) => {
      report("Event source deleted", result, (payload) => {
        const deletedId = stringField(payload, "id");
        if (deletedId && deletedId === selectedSourceId) {
          setSelectedSourceId("");
        }
        return deletedId ? `Rust deleted source ${deletedId}.` : "Rust deleted the source.";
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const previewFeed = useMutation({
    mutationFn: () =>
      fetchAdminApi<EventFeedPreviewPayload>(`events/sources/${encodeURIComponent(activeSourceId)}/preview`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          payload: eventPayload,
          ...actorPayload(),
        }),
      }, (payload) => validFeed(payload, activeSourceId, overview.guildId)
        && Array.isArray(payload.previews) && payload.previews.length === payload.count
        && payload.previews.every((preview) => nonblankString(preview?.content))),
    onSuccess: (result) => {
      report("Feed preview ready", result, (payload) => {
        const count = payload?.count ?? 0;
        const first = payload?.previews?.[0]?.content;
        return first ? `${count} event(s) parsed. First preview: ${first}` : `${count} event(s) parsed from the payload.`;
      });
    },
  });

  const ingestFeed = useMutation({
    mutationFn: () =>
      fetchAdminApi<EventFeedIngestPayload>(`events/sources/${encodeURIComponent(activeSourceId)}/ingest`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          payload: eventPayload,
          ...actorPayload(),
        }),
      }, (payload) => validIngest(payload, activeSourceId, overview.guildId)),
    onSuccess: async (result) => {
      const events = result.ok ? result.payload?.events : undefined;
      setSelectedEventId(events?.length === 1 ? eventId(events[0]) ?? "" : "");
      report("Feed ingested", result, (payload) => {
        const count = payload?.count ?? payload?.events?.length ?? 0;
        return payload?.run_id ? `${count} event(s) stored. Run ${payload.run_id}.` : `${count} event(s) stored.`;
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const announceEvent = useMutation({
    mutationFn: ({ id, dryRun }: { id: string; dryRun: boolean }) =>
      fetchAdminApi<EventAnnouncePayload>(`events/${encodeURIComponent(id)}/announce`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          channel_id: effectiveAnnounceChannelId,
          dry_run: dryRun,
          alias: postingIdentity.trim() || undefined,
          ...actorPayload(),
        }),
      }, (payload) => validAnnouncement(payload, id, overview.guildId, dryRun)),
    onSuccess: async (result) => {
      report("Announcement queued", result, (payload) => {
        const mode = payload?.dry_run ? "dry-run" : "live";
        return payload?.job_id ? `${mode} webhook job ${payload.job_id} is queued.` : `${mode} webhook job is queued.`;
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const busy =
    createSource.isPending ||
    setSourceEnabled.isPending ||
    deleteSource.isPending ||
    previewFeed.isPending ||
    ingestFeed.isPending ||
    announceEvent.isPending;
  // A late preview or ingest must still refer to the same source and draft.
  const manualDraftDisabled = busy || sourceKind !== "manual";
  const previewEvent = activeEvent ?? (sourceKind === "manual" ? manualEvent
    : previewFeed.data?.payload?.events?.[0] ?? { title: "Preview the feed to see its first event" });

  const proofItems = [
    {
      label: "Admin session",
      detail: canWrite ? "Signed in to manage events for this server." : "Sign in before write controls unlock.",
      state: canWrite ? "ready" : "needs-proof",
    },
    {
      label: "Event source",
      detail: activeSource ? sourceLabel(activeSource) : "Enable or select a JSON or ICS source before ingesting.",
      state: activeSource ? "ready" : "needs-proof",
    },
    {
      label: "Preview parsed",
      detail: notice?.title === "Feed preview ready" ? notice.detail : "Send test to parse the current event payload.",
      state: notice?.title === "Feed preview ready" ? "ready" : "test-mode",
    },
    {
      label: "Live publish",
      detail: publishing.detail,
      state: publishing.state,
    },
  ] satisfies ProofItem[];

  return (
    <div className={styles.studioFlowLayout} data-testid="events-workbench">
      <main className={styles.studioFlowMain}>
        <StudioStepper steps={eventSteps} value={activeStep} onValueChange={setActiveStep} />

        <GlassPanel
          title="Events Studio"
          description="Build one event path at a time: choose a source, shape the schedule, preview Discord, then test before publishing."
          state={calendar.eventsState}
        >
          <div className={styles.statGrid}>
            <MetricTile label="Sources" value={String(calendar.sources.length)} state={calendar.sourcesState} />
            <MetricTile label="Events" value={String(calendar.events.length)} state={calendar.eventsState} />
            <MetricTile label="Next event" value={calendar.nextEventLabel} state={calendar.eventsState} />
          </div>
        </GlassPanel>

        {activeStep === "source" ? (
          <GlassPanel title="Event source" description="Pick how TJARVIS should receive event data.">
            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Source type</FieldLegend>
              <ToggleGroup
                type="single"
                variant="outline"
                className={styles.sourceKindToggle}
                disabled={busy}
                value={sourceKind}
                onValueChange={(value) => {
                  if (value === "manual" || value === "json" || value === "ics") {
                    updateSourceKind(value);
                  }
                }}
              >
                <ToggleGroupItem value="manual">Manual event</ToggleGroupItem>
                <ToggleGroupItem value="json">JSON feed</ToggleGroupItem>
                <ToggleGroupItem value="ics">ICS feed</ToggleGroupItem>
                <ToggleGroupItem value="discord_sync" disabled>Discord sync</ToggleGroupItem>
              </ToggleGroup>
            </FieldSet>
            
            <FieldSet className={styles.flowFieldSet} disabled={busy}>
                <FieldLegend>Source connection</FieldLegend>
                <p>{sourceKind === "manual" && "Manual drafts use a JSON source. "}New sources start paused. Choose Enable to use one.</p>
                <FieldGroup className={styles.formGrid}>
                  <Field>
                    <FieldLabel htmlFor="event-source-name">Source name</FieldLabel>
                    <Input id="event-source-name" value={sourceName} onChange={(event) => setSourceName(event.target.value)} />
                  </Field>
                  <Field>
                    <FieldLabel htmlFor="event-source-channel">Default posting channel</FieldLabel>
                    <EventChannelSelect
                      id="event-source-channel"
                      channels={channels}
                      loading={channelsQuery.isFetching}
                      error={channelsQuery.data?.error}
                      value={sourceChannelId}
                      onChange={setSourceChannelId}
                      placeholder="No default channel"
                    />
                  </Field>
                </FieldGroup>
                <div className={styles.buttonRow}>
                  <Button type="button" disabled={!canWrite || busy || !calendar.sourcesReady || !sourceName.trim() || Boolean(sourceChannelId && !channels.some(channel => channel.channel_id === sourceChannelId))} onClick={() => createSource.mutate()}>
                    <PlusIcon data-icon="inline-start" />
                    Create source
                  </Button>
                </div>
            </FieldSet>

            {calendar.sourcesError && (
              <Alert variant="destructive">
                <AlertTitle>Event sources unavailable</AlertTitle>
                <AlertDescription>
                  {calendar.sourcesDetail}
                  <Button type="button" size="sm" variant="outline" disabled={busy || calendar.loadingSources}
                    onClick={() => void calendar.refreshSources()}>
                    Retry
                  </Button>
                </AlertDescription>
              </Alert>
            )}
            {sources.length > 0 ? (
              <div className={styles.sourcePickerList}>
                {sources.map((source) => {
                  const { id, enabled, name } = source;
                  const updating = setSourceEnabled.isPending && setSourceEnabled.variables.id === id;
                  return (
                    <div key={id} role="group" aria-label={name} className="flex min-w-0 flex-wrap items-center gap-2">
                      <button
                        className={cn(styles.sourcePicker, "min-w-0 flex-[1_1_10rem] [overflow-wrap:anywhere]", id === activeSourceId && styles.isSelected)}
                        type="button"
                        disabled={!enabled || busy}
                        aria-pressed={id === activeSourceId}
                        onClick={() => selectSource(id)}
                      >
                        <span className="min-w-0">
                          <strong id={`event-source-${id}`}>{name}</strong>
                          <small>{sourceLabel(source)}</small>
                        </span>
                        <StatusPill state={enabled ? "ready" : "watch"}>{enabled ? "Enabled" : "Paused"}</StatusPill>
                      </button>
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        aria-describedby={`event-source-${id}`}
                        disabled={!canWrite || busy}
                        onClick={() => setSourceEnabled.mutate(source)}
                      >
                        {updating ? (enabled ? "Pausing…" : "Enabling…") : (enabled ? "Pause" : "Enable")}
                      </Button>
                    </div>
                  );
                })}
              </div>
            ) : null}

            <Accordion type="single" collapsible className={styles.advancedAccordion}>
              <AccordionItem value="payload">
                <AccordionTrigger>Advanced payload (JSON / ICS data)</AccordionTrigger>
                <AccordionContent>
                  <Textarea
                    id="event-feed-payload"
                    className={styles.payloadEditor}
                    disabled={busy}
                    value={sourceKind === "manual" ? eventPayload : feedPayload}
                    onChange={(event) => {
                      setFeedPayload(event.target.value);
                      setSelectedEventId("");
                      previewFeed.reset();
                      setNotice(null);
                    }}
                    readOnly={sourceKind === "manual"}
                  />
                </AccordionContent>
              </AccordionItem>
            </Accordion>
          </GlassPanel>
        ) : null}

        {activeStep === "schedule" ? (
          <GlassPanel title="Schedule" description="Set the owner-facing details for this event.">
            <FieldSet className={styles.flowFieldSet} disabled={manualDraftDisabled} onChangeCapture={() => { setSelectedEventId(""); setNotice(null); }}>
              <FieldLegend>Event Basics</FieldLegend>
              {sourceKind !== "manual" && <p>Feed events use the title, body and times from the source payload.</p>}
              <FieldGroup className={styles.formGrid}>
                <Field className={styles.fullSpan}>
                  <FieldLabel htmlFor="event-draft-title">Event title</FieldLabel>
                  <Input id="event-draft-title" value={draftTitle} onChange={(event) => setDraftTitle(event.target.value)} />
                </Field>
                <Field className={styles.fullSpan}>
                  <FieldLabel htmlFor="event-draft-description">Message body</FieldLabel>
                  <Textarea id="event-draft-description" value={draftDescription} onChange={(event) => setDraftDescription(event.target.value)} />
                </Field>
              </FieldGroup>
            </FieldSet>
            
            <FieldSet className={styles.flowFieldSet} disabled={manualDraftDisabled} onChangeCapture={() => { setSelectedEventId(""); setNotice(null); }}>
              <FieldLegend>Time</FieldLegend>
              <FieldGroup className={styles.formGrid}>
                <Field>
                  <FieldLabel htmlFor="event-start-date">Start date</FieldLabel>
                  <Input id="event-start-date" type="date" value={draftStartDate} onChange={(event) => setDraftStartDate(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-start-time">Start time</FieldLabel>
                  <Input id="event-start-time" type="time" value={draftStartTime} onChange={(event) => setDraftStartTime(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-end-date">End date</FieldLabel>
                  <Input id="event-end-date" type="date" value={draftEndDate} onChange={(event) => setDraftEndDate(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-end-time">End time</FieldLabel>
                  <Input id="event-end-time" type="time" value={draftEndTime} onChange={(event) => setDraftEndTime(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-timezone">Timezone</FieldLabel>
                  <Input id="event-timezone" value={draftTimezone} onChange={(event) => setDraftTimezone(event.target.value)} />
                </Field>
              </FieldGroup>
            </FieldSet>

            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Recurrence</FieldLegend>
              <FieldGroup className={styles.formGrid}>
                <Field>
                  <FieldLabel>Repeat schedule</FieldLabel>
                  <ToggleGroup type="single" variant="outline" value="none" disabled>
                    <ToggleGroupItem value="none">None</ToggleGroupItem>
                    <ToggleGroupItem value="daily">Daily</ToggleGroupItem>
                    <ToggleGroupItem value="weekly">Weekly</ToggleGroupItem>
                    <ToggleGroupItem value="monthly">Monthly</ToggleGroupItem>
                  </ToggleGroup>
                </Field>
              </FieldGroup>
            </FieldSet>

            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Discord Delivery</FieldLegend>
              <p>This form queues a single announcement. Recurring posts, reminders and role mentions require separate configuration.</p>
              <FieldGroup className={styles.formGrid}>
                <Field>
                  <FieldLabel htmlFor="event-announcement-channel">Target channel</FieldLabel>
                  <EventChannelSelect
                    id="event-announcement-channel"
                    channels={channels}
                    loading={channelsQuery.isFetching}
                    error={channelsQuery.data?.error}
                    value={targetId}
                    onChange={setAnnounceChannelId}
                    placeholder="Choose a channel"
                  />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-mention-role">Mention role</FieldLabel>
                  <Input id="event-mention-role" placeholder="No role mention" disabled />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-reminder">Reminder timing</FieldLabel>
                  <Input id="event-reminder" placeholder="No reminders" disabled />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-posting-identity">Posting identity</FieldLabel>
                  <Input id="event-posting-identity" value={postingIdentity} onChange={(event) => setPostingIdentity(event.target.value)} />
                </Field>
              </FieldGroup>
            </FieldSet>
          </GlassPanel>
        ) : null}

        {activeStep === "preview" ? (
          <GlassPanel title="Review schedule layout" description="Ensure your event fits into the week appropriately.">
            <div className={styles.weekStrip}>
              {weekdays.map((day, index) => {
                const dayEvents = calendar.events.filter((event) => eventWeekday(event) === index);
                return (
                  <span className={dayEvents.length > 0 ? styles.hasEvent : undefined} key={day}>
                    <b>{day}</b>
                    <small>{dayEvents.length > 0 ? `${dayEvents.length} event(s)` : "Open"}</small>
                  </span>
                );
              })}
            </div>
          </GlassPanel>
        ) : null}

        {activeStep === "publish" ? (
          <GlassPanel title="Test / Publish" description="Send a test parse, store the event, then queue the announcement only when proof is clean.">
            <div className={styles.receiptActions}>
              <Button
                type="button"
                variant="outline"
                disabled={!canWrite || busy || !activeSourceId || !eventPayload.trim()}
                onClick={() => previewFeed.mutate()}
              >
                <EyeIcon data-icon="inline-start" />
                Send test
              </Button>
              <Button
                type="button"
                disabled={!canWrite || busy || !activeSourceId || !eventPayload.trim()}
                onClick={() => ingestFeed.mutate()}
              >
                <UploadIcon data-icon="inline-start" />
                Store event
              </Button>
              <Button
                type="button"
                disabled={!canWrite || busy || !activeEventId || !effectiveAnnounceChannelId}
                onClick={() => announceEvent.mutate({ id: activeEventId, dryRun: !publishLive })}
              >
                <SendIcon data-icon="inline-start" />
                {publishLive ? "Queue live announcement" : "Queue test announcement"}
              </Button>
              <Button asChild variant="outline">
                <Link href="/admin/doctor">Run Doctor</Link>
              </Button>
            </div>
            <p className={styles.publishNote}>
              {activeEvent && target
                ? `Selected “${eventTitle(activeEvent)}” for #${target.name ?? target.channel_id}.`
                : "Select a stored event and a target channel to queue its announcement."}
            </p>
          </GlassPanel>
        ) : null}

        {scheduleError && <Alert variant="destructive"><AlertTitle>Check the schedule</AlertTitle><AlertDescription>{scheduleError}</AlertDescription></Alert>}
        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            <StatusIcon state={notice.state} />
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}

        <GlassPanel title="Recent events" description="Stored event records and queue actions from the Rust event API." state={calendar.eventsState}>
          {calendar.events.length > 0 ? (
            <Table className={styles.eventTable}>
              <TableHeader>
                <TableRow>
                  <TableHead>Event</TableHead>
                  <TableHead>When</TableHead>
                  <TableHead>Status</TableHead>
                  <TableHead>Webhook</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {calendar.events.slice(0, 8).map((event) => {
                  const id = eventId(event);
                  if (!id) return null;
                  return (
                    <TableRow data-state={id === activeEventId ? "selected" : undefined} key={id}>
                      <TableCell>
                        <button className={styles.textPickButton} type="button" disabled={busy} onClick={() => setSelectedEventId(id)}>
                          <strong>{eventTitle(event)}</strong>
                          <small>{stringField(event, "location") ?? "No location set"}</small>
                        </button>
                      </TableCell>
                      <TableCell>{eventTimeLabel(event)}</TableCell>
                      <TableCell>{stringField(event, "instance_status") ?? "scheduled"}</TableCell>
                      <TableCell>
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          disabled={!canWrite || busy || !id || !effectiveAnnounceChannelId}
                          onClick={() => {
                            setSelectedEventId(id);
                            announceEvent.mutate({ id, dryRun: !publishLive });
                          }}
                        >
                          <SendIcon data-icon="inline-start" />
                          {publishLive ? "Queue live" : "Queue test"}
                        </Button>
                      </TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          ) : (
            <Empty className={styles.emptyState}>
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <CalendarClockIcon />
                </EmptyMedia>
                <EmptyTitle>No stored events yet</EmptyTitle>
                <EmptyDescription>Create a source, send a test, then queue the event.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          )}
        </GlassPanel>
      </main>

      <aside className={styles.studioRail}>
        <DiscordPreviewCard
          author={postingIdentity}
          avatar="EV"
          title={eventTitle(previewEvent)}
          body={eventAnnouncementText(previewEvent)}
          meta={[target ? `#${target.name ?? target.channel_id}` : "Pick target channel", activeEvent ? "Stored event" : "Draft"]}
          state={publishing.state}
        />
        <LiveDiscordCard
          title="Live Discord"
          detail={publishing.detail}
          state={publishing.state}
          indicators={[
            { id: "session", label: canWrite ? "Signed in" : "Login needed", state: canWrite ? "ready" : "needs-proof" },
            { id: "sources", label: `Sources · ${calendar.sourcesLabel}`, state: calendar.sourcesState },
            { id: "events", label: `Events · ${calendar.eventsLabel}`, state: calendar.eventsState },
          ]}
        />
        <GlassPanel title="Proof checklist" description="Only blocked or proof-needed states should pull owner attention.">
          <ProofChecklist items={proofItems} />
        </GlassPanel>
        {!canWrite ? (
          <Alert className={styles.resultAlert}>
            <LockKeyholeIcon />
            <AlertTitle>Discord login required</AlertTitle>
            <AlertDescription>Sign in to this server as an administrator to change sources, import events or queue announcements.</AlertDescription>
          </Alert>
        ) : null}
      </aside>
    </div>
  );
}

export function EventsCalendarPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const calendar = useEventsCalendarData(overview.guildId);
  const event = calendar.events[0] ?? null;

  return (
    <div className={cn(styles.previewPanel, styles.eventsPreviewPanel)} data-testid="events-preview-panel">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Discord Preview</p>
            <h3>Announcement payload</h3>
          </div>
          <StatusPill state={calendar.eventsState}>{calendar.eventsLabel}</StatusPill>
        </div>

        {event ? (
          <div className={styles.previewEventDetails}>
            <strong>{eventTitle(event)}</strong>
            <span>{eventTimeLabel(event)}</span>
            <p>{stringField(event, "description") ?? "No description set in Rust."}</p>
            <small>{stringField(event, "location") ?? "No location set"}</small>
          </div>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <CalendarClockIcon />
              </EmptyMedia>
              <EmptyTitle>No event preview available</EmptyTitle>
              <EmptyDescription>Ingest a feed in Configurations to render a real event preview.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </section>

      <section className={styles.eventsDiscordCard} aria-label="Events Discord preview">
        <div className={styles.eventsDiscordMessage}>
          <strong>TJARVIS Events</strong>
          <p>{event ? eventTitle(event) : "No event selected"}</p>
          <small>{event ? eventAnnouncementText(event) : "Rust has not returned a stored event for preview yet."}</small>
          <span>
            {session.authenticated && session.guild_id === overview.guildId
              ? "Open the calendar studio to queue an announcement for this server."
              : "Discord login is required before Rust accepts announcement writes."}
          </span>
        </div>
      </section>
    </div>
  );
}

export function EventsCalendarProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const calendar = useEventsCalendarData(overview.guildId);
  const proofRows = [
    {
      label: "Admin session",
      detail: session.authenticated
        ? `${session.username ?? "Discord user"} is authenticated for Rust writes.`
        : "Discord login is required before write controls are enabled.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Event sources",
      detail: calendar.sourcesDetail,
      state: calendar.sourcesState,
    },
    {
      label: "Event summaries",
      detail: calendar.eventsDetail,
      state: calendar.eventsState,
    },
    {
      label: "Recurring series",
      detail: calendar.seriesDetail,
      state: calendar.seriesState,
    },
    {
      label: "Reminder queue",
      detail: calendar.remindersDetail,
      state: calendar.remindersState,
    },
  ] satisfies Array<{ label: string; detail: string; state: ReadinessState }>;

  return (
    <div className={styles.proofPanel} data-testid="events-proof-panel">
      <div className={styles.proofGrid}>
        {proofRows.map((row) => (
          <article className={styles.proofCard} key={row.label}>
            <StatusIcon state={row.state} />
            <div>
              <strong>{row.label}</strong>
              <p>{row.detail}</p>
            </div>
            <StatusPill state={row.state}>{proofLabel(row.state)}</StatusPill>
          </article>
        ))}
      </div>
      <Alert className={styles.resultAlert}>
        <CalendarClockIcon />
        <AlertTitle>Rust-backed proof path</AlertTitle>
        <AlertDescription>
          Configurations can create sources, ingest feeds, and queue webhook announcements through authenticated Rust
          endpoints.
        </AlertDescription>
      </Alert>
    </div>
  );
}

function useEventsCalendarData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const eventsQuery = useEventsQuery<EventsPayload>(`events?guild_id=${guild}&limit=10`);
  const sourcesQuery = useEventsQuery<EventSourcesPayload>(`events/sources?guild_id=${guild}`,
    ({ sources }) => Array.isArray(sources) && sources.every((source) => validSource(source, guildId)));
  const seriesQuery = useEventsQuery<EventSeriesPayload>(`events/series?guild_id=${guild}&limit=10`);
  const remindersQuery = useEventsQuery<EventRemindersPayload>(`events/reminders?guild_id=${guild}&limit=10`);

  const events = useMemo(
    () => (eventsQuery.data?.ok ? eventsQuery.data.payload?.events ?? [] : []),
    [eventsQuery.data]
  );
  const sources = useMemo(
    () => (sourcesQuery.data?.ok ? sourcesQuery.data.payload?.sources ?? [] : []),
    [sourcesQuery.data]
  );
  const series = useMemo(
    () => (seriesQuery.data?.ok ? seriesQuery.data.payload?.series ?? [] : []),
    [seriesQuery.data]
  );
  const reminders = useMemo(
    () => (remindersQuery.data?.ok ? remindersQuery.data.payload?.reminders ?? [] : []),
    [remindersQuery.data]
  );

  return {
    events,
    sources,
    sourcesReady: sourcesQuery.data?.ok === true,
    sourcesError: sourcesQuery.data?.ok === false,
    loadingSources: sourcesQuery.isFetching,
    refreshSources: sourcesQuery.refetch,
    series,
    reminders,
    nextEventLabel: nextEventLabel(events),
    eventsState: stateFromResult(eventsQuery.data, eventsQuery.isFetching),
    sourcesState: stateFromResult(sourcesQuery.data, sourcesQuery.isFetching),
    seriesState: stateFromResult(seriesQuery.data, seriesQuery.isFetching),
    remindersState: stateFromResult(remindersQuery.data, remindersQuery.isFetching),
    eventsLabel: labelFromResult(eventsQuery.data, eventsQuery.isFetching),
    sourcesLabel: labelFromResult(sourcesQuery.data, sourcesQuery.isFetching),
    eventsDetail: eventsQuery.data?.ok
      ? `${events.length} event summary record(s) are visible from the Rust API.`
      : protectedDetail(eventsQuery.data, "Event summaries have not loaded."),
    sourcesDetail: sourcesQuery.data?.ok
      ? `${sources.length} event source record(s) are visible from the Rust API.`
      : protectedDetail(sourcesQuery.data, "Event sources have not loaded."),
    seriesDetail: seriesQuery.data?.ok
      ? `${series.length} recurring series record(s) are visible.`
      : protectedDetail(seriesQuery.data, "Recurring series have not loaded."),
    remindersDetail: remindersQuery.data?.ok
      ? `${reminders.length} reminder record(s) are visible.`
      : protectedDetail(remindersQuery.data, "Reminder queue has not loaded."),
  };
}

function useEventsQuery<T>(path: string, validate?: (payload: T) => boolean) {
  return useQuery({
    queryKey: ["events-calendar-workbench", path],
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
  return "Watch";
}

function stringField(record: EventRecord | null | undefined, key: string) {
  const value = record?.[key];
  return typeof value === "string" && value.trim() ? value : null;
}

function eventId(event: EventRecord | null | undefined) {
  return stringField(event, "event_id") ?? stringField(event, "id");
}

function nextEventLabel(events: EventRecord[]) {
  if (events.length === 0) {
    return "None";
  }
  return eventTitle(events[0]);
}

function eventTitle(event: EventRecord | null | undefined) {
  return stringField(event, "title") ?? stringField(event, "name") ?? "Queued event";
}

function eventWeekday(event: EventRecord) {
  const start = stringField(event, "starts_at") ?? stringField(event, "start_at") ?? stringField(event, "start_time");
  if (!start) {
    return -1;
  }
  const time = Date.parse(start);
  if (Number.isNaN(time)) {
    return -1;
  }
  const day = new Date(time).getUTCDay();
  return day === 0 ? 6 : day - 1;
}

function eventTimeLabel(event: EventRecord | null | undefined) {
  const start = stringField(event, "starts_at") ?? stringField(event, "start_at") ?? stringField(event, "start_time");
  const end = stringField(event, "ends_at") ?? stringField(event, "end_at") ?? stringField(event, "end_time");
  if (!start) {
    return "No start time";
  }
  const startLabel = formatDateTime(start);
  return end ? `${startLabel} to ${formatDateTime(end)}` : startLabel;
}

function formatDateTime(value: string) {
  const time = Date.parse(value);
  if (Number.isNaN(time)) {
    return value;
  }
  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(new Date(time));
}

function eventAnnouncementText(event: EventRecord) {
  const lines = [`When: ${eventTimeLabel(event)}`];
  const location = stringField(event, "location");
  const description = stringField(event, "description");
  if (location) {
    lines.push(`Where: ${location}`);
  }
  if (description) {
    lines.push(description);
  }
  return lines.join("\n");
}

function sourceLabel(source: EventRecord | null | undefined) {
  const channelId = sourceChannelIdFromConfig(source);
  const kind = stringField(source, "source_kind") ?? "event source";
  return channelId ? `${kind} -> ${channelId}` : kind;
}

function sourceChannelIdFromConfig(source: EventRecord | null | undefined) {
  const config = source?.config;
  if (!config || typeof config !== "object" || Array.isArray(config)) {
    return null;
  }
  const value = (config as Record<string, unknown>).announcement_channel_id;
  return typeof value === "string" && value.trim() ? value : null;
}

function dateInputValue(timestamp: number) {
  return new Date(timestamp).toISOString().slice(0, 10);
}

function createSampleEventPayload() {
  const startsAt = new Date(Date.now() + 60 * 60 * 1000).toISOString();
  const endsAt = new Date(Date.now() + 2 * 60 * 60 * 1000).toISOString();
  return JSON.stringify(
    {
      events: [
        {
          external_id: "admin-smoke-event",
          title: "Admin smoke test event",
          description: "Created from Event Studio to prove the Rust feed ingest path.",
          starts_at: startsAt,
          ends_at: endsAt,
          location: "Discord",
          url: "https://tjarvis-node.tailc69e48.ts.net/admin",
        },
      ],
      },
    null,
    2
  );
}

function createSampleIcsPayload() {
  const start = new Date(Date.now() + 60 * 60 * 1000);
  const end = new Date(Date.now() + 2 * 60 * 60 * 1000);
  return [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//TJARVIS//Events Studio//EN",
    "BEGIN:VEVENT",
    "UID:admin-smoke-event@tjarvis",
    `DTSTAMP:${icsDate(new Date())}`,
    `DTSTART:${icsDate(start)}`,
    `DTEND:${icsDate(end)}`,
    "SUMMARY:Admin smoke test event",
    "DESCRIPTION:Created from Events Studio to prove the Rust ICS ingest path.",
    "LOCATION:Discord",
    "END:VEVENT",
    "END:VCALENDAR",
  ].join("\n");
}

function icsDate(date: Date) {
  return date.toISOString().replace(/[-:]/g, "").replace(/\.\d{3}Z$/, "Z");
}
