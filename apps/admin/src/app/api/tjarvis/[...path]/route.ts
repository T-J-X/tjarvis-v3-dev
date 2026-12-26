import { proxyRustRequest } from "@/lib/rust-proxy";

type RouteContext = {
  params: Promise<{ path: string[] }>;
};

async function proxy(request: Request, context: RouteContext) {
  const { path } = await context.params;
  if (
    !path.length ||
    path[0] === "tjarvis" ||
    path.some((part) => !part || part === "." || part === ".." || /[/\\]/.test(part))
  ) {
    return Response.json({ error: "Invalid API path." }, { status: 400 });
  }

  return proxyRustRequest(request, path.map(encodeURIComponent).join("/"), true);
}

export { proxy as GET, proxy as POST, proxy as PATCH, proxy as DELETE };
