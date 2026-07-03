import type { AdminOverview } from "@/lib/admin-types";
import { mockAdminOverview } from "@/lib/mock-admin-data";

export async function getAdminOverview(guildId = mockAdminOverview.guildId) {
  const response = await fetch(`/api/tjarvis/admin/overview?guild_id=${guildId}`, {
    cache: "no-store",
  });

  if (!response.ok) {
    throw new Error(`TJARVIS API returned ${response.status}`);
  }

  return (await response.json()) as AdminOverview;
}
