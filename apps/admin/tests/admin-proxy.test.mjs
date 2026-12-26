import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdtemp, rm, symlink } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const host = "127.0.0.1";
const guild = "10000000000000001";
const session = {
  authenticated: true, guild_id: guild, user_id: "10000000000000002",
  username: "Example operator", is_owner: true, role_ids: [], expires_at: null,
};
const cookie = "tj_admin_session=synthetic";
const passwordMarker = "only-for-this-test";
const examplePassword = passwordMarker + "+&";

async function listen(server) {
  server.listen(0, host);
  await once(server, "listening");
  return server.address().port;
}

// Exercise the compiled production routes. Start from an empty directory so
// Next cannot load a developer's .env files, and give both backends test URLs.
async function adminFixture(t, overrides = {}, loginPage = "/admin/login") {
  await access(join(root, ".next/BUILD_ID"));
  const work = await mkdtemp(join(tmpdir(), "v3-admin-"));
  t.after(() => rm(work, { recursive: true, force: true }));
  for (const name of [".next", "node_modules", "public"]) {
    await symlink(join(root, name), join(work, name), "dir");
  }
  const requests = [];
  const sessionResponse = { status: 200, body: session };
  const service = createServer(async (req, res) => {
    const chunks = [];
    for await (const chunk of req) chunks.push(chunk);
    const body = Buffer.concat(chunks).toString();
    requests.push({ method: req.method, url: req.url, headers: req.headers, body });
    const path = req.url.split("?")[0];
    res.setHeader("content-type", "application/json");
    if (path === "/v3/api/admin/session") {
      res.writeHead(sessionResponse.status).end(JSON.stringify(sessionResponse.body));
    } else if (path === "/v3/admin/auth/dev/login") {
      const fields = new URLSearchParams(body);
      if (fields.get("password") !== examplePassword) return res.writeHead(401).end();
      res.writeHead(303, {
        location: fields.get("return_to"), "set-cookie": cookie + "; Path=/; HttpOnly",
      }).end();
    } else if (path === "/v3/admin/auth/discord/callback") {
      res.writeHead(303, {
        location: "/admin",
        "set-cookie": [cookie + "; Path=/; HttpOnly", "tj_admin_oauth=; Max-Age=0; Path=/"],
      }).end();
    } else if (path === "/v3/admin/auth/logout") {
      res.writeHead(303, {
        location: "/admin/login", "set-cookie": "tj_admin_session=; Max-Age=0; Path=/",
      }).end();
    } else if (path === "/v3/api/interrupted") {
      req.socket.destroy();
    } else {
      res.writeHead(503).end(JSON.stringify({ error: "fixture unavailable" }));
    }
  });
  const address = "http://" + host + ":" + await listen(service) + "/v3/";
  t.after(() => {
    service.closeAllConnections();
    service.close();
  });
  const reservation = createServer();
  const port = await listen(reservation);
  reservation.close();
  await once(reservation, "close");
  const child = spawn(process.execPath, [
    join(root, "node_modules/next/dist/bin/next"), "start", "-H", host, "-p", String(port),
  ], {
    cwd: work,
    env: {
      PATH: process.env.PATH, HOME: work, NEXT_TELEMETRY_DISABLED: "1",
      NODE_ENV: "production", TJARVIS_ENV: "test",
      TJARVIS_ADMIN_MODE: "discord_rbac", TJARVIS_ADMIN_DEV_LOGIN_ENABLED: "true",
      TJARVIS_RUST_BASE_URL: address,
      TJARVIS_API_BASE_URL: address + "api/", DISCORD_DEV_GUILD_ID: guild,
      TJARVIS_ADMIN_DEV_LOGIN_USERNAME: "fixture", TJARVIS_ADMIN_DEV_LOGIN_PASSWORD: examplePassword,
      ...overrides,
    },
    stdio: ["ignore", "pipe", "pipe"],
  });
  let output = "";
  for (const stream of [child.stdout, child.stderr]) {
    stream.on("data", (data) => { output += data; });
  }
  t.after(async () => {
    if (child.exitCode === null && !child.signalCode) {
      const closed = once(child, "exit");
      child.kill("SIGTERM");
      const deadline = setTimeout(() => child.kill("SIGKILL"), 5_000);
      try { await closed; } finally { clearTimeout(deadline); }
    }
    assert.ok(!output.includes(passwordMarker));
  });
  const base = "http://" + host + ":" + port;
  const request = (path, init = {}) => fetch(base + path, {
    redirect: "manual", signal: AbortSignal.timeout(10_000), ...init,
  });
  for (let attempt = 0; attempt < 120; attempt++) {
    if (child.exitCode !== null) break;
    const response = await request(loginPage).catch(() => null);
    if (response) {
      assert.equal(response.status, 200);
      const html = await response.text();
      assert.ok(!html.includes(passwordMarker));
      assert.match(html, /data-testid="discord-login-start"/);
      return { base, request, requests, sessionResponse, html };
    }
    await delay(100);
  }
  assert.fail("next start did not start the isolated admin fixture");
}

// Each case changes one server-side gate in a fresh Next process. Passing
// undefined to spawn omits the variable entirely, exercising the real defaults.
for (const [reason, overrides] of [
  ["missing opt-in", { TJARVIS_ADMIN_DEV_LOGIN_ENABLED: undefined }],
  ["disabled opt-in", { TJARVIS_ADMIN_DEV_LOGIN_ENABLED: "false" }],
  ["implicit environment", { TJARVIS_ENV: undefined }],
  ["production", { TJARVIS_ENV: "production" }],
  ["non-RBAC mode", { TJARVIS_ADMIN_MODE: "tailscale_only" }],
  ["missing username", { TJARVIS_ADMIN_DEV_LOGIN_USERNAME: undefined }],
  ["missing password", { TJARVIS_ADMIN_DEV_LOGIN_PASSWORD: undefined }],
  ["missing configured guild", { DISCORD_DEV_GUILD_ID: undefined }],
  ["different configured guild", { DISCORD_DEV_GUILD_ID: "100000000000000099" }],
]) {
  test("blocks developer login with " + reason, { timeout: 30_000 }, async (t) => {
    const { html, request, requests } = await adminFixture(t, overrides, "/admin/login?guild_id=" + guild);
    assert.doesNotMatch(html, /name="dev_(?:username|password)"|action="\/admin\/auth\/dev\/login"/);
    const body = new URLSearchParams({
      guild_id: guild, dev_username: "fixture", dev_password: examplePassword, return_to: "/admin",
    });
    const denied = await request("/admin/auth/dev/login", { method: "POST", body });
    assert.equal(requests.length, 0);
    assert.equal(denied.status, 403);
    assert.match(denied.headers.get("cache-control"), /no-store/);
    assert.equal(denied.headers.has("set-cookie"), false);
    assert.equal(denied.headers.has("location"), false);
    assert.ok(!JSON.stringify([...denied.headers]).includes(passwordMarker));
    assert.ok(!(await denied.text()).includes(passwordMarker));
  });
}

test("admin HTTP routes", { timeout: 60_000 }, async (t) => {
  const { base, request, requests, sessionResponse, html } = await adminFixture(t);
  assert.match(html, /name="dev_password"/);

  await t.test("does not replay a failed write or mask a failed overview with mock data", async () => {
    for (const [path, method, status] of [
      ["events?guild_id=" + guild, "POST", 503],
      ["admin/overview", "GET", 503],
      ["interrupted", "PATCH", 502],
    ]) {
      const before = requests.length;
      const response = await request("/api/tjarvis/" + path, {
        method, headers: { cookie, "content-type": "application/json", "x-admin-secret": "ignore" },
        body: method === "GET" ? undefined : "{}",
      });
      assert.equal(response.status, status);
      assert.match(response.headers.get("cache-control"), /no-store/);
      assert.equal((await response.json()).error, status === 502 ? "TJARVIS Rust API request failed." : "fixture unavailable");
      assert.equal(requests.length, before + 1);
      assert.equal(requests.at(-1).url, "/v3/api/" + path);
      assert.equal(requests.at(-1).method, method);
      assert.equal(requests.at(-1).headers.cookie, cookie);
      assert.equal(requests.at(-1).headers["x-admin-secret"], undefined);
    }
  });

  await t.test("rejects recursive or malformed routes before reaching the upstream", async () => {
    const before = requests.length;
    for (const path of ["tjarvis/admin/session", "invalid%2Fsegment", "invalid%5Csegment"]) {
      const response = await request("/api/tjarvis/" + path);
      assert.equal(response.status, 400);
    }
    assert.equal(requests.length, before);
  });

  await t.test("only forwards developer credentials in a POST body", async () => {
    const login = "/admin/auth/dev/login";
    const before = requests.length;
    assert.equal((await request(login)).status, 405);
    assert.equal(requests.length, before);
    const target = "/admin/events/studio?guild_id=" + guild;
    const form = new URLSearchParams({
      guild_id: guild, dev_username: "fixture", dev_password: examplePassword, return_to: target,
    });
    const foreign = new URLSearchParams(form);
    foreign.set("guild_id", "100000000000000099");
    assert.equal((await request(login, { method: "POST", body: foreign })).status, 403);
    assert.equal(requests.length, before);
    const response = await request(login + "?ignored=example", { method: "POST", body: form });
    assert.equal(response.status, 303);
    assert.equal(response.headers.get("location"), target);
    assert.ok(response.headers.get("set-cookie").startsWith(cookie));
    const upstream = requests.at(-1);
    assert.equal(upstream.method, "POST");
    assert.equal(upstream.url, "/v3" + login);
    assert.equal(new URLSearchParams(upstream.body).get("password"), examplePassword);
    assert.equal(new URLSearchParams(upstream.body).get("username"), "fixture");
    form.set("dev_password", "wrong");
    form.set("return_to", "https://example.invalid/");
    const failed = await request(login, { method: "POST", body: form });
    assert.equal(failed.status, 303);
    const retry = new URL(failed.headers.get("location"), base);
    assert.equal(retry.pathname, "/admin/login");
    assert.deepEqual(Object.fromEntries(retry.searchParams), {
      error: "dev", guild_id: guild, return_to: "/admin",
    });
  });

  await t.test("distinguishes backend outages from signed-out sessions during navigation", async () => {
    const target = "/admin/events/studio?guild_id=" + guild;
    const navigate = () => request(target, { headers: { cookie } });
    const before = requests.length;
    const first = await request(target);
    assert.equal(first.status, 307);
    assert.equal(requests.length, before);
    assert.equal(new URL(first.headers.get("location"), base).searchParams.get("return_to"), target);
    const authenticated = await navigate();
    assert.equal(authenticated.status, 200);
    assert.doesNotMatch(await authenticated.text(), /Session check unavailable/);
    assert.equal(requests.at(-1).headers.cookie, cookie);
    assert.equal(requests.at(-1).url, "/v3/api/admin/session");
    for (const [status, data, expected] of [
      [503, {}, 200], [200, {}, 200], [401, {}, 307],
      [403, {}, 307], [200, { authenticated: false }, 307],
    ]) {
      sessionResponse.status = status;
      sessionResponse.body = data;
      const response = await navigate();
      assert.equal(response.status, expected);
      if (expected === 200) assert.match(await response.text(), /Session check unavailable/);
      else assert.match(response.headers.get("location"), /^\/admin\/login\?/);
    }
  });

  await t.test("preserves both callback cookies and signs out without following upstream redirects", async () => {
    const callback = await request("/admin/auth/discord/callback?code=synthetic");
    assert.equal(callback.status, 303);
    assert.equal(callback.headers.getSetCookie().length, 2);
    assert.equal(requests.at(-1).url, "/v3/admin/auth/discord/callback?code=synthetic");
    const logout = await request("/admin/auth/logout?guild_id=" + guild, { headers: { cookie } });
    assert.equal(logout.status, 303);
    assert.match(logout.headers.get("set-cookie"), /Max-Age=0/);
    const url = new URL(logout.headers.get("location"), base);
    assert.equal(url.pathname, "/admin/login");
    assert.equal(url.searchParams.get("signed_out"), "1");
    assert.equal(url.searchParams.get("guild_id"), guild);
  });
});
