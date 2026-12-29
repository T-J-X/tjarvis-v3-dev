"use client";

import { useMutation, useQueryClient } from "@tanstack/react-query";
import { adminWriteModeQuery, setAdminWriteMode } from "@/lib/admin-api";
import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";
import { ToastBridge } from "@/components/shared/toast-bridge";

export function PublishingModeControl({ overview, session }: { overview: AdminOverview; session: AdminSession }) {
  const { guildId } = overview;
  const queryClient = useQueryClient();
  const { status, mode, updatingMode } = useApiHealth();
  const publishing = usePublishingStatus();
  const { queryKey } = adminWriteModeQuery(guildId);
  const overviewKey = ["admin-overview", guildId];
  const staleLiveRequest = mode?.writeMode === "dry_run" && mode.requestedWriteMode === "live";
  const disabled = !session.authenticated || session.guild_id !== guildId || status !== "healthy" || !mode || updatingMode;
  const update = useMutation({
    mutationKey: queryKey,
    mutationFn: (next: AdminOverview["writeMode"]) => setAdminWriteMode(guildId, next, session.user_id),
    onSuccess: async (result, next) => {
      if (result.ok && result.payload) {
        // Use the effective mode returned by Rust, never the requested value.
        const { writeMode } = result.payload;
        await Promise.all([
          queryClient.cancelQueries({ queryKey }),
          queryClient.cancelQueries({ queryKey: overviewKey }),
        ]);
        queryClient.setQueryData(queryKey, result);
        queryClient.setQueryData<AdminOverview>(overviewKey, (current) => current && { ...current, writeMode });
      }
      // Even a lost response can follow a committed change. Re-read both views without replaying the write.
      await Promise.all([
        queryClient.invalidateQueries({ queryKey }),
        queryClient.invalidateQueries({ queryKey: overviewKey }),
      ]);
      if (!result.ok || !result.payload) {
        ToastBridge.error("Could not confirm the publishing change", { description: result.error });
      } else if (result.payload.writeMode !== next || (next === "live" && !result.payload.liveReady)) {
        ToastBridge.warning("The server did not enable the requested mode", { description: "Review the current server restrictions." });
      } else {
        ToastBridge.success(next === "live" ? "Live publishing enabled" : "Preview only enabled", {
          description: `Applies to all studios in ${overview.guildName}.`,
        });
      }
    },
  });

  return (
    <Card className="studio-publish-bar" size="sm">
      <CardHeader>
        <div>
          <CardTitle>Discord publishing</CardTitle>
          <CardDescription>Applies to every studio in <bdi>{overview.guildName}</bdi>.</CardDescription>
        </div>
      </CardHeader>
      <CardContent>
        <ToggleGroup
          className="studio-publish-toggle"
          type="single"
          variant="outline"
          size="sm"
          value={mode?.writeMode ?? ""}
          onValueChange={(value) => {
            if (disabled || value === mode?.writeMode) return;
            if (value === "dry_run" || (value === "live" && mode?.defaultWriteMode === "live")) {
              update.mutate(value);
            }
          }}
          disabled={disabled}
          aria-label="Discord publishing mode"
        >
          <ToggleGroupItem value="dry_run">Preview only</ToggleGroupItem>
          <ToggleGroupItem value="live" disabled={mode?.defaultWriteMode !== "live"}>Live Discord</ToggleGroupItem>
        </ToggleGroup>
        <p className="studio-publish-detail" role="status">{publishing.detail}</p>
        {staleLiveRequest ? (
          <Alert>
            <AlertTitle>A live request is still saved</AlertTitle>
            <AlertDescription>
              It may take effect if the global restriction is lifted.
              <Button type="button" size="sm" variant="outline" disabled={disabled} onClick={() => update.mutate("dry_run")}>
                Clear saved Live request
              </Button>
            </AlertDescription>
          </Alert>
        ) : null}
        {update.data && !update.data.ok ? (
          <Alert variant="destructive">
            <AlertTitle>Could not confirm the publishing change</AlertTitle>
            <AlertDescription>{update.data.error}</AlertDescription>
          </Alert>
        ) : null}
      </CardContent>
    </Card>
  );
}
