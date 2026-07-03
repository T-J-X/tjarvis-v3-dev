import type { AdminOverview } from "@/lib/admin-types";
import { mockAdminOverview } from "@/lib/mock-admin-data";

type RawAdminOverview = Partial<AdminOverview> & {
  guild_id?: string;
  guild_name?: string;
  write_mode?: AdminOverview["writeMode"];
  api_mode?: AdminOverview["apiMode"];
  next_action?: AdminOverview["nextAction"];
  safety_signals?: AdminOverview["safetySignals"];
  launch_gates?: AdminOverview["launchGates"];
  module_signals?: AdminOverview["moduleSignals"];
};

export async function getAdminOverview(guildId = mockAdminOverview.guildId) {
  const response = await fetch(`/api/tjarvis/admin/overview?guild_id=${guildId}`, {
    cache: "no-store",
  });

  if (!response.ok) {
    throw new Error(`TJARVIS API returned ${response.status}`);
  }

  return normalizeAdminOverview((await response.json()) as RawAdminOverview);
}

function normalizeAdminOverview(payload: RawAdminOverview): AdminOverview {
  return {
    guildId: payload.guildId ?? payload.guild_id ?? mockAdminOverview.guildId,
    guildName: payload.guildName ?? payload.guild_name ?? mockAdminOverview.guildName,
    writeMode: payload.writeMode ?? payload.write_mode ?? mockAdminOverview.writeMode,
    apiMode: payload.apiMode ?? payload.api_mode ?? mockAdminOverview.apiMode,
    nextAction: payload.nextAction ?? payload.next_action ?? mockAdminOverview.nextAction,
    safetySignals: payload.safetySignals ?? payload.safety_signals ?? mockAdminOverview.safetySignals,
    launchGates: payload.launchGates ?? payload.launch_gates ?? mockAdminOverview.launchGates,
    workflows: payload.workflows ?? mockAdminOverview.workflows,
    moduleSignals: payload.moduleSignals ?? payload.module_signals ?? mockAdminOverview.moduleSignals,
    activity: payload.activity ?? mockAdminOverview.activity,
    backup: payload.backup ?? mockAdminOverview.backup,
  };
}
