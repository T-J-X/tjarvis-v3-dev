import { AlertTriangleIcon, CheckCircle2Icon, XCircleIcon, InfoIcon, ActivityIcon } from "lucide-react";
import type * as React from "react";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";
import type { SignalState } from "@/lib/admin-types";

export type ReadinessState =
  | "live"
  | "ready"
  | "connected"
  | "test"
  | "needs-proof"
  | "warning"
  | "failed"
  | "paused"
  | "planning"
  | "session"
  | "rust-data"
  // Legacy aliases
  | "active"
  | "test-mode"
  | "watch"
  | "blocked";

export function loadedCount(count: number, singular: string, plural = `${singular}s`) {
  return `${count} ${count === 1 ? singular : plural} loaded.`;
}

export function StatusBadge({
  state,
  children,
  className,
  ...props
}: {
  state: ReadinessState;
  children: React.ReactNode;
} & React.ComponentPropsWithoutRef<"span">) {
  return (
    <Badge
      variant="outline"
      className={cn("status-badge", statusClass(state), className)}
      {...props}
    >
      {children}
    </Badge>
  );
}

// Legacy alias for gradual refactor
export const StatusPill = StatusBadge;

export function StatusIcon({ state }: { state: ReadinessState }) {
  if (state === "failed" || state === "blocked") {
    return <XCircleIcon className={cn("status-icon", statusClass(state))} />;
  }
  if (state === "needs-proof" || state === "warning" || state === "session" || state === "watch") {
    return <AlertTriangleIcon className={cn("status-icon", statusClass(state))} />;
  }
  if (state === "test" || state === "test-mode" || state === "paused" || state === "planning") {
    return <InfoIcon className={cn("status-icon", statusClass(state))} />;
  }
  if (state === "live" || state === "connected" || state === "rust-data") {
    return <ActivityIcon className={cn("status-icon", statusClass(state))} />;
  }
  return <CheckCircle2Icon className={cn("status-icon", statusClass(state))} />;
}

export function statusLabel(state: ReadinessState) {
  switch (state) {
    case "live":
    case "active":
      return "Live";
    case "ready":
      return "Ready";
    case "connected":
      return "Connected";
    case "test":
    case "test-mode":
      return "Preview";
    case "needs-proof":
      return "Needs proof";
    case "warning":
    case "watch":
      return "Warning";
    case "failed":
    case "blocked":
      return "Failed";
    case "paused":
      return "Paused";
    case "planning":
      return "Planning";
    case "session":
      return "Session req.";
    case "rust-data":
      return "Loaded";
  }
}

export function recordStatusLabel(status: string | null | undefined) {
  if (!status) {
    return "Recorded";
  }
  const normalized = status.toLowerCase().replaceAll("-", "_");
  if (normalized === "dry_run") {
    return "Dry run";
  }
  if (normalized === "dry_run_queued") {
    return "Test queued";
  }
  return normalized
    .split("_")
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

export function statusClass(state: ReadinessState) {
  // We map the states to specific CSS classes that will be defined in globals.css
  switch (state) {
    case "live":
    case "connected":
    case "rust-data":
    case "ready":
    case "active":
      return "state-teal";
    case "test":
    case "test-mode":
      return "state-blue";
    case "needs-proof":
    case "warning":
    case "watch":
    case "planning":
      return "state-amber";
    case "session":
    case "failed":
    case "blocked":
      return "state-red";
    case "paused":
      return "state-muted";
    default:
      return "state-muted";
  }
}

export function toReadiness(state: SignalState): ReadinessState {
  if (state === "ok") return "ready";
  if (state === "warn") return "warning";
  if (state === "blocked") return "failed";
  return "planning";
}
