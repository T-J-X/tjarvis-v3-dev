import type { ReadinessState } from "@/components/shared/status";
import type { AdminApiResult } from "@/lib/admin-api";

type Result<T> = AdminApiResult<T> | undefined;
type Check = { state: ReadinessState; detail: string };

export type ProviderHealth = {
  provider: string;
  status: string;
  latency_ms: number;
  supported_languages: { code: string }[];
};

export type MeshDoctor = {
  guild_id: string;
  status: "ok" | "warning" | "blocked";
  issues: { status: "warning" | "blocked" }[];
};

export type MessageLinks = {
  links: {
    guild_id: string | null;
    module_key: string;
    relation: string;
    original_message_id: string;
    linked_message_id: string;
  }[];
};

export type ReactionMirrors = {
  mirrors: {
    guild_id: string | null;
    status: string;
    dry_run: boolean;
    error?: string | null;
  }[];
};

function unavailable(result: Result<unknown>, name: string): Check {
  if (!result) return { state: "watch", detail: `Loading ${name}…` };
  if (result.status === 401 || result.status === 403) {
    return { state: "needs-proof", detail: `Sign in to view ${name}.` };
  }
  return { state: "blocked", detail: `Could not verify ${name}.` };
}

function hasText(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

export function providerCheck(result: Result<ProviderHealth>): Check {
  const health = result?.payload;
  if (!result?.ok || !health || !hasText(health.provider) || !Array.isArray(health.supported_languages)
    || !health.supported_languages.every((language) => hasText(language?.code))) {
    return unavailable(result, "provider health");
  }
  const latency = Number.isFinite(health.latency_ms) ? ` in ${health.latency_ms} ms` : "";
  if (health.status !== "ok") return { state: "blocked", detail: `${health.provider} is unavailable.` };
  if (!health.supported_languages.length) return { state: "watch", detail: `${health.provider} reported no languages.` };
  return { state: "ready", detail: `${health.provider} responded${latency}.` };
}

export function doctorCheck(result: Result<MeshDoctor>, guildId: string): Check {
  const doctor = result?.payload;
  if (!result?.ok || doctor?.guild_id !== guildId || !Array.isArray(doctor.issues)
    || !doctor.issues.every((issue) => issue?.status === "warning" || issue?.status === "blocked")) {
    return unavailable(result, "this server’s mesh report");
  }
  if (doctor.status === "blocked" || doctor.issues.some((issue) => issue.status === "blocked")) {
    return { state: "blocked", detail: "Resolve blocking channel conflicts in Mesh Doctor." };
  }
  if (doctor.status === "warning" || doctor.issues.length) {
    return { state: "warning", detail: "Review channel warnings in Mesh Doctor." };
  }
  return doctor.status === "ok"
    ? { state: "ready", detail: "Mesh Doctor found no channel conflicts." }
    : unavailable(result, "this server’s mesh report");
}

export function linkCheck(result: Result<MessageLinks>, guildId: string): Check {
  const links = result?.payload?.links;
  if (!result?.ok || !Array.isArray(links) || !links.every((link) => link?.guild_id === guildId
    && hasText(link.module_key) && hasText(link.relation) && hasText(link.original_message_id) && hasText(link.linked_message_id))) {
    return unavailable(result, "this server’s message links");
  }
  // The message-links endpoint can also contain other modules' records.
  const count = links.filter((link) => link.module_key === "translation" && link.relation === "translation").length;
  if (!count) return { state: "watch", detail: "No recent translation links found." };
  return { state: "ready", detail: `${count} recent translation ${count === 1 ? "link" : "links"} recorded.` };
}

export function mirrorCheck(result: Result<ReactionMirrors>, guildId: string): Check {
  const mirrors = result?.payload?.mirrors;
  if (!result?.ok || !Array.isArray(mirrors) || !mirrors.every((mirror) => mirror?.guild_id === guildId
    && typeof mirror.dry_run === "boolean" && hasText(mirror.status))) {
    return unavailable(result, "this server’s reaction mirrors");
  }
  // Rust orders by created_at descending. An old success must not mask a later error.
  const latest = mirrors[0];
  if (!latest) return { state: "watch", detail: "No recent reaction mirrors found." };
  if (latest.status === "retrying") return { state: "watch", detail: "The latest reaction mirror is retrying." };
  if (latest.error || latest.status === "failed" || latest.status === "blocked") {
    return { state: "blocked", detail: "The latest reaction mirror was blocked or failed." };
  }
  if (latest.dry_run || latest.status === "dry_run" || latest.status === "dry_run_queued") {
    return { state: "test-mode", detail: "The latest mirror is a test. No Discord reaction was sent." };
  }
  if (latest.status === "sent") return { state: "ready", detail: "The latest Discord reaction mirror succeeded." };
  return { state: "watch", detail: "The latest reaction mirror has no confirmed delivery." };
}

export function routeState(mode: "live" | "dry_run", provider: ReadinessState, doctor: ReadinessState) {
  if (mode !== "live") return "test";
  if (provider === "blocked" || doctor === "blocked") return "failed";
  return provider === "ready" && doctor === "ready" ? "live" : "needs-proof";
}

type Plan = { dry_run: boolean };
export type TestReceipt = { delivery_id?: string; delivery_ids?: string[]; dry_run: boolean; plan?: Plan; plans?: Plan[] };

export function routeTestRecorded(receipt: TestReceipt) {
  return receipt.dry_run === true && hasText(receipt.delivery_id) && receipt.plan?.dry_run === true;
}

export function groupTestRecorded(receipt: TestReceipt) {
  return receipt.dry_run === true && Array.isArray(receipt.delivery_ids) && receipt.delivery_ids.length > 0
    && receipt.delivery_ids.every(hasText) && Array.isArray(receipt.plans) && receipt.plans.length === receipt.delivery_ids.length
    && receipt.plans.every((plan) => plan?.dry_run === true);
}

export function meshState(checks: ReadinessState[], enabled: boolean, mode: "live" | "dry_run"): ReadinessState {
  for (const state of ["blocked", "needs-proof", "warning", "watch"] as const) {
    if (checks.includes(state)) return state;
  }
  if (!enabled) return "paused";
  return mode === "live" ? "ready" : "test-mode";
}

// Reserve every explicit selection before filling untouched rows. Missing or duplicate
// saved targets need an operator's choice, never a substitute from a refreshed list.
export function channelChoices(selected: string[], available: string[]) {
  const reserved = new Set(selected);
  const defaults = available.filter((id) => !reserved.has(id));
  return selected.map((id) => id ? (available.includes(id) ? id : "") : defaults.shift() ?? "");
}

export function validGroupTargets(rowCount: number, channels: { channel_id: string }[]) {
  return rowCount >= 2 && channels.length === rowCount
    && new Set(channels.map((channel) => channel.channel_id).filter(Boolean)).size === rowCount;
}
