# Runbook

For development or review, start with [isolated validation](ISOLATED_VALIDATION.md). Those checks create a disposable database and use synthetic Discord data. They require no access to an operational host.

## Environment

Create a real `.env` from `.env.example` and fill only new V3 secrets.

For the live Discord + Translation Mesh milestone, prefer the safe setup helper:

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- setup discord-env
```

From the Mac workspace, this opens the same remote setup flow in Terminal so the token is typed locally with hidden input:

```bash
cd /Users/terry/tjarvis-v3-rust
scripts/open-discord-setup-terminal.sh
```

This validates a new V3 bot token through Discord REST, writes `.env` with `0600` permissions, backs up any existing `.env` without printing it, keeps write mode at `dry_run`, and prints the test-server invite URL. See `docs/DISCORD_SETUP.md`.

## Legacy State

V3 is the only active TJARVIS deployment on the host. Pre-V3 material has been retired into `/home/terry/legacy-archive/tjarvis-pre-v3-20260701T040920Z`; do not read or reuse legacy `.env` files or old app code.

Expected active host state:

```bash
find /home/terry -maxdepth 1 -name "*tjarvis*" -print
docker compose ls
docker ps -a --format "{{.Names}} {{.Image}} {{.Status}}"
docker volume ls --format "{{.Name}}"
docker network ls --format "{{.Name}}"
```

The active TJARVIS path should be `/home/terry/tjarvis-v3-rust`. The active Compose project should be `tjarvis-v3`, with only the V3 Postgres/LibreTranslate containers, `tjarvis-v3_postgres_data` volume, and `tjarvis-v3_tjarvis_private` network.

## Database

```bash
cd /home/terry/tjarvis-v3-rust
docker compose -f deploy/docker-compose.yml --env-file .env up -d postgres
cargo run -p tjarvisctl -- db migrate
cargo run -p tjarvisctl -- db check
```

## Daemon

```bash
cargo run -p tjarvisd
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/ready
```

For a manual Discord slash-command smoke in the test server, keep the host daemon running in the background:

```bash
cd /home/terry/tjarvis-v3-rust
cargo build -p tjarvisd
nohup env RUST_LOG=info ./target/debug/tjarvisd > /tmp/tjarvisd-v3.log 2>&1 &
curl http://127.0.0.1:8787/ready
```

Stop that manual smoke daemon after testing:

```bash
pkill -x tjarvisd
```

## Doctor And Discord Slash Commands

```bash
cargo run -p tjarvisctl -- doctor
cargo run -p tjarvisctl -- discord live-smoke-checklist
cargo run -p tjarvisctl -- discord live-smoke-preflight
cargo run -p tjarvisctl -- setup discord-env
cargo run -p tjarvisctl -- discord invite-url
curl http://127.0.0.1:8787/api/doctor
curl http://127.0.0.1:8787/api/status
```

Before starting the Discord gateway for live bot verification, set only new V3 values for `DISCORD_TOKEN`, `DISCORD_APPLICATION_ID`, `DISCORD_DEV_GUILD_ID`, and `DISCORD_OWNER_USER_ID`. `DISCORD_DEV_GUILD_ID` is the guild where V3 registers the initial slash command catalog during gateway startup.

After `DISCORD_APPLICATION_ID` is set, `tjarvisctl discord invite-url` prints the OAuth2 URL for adding the V3 bot to the test server with `bot` and `applications.commands` scopes. When `DISCORD_TOKEN` and `DISCORD_DEV_GUILD_ID` are also set, Doctor performs Discord REST preflight checks for token validity, dev-guild access, and registered dev-guild command count without printing the token.

The initial slash command catalog contains `/tjarvis status`, `/tjarvis doctor`, `/tjarvis dryrun`, `/tjarvis live`, `/tjarvis modules`, `/tjarvis backup`, `/translation test`, `/translation route list|enable|disable`, `/translation group list|enable|disable`, `/events status`, `/automod status`, and `/mod case`.

Doctor expects numeric Discord snowflakes for application, dev guild, and owner ids. It also reports privileged-intent feature gates, bot invite permission reminders, the initial command catalog count, admin secret hygiene, and backup directory writability.

`tjarvisctl discord live-smoke-preflight` is the safe bridge command before credentialed testing. It reports database readiness, LibreTranslate health, Doctor summary, Discord config presence, invite URL readiness, channel cache counts, and the next required action.

`tjarvisctl discord live-smoke-checklist` prints the ordered credentialed smoke sequence so the test-server path can be followed from SSH without opening docs.

Discord REST reports registered slash commands at the top-level command boundary. The V3 catalog has 16 command paths exposed through five top-level guild commands: `/tjarvis`, `/translation`, `/events`, `/automod`, and `/mod`.

## Discord Channel Census

After the new V3 bot is invited to the test server:

```bash
cargo run -p tjarvisctl -- discord guilds
cargo run -p tjarvisctl -- discord channels sync --guild "$DISCORD_DEV_GUILD_ID"
cargo run -p tjarvisctl -- discord channels list --guild "$DISCORD_DEV_GUILD_ID"
cargo run -p tjarvisctl -- discord channels doctor --guild "$DISCORD_DEV_GUILD_ID"
```

Channel sync also refreshes the cached guild roles used by the owner console and Frontend RBAC selector. Role cache is exposed through:

```bash
curl http://127.0.0.1:8787/api/discord/guilds/<guild-id>/roles
```

The HTTP API exposes the cached channel census for the admin console:

```bash
curl http://127.0.0.1:8787/api/discord/guilds
curl http://127.0.0.1:8787/api/discord/guilds/<guild-id>/channels
curl http://127.0.0.1:8787/api/discord/guilds/<guild-id>/channels/<channel-id>
curl http://127.0.0.1:8787/api/discord/guilds/<guild-id>/channels/<channel-id>/doctor
curl "http://127.0.0.1:8787/api/translation/mesh/doctor?guild_id=<guild-id>"

curl -X POST http://127.0.0.1:8787/api/discord/guilds/<guild-id>/channels/sync \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"
```

Channel sync stores only channels Discord exposes to the bot. If a private channel is missing, grant View Channel to the TJARVIS role at the server, category, or channel level, then sync again.

Translation route/group mutations refresh channel summary fields in `channels_cache`, so `/admin/channels` shows language, enabled state, mesh count, and single-route count after mesh setup changes. The mesh Doctor reports enabled mesh/single-route overlaps before live fanout.

## Discord Admin Login And RBAC

Default local/private operation can stay on:

```bash
TJARVIS_ADMIN_MODE=tailscale_only
```

For Discord login, Rust requires `DISCORD_TOKEN`, `DISCORD_APPLICATION_ID`, `DISCORD_OWNER_USER_ID` and the settings below. Select the server at login or configure `DISCORD_DEV_GUILD_ID`. Set `TJARVIS_PUBLIC_BASE_URL` to the dashboard's HTTPS origin.

```bash
TJARVIS_ADMIN_MODE=discord_rbac
DISCORD_CLIENT_SECRET=<from Discord Developer Portal OAuth2 page>
TJARVIS_ADMIN_SESSION_SECRET=<random 32+ character secret>
TJARVIS_ADMIN_SESSION_TTL_SECONDS=86400
```

From Termius on the Ubuntu server, the guided helper is:

```bash
cd /home/terry/tjarvis-v3-rust
scripts/setup-admin-rbac-oauth.sh
```

It prints the redirect URI, reads `DISCORD_CLIENT_SECRET` with hidden input, lets you paste or generate `TJARVIS_ADMIN_SESSION_SECRET`, sets `TJARVIS_ADMIN_MODE=discord_rbac`, refreshes the current guild channel/role cache, validates config, and restarts the daemon in dry-run mode.

In Discord Developer Portal, add this OAuth2 redirect URI:

```text
<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback
```

The login flow uses Discord OAuth `identify` to learn the browser user's Discord id, then the V3 bot token calls Discord's guild-member endpoint to read that user's active role ids in the selected guild. The saved `/admin/setup` RBAC policy decides whether the session is granted:

- `DISCORD_OWNER_USER_ID` can enter when owner bypass is enabled.
- Any explicitly selected guild role can enter. The implicit `@everyone` role is excluded. Turning off owner bypass requires a selected, synced, non-deleted role.
- Rust checks the current policy against the signed role claims on each request. The cookie binds the guild and the audit actor. Instance backups require the owner in this mode.
- If a user's Discord roles change after login, have them sign out or wait for `TJARVIS_ADMIN_SESSION_TTL_SECONDS` to expire so the role check refreshes.

Relevant routes:

```text
/admin/auth/discord/start
/admin/auth/discord/callback
/admin/auth/logout
/api/admin/session
```

In `discord_rbac`, protected data reads and mutations require a signed session. `/health`, `/ready` and `/api/admin/session` remain public probes. OAuth establishment and the optional developer form use separate auth routes. Developer login is disabled by default and remains unavailable in production. In an isolated development or test environment only, explicitly enable it as described in the README; the configured synthetic guild and current credentials are rechecked for every developer session.

The HTTP examples below assume `tailscale_only`. Only a daemon bound to loopback receiving a read without `x-forwarded-host` permits protected reads without the configured shared secret. Compose binds Rust to `0.0.0.0` inside the container and publishes the port on host loopback. For Compose, add `-H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"` to all protected GET examples too. Every mutation requires authentication.

## Publishing and receipts

The daemon setting `TJARVIS_WRITE_MODE` and the guild setting `runtime.write_mode` must both explicitly be `live`. Missing or malformed guild values keep the guild in Test mode. A global Test switch rejects new Live preferences. Clear stale requests through the Publishing page. Check the effective mode at `GET /api/admin/write-mode?guild_id=<guild>`. Doctor, module, identity and destination checks still apply.

Use `dry_run: true` for a test on webhook create, check or send, event announcement and role panel publish. A client cannot raise either switch. For activity lists, `GET /api/logs?summary=true&guild_id=<guild>` omits detailed audit metadata. For delivery proof, use `GET /api/webhook-deliveries?guild_id=<guild>&module_key=<module>`. Rust applies both filters before the limit.

Check the final receipt before retrying a delivery. A webhook POST with no reliable acknowledgement may have reached its destination. If the response metadata flags `details.reconciliation_required`, inspect the destination first. Re-enqueue the receipt only if it is safe to send again. Do not interpret a successful worker tick as a Discord acknowledgement.

## Frontend Framework And Design

The built-in Leptos SSR frontend is served by the Axum daemon. An optional [Next frontend](NEXT_ADMIN_FRONTEND.md) can serve the same console routes while Rust retains API and session ownership.

Use targeted Leptos hydration/islands later only where a control needs richer client state. Dioxus is deferred unless V3 later needs a native desktop/mobile app.

Reference: `docs/FRONTEND_FRAMEWORK_DECISION_2026-07-01.md`.

## Admin UI And Logs

```bash
curl http://127.0.0.1:8787/admin
curl "http://127.0.0.1:8787/admin/setup?guild_id=<guild-id>"
curl http://127.0.0.1:8787/admin/guilds
curl "http://127.0.0.1:8787/admin/channels?guild_id=<guild-id>"
curl "http://127.0.0.1:8787/admin/channels?guild_id=<guild-id>&channel_id=<channel-id>"
curl "http://127.0.0.1:8787/admin/translation?guild_id=<guild-id>"
curl "http://127.0.0.1:8787/admin/events?guild_id=<guild-id>"
curl "http://127.0.0.1:8787/admin/onboarding?guild_id=<guild-id>"
curl http://127.0.0.1:8787/admin/doctor
curl "http://127.0.0.1:8787/api/logs?guild_id=<guild>&limit=25"
```

In `discord_rbac` mode, the signed browser session gates page and API access. The Guilds and Channels pages read from the PostgreSQL Discord cache. Run channel sync after changing Discord permissions.

The admin shell currently has the V3 visual pass: animated TJARVIS V3 mark, icon navigation, dark glass shell, flatter data panels, modern font stack, safe-area mobile app bar, accessible module drawer, bottom navigation, 44px touch targets, contained tables/forms, and reduced-motion handling.

The latest static-render browser QA covered 25 owner-console routes across `320x568`, `375x812`, `390x844`, `430x932`, `768x1024`, `1024x768`, `1280x720`, `1440x1000`, `1920x1080`, and `2560x1440`. Passing criteria were zero console warnings/errors, zero horizontal overflow, a maximum mobile app-bar height of 57px, and minimum mobile target height of 44px. In live `discord_rbac` mode, unauthenticated admin pages should route to the Discord-login page while `/ready` and `/health` remain public.

`/admin/setup?guild_id=<guild-id>` includes Frontend RBAC role selection backed by cached Discord roles. In `discord_rbac` mode those selected roles gate page/API access after Discord login.

## Events And Onboarding Console

The following forms and session storage behavior describe the built-in Leptos console in shared-secret mode. The Next frontend uses a signed session in `discord_rbac` and opens Events Studio at `/admin/events/studio`.

Use `/admin/events?guild_id=<guild-id>` to create JSON/ICS event sources, choose default announcement channels, give event posts a webhook alias/avatar, add an optional role mention, compose heading/subheading/one-line/activity-list copy, preview the Discord-style post, enqueue source ingest, schedule announcement posts, create per-event reminders, and queue immediate event announcements.

The same Events page now has a Recurring Calendar form for weekly, biweekly, and triweekly schedules. A recurring series stores channel, cadence, IANA timezone, Monday-Sunday send day, local send time, optional end date, role mention, alias/avatar, heading, subheading, one-line copy, Monday-Sunday activity fields, and reminder offsets. The `events.series.materialize` worker turns enabled series into scheduled announcement and reminder jobs ahead of time and queues a future top-up job while the series stays enabled.

Use `/admin/onboarding?guild_id=<guild-id>` to create welcome/arrival and departure/goodbye rules, choose the output channel, set each rule's webhook alias/avatar, create auto-role rules, enable or disable rules, inspect auto-role assignment receipts, and dry-run preview the rendered message.

The browser stores the admin secret only in session storage for write calls. Alias fields become webhook `username` overrides, and avatar URL fields become webhook `avatar_url` overrides. They do not create extra Discord bots.

Manual event announcements, scheduled announcements and event reminders can send through the latest active webhook for the selected channel. With both Live switches armed, HTTP setup can create a channel webhook if none exists. Dispatch checks the current gates and falls back to a test receipt if the sender is missing or writes are disarmed. Manual posts and reminders record outcomes in `event_posts` and `event_reminders` after `webhook.delivery` finishes.

Onboarding auto-role rules queue `onboarding.autorole.assign` jobs. Explicit test receipts finish as `dry_run`. A live assignment becomes `blocked` when the write mode, rule, token, Manage Roles permission or role hierarchy check fails.

Event reminder API paths:

```bash
curl "http://127.0.0.1:8787/api/events/series?guild_id=<guild-id>" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"

curl -X POST http://127.0.0.1:8787/api/events/series \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild-id>","channel_id":"<channel-id>","name":"Week Ahead","cadence":"weekly","timezone":"Europe/London","send_weekday":1,"send_time":"00:00","start_date":"2026-07-06","content":{"payload":{"content":"**This Week**\n_Week ahead activities_\nMonday 20:00 - Community night","allowed_mentions":{"parse":[],"users":[],"roles":[],"replied_user":false},"username":"TJARVIS Events"}},"reminder_offsets_minutes":[1,10]}'

curl -X PATCH http://127.0.0.1:8787/api/events/series/<series-id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":false}'

curl -X POST http://127.0.0.1:8787/api/events/<event-id>/reminders \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"channel_id":"<channel-id>","remind_at":"2026-07-01T15:00:00Z","alias":"TJARVIS Events"}'

curl "http://127.0.0.1:8787/api/events/reminders?guild_id=<guild-id>&limit=25" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"
```

## LibreTranslate

```bash
docker compose -f deploy/docker-compose.yml --env-file .env up -d libretranslate
cargo run -p tjarvisctl -- translation languages
cargo run -p tjarvisctl -- translation test --from en --to fr --text "hello"
```

Host-side CLI and `cargo run -p tjarvisd` use `LIBRETRANSLATE_URL=http://127.0.0.1:5000`. The Docker daemon service overrides this to `http://libretranslate:5000` inside the private Compose network.

## Webhooks

Run the CLI examples against an isolated daemon started with `TJARVIS_WRITE_MODE=dry_run`. The CLI delegates create, check and send to the daemon. Setting the CLI process to Test does not disarm a separate daemon.

```bash
cargo run -p tjarvisctl -- webhooks list --guild-id <guild>
cargo run -p tjarvisctl -- webhooks ensure \
  --guild-id <guild> \
  --channel-id <channel> \
  --name "TJARVIS V3 Translation"
cargo run -p tjarvisctl -- webhooks check --id <webhook-id>
cargo run -p tjarvisctl -- webhooks send \
  --id <webhook-id> \
  --content "hello from TJARVIS V3"
```

`webhooks ensure` looks up the active channel webhook in Live mode. In Test mode it reuses the latest channel record of any status, including a disabled one. A reused record alone does not prove readiness.

Equivalent raw HTTP:

```bash
curl -X POST http://127.0.0.1:8787/api/webhooks \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","name":"TJarvis","dry_run":true}'

curl -X POST http://127.0.0.1:8787/api/webhooks/<id>/check \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"dry_run":true}'

curl -X POST http://127.0.0.1:8787/api/webhooks/<id>/send \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"content":"hello from TJarvis","dry_run":true}'
```

Live Discord webhook create, check and send require both Live switches, `DISCORD_TOKEN` and `TJARVIS_WEBHOOK_TOKEN_KEY`. The target channel must pass the cache and permission checks.

Webhook delivery receipts can be inspected and queued for worker processing:

```bash
curl "http://127.0.0.1:8787/api/webhook-deliveries?guild_id=<guild>&limit=25"

curl http://127.0.0.1:8787/api/webhook-deliveries/<delivery-id>

curl -X POST http://127.0.0.1:8787/api/webhook-deliveries/<delivery-id>/enqueue \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'
```

`webhook.delivery` jobs keep dry-run receipts in dry-run mode. Live sends are attempted only when the receipt is live-capable, linked to a stored webhook token, and Doctor live webhook blockers are clear.

## Translation Mesh

Use `/admin/translation?guild_id=<guild-id>` for the owner-console controls, or use the HTTP API directly.

Create a two-channel mesh group:

```bash
cargo run -p tjarvisctl -- translation groups create \
  --guild-id <guild> \
  --name "main mesh" \
  --channel <english-channel>:en \
  --channel <french-channel>:fr

cargo run -p tjarvisctl -- translation groups enable --id <group-id>
cargo run -p tjarvisctl -- translation groups list --guild-id <guild>
cargo run -p tjarvisctl -- translation groups test \
  --id <group-id> \
  --source-channel-id <english-channel>
```

Equivalent raw HTTP:

```bash
curl -X POST http://127.0.0.1:8787/api/translation/groups \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"main mesh","channels":[{"channel_id":"<english-channel>","language":"en"},{"channel_id":"<french-channel>","language":"fr"}]}'

curl -X PATCH http://127.0.0.1:8787/api/translation/groups/<group-id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/translation/groups/<group-id>/test \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"source_channel_id":"<english-channel>"}'
```

Create a single route when you want one-way translation instead of a full mesh:

```bash
curl -X POST http://127.0.0.1:8787/api/translation/routes \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","source_channel_id":"<english-channel>","target_channel_id":"<french-channel>","source_language":"en","target_language":"fr"}'

curl -X PATCH http://127.0.0.1:8787/api/translation/routes/<route-id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/translation/routes/<route-id>/test \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"
```

Before live fanout, run:

```bash
curl "http://127.0.0.1:8787/api/translation/mesh/doctor?guild_id=<guild>"
curl "http://127.0.0.1:8787/api/translation/deliveries?guild_id=<guild>&limit=25"
curl "http://127.0.0.1:8787/api/translation/message-links?guild_id=<guild>&limit=25"
curl "http://127.0.0.1:8787/api/translation/reaction-mirrors?guild_id=<guild>&limit=25"
curl "http://127.0.0.1:8787/api/webhook-deliveries?guild_id=<guild>&limit=25"
cargo run -p tjarvisctl -- translation deliveries --guild-id <guild> --limit 25
cargo run -p tjarvisctl -- translation message-links --guild-id <guild> --limit 25
cargo run -p tjarvisctl -- translation reaction-mirrors --guild-id <guild> --limit 25
```

Gateway message fanout uses LibreTranslate and records both `translation_deliveries` and `webhook_deliveries`. The webhook worker materializes dry-run/blocked/failed/sent outcomes back into the translation receipt; successful live sends also record `message_links` from the original Discord message to the translated webhook message. Translated webhook payloads carry the source author's display name and avatar URL as optional `username`/`avatar_url` overrides while keeping allowed mentions disabled. Inspect `webhook_deliveries.request_metadata.payload.username` and `webhook_deliveries.request_metadata.payload.avatar_url` when checking live-smoke receipts. Replies resolve those links in either direction: when a target-side translated counterpart is known, the translated content is prefixed with a safe Discord message URL and the delivery metadata records source/target reply ids. Reaction add/remove events also resolve `message_links`, record `translation_reaction_mirrors`, and enqueue `translation.reaction_mirror` jobs; those remain dry-run until live gates and Discord credentials are clear. When a reaction is placed on a translated webhook-alias message, V3 resolves that message back to the original root and mirrors to every other translation sibling, so French-to-German and German-to-French reaction propagation is covered instead of only translated-to-original propagation. Fanout remains dry-run unless `TJARVIS_WRITE_MODE=live`, the guild runtime write mode allows live writes, mesh Doctor has no blocking source-channel conflict, and the target channel has an active webhook. With no explicit route/group webhook selected, V3 uses the latest active webhook for the target channel.

Check whether the staged mesh is ready for a live human-message smoke:

```bash
cargo run -p tjarvisctl -- translation live-smoke-readiness \
  --guild-id <guild> \
  --source-channel-id <source-channel> \
  --target-channel-id <target-channel>
```

The readiness command verifies daemon readiness, Doctor blocked count, source/target channel cache permissions, enabled mesh membership, mesh Doctor status, target-channel active webhook state, global `TJARVIS_WRITE_MODE`, and the guild runtime `/tjarvis live` setting. It never flips live mode or sends Discord messages.

After sending the first human message, collect live-smoke evidence:

```bash
cargo run -p tjarvisctl -- translation live-smoke-observe \
  --guild-id <guild> \
  --source-channel-id <source-channel> \
  --target-channel-id <target-channel>
```

The observer summarizes recent matching `translation_deliveries`, target-channel `webhook_deliveries`, translation `message_links`, and `translation_reaction_mirrors`. It reports whether a non-dry-run translation was sent, a translation webhook delivery sent, and a message link was materialized before suggesting reply/reaction smoke.

Retry a failed, blocked, or dry-run translation delivery from the mesh layer:

```bash
cargo run -p tjarvisctl -- translation enqueue-delivery \
  --id <translation-delivery-id> \
  --actor-user-id <admin-user>

curl -X POST http://127.0.0.1:8787/api/translation/deliveries/<translation-delivery-id>/enqueue \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'
```

This finds the paired `webhook_deliveries` receipt and queues a new `webhook.delivery` job without re-translating the message. Already queued or already sent translation deliveries are refused to avoid duplicate live sends.

Credentialed test-server smoke:

```bash
cargo run -p tjarvisctl -- setup discord-env
docker compose -f deploy/docker-compose.yml --env-file .env up -d postgres libretranslate
cargo run -p tjarvisd
cargo run -p tjarvisctl -- discord channels sync --guild "$DISCORD_DEV_GUILD_ID"
```

Then create/check target-channel webhooks, enable a minimal route or mesh group, switch live mode only after Doctor is clear, send a human message in the source Discord channel, reply/react after it is translated, and inspect `translation_deliveries`, `webhook_deliveries`, `message_links`, and `translation_reaction_mirrors`. In Discord, translated webhook messages should show the source user's display name/avatar on the webhook message rather than a generic bot identity.

Current V3 test-server smoke mesh:

```text
guild: 1521789484956516402
group: 53bda8a5-314c-43c6-b06d-aaca2bda4873 / v3 smoke mesh
source: #general 1521789485925531659 language=en
target: #clips-and-highlights 1521789485925531660 language=fr
dry-run delivery proof: 7669778c-346b-4cad-904f-45f9baab1428
```

Live output is still intentionally locked. The remaining live smoke sequence is:

```bash
# after `/tjarvis status` and `/tjarvis doctor` pass in Discord
# 1. arm live writes and ensure/check the active Discord webhook
scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3

# 2. confirm the readiness command now only asks for /tjarvis live
scripts/live-smoke-control.sh status

# 3. run `/tjarvis live` in the V3 test server
# 4. send a human message in #general and inspect receipts
```

To return the host daemon to global dry-run mode:

```bash
scripts/live-smoke-control.sh disarm
```

If `/tjarvis live` was used in Discord, also run `/tjarvis dryrun` in the V3 test server.

Current readiness command:

```bash
cargo run -p tjarvisctl -- translation live-smoke-readiness \
  --guild-id 1521789484956516402 \
  --source-channel-id 1521789485925531659 \
  --target-channel-id 1521789485925531660
```

Current observer command:

```bash
cargo run -p tjarvisctl -- translation live-smoke-observe \
  --guild-id 1521789484956516402 \
  --source-channel-id 1521789485925531659 \
  --target-channel-id 1521789485925531660
```

## Scheduled Announcements

Use an isolated daemon in Test mode through dispatch. Choose a future RFC3339 `scheduled_for` timestamp.

```bash
curl -X POST http://127.0.0.1:8787/api/scheduled-announcements \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","content":{"content":"Scheduled hello"},"scheduled_for":"2030-07-01T12:00:00Z","dry_run":true}'

curl "http://127.0.0.1:8787/api/scheduled-announcements?guild_id=<guild>&limit=25"

curl http://127.0.0.1:8787/api/scheduled-announcements/<announcement-id>
```

The operator CLI can create and inspect the same rows:

```bash
cargo run -p tjarvisctl -- jobs schedule-announcement \
  --dry-run \
  --guild-id <guild> \
  --channel-id <channel> \
  --content "Scheduled hello" \
  --scheduled-for 2030-07-01T12:00:00Z

cargo run -p tjarvisctl -- jobs scheduled-announcements --guild-id <guild> --limit 25
```

`scheduled.announcement.dispatch` records the receipt and enqueues `webhook.delivery`. Omitting `webhook_id` lets the worker resolve the active channel webhook at dispatch. New one-off announcements and event reminders queued in Test mode stay in Test mode. Set `dry_run: true` on either HTTP request, or `--dry-run` on the CLI, to require Test even if the server is already Live. Check `job.payload.dry_run` in the create response. A false value still requires the current Live settings and all worker checks.

Review existing jobs before switching to Live. Older jobs without a `dry_run` value and recurring series follow the gates at dispatch. Changing the global switch alone can restore an existing guild Live preference.

## Events

A new source starts paused. Preview is available without persistence. Enable the source before ingest. Polling the same nonempty external ID or ICS UID with the same start instant updates its occurrence without duplicating posts or RSVP links. Different start instants and ID-free entries remain separate. Include an explicit offset or UTC instant where a local time repeats at a daylight-saving transition.

Use the following calls only against an isolated Test-mode instance. Replace the synthetic placeholders with fixture IDs.

```bash
curl -X POST http://127.0.0.1:8787/api/events/sources \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","source_kind":"json","name":"Main events","dry_run":true}'

curl -X POST "http://127.0.0.1:8787/api/events/sources/<id>/preview" \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"payload":"{\"events\":[{\"title\":\"Town Hall\",\"starts_at\":\"2099-07-01T12:00:00Z\"}]}"}'

curl -X PATCH "http://127.0.0.1:8787/api/events/sources/<id>" \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST "http://127.0.0.1:8787/api/events/sources/<id>/ingest" \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"payload":"{\"events\":[{\"title\":\"Town Hall\",\"starts_at\":\"2099-07-01T12:00:00Z\"}]}"}'

curl -X POST "http://127.0.0.1:8787/api/events/<event-id>/announce" \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"channel_id":"<channel>","dry_run":true}'
```

Queue one feed import through `POST /api/events/sources/{id}/enqueue-ingest` only after adding a feed to the source configuration. The `events.source.ingest` jobs read enabled source config from `payload`, `feed_payload`, `url`, or `feed_url`. Inline payloads are useful for dry-run verification. URL sources must use `http` or `https`.

The legacy aliases `POST /api/events/schedule` and `POST /api/translation/mesh` accept the same bodies as `POST /api/scheduled-announcements` and `POST /api/translation/groups`, respectively. Supply the real channel, schedule and language fields those contracts require. Incomplete legacy bodies receive a client error.

A series audit entry named `events.series.repair_required` means a legacy reservation may already have a scheduled post. Check that occurrence and the matching announcement before repairing the link or rescheduling. The worker leaves the ambiguous pair untouched and continues with other occurrences.

## Automod

Create a shadow-mode rule, enable it, then evaluate a sample message:

```bash
curl -X POST http://127.0.0.1:8787/api/automod/rules \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"No invites","rule_kind":"invite_link","mode":"shadow","config":{"action_kind":"delete"}}'

curl -X PATCH http://127.0.0.1:8787/api/automod/rules/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/automod/test \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","user_id":"<user>","content":"join discord.gg/example"}'
```

Live Gateway execution now has a narrow guarded slice. For real Discord user messages, enabled live-mode rules create durable `automod.action.execute` jobs. The worker currently supports:

- `log`: records a terminal logged action without a Discord write.
- `delete`: deletes the source Discord message only when global live mode, guild live mode, bot token, source message id, synced source channel, and cached Manage Messages permission all pass.
- `warn`: materializes a linked moderation case/action; the moderation worker records a durable local warning and does not call Discord REST.
- `timeout`: materializes a linked moderation case/action; the moderation worker can call Discord timeout only after explicit duration metadata plus global/guild live mode, bot token, Moderate Members permission, and role hierarchy checks pass.
- `escalate`: records a linked moderation case and `automod_escalations` row for owner review.

Timeout rules need explicit duration metadata, for example:

```bash
curl -X POST http://127.0.0.1:8787/api/automod/rules \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"Mention timeout","rule_kind":"mention_spam","mode":"live","config":{"action_kind":"timeout","max_mentions":5,"timeout_seconds":600}}'
```

Unsupported live action names are marked `blocked` rather than treated as complete. Run channel sync after permission changes so the Manage Messages cache is current:

```bash
cargo run -p tjarvisctl -- discord channels sync --guild <guild>
```

## Moderation

Create a case, add a note, and record a dry-run action:

```bash
curl -X POST http://127.0.0.1:8787/api/moderation/cases \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","target_user_id":"<user>","moderator_user_id":"<moderator>","case_kind":"warn","reason":"example"}'

curl -X POST http://127.0.0.1:8787/api/moderation/cases/<id>/notes \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"author_user_id":"<moderator>","note":"follow-up note"}'

curl -X POST http://127.0.0.1:8787/api/moderation/cases/<id>/actions \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"action_kind":"warn","reason":"example"}'
```

Moderation live execution has a narrow guarded slice. The action endpoint defaults to dry-run; add `"dry_run": false` only for an intentional live action.

Currently supported:

- `warn`: records a durable warning row linked to the moderation action; no Discord REST request is sent.
- `timeout`: sends a Discord member timeout only after global live mode, guild live mode, bot token, target member, duration, Moderate Members permission, and role hierarchy checks pass. Supply a duration in action metadata, for example:

```json
{"action_kind":"timeout","reason":"example","dry_run":false,"metadata":{"duration_seconds":600}}
```

- `kick`: removes a member from the guild only after global live mode, guild live mode, bot token, target member fetch, cached Kick Members permission, and role hierarchy checks pass.

```json
{"action_kind":"kick","reason":"example","dry_run":false}
```

- `ban`: bans a user only after global live mode, guild live mode, bot token, target member fetch, cached Ban Members permission, role hierarchy checks, and bounded delete-message metadata pass. Delete-message metadata is optional and must be within Discord's 0-7 day range.

```json
{"action_kind":"ban","reason":"example","dry_run":false,"metadata":{"delete_message_seconds":0}}
```

- `unban`: removes a guild ban only after global live mode, guild live mode, bot token, and cached Ban Members permission pass. A user who is already not banned is treated as a terminal no-op.

```json
{"action_kind":"unban","reason":"example","dry_run":false}
```

Run channel sync after Discord permission or role changes so cached permission checks are current:

```bash
cargo run -p tjarvisctl -- discord channels sync --guild <guild>
```

Unsupported live moderation actions (`purge`, `slowmode`, `lock`) are marked `blocked` until their executors and proof work are added.

## Onboarding

Create a welcome or goodbye rule and render a dry-run preview:

```bash
curl -X POST http://127.0.0.1:8787/api/onboarding/welcome-rules \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","template":{"content":"Welcome {mention} to {guild_id}","alias":"Arrivals"}}'

curl -X POST http://127.0.0.1:8787/api/onboarding/welcome-rules/<id>/test \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"user_id":"<user>","username":"Terry"}'
```

When an enabled rule exists, Discord `GUILD_MEMBER_ADD` and `GUILD_MEMBER_REMOVE` gateway events render the matching template, apply `alias`/`avatar_url` as webhook identity overrides, record a `webhook_deliveries` receipt, and enqueue `webhook.delivery`. The receipt stays dry-run unless `TJARVIS_WRITE_MODE=live`, the guild has requested `/tjarvis live`, and an active webhook exists for the rule channel. Bot users are ignored.

Inspect onboarding receipts through the shared webhook delivery path:

```bash
cargo run -p tjarvisctl -- jobs webhook-deliveries --guild-id <guild> --limit 25
```

## Roles

Create a role panel, add an option, preview/publish it, and register a reaction role:

```bash
curl -X POST http://127.0.0.1:8787/api/roles/panels \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","title":"Pronouns"}'

curl -X POST http://127.0.0.1:8787/api/roles/panels/<id>/options \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"role_id":"<role>","label":"they/them","emoji":"*"}'

curl http://127.0.0.1:8787/api/roles/panels/<id>/preview

curl -X POST http://127.0.0.1:8787/api/roles/panels/<id>/publish \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"dry_run":true}'

curl "http://127.0.0.1:8787/api/webhook-deliveries?guild_id=<guild>&limit=25" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"

curl -X POST http://127.0.0.1:8787/api/roles/reaction-roles \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","message_id":"<message>","role_id":"<role>","emoji":"*"}'

curl -X PATCH http://127.0.0.1:8787/api/roles/reaction-roles/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl "http://127.0.0.1:8787/api/roles/reaction-role-assignments?guild_id=<guild>&limit=25" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET"
```

Role panels start paused. Enable the panel explicitly before a live publish. The API and worker check the panel, guild, roles and webhooks modules, global and guild write modes, and the target channel. The worker skips a paused, removed or retargeted panel. A confirmed send records the message ID for that destination and leaves the operator's enabled setting alone. Changing channels clears the old message ID. A test request always stays in test mode.

Enabled reaction-role bindings are matched from Discord reaction add/remove gateway events by guild, channel, message id, and emoji. They queue `roles.reaction.assign` jobs with durable `reaction_role_assignments` receipts. The worker does not mutate Discord roles unless global live mode, guild live mode, bot token, Manage Roles permission, and role hierarchy checks are all clear. Explicit dry-run receipts become `dry_run`; unsafe live-intended receipts become `blocked`.

## Commands

Create a custom command, enable it, dry-run a rendered response, and register an alias:

```bash
curl -X POST http://127.0.0.1:8787/api/commands/custom \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"hello","template":{"content":"Hi {mention}, args={args}"}}'

curl -X PATCH http://127.0.0.1:8787/api/commands/custom/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/commands/custom/<id>/test \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"user_id":"<user>","username":"Terry","channel_id":"<channel>","args":"one two"}'

curl -X POST http://127.0.0.1:8787/api/commands/aliases \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","alias":"hi","target":"hello"}'
```

## Tickets And Forms

Create a ticket category, enable it, and dry-run a ticket open without creating a Discord channel:

```bash
curl -X POST http://127.0.0.1:8787/api/tickets/categories \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"Support","config":{"staff_role_id":"<role>"}}'

curl -X PATCH http://127.0.0.1:8787/api/tickets/categories/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/tickets/categories/<id>/open \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"opener_user_id":"<user>","channel_id":"<channel>","subject":"Need help","summary":"Need help with billing"}'
```

Create a form, add a required field, and submit validated answers:

```bash
curl -X POST http://127.0.0.1:8787/api/forms \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"Intake"}'

curl -X PATCH http://127.0.0.1:8787/api/forms/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'

curl -X POST http://127.0.0.1:8787/api/forms/<id>/fields \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"field_key":"topic","label":"Issue topic","field_kind":"text","required":true,"position":1}'

curl -X POST http://127.0.0.1:8787/api/forms/<id>/submit \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"submitter_user_id":"<user>","answers":{"topic":"billing"}}'
```

## Polls And Giveaways

Creating a poll or giveaway can publish immediately. Use an isolated Test-mode daemon for all the examples here.

Create a poll, publish a dry-run receipt, cast a vote, load results, and close it:

```bash
curl -X POST http://127.0.0.1:8787/api/polls \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","question":"Pick a color","options":[{"label":"Red","position":0},{"label":"Blue","position":1}]}'

curl -X POST http://127.0.0.1:8787/api/polls/<id>/vote \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"poll_option_id":"<option-id>","user_id":"<user>"}'

curl http://127.0.0.1:8787/api/polls/<id>/results

curl -X POST http://127.0.0.1:8787/api/polls/<id>/close \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'
```

Create a giveaway, publish a dry-run receipt, enter it, close it, draw winners, reroll winners, and disqualify an entry:

```bash
curl -X POST http://127.0.0.1:8787/api/giveaways \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","prize":"Sticker pack","winner_count":1,"closes_at":"2030-01-01T00:00:00Z"}'

curl -X POST http://127.0.0.1:8787/api/giveaways/<id>/enter \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"user_id":"<user>"}'

curl -X POST http://127.0.0.1:8787/api/giveaways/<id>/close \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'

curl -X POST http://127.0.0.1:8787/api/giveaways/<id>/draw \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'

curl -X POST http://127.0.0.1:8787/api/giveaways/<id>/reroll \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'

curl -X POST http://127.0.0.1:8787/api/giveaways/<id>/entries/disqualify \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"user_id":"<user>","actor_user_id":"<admin-user>"}'
```

Polls with `closes_at` enqueue `polls.poll.close_due`; giveaways enqueue `polls.giveaway.lifecycle_due`. The worker closes due polls, closes/draws due giveaways, records audit rows, and queues polls-module webhook deliveries. Those deliveries stay dry-run unless global write mode, guild write mode, active channel webhook, and webhook live gates all allow a real Discord send or edit. In `discord_rbac` mode, browser/API access normally uses the Discord admin session; the shared-secret examples are for local/private `tailscale_only` or isolated smoke daemons.

## Levels

Set XP settings, award XP, read the leaderboard, and register a level role:

```bash
curl -X POST http://127.0.0.1:8787/api/levels/settings \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","settings":{"cooldown_seconds":60,"min_xp":5,"max_xp":15}}'

curl -X POST http://127.0.0.1:8787/api/levels/award \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","user_id":"<user>","channel_id":"<channel>","amount":150,"reason":"manual award"}'

curl "http://127.0.0.1:8787/api/levels/leaderboard?guild_id=<guild>&limit=10"

curl -X POST http://127.0.0.1:8787/api/levels/roles \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","level":1,"role_id":"<role-snowflake>"}'
```

## Birthdays

Upsert a birthday profile, read it, and dry-run an announcement:

```bash
curl -X POST http://127.0.0.1:8787/api/birthdays \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","user_id":"<user>","month":7,"day":1,"timezone":"Europe/London","privacy":"month_day_only"}'

curl "http://127.0.0.1:8787/api/birthdays/<user>?guild_id=<guild>"

curl -X POST http://127.0.0.1:8787/api/birthdays/<user>/announce \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","channel_id":"<channel>","announced_for":"2026-07-01"}'
```

## Reputation And Economy

Record reputation, read the leaderboard, move currency, and manage a shop item:

```bash
curl -X POST http://127.0.0.1:8787/api/reputation/events \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","giver_user_id":"<giver>","target_user_id":"<user>","amount":5,"reason":"helpful"}'

curl "http://127.0.0.1:8787/api/reputation/leaderboard?guild_id=<guild>&limit=10"

curl -X POST http://127.0.0.1:8787/api/economy/transactions \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","user_id":"<user>","amount":250,"reason":"manual award","metadata":{"source":"admin"}}'

curl "http://127.0.0.1:8787/api/economy/accounts/<user>?guild_id=<guild>"

curl -X POST http://127.0.0.1:8787/api/economy/shop \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","name":"Gold Badge","price":100,"config":{"kind":"badge"}}'

curl -X PATCH http://127.0.0.1:8787/api/economy/shop/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"enabled":true}'
```

## Music

Create a dry-run music queue, add a track, and update track status:

```bash
curl -X POST http://127.0.0.1:8787/api/music/queues \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"guild_id":"<guild>","voice_channel_id":"<voice-channel>","text_channel_id":"<text-channel>"}'

curl -X POST http://127.0.0.1:8787/api/music/queues/<id>/tracks \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"requester_user_id":"<user>","source_url":"https://example.com/song.mp3","title":"Runtime Song","duration_seconds":180,"position":1,"metadata":{"provider":"manual"}}'

curl -X PATCH http://127.0.0.1:8787/api/music/tracks/<id> \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"status":"skipped"}'
```

## Backups

In `discord_rbac`, instance-wide backup actions and listings require the owner. Use a full path from the CLI's configured backup directory for a CLI check. For an HTTP check, use a filename from the daemon's list. The container uses `/app/backups`.

```bash
cargo run -p tjarvisctl -- backup create
cargo run -p tjarvisctl -- backup list
cargo run -p tjarvisctl -- backup verify --file "$TJARVIS_BACKUP_DIR/<file>.dump"

curl http://127.0.0.1:8787/api/backups

curl -X POST http://127.0.0.1:8787/api/backups \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"actor_user_id":"<admin-user>"}'

curl -X POST http://127.0.0.1:8787/api/backups/verify \
  -H "content-type: application/json" \
  -H "x-tjarvis-admin-secret: $TJARVIS_ADMIN_SHARED_SECRET" \
  --data '{"file":"<file>.dump"}'
```

Restore requires an explicit disposable destination, `TJARVIS_ENV=test` or `development`, and `--confirm-database` matching its exact database name. See [backup and restore](BACKUP_RESTORE.md) before attempting a drill.

`POST /api/backups` enqueues a `backup.create` job. `tjarvisd` consumes queued jobs from PostgreSQL and writes attempt/success/failure state back to `jobs` and `job_attempts`.

## Jobs

```bash
cargo run -p tjarvisctl -- jobs list
cargo run -p tjarvisctl -- jobs retry --id <job-id>
cargo run -p tjarvisctl -- jobs webhook-deliveries --guild-id <guild> --limit 25
cargo run -p tjarvisctl -- jobs enqueue-webhook-delivery --id <delivery-id> --actor-user-id <admin-user>
cargo run -p tjarvisctl -- jobs enqueue-event-source-ingest --id <source-id> --actor-user-id <admin-user>
```
