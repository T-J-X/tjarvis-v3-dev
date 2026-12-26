import type { AdminOverview } from "@/lib/admin-types";
import { type AdminSession, signedOutAdminSession } from "@/lib/admin-auth";

export type AdminApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

export type AdminRbacPolicy = {
  guildId: string;
  roleIds: string[];
  ownerBypass: boolean;
};

export type AdminRbacUpdatePayload = {
  guild_id: string;
  role_ids: string[];
  owner_bypass: boolean;
  actor_user_id?: string | null;
};

export type AdminWriteMode = {
  guildId: string;
  writeMode: AdminOverview["writeMode"];
  defaultWriteMode: AdminOverview["writeMode"];
  requestedWriteMode?: AdminOverview["writeMode"] | null;
  liveReady: boolean;
};

export type DiscordChannelRecord = {
  guild_id: string;
  channel_id: string;
  parent_channel_id: string | null;
  name: string | null;
  kind: string;
  position: number | null;
  nsfw: boolean;
  bot_can_view: boolean;
  bot_can_send_messages: boolean;
  bot_can_manage_webhooks: boolean;
  bot_can_manage_messages: boolean;
  bot_can_read_message_history: boolean;
  bot_can_add_reactions: boolean;
  bot_can_embed_links: boolean;
  bot_can_attach_files: boolean;
  bot_can_use_external_emojis: boolean;
  webhook_exists: boolean;
  webhook_healthy: boolean;
  translation_language_code: string | null;
  translation_enabled: boolean;
  translation_mesh_count: number;
  single_route_count: number;
  last_synced_at: string | null;
  last_error: string | null;
};

export type DiscordRoleRecord = {
  guild_id: string;
  role_id: string;
  name: string | null;
  position: number | null;
  permissions: string | null;
  is_deleted: boolean;
};

export type DiscordChannelsPayload = {
  channels: DiscordChannelRecord[];
};

export type DiscordRolesPayload = {
  roles: DiscordRoleRecord[];
};

export type SyncDiscordChannelsPayload = DiscordChannelsPayload & DiscordRolesPayload & {
  guild_id: string;
};

export async function fetchAdminApi<T>(
  path: string,
  init?: RequestInit,
  validate?: (payload: T) => boolean
): Promise<AdminApiResult<T>> {
  try {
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

    const status = response.status;
    const error = payload && typeof payload === "object" && "error" in payload && typeof payload.error === "string"
      ? payload.error
      : undefined;
    if (!response.ok || error) {
      return { ok: false, status, payload: null, error: error || `Rust returned HTTP ${status}.` };
    }
    if (!payload || typeof payload !== "object" || (validate && !validate(payload))) {
      return { ok: false, status, payload: null, error: "Rust returned an unexpected response. Refresh to verify the current state." };
    }
    return { ok: true, status, payload };
  } catch (error) {
    return {
      ok: false,
      status: 0,
      payload: null,
      error: error instanceof Error ? error.message : "Network error while calling /api/tjarvis.",
    };
  }
}

export async function getAdminSession(): Promise<AdminSession> {
  const result = await fetchAdminApi<AdminSession>("admin/session");
  return result.ok && result.payload?.authenticated === true ? result.payload : signedOutAdminSession;
}

export async function getAdminOverview(guildId: string) {
  const response = await fetchAdminApi<RawAdminOverview>(`admin/overview?guild_id=${encodeURIComponent(guildId)}`);
  if (!response.ok || !response.payload) {
    throw new Error(response.error ?? "Could not retrieve the admin overview.");
  }
  const overview = normalizeAdminOverview(response.payload);
  if (overview.guildId !== guildId || overview.apiMode !== "rust" || !validMode(overview.writeMode)) {
    throw new Error("Rust could not confirm the active server and publishing mode. Admin actions are disabled.");
  }
  return overview;
}

export async function getAdminRbac(guildId: string): Promise<AdminApiResult<AdminRbacPolicy>> {
  const result = await fetchAdminApi<AdminRbacPolicy>(`admin/rbac?guild_id=${encodeURIComponent(guildId)}`, undefined,
    (policy) => policy.guildId === guildId && typeof policy.ownerBypass === "boolean"
      && Array.isArray(policy.roleIds) && policy.roleIds.every((id) => typeof id === "string"));
  if (!result.ok || !result.payload) return result;
  const roleIds = [...new Set(result.payload.roleIds.map((id) => id.trim()).filter((id) => id && id !== guildId))];
  return { ...result, payload: { ...result.payload, roleIds } };
}

export async function updateAdminRbac(payload: AdminRbacUpdatePayload) {
  return fetchAdminApi<{ setting: { guild_id: string; value: Pick<AdminRbacUpdatePayload, "role_ids" | "owner_bypass"> } }>("admin/rbac", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  }, ({ setting }) => setting?.guild_id === payload.guild_id && setting.value?.owner_bypass === payload.owner_bypass
    && Array.isArray(setting.value.role_ids) && setting.value.role_ids.length === payload.role_ids.length
    && setting.value.role_ids.every((id) => payload.role_ids.includes(id)));
}

function validChannels(rows: DiscordChannelRecord[], guildId: string) {
  return Array.isArray(rows) && rows.every((row) =>
    row?.guild_id === guildId && typeof row.channel_id === "string" && typeof row.kind === "string"
    && typeof row.bot_can_view === "boolean" && typeof row.bot_can_send_messages === "boolean");
}

function validRoles(rows: DiscordRoleRecord[], guildId: string) {
  return Array.isArray(rows) && rows.every((row) => row?.guild_id === guildId && typeof row.role_id === "string");
}

export function isMessageChannel(channel: DiscordChannelRecord) {
  return channel.bot_can_view && channel.bot_can_send_messages && ["text", "announcement"].includes(channel.kind);
}

export async function getDiscordChannels(guildId: string): Promise<AdminApiResult<DiscordChannelsPayload>> {
  return fetchAdminApi<DiscordChannelsPayload>(`discord/guilds/${encodeURIComponent(guildId)}/channels`, undefined,
    ({ channels }) => validChannels(channels, guildId));
}

export async function getDiscordRoles(guildId: string): Promise<AdminApiResult<DiscordRolesPayload>> {
  return fetchAdminApi<DiscordRolesPayload>(`discord/guilds/${encodeURIComponent(guildId)}/roles`, undefined,
    ({ roles }) => validRoles(roles, guildId));
}

export function discordChannelsQuery(guildId: string) {
  return { queryKey: ["discord-channels", guildId], queryFn: () => getDiscordChannels(guildId), retry: false };
}

export function discordRolesQuery(guildId: string) {
  return { queryKey: ["discord-roles", guildId], queryFn: () => getDiscordRoles(guildId), retry: false };
}

export async function syncDiscordChannels(guildId: string): Promise<AdminApiResult<SyncDiscordChannelsPayload>> {
  return fetchAdminApi<SyncDiscordChannelsPayload>(`discord/guilds/${encodeURIComponent(guildId)}/channels/sync`, {
    method: "POST",
  }, (data) => data.guild_id === guildId && validChannels(data.channels, guildId) && validRoles(data.roles, guildId));
}

function validMode(mode: unknown) {
  return mode === "dry_run" || mode === "live";
}

function validWriteMode(guildId: string) {
  return (data: AdminWriteMode) =>
    data.guildId === guildId && validMode(data.writeMode) && validMode(data.defaultWriteMode)
    && (data.requestedWriteMode == null || validMode(data.requestedWriteMode))
    && typeof data.liveReady === "boolean"
    && (!data.liveReady || data.writeMode === "live")
    && (data.writeMode !== "live" || (
      data.defaultWriteMode === "live"
      && (data.requestedWriteMode === undefined || data.requestedWriteMode === "live")
    ));
}

export function adminWriteModeQuery(guildId: string) {
  return {
    queryKey: ["admin-write-mode", guildId],
    queryFn: () => fetchAdminApi<AdminWriteMode>(`admin/write-mode?guild_id=${encodeURIComponent(guildId)}`, undefined, validWriteMode(guildId)),
    retry: false,
    refetchInterval: 30_000,
  };
}

export async function setAdminWriteMode(guildId: string, mode: AdminWriteMode["writeMode"], actor: string | null) {
  return fetchAdminApi<AdminWriteMode>("admin/write-mode", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify({ guild_id: guildId, write_mode: mode, actor_user_id: actor }),
  }, validWriteMode(guildId));
}

type RawAdminOverview = Partial<AdminOverview> & {
  guild_id?: string;
  guild_name?: string;
  write_mode?: AdminOverview["writeMode"];
  api_mode?: AdminOverview["apiMode"];
  next_action?: AdminOverview["nextAction"];
  safety_signals?: AdminOverview["safetySignals"];
  launch_gates?: AdminOverview["launchGates"];
  module_signals?: AdminOverview["moduleSignals"];
};

function normalizeAdminOverview(payload: RawAdminOverview): AdminOverview {
  const writeMode = payload.writeMode ?? payload.write_mode;
  const apiMode = payload.apiMode ?? payload.api_mode;
  if (!writeMode || !apiMode) {
    throw new Error("The admin overview did not include the publishing mode or data source.");
  }
  return {
    guildId: payload.guildId ?? payload.guild_id ?? "unknown",
    guildName: payload.guildName ?? payload.guild_name ?? "Unknown Server",
    writeMode,
    apiMode,
    nextAction: payload.nextAction ?? payload.next_action ?? {
      label: "Review setup",
      reason: "No recommended action was provided.",
      href: "/admin",
      state: "warn",
      routeCode: "system",
    },
    safetySignals: payload.safetySignals ?? payload.safety_signals ?? [],
    launchGates: payload.launchGates ?? payload.launch_gates ?? [],
    workflows: payload.workflows ?? [],
    moduleSignals: payload.moduleSignals ?? payload.module_signals ?? [],
    activity: payload.activity ?? [],
    backup: payload.backup ?? {
      label: "Unknown",
      detail: "No backup data available.",
      state: "warn",
    },
  };
}
