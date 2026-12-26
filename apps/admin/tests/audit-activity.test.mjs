import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { QueryClient } from "@tanstack/react-query";
import ts from "typescript";

// Compile the production query and its real API adapter without a Next build.
async function moduleUrl(path, imports = {}) {
  const source = await readFile(new URL("../src/" + path, import.meta.url), "utf8");
  let { outputText } = ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
  });
  for (const [name, url] of Object.entries(imports)) outputText = outputText.replace(name, url);
  return "data:text/javascript;base64," + Buffer.from(outputText).toString("base64");
}
const api = await moduleUrl("lib/admin-api.ts", { "@/lib/admin-auth": await moduleUrl("lib/admin-auth.ts") });
const { auditActivityQuery, filterActivity, summarizeActivity } =
  await import(await moduleUrl("components/console/audit-activity.ts", { "@/lib/admin-api": api }));

const guild = "100000000000000001";
const other = "100000000000000002";
const row = {
  id: 23, guild_id: guild, module_key: "events", action: "events.source.create",
  created_at: "2030-07-15T18:45:12.432187Z",
};

test("audit requests use summary mode, keep guild caches separate and discard legacy private fields", async (t) => {
  const client = new QueryClient();
  t.after(() => client.clear());
  const fetch = t.mock.method(globalThis, "fetch", async (path, init) => {
    assert.equal(init.cache, "no-store");
    const guild_id = path.includes(other) ? other : guild;
    assert.equal(path, `/api/tjarvis/logs?guild_id=${guild_id}&limit=100&summary=true`);
    return Response.json({ logs: [{
      ...row, guild_id, id: guild_id === guild ? 23 : 24,
      actor_user_id: "synthetic", target_id: "synthetic", metadata: { ignored: "synthetic" },
    }] });
  });
  const first = auditActivityQuery(guild);
  const second = auditActivityQuery(other);
  const entries = await client.fetchQuery(first);
  assert.deepEqual(entries, [{
    id: 23, module_key: "events", action: "events.source.create", created_at: "2030-07-15T18:45:12.432Z",
  }]);
  assert.deepEqual(filterActivity(entries, "synthetic"), []);
  assert.equal((await client.fetchQuery(second))[0].id, 24);
  assert.deepEqual(client.getQueryData(first.queryKey), entries);
  assert.equal(fetch.mock.callCount(), 2);
  await assert.rejects(client.fetchQuery(auditActivityQuery(" ")), /Select a server/);
  assert.equal(fetch.mock.callCount(), 2);
});

test("any mismatched guild, duplicate identifier, malformed row or oversize result invalidates the entire response", async (t) => {
  const client = new QueryClient();
  t.after(() => client.clear());
  const query = auditActivityQuery(guild);
  const fetch = t.mock.method(globalThis, "fetch");
  for (const logs of [
    [row, { ...row, id: 24, guild_id: other }], [row, row], null, [null],
    [{ ...row, guild_id: null }], [{ ...row, created_at: "not a date" }],
    [{ ...row, module_key: 1 }], [{ ...row, action: "a private description" }],
    Array.from({ length: 101 }, (_, id) => ({ ...row, id })),
  ]) {
    fetch.mock.mockImplementation(async () => Response.json({ logs }));
    await assert.rejects(client.fetchQuery(query), /Could not load audit activity/);
    assert.equal(client.getQueryData(query.queryKey), undefined);
  }
});

test("protected or failed reads never become counts or expose upstream diagnostics", async (t) => {
  const client = new QueryClient();
  t.after(() => client.clear());
  const query = auditActivityQuery(guild);
  const fetch = t.mock.method(globalThis, "fetch");
  for (const status of [401, 403, 503]) {
    fetch.mock.mockImplementation(async () => Response.json({ error: "synthetic detail" }, { status }));
    await assert.rejects(client.fetchQuery(query), status === 503 ? /Could not load/ : /need access/);
    assert.doesNotMatch(client.getQueryState(query.queryKey).error.message, /synthetic/);
  }
  fetch.mock.mockImplementation(async () => Response.json({ logs: [] }));
  const entries = await client.fetchQuery(query);
  assert.deepEqual(summarizeActivity(entries), { total: 0, actions: 0, modules: 0, breakdown: [] });
});

test("search and module counts use only the audit sample and distinguish unassigned entries", () => {
  const entries = [
    row, { ...row, id: 22, action: "events.source.enable" },
    { ...row, id: 21, action: "module.disable", module_key: "roles" },
    { ...row, id: 20, action: "module.disable", module_key: null },
  ];
  assert.deepEqual(filterActivity(entries, "  SoUrCe.create  "), [row]);
  assert.deepEqual(filterActivity(entries, "Roles disable"), [entries[2]]);
  assert.deepEqual(filterActivity(entries, "unassigned"), [entries[3]]);
  assert.deepEqual(filterActivity(entries, "   "), entries);
  assert.deepEqual(filterActivity(entries, "unknown"), []);
  assert.deepEqual(summarizeActivity(entries), {
    total: 4, actions: 3, modules: 2, breakdown: [["events", 2], ["roles", 1], [null, 1]],
  });
});
