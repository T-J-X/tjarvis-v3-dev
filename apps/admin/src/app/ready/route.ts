import { proxyRustRequest } from "@/lib/rust-proxy";

export const dynamic = "force-dynamic";

export async function GET(request: Request) {
  return proxyRustRequest(request, "ready");
}

export async function HEAD(request: Request) {
  return proxyRustRequest(request, "ready");
}

