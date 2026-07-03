export type AdminSession = {
  authenticated: boolean;
  guild_id: string | null;
  user_id: string | null;
  username: string | null;
  is_owner: boolean;
  role_ids: string[];
  expires_at: string | null;
};

export const signedOutAdminSession: AdminSession = {
  authenticated: false,
  guild_id: null,
  user_id: null,
  username: null,
  is_owner: false,
  role_ids: [],
  expires_at: null,
};

export function normalizeAdminReturnTo(value?: string | null) {
  const trimmed = value?.trim();
  if (!trimmed || trimmed === "/admin/login") {
    return "/admin";
  }

  if (trimmed.startsWith("/admin") && !trimmed.startsWith("//") && !trimmed.includes("://")) {
    return trimmed;
  }

  return "/admin";
}

export function adminLoginPageHref(guildId: string, returnTo?: string | null) {
  const params = new URLSearchParams({
    guild_id: guildId,
    return_to: normalizeAdminReturnTo(returnTo),
  });
  return `/admin/login?${params.toString()}`;
}

export function discordLoginHref(guildId: string, returnTo?: string | null) {
  const params = new URLSearchParams({
    guild_id: guildId,
    return_to: normalizeAdminReturnTo(returnTo),
  });
  return `/admin/auth/discord/start?${params.toString()}`;
}

export function discordLogoutHref(guildId: string, returnTo?: string | null) {
  const params = new URLSearchParams({ guild_id: guildId });
  if (returnTo?.trim()) {
    params.set("return_to", normalizeAdminReturnTo(returnTo));
  }
  return `/admin/auth/logout?${params.toString()}`;
}

export function adminLoggedOutPageHref(guildId?: string | null, returnTo?: string | null) {
  const params = new URLSearchParams({
    signed_out: "1",
    return_to: normalizeAdminReturnTo(returnTo),
  });

  if (guildId?.trim()) {
    params.set("guild_id", guildId.trim());
  }

  return `/admin/login?${params.toString()}`;
}

export function firstSearchParam(value: string | string[] | undefined) {
  return Array.isArray(value) ? value[0] : value;
}

export function isTruthySearchFlag(value: string | string[] | undefined) {
  const first = firstSearchParam(value)?.trim();
  return Boolean(first && first !== "0" && first.toLowerCase() !== "false");
}
