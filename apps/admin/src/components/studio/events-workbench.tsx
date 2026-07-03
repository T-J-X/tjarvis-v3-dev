"use client";

import { useMemo, useState } from "react";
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

type DiscordChannelRecord = {
  channel_id: string;
  name: string | null;
  kind: string;
  bot_can_view: boolean;
  bot_can_send_messages: boolean;
  bot_can_manage_webhooks: boolean;
  last_error: string | null;
};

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

type DiscordChannelsPayload = {
  channels?: DiscordChannelRecord[];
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

type EventSeriesCreatePayload = {
  series?: EventSeriesRecord;
  job?: { id?: string };
};

type EventSeriesPatchPayload = {
  series?: EventSeriesRecord;
  job?: { id?: string };
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const weekdays = [
  { value: "1", short: "Mon", label: "Monday" },
  { value: "2", short: "Tue", label: "Tuesday" },
  { value: "3", short: "Wed", label: "Wednesday" },
  { value: "4", short: "Thu", label: "Thursday" },
  { value: "5", short: "Fri", label: "Friday" },
  { value: "6", short: "Sat", label: "Saturday" },
  { value: "7", short: "Sun", label: "Sunday" },
] as const;

const cadenceOptions = [
  { value: "daily", label: "Daily" },
  { value: "weekly", label: "Weekly" },
  { value: "biweekly", label: "Biweekly" },
  { value: "triweekly", label: "Triweekly" },
] as const;

const aliasPresets = [
  { value: "events", label: "Events", username: "TJARVIS Events", avatarUrl: "" },
  { value: "announcements", label: "Announcements", username: "TJARVIS Announcements", avatarUrl: "" },
  { value: "custom", label: "Custom", username: "", avatarUrl: "" },
] as const;

const reminderPolicies = [
  { value: "daily-00", label: "Daily 00 UTC" },
  { value: "ten-min", label: "10 min before" },
  { value: "none", label: "None" },
] as const;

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
  const [seriesName, setSeriesName] = useState("Week Ahead");
  const [seriesChannelId, setSeriesChannelId] = useState("");
  const [seriesCadence, setSeriesCadence] = useState("weekly");
  const [seriesTimezone, setSeriesTimezone] = useState("UTC");
  const [seriesWeekday, setSeriesWeekday] = useState("1");
  const [seriesSendTime, setSeriesSendTime] = useState("00:00");
  const [seriesStartDate, setSeriesStartDate] = useState(() => isoDate(new Date()));
  const [seriesEndDate, setSeriesEndDate] = useState("");
  const [seriesHeading, setSeriesHeading] = useState("This Week");
  const [seriesSubheading, setSeriesSubheading] = useState("Week ahead activities");
  const [seriesLine, setSeriesLine] = useState("Here is what is coming up.");
  const [seriesBody, setSeriesBody] = useState("Monday 20:00 - Community night\nWednesday 19:30 - Clips review");
  const [aliasPreset, setAliasPreset] = useState("events");
  const [aliasName, setAliasName] = useState("TJARVIS Events");
  const [aliasAvatarUrl, setAliasAvatarUrl] = useState("");
  const [reminderPolicy, setReminderPolicy] = useState("ten-min");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const preferredChannelId = preferredEventChannelId(calendar.channelOptions);
  const effectiveSourceChannelId = safeChannelId(sourceChannelId, calendar.channelOptions, preferredChannelId);
  const effectiveSeriesChannelId = safeChannelId(seriesChannelId, calendar.channelOptions, preferredChannelId);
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
  const effectiveAnnounceChannelId =
    safeChannelId(announceChannelId, calendar.channelOptions, sourceChannelIdFromConfig(activeSource) || preferredChannelId) ||
    announceChannelId.trim() ||
    sourceChannelIdFromConfig(activeSource) ||
    "";
  const seriesReminderOffsets = reminderOffsetsForPolicy(reminderPolicy, seriesSendTime);
  const seriesPayload = buildSeriesWebhookPayload({
    heading: seriesHeading,
    subheading: seriesSubheading,
    line: seriesLine,
    body: seriesBody,
    username: aliasName,
    avatarUrl: aliasAvatarUrl,
  });
  const calendarDays = useMemo(
    () => buildCalendarDays(calendar.events, calendar.series),
    [calendar.events, calendar.series]
  );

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
          config: effectiveSourceChannelId ? { announcement_channel_id: effectiveSourceChannelId } : {},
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

  const createSeries = useMutation({
    mutationFn: () =>
      requestEventsApi<EventSeriesCreatePayload>("events/series", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          channel_id: effectiveSeriesChannelId,
          name: seriesName.trim(),
          cadence: seriesCadence,
          timezone: seriesTimezone.trim() || "UTC",
          send_weekday: Number.parseInt(seriesWeekday, 10),
          send_time: seriesSendTime || "00:00",
          start_date: seriesStartDate,
          end_date: seriesEndDate || null,
          content: { payload: seriesPayload },
          reminder_offsets_minutes: seriesReminderOffsets,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Event series created", result, (payload) => {
        const series = payload?.series;
        const name = stringField(series, "name") ?? seriesName;
        const id = stringField(series, "id");
        return id ? `${name} is queued for materialization (${id}).` : `${name} is queued for materialization.`;
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const setSeriesEnabled = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      requestEventsApi<EventSeriesPatchPayload>(`events/series/${encodeURIComponent(id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Event series updated", result, (payload) => {
        const enabled = booleanField(payload?.series, "enabled");
        return enabled === false ? "Series is paused in Rust." : "Series is enabled and queued for top-up.";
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
          channel_id: effectiveAnnounceChannelId,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Announcement queued", result, (payload) => {
        const mode = payload?.dry_run ? "test mode" : "live";
        return payload?.job_id ? `${mode} webhook job ${payload.job_id} is queued.` : `${mode} webhook job is queued.`;
      });
      if (result.ok) {
        await refreshCalendar();
      }
    },
  });

  const busy =
    createSource.isPending ||
    createSeries.isPending ||
    setSeriesEnabled.isPending ||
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
              <FieldLabel>Announcement channel</FieldLabel>
              <ChannelSelect
                channels={calendar.channelOptions}
                value={effectiveSourceChannelId}
                onValueChange={setSourceChannelId}
              />
              <FieldDescription>
                Optional. Rust validates automation and webhook readiness before creating the source.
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
            <p className="context-label">UTC Calendar</p>
            <h3>{calendarRangeLabel(calendarDays)}</h3>
          </div>
          <StatusPill state={calendar.eventsState}>{calendar.eventsLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <EventsStat label="Recurring" value={String(calendar.series.length)} state={calendar.seriesState} />
          <EventsStat label="Reminders" value={String(calendar.reminders.length)} state={calendar.remindersState} />
          <EventsStat label="Channels" value={String(calendar.channelOptions.length)} state={calendar.channelsState} />
        </div>

        <div className={styles.calendarGrid} aria-label="Three week event calendar">
          {calendarDays.map((day) => (
            <article className={styles.calendarDay} data-today={day.isToday || undefined} key={day.iso}>
              <div>
                <b>{day.weekday}</b>
                <small>{day.label}</small>
              </div>
              {day.items.length > 0 ? (
                <ul>
                  {day.items.slice(0, 3).map((item) => (
                    <li data-kind={item.kind} key={`${day.iso}-${item.kind}-${item.id}`}>
                      <span>{item.kind === "series" ? "Series" : "Event"}</span>
                      <strong>{item.title}</strong>
                      <small>{item.detail}</small>
                    </li>
                  ))}
                </ul>
              ) : (
                <small className={styles.calendarEmpty}>Open</small>
              )}
            </article>
          ))}
        </div>

        <FieldSet className={styles.seriesComposer}>
          <div className={styles.panelSubhead}>
            <span>
              <FieldLegend>Recurring event</FieldLegend>
              <FieldDescription>{effectiveSeriesChannelId ? channelNameForId(calendar.channelOptions, effectiveSeriesChannelId) : "Sync channels before creating a series."}</FieldDescription>
            </span>
            <StatusPill state={canWrite ? "ready" : "needs-proof"}>{canWrite ? "Owner session" : "Login needed"}</StatusPill>
          </div>

          <div className={styles.composerGrid}>
            <FieldGroup className={styles.formGrid}>
              <Field>
                <FieldLabel htmlFor="event-series-name">Series name</FieldLabel>
                <Input id="event-series-name" value={seriesName} onChange={(event) => setSeriesName(event.target.value)} />
              </Field>
              <Field>
                <FieldLabel>Posting channel</FieldLabel>
                <ChannelSelect channels={calendar.channelOptions} value={effectiveSeriesChannelId} onValueChange={setSeriesChannelId} />
              </Field>
              <Field>
                <FieldLabel>Cadence</FieldLabel>
                <SimpleSelect options={cadenceOptions} value={seriesCadence} onValueChange={setSeriesCadence} />
              </Field>
              <Field>
                <FieldLabel>Send day</FieldLabel>
                <SimpleSelect options={weekdays.map(({ value, label }) => ({ value, label }))} value={seriesWeekday} onValueChange={setSeriesWeekday} />
                <FieldDescription>{seriesCadence === "daily" ? "Daily series ignore the weekday." : "Weekly cadences align from this weekday."}</FieldDescription>
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-time">Send time</FieldLabel>
                <Input id="event-series-time" type="time" value={seriesSendTime} onChange={(event) => setSeriesSendTime(event.target.value)} />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-timezone">Timezone</FieldLabel>
                <Input id="event-series-timezone" value={seriesTimezone} onChange={(event) => setSeriesTimezone(event.target.value)} />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-start">Start date</FieldLabel>
                <Input id="event-series-start" type="date" value={seriesStartDate} onChange={(event) => setSeriesStartDate(event.target.value)} />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-end">End date</FieldLabel>
                <Input id="event-series-end" type="date" value={seriesEndDate} onChange={(event) => setSeriesEndDate(event.target.value)} />
                <FieldDescription>Leave blank for an indefinite series.</FieldDescription>
              </Field>
              <Field>
                <FieldLabel>Reminder</FieldLabel>
                <SimpleSelect options={reminderPolicies} value={reminderPolicy} onValueChange={setReminderPolicy} />
              </Field>
              <Field>
                <FieldLabel>Posting alias</FieldLabel>
                <SimpleSelect
                  options={aliasPresets}
                  value={aliasPreset}
                  onValueChange={(value) => {
                    setAliasPreset(value);
                    const preset = aliasPresets.find((item) => item.value === value);
                    if (preset && value !== "custom") {
                      setAliasName(preset.username);
                      setAliasAvatarUrl(preset.avatarUrl);
                    }
                  }}
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-alias">Alias name</FieldLabel>
                <Input
                  id="event-series-alias"
                  value={aliasName}
                  onChange={(event) => {
                    setAliasPreset("custom");
                    setAliasName(event.target.value);
                  }}
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-avatar">Avatar URL</FieldLabel>
                <Input
                  id="event-series-avatar"
                  value={aliasAvatarUrl}
                  onChange={(event) => {
                    setAliasPreset("custom");
                    setAliasAvatarUrl(event.target.value);
                  }}
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-heading">Heading</FieldLabel>
                <Input id="event-series-heading" value={seriesHeading} onChange={(event) => setSeriesHeading(event.target.value)} />
              </Field>
              <Field>
                <FieldLabel htmlFor="event-series-subheading">Subheading</FieldLabel>
                <Input id="event-series-subheading" value={seriesSubheading} onChange={(event) => setSeriesSubheading(event.target.value)} />
              </Field>
              <Field className={styles.fullSpan}>
                <FieldLabel htmlFor="event-series-line">Message</FieldLabel>
                <Input id="event-series-line" value={seriesLine} onChange={(event) => setSeriesLine(event.target.value)} />
              </Field>
              <Field className={styles.fullSpan}>
                <FieldLabel htmlFor="event-series-body">Event details</FieldLabel>
                <Textarea
                  id="event-series-body"
                  className={styles.payloadEditor}
                  value={seriesBody}
                  onChange={(event) => setSeriesBody(event.target.value)}
                />
              </Field>
            </FieldGroup>

            <section className={styles.discordLivePreview} aria-label="Live Discord message preview">
              <div className={styles.previewChrome}>
                <span>{channelNameForId(calendar.channelOptions, effectiveSeriesChannelId) || "#events"}</span>
                <StatusPill state={seriesReminderOffsets.length > 0 ? "ready" : "watch"}>
                  {reminderLabel(reminderPolicy, seriesSendTime)}
                </StatusPill>
              </div>
              <DiscordMessagePreview payload={seriesPayload} />
              <dl className={styles.previewMeta}>
                <div>
                  <dt>Cadence</dt>
                  <dd>{seriesCadenceLabel(seriesCadence, seriesWeekday, seriesSendTime, seriesTimezone)}</dd>
                </div>
                <div>
                  <dt>Runtime</dt>
                  <dd>{seriesEndDate ? `${seriesStartDate} to ${seriesEndDate}` : `${seriesStartDate} onward`}</dd>
                </div>
              </dl>
            </section>
          </div>

          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !seriesName.trim() || !effectiveSeriesChannelId || !seriesStartDate}
              onClick={() => createSeries.mutate()}
            >
              <PlusIcon data-icon="inline-start" />
              Create series
            </Button>
          </div>
        </FieldSet>

        {calendar.series.length > 0 ? (
          <Table className={styles.eventTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Series</TableHead>
                <TableHead>Schedule</TableHead>
                <TableHead>Reminders</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {calendar.series.map((series, index) => {
                const id = stringField(series, "id") ?? `series-${index}`;
                const enabled = booleanField(series, "enabled") !== false;
                return (
                  <TableRow key={id}>
                    <TableCell>
                      <strong>{stringField(series, "name") ?? "Recurring event"}</strong>
                      <small>{channelNameForId(calendar.channelOptions, stringField(series, "channel_id") ?? "")}</small>
                    </TableCell>
                    <TableCell>{seriesRowSchedule(series)}</TableCell>
                    <TableCell>{seriesReminderText(series)}</TableCell>
                    <TableCell>
                      <StatusPill state={enabled ? "ready" : "watch"}>{enabled ? "Enabled" : "Paused"}</StatusPill>
                    </TableCell>
                    <TableCell>
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        disabled={!canWrite || busy}
                        onClick={() => setSeriesEnabled.mutate({ id, enabled: !enabled })}
                      >
                        {enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                        {enabled ? "Pause" : "Enable"}
                      </Button>
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        ) : null}

        <FieldSet className={styles.actionConsole}>
          <div className={styles.panelSubhead}>
            <span>
              <FieldLegend>Event announcement</FieldLegend>
              <FieldDescription>{activeEvent ? eventTitle(activeEvent) : "Ingest a feed before queueing announcements."}</FieldDescription>
            </span>
            <StatusPill state={canWrite ? "ready" : "needs-proof"}>{canWrite ? "Owner session" : "Login needed"}</StatusPill>
          </div>
          <Field>
            <FieldLabel>Discord channel</FieldLabel>
            <ChannelSelect channels={calendar.channelOptions} value={effectiveAnnounceChannelId} onValueChange={setAnnounceChannelId} />
            <FieldDescription>Rust decides test mode versus live based on channel write mode.</FieldDescription>
          </Field>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !activeEventId || !effectiveAnnounceChannelId}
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

function SimpleSelect({
  options,
  value,
  onValueChange,
  disabled,
}: {
  options: ReadonlyArray<{ value: string; label: string }>;
  value: string;
  onValueChange: (value: string) => void;
  disabled?: boolean;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={disabled}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {options.map((option) => (
            <SelectItem value={option.value} key={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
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
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No cached channels"} />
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

function DiscordMessagePreview({
  payload,
}: {
  payload: {
    content: string;
    username?: string;
    avatar_url?: string;
  };
}) {
  const initial = payload.username?.trim().charAt(0).toUpperCase() || "E";
  return (
    <div className={styles.discordMessagePreview}>
      <span className={styles.discordAvatar}>{initial}</span>
      <div>
        <strong>{payload.username || "TJARVIS Events"}</strong>
        <p>{payload.content}</p>
      </div>
    </div>
  );
}

function useEventsCalendarData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const eventsQuery = useEventsQuery<EventsPayload>(`events?guild_id=${guild}&limit=10`);
  const sourcesQuery = useEventsQuery<EventSourcesPayload>(`events/sources?guild_id=${guild}`);
  const seriesQuery = useEventsQuery<EventSeriesPayload>(`events/series?guild_id=${guild}&limit=10`);
  const remindersQuery = useEventsQuery<EventRemindersPayload>(`events/reminders?guild_id=${guild}&limit=10`);
  const channelsQuery = useEventsQuery<DiscordChannelsPayload>(`discord/guilds/${guild}/channels`);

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
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter((channel) => channel.bot_can_view && channel.bot_can_send_messages)
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );

  return {
    events,
    sources,
    series,
    reminders,
    channels,
    channelOptions,
    nextEventLabel: nextEventLabel(events),
    eventsState: stateFromResult(eventsQuery.data, eventsQuery.isFetching),
    sourcesState: stateFromResult(sourcesQuery.data, sourcesQuery.isFetching),
    seriesState: stateFromResult(seriesQuery.data, seriesQuery.isFetching),
    remindersState: stateFromResult(remindersQuery.data, remindersQuery.isFetching),
    channelsState: stateFromResult(channelsQuery.data, channelsQuery.isFetching),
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

type CalendarItem = {
  id: string;
  kind: "event" | "series";
  title: string;
  detail: string;
};

type CalendarDay = {
  iso: string;
  weekday: string;
  label: string;
  isToday: boolean;
  items: CalendarItem[];
};

function buildCalendarDays(events: EventRecord[], series: EventSeriesRecord[]): CalendarDay[] {
  const today = new Date();
  const weekStart = utcMonday(today);
  const todayIso = isoDate(today);

  return Array.from({ length: 21 }, (_, index) => {
    const date = addUtcDays(weekStart, index);
    const iso = isoDate(date);
    const eventItems = events
      .filter((event) => eventIsoDate(event) === iso)
      .map((event) => ({
        id: eventId(event) ?? `${iso}-${eventTitle(event)}`,
        kind: "event" as const,
        title: eventTitle(event),
        detail: eventTimeLabel(event),
      }));
    const seriesItems = series
      .filter((record) => booleanField(record, "enabled") !== false && seriesOccursOn(record, date))
      .map((record) => ({
        id: stringField(record, "id") ?? `${iso}-${stringField(record, "name") ?? "series"}`,
        kind: "series" as const,
        title: stringField(record, "name") ?? "Recurring event",
        detail: `${stringField(record, "send_time") ?? "00:00"} ${stringField(record, "timezone") ?? "UTC"}`,
      }));

    return {
      iso,
      weekday: weekdays[index % 7].short,
      label: new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric", timeZone: "UTC" }).format(date),
      isToday: iso === todayIso,
      items: [...eventItems, ...seriesItems],
    };
  });
}

function calendarRangeLabel(days: CalendarDay[]) {
  const first = days[0]?.label ?? "Calendar";
  const lastDay = days[days.length - 1];
  if (!lastDay) {
    return "Events";
  }
  const year = parseIsoDate(lastDay.iso)?.getUTCFullYear();
  return year ? `${first} to ${lastDay.label}, ${year}` : `${first} to ${lastDay.label}`;
}

function seriesOccursOn(series: EventSeriesRecord, date: Date) {
  const cadence = stringField(series, "cadence") ?? "weekly";
  const start = parseIsoDate(stringField(series, "start_date") ?? "");
  const end = parseIsoDate(stringField(series, "end_date") ?? "");
  if (!start || date < start || (end && date > end)) {
    return false;
  }
  if (cadence === "daily") {
    return true;
  }

  const sendWeekday = numberField(series, "send_weekday") ?? 1;
  const first = alignUtcDateToWeekday(start, sendWeekday);
  if (date < first || utcWeekdayNumber(date) !== sendWeekday) {
    return false;
  }

  const cadenceWeeks = cadence === "triweekly" ? 3 : cadence === "biweekly" ? 2 : 1;
  const days = daysBetween(first, date);
  return days % 7 === 0 && (days / 7) % cadenceWeeks === 0;
}

function seriesRowSchedule(series: EventSeriesRecord) {
  const cadence = stringField(series, "cadence") ?? "weekly";
  const weekday = String(numberField(series, "send_weekday") ?? 1);
  const time = stringField(series, "send_time") ?? "00:00";
  const timezone = stringField(series, "timezone") ?? "UTC";
  const endDate = stringField(series, "end_date");
  const startDate = stringField(series, "start_date");
  const range = endDate ? `${startDate ?? "now"} to ${endDate}` : `${startDate ?? "now"} onward`;
  return `${seriesCadenceLabel(cadence, weekday, time, timezone)}; ${range}`;
}

function seriesCadenceLabel(cadence: string, weekday: string, sendTime: string, timezone: string) {
  if (cadence === "daily") {
    return `Daily at ${sendTime || "00:00"} ${timezone || "UTC"}`;
  }
  const weekdayLabel = weekdays.find((item) => item.value === weekday)?.label ?? "Monday";
  const cadenceLabel = cadenceOptions.find((item) => item.value === cadence)?.label ?? "Weekly";
  return `${cadenceLabel} on ${weekdayLabel} at ${sendTime || "00:00"} ${timezone || "UTC"}`;
}

function seriesReminderText(series: EventSeriesRecord) {
  const offsets = numberArrayField(series, "reminder_offsets_minutes");
  if (offsets.length === 0) {
    return "None";
  }
  return offsets.map(formatReminderOffset).join(", ");
}

function buildSeriesWebhookPayload({
  heading,
  subheading,
  line,
  body,
  username,
  avatarUrl,
}: {
  heading: string;
  subheading: string;
  line: string;
  body: string;
  username: string;
  avatarUrl: string;
}) {
  const lines = [
    heading.trim() ? `**${heading.trim()}**` : "",
    subheading.trim() ? `_${subheading.trim()}_` : "",
    line.trim(),
    body.trim(),
  ].filter(Boolean);
  return {
    content: lines.join("\n"),
    allowed_mentions: {
      parse: [],
      users: [],
      roles: [],
      replied_user: false,
    },
    ...(username.trim() ? { username: username.trim() } : {}),
    ...(isHttpUrl(avatarUrl) ? { avatar_url: avatarUrl.trim() } : {}),
  };
}

function reminderOffsetsForPolicy(policy: string, sendTime: string) {
  if (policy === "ten-min") {
    return [10];
  }
  if (policy === "daily-00") {
    const minutes = minutesSinceMidnight(sendTime);
    return [minutes > 0 ? minutes : 1440];
  }
  return [];
}

function reminderLabel(policy: string, sendTime: string) {
  if (policy === "ten-min") {
    return "10 min before";
  }
  if (policy === "daily-00") {
    return `00 UTC (${formatReminderOffset(reminderOffsetsForPolicy(policy, sendTime)[0] ?? 1440)})`;
  }
  return "No reminder";
}

function formatReminderOffset(offset: number) {
  if (offset % 1440 === 0) {
    const days = offset / 1440;
    return days === 1 ? "1 day before" : `${days} days before`;
  }
  if (offset % 60 === 0) {
    const hours = offset / 60;
    return hours === 1 ? "1 hour before" : `${hours} hours before`;
  }
  return offset === 1 ? "1 minute before" : `${offset} minutes before`;
}

function preferredEventChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => {
      const name = channel.name?.toLowerCase() ?? "";
      return ["events", "event", "calendar", "schedule"].some((keyword) => name.includes(keyword));
    })?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function safeChannelId(value: string, channels: DiscordChannelRecord[], fallback = "") {
  const trimmed = value.trim();
  if (trimmed && channels.some((channel) => channel.channel_id === trimmed)) {
    return trimmed;
  }
  if (fallback && channels.some((channel) => channel.channel_id === fallback)) {
    return fallback;
  }
  return channels[0]?.channel_id ?? "";
}

function stringField(record: EventRecord | null | undefined, key: string) {
  const value = record?.[key];
  return typeof value === "string" && value.trim() ? value : null;
}

function numberField(record: EventRecord | null | undefined, key: string) {
  const value = record?.[key];
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

function numberArrayField(record: EventRecord | null | undefined, key: string) {
  const value = record?.[key];
  return Array.isArray(value) ? value.filter((item): item is number => typeof item === "number") : [];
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

function eventTimeLabel(event: EventRecord | null | undefined) {
  const start = stringField(event, "starts_at") ?? stringField(event, "start_at") ?? stringField(event, "start_time");
  const end = stringField(event, "ends_at") ?? stringField(event, "end_at") ?? stringField(event, "end_time");
  if (!start) {
    return "No start time";
  }
  const startLabel = formatDateTime(start);
  return end ? `${startLabel} to ${formatDateTime(end)}` : startLabel;
}

function eventIsoDate(event: EventRecord | null | undefined) {
  const start = stringField(event, "starts_at") ?? stringField(event, "start_at") ?? stringField(event, "start_time");
  if (!start) {
    return null;
  }
  const time = Date.parse(start);
  return Number.isNaN(time) ? null : isoDate(new Date(time));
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

function channelNameForId(channels: DiscordChannelRecord[], channelId: string) {
  if (!channelId) {
    return "";
  }
  const channel = channels.find((item) => item.channel_id === channelId);
  return channel?.name ? `#${channel.name}` : shortChannel(channelId);
}

function channelLabel(channel: DiscordChannelRecord) {
  const name = channel.name ? `#${channel.name}` : shortChannel(channel.channel_id);
  const flags = [
    channel.bot_can_send_messages ? "send" : "no-send",
    channel.bot_can_manage_webhooks ? "webhooks" : "no-webhooks",
  ];
  return `${name} (${flags.join(", ")})`;
}

function shortChannel(channelId: string) {
  return channelId ? `#...${channelId.slice(-6)}` : "#unknown";
}

function isoDate(date: Date) {
  return date.toISOString().slice(0, 10);
}

function parseIsoDate(value: string) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) {
    return null;
  }
  return new Date(Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])));
}

function utcMonday(date: Date) {
  const utc = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate()));
  const day = utc.getUTCDay();
  const offset = day === 0 ? -6 : 1 - day;
  return addUtcDays(utc, offset);
}

function addUtcDays(date: Date, days: number) {
  const next = new Date(date);
  next.setUTCDate(next.getUTCDate() + days);
  return next;
}

function utcWeekdayNumber(date: Date) {
  const day = date.getUTCDay();
  return day === 0 ? 7 : day;
}

function alignUtcDateToWeekday(date: Date, weekday: number) {
  const offset = (weekday - utcWeekdayNumber(date) + 7) % 7;
  return addUtcDays(date, offset);
}

function daysBetween(start: Date, end: Date) {
  const millisecondsPerDay = 24 * 60 * 60 * 1000;
  return Math.round((end.getTime() - start.getTime()) / millisecondsPerDay);
}

function minutesSinceMidnight(value: string) {
  const match = /^(\d{2}):(\d{2})$/.exec(value);
  if (!match) {
    return 0;
  }
  return Number(match[1]) * 60 + Number(match[2]);
}

function isHttpUrl(value: string) {
  try {
    const url = new URL(value);
    return url.protocol === "http:" || url.protocol === "https:";
  } catch {
    return false;
  }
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
