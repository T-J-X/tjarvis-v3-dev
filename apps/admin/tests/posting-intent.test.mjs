import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

const source = new URL("../src/components/studio/posting-intent.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const { postingIntent, validPostingMode, validPostingStatus } =
  await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

test("live actions require a matching signed session, current server and confirmed live display", () => {
  const overview = { guildId: "guild-a", writeMode: "live" };
  const session = { authenticated: true, guild_id: "guild-a" };
  const live = (state, guild) => postingIntent(overview, session, state, guild);
  assert.deepEqual(live("live", "guild-a"), { canWrite: true, live: true });
  for (const state of ["test-mode", "blocked", "watch", "ready", "failed"]) {
    assert.deepEqual(live(state, "guild-a"), { canWrite: true, live: false });
  }
  assert.equal(live("live", "guild-b").live, false);
  assert.equal(live("live", undefined).live, false);
  overview.writeMode = "dry_run";
  assert.equal(live("live", "guild-a").live, false);
  overview.writeMode = "live";
  session.guild_id = "guild-b";
  assert.deepEqual(live("live", "guild-a"), { canWrite: false, live: false });
  session.guild_id = "guild-a";
  session.authenticated = false;
  assert.deepEqual(live("live", "guild-a"), { canWrite: false, live: false });
});

test("test receipts must confirm a dry run and Rust may downgrade a live request", () => {
  for (const requestedTest of [true, false]) {
    assert.equal(validPostingMode(requestedTest, {}), false);
    assert.equal(validPostingMode(requestedTest, { dry_run: "true" }), false);
    assert.equal(validPostingMode(requestedTest, { dry_run: true }), true);
    assert.equal(validPostingMode(requestedTest, { dry_run: false }), !requestedTest);
    for (const liveStatus of ["active", "sent"]) {
      const valid = (dry_run, status) => validPostingStatus(requestedTest, { dry_run, status }, liveStatus);
      assert.equal(valid(true, "dry_run"), true);
      assert.equal(valid(false, liveStatus), !requestedTest);
      assert.equal(valid(false, "dry_run"), false);
      assert.equal(valid(true, liveStatus), false);
      assert.equal(valid(false, "failed"), false);
      assert.equal(valid(true, "blocked"), false);
    }
  }
});
