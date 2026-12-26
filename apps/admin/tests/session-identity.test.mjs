import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

const source = new URL("../src/components/shell/session-identity.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const { sessionIdentity } = await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

const signedIn = { authenticated: true, user_id: "10000000000000001", username: "  Ada Rose Chen  ", is_owner: false };

test("account menu uses the signed role and derives initials from the display name", () => {
  assert.deepEqual(sessionIdentity(signedIn), {
    name: "Ada Rose Chen", initials: "AC", role: "Administrator", label: "Discord session", developer: false,
  });
  const owner = sessionIdentity({ ...signedIn, username: "雪山", is_owner: true });
  assert.equal(owner.initials, "雪山");
  assert.equal(owner.role, "Owner");
  assert.equal(sessionIdentity({ ...signedIn, username: " " }).name, "Discord user");
});

test("developer identity comes from the signed user ID, independent of the displayed name", () => {
  assert.deepEqual(sessionIdentity({ ...signedIn, user_id: "dev:fixture", username: "fixture", is_owner: true }), {
    name: "fixture", initials: "FI", role: "Owner", label: "Developer session", developer: true,
  });
  assert.equal(sessionIdentity({ ...signedIn, username: "dev:fixture" }).developer, false);
});

test("signed-out or unidentified sessions expose no cached account details", () => {
  assert.equal(sessionIdentity({ ...signedIn, authenticated: false, is_owner: true }), null);
  assert.equal(sessionIdentity({ ...signedIn, user_id: null }), null);
  assert.equal(sessionIdentity({ ...signedIn, user_id: " " }), null);
});
