import { mockAdminOverview } from "@/lib/mock-admin-data";
import {
  rustApiBaseCandidates,
  proxyRustRequestWithCandidates,
} from "@/lib/rust-proxy";

type RouteContext = {
  params: Promise<{
    path?: string[];
  }>;
};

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
  const response = await proxyRustRequestWithCandidates(
    request,
    path,
    rustApiBaseCandidates()
  );

  const responseHeaders = new Headers(response.headers);
  responseHeaders.delete("content-encoding");
  responseHeaders.delete("content-length");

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

  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers: responseHeaders,
  });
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
