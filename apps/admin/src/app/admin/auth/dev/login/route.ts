import { normalizeAdminReturnTo } from "@/lib/admin-auth";
import { developerLoginEnabledForGuild } from "@/lib/admin-dev-login";
import { proxyRustRequest } from "@/lib/rust-proxy";

function denied(guildId: string, returnTo: string) {
  const query = new URLSearchParams({ error: "dev", return_to: returnTo });
  if (guildId) query.set("guild_id", guildId);
  return new Response(null, {
    status: 303,
    headers: { location: `/admin/login?${query}`, "cache-control": "no-store" },
  });
}

export async function POST(request: Request) {
  const form = await request.formData().catch(() => null);
  const value = (name: string) => {
    const field = form?.get(name);
    return typeof field === "string" ? field.trim() : "";
  };
  const guildId = value("guild_id") || process.env.DISCORD_DEV_GUILD_ID?.trim() || "";
  if (!developerLoginEnabledForGuild(guildId)) {
    return new Response(null, { status: 403, headers: { "cache-control": "no-store" } });
  }
  const returnTo = normalizeAdminReturnTo(value("return_to"));
  const username = value("dev_username") || value("username");
  const password = value("dev_password") || value("password");
  if (!username || !password) return denied(guildId, returnTo);

  const body = new URLSearchParams({ username, password, return_to: returnTo });
  if (guildId) body.set("guild_id", guildId);
  const headers = new Headers(request.headers);
  headers.delete("content-length");
  headers.delete("content-type");
  // Keep credentials in the form body across both hops. Never copy the
  // incoming query string or include form fields in diagnostics.
  const upstream = new Request(new URL("/admin/auth/dev/login", request.url), {
    method: "POST",
    headers,
    body,
  });
  const response = await proxyRustRequest(upstream, "admin/auth/dev/login");
  if (response.status === 401) return denied(guildId, returnTo);
  if (response.status === 303) {
    response.headers.set("location", normalizeAdminReturnTo(response.headers.get("location")));
  }
  return response;
}
