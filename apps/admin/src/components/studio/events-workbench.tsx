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

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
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

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type EventRecord = Record<string, unknown>;
type EventSourceRecord = EventRecord;
type EventSeriesRecord = EventRecord;
type EventReminderRecord = EventRecord;

type EventsPayload = {
  events?: EventRecord[];
};

type EventSourceKind = "manual" | "json" | "ics" | "discord_sync";

type EventSourcesPayload = {
  sources?: EventSourceRecord[];
};

type EventSeriesPayload = {
  series?: EventSeriesRecord[];
};

type EventRemindersPayload = {
  reminders?: EventReminderRecord[];
};

type EventFeedPreviewPayload = {
  count?: number;
  previews?: Array<{ content?: string }>;
};

type EventFeedIngestPayload = {
  count?: number;
  run_id?: string;
  events?: EventRecord[];
};

type EventAnnouncePayload = {
  dry_run?: boolean;
  job_id?: string;
  delivery_id?: string;
  preview?: { content?: string };
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const eventSteps = [
  { id: "source", label: "Source", detail: "Manual, JSON, or ICS" },
  { id: "schedule", label: "Schedule", detail: "Time, cadence, channel" },
  { id: "preview", label: "Preview", detail: "Discord message" },
  { id: "publish", label: "Test / Publish", detail: "Proof before live" },
] satisfies StudioStep[];

export function EventsCalendarWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const calendar = useEventsCalendarData(overview.guildId);
  const canWrite = session.authenticated;
  const [activeStep, setActiveStep] = useState("source");
  const [sourceName, setSourceName] = useState("Admin JSON event feed");
  const [sourceKind, setSourceKind] = useState<EventSourceKind>("manual");
  const [sourceChannelId, setSourceChannelId] = useState("");
  const [selectedSourceId, setSelectedSourceId] = useState("");
  const [feedPayload, setFeedPayload] = useState(() => createSampleEventPayload());
  const [selectedEventId, setSelectedEventId] = useState("");
  const [announceChannelId, setAnnounceChannelId] = useState("");
  const [draftTitle, setDraftTitle] = useState("Community night");
  const [draftDescription, setDraftDescription] = useState("Join us in Discord for the next scheduled community event.");
  const [draftStartDate, setDraftStartDate] = useState(() => dateInputValue(Date.now() + 24 * 60 * 60 * 1000));
  const [draftStartTime, setDraftStartTime] = useState("19:00");
  const [draftEndDate, setDraftEndDate] = useState(() => dateInputValue(Date.now() + 24 * 60 * 60 * 1000));
  const [draftEndTime, setDraftEndTime] = useState("20:00");
  const [draftTimezone, setDraftTimezone] = useState("Europe/London");
  const [draftRecurrence, setDraftRecurrence] = useState("none");
  const [draftReminder, setDraftReminder] = useState("30m");
  const [draftMentionRole, setDraftMentionRole] = useState("");
  const [postingIdentity, setPostingIdentity] = useState("TJARVIS Events");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const activeSourceId = selectedSourceId && hasRecordId(calendar.sources, selectedSourceId)
    ? selectedSourceId
    : stringField(calendar.sources[0], "id") ?? "";
  const activeSource = activeSourceId
    ? calendar.sources.find((source) => stringField(source, "id") === activeSourceId) ?? null
    : null;
  const activeEventId = selectedEventId && hasRecordId(calendar.events, selectedEventId, "event_id")
    ? selectedEventId
    : eventId(calendar.events[0]) ?? "";
  const activeEvent = activeEventId
    ? calendar.events.find((event) => eventId(event) === activeEventId) ?? null
    : null;
  const effectiveAnnounceChannelId = announceChannelId.trim() || sourceChannelIdFromConfig(activeSource) || "";
  const sourceKindForApi = sourceKind === "ics" ? "ics" : "json";
  const eventPayload = sourceKind === "manual"
    ? createManualEventPayload({
        title: draftTitle,
        description: draftDescription,
        startDate: draftStartDate,
        startTime: draftStartTime,
        endDate: draftEndDate,
        endTime: draftEndTime,
        timezone: draftTimezone,
      })
    : feedPayload;
  const previewEvent = activeEvent ?? manualPreviewEvent({
    title: draftTitle,
    description: draftDescription,
    startDate: draftStartDate,
    startTime: draftStartTime,
    endDate: draftEndDate,
    endTime: draftEndTime,
    timezone: draftTimezone,
  });

  async function refreshCalendar() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["events-calendar-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview"] }),
    ]);
  }

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    setNotice({
      state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
      title: result.ok ? title : `${title} failed`,
      detail: result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`,
    });
    if (result.ok) {
      ToastBridge.success(title, { description: successDetail(result.payload) });
    } else {
      ToastBridge.error(title, { description: result.error ?? `Action failed (HTTP ${result.status})` });
    }
  }

  function updateSourceKind(value: EventSourceKind) {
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
      requestEventsApi<EventSourceRecord>("events/sources", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          source_kind: sourceKindForApi,
          name: sourceName.trim(),
          config: sourceChannelId.trim() ? { announcement_channel_id: sourceChannelId.trim() } : {},
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Event source created", result, (payload) => {
        const id = stringField(payload, "id");
        if (id) {
          setSelectedSourceId(id);
        }
        return id ? `Rust created ${stringField(payload, "name") ?? "the source"} (${id}).` : "Rust created the source.";
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const setSourceEnabled = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      requestEventsApi<EventSourceRecord>(`events/sources/${encodeURIComponent(id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Event source updated", result, (payload) => {
        const enabled = booleanField(payload, "enabled");
        return enabled === false ? "Source is paused in Rust." : "Source is enabled in Rust.";
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const deleteSource = useMutation({
    mutationFn: (id: string) =>
      requestEventsApi<EventSourceRecord>(`events/sources/${encodeURIComponent(id)}`, {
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
      requestEventsApi<EventFeedPreviewPayload>(`events/sources/${encodeURIComponent(activeSourceId)}/preview`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          payload: eventPayload,
          ...actorPayload(),
        }),
      }),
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
      requestEventsApi<EventFeedIngestPayload>(`events/sources/${encodeURIComponent(activeSourceId)}/ingest`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          payload: eventPayload,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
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
    mutationFn: (id: string) =>
      requestEventsApi<EventAnnouncePayload>(`events/${encodeURIComponent(id)}/announce`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          channel_id: effectiveAnnounceChannelId,
          ...actorPayload(),
        }),
      }),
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

  const proofItems = [
    {
      label: "Owner session",
      detail: canWrite ? "Signed owner session can create sources and queue tests." : "Sign in before write controls unlock.",
      state: canWrite ? "ready" : "needs-proof",
    },
    {
      label: "Event source",
      detail: activeSource ? sourceLabel(activeSource) : "Create a JSON or ICS source before ingesting.",
      state: activeSource ? "ready" : "needs-proof",
    },
    {
      label: "Preview parsed",
      detail: notice?.title === "Feed preview ready" ? notice.detail : "Send test to parse the current event payload.",
      state: notice?.title === "Feed preview ready" ? "ready" : "test-mode",
    },
    {
      label: "Live publish",
      detail: overview.writeMode === "live" ? "Live Discord is armed, but queueing still requires an explicit click." : "Test mode is protecting Discord output.",
      state: overview.writeMode === "live" ? "ready" : "test-mode",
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
          <GlassPanel title="Event source" description="Pick how TJARVIS should receive event data. Manual drafts use the existing JSON feed path.">
            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Source type</FieldLegend>
              <FieldDescription>JSON and ICS are backed by the current Rust event source API.</FieldDescription>
              <ToggleGroup
                type="single"
                variant="outline"
                className={styles.sourceKindToggle}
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
            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Source record</FieldLegend>
              <FieldDescription>
                Create or select a source before sending test parses or storing events.
              </FieldDescription>
              <FieldGroup className={styles.formGrid}>
                <Field>
                  <FieldLabel htmlFor="event-source-name">Source name</FieldLabel>
                  <Input id="event-source-name" value={sourceName} onChange={(event) => setSourceName(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-source-channel">Posting channel</FieldLabel>
                  <Input
                    id="event-source-channel"
                    placeholder="Discord channel ID"
                    value={sourceChannelId}
                    onChange={(event) => setSourceChannelId(event.target.value)}
                  />
                  <FieldDescription>Optional. Rust validates webhook readiness when a channel is supplied.</FieldDescription>
                </Field>
              </FieldGroup>
              <div className={styles.buttonRow}>
                <Button type="button" disabled={!canWrite || busy || !sourceName.trim()} onClick={() => createSource.mutate()}>
                  <PlusIcon data-icon="inline-start" />
                  Create source
                </Button>
              </div>
            </FieldSet>
            {calendar.sources.length > 0 ? (
              <div className={styles.sourcePickerList}>
                {calendar.sources.map((source, index) => {
                  const id = stringField(source, "id") ?? `source-${index}`;
                  const enabled = booleanField(source, "enabled") !== false;
                  return (
                    <button
                      className={cn(styles.sourcePicker, id === activeSourceId && styles.isSelected)}
                      key={id}
                      type="button"
                      onClick={() => setSelectedSourceId(id)}
                    >
                      <span>
                        <strong>{stringField(source, "name") ?? "Unnamed source"}</strong>
                        <small>{sourceLabel(source)}</small>
                      </span>
                      <StatusPill state={enabled ? "ready" : "watch"}>{enabled ? "Enabled" : "Paused"}</StatusPill>
                    </button>
                  );
                })}
              </div>
            ) : null}
          </GlassPanel>
        ) : null}

        {activeStep === "schedule" ? (
          <GlassPanel title="Schedule" description="Set the owner-facing details first. Advanced payload output stays tucked away.">
            <FieldSet className={styles.flowFieldSet}>
              <FieldLegend>Event details</FieldLegend>
              <FieldGroup className={styles.formGrid}>
                <Field className={styles.fullSpan}>
                  <FieldLabel htmlFor="event-draft-title">Event title</FieldLabel>
                  <Input id="event-draft-title" value={draftTitle} onChange={(event) => setDraftTitle(event.target.value)} />
                </Field>
                <Field className={styles.fullSpan}>
                  <FieldLabel htmlFor="event-draft-description">Message body</FieldLabel>
                  <Textarea id="event-draft-description" value={draftDescription} onChange={(event) => setDraftDescription(event.target.value)} />
                </Field>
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
                <Field>
                  <FieldLabel htmlFor="event-reminder">Reminder timing</FieldLabel>
                  <Input id="event-reminder" value={draftReminder} onChange={(event) => setDraftReminder(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel>Recurrence</FieldLabel>
                  <ToggleGroup type="single" variant="outline" value={draftRecurrence} onValueChange={(value) => value && setDraftRecurrence(value)}>
                    <ToggleGroupItem value="none">None</ToggleGroupItem>
                    <ToggleGroupItem value="weekly">Weekly</ToggleGroupItem>
                    <ToggleGroupItem value="biweekly">Biweekly</ToggleGroupItem>
                  </ToggleGroup>
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-mention-role">Mention role</FieldLabel>
                  <Input id="event-mention-role" placeholder="@events or role ID" value={draftMentionRole} onChange={(event) => setDraftMentionRole(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-posting-identity">Posting identity</FieldLabel>
                  <Input id="event-posting-identity" value={postingIdentity} onChange={(event) => setPostingIdentity(event.target.value)} />
                </Field>
                <Field>
                  <FieldLabel htmlFor="event-announcement-channel">Target channel</FieldLabel>
                  <Input
                    id="event-announcement-channel"
                    placeholder={sourceChannelIdFromConfig(activeSource) ?? "Discord channel ID"}
                    value={announceChannelId}
                    onChange={(event) => setAnnounceChannelId(event.target.value)}
                  />
                </Field>
              </FieldGroup>
            </FieldSet>
            <Accordion type="single" collapsible className={styles.advancedAccordion}>
              <AccordionItem value="payload">
                <AccordionTrigger>Advanced payload</AccordionTrigger>
                <AccordionContent>
                  <Textarea
                    id="event-feed-payload"
                    className={styles.payloadEditor}
                    value={sourceKind === "manual" ? eventPayload : feedPayload}
                    onChange={(event) => setFeedPayload(event.target.value)}
                    readOnly={sourceKind === "manual"}
                  />
                </AccordionContent>
              </AccordionItem>
            </Accordion>
          </GlassPanel>
        ) : null}

        {activeStep === "preview" ? (
          <GlassPanel title="Preview Discord message" description="The owner should understand the post before any queue or publish action.">
            <DiscordPreviewCard
              author={postingIdentity}
              avatar="EV"
              title={eventTitle(previewEvent)}
              body={eventAnnouncementText(previewEvent)}
              meta={[
                effectiveAnnounceChannelId ? `#${effectiveAnnounceChannelId.slice(-6)}` : "Channel not selected",
                draftMentionRole || "No role mention",
                `${draftRecurrence === "none" ? "One time" : draftRecurrence} · reminder ${draftReminder}`,
              ]}
              state={overview.writeMode === "live" ? "ready" : "test-mode"}
            />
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
            <ProofChecklist items={proofItems} />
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
                Queue event
              </Button>
              <Button
                type="button"
                disabled={!canWrite || busy || !activeEventId || !effectiveAnnounceChannelId}
                onClick={() => announceEvent.mutate(activeEventId)}
              >
                <SendIcon data-icon="inline-start" />
                Queue announcement
              </Button>
              <Button asChild variant="outline">
                <Link href="/admin/doctor">Run Doctor</Link>
              </Button>
            </div>
            <p className={styles.publishNote}>Set live remains controlled by the publishing toggle at the top of the studio. Nothing changes live mode from this builder.</p>
          </GlassPanel>
        ) : null}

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
                  const id = eventId(event) ?? eventTitle(event);
                  return (
                    <TableRow data-state={id === activeEventId ? "selected" : undefined} key={id}>
                      <TableCell>
                        <button className={styles.textPickButton} type="button" onClick={() => setSelectedEventId(id)}>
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
                            announceEvent.mutate(id);
                          }}
                        >
                          <SendIcon data-icon="inline-start" />
                          Queue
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
          meta={[effectiveAnnounceChannelId ? `Target ${effectiveAnnounceChannelId}` : "Pick target channel", draftReminder, draftMentionRole || "No mention"]}
          state={overview.writeMode === "live" ? "ready" : "test-mode"}
        />
        <LiveDiscordCard
          title="Live Discord"
          detail={overview.writeMode === "live" ? "Live mode is armed for explicit queue actions." : "Test mode is active. Queue actions stay protected."}
          state={overview.writeMode === "live" ? "ready" : "test-mode"}
          indicators={[
            { label: canWrite ? "Owner signed" : "Login needed", state: canWrite ? "ready" : "needs-proof" },
            { label: calendar.sourcesLabel, state: calendar.sourcesState },
            { label: calendar.eventsLabel, state: calendar.eventsState },
          ]}
        />
        <GlassPanel title="Proof checklist" description="Only blocked or proof-needed states should pull owner attention.">
          <ProofChecklist items={proofItems} />
        </GlassPanel>
        {!canWrite ? (
          <Alert className={styles.resultAlert}>
            <LockKeyholeIcon />
            <AlertTitle>Discord login required</AlertTitle>
            <AlertDescription>Source writes, feed ingest, and webhook jobs require a signed owner session.</AlertDescription>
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
            {session.authenticated
              ? "Signed owner session is ready for queueing from Configurations."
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
  const sourcesQuery = useEventsQuery<EventSourcesPayload>(`events/sources?guild_id=${guild}`);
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

function useEventsQuery<T>(path: string) {
  return useQuery({
    queryKey: ["events-calendar-workbench", path],
    queryFn: () => fetchEventsApi<T>(path),
    staleTime: 20_000,
    retry: false,
  });
}

async function fetchEventsApi<T>(path: string): Promise<ApiResult<T>> {
  return requestEventsApi<T>(path, { method: "GET" });
}

async function requestEventsApi<T>(path: string, init: RequestInit): Promise<ApiResult<T>> {
  const response = await fetch(`/api/tjarvis/${path}`, {
    ...init,
    cache: "no-store",
  });
  const text = await response.text();
  let payload: T | null = null;

  if (text) {
    try {
      payload = JSON.parse(text) as T;
    } catch {
      payload = null;
    }
  }

  return {
    ok: response.ok,
    status: response.status,
    payload,
    error: payload && typeof payload === "object" && "error" in payload
      ? String((payload as { error?: unknown }).error)
      : undefined,
  };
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

function booleanField(record: EventRecord | null | undefined, key: string) {
  const value = record?.[key];
  return typeof value === "boolean" ? value : null;
}

function hasRecordId(records: EventRecord[], id: string, key = "id") {
  return records.some((record) => stringField(record, key) === id || eventId(record) === id);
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

function createManualEventPayload({
  title,
  description,
  startDate,
  startTime,
  endDate,
  endTime,
  timezone,
}: {
  title: string;
  description: string;
  startDate: string;
  startTime: string;
  endDate: string;
  endTime: string;
  timezone: string;
}) {
  return JSON.stringify(
    {
      events: [
        {
          external_id: "admin-manual-event",
          title: title.trim() || "Manual event",
          description: description.trim() || "Created from Events Studio.",
          starts_at: dateTimeFromInputs(startDate, startTime),
          ends_at: dateTimeFromInputs(endDate || startDate, endTime),
          location: "Discord",
          metadata: {
            timezone,
            source: "events-studio-manual",
          },
        },
      ],
    },
    null,
    2
  );
}

function manualPreviewEvent({
  title,
  description,
  startDate,
  startTime,
  endDate,
  endTime,
  timezone,
}: {
  title: string;
  description: string;
  startDate: string;
  startTime: string;
  endDate: string;
  endTime: string;
  timezone: string;
}): EventRecord {
  return {
    title: title.trim() || "Manual event",
    description: description.trim() || "Created from Events Studio.",
    starts_at: dateTimeFromInputs(startDate, startTime),
    ends_at: dateTimeFromInputs(endDate || startDate, endTime),
    location: timezone,
  };
}

function dateTimeFromInputs(date: string, time: string) {
  const fallback = new Date(Date.now() + 60 * 60 * 1000).toISOString();
  if (!date || !time) {
    return fallback;
  }
  const parsed = new Date(`${date}T${time}:00`);
  return Number.isNaN(parsed.getTime()) ? fallback : parsed.toISOString();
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
