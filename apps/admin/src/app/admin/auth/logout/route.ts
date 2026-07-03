import { adminLoggedOutPageHref } from "@/lib/admin-auth";
import { proxyRustRequest } from "@/lib/rust-proxy";

export async function GET(request: Request) {
  const response = await proxyRustRequest(request, "admin/auth/logout");
  const headers = new Headers(response.headers);

  if (response.status >= 300 && response.status < 400) {
    const incoming = new URL(request.url);
    const rustLocation = headers.get("location");
    const rustRedirect = rustLocation ? new URL(rustLocation, incoming.origin) : null;
    const guildId =
      incoming.searchParams.get("guild_id") ??
      rustRedirect?.searchParams.get("guild_id") ??
      null;
    const returnTo = incoming.searchParams.get("return_to") ?? "/admin";

    headers.set("location", adminLoggedOutPageHref(guildId, returnTo));
  }

  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}
