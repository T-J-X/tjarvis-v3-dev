# TJARVIS V3 Current Output And Bot Configuration

Date: 2026-07-02

This is the current V3 output, not a final completion certificate. V3 is live on the host and currently safety-disarmed back to global dry-run mode; the next critical proof is still one human Discord message in the test server after explicitly re-arming the Translation Mesh smoke.

V3 is the active rebuild. V1/V2 are not active runtime paths and should stay outside Docker/runtime use.

## Current Runtime

- V3 root: `/home/terry/tjarvis-v3-rust`
- Host daemon: `tjarvisd` on `100.72.197.69:8787`
- Current daemon PID: `597827`
- Current write mode: `dry_run`
- Discord app id: `1521766151669944431`
- Test guild id: `1521789484956516402`
- Smoke source: `#general` / `1521789485925531659` / `en`
- Smoke target: `#clips-and-highlights` / `1521789485925531660` / `fr`
- Smoke mesh group: `f00f9563-40b9-446d-8924-82e9cd556786`
- Smoke webhook record: `94ec8e16-b40a-4453-ad0b-5dced7139cc0`
- Latest preflight: `/ready` OK on `100.72.197.69:8787`, Discord configured, 14 cached channels, 5 cached roles, channel Doctor OK, Mesh Doctor OK, guild requested write mode `live`, active target webhook present, global write mode `dry_run`, and `ready_for_live_message: false` until `scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3` is run again.

V1/V2 are not active runtime paths. The V3 host state is the Rust/Postgres workspace and the current Compose stack for V3 infrastructure.

## Frontend Framework Decision

The admin frontend should stay Rust, and the current framework path is correct: Leptos SSR rendered by the Rust/Axum daemon.

Why this stays:

- It keeps the owner console inside the Rust V3 workspace instead of adding a separate JavaScript app.
- It gives fast first paint from server-rendered HTML.
- It fits the current admin shape: data-heavy screens, forms, status tables, and protected operator workflows.
- It can gain richer interactivity later with targeted Leptos hydration/islands where needed, without making the entire console heavier.

Dioxus is still worth remembering if V3 later needs a native desktop/mobile app from one Rust UI codebase, but it is not the right switch for this server-side admin console today.

Reference links:

- User-supplied 2026 Rust frontend article: `https://medium.com/@priya.raimagiya/the-5-best-rust-frontend-frameworks-reviewed-for-2026-4694dad8f181`
- Leptos SSR docs: `https://book.leptos.dev/ssr/index.html`
- Leptos islands docs: `https://book.leptos.dev/islands.html`
- Dioxus site: `https://dioxuslabs.com/`

## Frontend

Yes, there is a frontend now: the Rust-rendered owner console.

- `/admin`
- `/admin/setup?guild_id=1521789484956516402`
- `/admin/guilds`
- `/admin/channels?guild_id=1521789484956516402`
- `/admin/translation?guild_id=1521789484956516402`
- `/admin/events?guild_id=1521789484956516402`
- `/admin/onboarding?guild_id=1521789484956516402`
- `/admin/doctor`

The owner console has had the first visual refinement pass:

- Animated TJARVIS V3 orbit/comet logo based on the old login/header direction, but rebuilt as V3.
- Darker modern theme with a balanced glass/flat treatment: glass shell/nav, flatter data panels.
- Icon navigation, active page icon, better page hierarchy, and stronger focus states.
- Modern 2026-ready font stack: `Geist`, `Inter`, `Aptos`, Apple/SF, Segoe, system fallback. No CDN dependency is required.
- Mobile/tablet layout polish: safe-area app bar, accessible module drawer, bottom navigation, 44px touch targets, contained tables/forms, and no page-width overflow in the tested viewport matrix.
- Reduced-motion handling disables decorative animations for users who request it.

The newest functional owner-console pieces are Events, recurring calendars, Onboarding, and Discord-login Frontend RBAC.

- Events supports channel selection, role mention selection, webhook alias/avatar, heading, subheading, one-line copy, activity-list copy, and a Discord-style live preview before queueing delivery.
- Events now also supports recurring calendar series: weekly, biweekly, and triweekly schedules; Monday-Sunday send day; local send time in an IANA timezone; per-day activity fields; reminder offsets; materialized scheduled posts; and enable/disable controls.
- Onboarding supports welcome/departure rules, channel selection, alias/avatar, dry-run preview, gateway join/leave delivery receipts, and auto-role rule/assignment controls.
- Frontend RBAC lets the owner choose cached Discord roles for owner/admin/member/staff-style frontend access policy storage.
- `TJARVIS_ADMIN_MODE=discord_rbac` adds Discord OAuth login, signed HTTP-only admin sessions, owner bypass, guild-member role lookup through the bot token, and page/API enforcement using the saved RBAC role policy.
- In `discord_rbac`, users log in with Discord. Access is granted to `DISCORD_OWNER_USER_ID` when owner bypass is enabled, or to users with one of the selected guild roles such as `assistant admin`.

Important RBAC boundary: the code path is implemented and QA-tested up to the Discord OAuth redirect. The real callback must still be proven after setting the production V3 Discord app's `DISCORD_CLIENT_SECRET` and registering `<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback` in the Discord Developer Portal.

Latest UI QA: static-render browser QA covered 25 owner-console routes across `320x568`, `375x812`, `390x844`, `430x932`, `768x1024`, `1024x768`, `1280x720`, `1440x1000`, `1920x1080`, and `2560x1440`. All 250 route/viewport combinations finished with zero console warnings/errors, zero horizontal overflow, a maximum mobile app-bar height of 57px, and minimum mobile target height of 44px. Live unauthenticated QA correctly reaches the Discord-login page in `discord_rbac` mode.

## What The CLI Is For

The CLI is the operator and smoke-test path. It is not a replacement for the frontend.

Use it for safe setup, Doctor checks, channel sync, live-smoke readiness, webhook ensure/check, Translation Mesh inspection, jobs, backups, and auditable command-line proof.

The owner console is for normal configuration once the daemon is running.

## Bot Configuration

In Discord Developer Portal:

- Bot token: created/reset and entered through the safe setup flow only. Do not paste it into chat.
- Privileged Gateway Intents: Message Content and Server Members are required and enabled. Presence is enabled in the portal but not required by current V3 code.
- OAuth scopes: `bot` and `applications.commands`.
- Admin OAuth login redirect URI: `<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback`.
- Admin OAuth login uses the `identify` scope, then the V3 bot token checks the logged-in user's roles in the selected guild.
- Invite URL:

```text
https://discord.com/oauth2/authorize?client_id=1521766151669944431&permissions=2684734528&scope=bot%20applications.commands
```

After inviting or changing Discord permissions, run:

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- discord live-smoke-preflight
cargo run -p tjarvisctl -- discord guilds
cargo run -p tjarvisctl -- discord channels sync --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels list --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels doctor --guild 1521789484956516402
```

Use guild id `1521789484956516402`. The value `1521789485925531659` is the `#general` channel id, not the guild id.

Then check slash commands in Discord:

```text
/tjarvis status
/tjarvis doctor
```

## Live Translation Mesh Smoke

Only when you want real Discord writes:

```bash
cd /home/terry/tjarvis-v3-rust
scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3
```

Then in Discord:

```text
/tjarvis live
```

Send a human message in `#general`, then inspect:

```bash
cargo run -p tjarvisctl -- translation live-smoke-observe \
  --guild-id 1521789484956516402 \
  --source-channel-id 1521789485925531659 \
  --target-channel-id 1521789485925531660
```

Expected proof: non-dry-run translation delivery, sent webhook delivery, message link, and then reaction mirror receipts after reply/reaction smoke.

To return to safety:

```bash
scripts/live-smoke-control.sh disarm
```

## In Place

- Safe Discord credential setup and Doctor/preflight tooling.
- Real Discord guild/channel census and channel Doctor.
- Discord role cache sync through the same channel sync path, role list API, and Frontend RBAC role selection in `/admin/setup`.
- Discord OAuth admin login/session enforcement through `TJARVIS_ADMIN_MODE=discord_rbac`.
- Dev-guild slash command registration for five top-level commands.
- Owner console with setup/RBAC, guilds, channels, Translation Mesh, Events, Onboarding, logs, Doctor, and backups.
- Admin UI shell completion pass with animated V3 brand, icon nav, darker modern theme, safe mobile app shell, full viewport QA, and a fast Leptos SSR framework decision.
- Translation Mesh dry-run fanout through LibreTranslate.
- Webhook delivery receipts, message-link materialization, reply URL context, and reaction mirror receipts. Reactions on translated webhook-alias messages now resolve to the original message root and mirror to every other translation sibling, covering French-to-German and German-to-French reaction propagation.
- Polls/Giveaways lifecycle is implemented through API, owner-console controls, database state, audit rows, due-time jobs, and polls-module webhook delivery receipts: poll results/close, giveaway close/draw/reroll/disqualify, winner rows, and scheduled close/draw workers are host-verified in global dry-run.
- Event source ingest jobs, scheduled announcement dispatch jobs, manual event announcement jobs, event reminders, composer preview, role mentions, and webhook fallback for active channel webhooks.
- Recurring event series persist in `event_series`, materialize future scheduled announcement/reminder jobs through `events.series.materialize`, and top themselves up while enabled.
- Manual event posts from `/admin/events` are queued through `webhook.delivery` and materialize final status/message ids back into `event_posts`.
- Event reminders from `/admin/events` create durable `events.reminder.dispatch` jobs, queue through `webhook.delivery`, and materialize final status/message ids back into `event_reminders`.
- Welcome/departure templates with channel choice, alias/avatar config, dry-run preview receipts, and gateway join/leave delivery receipts.
- Onboarding join/leave delivery uses the same `webhook.delivery` worker as other message posts and remains dry-run until global live mode, guild `/tjarvis live`, and an active channel webhook are all present.
- Onboarding auto-role rules and assignments exist, queue `onboarding.autorole.assign` jobs, and remain dry-run until the live role gates are clear. The worker re-checks global live mode, current guild live mode, Discord token, Manage Roles permission, and bot-role hierarchy before any live Discord role grant.
- Reaction-role bindings and assignment receipts exist in the owner console, API, database, Discord reaction gateway handler, and `roles.reaction.assign` worker. Enabled bindings match reaction add/remove events by guild/channel/message/emoji, then queue add/remove role receipts. The worker re-checks global live mode, guild live mode, Discord token, Manage Roles permission, and bot-role hierarchy before any Discord REST role mutation. Host smoke verified matching plus terminal `blocked`/`dry_run` receipts under global dry-run; live Discord role mutation still needs a controlled test-guild proof.
- Role panel publishing exists in the owner console, API, database, and shared `webhook.delivery` worker. `POST /api/roles/panels/{id}/publish` queues a roles-module webhook delivery; live `sent` outcomes materialize `message_id` and enable the panel, while dry-run/blocked/failed outcomes do not fake Discord output. Host API smoke and Browser QA verified terminal `dry_run` publish receipts under global dry-run with no Discord webhook request sent; real Discord panel publish/edit proof still needs a controlled live test-guild run.
- Automod live execution has its guarded executor slice. Discord Gateway user messages are evaluated against enabled automod rules, live actions queue `automod.action.execute`, `log` reaches a terminal logged state, `delete` can call Discord REST only after global live mode, guild live mode, bot token, source message id, source channel cache, and cached Manage Messages permission all pass, and `warn`/`timeout` now materialize linked moderation cases/actions for the moderation worker.
- Automod `escalate` now records a linked moderation case and `automod_escalations` row. Richer escalation ladders, exemption rules, and real Discord human-message proof remain unfinished.
- Moderation live execution has a guarded member-action slice. Explicit live moderation actions queue `moderation.action.execute`; `warn` records a durable local warning without a Discord REST call, while `timeout`, `kick`, `ban`, and `unban` can call Discord REST only after global/guild live mode, bot token, required target data, action-specific Discord permission, and role hierarchy checks all pass.
- Unsupported moderation actions are now `purge`, `slowmode`, and `lock`; these remain blocked honestly until their executors and proof work are implemented.
- Full Rust gates passed after the latest slice: `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`.
- Rendered RBAC login QA passed on an isolated `discord_rbac` server: desktop `1280x760`, mobile `390x844`, no Tjarvis console warnings/errors, no horizontal overflow, clean Discord OAuth redirect, and unauthenticated admin read/write APIs returning `401 Discord admin session required`.

## Not Finished Yet

- The final live Translation Mesh Discord proof has not been run.
- Onboarding join/leave has a gateway executor, but it still needs real Discord join/leave smoke proof in the test server.
- Real Discord OAuth callback/login proof still needs to be run with the production V3 Discord app's real `DISCORD_CLIENT_SECRET` and registered callback URL.
- RSVP/scheduled-event sync, calendar-specific live Discord proof, and richer event history still need deeper executor work.
- Auto-role live assignment still needs a real join/leave test account smoke with a target role below the TJARVIS bot role.
- Reaction-role add/remove still needs a real Discord reaction smoke with a safe target role below the TJARVIS bot role. Role panel publish/edit still needs real Discord output proof; button roles, select-menu roles, exclusive groups, and repair flows remain unfinished.
- Polls/Giveaways lifecycle is code- and host-verified in dry-run, but real Discord publish/update output still needs a controlled live test-guild proof after intentionally re-arming global live mode and confirming active webhook readiness.
- Automod live log/delete/warn/timeout/escalation materialization has code and host verification, but still needs a real controlled human-message Discord proof before calling that workflow proven end-to-end.
- Automod exemption rules, richer escalation ladders, and deeper spam/attachment/profanity coverage are still incomplete.
- Moderation warn/timeout/kick/ban/unban have code and host verification, but timeout/kick/ban/unban still need real controlled Discord proof in the test guild before calling them end-to-end complete. Purge, slowmode, and lock are still not live.
- Full MEE6-class parity is not done yet; V3 has the foundation and several real vertical slices, but live executors for the remaining modules still need to be completed and proven.
