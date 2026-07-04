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

export function StatusIcon({ state }: { state: ReadinessState }) {
  if (state === "blocked") {
    return <XCircleIcon className={cn("status-icon", statusClass(state))} />;
  }
  if (state === "watch" || state === "needs-proof" || state === "test-mode") {
    return <AlertTriangleIcon className={cn("status-icon", statusClass(state))} />;
  }
  return <CheckCircle2Icon className={cn("status-icon", statusClass(state))} />;
}

export function statusLabel(state: ReadinessState) {
  switch (state) {
    case "active":
      return "Active";
    case "ready":
      return "Ready";
    case "test-mode":
      return "Test mode";
    case "watch":
      return "Watch";
    case "planning":
      return "Planning";
    case "needs-proof":
      return "Needs proof";
    case "blocked":
      return "Blocked";
  }
}

export function recordStatusLabel(status: string | null | undefined) {
  if (!status) {
    return "Recorded";
  }
  const normalized = status.toLowerCase().replaceAll("-", "_");
  if (normalized === "dry_run") {
    return "Test mode";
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
  return `state-${state}`;
}

export function statusScore(state: ReadinessState) {
  return {
    active: 100,
    ready: 100,
    "test-mode": 72,
    watch: 62,
    planning: 25,
    "needs-proof": 48,
    blocked: 10,
  }[state];
}

export function toReadiness(state: SignalState): ReadinessState {
  if (state === "ok") return "ready";
  if (state === "warn") return "watch";
  return "blocked";
}
