import { fetchAdminApi, type DiscordChannelRecord, type DiscordRoleRecord } from "@/lib/admin-api";
import type { ReadinessState } from "@/components/shared/status";

// Defaults are for untouched drafts only. A vanished selection must not redirect a write.
export function selectedChannel(value: string, options: Pick<DiscordChannelRecord, "channel_id">[], fallback = "") {
  if (!value) return fallback;
  return options.some((row) => row.channel_id === value) ? value : "";
}

export function selectedRole(value: string, options: Pick<DiscordRoleRecord, "role_id">[], fallback = "") {
  if (!value) return fallback;
  return options.some((row) => row.role_id === value) ? value : "";
}

export function ticketStaffRole(value: string, saved: string | null | undefined, options: Pick<DiscordRoleRecord, "role_id">[]) {
  // Category PATCH replaces the whole config. Only an explicit empty selection clears the staff role.
  const unavailable = !!value && !selectedRole(value, options);
  return { id: value || null, unavailable, invalid: unavailable && value !== saved };
}

type Receipt = {
  status: string;
  dry_run: boolean;
  error?: string | null;
};

type Delivery = Receipt & {
  id: string;
  guild_id: string;
  module_key: string;
  channel_id: string | null;
};

export function receiptState(receipt?: Receipt): ReadinessState {
  if (!receipt) return "watch";
  if (receipt.error || receipt.status === "failed" || receipt.status === "blocked") return "blocked";
  if (receipt.dry_run === true || receipt.status === "dry_run") return "test-mode";
  if (receipt.dry_run === false && ["sent", "assigned", "removed"].includes(receipt.status)) return "ready";
  return "watch";
}

export function moduleReceiptsQuery(guildId: string, moduleKey: "commands" | "roles" | "tickets" | "onboarding") {
  const path = `webhook-deliveries?guild_id=${encodeURIComponent(guildId)}&module_key=${moduleKey}&limit=10`;
  return {
    queryKey: [`${moduleKey}-workbench`, path],
    staleTime: 20_000,
    retry: false,
    queryFn: async () => {
      const result = await fetchAdminApi<{ deliveries: Delivery[] }>(path, undefined, (payload) =>
        Array.isArray(payload.deliveries) && payload.deliveries.every((row) =>
          typeof row?.id === "string" && !!row.id && typeof row.status === "string" && !!row.status
          && typeof row.dry_run === "boolean" && typeof row.guild_id === "string" && typeof row.module_key === "string"
          && (row.channel_id == null || typeof row.channel_id === "string")
        )
      );
      if (!result.ok || !result.payload) {
        const state = result.status === 401 || result.status === 403 ? "needs-proof" : "blocked";
        return { state, error: result.error, count: null, latest: undefined } as const;
      }

      // A mixed response from an older server is not evidence for this guild and module.
      const rows = result.payload.deliveries.filter((row) => row.guild_id === guildId && row.module_key === moduleKey);
      return { state: receiptState(rows[0]), error: undefined, count: rows.length, latest: rows[0] } as const;
    },
  };
}
