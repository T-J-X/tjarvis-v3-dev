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

export function launchSummary(overview: AdminOverview, cached: boolean) {
  const gates = overview.launchGates;
  const count = passed(gates);
  const remaining = gates.length - count;
  if (cached) {
    return { title: "Showing saved checks", summary: "Reconnect to confirm the current server state." };
  }
  if (!gates.length) {
    return { title: "Launch checks unavailable", summary: "This server has not reported any launch checks yet." };
  }
  if (!remaining) {
    return { title: "Launch checks passed", summary: "Check server permissions before publishing." };
  }
  return {
    title: remaining === 1 ? "1 check needs attention" : `${remaining} checks need attention`,
    summary: `${count} of ${gates.length} launch checks passed. Review the rest before publishing.`,
  };
}

// Only translate known stock messages. A new diagnostic from the server
// must reach the operator intact, including any counts and instructions.
const operatorNotes = new Map([
  ["Doctor must be clean or understood before live proof.", "Review Doctor’s findings before posting."],
  ["Controlled live Discord proof remains the next product gate.", "Check the logs for a live Discord post."],
  ["Discord RBAC or owner bypass is configured.", "Owner access or Discord roles are configured."],
  ["Select owner/admin roles before production use.", "Choose the roles that can manage this server."],
  ["Discord writes stay gated until a deliberate live smoke.", "Live posting is off."],
  ["Live writes are armed globally; module gates and Doctor checks still apply.", "Live mode is on. Module and permission checks still apply."],
  ["Doctor is the gate before live writes and broad executor proof.", "Review Doctor’s permission report."],
  ["Module output should route through active, checked webhooks.", "Review the bot’s posting webhooks."],
  ["1 scheduled items", "1 scheduled item"],
  ["1 rules", "1 rule"],
]);

export function overviewNote(detail: string) {
  return operatorNotes.get(detail) ?? detail;
}

const safetyRoutes = new Map([
  ["Posting mode", "/admin/publishing"],
  ["Permission check", "/admin/doctor"],
  ["Posting identities", "/admin/webhooks/studio"],
  ["Channel cache", "/admin/channels"],
]);

export function safetyHref(label: string) {
  return safetyRoutes.get(label);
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
  const detail = "metric" in report ? report.metric : report.detail;
  return {
    state: report.state,
    label: { ok: "Passed", warn: "Review", blocked: "Blocked" }[report.state],
    detail: route === "/admin/tickets" && detail === "API route ready" ? "Ticket service available" : detail,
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
