export type SignalState = "ok" | "warn" | "blocked";

export type LaunchGate = {
  id: string;
  label: string;
  detail: string;
  state: SignalState;
  href: string;
};

export type WorkflowRoute = {
  id: string;
  label: string;
  description: string;
  href: string;
  code: string;
  state: SignalState;
  metric: string;
};

export type ActivityEvent = {
  id: string;
  time: string;
  route: string;
  actor: string;
  summary: string;
  state: SignalState;
};

export type SafetySignal = {
  label: string;
  value: string;
  detail: string;
  state: SignalState;
};

export type ModuleSignal = {
  name: string;
  value: number;
  state: SignalState;
};

export type AdminOverview = {
  guildId: string;
  guildName: string;
  writeMode: "dry_run" | "live";
  apiMode: "mock" | "rust";
  nextAction: {
    label: string;
    reason: string;
    href: string;
    state: SignalState;
    routeCode: string;
  };
  safetySignals: SafetySignal[];
  launchGates: LaunchGate[];
  workflows: WorkflowRoute[];
  moduleSignals: ModuleSignal[];
  activity: ActivityEvent[];
  backup: {
    label: string;
    detail: string;
    state: SignalState;
  };
};
