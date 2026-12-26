import { headers } from "next/headers";
import { redirect } from "next/navigation";

import {
  adminLoginPageHref,
  normalizeAdminReturnTo,
  signedOutAdminSession,
  type AdminSession,
} from "@/lib/admin-auth";
import { rustApiBaseUrl } from "@/lib/rust-proxy";

export type AdminSearchParams = Record<string, string | string[] | undefined>;

export function adminRouteReturnTo(route: string[] = [], searchParams: AdminSearchParams = {}) {
  const path = route.length > 0 ? `/admin/${route.map(encodeURIComponent).join("/")}` : "/admin";
  const params = new URLSearchParams();

  for (const [key, value] of Object.entries(searchParams)) {
    if (Array.isArray(value)) {
      for (const item of value) {
        params.append(key, item);
      }
    } else if (typeof value === "string") {
      params.set(key, value);
    }
  }

  const query = params.toString();
  return normalizeAdminReturnTo(query ? `${path}?${query}` : path);
}

// A backend outage is different from an explicit signed-out response. Never
// bounce a valid session to login because the service is temporarily down.
export async function getServerAdminSession(): Promise<AdminSession | null> {
  const cookie = (await headers()).get("cookie");
  if (!cookie) return signedOutAdminSession;

  try {
    const response = await fetch(new URL("admin/session", rustApiBaseUrl()), {
      cache: "no-store",
      headers: { accept: "application/json", cookie },
      redirect: "manual",
      signal: AbortSignal.timeout(10_000),
    });
    if (response.status === 401 || response.status === 403) return signedOutAdminSession;
    if (!response.ok) return null;

    const session = (await response.json()) as AdminSession;
    if (session.authenticated === false) return signedOutAdminSession;
    if (
      session.authenticated !== true ||
      typeof session.guild_id !== "string" ||
      !session.guild_id ||
      !session.user_id
    ) return null;
    return session;
  } catch {
    return null;
  }
}

export async function requireServerAdminSession(returnTo: string) {
  const session = await getServerAdminSession();
  if (session && !session.authenticated) {
    const guildId = new URL(returnTo, "https://admin.invalid").searchParams.get("guild_id");
    redirect(adminLoginPageHref(guildId || process.env.DISCORD_DEV_GUILD_ID || "", returnTo));
  }
  return session;
}
