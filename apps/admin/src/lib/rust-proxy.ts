const DEFAULT_RUST_BASE = "http://127.0.0.1:8787/";

function serviceBase(value: string) {
  const url = new URL(value.trim());
  if (!["http:", "https:"].includes(url.protocol) || url.username || url.password) {
    throw new Error("Invalid Rust backend URL");
  }
  url.pathname = url.pathname.replace(/\/+$/, "").replace(/\/api$/, "") + "/";
  url.search = "";
  url.hash = "";
  return url;
}

export function normalizeRustApiBase(value: string) {
  return new URL("api/", serviceBase(value)).toString();
}

// An explicitly configured service is authoritative. Replaying an ambiguous
// failure (even an OAuth callback GET) can issue the same operation twice.
export function rustBaseUrl() {
  const configured = process.env.TJARVIS_RUST_BASE_URL?.trim() || process.env.TJARVIS_API_BASE_URL?.trim();
  if (configured) return serviceBase(configured).toString();

  const bind = process.env.TJARVIS_BIND_ADDR?.trim();
  if (!bind) return DEFAULT_RUST_BASE;
  const url = serviceBase(bind.includes("://") ? bind : `http://${bind}`);
  if (url.hostname === "0.0.0.0") url.hostname = "127.0.0.1";
  if (url.hostname === "[::]") url.hostname = "[::1]";
  return url.toString();
}

export function rustApiBaseUrl() {
  return normalizeRustApiBase(process.env.TJARVIS_API_BASE_URL?.trim() || rustBaseUrl());
}

function upstreamHeaders(request: Request) {
  const incoming = new URL(request.url);
  const headers = new Headers();
  for (const name of ["accept", "content-type", "cookie", "origin", "sec-fetch-site"]) {
    const value = request.headers.get(name);
    if (value) headers.set(name, value);
  }
  headers.set("x-forwarded-host", request.headers.get("x-forwarded-host") || request.headers.get("host") || incoming.host);
  headers.set("x-forwarded-proto", request.headers.get("x-forwarded-proto") || incoming.protocol.slice(0, -1));
  return headers;
}

export async function proxyRustRequest(request: Request, path: string, api = false) {
  try {
    const target = new URL(api ? rustApiBaseUrl() : rustBaseUrl());
    // Append path segments to the pinned backend without interpreting a
    // decoded route parameter as a URL or allowing it to change the origin.
    target.pathname += path;
    target.search = new URL(request.url).search;
    const response = await fetch(target, {
      method: request.method,
      headers: upstreamHeaders(request),
      body: request.method === "GET" || request.method === "HEAD" ? undefined : await request.arrayBuffer(),
      cache: "no-store",
      redirect: "manual",
      signal: AbortSignal.timeout(30_000),
    });
    const headers = new Headers(response.headers);
    for (const name of ["connection", "content-encoding", "content-length", "keep-alive", "transfer-encoding"]) {
      headers.delete(name);
    }
    headers.set("cache-control", "private, no-store");
    return new Response(response.body, { status: response.status, headers });
  } catch {
    return Response.json(
      { error: "TJARVIS Rust API request failed.", code: "ProxyError" },
      { status: 502, headers: { "cache-control": "no-store" } },
    );
  }
}
