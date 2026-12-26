import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { QueryClient } from "@tanstack/react-query";
import ts from "typescript";

// Exercise the same query and response parser as the client without starting Next.
async function sourceModule(path, imports = {}) {
  const source = await readFile(new URL("../src/" + path, import.meta.url), "utf8");
  let { outputText } = ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
  });
  for (const [alias, url] of Object.entries(imports)) outputText = outputText.replace(alias, url);
  return "data:text/javascript;base64," + Buffer.from(outputText).toString("base64");
}
const api = await sourceModule("lib/admin-api.ts", { "@/lib/admin-auth": await sourceModule("lib/admin-auth.ts") });
const { selectedChannel, selectedRole, ticketStaffRole, moduleReceiptsQuery, receiptState } =
  await import(await sourceModule("components/studio/workbench-data.ts", { "@/lib/admin-api": api }));

const guild = "10000000000000001";
const otherGuild = "10000000000000002";
const saved = "10000000000000003";
const other = "10000000000000004";

test("draft defaults never replace a selected channel or role after inventory changes", () => {
  for (const [select, key] of [[selectedChannel, "channel_id"], [selectedRole, "role_id"]]) {
    const inventory = [{ [key]: other }];
    assert.equal(select("", inventory, other), other);
    assert.equal(select("", inventory), "");
    assert.equal(select(saved, inventory, other), "");
    assert.equal(select(saved, [], other), "");
    assert.equal(select(saved, [...inventory, { [key]: saved }], other), saved);
    assert.equal(select(other, inventory, other), other);
  }
});

test("ticket category edits retain missing staff roles, allow explicit removal and reject stale replacements", () => {
  const roles = [{ role_id: other }];
  for (const inventory of [[], roles]) {
    assert.deepEqual(ticketStaffRole(saved, saved, inventory), { id: saved, unavailable: true, invalid: false });
    assert.deepEqual(ticketStaffRole("", saved, inventory), { id: null, unavailable: false, invalid: false });
  }
  assert.deepEqual(ticketStaffRole(other, saved, roles), { id: other, unavailable: false, invalid: false });
  assert.equal(ticketStaffRole(other, saved, []).invalid, true);
});

test("module receipt queries isolate cache entries, request the server filter and reject unrelated evidence", async (t) => {
  const client = new QueryClient();
  t.after(() => client.clear());
  const row = { guild_id: guild, channel_id: saved, status: "dry_run", dry_run: true };
  const requests = [];
  t.mock.method(globalThis, "fetch", async (path) => {
    requests.push(path);
    const module_key = new URL(path, "https://fixture.invalid").searchParams.get("module_key");
    return Response.json({ deliveries: [
      { ...row, id: "another-guild", module_key, guild_id: otherGuild },
      { ...row, id: "unrelated", module_key: "events" },
      { ...row, id: module_key + "-receipt", module_key },
    ] });
  });
  for (const key of ["commands", "roles", "tickets", "onboarding"]) {
    const result = await client.fetchQuery(moduleReceiptsQuery(guild, key));
    assert.equal(requests.at(-1), `/api/tjarvis/webhook-deliveries?guild_id=${guild}&module_key=${key}&limit=10`);
    assert.equal(result.latest.id, key + "-receipt");
    assert.equal(result.count, 1);
    assert.equal(result.state, "test-mode");
  }
  const empty = await client.fetchQuery(moduleReceiptsQuery("10000000000000005", "commands"));
  assert.equal(empty.latest, undefined);
  assert.equal(empty.count, 0);
  assert.equal(empty.state, "watch");
  assert.equal(requests.length, 5);
});

test("errors and missing receipt fields never turn into successful or empty proofs", async (t) => {
  const query = moduleReceiptsQuery(guild, "roles");
  let response;
  t.mock.method(globalThis, "fetch", async () => response);
  for (const status of [200, 403, 503]) {
    response = Response.json({ deliveries: [{ id: "incomplete" }] }, { status });
    const result = await query.queryFn();
    assert.equal(result.state, status === 403 ? "needs-proof" : "blocked");
    assert.equal(result.count, null);
    assert.equal(result.latest, undefined);
    assert.ok(result.error);
  }
});

test("only terminal successes count as ready and failures take priority over test mode", () => {
  assert.equal(receiptState({ status: "queued", dry_run: false }), "watch");
  assert.equal(receiptState({ status: "unknown", dry_run: false }), "watch");
  assert.equal(receiptState({ status: "failed", dry_run: true }), "blocked");
  assert.equal(receiptState({ status: "sent", dry_run: false, error: "fixture error" }), "blocked");
  assert.equal(receiptState({ status: "sent", dry_run: true }), "test-mode");
  assert.equal(receiptState({ status: "sent", dry_run: false }), "ready");
});
