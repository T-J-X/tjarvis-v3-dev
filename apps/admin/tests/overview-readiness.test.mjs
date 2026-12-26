import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

const source = new URL("../src/components/console/overview-readiness.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const { launchProgress, overviewMetrics, flowChecks, routeCheck } = await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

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
