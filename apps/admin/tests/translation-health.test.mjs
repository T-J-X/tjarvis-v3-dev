import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

const source = new URL("../src/components/studio/translation-health.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const {
  channelChoices, doctorCheck, groupTestRecorded, linkCheck, meshState, mirrorCheck,
  providerCheck, routeState, routeTestRecorded, validGroupTargets,
} = await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

const guild = "100000000000000001";
const other = "100000000000000002";
const ok = (payload) => ({ ok: true, status: 200, payload });

test("the mesh doctor trusts guild and diagnosis, including blocking issues in HTTP 200 responses", () => {
  const report = (status, issues = [], guild_id = guild) => doctorCheck(ok({ guild_id, status, issues }), guild).state;
  assert.equal(report("ok"), "ready");
  assert.equal(report("warning", [{ status: "warning" }]), "warning");
  assert.equal(report("blocked", [{ status: "blocked" }]), "blocked");
  assert.equal(report("ok", [{ status: "blocked" }]), "blocked");
  assert.equal(report("ok", [], other), "blocked");
  assert.equal(report("ok", null), "blocked");
  assert.equal(report("unknown"), "blocked");
});

test("provider, permissions, inventory and Test mode determine displayed mesh health", () => {
  const health = { provider: "fixture", latency_ms: 9, supported_languages: [{ code: "fr" }] };
  assert.equal(providerCheck(ok({ ...health, status: "ok" })).state, "ready");
  assert.equal(providerCheck(ok({ ...health, status: "blocked" })).state, "blocked");
  assert.equal(providerCheck(ok({ ...health, status: "ok", supported_languages: [] })).state, "watch");
  for (const check of [providerCheck, doctorCheck, linkCheck, mirrorCheck]) {
    assert.equal(check(undefined, guild).state, "watch");
    for (const status of [401, 403, 503]) {
      const result = check({ ok: false, status, payload: null, error: "internal fixture details" }, guild);
      assert.equal(result.state, status === 503 ? "blocked" : "needs-proof");
      assert.doesNotMatch(result.detail, /internal fixture details/);
    }
  }
  assert.equal(routeState("dry_run", "ready", "ready"), "test");
  assert.equal(routeState("live", "ready", "blocked"), "failed");
  assert.equal(routeState("live", "warning", "ready"), "needs-proof");
  assert.equal(meshState(["ready", "ready"], false, "live"), "paused");
  assert.equal(meshState(["ready", "ready"], true, "dry_run"), "test-mode");
  assert.equal(meshState(["ready", "warning", "blocked"], true, "live"), "blocked");
  assert.equal(meshState(["ready", "ready"], true, "live"), "ready");
});

test("only actual translation links from the active guild prove a sent message", () => {
  const row = {
    guild_id: guild, module_key: "translation", relation: "translation",
    original_message_id: "source", linked_message_id: "target",
  };
  const state = (...links) => linkCheck(ok({ links }), guild).state;
  assert.equal(state(), "watch");
  assert.equal(state({ ...row, relation: "unrelated" }, { ...row, module_key: "events" }), "watch");
  assert.equal(state({ ...row, guild_id: other }), "blocked");
  assert.equal(state({ ...row, linked_message_id: "" }), "blocked");
  assert.equal(state(row), "ready");
});

test("only the latest successful live mirror is ready, including after a previous success", () => {
  const sent = { guild_id: guild, status: "sent", dry_run: false, error: null };
  const state = (...mirrors) => mirrorCheck(ok({ mirrors }), guild).state;
  assert.equal(state(), "watch");
  assert.equal(state(sent), "ready");
  assert.equal(state({ ...sent, guild_id: other }), "blocked");
  assert.equal(state({ ...sent, dry_run: undefined }), "blocked");
  assert.equal(state({ ...sent, dry_run: true }), "test-mode");
  for (const [status, expected] of [
    ["dry_run", "test-mode"], ["dry_run_queued", "test-mode"],
    ["queued", "watch"], ["retrying", "watch"], ["unknown", "watch"],
    ["failed", "blocked"], ["blocked", "blocked"],
  ]) {
    assert.equal(state({ ...sent, status, dry_run: status.startsWith("dry_run") }, sent), expected, status);
  }
});

test("route and mesh tests require matching dry-run plans and delivery receipts", () => {
  const plan = { dry_run: true };
  assert.equal(routeTestRecorded({ delivery_id: "one", dry_run: true, plan }), true);
  assert.equal(routeTestRecorded({ delivery_id: "one", dry_run: false, plan }), false);
  assert.equal(routeTestRecorded({ dry_run: true, plan }), false);
  const mesh = { delivery_ids: ["one", "two"], dry_run: true, plans: [plan, plan] };
  assert.equal(groupTestRecorded(mesh), true);
  assert.equal(groupTestRecorded({ ...mesh, plans: [plan] }), false);
  assert.equal(groupTestRecorded({ ...mesh, plans: [plan, { dry_run: false }] }), false);
  assert.equal(groupTestRecorded({ ...mesh, delivery_ids: [], plans: [] }), false);
});

test("a saved mesh cannot silently replace or drop an unavailable target", () => {
  const check = (selected, channels) => {
    const choices = channelChoices(selected, channels);
    const payload = choices.filter(Boolean).map((channel_id) => ({ channel_id }));
    return [choices, validGroupTargets(selected.length, payload)];
  };
  assert.deepEqual(check(["", ""], ["a", "b"]), [["a", "b"], true]);
  assert.deepEqual(check(["", "a"], ["a", "b"]), [["b", "a"], true]);
  assert.deepEqual(check(["a", "b", "c"], ["b", "c", "d"]), [["", "b", "c"], false]);
  assert.deepEqual(check(["a", "b"], []), [["", ""], false]);
  assert.deepEqual(check(["b", "b"], ["b", "c"]), [["b", "b"], false]);
  assert.deepEqual(check(["d", "b", "c"], ["b", "c", "d"]), [["d", "b", "c"], true]);
});
