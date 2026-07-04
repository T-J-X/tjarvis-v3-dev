"use client";

import React, { createContext, useContext } from "react";
import { useQuery } from "@tanstack/react-query";
import { getAdminOverview } from "@/lib/admin-api";
import { mockAdminOverview } from "@/lib/mock-admin-data";

export type ApiHealthState = {
  status: "healthy" | "degraded" | "offline" | "unknown";
  source: "rust-api" | "cache" | "unknown";
  lastCheckedAt: string | null;
  lastSuccessfulAt: string | null;
  message?: string;
};

const ApiHealthContext = createContext<ApiHealthState>({
  status: "unknown",
  source: "unknown",
  lastCheckedAt: null,
  lastSuccessfulAt: null,
});

export function ApiHealthProvider({ children }: { children: React.ReactNode }) {
  const { data, isError, dataUpdatedAt, isFetching } = useQuery({
    queryKey: ["admin-overview", mockAdminOverview.guildId],
    queryFn: () => getAdminOverview(mockAdminOverview.guildId),
    refetchInterval: 30000,
    staleTime: 10000,
  });

  const health = React.useMemo<ApiHealthState>(() => {
    const now = new Date().toISOString();
    
    if (isFetching && !data) {
      return { status: "unknown", source: "unknown", lastCheckedAt: now, lastSuccessfulAt: null, message: "Checking API..." };
    }
    
    if (isError) {
      return {
        status: data ? "degraded" : "offline",
        source: data ? "cache" : "unknown",
        message: data ? "Rust API degraded. Showing last known data." : "Rust API offline. Actions disabled.",
        lastCheckedAt: now,
        lastSuccessfulAt: dataUpdatedAt ? new Date(dataUpdatedAt).toISOString() : null,
      };
    }
    
    if (data) {
      return {
        status: "healthy",
        source: "rust-api",
        lastCheckedAt: now,
        lastSuccessfulAt: new Date(dataUpdatedAt).toISOString(),
        message: "Rust API healthy",
      };
    }
    
    return { status: "unknown", source: "unknown", lastCheckedAt: now, lastSuccessfulAt: null };
  }, [data, isError, dataUpdatedAt, isFetching]);

  return <ApiHealthContext.Provider value={health}>{children}</ApiHealthContext.Provider>;
}

export function useApiHealth() {
  return useContext(ApiHealthContext);
}
