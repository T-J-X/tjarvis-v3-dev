import { headers } from "next/headers";
import { redirect } from "next/navigation";

import {
  adminLoginPageHref,
  normalizeAdminReturnTo,
  signedOutAdminSession,
  type AdminSession,
} from "@/lib/admin-auth";
import { mockAdminOverview } from "@/lib/mock-admin-data";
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

export async function getServerAdminSession(): Promise<AdminSession> {
  const incomingHeaders = await headers();
  const cookie = incomingHeaders.get("cookie");
  const forwardedHost = incomingHeaders.get("x-forwarded-host") ?? incomingHeaders.get("host");
  const forwardedProto = incomingHeaders.get("x-forwarded-proto");
  const target = new URL("admin/session", rustApiBaseUrl());
  const requestHeaders = new Headers({
    accept: "application/json",
  });

  if (cookie) {
    requestHeaders.set("cookie", cookie);
  }
  if (forwardedHost) {
    requestHeaders.set("x-forwarded-host", forwardedHost);
  }
  if (forwardedProto) {
    requestHeaders.set("x-forwarded-proto", forwardedProto);
  }

  try {
    const response = await fetch(target, {
      cache: "no-store",
      headers: requestHeaders,
    });

    if (!response.ok) {
      return signedOutAdminSession;
    }

    return (await response.json()) as AdminSession;
  } catch {
    return signedOutAdminSession;
  }
}

export async function requireServerAdminSession(returnTo: string) {
  const session = await getServerAdminSession();

  if (!session.authenticated) {
    redirect(adminLoginPageHref(mockAdminOverview.guildId, returnTo));
  }

  return session;
}
