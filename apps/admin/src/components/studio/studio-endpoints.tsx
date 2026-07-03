"use client";

import { useQuery } from "@tanstack/react-query";

import type { AdminOverview } from "@/lib/admin-types";
import type { MissionStudio, StudioEndpoint, StudioEndpointResult } from "@/components/data/modules-data";
import { StatusPill, statusClass, type ReadinessState } from "@/components/shared/status";
import { cn } from "@/lib/utils";

export function StudioServerPanel({ studio, overview }: { studio: MissionStudio; overview: AdminOverview }) {
  const endpoints = studioEndpoints(studio.id, overview.guildId);

  return (
    <section className="rust-bridge-panel" aria-label={`${studio.title} Rust controls`}>
      <div className="rust-bridge-head">
        <div>
          <p className="context-label">Ubuntu Rust bridge</p>
          <h3>{studio.title} is connected through the Rust/Axum API.</h3>
          <p>
            The frontend is the workbench. The bot, Discord state, jobs, and receipts stay owned by the Rust service on
            the Ubuntu server.
          </p>
        </div>
        <StatusPill state="needs-proof">Session required</StatusPill>
      </div>
      <div className="rust-endpoint-grid">
        {endpoints.map((endpoint) => (
          <StudioEndpointCard endpoint={endpoint} key={endpoint.path} />
        ))}
      </div>
    </section>
  );
}

function StudioEndpointCard({ endpoint }: { endpoint: StudioEndpoint }) {
  const query = useQuery({
    queryKey: ["studio-endpoint", endpoint.path],
    queryFn: () => fetchStudioEndpoint(endpoint.path),
    staleTime: 15_000,
    retry: false,
  });

  const status = query.data ? endpointStatus(query.data) : query.isFetching ? "test-mode" : "watch";
  const count = query.data?.ok ? payloadCount(query.data.payload, endpoint.countKey) : undefined;
  const detail = endpointDetail(query.data, query.error);
  const countText = endpointCountText(query.data, query.error, query.isFetching, count);

  return (
    <article className={cn("rust-endpoint-card", statusClass(status))}>
      <div>
        <strong>{endpoint.label}</strong>
        <small>{endpoint.description}</small>
      </div>
      <StatusPill state={status}>{endpointStatusLabel(query.data, query.isFetching)}</StatusPill>
      <span className="rust-endpoint-count">{countText}</span>
      <p>{detail}</p>
    </article>
  );
}

function studioEndpoints(studioId: string, guildId: string): StudioEndpoint[] {
  const guild = encodeURIComponent(guildId);
  const shared: StudioEndpoint[] = [
    {
      label: "Delivery receipts",
      description: "Webhook/job output recorded by Rust.",
      path: `webhook-deliveries?guild_id=${guild}&limit=10`,
      countKey: "deliveries",
    },
  ];

  if (studioId === "translation") {
    return [
      {
        label: "Mesh groups",
        description: "Language channel groups.",
        path: `translation/groups?guild_id=${guild}`,
        countKey: "groups",
      },
      {
        label: "Single routes",
        description: "One-way translation routes.",
        path: `translation/routes?guild_id=${guild}`,
        countKey: "routes",
      },
      {
        label: "Message links",
        description: "Original to translated message pairs.",
        path: `translation/message-links?guild_id=${guild}&limit=10`,
        countKey: "links",
      },
      {
        label: "Reaction mirrors",
        description: "Cross-language reaction receipts.",
        path: `translation/reaction-mirrors?guild_id=${guild}&limit=10`,
        countKey: "mirrors",
      },
    ];
  }

  if (studioId === "events") {
    return [
      {
        label: "Event series",
        description: "Recurring calendar schedules.",
        path: `events/series?guild_id=${guild}`,
        countKey: "series",
      },
      {
        label: "Reminders",
        description: "Queued reminder records.",
        path: `events/reminders?guild_id=${guild}&limit=10`,
        countKey: "reminders",
      },
      {
        label: "Announcements",
        description: "Scheduled Discord posts.",
        path: `scheduled-announcements?guild_id=${guild}&limit=10`,
        countKey: "announcements",
      },
      ...shared,
    ];
  }

  if (studioId === "webhooks") {
    return [
      {
        label: "Posting identities",
        description: "Webhook aliases and stored avatar URLs.",
        path: `webhooks?guild_id=${guild}`,
        countKey: "webhooks",
      },
      {
        label: "Delivery receipts",
        description: "Alias send/check output recorded by Rust.",
        path: `webhook-deliveries?guild_id=${guild}&limit=10`,
        countKey: "deliveries",
      },
      {
        label: "Discord channels",
        description: "Synced channel permissions for webhook targeting.",
        path: `discord/guilds/${guild}/channels`,
        countKey: "channels",
      },
    ];
  }

  if (studioId === "roles") {
    return [
      {
        label: "Role panels",
        description: "Self-serve panel records.",
        path: `roles/panels?guild_id=${guild}`,
        countKey: "panels",
      },
      {
        label: "Reaction roles",
        description: "Emoji to role bindings.",
        path: `roles/reaction-roles?guild_id=${guild}`,
        countKey: "reaction_roles",
      },
      {
        label: "Assignments",
        description: "Role add/remove receipts.",
        path: `roles/reaction-role-assignments?guild_id=${guild}&limit=10`,
        countKey: "assignments",
      },
      ...shared,
    ];
  }

  if (studioId === "welcome") {
    return [
      {
        label: "Welcome rules",
        description: "Arrival message rules.",
        path: `onboarding/welcome-rules?guild_id=${guild}`,
        countKey: "rules",
      },
      {
        label: "Goodbye rules",
        description: "Departure message rules.",
        path: `onboarding/goodbye-rules?guild_id=${guild}`,
        countKey: "rules",
      },
      {
        label: "Autorole rules",
        description: "Join-time role assignment rules.",
        path: `onboarding/autorole-rules?guild_id=${guild}`,
        countKey: "rules",
      },
      {
        label: "Autorole assignments",
        description: "Test mode and queued role assignment proof.",
        path: `onboarding/autorole-assignments?guild_id=${guild}&limit=10`,
        countKey: "assignments",
      },
      ...shared,
    ];
  }

  if (studioId === "tickets") {
    return [
      {
        label: "Ticket categories",
        description: "Support intake routes.",
        path: `tickets/categories?guild_id=${guild}`,
        countKey: "categories",
      },
      {
        label: "Forms",
        description: "Form builder records.",
        path: `forms?guild_id=${guild}`,
        countKey: "forms",
      },
      ...shared,
    ];
  }

  if (studioId === "polls") {
    return [
      {
        label: "Polls",
        description: "Questions, votes, and close jobs.",
        path: `polls?guild_id=${guild}`,
        countKey: "polls",
      },
      {
        label: "Giveaways",
        description: "Entries, draws, and winners.",
        path: `giveaways?guild_id=${guild}`,
        countKey: "giveaways",
      },
      ...shared,
    ];
  }

  if (studioId === "commands") {
    return [
      {
        label: "Custom commands",
        description: "Owner-authored command responses.",
        path: `commands/custom?guild_id=${guild}`,
        countKey: "commands",
      },
      {
        label: "Aliases",
        description: "Short aliases mapped to command targets.",
        path: `commands/aliases?guild_id=${guild}`,
        countKey: "aliases",
      },
      ...shared,
    ];
  }

  if (studioId === "safety") {
    return [
      {
        label: "Automod rules",
        description: "Detection and action plans.",
        path: `automod/rules?guild_id=${guild}`,
        countKey: "rules",
      },
      {
        label: "Moderation cases",
        description: "Staff audit records.",
        path: `moderation/cases?guild_id=${guild}&limit=10`,
        countKey: "cases",
      },
      {
        label: "Doctor",
        description: "Live-write readiness report.",
        path: "doctor",
      },
    ];
  }

  return [
    {
      label: "Guilds",
      description: "Cached Discord servers.",
      path: "discord/guilds",
      countKey: "guilds",
    },
    {
      label: "Backups",
      description: "Backup files and verification.",
      path: "backups",
      countKey: "backups",
    },
    ...shared,
  ];
}

async function fetchStudioEndpoint(path: string): Promise<StudioEndpointResult> {
  const href = `/api/tjarvis/${path.replace(/^\/+/, "")}`;
  const response = await fetch(href, { cache: "no-store" });
  const text = await response.text();
  let payload: unknown = null;

  if (text) {
    try {
      payload = JSON.parse(text);
    } catch {
      payload = { raw: text.slice(0, 240) };
    }
  }

  return {
    ok: response.ok,
    status: response.status,
    payload,
    error: !response.ok && payload && typeof payload === "object" && "error" in payload
      ? String((payload as { error?: unknown }).error)
      : undefined,
  };
}

function endpointStatus(result?: StudioEndpointResult): ReadinessState {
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

function endpointStatusLabel(result: StudioEndpointResult | undefined, isFetching: boolean) {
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

function endpointDetail(result: StudioEndpointResult | undefined, error: Error | null) {
  if (error) {
    return `Unable to reach the Rust bridge: ${error.message}`;
  }
  if (!result) {
    return "Checking the Ubuntu Rust service.";
  }
  if (result.ok) {
    return "Connected to the live Rust backend.";
  }
  if (result.status === 401 || result.status === 403) {
    return "Protected Rust data. Sign in once from the sidebar to inspect it.";
  }
  return result.error ?? "Rust returned a protected or unavailable response.";
}

function endpointCountText(
  result: StudioEndpointResult | undefined,
  error: Error | null,
  isFetching: boolean,
  count: number | undefined
) {
  if (typeof count === "number") {
    return String(count);
  }
  if (error) {
    return "Error";
  }
  if (isFetching && !result) {
    return "...";
  }
  if (result?.status === 401 || result?.status === 403) {
    return "Locked";
  }
  if (result?.ok) {
    return "Live";
  }
  if (result && !result.ok) {
    return "Error";
  }
  return "0";
}

function payloadCount(payload: unknown, preferredKey?: string): number | undefined {
  if (Array.isArray(payload)) {
    return payload.length;
  }
  if (!payload || typeof payload !== "object") {
    return undefined;
  }

  const record = payload as Record<string, unknown>;
  if (preferredKey && Array.isArray(record[preferredKey])) {
    return record[preferredKey].length;
  }

  for (const value of Object.values(record)) {
    if (Array.isArray(value)) {
      return value.length;
    }
  }

  return undefined;
}
