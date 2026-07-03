"use client";

import { useMemo, useState } from "react";
import { AlertTriangleIcon, CalendarClockIcon, LockKeyholeIcon } from "lucide-react";
import { useQuery } from "@tanstack/react-query";

import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import type { AdminOverview } from "@/lib/admin-types";
import { StatusIcon, StatusPill, type ReadinessState } from "@/components/shared/status";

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

const weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

export function EventsCalendarWorkbench({ overview }: { overview: AdminOverview }) {
  const calendar = useEventsCalendarData(overview.guildId);

  return (
    <div className="events-workbench" data-testid="events-workbench">
      <section className="events-live-panel">
        <div className="events-panel-head">
          <div>
            <p className="context-label">Live Rust Calendar</p>
            <h3>Feed and event intake</h3>
          </div>
          <StatusPill state={calendar.sourcesState}>{calendar.sourcesLabel}</StatusPill>
        </div>
        <div className="events-stat-grid">
          <EventsStat label="Sources" value={String(calendar.sources.length)} state={calendar.sourcesState} />
          <EventsStat label="Events" value={String(calendar.events.length)} state={calendar.eventsState} />
          <EventsStat label="Next event" value={calendar.nextEventLabel} state={calendar.eventsState} />
        </div>
        <div className="events-source-list">
          {calendar.sources.length > 0 ? (
            calendar.sources.map((source, index) => (
              <article className="events-source-card" key={stringField(source, "id") ?? `source-${index}`}>
                <div>
                  <strong>{stringField(source, "name") ?? "Unnamed source"}</strong>
                  <StatusPill state={booleanField(source, "enabled") === false ? "watch" : "ready"}>
                    {booleanField(source, "enabled") === false ? "Paused" : "Enabled"}
                  </StatusPill>
                </div>
                <small>{stringField(source, "source_kind") ?? "event source"}</small>
              </article>
            ))
          ) : (
            <article className="events-empty-card">
              <AlertTriangleIcon />
              <span>Rust returned 0 event sources for this guild.</span>
            </article>
          )}
        </div>
      </section>

      <section className="events-live-panel">
        <div className="events-panel-head">
          <div>
            <p className="context-label">Week View</p>
            <h3>Current scheduled shape</h3>
          </div>
          <StatusPill state="dry-run">Read-only</StatusPill>
        </div>
        <div className="events-week-strip">
          {weekdays.map((day, index) => {
            const dayEvents = calendar.events.filter((event) => eventWeekday(event) === index);
            return (
              <span className={dayEvents.length > 0 ? "has-event" : undefined} key={day}>
                <b>{day}</b>
                <small>{dayEvents.length > 0 ? `${dayEvents.length} event(s)` : "Open"}</small>
              </span>
            );
          })}
        </div>
        <div className="events-proof-note">
          <LockKeyholeIcon />
          <p>
            Creating sources, importing feeds, scheduling reminders, and publishing Discord announcements require a
            signed-in owner session. This view only reads current Rust state.
          </p>
        </div>
      </section>
    </div>
  );
}

export function EventsCalendarPreview({ overview }: { overview: AdminOverview }) {
  const calendar = useEventsCalendarData(overview.guildId);
  const [title, setTitle] = useState("Community co-working night");
  const [details, setDetails] = useState("Bring one project, post your progress, and let TJARVIS remind the event role.");

  return (
    <div className="events-preview-panel" data-testid="events-preview-panel">
      <section className="events-live-panel">
        <div className="events-panel-head">
          <div>
            <p className="context-label">Discord Preview</p>
            <h3>Announcement draft</h3>
          </div>
          <StatusPill state={calendar.eventsState}>{calendar.eventsLabel}</StatusPill>
        </div>
        <label className="events-message-field">
          <span>Event title</span>
          <Input
            data-testid="events-preview-title"
            value={title}
            onChange={(event) => setTitle(event.target.value)}
          />
        </label>
        <label className="events-message-field">
          <span>Event details</span>
          <Textarea
            data-testid="events-preview-details"
            value={details}
            onChange={(event) => setDetails(event.target.value)}
          />
        </label>
      </section>

      <section className="events-discord-card" aria-label="Events Discord preview">
        <div className="events-discord-message">
          <strong>TJARVIS Events</strong>
          <p>{title}</p>
          <small>{details}</small>
          <span>Dry-run preview only. Signed-in owner proof is required before announce or reminder jobs run.</span>
        </div>
      </section>
    </div>
  );
}

export function EventsCalendarProof({ overview }: { overview: AdminOverview }) {
  const calendar = useEventsCalendarData(overview.guildId);
  const proofRows = [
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
    <div className="events-proof-panel" data-testid="events-proof-panel">
      <div className="events-proof-grid">
        {proofRows.map((row) => (
          <article className="events-proof-card" key={row.label}>
            <StatusIcon state={row.state} />
            <div>
              <strong>{row.label}</strong>
              <p>{row.detail}</p>
            </div>
            <StatusPill state={row.state}>{proofLabel(row.state)}</StatusPill>
          </article>
        ))}
      </div>
      <div className="events-proof-note">
        <CalendarClockIcon />
        <p>
          Next safe step: complete Discord OAuth, create or import one test event source, then prove one dry-run reminder
          before any scheduled Discord event output is approved.
        </p>
      </div>
    </div>
  );
}

function EventsStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span>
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
  const response = await fetch(`/api/tjarvis/${path}`, { cache: "no-store" });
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

function stringField(record: EventRecord, key: string) {
  const value = record[key];
  return typeof value === "string" && value.trim() ? value : null;
}

function booleanField(record: EventRecord, key: string) {
  const value = record[key];
  return typeof value === "boolean" ? value : null;
}

function nextEventLabel(events: EventRecord[]) {
  if (events.length === 0) {
    return "None";
  }
  const event = events[0];
  return stringField(event, "title") ?? stringField(event, "name") ?? "Queued";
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
