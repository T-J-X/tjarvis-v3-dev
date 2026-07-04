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
const FALLBACK_RUST_BASE_URLS = ["http://127.0.0.1:8787/", "http://127.0.0.1:8788/"];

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

function unique<T>(values: Array<T | null | undefined>): T[] {
  const seen = new Set<T>();
  const next: T[] = [];

  for (const value of values) {
    if (!value) {
      continue;
    }
    if (seen.has(value)) {
      continue;
    }
    seen.add(value);
    next.push(value);
  }

  return next;
}

function normalizeRustBaseUrl(value: string) {
  if (!value.trim()) {
    return null;
  }

  try {
    const candidate = new URL(value);
    return normalizeBaseUrl(candidate.toString());
  } catch {
    return null;
  }
}

function normalizeRustApiCandidate(value?: string) {
  if (!value) {
    return null;
  }

  const normalized = normalizeRustBaseUrl(value);
  return normalized ? normalizeRustApiBase(normalized) : null;
}

function shouldTryNextBackendCandidate(status: number) {
  return status === 404 || status === 405 || status === 500 || status >= 502;
}

export function rustBaseCandidates(preferredBaseUrl?: string) {
  const candidates = [
    preferredBaseUrl,
    process.env.TJARVIS_RUST_BASE_URL,
    inferRustBaseFromEnv(),
    ...FALLBACK_RUST_BASE_URLS,
  ];

  const normalizedCandidates = candidates
    .filter((value): value is string => typeof value === "string" && value.length > 0)
    .map(normalizeRustBaseUrl);
  return unique<string>([normalizeBaseUrl(DEFAULT_RUST_BASE_URL), ...normalizedCandidates]);
}

export function rustBaseUrl(preferredBaseUrl?: string) {
  return rustBaseCandidates(preferredBaseUrl)[0] ?? normalizeBaseUrl(DEFAULT_RUST_BASE_URL);
}

export function rustApiBaseCandidates(preferredApiBaseUrl?: string) {
  const candidates = [
    preferredApiBaseUrl,
    process.env.TJARVIS_API_BASE_URL,
    ...rustBaseCandidates(),
  ];
  return unique<string>(candidates.map(normalizeRustApiCandidate));
}

export function rustApiBaseUrl(preferredApiBaseUrl?: string) {
  return rustApiBaseCandidates(preferredApiBaseUrl)[0] ?? normalizeRustApiBase(rustBaseUrl());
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

export async function proxyRustRequestWithCandidates(
  request: Request,
  path: string,
  candidates: string[]
) {
  const incoming = new URL(request.url);
  const hasBody = request.method !== "GET" && request.method !== "HEAD";
  const requestHeaders = rustProxyHeaders(request);
  const requestBody = hasBody ? await request.text() : undefined;

  for (let index = 0; index < candidates.length; index += 1) {
    const candidate = candidates[index];
    const target = buildRustUrl(path, candidate);
    target.search = incoming.search;

    try {
      const response = await fetch(target, {
        method: request.method,
        headers: requestHeaders,
        body: requestBody,
        cache: "no-store",
        redirect: "manual",
        duplex: "half",
      } as RequestInit);

      if (!response.ok && shouldTryNextBackendCandidate(response.status) && index < candidates.length - 1) {
        continue;
      }

      const responseHeaders = new Headers(response.headers);
      responseHeaders.delete("content-encoding");
      responseHeaders.delete("content-length");
      return new Response(response.body, {
        status: response.status,
        statusText: response.statusText,
        headers: responseHeaders,
      });
    } catch {
      continue;
    }
  }

  return Response.json(
    {
      error: "TJARVIS Rust API request failed.",
      path,
      code: "ProxyError",
    },
    { status: 502 }
  );
}

export async function proxyRustRequest(request: Request, path: string, baseUrl = rustBaseUrl()) {
  return proxyRustRequestWithCandidates(request, path, rustBaseCandidates(baseUrl));
}
