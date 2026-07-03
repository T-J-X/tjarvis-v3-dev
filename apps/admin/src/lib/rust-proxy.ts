const DEFAULT_RUST_BASE_URL = "http://100.72.197.69:8787/";

export function rustBaseUrl() {
  const configured = process.env.TJARVIS_RUST_BASE_URL ?? DEFAULT_RUST_BASE_URL;
  return configured.endsWith("/") ? configured : `${configured}/`;
}

export function rustApiBaseUrl() {
  const configured = process.env.TJARVIS_API_BASE_URL;
  if (configured) {
    return configured.endsWith("/") ? configured : `${configured}/`;
  }

  return new URL("api/", rustBaseUrl()).toString();
}

export function buildRustUrl(path: string, baseUrl = rustBaseUrl()) {
  const cleanPath = path.replace(/^\/+/, "");
  return new URL(cleanPath, baseUrl);
}

export async function proxyRustRequest(request: Request, path: string, baseUrl = rustBaseUrl()) {
  const incoming = new URL(request.url);
  const target = buildRustUrl(path, baseUrl);
  target.search = incoming.search;

  const headers = new Headers(request.headers);
  headers.delete("host");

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
