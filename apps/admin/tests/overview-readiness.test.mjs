import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

const source = new URL("../src/components/console/overview-readiness.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const { launchProgress, launchSummary, overviewMetrics, overviewNote, flowChecks, routeCheck, safetyHref } = await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

test("flows count reported routes once and never score an absent or malformed check", () => {
  const overview = {
    launchGates: [{ href: "/admin/setup", state: "ok", detail: "Configured" }],
    workflows: [
      { href: "/admin/events", state: "blocked", metric: "No events" },
      { href: "/admin/polls", state: "unknown" },
    ],
    backup: { state: "warn", detail: "Check backups" },
  };
  assert.deepEqual(flowChecks(overview, [
    "/admin/settings", "/admin/setup", "/admin/events/studio", "/admin/events",
    "/admin/backups", "/admin/polls", "/admin/absent",
  ]), { total: 3, passed: 1, blocked: 1, review: 1 });
  assert.equal(routeCheck(overview, "/admin/events/studio").detail, "No events");
  assert.equal(routeCheck(overview, "/admin/unknown"), undefined);
  assert.deepEqual(flowChecks(overview, ["/admin/unknown"]), { total: 0, passed: 0, blocked: 0, review: 0 });
});

test("overview uses Rust check states and keeps safety warnings separate from Doctor", () => {
  const overview = {
    moduleSignals: [
      { name: "Access", value: 92, state: "ok" },
      { name: "Doctor", value: 100, state: "ok" },
      { name: "Translation", value: 35, state: "blocked" },
      { name: "Events", value: 90, state: "ok" },
      { name: "Roles", value: 74, state: "warn" },
      { name: "Tickets", value: 55, state: "warn" },
    ],
    safetySignals: [
      { label: "Posting mode", state: "warn" },
      { label: "Posting identities", value: "2/3 ready", state: "warn" },
      { label: "Permission check", state: "ok" },
      { label: "Channel cache", state: "ok" },
    ],
    launchGates: [{ state: "ok" }, { state: "warn" }, { state: "ok" }],
    workflows: [{ state: "warn" }, { state: "ok" }],
  };
  const metrics = overviewMetrics(overview);
  assert.deepEqual(metrics.map((item) => [item.label, item.value, item.state]), [
    ["Module checks", "3/6", "blocked"],
    ["Workflows", "1/2", "watch"],
    ["Launch checks", "2/3", "watch"],
    ["Safety checks", "2/4", "watch"],
    ["Doctor", "Clear", "ready"],
    ["Posting identities", "2/3 ready", "watch"],
  ]);
  assert.equal(launchProgress(overview), 67);
  overview.launchGates[1].state = "ok";
  assert.equal(launchProgress(overview), 100);
  overview.moduleSignals[1].state = "blocked";
  assert.equal(overviewMetrics(overview).find((tile) => tile.label === "Doctor").state, "blocked");
});

test("missing reports show unavailable instead of invented counts or readiness", () => {
  const overview = { moduleSignals: [], safetySignals: [], workflows: [], launchGates: [] };
  assert.equal(launchProgress(overview), null);
  assert.ok(overviewMetrics(overview).every((tile) => tile.value === "—" && tile.state === "watch"));
});

test("launch heading distinguishes stale or missing reports from checks that passed", () => {
  const overview = { launchGates: [] };
  assert.equal(launchSummary(overview, false).title, "Launch checks unavailable");
  overview.launchGates.push({ state: "ok" });
  assert.equal(launchSummary(overview, false).title, "Launch checks passed");
  assert.equal(launchSummary(overview, true).title, "Showing saved checks");
  overview.launchGates.push({ state: "warn" });
  assert.equal(launchSummary(overview, false).title, "1 check needs attention");
  overview.launchGates.push({ state: "blocked" });
  const result = launchSummary(overview, false);
  assert.equal(result.title, "2 checks need attention");
  assert.match(result.summary, /^1 of 3 launch checks passed/);
});

test("overview explains stock copy without swallowing new diagnostics or changing counts", () => {
  assert.equal(overviewNote("1 scheduled items"), "1 scheduled item");
  assert.equal(overviewNote("11 scheduled items"), "11 scheduled items");
  assert.equal(overviewNote("1 rules"), "1 rule");
  const warning = "Doctor must be clean or understood before live proof.";
  assert.equal(overviewNote(warning), "Review Doctor’s findings before posting.");
  assert.equal(overviewNote(warning + " Missing role."), warning + " Missing role.");
});

test("safety links go to the right tools and unknown signals have no guessed destination", () => {
  assert.equal(safetyHref("Posting mode"), "/admin/publishing");
  assert.equal(safetyHref("Permission check"), "/admin/doctor");
  assert.equal(safetyHref("Posting identities"), "/admin/webhooks/studio");
  assert.equal(safetyHref("Channel cache"), "/admin/channels");
  assert.equal(safetyHref("Future check"), undefined);
});
