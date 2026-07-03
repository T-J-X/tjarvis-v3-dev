"use client";

import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CalendarClockIcon,
  EyeIcon,
  LockKeyholeIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  SendIcon,
  Trash2Icon,
  UploadIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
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

import styles from "./studio-workbench.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type EventRecord = Record<string, unknown>;
type EventSourceRecord = Record<string, unknown>;
type EventSeriesRecord = Record<string, unknown>;
type EventReminderRecord = Record<string, unknown>;

type EventsPayload = {
  events?: EventRecord[];
};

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
  const [sourceName, setSourceName] = useState("Admin JSON event feed");
  const [sourceKind, setSourceKind] = useState("json");
  const [sourceChannelId, setSourceChannelId] = useState("");
  const [selectedSourceId, setSelectedSourceId] = useState("");
  const [feedPayload, setFeedPayload] = useState(() => createSampleEventPayload());
  const [selectedEventId, setSelectedEventId] = useState("");
  const [announceChannelId, setAnnounceChannelId] = useState("");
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

  useEffect(() => {
    if (selectedSourceId !== activeSourceId) {
      setSelectedSourceId(activeSourceId);
    }
  }, [activeSourceId, selectedSourceId]);

  useEffect(() => {
    if (selectedEventId !== activeEventId) {
      setSelectedEventId(activeEventId);
    }
  }, [activeEventId, selectedEventId]);

  useEffect(() => {
    if (announceChannelId) {
      return;
    }
    const channelId = activeSource ? sourceChannelIdFromConfig(activeSource) : null;
    if (channelId) {
      setAnnounceChannelId(channelId);
    }
  }, [activeSource, announceChannelId]);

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
  }

  const createSource = useMutation({
    mutationFn: () =>
      requestEventsApi<EventSourceRecord>("events/sources", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          source_kind: sourceKind,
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
          payload: feedPayload,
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
          payload: feedPayload,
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
          channel_id: announceChannelId.trim(),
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

  return (
    <div className={cn(styles.workbench, styles.eventsWorkbench)} data-testid="events-workbench">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Live Rust Calendar</p>
            <h3>Feed and event intake</h3>
          </div>
          <StatusPill state={calendar.sourcesState}>{calendar.sourcesLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <EventsStat label="Sources" value={String(calendar.sources.length)} state={calendar.sourcesState} />
          <EventsStat label="Events" value={String(calendar.events.length)} state={calendar.eventsState} />
          <EventsStat label="Next event" value={calendar.nextEventLabel} state={calendar.eventsState} />
        </div>

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Create source</FieldLegend>
          <FieldDescription>
            Sources are written to Rust and can ingest JSON or ICS event feeds for this guild.
          </FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="event-source-name">Source name</FieldLabel>
              <Input
                id="event-source-name"
                value={sourceName}
                onChange={(event) => setSourceName(event.target.value)}
              />
            </Field>
            <Field>
              <FieldLabel>Source kind</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={sourceKind}
                onValueChange={(value) => {
                  if (value) {
                    setSourceKind(value);
                  }
                }}
              >
                <ToggleGroupItem value="json">JSON</ToggleGroupItem>
                <ToggleGroupItem value="ics">ICS</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="event-source-channel">Announcement channel</FieldLabel>
              <Input
                id="event-source-channel"
                placeholder="Discord channel ID"
                value={sourceChannelId}
                onChange={(event) => setSourceChannelId(event.target.value)}
              />
              <FieldDescription>
                Optional. When supplied, Rust validates automation/webhook readiness before creating the source.
              </FieldDescription>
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
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Source</TableHead>
                <TableHead>Kind</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {calendar.sources.map((source, index) => {
                const id = stringField(source, "id") ?? `source-${index}`;
                const enabled = booleanField(source, "enabled") !== false;
                return (
                  <TableRow data-state={id === activeSourceId ? "selected" : undefined} key={id}>
                    <TableCell>
                      <button className={styles.textPickButton} type="button" onClick={() => setSelectedSourceId(id)}>
                        <strong>{stringField(source, "name") ?? "Unnamed source"}</strong>
                        <small>{sourceLabel(source)}</small>
                      </button>
                    </TableCell>
                    <TableCell>{stringField(source, "source_kind") ?? "event source"}</TableCell>
                    <TableCell>
                      <StatusPill state={enabled ? "ready" : "watch"}>{enabled ? "Enabled" : "Paused"}</StatusPill>
                    </TableCell>
                    <TableCell>
                      <div className={styles.actionButtons}>
                        <Button
                          type="button"
                          variant="outline"
                          size="sm"
                          disabled={!canWrite || busy}
                          onClick={() => setSourceEnabled.mutate({ id, enabled: !enabled })}
                        >
                          {enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                          {enabled ? "Pause" : "Enable"}
                        </Button>
                        <Button
                          type="button"
                          variant="destructive"
                          size="sm"
                          disabled={!canWrite || busy}
                          onClick={() => deleteSource.mutate(id)}
                        >
                          <Trash2Icon data-icon="inline-start" />
                          Delete
                        </Button>
                      </div>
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
                <AlertTriangleIcon />
              </EmptyMedia>
              <EmptyTitle>No event sources yet</EmptyTitle>
              <EmptyDescription>Create a source above, then preview or ingest a feed into Rust.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        <FieldSet className={styles.actionConsole}>
          <div className={styles.panelSubhead}>
            <span>
              <FieldLegend>Feed payload</FieldLegend>
              <FieldDescription>
                {activeSource ? sourceLabel(activeSource) : "Create a source before ingesting events."}
              </FieldDescription>
            </span>
            <StatusPill state={canWrite ? "ready" : "needs-proof"}>{canWrite ? "Signed" : "Locked"}</StatusPill>
          </div>
          <Field>
            <FieldLabel htmlFor="event-feed-payload">Payload</FieldLabel>
            <Textarea
              id="event-feed-payload"
              className={styles.payloadEditor}
              value={feedPayload}
              onChange={(event) => setFeedPayload(event.target.value)}
            />
            <FieldDescription>Preview parses only. Ingest stores events and instances in Rust.</FieldDescription>
          </Field>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              variant="outline"
              disabled={!canWrite || busy || !activeSourceId || !feedPayload.trim()}
              onClick={() => previewFeed.mutate()}
            >
              <EyeIcon data-icon="inline-start" />
              Preview
            </Button>
            <Button
              type="button"
              disabled={!canWrite || busy || !activeSourceId || !feedPayload.trim()}
              onClick={() => ingestFeed.mutate()}
            >
              <UploadIcon data-icon="inline-start" />
              Ingest
            </Button>
          </div>
        </FieldSet>

        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            <StatusIcon state={notice.state} />
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Week View</p>
            <h3>Scheduled events and webhooks</h3>
          </div>
          <StatusPill state={calendar.eventsState}>{calendar.eventsLabel}</StatusPill>
        </div>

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

        <FieldSet className={styles.actionConsole}>
          <div className={styles.panelSubhead}>
            <span>
              <FieldLegend>Event announcement</FieldLegend>
              <FieldDescription>{activeEvent ? eventTitle(activeEvent) : "Ingest a feed before queueing announcements."}</FieldDescription>
            </span>
            <StatusPill state={canWrite ? "ready" : "needs-proof"}>{canWrite ? "Owner session" : "Login needed"}</StatusPill>
          </div>
          <Field>
            <FieldLabel htmlFor="event-announcement-channel">Discord channel</FieldLabel>
            <Input
              id="event-announcement-channel"
              placeholder="Discord channel ID"
              value={announceChannelId}
              onChange={(event) => setAnnounceChannelId(event.target.value)}
            />
            <FieldDescription>Rust decides dry-run versus live based on the channel and module write mode.</FieldDescription>
          </Field>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !activeEventId || !announceChannelId.trim()}
              onClick={() => announceEvent.mutate(activeEventId)}
            >
              <SendIcon data-icon="inline-start" />
              Queue announcement
            </Button>
          </div>
        </FieldSet>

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
                        disabled={!canWrite || busy || !id || !announceChannelId.trim()}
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
              <EmptyDescription>Preview and ingest a feed payload to create real Rust event records.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {!canWrite ? (
          <Alert className={styles.resultAlert}>
            <LockKeyholeIcon />
            <AlertTitle>Discord login required</AlertTitle>
            <AlertDescription>
              Source writes, feed ingest, and webhook announcement jobs require the signed admin session.
            </AlertDescription>
          </Alert>
        ) : null}
      </section>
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

function EventsStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <StatusIcon state={state} />
      <b>{value}</b>
      <small>{label}</small>
    </span>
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
    return "dry-run";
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
