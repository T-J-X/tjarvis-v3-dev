function inferRustBaseFromEnv() {
  const bindAddr = process.env.TJARVIS_BIND_ADDR?.trim();
  if (!bindAddr) {
    return null;
  }

  const normalized = bindAddr.includes("://") ? bindAddr : `http://${bindAddr}`;

  try {
    const parsed = new URL(normalized);
    return `${parsed.protocol}//${parsed.host}/`;
  } catch {
    return null;
  }
}

const DEFAULT_RUST_BASE_URL = inferRustBaseFromEnv() ?? "http://127.0.0.1:8787/";

function normalizeBaseUrl(value: string) {
  return value.endsWith("/") ? value : `${value}/`;
}

export function normalizeRustApiBase(value: string) {
  const url = new URL(normalizeBaseUrl(value));
  const path = url.pathname.replace(/\/+$/g, "");

  if (!path || path === "/") {
    url.pathname = "/api/";
  } else if (path.endsWith("/api")) {
    url.pathname = `${path}/`;
  } else {
    url.pathname = `${path}/api/`;
  }

  url.search = "";
  url.hash = "";
  return url.toString();
}

export function rustBaseUrl() {
  const configured = process.env.TJARVIS_RUST_BASE_URL ?? DEFAULT_RUST_BASE_URL;
  return normalizeBaseUrl(configured);
}

export function rustApiBaseUrl() {
  return normalizeRustApiBase(process.env.TJARVIS_API_BASE_URL ?? rustBaseUrl());
}

export function buildRustUrl(path: string, baseUrl = rustBaseUrl()) {
  const cleanPath = path.replace(/^\/+/, "");
  return new URL(cleanPath, baseUrl);
}

export function rustProxyHeaders(request: Request) {
  const incoming = new URL(request.url);
  const headers = new Headers(request.headers);
  headers.delete("host");

  if (!headers.has("x-forwarded-host")) {
    headers.set("x-forwarded-host", incoming.host);
  }
  if (!headers.has("x-forwarded-proto")) {
    headers.set("x-forwarded-proto", incoming.protocol.replace(/:$/, ""));
  }

  return headers;
}

export async function proxyRustRequest(request: Request, path: string, baseUrl = rustBaseUrl()) {
  const incoming = new URL(request.url);
  const target = buildRustUrl(path, baseUrl);
  target.search = incoming.search;

  const headers = rustProxyHeaders(request);

  const response = await fetch(target, {
    method: request.method,
    headers,
    body: request.method === "GET" || request.method === "HEAD" ? undefined : request.body,
    cache: "no-store",
    redirect: "manual",
    duplex: "half",
  } as RequestInit);

  const responseHeaders = new Headers(response.headers);
  responseHeaders.delete("content-encoding");
  responseHeaders.delete("content-length");

  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers: responseHeaders,
  });
}
