import { proxyRustRequest } from "@/lib/rust-proxy";

export async function GET(request: Request) {
  return proxyRustRequest(request, "admin/auth/discord/callback");
}
