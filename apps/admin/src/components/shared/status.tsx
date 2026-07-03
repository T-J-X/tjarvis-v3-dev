import { AlertTriangleIcon, CheckCircle2Icon, XCircleIcon } from "lucide-react";
import type * as React from "react";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";
import type { SignalState } from "@/lib/admin-types";

export type ReadinessState =
  | "active"
  | "ready"
  | "dry-run"
  | "watch"
  | "planning"
  | "needs-proof"
  | "blocked";

export function StatusPill({
  state,
  children,
}: {
  state: ReadinessState;
  children: React.ReactNode;
}) {
  return <Badge variant="outline" className={cn("status-pill", statusClass(state))}>{children}</Badge>;
}

export function StatusIcon({ state }: { state: ReadinessState }) {
  if (state === "blocked") {
    return <XCircleIcon className={cn("status-icon", statusClass(state))} />;
  }
  if (state === "watch" || state === "needs-proof" || state === "dry-run") {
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
    case "dry-run":
      return "Dry-run";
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

export function statusClass(state: ReadinessState) {
  return `state-${state}`;
}

export function statusScore(state: ReadinessState) {
  return {
    active: 100,
    ready: 100,
    "dry-run": 72,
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
