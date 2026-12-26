"""Browser companion to the Rust guild access test. Only synthetic input over stdin."""

import json
import os
from pathlib import Path
import sys
import tempfile

from playwright.sync_api import expect

from dashboard import GUILD, api, check, chromium, dashboard, isolated_page


def exercise_member(page, owner, origin, cookie, role):
    # No external OAuth request. The local Rust test signs the same payload it
    # uses for the router tests. Keep the owner's cookie in a separate context.
    name, value = cookie.split("=", 1)
    page.context.add_cookies([{"name": name, "value": value, "url": origin, "httpOnly": True}])
    settings = f"{origin}/admin/user-settings?guild_id={GUILD}"
    page.goto(settings, wait_until="domcontentloaded")
    account = page.locator("main").get_by_text("Administrator · Discord session", exact=True)
    expect(account).to_be_visible()
    status, session = api(page, "admin/session")
    check(status == 200 and session["authenticated"] is True and session["is_owner"] is False
          and session["guild_id"] == GUILD and session["role_ids"] == [role],
          "the dashboard recognizes the signed role member")
    check(api(page, "backups")[0] == 403, "a role member cannot list owner backups")
    path = "admin/write-mode"
    mode = {"guild_id": GUILD, "write_mode": "dry_run"}
    check(api(page, path)[0] == 200 and api(page, path, mode)[0] == 200,
          "the current role permits a scoped read and Test write")

    owner.goto(origin + "/admin/login", wait_until="domcontentloaded")
    login = owner.request.post(origin + "/admin/auth/dev/login", max_redirects=0, form={
        "guild_id": GUILD, "dev_username": "fixture", "dev_password": "synthetic form value",
    })
    status, session = api(owner, "admin/session")
    check(login.status == 303 and status == 200 and session["is_owner"] is True
          and session["guild_id"] == GUILD,
          "the synthetic owner is signed in separately")
    revoke = {"guild_id": GUILD, "owner_bypass": True, "role_ids": []}
    check(api(owner, "admin/rbac", revoke)[0] == 200, "the owner saved the updated role policy")
    status, policy = api(owner, "admin/rbac")
    check(status == 200 and policy["guildId"] == GUILD and policy["roleIds"] == []
          and api(owner, "backups")[0] == 200,
          "the owner removed the role and retains backup access")
    check(api(page, path)[0] == 401 and api(page, path, mode)[0] == 401,
          "the stale tab cannot repeat the same read or Test write")
    status, session = api(page, "admin/session")
    check(status == 200 and session["authenticated"] is False and session["is_owner"] is False
          and session["role_ids"] == [] and all(session[k] is None for k in
              ("guild_id", "user_id", "username", "expires_at")),
          "the session probe no longer returns member details")
    page.reload(wait_until="domcontentloaded")
    page.wait_for_url("**/admin/login**")
    expect(page.get_by_test_id("discord-login-start")).to_be_visible()
    expect(account).to_have_count(0)
    check(any(c["name"] == name and c["value"] == value for c in page.context.cookies(origin)),
          "the protected page returns to login with the original member cookie still present")


if __name__ == "__main__":
    fixture = json.load(sys.stdin)
    backend = f"http://127.0.0.1:{int(fixture['port'])}"
    with tempfile.TemporaryDirectory(prefix="v3-role-") as directory:
        env = {"PATH": os.environ["PATH"], "HOME": directory, "TMPDIR": directory}
        with dashboard(Path(directory), env, backend) as origin, chromium(env) as browser:
            with isolated_page(browser, origin) as member, isolated_page(browser, origin) as owner:
                exercise_member(member, owner, origin, fixture["cookie"], fixture["role"])
