"""Optional Chromium check for the isolated V3 runtime. Requires a built Next app."""

from contextlib import contextmanager
import json
from pathlib import Path
import select
import shutil
import socket
import subprocess
import time
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright


ADMIN = Path(__file__).resolve().parents[2] / "apps" / "admin"
GUILD = "100000000000000001"


def check(condition, description):
    if not condition:
        raise AssertionError(description)
    print(f"Dashboard passed: {description}", flush=True)


def stop(process):
    try:
        process.wait(timeout=15)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
        raise


@contextmanager
def fixture(binaries, work, env, url):
    app = binaries / "examples" / "isolated_dashboard"
    rust = subprocess.Popen([app], cwd=work, env={**env, "TJARVIS_TEST_DATABASE_URL": url},
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        if not select.select([rust.stdout], [], [], 90)[0]:
            raise TimeoutError("Rust dashboard fixture did not start")
        ready = rust.stdout.readline().split()
        if len(ready) != 2 or ready[0] != "READY":
            raise RuntimeError("Rust dashboard fixture exited before readiness")
        yield f"http://127.0.0.1:{int(ready[1])}"
    finally:
        rust.stdin.close()
        stop(rust)
        rust.stdout.close()
    if rust.returncode:
        raise RuntimeError("Rust dashboard fixture failed its final receipt checks")


@contextmanager
def dashboard(work, env, backend):
    for name in [".next", "public", "node_modules"]:
        (work / name).symlink_to(ADMIN / name, target_is_directory=True)
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    node_env = {
        **env, "NODE_ENV": "production", "NEXT_TELEMETRY_DISABLED": "1",
        "TJARVIS_RUST_BASE_URL": backend, "TJARVIS_API_BASE_URL": backend + "/api",
        "TJARVIS_ADMIN_MODE": "discord_rbac", "DISCORD_DEV_GUILD_ID": GUILD,
        "TJARVIS_ENV": "test", "TJARVIS_ADMIN_DEV_LOGIN_ENABLED": "true",
        "TJARVIS_ADMIN_DEV_LOGIN_USERNAME": "fixture",
        "TJARVIS_ADMIN_DEV_LOGIN_PASSWORD": "synthetic form value",
    }
    process = subprocess.Popen(
        ["node", ADMIN / "node_modules/next/dist/bin/next", "start", "-H", "127.0.0.1", "-p", str(port)],
        cwd=work, env=node_env, stdout=subprocess.DEVNULL,
    )
    try:
        deadline = time.monotonic() + 60
        while process.poll() is None and time.monotonic() < deadline:
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=1):
                    break
            except ConnectionRefusedError:
                time.sleep(0.2)
        else:
            raise RuntimeError("The built Next app did not start")
        yield f"http://127.0.0.1:{port}"
    finally:
        process.terminate()
        stop(process)


def api(page, path, body=None):
    return page.evaluate("""
        async ([path, body]) => {
            const options = body === null ? {} : {
                method: 'POST', headers: { 'content-type': 'application/json' },
                body: JSON.stringify(body),
            };
            const response = await fetch('/api/tjarvis/' + path, options);
            return [response.status, await response.json().catch(() => null)];
        }
    """, [path, body])


def sign_in(page, origin):
    page.goto(f"{origin}/admin/events/studio?guild_id={GUILD}", wait_until="domcontentloaded")
    page.wait_for_url("**/admin/login**")
    expect(page.locator("#admin-dev-username")).to_be_visible()

    def login(value):
        page.locator("input[name=dev_username]").fill("fixture")
        page.locator("input[name=dev_password]").fill(value)
        page.locator("button[type=submit]").click()

    login("incorrect")
    page.wait_for_url("**/admin/login?error=dev**")
    check(not page.context.cookies() and "incorrect" not in page.url, "invalid login stays signed out")
    login("synthetic form value")
    page.wait_for_url("**/admin/events/studio**")
    check(any(c["name"] == "tj_admin_session" and c["httpOnly"] for c in page.context.cookies()),
          "Rust issued an HTTP-only cookie through Next")
    status, overview = api(page, "admin/overview?guild_id=" + GUILD)
    check(status == 200 and overview["guildId"] == GUILD and overview["writeMode"] == "dry_run",
          "guild-scoped Test session")
    events = next(item for item in overview["workflows"] if item["href"] == "/admin/events")
    label = {"ok": "Passed", "warn": "Review", "blocked": "Blocked"}[events["state"]]
    badge = page.locator('.studio-builder-shell-header [data-slot="card-action"]')
    expect(badge).to_have_text(label)
    print("Dashboard passed: workspace check is independent of Test mode", flush=True)
    check(api(page, "logs?guild_id=100000000000000002")[0] == 403, "other guild rejected")
    mode = {"guild_id": GUILD, "write_mode": "live"}
    check(api(page, "admin/write-mode", mode)[0] == 409, "daemon rejects a disarmed Live request")


def check_page_title(page):
    expect(page.locator("main [data-console-banner]")).to_have_count(1)
    check(page.locator("main h1").evaluate("""title => {
        const banner = document.querySelector("main [data-console-banner]");
        const style = getComputedStyle(title);
        return style.textTransform === "uppercase" && parseFloat(style.letterSpacing) > 0
            && style.borderTopWidth === "0px" && style.backgroundColor === "rgba(0, 0, 0, 0)"
            && !banner.contains(title) && title.getBoundingClientRect().bottom <= banner.getBoundingClientRect().top;
    }"""), "spaced page title outside and above the light banner")


def publish_controls(page, queue):
    original = page.viewport_size
    actions = queue.locator("..").locator(":scope > button, :scope > a")
    menu = page.get_by_role("button", name="Account menu for fixture", exact=True)
    page.evaluate("document.fonts.ready")
    try:
        for width in [320, 390, 480, 559, 560, 561, 768, 900, 901]:
            page.set_viewport_size({"width": width, "height": 850})
            check(actions.evaluate_all("""
                buttons => buttons.length === 4 && buttons.every(button => {
                    const rect = button.getBoundingClientRect();
                    const row = button.parentElement.getBoundingClientRect();
                    const range = document.createRange();
                    range.selectNodeContents(button);
                    return rect.width > 0 && rect.left >= row.left - 1 && rect.right <= row.right + 1
                        && rect.left >= 0 && rect.right <= innerWidth
                        && rect.height >= (innerWidth <= 560 ? 44 : 36)
                        && button.scrollWidth <= button.clientWidth + 1
                        && Array.from(range.getClientRects()).every(part =>
                            part.left >= rect.left - 1 && part.right <= rect.right + 1
                            && part.top >= rect.top - 1 && part.bottom <= rect.bottom + 1);
                })
            """), f"all event publishing labels fit at {width}px")
            check(menu.count() == 1 and menu.is_visible(), f"one account menu at {width}px")
            indicator = page.locator("[data-publishing-state]:visible")
            expect(indicator).to_have_count(1)
            expect(indicator).to_have_attribute("data-publishing-state", "test-mode")
            expect(indicator).to_have_text("Discord publishing: Test")
            check_page_title(page)
            check(indicator.evaluate("""mode => {
                const box = mode.getBoundingClientRect();
                const menu = [...document.querySelectorAll('button[aria-label^="Account menu for"]')]
                    .find(el => el.getClientRects().length)?.getBoundingClientRect();
                return menu && box.left >= 0 && box.right <= innerWidth
                    && (box.right <= menu.left || box.bottom <= menu.top || box.top >= menu.bottom);
            }"""), f"one clear publishing indicator beside the account menu at {width}px")
    finally:
        page.set_viewport_size(original)


def check_record_layout(page, section_id, labels):
    # Narrow tables must keep actions next to the record. The page itself can
    # fit the screen even while an inner table clips its controls.
    original = page.viewport_size
    panel = page.locator("#" + section_id)
    table = panel.locator("[data-slot=table-container]")
    expect(table).to_be_visible()
    try:
        for width in (320, 390, 1440):
            page.set_viewport_size({"width": width, "height": 844})
            check(table.evaluate("""(box, labels) => {
                const actions = [...box.querySelectorAll('td [data-slot="button"]')];
                return box.scrollWidth <= box.clientWidth + 1 && labels.every(label => {
                    const button = actions.find(el => el.innerText.trim() === label);
                    if (!button) return false;
                    const b = button.getBoundingClientRect(), outer = box.getBoundingClientRect();
                    const range = document.createRange();
                    range.selectNodeContents(button);
                    return b.height >= 44 && b.left >= outer.left && b.right <= outer.right + 1
                        && button.scrollWidth <= button.clientWidth + 1
                        && range.getBoundingClientRect().height < 25;
                });
            }""", labels), f"{section_id} actions fit on a single line at {width}px")
            if section_id == "linked-meshes":
                diagram = page.get_by_role("region", name="Translation mesh route map")
                check(diagram.evaluate("""map => {
                    const bounds = map.getBoundingClientRect();
                    const count = map.querySelector('.status-badge').getBoundingClientRect();
                    const nodes = [...map.querySelectorAll('button[aria-pressed]')]
                        .filter(el => !el.closest('[role="group"]')).map(el => el.getBoundingClientRect());
                    return count.right <= bounds.right && count.left >= bounds.left
                        && nodes.length === 3 && nodes.every((node, i) =>
                            node.left >= bounds.left && node.right <= bounds.right && node.height >= 44
                            && nodes.slice(i + 1).every(other => node.right <= other.left
                                || node.left >= other.right || node.bottom <= other.top || node.top >= other.bottom));
                }"""), f"mesh count and three separate channel controls fit at {width}px")
                if width == 1440:
                    graph = diagram.locator("svg:has(g[data-active])")
                    expect(graph).to_be_visible()
                    expect(graph.locator("g[data-active]")).to_have_count(3)
                    routes = diagram.get_by_role("group", name="Translation routes").get_by_role("button")
                    expect(routes).to_have_count(3)
                    routes.first.press("Enter")
                    expect(routes.first).to_have_attribute("aria-pressed", "true")
                    expect(graph.locator('g[data-active="true"]')).to_have_count(1)
                    print("Dashboard passed: desktop graph reflects keyboard route selection", flush=True)
    finally:
        page.set_viewport_size(original)


def access_controls(page, origin):
    page.goto(origin + "/admin/settings", wait_until="domcontentloaded")
    studio = page.get_by_test_id("access-settings-page")
    owner = studio.locator("#owner-bypass")
    role = studio.locator('button[id^="rbac-role-"]').first
    save = studio.get_by_role("button", name="Save RBAC")
    warning = studio.get_by_text("No one would be able to sign in with Discord", exact=True)
    expect(owner).to_be_enabled()
    expect(owner).to_be_checked()
    expect(save).to_be_disabled()
    owner.click()
    expect(warning).to_be_visible()
    expect(save).to_be_disabled()
    role.click()
    expect(warning).not_to_be_visible()
    expect(save).to_be_enabled()
    studio.get_by_role("button", name="Reset", exact=True).click()
    expect(role).not_to_be_checked()
    expect(save).to_be_disabled()
    check(owner.is_checked(), "Settings blocks lockout and resets both access changes without saving")


def events_studio(page):
    studio = page.get_by_test_id("events-workbench")

    def button(name, scope=studio):
        return scope.get_by_role("button", name=name, exact=True)

    def step(name):
        studio.locator('[aria-label="Studio workflow step"] button').filter(has_text=name).click()

    def choose(field, name):
        studio.locator("#event-" + field).click()
        page.get_by_role("option").filter(has_text=name).first.click()

    expect(button("Create source")).to_be_enabled()
    studio.locator("[data-slot=toggle-group-item]").filter(has_text="JSON feed").click()
    studio.locator("#event-source-name").fill("Synthetic JSON")
    choose("source-channel", "qa-announcements")
    button("Create source").click()
    group = studio.get_by_role("group", name="Synthetic JSON", exact=True)
    expect(button("Enable", group)).to_be_enabled()
    check(group.locator("button[aria-pressed]").is_disabled(), "new source starts paused")
    button("Enable", group).click()
    expect(group.locator("button[aria-pressed]")).to_have_attribute("aria-pressed", "true")
    button("Advanced payload (JSON / ICS data)").click()
    draft = {
        "title": "Studio rehearsal", "description": "Synthetic studio exercise",
        "starts_at": "2099-07-10T18:00:00Z", "ends_at": "2099-07-10T19:00:00Z",
        "location": "Fixture", "metadata": {"timezone": "Europe/London"},
    }
    studio.locator("#event-feed-payload").fill(json.dumps({"events": [draft]}))
    step("Schedule")
    expect(studio.locator("#event-announcement-channel")).to_contain_text("qa-announcements")
    choose("announcement-channel", "general")
    studio.locator("#event-posting-identity").fill("QA host")
    step("Test / Publish")
    expect(button("Store event")).to_be_enabled()
    queue = button("Queue test announcement")
    check(queue.is_disabled(), "an unsaved event cannot be queued")
    publish_controls(page, queue)
    button("Store event").click()
    expect(studio.get_by_text("Feed ingested", exact=True)).to_be_visible()
    expect(queue).to_be_enabled()
    selected = studio.locator("tbody tr[data-state=selected]")
    check(selected.count() == 1, "one saved event is selected")
    check_record_layout(page, "recent-events", ["Queue test"])
    queue.click()
    expect(studio.get_by_text("Announcement queued", exact=True)).to_be_visible()
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        status, body = api(page, "webhook-deliveries?guild_id=" + GUILD)
        if status == 200 and body["deliveries"] and body["deliveries"][0]["status"] == "dry_run":
            break
        page.wait_for_timeout(250)
    else:
        raise TimeoutError("No completed Test receipt")
    receipt, = body["deliveries"]
    check(receipt["dry_run"] and receipt["discord_message_id"] is None
          and receipt["module_key"] == "events" and receipt["channel_id"] == "500000000000000002",
          "worker completed one dry run at the selected destination")
    # Both data sources can finish loading in either order. A shared React key
    # used to leave an extra Loading indicator behind after a refresh.
    indicators = studio.get_by_role("list", name="Discord delivery checks").get_by_role("listitem")
    expect(indicators).to_have_text(["Signed in", "Sources · Loaded", "Events · Loaded"])
    print("Dashboard passed: exactly one current status per Events data source", flush=True)
    step("Source")
    button("Pause", group).click()
    expect(button("Enable", group)).to_be_enabled()
    step("Test / Publish")
    check(queue.is_disabled() and selected.count() == 0, "pausing clears the queued selection")


def check_tabs(page, label):
    strip = page.locator(".owner-flow-list")
    expect(strip).to_be_visible()
    check(strip.evaluate("""
        list => {
            const rect = list.getBoundingClientRect();
            const active = list.querySelector('[role=tab][aria-selected=true]');
            if (!active || list.scrollHeight > list.clientHeight + 1) return false;
            const tab = active.getBoundingClientRect();
            const line = getComputedStyle(active, "::after");
            return tab.top >= rect.top - 1 && tab.bottom <= rect.bottom + 1
                && tab.height >= (innerWidth <= 900 ? 44 : 36)
                && parseFloat(line.height) > 0 && tab.bottom - parseFloat(line.bottom) <= rect.bottom + 1;
        }
    """), f"{label} tab and active underline fit the tab strip")


def check_navigation(page, origin):
    page.goto(origin + "/admin", wait_until="domcontentloaded")
    desktop = page.get_by_role("navigation", name="Primary admin navigation")
    expect(desktop.locator("[aria-current]")).to_have_text("Overview")
    check_page_title(page)
    skip = page.get_by_role("link", name="Skip to main content")
    page.keyboard.press("Tab")
    expect(skip).to_be_focused()
    page.keyboard.press("Enter")
    expect(page.locator("main")).to_be_focused()
    review = page.get_by_role("link", name="Review checks", exact=True)
    review.focus()
    check(review.evaluate("""el => {
        const style = getComputedStyle(el);
        return el.matches(':focus-visible') && style.outlineStyle === "solid"
            && parseFloat(style.outlineWidth) >= 2;
    }"""), "review action has a visible keyboard focus ring")
    review.press("Enter")
    expect(page.locator("#launch-checks")).to_be_in_viewport()
    print("Dashboard passed: keyboard skip link and review action reach their destinations", flush=True)

    quick_search = page.get_by_role("button", name="Find a module")
    quick_search.click()
    expect(page.get_by_role("dialog").get_by_role("combobox")).to_be_focused()
    page.keyboard.press("Control+k")
    expect(page.get_by_role("dialog")).to_have_count(0)
    expect(quick_search).to_be_focused()
    print("Dashboard passed: shortcut closes quick search without opening another dialog", flush=True)

    page.keyboard.press("Control+k")
    search = page.get_by_role("dialog").get_by_role("combobox")
    expect(search).to_be_focused()
    search.fill("/studio")
    selected = page.get_by_role("option", selected=True)
    expect(selected).to_contain_text("Server Readiness")
    search.press("ArrowDown")
    expect(selected).to_contain_text("Welcome Studio")
    search.press("Enter")
    page.wait_for_url("**/admin/onboarding/studio")
    expect(page.locator("main h1")).to_have_text("Welcome Studio")
    expect(page.locator("#studio-task")).to_have_text("Welcome members")
    breadcrumb = page.get_by_role("navigation", name="Breadcrumb")
    expect(breadcrumb.locator("[aria-current]")).to_have_text("Welcome Studio")
    expect(desktop.locator("[aria-current]")).to_have_text("Welcome Studio")
    print("Dashboard passed: Enter opens the highlighted result with one Studio suffix", flush=True)

    original = page.viewport_size
    try:
        page.goto(origin + "/admin", wait_until="domcontentloaded")
        actions = review.locator("..").get_by_role("link")
        expect(actions).to_have_count(2)
        page.set_viewport_size({"width": 1280, "height": 800})
        expect(desktop.get_by_role("link", name="Settings", exact=True)).to_be_visible()
        check(desktop.evaluate("""nav => {
            const bounds = nav.getBoundingClientRect();
            return [...nav.querySelectorAll("a")].every(link => {
                const rect = link.getBoundingClientRect();
                const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
                return rect.top >= bounds.top && rect.bottom <= bounds.bottom && link.contains(hit);
            });
        }"""), "laptop navigation keeps Settings and all other links above the account footer")
        mobile = page.get_by_role("navigation", name="Primary mobile navigation")
        for width in (320, 390):
            page.set_viewport_size({"width": width, "height": 844})
            check(mobile.locator("a").evaluate_all("""links => links.length === 5 &&
                links.every((link, index) => {
                    const rect = link.getBoundingClientRect();
                    const label = link.querySelector("span").getBoundingClientRect();
                    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
                    return rect.left >= 0 && rect.right <= innerWidth && rect.bottom <= innerHeight
                        && rect.width >= 44 && rect.height >= 44 && link.contains(hit)
                        && label.left >= rect.left - 1 && label.right <= rect.right + 1
                        && (!index || links[index - 1].getBoundingClientRect().right <= rect.left + 1);
                })"""), f"all dock labels and tap targets fit without overlap at {width}px")
            check(actions.evaluate_all("""links => {
                const [first, last] = links.map(link => link.getBoundingClientRect());
                return first.right <= last.left && first.top === last.top
                    && first.width >= 44 && last.width >= 44
                    && first.height === last.height && first.height >= 44
                    && first.left >= 0 && last.right <= innerWidth
                    && links.every(link => link.scrollWidth <= link.clientWidth + 1);
            }"""), f"both overview actions fit in one row at {width}px")

        page.goto(origin + "/admin/onboarding", wait_until="domcontentloaded")
        expect(mobile.locator("[aria-current]")).to_have_text("Modules")
        check(mobile.locator("a").evaluate_all(
            "links => links.length === 5 && links.every(el => el.offsetHeight >= 44 && el.offsetWidth >= 44)"
        ), "mobile navigation has a current section and five full-size targets")
        trigger = page.get_by_role("button", name="Search modules", exact=True)
        trigger.dispatch_event("pointerdown", {"pointerType": "touch"})
        trigger.dispatch_event("click")
        expect(page.get_by_role("dialog").get_by_role("heading", name="Server Navigation")).to_be_focused()
        search.click()
        expect(search).to_be_focused()
        print("Dashboard passed: touch menu waits for an explicit search tap", flush=True)
        search.fill("unmatched fixture query")
        expect(page.get_by_text("No results.", exact=False)).to_be_visible()
        search.press("Escape")
        expect(trigger).to_be_focused()
        page.keyboard.press("Control+k")
        expect(search).to_be_focused()
        expect(search).to_have_value("")
        search.fill("Analytics")
        page.get_by_role("option", name="Analytics", exact=True).click()
        page.wait_for_url("**/admin/analytics")
        expect(mobile.locator("[aria-current]")).to_have_text("Settings")
        print("Dashboard passed: search restores focus, clears the query and opens Analytics on mobile", flush=True)
    finally:
        page.set_viewport_size(original)


def check_dashboard(page, origin):
    page.goto(origin + "/admin/publishing", wait_until="domcontentloaded")
    mode = page.get_by_label("Discord publishing mode")
    expect(mode.get_by_text("Live Discord", exact=True)).to_be_disabled()
    expect(mode.get_by_text("Preview only", exact=True)).to_have_attribute("data-state", "on")
    account = page.get_by_test_id("account-menu")
    expect(account).to_have_accessible_name("Account menu for fixture")
    account.click()
    menu = page.get_by_role("menu")
    expect(menu.get_by_text("Owner · Developer session", exact=True)).to_be_visible()
    expect(menu.get_by_text("fixture", exact=True)).to_be_visible()
    page.keyboard.press("Escape")

    page.goto(origin + "/admin", wait_until="domcontentloaded")
    status, overview = api(page, "admin/overview?guild_id=" + GUILD)
    bars = page.get_by_role("progressbar", name="Launch checks passed")
    expect(bars.first).to_be_visible()
    gates = overview["launchGates"]
    score = int(100 * sum(g["state"] == "ok" for g in gates) / len(gates) + 0.5)
    check(status == 200 and all(b.get_attribute("aria-valuenow") == str(score) for b in bars.all()),
          "launch indicators match Rust checks")
    tile = page.get_by_label("TJARVIS readiness").locator("small").filter(has_text="Module checks")
    modules = overview["moduleSignals"]
    passed = sum(m["state"] == "ok" for m in modules)
    expect(tile.locator("..").locator("b")).to_have_text(f"{passed}/{len(modules)}")
    ready_routes = {"/admin/guide", "/admin/guilds", "/admin/channels", "/admin/doctor"}
    reported = [gate for gate in gates if gate["href"] in ready_routes]
    count = sum(gate["state"] == "ok" for gate in reported)
    flow = page.locator(".flow-panel:visible")
    check_tabs(page, "desktop workflow")
    expect(flow.locator(".flow-readiness")).to_contain_text(
        f"{count} of {len(reported)} reported checks passed"
    )
    print("Dashboard passed: module totals and flow checks match Rust", flush=True)
    check(flow.locator(".task-row-card").evaluate_all("""
        cards => cards.length > 0 && cards.every(card => {
            const icon = card.querySelector('.module-icon').getBoundingClientRect();
            const badge = card.querySelector('[data-slot=card-action]').getBoundingClientRect();
            return icon.right <= badge.left || icon.bottom <= badge.top;
        })
    """), "task badges do not overlap their icons")
    check(page.get_by_label("TJARVIS readiness").locator("b").evaluate_all(r"""
        metrics => metrics.length > 0 && metrics.every(metric => {
            const node = metric.firstChild;
            const range = document.createRange();
            return Array.from(node.textContent.matchAll(/\S+/g)).every(word => {
                range.setStart(node, word.index);
                range.setEnd(node, word.index + word[0].length);
                return range.getClientRects().length === 1;
            });
        })
    """), "metric values never wrap in the middle of a word")

    page.goto(origin + "/admin/events", wait_until="domcontentloaded")
    events = next(item for item in overview["workflows"] if item["href"] == "/admin/events")
    expect(page.locator(".studio-command-card .flow-readiness")).to_have_text(events["metric"])
    print("Dashboard passed: Events overview displays the reported metric", flush=True)
    check_tabs(page, "desktop Events")

    page.goto(origin + "/admin/logs", wait_until="domcontentloaded")
    check_page_title(page)
    audit = page.get_by_label("Audit entries", exact=True)
    expect(audit.locator("tbody tr").first).to_be_visible()
    status, body = api(page, f"logs?guild_id={GUILD}&limit=100&summary=true")
    logs = body["logs"]
    keys = {"id", "guild_id", "module_key", "action", "created_at"}
    check(status == 200 and all(set(row) == keys and row["guild_id"] == GUILD for row in logs),
          "guild audit summary contains only the five public fields")
    actions = audit.locator("tbody tr td:first-child > span:first-child")
    check(actions.all_inner_texts() == [row["action"] for row in logs],
          "rendered rows match persisted audit entries")
    audit.get_by_role("searchbox").fill("events source")
    expected = sum("events" in row["action"] and "source" in row["action"] for row in logs)
    expect(audit.locator("tbody tr")).to_have_count(expected)
    check(0 < expected < len(logs), "search filters persisted events")

    page.goto(origin + "/admin/analytics", wait_until="domcontentloaded")
    check_page_title(page)
    counts = page.get_by_label("Activity totals", exact=True).locator("[data-slot=card-content] > div")
    expected = [len(logs), len({row["action"] for row in logs}),
                len({row["module_key"] for row in logs if row["module_key"]})]
    expect(counts).to_have_text([str(n) for n in expected])


def translation_editor(page, origin):
    # Exercise real group creation, Test fan-out, editing and persistence. Only
    # provider health and the changing channel inventory are simulated here.
    channels = {"de": "500000000000000003", "en": "500000000000000001", "fr": "500000000000000002"}
    status, saved = api(page, "translation/groups", {
        "guild_id": GUILD, "name": "Recovery fixture",
        "channels": [{"channel_id": channel, "language": lang} for lang, channel in channels.items()],
    })
    check(status == 201 and len(saved["channels"]) == 3, "Rust stored a three-channel mesh")
    inventory = f"discord/guilds/{GUILD}/channels"
    status, data = api(page, inventory)
    check(status == 200 and len(data["channels"]) == 4, "four cached fixture channels")
    available = [row for row in data["channels"] if row["channel_id"] != channels["de"]]
    inventory_url = origin + "/api/tjarvis/" + inventory
    test_url = origin + "/api/tjarvis/translation/groups/" + saved["group"]["id"] + "/test"
    health = origin + "/api/tjarvis/translation/provider/health"
    page.route(health, lambda route: route.fulfill(json={
        "provider": "Fixture", "status": "ok", "latency_ms": 1,
        "supported_languages": [{"code": lang} for lang in channels],
    }))
    try:
        page.goto(origin + "/admin/translation/studio", wait_until="domcontentloaded")
        studio = page.get_by_test_id("translation-workbench")
        controls = studio.locator("fieldset [role=combobox]")
        create = studio.get_by_role("button", name="Create route", exact=True)
        save = studio.get_by_role("button", name="Save mesh", exact=True)
        test = studio.get_by_role("button", name="Test", exact=True)
        expect(create).to_be_enabled()
        expect(test).to_be_visible()
        check(page.locator("#console-main").evaluate("""async main => {
            await document.fonts.ready;
            const uses = (selector, family) => {
                const el = main.querySelector(selector);
                return el && getComputedStyle(el).fontFamily.split(",")[0].includes(family)
                    && [...document.fonts].some(face => face.status === "loaded" && face.family.includes(family));
            };
            return uses("h1", "Saira Condensed") && uses("#studio-task", "Saira Condensed")
                && uses("#studio-task + p", "Titillium Web")
                && parseFloat(getComputedStyle(main.querySelector("#studio-task")).letterSpacing) > 0;
        }"""), "Translation Mesh loads its local display and text faces")
        check_record_layout(page, "linked-meshes", ["Edit", "Test", "Enable", "Delete"])
        controls.first.click()
        page.get_by_role("option").filter(has_text="qa-mesh").click()
        studio.get_by_role("button", name="Edit", exact=True).click()
        expect(save).to_be_enabled()

        def refresh(outage):
            # The group Test action invalidates the inventory while the editor stays open.
            def inventory_reply(route):
                if outage:
                    route.fulfill(status=503)
                else:
                    route.fulfill(json={"channels": available})

            page.route(inventory_url, inventory_reply, times=1)
            with page.expect_response(test_url) as fanout, page.expect_response(inventory_url) as response:
                test.click()
            receipt = fanout.value.json()
            check(fanout.value.status == 200 and receipt["dry_run"] is True
                  and len(set(receipt["delivery_ids"])) == len(receipt["plans"]) == 2
                  and all(plan["dry_run"] is True for plan in receipt["plans"]),
                  "mesh Test records a separate dry run for both destinations")
            expect(test).to_be_enabled()
            expect(save).to_be_disabled()
            expect(create).to_be_disabled()
            expect(studio.get_by_text("A selected channel is unavailable.", exact=False)).to_be_visible()
            expect(studio.get_by_text("Select a different available channel", exact=False)).to_be_visible()
            check(response.value.status == (503 if outage else 200) and controls.count() == 10
                  and all(control.is_visible() for control in controls.all()),
                  "route and mesh fields stay visible during " + ("inventory outage" if outage else "channel loss"))

        refresh(False)
        refresh(True)
        expect(controls.first).to_contain_text("No cached channels")
        refresh(False)
        replacement = controls.filter(has_text="Select channel")
        expect(replacement).to_have_count(2)
        replacement.last.click()
        page.get_by_role("option").filter(has_text="qa-replacement").click()
        expect(create).to_be_disabled()
        expect(save).to_be_enabled()
        save.click()
        expect(studio.get_by_role("button", name="Create mesh", exact=True)).to_be_enabled()
        status, groups = api(page, "translation/groups?guild_id=" + GUILD)
        group, = groups["groups"]
        expected = {**channels, "de": "500000000000000004"}
        check(status == 200 and group["group"]["id"] == saved["group"]["id"]
              and len(group["channels"]) == 3
              and {row["language"]: row["channel_id"] for row in group["channels"]} == expected,
              "only the explicitly replaced mesh target changed in Rust")
    finally:
        page.unroute(health)
        page.unroute(inventory_url)


def compact_studios(page, origin):
    for route in ["events", "webhooks", "role-panels", "commands", "tickets", "onboarding", "polls"]:
        page.goto(f"{origin}/admin/{route}", wait_until="domcontentloaded")
        footer = page.locator(".studio-command-card .home-card-actions")
        expect(footer.get_by_role("link", name="Run Doctor")).to_be_visible()
        check_tabs(page, f"compact {route}")
        check_page_title(page)
        check(footer.evaluate("""
            footer => {
                const bounds = footer.closest(".studio-command-card").getBoundingClientRect();
                const links = Array.from(footer.querySelectorAll("a"));
                return links.length === 2 && links.every(link => {
                    const rect = link.getBoundingClientRect();
                    return rect.left >= bounds.left && rect.right <= bounds.right &&
                           rect.right <= innerWidth && link.scrollWidth <= link.clientWidth;
                });
            }
        """), f"both {route} actions fit inside the card at 320px")
    page.get_by_role("tab", name="Proof", exact=True).click()
    check_tabs(page, "compact Proof")
    proof = page.locator(".studio-builder-proof")
    expect(proof.get_by_text("Signed in", exact=True)).to_be_visible()
    expect(proof.get_by_text("No Discord post", exact=True)).to_be_visible()
    check(proof.locator("article").evaluate_all("""
        items => items.length === 3 && items.every(item => {
            const text = item.querySelector("div").getBoundingClientRect();
            const badge = item.querySelector('[data-slot="badge"]').getBoundingClientRect();
            const card = item.getBoundingClientRect();
            return badge.left >= card.left && badge.right <= card.right &&
                (text.bottom <= badge.top || text.right <= badge.left);
        })
    """), "studio proof shows session and mode without overlapping text at 320px")

    # A page may fit the viewport even when a fixed-width publishing panel
    # covers the neighbouring tools. Check both columns and their contents.
    for route in ["guilds", "polls", "automod", "settings"]:
        page.goto(f"{origin}/admin/{route}/studio", wait_until="domcontentloaded")
        panels = page.locator(".studio-builder-panel")
        expect(panels).to_have_count(2)
        check(panels.evaluate_all("""
            panels => {
                const [tools, checks] = panels.map(p => p.getBoundingClientRect());
                return tools.bottom <= checks.top && panels.every(panel => {
                    const bounds = panel.getBoundingClientRect();
                    return bounds.left >= 0 && bounds.right <= innerWidth &&
                        panel.scrollWidth <= panel.clientWidth + 1;
                });
            }
        """), f"{route} tools and publishing checks stack without overlap at 320px")


def rust_console(page, backend):
    # The cookie belongs to the same loopback host. Exercise Rust-rendered
    # forms directly, capturing their outgoing intent without a second send.
    def inspect(route):
        if route.request.method == "GET":
            return route.continue_()
        route.fulfill(status=409, json={"error": "Fixture intercepted this submission"})

    def open_section(section):
        page.goto(f"{backend}/admin/{section}?guild_id={GUILD}", wait_until="domcontentloaded")
        expect(page.locator("body")).to_have_attribute("data-tj-write-mode", "test_mode")
        mode = page.locator("[data-publishing-state]:visible")
        expect(mode).to_have_count(1)
        expect(mode).to_have_attribute("data-publishing-state", "test_mode")
        expect(mode).to_have_text("Discord publishing: Test")
        check_page_title(page)

    def submit(button, suffix):
        with page.expect_response(lambda r: r.request.method == "POST" and
                                  urlsplit(r.url).path.endswith(suffix)) as response:
            button.click()
        request = response.value.request
        check(response.value.status == 409 and request.post_data_json.get("dry_run") is True,
              f"Rust console preserves Test mode on {suffix}")

    page.route(backend + "/**", inspect)
    try:
        open_section("events")
        row = page.locator("[data-event-row]").first
        row.locator("[name=remind_at]").fill("2099-07-01T12:00")
        submit(row.locator('[data-tj-action="announce-event"]'), "/announce")
        submit(row.locator('[data-tj-action="create-event-reminder"]'), "/reminders")
        schedule = page.locator('form[data-tj-action="create-scheduled-announcement"]')
        schedule.locator("[name=scheduled_for]").fill("2099-07-01T12:00")
        schedule.locator("[name=content]").fill("Future fixture")
        submit(schedule.locator("button[type=submit]"), "/scheduled-announcements")
        source = page.locator('form[data-tj-action="create-event-source"]')
        source.locator("[name=name]").fill("Fixture source")
        source.locator("[name=feed_payload]").fill('{"events":[]}')
        submit(source.locator("button[type=submit]"), "/events/sources")

        open_section("webhooks")
        submit(page.locator('[data-tj-action="create-webhook"] button[type=submit]'), "/webhooks")
        submit(page.locator('[data-tj-action="check-webhook"]').first, "/check")
        submit(page.locator('[data-tj-action="send-webhook"]').first, "/send")
        open_section("role-panels")
        submit(page.locator('[data-tj-action="publish-role-panel"]').first, "/publish")

        original = page.viewport_size
        try:
            page.set_viewport_size({"width": 320, "height": 720})
            for route in ["overview", "webhooks", "settings"]:
                open_section(route)
                check(page.locator(".audit-list li").evaluate_all("""
                    entries => entries.length > 0 && document.documentElement.scrollWidth <= innerWidth
                        && entries.every(entry => entry.scrollWidth <= entry.clientWidth + 1
                            && entry.getBoundingClientRect().right <= innerWidth)
                """), f"{route} audit details fit at 320px")
        finally:
            page.set_viewport_size(original)
    finally:
        page.unroute(backend + "/**", inspect)


@contextmanager
def isolated_page(browser, origin):
    context = browser.new_context(viewport={"width": 1400, "height": 1000}, service_workers="block",
                                  timezone_id="America/Los_Angeles", reduced_motion="reduce")
    external = []
    errors = []

    def route(intercept):
        if intercept.request.url.startswith(origin + "/"):
            return intercept.continue_()
        external.append(urlsplit(intercept.request.url).hostname)
        intercept.abort()

    context.route("**/*", route)
    page = context.new_page()
    page.set_default_timeout(45_000)
    expect.set_options(timeout=45_000)
    page.on("pageerror", lambda error: errors.append(str(error)))
    try:
        yield page
        check(not errors and not external, "no page errors or external requests")
    finally:
        context.close()


def exercise(browser, origin, backend):
    announcements = []

    def record(request):
        if request.method == "POST" and request.url.startswith(origin + "/") and urlsplit(request.url).path.endswith("/announce"):
            announcements.append(request.post_data_json.get("dry_run"))

    with isolated_page(browser, origin) as page:
        page.on("request", record)
        sign_in(page, origin)
        events_studio(page)
        check(announcements == [True], "one announcement POST explicitly requested Test")
        rust_console(page, backend)
        check_navigation(page, origin)
        check_dashboard(page, origin)
        access_controls(page, origin)
        translation_editor(page, origin)
        page.set_viewport_size({"width": 320, "height": 720})
        compact_studios(page, origin)
        compact = page.get_by_test_id("account-menu-compact")
        expect(compact).to_be_visible()
        expect(compact).to_have_accessible_name("Account menu for fixture")
        bounds = compact.bounding_box()
        check(bounds and bounds["width"] >= 44 and bounds["height"] >= 44
              and bounds["x"] + bounds["width"] <= 320
              and page.evaluate("document.documentElement.scrollWidth <= innerWidth"),
              "account menu is accessible at 320px")
        compact.click()
        menu = page.get_by_role("menu")
        expect(menu).to_be_visible()
        check(menu.get_by_role("menuitem").evaluate_all(
            "items => items.length > 0 && items.every(item => item.offsetHeight >= 44)"
        ), "mobile account actions have 44px touch targets")
        page.get_by_role("menuitem", name="User Settings").click()
        page.wait_for_url("**/admin/user-settings**")
        main = page.locator("main")
        expect(main.get_by_text("Owner · Developer session", exact=True)).to_be_visible()
        main.get_by_test_id("discord-session-logout-button").click()
        page.wait_for_url("**/admin/login**")
        check(not any(c["name"] == "tj_admin_session" for c in page.context.cookies())
              and api(page, "admin/overview?guild_id=" + GUILD)[0] == 401,
              "logout clears cookie and blocks previous access")


@contextmanager
def chromium(env):
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            executable_path=shutil.which("chromium"), env=env, headless=True,
            args=["--disable-background-networking", "--disable-component-update", "--no-first-run"],
        )
        try:
            yield browser
        finally:
            browser.close()


def dashboard_smoke(binaries, work, env, url):
    if not (ADMIN / ".next/BUILD_ID").is_file():
        raise RuntimeError("Run npm run check in apps/admin first")
    with fixture(binaries, work, env, url) as backend, dashboard(work, env, backend) as origin:
        with chromium(env) as browser:
            exercise(browser, origin, backend)
    print("Dashboard, signed session, Rust worker and receipt checks passed", flush=True)
