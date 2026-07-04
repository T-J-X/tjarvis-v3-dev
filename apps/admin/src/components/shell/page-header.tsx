import { useQuery } from "@tanstack/react-query";

import type { AdminOverview } from "@/lib/admin-types";
import { StatusPill, type ReadinessState } from "@/components/shared/status";
import { OwnerMenu } from "@/components/shell/owner-menu";
import styles from "./page-header.module.css";

import { useApiHealth } from "@/components/shared/api-health-provider";

type AdminWriteModeResponse = {
  guildId: string;
  writeMode: "dry_run" | "live";
  defaultWriteMode: "dry_run" | "live";
  liveReady: boolean;
};

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

export function PageHeader({
  overview,
  title,
  description,
  isFetching,
}: {
  overview: AdminOverview;
  title: string;
  description: string;
  isFetching: boolean;
}) {
  const health = useApiHealth();
  const apiUnavailable = health.status === "offline" || health.status === "unknown";

  const writeModeQuery = useQuery({
    queryKey: ["admin-write-mode", overview.guildId],
    queryFn: () => fetchHeaderAdminApi<AdminWriteModeResponse>(`admin/write-mode?guild_id=${encodeURIComponent(overview.guildId)}`),
    staleTime: 20_000,
    retry: false,
  });
  const writeModeResult = writeModeQuery.data;
  const mode = writeModeResult?.ok ? writeModeResult.payload?.writeMode ?? overview.writeMode : overview.writeMode;
  const liveReady = writeModeResult?.ok ? Boolean(writeModeResult.payload?.liveReady) : !apiUnavailable && overview.apiMode === "rust";
  const writeModeEndpointUnavailable = Boolean(writeModeResult && !writeModeResult.ok);
  const waitingOnWriteModeEndpoint = !writeModeResult && writeModeQuery.isFetching;
  const publishing = publishingStatus(
    mode,
    liveReady,
    writeModeEndpointUnavailable ||
      (mode === "live" && !liveReady) ||
      (apiUnavailable && !waitingOnWriteModeEndpoint && !writeModeResult)
  );

  return (
    <header className={styles.header}>
      <div className={styles.titleBlock}>
        <p className="context-label">{overview.guildName}</p>
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      <div className={styles.actions}>
        <StatusPill state={apiUnavailable ? "failed" : "rust-data"} title={health.message ?? (apiUnavailable ? "API Unreachable" : "API Connected")}>
          {apiUnavailable ? "Offline" : "Connected"}
        </StatusPill>
        <StatusPill state={mode === "live" ? "live" : "test"} title={publishing.detail}>
          {mode === "live" ? "Live Mode" : "Test Mode"}
        </StatusPill>
        <OwnerMenu />
        {isFetching ? <span className={styles.syncState}>Refreshing</span> : null}
      </div>
    </header>
  );
}

function publishingStatus(
  mode: AdminOverview["writeMode"],
  liveReady: boolean,
  unavailable: boolean
): { label: string; state: ReadinessState; detail: string } {
  if (unavailable) {
    return {
      label: "Live Discord",
      state: "blocked",
      detail: "Live Discord cannot be confirmed because the Rust bot API is not responding. The server may be down, restarting, or unreachable through the proxy.",
    };
  }

  if (mode === "live") {
    return {
      label: "Live Discord",
      state: "ready",
      detail: "Live Discord is armed and the Rust bot API is responding.",
    };
  }

  return {
    label: "Test mode",
    state: "test-mode",
    detail: "Discord publishing is protected; Studio actions are saved or previewed without live Discord output.",
  };
}

async function fetchHeaderAdminApi<T>(path: string): Promise<ApiResult<T>> {
  const response = await fetch(`/api/tjarvis/${path}`, {
    cache: "no-store",
  });
  const text = await response.text();
  let payload: T | null = null;

  if (text) {
    try {
      payload = JSON.parse(text) as T;
    } catch {
      payload = null;
    }
  }

  return {
    ok: response.ok,
    status: response.status,
    payload,
    error:
      payload && typeof payload === "object" && "error" in payload
        ? String((payload as { error?: unknown }).error)
        : undefined,
  };
}
