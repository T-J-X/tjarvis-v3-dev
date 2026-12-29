"use client";

import { createContext, useContext } from "react";
import type { AdminWriteMode } from "@/lib/admin-api";

// The authenticated shell owns both queries. Public routes must not poll a preview guild.
export type ApiHealthState = {
  status: "healthy" | "degraded";
  mode: AdminWriteMode | null;
  updatingMode: boolean;
};

const ApiHealthContext = createContext<ApiHealthState>({
  status: "degraded",
  mode: null,
  updatingMode: false,
});

export const ApiHealthProvider = ApiHealthContext.Provider;

export function useApiHealth() {
  return useContext(ApiHealthContext);
}

export function usePublishingStatus() {
  const { status, mode, updatingMode } = useApiHealth();
  if (updatingMode) {
    return { label: "Updating…", state: "watch", detail: "Waiting for the server to confirm the publishing mode." } as const;
  }
  if (status !== "healthy" || !mode) {
    return { label: "Unconfirmed", state: "blocked", detail: "The current publishing mode could not be verified." } as const;
  }
  if (mode.writeMode === "live") {
    return mode.liveReady
      ? { label: "Live Discord", state: "live", detail: "Live publishing is enabled. Module permissions and delivery checks still apply." } as const
      : { label: "Live blocked", state: "blocked", detail: "Live mode is selected, but the server is not ready to publish." } as const;
  }
  return {
    label: "Test",
    state: "test-mode",
    detail: mode.defaultWriteMode === "dry_run"
      ? "Live posting is disabled for this server."
      : "Previews are enabled. Nothing is sent to Discord.",
  } as const;
}
