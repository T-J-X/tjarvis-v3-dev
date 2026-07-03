import { mockAdminOverview } from "@/lib/mock-admin-data";
import { rustApiBaseUrl, rustProxyHeaders } from "@/lib/rust-proxy";

type RouteContext = {
  params: Promise<{
    path?: string[];
  }>;
};

async function getTargetUrl(request: Request, context: RouteContext) {
  const params = await context.params;
  const path = params.path?.join("/") ?? "";
  const incoming = new URL(request.url);
  const target = new URL(path, rustApiBaseUrl());
  target.search = incoming.search;
  return target;
}

function previewOverviewResponse(init?: ResponseInit) {
  const headers = new Headers(init?.headers);
  headers.set("x-tjarvis-data-source", "preview");

  return Response.json(
    {
      ...mockAdminOverview,
      apiMode: "mock",
    },
    {
      ...init,
      headers,
    }
  );
}

async function proxy(request: Request, context: RouteContext) {
  const params = await context.params;
  const path = params.path?.join("/") ?? "";
  const target = await getTargetUrl(request, context);

  const headers = rustProxyHeaders(request);

  try {
    const response = await fetch(target, {
      method: request.method,
      headers,
      body: request.method === "GET" || request.method === "HEAD" ? undefined : request.body,
      cache: "no-store",
      duplex: "half",
    } as RequestInit);

    if (
      request.method === "GET" &&
      path === "admin/overview" &&
      !response.ok &&
      response.status !== 401 &&
      response.status !== 403
    ) {
      return previewOverviewResponse({
        headers: {
          "x-tjarvis-proxy-status": String(response.status),
        },
      });
    }

    const responseHeaders = new Headers(response.headers);
    responseHeaders.delete("content-encoding");
    responseHeaders.delete("content-length");

    return new Response(response.body, {
      status: response.status,
      statusText: response.statusText,
      headers: responseHeaders,
    });
  } catch (error) {
    return Response.json(
      {
        error: "TJARVIS Rust API request failed.",
        path,
        code: error instanceof Error ? error.name : "ProxyError",
      },
      { status: 502 }
    );
  }
}

export async function GET(request: Request, context: RouteContext) {
  return proxy(request, context);
}

export async function POST(request: Request, context: RouteContext) {
  return proxy(request, context);
}

export async function PATCH(request: Request, context: RouteContext) {
  return proxy(request, context);
}

export async function DELETE(request: Request, context: RouteContext) {
  return proxy(request, context);
}
