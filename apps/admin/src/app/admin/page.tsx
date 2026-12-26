import { SessionUnavailable } from "@/app/admin/session-unavailable";
import { ControlMapShell } from "@/components/control-map-shell";
import {
  adminRouteReturnTo,
  requireServerAdminSession,
  type AdminSearchParams,
} from "@/lib/admin-session-server";

type AdminPageProps = {
  searchParams?: Promise<AdminSearchParams>;
};

export const dynamic = "force-dynamic";

export default async function AdminPage({ searchParams }: AdminPageProps) {
  const params = (await searchParams) ?? {};
  const session = await requireServerAdminSession(adminRouteReturnTo([], params));

  if (!session) return <SessionUnavailable />;
  return <ControlMapShell initialSession={session} />;
}
