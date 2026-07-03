# TJARVIS V3 Owner Console Handoff

Date: 2026-07-01

## Current Truth

V3 is the active rebuild. The host runtime is `/home/terry/tjarvis-v3-rust`, the daemon is on `127.0.0.1:8787`, and global write mode is intentionally `dry_run`.

Active host state remains V3-only:

- `/home/terry/tjarvis-v3-rust`
- `tjarvis-v3-postgres-1`
- `tjarvis-v3-libretranslate-1`
- `tjarvis-v3_postgres_data`
- `tjarvis-v3_tjarvis_private`

Do not reuse V1/V2 runtime paths, containers, volumes, or secrets.

## Completed In This Slice

- Added durable recurring event series storage:
  - `event_series`
  - `event_series_occurrences`
- Added timezone-aware recurring materialization with `chrono-tz`.
- Added `events.series.materialize` worker support.
- Recurring series now materialize scheduled announcement jobs ahead of time and queue a future top-up job while enabled.
- Recurrence supports:
  - weekly
  - biweekly
  - triweekly
  - IANA timezone such as `Europe/London`
  - Monday-Sunday send day
  - local send time such as `00:00`
  - optional end date
  - reminder offsets such as 1, 10, 30, 60 minutes, plus custom minute offsets
- Reminder posts reuse the scheduled announcement pipeline and prefix the Discord payload with a reminder label.
- Added `/api/events/series`:
  - `GET /api/events/series?guild_id=...`
  - `POST /api/events/series`
  - `PATCH /api/events/series/{id}`
- Added the Events owner-console recurring calendar UI:
  - series name
  - channel
  - cadence
  - timezone
  - send day/time
  - start/end date
  - role mention
  - alias
  - avatar URL
  - heading
  - subheading
  - one-line message
  - per-day activity fields for Monday-Sunday
  - reminder presets and custom reminders
- The Discord preview now works from both recurring series and one-shot scheduled announcement forms.
- Preview updates role mention, heading, subheading, one-line message, and per-day activities.
- Event series can be enabled or disabled from the Events page.
- Added an inline favicon to keep browser console health clean.
- Added Discord OAuth admin login support for the owner console:
  - `GET /admin/auth/discord/start`
  - `GET /admin/auth/discord/callback`
  - `GET /admin/auth/logout`
  - `GET /api/admin/session`
- Added `TJARVIS_ADMIN_MODE=discord_rbac`.
- Added signed, HTTP-only admin session cookies.
- Added signed OAuth state cookies with CSRF state checking.
- Added Discord OAuth code exchange, `/users/@me` identity lookup, and bot-token guild-member role lookup.
- Admin sessions are granted when the Discord user is `DISCORD_OWNER_USER_ID` with owner bypass enabled, or when the user's guild roles match the saved `admin.rbac` role policy.
- In `discord_rbac` mode, admin page reads, `/api/status`, `/api/doctor`, and protected admin writes require a Discord admin session.
- Shared-secret admin writes remain available for the existing `tailscale_only` mode, but are not a fallback in `discord_rbac`.

## Already In Place And Re-verified

- Onboarding welcome/arrival and goodbye/departure rules can be created from the web UI.
- Onboarding rules already support channel selection, alias, and avatar URL.
- Onboarding auto-role rules and dry-run assignment receipts exist.
- Discord roles are pulled during guild/channel sync and exposed through `/api/discord/guilds/{guild_id}/roles`.
- `/admin/setup?guild_id=...` uses cached Discord roles for Frontend RBAC role-policy selection.
- `/admin/setup?guild_id=...` role-policy selections now feed real Discord-login enforcement when `TJARVIS_ADMIN_MODE=discord_rbac`.
- Events one-shot announcements already support channel, alias/avatar, role mention, heading, subheading, one-line copy, activity list, and Discord-style preview.

## Verification

Remote Rust gates passed:

```bash
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Targeted recurrence tests passed in `tjarvis_jobs`:

- Europe/London local midnight materializes to the correct UTC time during summer time.
- Biweekly recurrence skips correctly.
- Reminder offsets are sorted, deduped, and bounded.
- Reminder payloads preserve safe role allowed-mentions.

Rendered QA:

- Browser plugin backend was unavailable, so Playwright with system Chrome was used.
- `/admin/events?guild_id=1521789484956516402` rendered on desktop `1280x760` and mobile `390x844`.
- No relevant console warnings/errors after favicon fix.
- No horizontal page overflow on desktop or mobile.
- Discord preview updated after filling heading, subheading, one-line copy, Monday/Wednesday activities, and the cached `TJARVIS V3` role mention.
- Isolated `discord_rbac` server rendered the Discord login page on desktop `1280x760` and mobile `390x844`.
- Login page QA confirmed no raw SVG text, no console warnings/errors on the Tjarvis page, no horizontal overflow, and clean desktop/mobile screenshots.
- Clicking "Continue with Discord" redirected to `https://discord.com/oauth2/authorize` with `scope=identify`, a signed `state`, and the configured callback URI.
- `tj_admin_oauth_state` was set as an HTTP-only `SameSite=Lax` cookie.
- Unauthenticated `discord_rbac` checks returned `401 Discord admin session required` for `/api/status`, `/api/doctor`, and protected RBAC writes.

Runtime:

- Migration `20260701000500_event_series.sql` applied on the host.
- Daemon restarted through `scripts/live-smoke-control.sh disarm`.
- `/ready` returned ready after restart.

## Known Incomplete Work

RBAC implementation is now in place, but a real Discord login callback still needs to be proven with the production V3 Discord application's real OAuth client secret and registered redirect URL.

Before flipping the admin console to `discord_rbac`, configure:

- `DISCORD_CLIENT_SECRET`
- `TJARVIS_ADMIN_SESSION_SECRET` with at least 32 characters
- `TJARVIS_ADMIN_MODE=discord_rbac`
- Discord Developer Portal redirect URI: `<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback`

Session role membership is checked at Discord login/session creation. If Discord roles change while a user already has a valid session, make them sign out or wait for `TJARVIS_ADMIN_SESSION_TTL_SECONDS` to expire.

Live Discord proof is also still intentionally pending:

- `/tjarvis status` and `/tjarvis doctor` should be run manually in the test server.
- Live Translation Mesh proof still requires arming live mode, active target-channel webhook, `/tjarvis live`, a human test message, and receipt inspection.
- Event series materialization is queued and dry-run-safe, but a real live recurring Discord post should only be proven after live webhook gates are intentionally armed.

## Operator Notes

Use the V3 test guild id:

```text
1521789484956516402
```

The value `1521789485925531659` is the `#general` channel id, not the guild id.

Useful commands:

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- discord live-smoke-preflight
cargo run -p tjarvisctl -- discord guilds
cargo run -p tjarvisctl -- discord channels sync --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels list --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels doctor --guild 1521789484956516402
```

Events page:

```text
http://127.0.0.1:8787/admin/events?guild_id=1521789484956516402
```

Setup/RBAC page:

```text
http://127.0.0.1:8787/admin/setup?guild_id=1521789484956516402
```

Keep `TJARVIS_WRITE_MODE=dry_run` until the live-smoke sequence is intentionally chosen.
