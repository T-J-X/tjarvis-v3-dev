import type { AdminOverview } from "@/lib/admin-types";
import { type AdminSession, signedOutAdminSession } from "@/lib/admin-auth";
import { mockAdminOverview } from "@/lib/mock-admin-data";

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

export type AdminSessionPayload = {
  guild_id: string | null;
  user_id: string | null;
  username: string | null;
  is_owner: boolean;
  role_ids: string[];
  expires_at: string | null;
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
  channels?: DiscordChannelRecord[];
};

export type DiscordRolesPayload = {
  roles?: DiscordRoleRecord[];
};

export type SyncDiscordChannelsPayload = {
  guild_id: string;
  channels?: DiscordChannelRecord[];
  roles?: DiscordRoleRecord[];
};

export async function fetchAdminApi<T>(path: string, init?: RequestInit): Promise<AdminApiResult<T>> {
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

    return {
      ok: response.ok,
      status: response.status,
      payload,
      error:
        payload && typeof payload === "object" && "error" in payload
          ? String((payload as { error?: unknown }).error)
          : undefined,
    };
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
  const result = await fetchAdminApi<AdminSessionPayload>("admin/session");
  if (!result.ok || !result.payload) {
    return signedOutAdminSession;
  }
  return {
    ...signedOutAdminSession,
    ...result.payload,
  };
}

export async function getAdminOverview(guildId = mockAdminOverview.guildId) {
  const response = await fetch(`/api/tjarvis/admin/overview?guild_id=${guildId}`, {
    cache: "no-store",
  });

  if (!response.ok) {
    throw new Error(`TJARVIS API returned ${response.status}`);
  }

  return normalizeAdminOverview((await response.json()) as RawAdminOverview);
}

export async function getAdminRbac(guildId: string): Promise<AdminApiResult<AdminRbacPolicy>> {
  return fetchAdminApi<AdminRbacPolicy>(`admin/rbac?guild_id=${encodeURIComponent(guildId)}`);
}

export async function updateAdminRbac(payload: AdminRbacUpdatePayload): Promise<AdminApiResult<{ setting?: unknown }>> {
  return fetchAdminApi<{ setting?: unknown }>("admin/rbac", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify(payload),
  });
}

export async function getDiscordChannels(guildId: string): Promise<AdminApiResult<DiscordChannelsPayload>> {
  return fetchAdminApi<DiscordChannelsPayload>(`discord/guilds/${encodeURIComponent(guildId)}/channels`);
}

export async function getDiscordRoles(guildId: string): Promise<AdminApiResult<DiscordRolesPayload>> {
  return fetchAdminApi<DiscordRolesPayload>(`discord/guilds/${encodeURIComponent(guildId)}/roles`);
}

export async function syncDiscordChannels(guildId: string): Promise<AdminApiResult<SyncDiscordChannelsPayload>> {
  return fetchAdminApi<SyncDiscordChannelsPayload>(`discord/guilds/${encodeURIComponent(guildId)}/channels/sync`, {
    method: "POST",
  });
}

export async function getAdminWriteMode() {
  return fetchAdminApi<{ guild_id: string; write_mode: "dry_run" | "live" }>("admin/write-mode");
}

export async function setAdminWriteMode(mode: "dry_run" | "live") {
  return fetchAdminApi<{ write_mode: string }>("admin/write-mode", {
    method: "POST",
    headers: {
      "content-type": "application/json",
    },
    body: JSON.stringify({ write_mode: mode }),
  });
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
  return {
    guildId: payload.guildId ?? payload.guild_id ?? "unknown",
    guildName: payload.guildName ?? payload.guild_name ?? "Unknown Server",
    writeMode: payload.writeMode ?? payload.write_mode ?? "dry_run",
    apiMode: payload.apiMode ?? payload.api_mode ?? "rust",
    nextAction: payload.nextAction ?? payload.next_action ?? {
      label: "System Ready",
      reason: "No immediate actions required.",
      href: "/admin",
      state: "ok",
      routeCode: "system",
    },
    safetySignals: payload.safetySignals ?? payload.safety_signals ?? [],
    launchGates: payload.launch_gates ?? [],
    workflows: payload.workflows ?? [],
    moduleSignals: payload.module_signals ?? [],
    activity: payload.activity ?? [],
    backup: payload.backup ?? {
      label: "Unknown",
      detail: "No backup data available.",
      state: "warn",
    },
  };
}
