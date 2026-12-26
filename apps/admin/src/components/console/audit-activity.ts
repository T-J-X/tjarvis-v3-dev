import { fetchAdminApi } from "@/lib/admin-api";

export const activityLimit = 100;

type AuditEntry = {
  id: number;
  module_key: string | null;
  action: string;
  created_at: string;
};

type AuditResponse = { logs: (AuditEntry & { guild_id: string })[] };

function validKey(value: unknown) {
  return typeof value === "string" && /^[a-z0-9][a-z0-9_.-]*$/i.test(value);
}

function validActivity({ logs }: AuditResponse, guildId: string) {
  return Array.isArray(logs) && logs.length <= activityLimit
    && logs.every((row) => row?.guild_id === guildId && Number.isSafeInteger(row.id)
      && validKey(row.action) && (row.module_key === null || validKey(row.module_key))
      && typeof row.created_at === "string" && Number.isFinite(Date.parse(row.created_at)))
    && new Set(logs.map((row) => row.id)).size === logs.length;
}

export function auditActivityQuery(guildId: string) {
  return {
    queryKey: ["admin-audit-activity", guildId, activityLimit],
    retry: false,
    networkMode: "always" as const,
    queryFn: async ({ signal }: { signal: AbortSignal }): Promise<AuditEntry[]> => {
      if (!guildId.trim()) throw new Error("Select a server to view audit activity.");
      const path = `logs?guild_id=${encodeURIComponent(guildId)}&limit=${activityLimit}&summary=true`;
      const result = await fetchAdminApi<AuditResponse>(path, { signal }, (payload) => validActivity(payload, guildId));
      if (!result.ok || !result.payload) {
        throw new Error(result.status === 401 || result.status === 403
          ? "You need access to this server to view audit activity."
          : "Could not load audit activity for this server.");
      }
      // Older servers can return the full record. Cache only the fields used by these pages.
      return result.payload.logs.map(({ id, module_key, action, created_at }) => ({
        id, module_key, action, created_at: new Date(created_at).toISOString(),
      }));
    },
  };
}

export function filterActivity(entries: AuditEntry[], search: string) {
  const terms = search.trim().toLowerCase().split(/[\s._-]+/).filter(Boolean);
  return entries.filter(({ action, module_key }) => {
    const text = `${action} ${module_key ?? "Unassigned"}`.toLowerCase();
    return terms.every((term) => text.includes(term));
  });
}

export function summarizeActivity(entries: AuditEntry[]) {
  const actions = new Set<string>();
  const byModule = new Map<string | null, number>();
  for (const { action, module_key } of entries) {
    actions.add(action);
    byModule.set(module_key, (byModule.get(module_key) ?? 0) + 1);
  }
  return {
    total: entries.length,
    actions: actions.size,
    modules: byModule.size - Number(byModule.has(null)),
    breakdown: [...byModule].sort((a, b) => b[1] - a[1]),
  };
}
