import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import type { ReadinessState } from "@/components/shared/status";

// The displayed mode limits a click. Only the server can authorize delivery.
export function postingIntent(
  overview: Pick<AdminOverview, "guildId" | "writeMode">,
  session: Pick<AdminSession, "authenticated" | "guild_id">,
  publishing: ReadinessState,
  modeGuildId: string | undefined,
) {
  const canWrite = session.authenticated && !!overview.guildId && session.guild_id === overview.guildId;
  const live = canWrite && modeGuildId === overview.guildId && overview.writeMode === "live" && publishing === "live";
  return { canWrite, live };
}

// The server may downgrade a live request when its gates change during a click.
export function validPostingMode(requestedTest: boolean, receipt: { dry_run?: boolean }) {
  return receipt.dry_run === true || (!requestedTest && receipt.dry_run === false);
}

export function validPostingStatus(
  requestedTest: boolean,
  receipt: { dry_run?: boolean; status?: string },
  liveStatus: "active" | "sent",
) {
  return validPostingMode(requestedTest, receipt) && receipt.status === (receipt.dry_run ? "dry_run" : liveStatus);
}

export function hasId(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}
