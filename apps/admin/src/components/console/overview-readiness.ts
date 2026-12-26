import type { AdminOverview, SignalState } from "@/lib/admin-types";
import type { MetricTileItem } from "@/components/dashboard/dashboard-kit";

type Check = { state: SignalState };

function passed(checks: Check[]) {
  return checks.filter((check) => check.state === "ok").length;
}

function tileState(state: SignalState | undefined) {
  if (state === "ok") return "ready";
  if (state === "blocked") return "blocked";
  return "watch";
}

function checkTile(label: string, checks: Check[]): MetricTileItem {
  const count = passed(checks);
  return {
    label,
    value: checks.length ? `${count}/${checks.length}` : "—",
    state: checks.some((check) => check.state === "blocked")
      ? "blocked" : checks.length && count === checks.length ? "ready" : "watch",
  };
}

export function launchProgress(overview: AdminOverview) {
  const gates = overview.launchGates;
  return gates.length ? Math.round(100 * passed(gates) / gates.length) : null;
}

function checkRoute(href: string) {
  const route = href.replace(/\/studio\/?$/, "");
  return route === "/admin/settings" ? "/admin/setup" : route;
}

// Navigation entries describe available screens. Only an actual report from
// this guild can describe the state of one of those screens.
export function routeCheck(overview: AdminOverview, href: string) {
  const route = checkRoute(href);
  const gate = overview.launchGates.find((item) => item.href === route);
  const workflow = overview.workflows.find((item) => item.href === route);
  const report = gate ?? workflow ?? (route === "/admin/backups" ? overview.backup : undefined);
  if (!report || !["ok", "warn", "blocked"].includes(report.state)) return undefined;
  return {
    state: report.state,
    label: { ok: "Passed", warn: "Review", blocked: "Blocked" }[report.state],
    detail: "metric" in report ? report.metric : report.detail,
  };
}

export function flowChecks(overview: AdminOverview, hrefs: string[]) {
  const routes = new Set(hrefs.map(checkRoute));
  const checks = Array.from(routes, (href) => routeCheck(overview, href)).filter((item) => item !== undefined);
  return {
    total: checks.length,
    passed: passed(checks),
    blocked: checks.filter((item) => item.state === "blocked").length,
    review: checks.filter((item) => item.state === "warn").length,
  };
}

export function overviewMetrics(overview: AdminOverview): MetricTileItem[] {
  // Rust supplies scored checks, not counts of traffic or posts.
  const doctor = overview.moduleSignals.find((signal) => signal.name === "Doctor");
  const identities = overview.safetySignals.find((signal) => signal.label === "Posting identities");
  const status = { ok: "Clear", warn: "Warning", blocked: "Blocked" };
  return [
    checkTile("Module checks", overview.moduleSignals),
    checkTile("Workflows", overview.workflows),
    checkTile("Launch checks", overview.launchGates),
    checkTile("Safety checks", overview.safetySignals),
    { label: "Doctor", value: doctor ? status[doctor.state] ?? "—" : "—", state: tileState(doctor?.state) },
    { label: "Posting identities", value: identities?.value || "—", state: tileState(identities?.state) },
  ];
}
