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
    return { label: "Updating…", state: "watch", detail: "Waiting for Rust to confirm the publishing mode." } as const;
  }
  if (status !== "healthy" || !mode) {
    return { label: "Unconfirmed", state: "blocked", detail: "The current publishing mode could not be verified." } as const;
  }
  if (mode.writeMode === "live") {
    return mode.liveReady
      ? { label: "Live Discord", state: "live", detail: "Live publishing is enabled. Module permissions and delivery checks still apply." } as const
      : { label: "Live blocked", state: "blocked", detail: "Live mode is selected, but Rust reports that it is not ready." } as const;
  }
  return {
    label: "Test mode",
    state: "test-mode",
    detail: mode.defaultWriteMode === "dry_run"
      ? "The server is restricted to test mode. Live Discord publishing is disabled."
      : "Discord publishing is in test mode for this server.",
  } as const;
}
