import { SessionUnavailable } from "@/app/admin/session-unavailable";
import { ControlMapShell } from "@/components/control-map-shell";
import {
  adminRouteReturnTo,
  requireServerAdminSession,
  type AdminSearchParams,
} from "@/lib/admin-session-server";

type AdminRoutePageProps = {
  params: Promise<{
    route?: string[];
  }>;
  searchParams?: Promise<AdminSearchParams>;
};

export const dynamic = "force-dynamic";

export default async function AdminRoutePage({ params, searchParams }: AdminRoutePageProps) {
  const { route = [] } = await params;
  const query = (await searchParams) ?? {};
  const session = await requireServerAdminSession(adminRouteReturnTo(route, query));

  if (!session) return <SessionUnavailable />;
  return <ControlMapShell route={route.join("/")} initialSession={session} />;
}
