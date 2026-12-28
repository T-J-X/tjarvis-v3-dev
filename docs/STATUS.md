# Status

## V3 readiness

The V3 portable development scope is complete. Use the current `main`
branch for maintenance; the prior readiness PR is merged and its review
branch is no longer an active work queue. Keep V3 separate from V4.
Live Discord installation and deployment have not been performed or
accepted. The older entries below are historical.

### Current evidence on 2026-12-28

- Current main `a716fe7ed8e98f5cadfeb10638a5bdfbb36acb39`, tree
  `46ab74d7f06e1a1bf0e2ae28b2174055d57ed568`, passed
  [Source Validation](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52229081068)
  and [Security Audit](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52229081085).
- The finished owner-signed product baseline
  `1ecbbae009b125c333173250ed50ba2857776731` passed both hosted
  [source](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52107831294)
  and [security](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52107831299)
  checks. Subsequent README and scheduled-audit maintenance were merged
  into main. The current main commit was rewritten by GitHub merge;
  the original owner-signed commits remain distinct.
- The scheduled audit failure on the previous README-only main was not
  a dependency vulnerability: the scanner reported zero vulnerabilities
  and five maintenance warnings before an issue-creation permission
  error. The scheduled-only direct audit fixes that reporting path
  without expanding token permissions. The next scheduled execution
  remains to be confirmed; the current hosted push audit is green.

### Evidence on 2026-12-27

- Signed head `03abe8cec1178bfa8d0ad6324bd787a3cd3e92c6` passed [Source Validation](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52027799291) with 124 Rust and 42 Node tests. Both jobs tested tree `48dbab51f9181562b5777610faaf078fd886d032`. The separate [Security Audit](https://github.com/T-J-X/tjarvis-v3-dev/actions/runs/52027799213) failed both jobs.
- The initial dependency tree `ed7d053687489b9585ac9637c9a4536633856eaf` passed 124 Rust tests on 1.96.0, 42 Node tests and 89 browser checks locally. CI uses Rust 1.96.1 for source validation. npm reported zero affected packages. RustSec fell from 21 vulnerabilities to one on that tree.

### Readiness checks

- [x] SQLx 0.9.1 and libsqlite3-sys 0.40.0 clear RUSTSEC-2026-0459. The unfiltered local audit has zero vulnerabilities and five maintenance warnings. The [TLS fixture](ISOLATED_VALIDATION.md#postgresql-tls) checks hostname verification and backup routing.
- [x] [Packaging checks](ISOLATED_VALIDATION.md#packaging-checks) cover the Docker context allowlist and the two named installer units. The installer no longer terminates port listeners. These checks use synthetic files and shell stubs.
- [x] The [source and audit gates](ISOLATED_VALIDATION.md) passed on the owner-signed product baseline and current main, as recorded above. The [owner signing](../AGENTS.md#signing-handoff) rules still apply to future maintenance.
- [ ] Optional live Discord and native deployment acceptance remain separate owner-controlled work; they are not part of the completed portable development scope.

## 2026-07-02

- Owner approved a frontend architecture pivot after the Rust SSR admin still felt too generic and constrained for a 2026 product UI.
- `apps/admin` now contains a parallel Vercel-ready Next.js admin frontend, leaving Rust/Axum and the Discord bot worker as backend authority.
- Stack scaffolded and verified: Next.js App Router 16.2.10, React 19.2, Tailwind CSS v4, shadcn/ui Radix/Nova, TanStack Query, TanStack Table, Zustand, Framer Motion, Recharts, and lucide-react.
- TypeScript 7 preview support is wired through `@typescript/native-preview`; `npm run typecheck:native` runs `tsgo --noEmit -p tsconfig.json` alongside normal `npm run typecheck`.
- The new `/admin` frontend implements the TJARVIS owner-console direction: route-aware AdminShell, Module Dock search, publish-gate stack, safe-to-post signals, launch path, flagship Translation Mesh panel, honest module readiness, mobile top app bar, mobile bottom nav, and `Created by TJX © 2026` footer.
- The Next app includes `/api/tjarvis/[...path]` as the frontend-to-Rust proxy boundary. When `TJARVIS_API_BASE_URL` is unset, `/api/tjarvis/admin/overview` returns safe preview data and performs no Discord writes.
- Frontend gates pass in `apps/admin`: `npm run lint`, `npm run typecheck`, `npm run typecheck:native`, and `npm run build`.
- Browser QA on `http://127.0.0.1:3091/admin` passed `/admin`, `/admin/guide`, `/admin/modules`, `/admin/polls`, `/legal/privacy`, and `/legal/gdpr` at `1440x900`, `820x1180`, `390x844`, and `320x740`: no forbidden frontend wording, no horizontal overflow, correct desktop/mobile nav behavior, legal pages outside admin chrome, and the 320px app bar avoids clipped guild text.
- Ubuntu host dependencies are installed for the frontend: Node `v24.18.0`, npm `11.16.0`, and `@typescript/native-preview 7.0.0-dev.20260702.3`.
- `apps/admin` uses a PostCSS override to resolve Next's bundled PostCSS to the patched `8.5.16` line; `npm audit --omit=dev` reports `0 vulnerabilities`.
- The Next production frontend is managed on the Ubuntu host by `systemctl --user tjarvis-admin-next.service` and listens on `127.0.0.1:3090`.
- Tailscale Serve now maps the old Rust comparison URL `http://100.72.197.69:8787/admin` to the Next frontend with `tailscale serve --tcp=8787 -> 127.0.0.1:3090`.
- The Rust daemon and Discord bot were not restarted for the frontend comparison. `tjarvisd` remains the backend/bot authority and is still reachable from the host itself on `100.72.197.69:8787`.
- Server-hosted Browser QA on `http://100.72.197.69:8787/admin` passed after deploying the refined owner-console shell: `Server Console` rendered, Module Dock access was present, the publish-gate stack rendered, no forbidden frontend wording appeared, and no horizontal overflow was detected.
- Pre-V3 legacy material is consolidated into `/home/terry/tjarvis-legacy-pre-v3-all-20260702.zip`, verified by `unzip -tq`, with SHA-256 `c749a4534afdf2bfb91432bf1156d3df56260fde388e3c1bf8a558f7f0ef7189`; `/home/terry/legacy-archive` has been removed.
- See `docs/NEXT_ADMIN_FRONTEND.md` for commands, backend boundary, TypeScript 7 notes, and remaining production promotion work.

## 2026-06-30

- Remote host verified as `tjarvis-node`.
- V3 work is isolated to `/home/terry/tjarvis-v3-rust`.
- V2 paths were reference-only during initial V3 buildout and were not used as a secret/config source.
- Rust 1.96.1 and `sqlx-cli 0.9.0` are installed for user `terry`.
- Rust workspace, crate layout, docs, `.env.example`, Docker Compose, and initial SQLx migration are created.
- PostgreSQL 18 runs through Compose and reports healthy.
- Initial migrations were applied.
- `tjarvisctl db check` succeeds against PostgreSQL 18.4.
- `tjarvisd` serves `/health`, `/ready`, and `/api/status` on `127.0.0.1:8787`.
- `/api/doctor` returns a real initial readiness report.
- `/api/modules` returns a module catalog with per-guild enabled state.
- Protected module toggle routes require `x-tjarvis-admin-secret`, update PostgreSQL, and write audit rows.
- `tjarvis_discord` now depends on Serenity/Poise and computes required gateway intents.
- `/api/status` reports Discord configuration readiness and required intents.
- `tjarvisctl doctor` reports missing Discord env keys, required intents, and initial slash command count without printing secrets.
- `tjarvisd` starts safely without Discord secrets and logs the gateway as disabled until V3 Discord config is present.
- `tjarvisctl backup create/list/verify` works against the Compose Postgres container; restore is implemented with a production refusal.
- `tjarvis_webhooks` has safe allowed-mentions defaults and broad-ping detection tests.
- `/api/webhooks` lists webhook registry rows and `/api/webhooks/test` writes dry-run delivery receipts behind the admin shared-secret gate.
- `/api/webhooks` can create webhook registry rows and performs live Discord webhook creation only when Doctor live-write blockers are clear.
- `/api/webhooks/{id}/check` and `/api/webhooks/{id}/send` support dry-run receipts now and live Discord webhook checks/sends behind `TJARVIS_WRITE_MODE=live`, `DISCORD_TOKEN`, and `TJARVIS_WEBHOOK_TOKEN_KEY`.
- Stored Discord webhook tokens are sealed before writing to PostgreSQL.
- `tjarvis_translation` has route planning, group fanout planning, and loop-prevention tests.
- `/api/translation/routes` supports list/create, route enable/disable, delete, and dry-run test delivery history.
- `/api/translation/groups` supports list/create, group enable/disable, delete, and dry-run fanout test delivery history.
- Translation route/group write and test endpoints are protected by the admin shared-secret gate and audit state changes.
- LibreTranslate runs through Compose on a private network with host-only local verification on `127.0.0.1:5000`.
- `tjarvisctl translation languages` reads the live provider language catalog, and `tjarvisctl translation test --from en --to fr --text "hello"` returns `bonjour`.
- `/api/translation/provider/health` checks LibreTranslate and records provider health in PostgreSQL.
- `/api/translation/test` performs an admin-gated manual translation through the live provider.
- `tjarvis_events` parses JSON event feeds and basic ICS `VEVENT` payloads into normalized events, with announcement preview tests.
- `/api/events/sources` supports source list/create, source enable/disable, delete, feed preview, and feed ingest.
- Event ingest writes `events`, `event_instances`, `event_source_runs`, and audit rows.
- `/api/events` lists normalized event instances, and `/api/events/{id}/announce` queues announcement receipts through `webhook_deliveries`, `webhook.delivery`, and `event_posts`.
- `tjarvis_automod` evaluates invite-link, mention-spam, caps, and regex rules with shadow-mode defaults and unit tests.
- `/api/automod/rules` supports rule list/create, enable/disable, and delete with audit rows.
- `/api/automod/test` evaluates enabled rules against a supplied message and writes `automod_detections` plus planned `automod_actions` without sending Discord actions.
- `tjarvis_moderation` plans dry-run moderation actions for warn, timeout, kick, ban, unban, purge, slowmode, and lock.
- `/api/moderation/cases` supports case list/create/get, case notes, and dry-run action receipts in `moderation_actions`.
- Moderation case creation writes audit rows and live Discord enforcement remains intentionally unimplemented until Doctor permission checks and write executors are in place.
- `tjarvis_onboarding` renders welcome/goodbye templates with member placeholders and unit tests.
- `/api/onboarding/welcome-rules` and `/api/onboarding/goodbye-rules` support list/create/enable-disable plus dry-run template tests through `webhook_deliveries`.
- Onboarding rule changes write audit rows; live join/leave event delivery remains a later gateway executor slice.
- `tjarvis_roles` builds role panel previews and validates role IDs with unit tests.
- `/api/roles/panels` supports role panel list/create/enable-disable, option creation, and preview rendering.
- `/api/roles/reaction-roles` supports durable reaction-role registration with audit rows.
- Reaction-role add/remove receipts now materialize into `reaction_role_assignments` and queue `roles.reaction.assign` jobs. Discord reaction add/remove gateway events match enabled reaction-role bindings by guild/channel/message/emoji and queue guarded add/remove role mutations. The worker re-checks global live mode, guild live mode, Discord token, Manage Roles permission, and bot-role hierarchy before any Discord REST role mutation.
- `tjarvis_commands` renders custom command templates with `{guild_id}`, `{user_id}`, `{username}`, `{mention}`, and `{args}` placeholders, with name/content validation tests.
- `/api/commands/custom` supports custom command list/create, enable-disable, and dry-run render tests.
- `/api/commands/aliases` supports durable alias registration.
- Custom command tests write `custom_command_usage` plus dry-run delivery receipts in `webhook_deliveries`; command and alias state changes write audit rows.
- `tjarvis_tickets` validates ticket category/form names, subjects, form field keys/kinds, and required form submissions with unit tests.
- `/api/tickets/categories` supports category list/create/enable-disable and dry-run ticket open receipts.
- `/api/tickets` lists and fetches durable ticket rows; dry-run opens write `tickets`, `ticket_messages`, and `webhook_deliveries` rows without creating Discord channels.
- `/api/forms` supports form list/create/enable-disable, field creation, and validated submissions.
- Ticket/form state changes and submissions write audit rows under `module_key = tickets`.
- `tjarvis_polls` validates poll questions/options and giveaway prize/winner counts with unit tests.
- `/api/polls` supports poll list/create/get, option creation, dry-run publish receipts, and vote recording.
- `/api/giveaways` supports giveaway list/create/get, dry-run publish receipts, and entry recording.
- Poll/giveaway creates, votes, and entries write audit rows under `module_key = polls`.
- `tjarvis_levels` validates XP settings and awards, clamps negative totals at zero, and computes deterministic levels with unit tests.
- `/api/levels/settings` supports XP settings get/upsert.
- `/api/levels/award` records XP events and updates durable member totals.
- `/api/levels/leaderboard` reads member XP rankings, and `/api/levels/roles` supports durable level-role mappings.
- Level settings, awards, and role mappings write audit rows under `module_key = levels`.
- `tjarvis_birthdays` validates birthday month/day, timezone, and privacy values with unit tests.
- `/api/birthdays` supports birthday profile list/upsert and per-user reads.
- `/api/birthdays/{user_id}/announce` writes dry-run birthday delivery receipts and durable announcement rows.
- Birthday profile and announcement writes audit rows under `module_key = birthdays`.
- `tjarvis_reputation` validates reputation amounts, economy balance deltas, and shop item inputs with unit tests.
- `/api/reputation/events` records reputation changes and updates durable member reputation totals.
- `/api/reputation/leaderboard` reads reputation rankings, and `/api/reputation/members/{user_id}` reads per-member reputation.
- `/api/economy/transactions` records balance changes and updates durable economy accounts.
- `/api/economy/accounts/{user_id}` reads balances, and `/api/economy/shop` supports shop item list/create/enable-disable.
- Reputation and economy writes audit rows under `module_key = reputation`.
- `tjarvis_music` validates music queue channels, track source URLs, metadata, duration, and track statuses with unit tests.
- A forward migration adds durable `music_queues` and `music_tracks` tables.
- `/api/music/queues` supports queue list/create/get, and `/api/music/queues/{id}/tracks` supports track list/add.
- `/api/music/tracks/{id}` supports dry-run track status updates, and track adds write dry-run delivery receipts.
- Music queue, track, and status changes write audit rows under `module_key = music`.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass.

## 2026-07-01

- `tjarvis_ui` now renders a real Rust/Leptos SSR private admin surface instead of a stub module key.
- `/admin` and `/admin/{page}` are mounted through Axum and render Overview, Setup, Modules, Translation, Webhooks, Logs, Doctor, and Backups pages with real daemon, database, module, Doctor, audit-log, and backup-directory state.
- Roadmap admin pages remain visibly locked while still showing real dry-run/live, database, permission, module enabled, last action, and last error state.
- Admin UI reads are allowed on loopback/private bind and fall back to the shared-secret guard when the daemon is not bound to loopback.
- `/api/logs` returns recent PostgreSQL `audit_log` rows with optional guild and limit filters.
- `/api/backups` lists configured backup files, latest backup metadata, backup directory, and retention policy.
- Protected `POST /api/backups` enqueues a durable `backup.create` PostgreSQL job rather than claiming an immediate dump.
- Protected `POST /api/backups/verify` verifies configured-directory backup files with `pg_restore --list`; the daemon Docker image now installs `postgresql-client`.
- `tjarvis_db` has durable job list/retry helpers in addition to the existing `FOR UPDATE SKIP LOCKED` claim helper.
- `tjarvisctl jobs list` and `tjarvisctl jobs retry --id <id>` now query/update PostgreSQL instead of printing placeholders.
- `tjarvis_jobs` runs a daemon-side PostgreSQL worker loop, records job attempts, marks jobs succeeded/queued/dead, and executes `backup.create` jobs.
- The backup worker uses `pg_dump`/`pg_restore` directly when available and falls back to the Compose Postgres container for local host development.
- Runtime verification on the Ubuntu host confirmed `/admin`, `/admin/doctor`, `/api/logs`, `/api/backups`, protected `POST /api/backups`, and `tjarvisctl jobs list`.
- Runtime worker verification consumed a queued `backup.create` job, marked it `succeeded`, recorded attempt `1/3`, and increased the backup dump count from 2 to 3.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the admin UI/jobs slice.
- `tjarvis_discord` now builds the initial guild slash command catalog for `/tjarvis`, `/translation`, `/events`, `/automod`, and `/mod`.
- On Discord gateway ready, V3 registers the initial command catalog into `DISCORD_DEV_GUILD_ID`; live external registration still requires real new V3 Discord secrets.
- Slash command handlers now cover `/tjarvis status`, `/tjarvis doctor`, `/tjarvis dryrun`, `/tjarvis live`, `/tjarvis modules`, `/tjarvis backup`, translation test/route/group controls, event status, automod status, and moderation case lookup.
- Discord gateway intent calculation now respects all feature gates: message content, guild members, and voice.
- Doctor now checks Discord snowflake-shaped application/dev-guild/owner ids, privileged-intent feature gates, initial command catalog count, invite permission checklist, admin shared-secret hygiene, and backup directory writability.
- `tjarvisctl doctor` now prints the shared Doctor report, including check keys, statuses, messages, and fix hints without printing secrets.
- `.env.example` leaves Discord secrets/ids blank so copied placeholders do not accidentally look configured.
- Runtime verification on the Ubuntu host confirmed Compose Postgres/LibreTranslate health, shared CLI Doctor output, `/health`, `/ready`, and Discord-disabled daemon startup on `127.0.0.1:8788`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the slash command/Doctor slice.
- `webhook_deliveries` now has typed list/get/status-update helpers plus an audited `webhook.delivery` job enqueue helper.
- `/api/webhook-deliveries`, `/api/webhook-deliveries/{id}`, and protected `POST /api/webhook-deliveries/{id}/enqueue` expose receipt inspection and worker enqueue controls.
- `tjarvisctl jobs webhook-deliveries` and `tjarvisctl jobs enqueue-webhook-delivery --id <delivery-id>` provide the same receipt/queue controls for headless operation.
- `tjarvis_jobs` now processes `webhook.delivery` jobs. Dry-run receipts remain dry-run, live blockers keep jobs from touching Discord, terminal data-shape problems mark receipts `blocked`, and transient live send failures mark receipts `failed` for job retry.
- Runtime worker verification created a dry-run webhook delivery receipt, enqueued `webhook.delivery`, observed the daemon claim/succeed the job, and verified the delivery returned to `dry_run` without any Discord call.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the webhook delivery worker slice.
- `events.source.ingest` jobs can now ingest enabled event sources from `config.payload`/`config.feed_payload` or fetch `config.url`/`config.feed_url`.
- Protected `POST /api/events/sources/{id}/enqueue-ingest` queues an audited event source ingest job, and `tjarvisctl jobs enqueue-event-source-ingest --id <source-id>` provides the CLI path.
- Event source ingest jobs parse JSON/ICS through `tjarvis_events`, insert `events` and `event_instances`, record `event_source_runs`, and leave Discord untouched.
- Runtime worker verification created an enabled JSON event source with inline payload, enqueued `events.source.ingest`, observed the daemon claim/succeed the job, and verified the ingested event through `/api/events`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the event source ingest worker slice.
- `scheduled.announcement.dispatch` jobs now create durable `webhook_deliveries` receipts and enqueue downstream `webhook.delivery` jobs when announcements are due.
- `/api/scheduled-announcements` supports protected create, admin-read list, and per-announcement read endpoints.
- `tjarvisctl jobs schedule-announcement` and `tjarvisctl jobs scheduled-announcements` provide the headless create/list path.
- Scheduled announcement content accepts either `{"content":"..."}` or a full webhook payload under `payload`; live sends require a linked `webhook_id` plus clear Doctor live webhook blockers, otherwise the delivery remains dry-run.
- Runtime worker verification created a due scheduled announcement, observed status `dry_run_queued`, verified the generated webhook delivery reached `dry_run`, and confirmed the CLI list path.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the scheduled announcement worker slice.
- Doctor now builds a safe Discord OAuth2 invite URL from `DISCORD_APPLICATION_ID` with the required bot/application-command scopes and permission bitset.
- `tjarvisctl discord invite-url` prints that invite URL for the new V3 bot without requiring or printing a Discord token.
- When a new V3 `DISCORD_TOKEN`, `DISCORD_APPLICATION_ID`, and `DISCORD_DEV_GUILD_ID` are configured, Doctor probes Discord REST for token validity, dev-guild access, and registered dev-guild command count.
- Runtime verification with a dummy application id confirmed the CLI invite URL path, and Doctor still runs cleanly with Discord credentials intentionally blank.
- Legacy decommissioning removed active pre-V3 leftovers from `/home/terry`: `tjarvis-current`, `tjarvis-local-dev`, `tjarvis-backups`, `tjarvis-docker-audit.sh`, and old editor metadata were moved into `/home/terry/legacy-archive/tjarvis-pre-v3-20260701T040920Z`.
- Legacy Docker runtime state was removed: old `tjarvis-current`/`tjarvis-dev` volumes and `tjarvis-command-center`/`tjarvis-ide` networks are gone.
- Verification now shows only `/home/terry/tjarvis-v3-rust` as a top-level active TJARVIS path, only the V3 Compose project running, only `tjarvis-v3_postgres_data` as a TJARVIS Docker volume, and only `tjarvis-v3_tjarvis_private` as a TJARVIS Docker network.
- Live Discord + Translation Mesh is now the active milestone; unrelated broad feature expansion is paused until this vertical slice is proven in a test server.
- `scripts/setup-v3-discord-env.sh` implements the safe V3 Discord `.env` setup flow: V3 path guard, legacy path refusal, hidden bot-token prompt, Discord REST token validation, application-id derivation where available, `.env` backup, atomic `0600` write, dry-run defaults, and invite URL output.
- `tjarvisctl setup discord-env` wraps the setup script without requiring a pre-existing valid `.env`.
- The Translation Mesh invite permission bitset now uses the milestone's non-Administrator permission set for visible channel census, webhook output, message/reaction handling, attachments, embeds, external emojis, and slash commands.
- Verification confirmed `cargo check --workspace`, setup path guard, invite URL generation, CLI wrapper help, and legacy/outside-root refusal for the setup script.
- A forward migration deepens `channels_cache` for Discord channel census: channel type/position/category, NSFW state, computed bot permissions, webhook health, Translation Mesh flags/counts, last sync/error, and soft-deleted stale rows.
- `tjarvis_discord::DiscordRestClient` can list bot-visible guilds and fetch guild channels through Discord REST, computing the bot's effective channel permissions from roles and overwrites without printing secrets.
- `tjarvisctl discord guilds`, `tjarvisctl discord channels sync --guild <id>`, `discord channels list --guild <id>`, and `discord channels doctor --guild <id>` now provide the headless channel census path.
- Admin APIs now expose cached Discord guilds/channels, per-channel detail, per-channel Doctor readiness, and protected channel sync at `/api/discord/guilds...`.
- The channel census migration was applied on the V3 host, empty-cache CLI list/Doctor paths were smoke-tested, and `cargo fmt --all --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the channel cache/API slice.
- The private admin owner console now has real `/admin/guilds` and `/admin/channels` pages backed by the PostgreSQL Discord cache.
- `/admin/guilds` lists cached guilds with channel counts, ready/blocked channel counts, last sync, and last seen state.
- `/admin/channels?guild_id=<id>` lists cached channel readiness, permission columns, webhook state, language/mesh state, and last sync; `channel_id=<id>` opens a per-channel detail panel.
- Runtime smoke on `127.0.0.1:8789` confirmed `/admin/guilds`, `/admin/channels?guild_id=111111111111111111`, `/api/discord/guilds`, and `/ready`; the smoke daemon was stopped afterwards and `pgrep -x tjarvisd` returned no process.
- `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass after the owner-console guild/channel page slice.
- Translation route/group create, enable/disable, delete, and channel sync now refresh `channels_cache` Translation Mesh summary fields: `translation_language_code`, `translation_enabled`, `translation_mesh_count`, and `single_route_count`.
- `GET /api/translation/mesh/doctor?guild_id=<id>` reports enabled mesh/single-route conflicts and multi-language channel assignments before live fanout.
- The Translation admin page now shows mesh issue and blocked mesh issue counts from the same Doctor helper.
- Runtime smoke on `127.0.0.1:8790` seeded a numeric test guild/channel cache, created and enabled a mesh group plus overlapping single route through HTTP write endpoints, verified mesh Doctor returned `blocked` for `mesh_and_single_route_overlap`, verified channel cache language/mesh/route summaries, verified selected channel detail rendering, then removed the synthetic smoke guild and confirmed no related guild/channel/translation rows remained.
- The write smoke used a temporary in-process admin secret because the current `.env` shared secret is still a placeholder; no daemon was left running afterwards and `cargo test --workspace` passed.
- The Translation admin page now exposes owner-console controls for creating mesh groups, creating single routes, enabling/disabling/testing/deleting groups and routes, and storing the admin secret only in browser session storage for write calls.
- Runtime smoke on `127.0.0.1:8791` seeded a synthetic guild/channel cache, rendered the Translation admin controls, created/enabled/tested a group and route through the UI/API path, detected the expected mesh conflict, refreshed channel summaries, then deleted the synthetic route/group/guild rows and confirmed no smoke data remained.
- Discord gateway message handling now includes Translation Mesh fanout: user messages in enabled route/group source channels are translated through LibreTranslate, deduplicated per target/language, recorded in `translation_deliveries`, and handed to the existing `webhook.delivery` worker through durable `webhook_deliveries` receipts.
- Translation fanout remains dry-run unless the global/guild write gates allow live writes, the mesh Doctor source-channel conflict gate is clear, and an active target-channel webhook is available. Bot, webhook, empty, and already-looped messages are ignored before planning.
- Runtime verification without Discord credentials confirmed LibreTranslate through `tjarvisctl translation test --from en --to fr`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and a credential-free daemon smoke on `127.0.0.1:8792` for `/health`, `/ready`, `/api/translation/mesh/doctor`, and `/admin/translation`.
- `webhook.delivery` now materializes Translation Mesh delivery state back into `translation_deliveries`: dry-run, blocked, failed, and sent webhook outcomes update the matching translation receipt.
- Successful live translation webhook sends insert durable `message_links` rows from the original Discord message to the translated webhook message, giving reply/reaction work a concrete source-to-target mapping.
- `GET /api/translation/deliveries`, `GET /api/translation/message-links`, `tjarvisctl translation deliveries`, and `tjarvisctl translation message-links` expose those receipts/links for live-smoke inspection.
- Runtime smoke on `127.0.0.1:8793` queued a synthetic dry-run translation webhook delivery, observed the worker claim/succeed the job, verified the translation delivery moved from `dry_run_queued` to `dry_run` through both CLI and HTTP inspection, then removed the synthetic guild/delivery/job rows and left no daemon running.
- Translation fanout now reads Discord reply references, resolves existing `message_links` in either original-to-translated or translated-to-original direction, stores reply source/target metadata in the delivery receipt, and prefixes translated content with a safe target message URL when a mapped translated reply target exists.
- Runtime smoke on `127.0.0.1:8794` seeded a synthetic message link, verified `tjarvisctl translation message-links` and `GET /api/translation/message-links` returned the mapping, confirmed `/ready`, then deleted the synthetic link/guild rows and left no daemon running.
- A forward migration adds durable `translation_reaction_mirrors` receipts for Translation Mesh reaction add/remove mirroring across `message_links`.
- Discord gateway reaction add/remove events now ignore the bot's own reactions, resolve linked translation messages, record reaction mirror receipts, and enqueue `translation.reaction_mirror` jobs.
- `translation.reaction_mirror` jobs dry-run while write gates or Discord credentials are missing, and can perform live Discord reaction add/remove calls with the bot token once live gates are clear.
- `GET /api/translation/reaction-mirrors` and `tjarvisctl translation reaction-mirrors` expose reaction mirror receipts for live-smoke inspection.
- Runtime smoke on `127.0.0.1:8795` seeded a synthetic message link plus reaction mirror job, observed the worker claim/succeed the job, verified the receipt moved to `dry_run` with expected blockers through both CLI and HTTP inspection, then removed the synthetic mirror/link/job/guild rows and left no daemon running.
- Translation reaction mirroring now resolves a translated-message reaction through the original message root and mirrors to every other translation sibling, not just back to the original. This fixes the French/German case where reacting to the French webhook-alias message did not add the same reaction to the German translation, and vice versa.
- Host smoke seeded one synthetic original with French and German linked translations, then called the same `record_translation_reaction_mirrors` path used by the Discord gateway from the French message. It queued two mirrors: original target `999700000000000101:999700000000001001` and German sibling `999700000000000301:999700000000003001`; both reached terminal `dry_run` without Discord writes.
- Webhook payloads now support optional `username` and `avatar_url` overrides while keeping allowed mentions disabled by default.
- Translation fanout stores the source Discord author's display name and avatar URL in the durable webhook receipt so live translated webhook output can appear as the original speaker in target-language channels.
- Runtime smoke on `127.0.0.1:8796` seeded a synthetic translation/webhook delivery with `Smoke Display` and an avatar URL, observed the worker claim/succeed the `webhook.delivery` job, verified the delivery reached `dry_run` without sending to Discord and preserved `payload.username`/`payload.avatar_url`, then removed the synthetic rows and left no daemon running.
- `cargo fmt --all --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `tjarvisctl db check` pass after the Translation Mesh webhook identity slice.
- Translation delivery retry orchestration is now available at protected `POST /api/translation/deliveries/{id}/enqueue` and `tjarvisctl translation enqueue-delivery --id <translation-delivery-id>`.
- Translation-level enqueue finds the paired `webhook_deliveries` receipt, refuses already queued/sent translation deliveries, queues a `webhook.delivery` job, updates the translation receipt to `queued`/`dry_run_queued`, clears the prior error, and writes a translation audit row.
- Runtime smoke on `127.0.0.1:8797` seeded a failed synthetic translation/webhook pair, enqueued it through `tjarvisctl translation enqueue-delivery`, observed the worker claim/succeed the `webhook.delivery` job, and verified both receipts reached `dry_run`.
- Runtime smoke on `127.0.0.1:8798` seeded a failed synthetic translation/webhook pair, enqueued it through `POST /api/translation/deliveries/{id}/enqueue` with a temporary admin secret, observed the worker claim/succeed the `webhook.delivery` job, verified both receipts reached `dry_run`, then removed all synthetic rows.
- Native Discord reply objects were checked against the official Execute Webhook payload shape. Because incoming webhook execution does not currently expose `message_reference`, Translation Mesh intentionally keeps receipt-backed reply metadata plus the safe target-message URL prefix instead of attempting unsupported webhook replies.
- `tjarvisctl discord live-smoke-preflight` now provides a safe read-only bridge into credentialed testing: it reports database readiness, LibreTranslate health, Doctor summary, Discord config presence, invite URL readiness, channel cache counts, and the next required action without printing secrets.
- Credential-free verification of `discord live-smoke-preflight` reported PostgreSQL OK, LibreTranslate OK with 50 languages, Doctor warning-only with zero blocked checks, missing Discord credentials, no channel cache until `DISCORD_DEV_GUILD_ID`, and the expected next action to run `tjarvisctl setup discord-env`.
- `tjarvisctl discord live-smoke-checklist` now prints the ordered credentialed test-server sequence from SSH without touching Discord or printing secrets.
- Credential-free verification of `discord live-smoke-checklist` confirmed it prints setup, preflight, invite, daemon start, slash-command checks, channel sync/doctor, webhook setup, mesh setup, live switch, human test message, and receipt inspection steps.
- `scripts/setup-v3-discord-env.sh` now makes the credential handoff explicit before prompting: fresh V3 bot token only, do not paste into chat/docs/logs/shell history, hidden input, Discord validation, `0600` `.env`, no legacy env inspection, and post-setup preflight/channel Doctor commands.
- `scripts/open-discord-setup-terminal.sh` provides a Mac-side credential handoff launcher that opens the remote safe setup flow in Terminal, so the fresh V3 bot token can be entered locally with hidden input instead of through chat.
- Fresh V3 Discord credentials are configured on the Ubuntu host through the safe setup flow; no token or `.env` value was printed into chat or logs.
- Discord Developer Portal privileged intents have been enabled for Presence, Server Members, and Message Content. V3 currently requests Message Content and Guild Members; Presence is enabled at the portal but not used by the current gateway plan.
- The initially entered dev guild id was corrected to Discord REST's visible V3 test guild id `1521789484956516402`. The previously entered `1521789485925531659` is the `#general` channel id, not the guild id.
- `tjarvisctl discord guilds` sees `死 ⌐╦ŦJƧ─'s server` as guild `1521789484956516402`.
- `tjarvisctl discord channels sync --guild 1521789484956516402` synced six Discord-visible channels/categories, and `discord channels doctor` reports all six ready with no blocked or warning channel findings.
- A credentialed daemon smoke on `127.0.0.1:8800` confirmed `/health`, `/ready`, and `/api/status`, started the Discord gateway with the required V3 intents, and registered five top-level dev-guild slash commands into the V3 test server.
- `tjarvis_doctor` now distinguishes the 16 internal slash-command paths from the five top-level Discord application commands returned by Discord REST, so the live command registration check passes once the gateway has registered `/tjarvis`, `/translation`, `/events`, `/automod`, and `/mod`.
- Post-fix verification on the Ubuntu host passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Host-run backup configuration now uses `/home/terry/tjarvis-v3-rust/backups`, while the dormant Docker daemon profile explicitly keeps `/app/backups` for its mounted backup volume. Doctor no longer reports a backup-directory warning on the host.
- `tjarvisd` is currently running on the Ubuntu host for manual Discord slash-command smoke testing. `/ready` reports ready, `/api/status` reports `write_mode=dry_run`, and Discord command registration is OK with five top-level dev-guild commands.
- A real test-server Translation Mesh group now exists: `v3 smoke mesh` (`53bda8a5-314c-43c6-b06d-aaca2bda4873`) links `#general` (`1521789485925531659`, `en`) to `#clips-and-highlights` (`1521789485925531660`, `fr`) and is enabled.
- Mesh Doctor for guild `1521789484956516402` reports `ok` with no issues. Channel cache summaries show both text channels as translation-enabled, each with `translation_mesh_count=1` and no single-route overlap.
- The mesh dry-run fanout test from `#general` to `#clips-and-highlights` produced translation delivery `7669778c-346b-4cad-904f-45f9baab1428` with `status=dry_run` and no error.
- No live target-channel webhook exists yet for guild `1521789484956516402`, and no `runtime.write_mode` guild setting has been requested. Live Discord output therefore remains intentionally locked behind the global `TJARVIS_WRITE_MODE=live`, `/tjarvis live`, and active-webhook gates.
- `tjarvisctl translation groups list|create|enable|disable|test` now covers the headless Translation Mesh setup path without requiring curl.
- `tjarvisctl webhooks list|create|check|send` now covers the headless webhook setup path. Create/check/send call the protected local admin API so the existing admin-secret and live-write gates remain authoritative.
- CLI verification against the live dry-run daemon listed the real smoke mesh and created a second dry-run group delivery `48e866af-51d6-4330-b753-3f5cecc037ea` from `#general` to `#clips-and-highlights`.
- CLI webhook dry-run verification created webhook record `b1aa328c-6c32-4a84-94b8-35e668b9d9c1` for `#clips-and-highlights`, confirmed check was blocked by `TJARVIS_WRITE_MODE is dry_run`, sent a dry-run webhook receipt `8fd831de-c6a9-4caf-96f4-7d1bf4df3c30`, and listed that receipt through `tjarvisctl jobs webhook-deliveries`.
- `tjarvisctl webhooks ensure` now provides an idempotent target-channel webhook setup command. In dry-run it reuses the staged target-channel record; in live mode it prefers an existing active target-channel webhook before creating/checking a new one.
- Dry-run idempotency verification ran `webhooks ensure` twice for `#clips-and-highlights`; both calls reused `b1aa328c-6c32-4a84-94b8-35e668b9d9c1`, reported the expected `TJARVIS_WRITE_MODE is dry_run` blocker, and the guild webhook count remained `1`.
- Post-CLI verification on the Ubuntu host passed `cargo fmt --all --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- `tjarvisctl translation live-smoke-readiness --guild-id ... --source-channel-id ... --target-channel-id ...` now performs a guarded readiness audit for the staged Translation Mesh live smoke without flipping live mode or sending Discord messages.
- Current live-smoke readiness for guild `1521789484956516402`, source `#general`, and target `#clips-and-highlights` confirms daemon readiness, zero blocked Doctor checks, OK source/target channel permissions, enabled smoke mesh membership, and mesh Doctor `ok`.
- The same readiness command reports the remaining intentional blockers: set `TJARVIS_WRITE_MODE=live` and restart `tjarvisd`, create/check an active Discord webhook for `#clips-and-highlights`, and run `/tjarvis live` in the V3 test server.
- `scripts/live-smoke-control.sh` now provides guarded host-run live-smoke control: `status` prints the readiness audit, `arm --confirm LIVE_TJARVIS_V3` sets `TJARVIS_WRITE_MODE=live`, restarts `tjarvisd`, and ensures/checks the target webhook, and `disarm` restores global dry-run mode and restarts the daemon.
- Script verification confirmed `status` reports the current staged dry-run state, `arm` refuses without the exact confirmation text, `.env` remained `TJARVIS_WRITE_MODE=dry_run`, and the running daemon still reports `write_mode=dry_run`.
- `tjarvisctl translation live-smoke-observe --guild-id ... --source-channel-id ... --target-channel-id ...` now summarizes the post-message evidence needed for the live Translation Mesh smoke: matching translation deliveries, target-channel webhook deliveries, translation message links, and reaction mirror receipts.
- Current observer verification against the staged dry-run test guild reports two matching dry-run translation deliveries, one dry-run target webhook receipt, zero message links, zero reaction mirrors, and correctly leaves `ready_for_reply_reaction_smoke=false` until a non-dry-run translation send materializes a message link.
- The private admin owner console now renders real `/admin/events` and `/admin/onboarding` pages instead of locked roadmap placeholders.
- `/admin/events` exposes event source creation, source enable/disable, source ingest enqueue, scheduled announcement creation, event announcement dry-run controls, channel selectors, and per-message alias/avatar identity fields.
- Event source config can now carry `announcement_channel_id`, `alias`, and `avatar_url`; ingested event rows preselect the source's default announcement channel and webhook identity where available.
- `/admin/onboarding` exposes welcome/arrival and departure/goodbye rule creation, channel selectors, alias/avatar identity fields, enable/disable buttons, and dry-run preview tests using the existing onboarding template renderer.
- Onboarding and event announcement dry-run receipts now preserve the exact webhook payload identity (`username`/`avatar_url`) that live delivery should use once the corresponding live executor is armed.
- Scheduled announcement live dispatch now falls back to the latest active webhook for the selected channel when the scheduled content does not embed a specific `webhook_id`; if no active webhook or live-write gate is present, it remains dry-run.
- The host daemon was rebuilt and restarted through `scripts/live-smoke-control.sh disarm`, keeping `TJARVIS_WRITE_MODE=dry_run`. Runtime smoke confirmed `/admin/events`, `/admin/onboarding`, `/ready`, and `/api/status` on `127.0.0.1:8787`.
- Post-slice verification on the Ubuntu host passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Discord gateway member join/leave handling now processes enabled welcome/departure rules when the Guild Members intent is active.
- Join/leave onboarding delivery renders the stored template, applies the configured alias/avatar webhook identity, resolves the active webhook for the rule channel when live is requested, records a `webhook_deliveries` receipt, and enqueues the existing `webhook.delivery` worker.
- Onboarding delivery stays dry-run unless global env live mode, guild `/tjarvis live`, and an active channel webhook are all present; bot users are ignored for onboarding messages.
- The host daemon was rebuilt and restarted again in dry-run with the onboarding gateway handlers loaded. Logs show Discord gateway ready and five dev-guild commands registered.
- Post-onboarding-gateway verification on the Ubuntu host passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Manual event announcements from `/api/events/{id}/announce` and `/admin/events` now create queued webhook delivery jobs instead of dry-run-only receipts.
- Manual event announcements use the selected channel, alias/avatar webhook identity, guild live request, global write mode, and active channel webhook to decide live versus dry-run delivery.
- `event_posts` now materialize final webhook worker status (`dry_run`, `sent`, `failed`, or `blocked`) and live Discord message ids when the `webhook.delivery` worker finishes.
- The host daemon was rebuilt and restarted again in dry-run with worker-backed event announcements loaded.
- Post-event-announcement verification on the Ubuntu host passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- A forward migration adds delivery fields to `event_reminders`: selected channel, webhook payload content, paired webhook delivery id, and final Discord message id.
- `/api/events/{id}/reminders` now creates durable event reminder jobs for ingested event instances. The default reminder payload is generated from the event announcement preview and preserves the selected alias/avatar identity.
- `/api/events/reminders` and `/api/events/reminders/{id}` expose admin-read reminder history.
- `/admin/events` now has a per-event reminder date/time input and `Remind` action beside immediate announcements, plus an Event Reminders history table.
- `events.reminder.dispatch` jobs now resolve the selected channel's active webhook, create a downstream `webhook.delivery` receipt/job, and stay dry-run when global live-write blockers or active webhook blockers are present.
- `webhook.delivery` now materializes final reminder status (`dry_run`, `sent`, `failed`, or `blocked`) and Discord message ids back into `event_reminders`.
- The event reminder migration was applied on the Ubuntu host, and the host daemon was rebuilt/restarted through `scripts/live-smoke-control.sh disarm`, keeping `TJARVIS_WRITE_MODE=dry_run`.
- Current live-smoke daemon PID is `589026` on `100.72.197.69:8787`; `/ready` and `/health` return OK, Discord gateway is ready, five dev-guild top-level slash commands are registered, and global write mode remains `live` for the intentional Translation Mesh smoke.
- Current credentialed preflight reports PostgreSQL OK, LibreTranslate OK with 50 languages, Discord configured, channel cache populated, zero blocked Doctor checks, source/target channel readiness OK, Mesh Doctor OK, global and guild write mode `live`, an active target webhook, and `ready_for_live_message: true`.
- `tjarvisctl discord channels sync --guild 1521789484956516402` synced six channels/categories. `discord channels doctor --guild 1521789484956516402` reports all six ready.
- Latest verification on the Ubuntu host passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Discord role cache is now part of guild/channel sync. The test guild currently exposes cached roles for `TJARVIS V3` and `@everyone`, and `/api/discord/guilds/1521789484956516402/roles` feeds the owner console.
- `/admin/setup?guild_id=1521789484956516402` includes a Frontend RBAC role selector backed by cached Discord roles. This stores the frontend role policy and now feeds Discord-login enforcement when `TJARVIS_ADMIN_MODE=discord_rbac`.
- Onboarding auto-role rules and assignment receipts are implemented in the owner console, API, database, Discord join handler, and `onboarding.autorole.assign` worker. The worker now re-checks global live mode, current guild live mode, Discord token, Manage Roles permission, and bot-role hierarchy before any live Discord role grant; explicit previews remain `dry_run`, while unsafe live attempts become `blocked`.
- Reaction Roles now has owner-console binding and assignment receipt tables, an enable/disable API, gateway queueing for reaction add/remove, and a guarded `roles.reaction.assign` worker. Host smoke created a disabled fake binding `43ae332e-32d2-46ce-8996-a235bc7c59cb`, proved message/emoji matching, queued add assignment `7ca859c4-c63b-4243-9444-1ced84aa7a59` to terminal `blocked` under global dry-run, and queued remove assignment `ac9f11cb-e026-4cdd-8d36-acd58bd33861` to terminal `dry_run`; no Discord role mutation was attempted.
- Browser QA for `/admin/reaction-roles?guild_id=1521789484956516402` passed through a loopback-only temporary dry-run daemon: desktop page identity/sections/console/no-overflow passed, 390px mobile page and scrolled binding/receipt table passed with no page-width overflow, and the enable interaction worked using a disposable temporary admin secret. The temporary daemon and SSH tunnel were stopped after QA; the smoke binding was disabled again.
- Role panel publishing now has a real queued webhook-delivery path. `POST /api/roles/panels/{id}/publish` builds the stored panel preview, validates the webhook payload, chooses send versus edit from `message_id`, records a `roles` webhook delivery/job, and audits the publish queue. `webhook.delivery` materializes live `sent` outcomes back into `role_panels.message_id` and `enabled=true`; dry-run/blocked/failed outcomes do not fake a Discord message id.
- `/admin/role-panels` now renders configured panels with option counts, channel/message state, Publish and Enable/Disable actions, and webhook delivery live data.
- Host API smoke through a loopback-only temporary dry-run daemon created role panel `51f6c7a7-6294-4712-9317-e7abdc132a08`, added a `TJARVIS V3` role option, queued delivery `83d8c5ed-b8c1-4d9c-a792-a5ed645bad7d`, and observed terminal `dry_run` with worker note `no Discord webhook request was sent`; the panel remained `enabled=false` with `message_id=null`.
- Browser QA for `/admin/role-panels?guild_id=1521789484956516402` passed through the same isolated dry-run daemon: desktop page identity/content/console passed, exact Publish button interaction queued delivery `b71eeb75-038e-4cba-afe7-0e081a54f17e`, refreshed live data showed terminal `dry_run`, 390px mobile page had no page-level horizontal overflow, and the temporary daemon/tunnel were stopped after QA.
- `/admin/events` now has a richer Discord-style composer and preview: optional role mention, webhook alias/avatar, heading, subheading, one-line copy, and activity-list copy.
- The owner console UI received a visual pass: animated TJARVIS V3 orbit/comet brand mark based on the earlier login/header direction, icon navigation, active page icon treatment, dark glass shell, flatter panels, modern `Geist`/`Inter`/`Aptos`/system font stack, mobile app shell, stronger focus states, and reduced-motion handling.
- Earlier browser QA confirmed `/admin/setup` and `/admin/events` render without console warnings/errors, desktop and mobile viewports have no page-width overflow, the role selector includes the cached `TJARVIS V3` role, and the Events preview updates from form input without sending Discord messages.
- Framework decision recorded: keep the V3 owner console on Rust + Axum + Leptos SSR. Dioxus is deferred unless TJARVIS later needs a native desktop/mobile app.
- The host daemon was rebuilt and restarted through `scripts/live-smoke-control.sh disarm`, keeping `TJARVIS_WRITE_MODE=dry_run`. That daemon PID was `347023` at the time; `/ready` returned OK.
- Latest full verification after the admin UI/RBAC/events/onboarding polish passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- A forward migration adds recurring event series and occurrence tracking through `event_series` and `event_series_occurrences`.
- `events.series.materialize` jobs now materialize weekly, biweekly, and triweekly recurring calendar posts and reminder posts into the existing scheduled announcement pipeline, then queue a future top-up job while the series remains enabled.
- Recurring event series support IANA timezones, Monday-Sunday send day, local send time, optional end date, role mention, alias/avatar identity, per-day activities, and reminder offsets.
- `/api/events/series` now supports protected create/list and enable-disable controls.
- `/admin/events` now includes a Recurring Calendar form, per-day Monday-Sunday activity editor, reminder presets/custom offsets, series table, and preview support from both recurring and one-shot event forms.
- Rendered QA of `/admin/events?guild_id=1521789484956516402` passed on desktop `1280x760` and mobile `390x844` with no console warnings/errors and no horizontal overflow. The preview updated from heading, subheading, line, Monday/Wednesday activities, and cached `TJARVIS V3` role mention.
- Latest full verification after the recurring calendar slice passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Discord OAuth admin login/session enforcement is implemented for `TJARVIS_ADMIN_MODE=discord_rbac`.
- The owner console now exposes `/admin/auth/discord/start`, `/admin/auth/discord/callback`, `/admin/auth/logout`, and `/api/admin/session`.
- Discord-login RBAC uses OAuth `identify` for user identity and the V3 bot token to fetch the logged-in user's guild-member role ids, then grants sessions through `DISCORD_OWNER_USER_ID` owner bypass or the saved `admin.rbac` role policy from `/admin/setup`.
- In `discord_rbac`, admin pages, `/api/status`, `/api/doctor`, and protected admin writes require a signed HTTP-only Discord admin session cookie; shared-secret writes remain for `tailscale_only` mode only.
- Rendered QA of the Discord-login page passed on an isolated `discord_rbac` server at desktop `1280x760` and mobile `390x844` with no Tjarvis console warnings/errors, no horizontal overflow, clean SVG icon rendering, and a verified redirect to Discord OAuth with `scope=identify`, callback URI, signed state, and HTTP-only state cookie.
- Unauthenticated `discord_rbac` API checks now return `401 Discord admin session required` for `/api/status`, `/api/doctor`, and protected RBAC writes.
- Latest full verification after the Discord-login RBAC slice passed `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Translation Mesh live-smoke setup has been refreshed for the handover source/target pair. The active group is `V3 handover live smoke mesh` (`f00f9563-40b9-446d-8924-82e9cd556786`) linking `#general` (`1521789485925531659`, `en`) to `#clips-and-highlights` (`1521789485925531660`, `fr`).
- The target channel now has an active managed webhook record `94ec8e16-b40a-4453-ad0b-5dced7139cc0`, guild requested write mode is `live`, and `tjarvisctl translation live-smoke-readiness --guild-id 1521789484956516402 --source-channel-id 1521789485925531659 --target-channel-id 1521789485925531660` reports `mesh_doctor: status=ok` and `ready_for_live_message: true`.
- `tjarvisctl translation live-smoke-readiness` now evaluates Mesh Doctor locally from database state instead of calling the session-protected admin API, so Discord RBAC stays enforced and the CLI no longer emits a false 401 warning during live-smoke readiness checks.
- Automod live execution has its first guarded worker slice. Discord Gateway user messages are evaluated against enabled automod rules, live-mode actions are recorded in `automod_detections`/`automod_actions`, and queued jobs use the new `automod.action.execute` worker.
- A forward migration adds `automod_actions.job_id` and `channels_cache.bot_can_manage_messages`. Channel sync now caches the bot's Manage Messages permission so live `delete` actions are preflighted before any Discord REST delete request.
- `automod.action.execute` supports terminal `log`, guarded live `delete`, moderation `warn`/`timeout` materialization, and local `escalate` materialization. Live deletes require global live mode, guild live mode, a bot token, a source message id, a synced source channel, and cached Manage Messages permission. Missing gates mark the action `blocked`; Discord failures mark it `failed` for normal job retry.
- Automod `warn` and `timeout` now create linked moderation cases/actions through an idempotent materialization path. Warn flows through the moderation worker into a durable local warning with no Discord REST write; timeout flows into the existing guarded moderation timeout worker and still requires explicit duration metadata plus the moderation permission/role-hierarchy gates before any Discord REST request.
- Automod `escalate` now records a linked moderation case and `automod_escalations` row instead of being reported as unsupported. Richer escalation ladders and case policy automation remain future work.
- Automod worker status transitions now write audit log rows under `module_key = automod`, so initial detection and final worker outcome are both inspectable.
- Host verification after the Automod executor slice passed `cargo fmt --all -- --check`, `cargo check -p tjarvis_discord`, `cargo check -p tjarvis_jobs`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`.
- The migration was applied on the host, Discord channel cache was refreshed for guild `1521789484956516402` with 14 channels and 5 roles, and the daemon was rebuilt/restarted as PID `558550`. `/ready` reports `{"status":"ready","database_ready":true,"error":null}` and the Discord gateway is ready.
- Moderation live execution has its first guarded worker slice. `POST /api/moderation/cases/{id}/actions` remains dry-run by default, but an explicit `{"dry_run":false}` records a queued live action and creates a durable `moderation.action.execute` job.
- A forward migration adds `moderation_actions.job_id` and `warnings.moderation_action_id`. Warning rows are linked back to the moderation action with a partial unique index so worker retries do not duplicate warnings.
- `moderation.action.execute` currently supports local `warn` and Discord `timeout`. `warn` records a durable warning and requires no Discord REST write. `timeout` requires global live mode, guild live mode, bot token, target user id, `metadata.duration_seconds` (or minutes/hours aliases), Moderate Members permission, and bot role hierarchy above the target member.
- Kick, ban, unban, purge, slowmode, and lock remain explicitly blocked as unsupported live moderation actions until their REST methods, permission preflights, and UI proof are implemented.
- Host verification after the Moderation executor slice passed `cargo fmt --all -- --check`, `cargo check -p tjarvis_db`, `cargo check -p tjarvis_discord`, `cargo check -p tjarvis_jobs`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`.
- The moderation migration was applied, the daemon was rebuilt/restarted as PID `564724`, and `/ready` reports `{"status":"ready","database_ready":true,"error":null}`. A controlled worker smoke inserted queued warn action `97a2119d-a41a-46d2-8d69-12bfc5ed6b4f`; job `2ef22683-f6a5-40d0-9c7b-863f9ee7717d` succeeded, the action reached `warned`, and warning `6cc369f1-d9b3-42e2-9a06-9b61bcfde3e4` was created. No Discord REST moderation write was performed during that smoke.
- The final handover UI shell pass is deployed in `tjarvis_ui`: the mobile app bar, module drawer, bottom navigation, account control, table/form containment, focus states, scroll lock, safe-area spacing, and 44px touch targets were tightened without changing the Rust/Axum/Leptos SSR direction.
- Static-render browser QA covered 25 owner-console routes across `320x568`, `375x812`, `390x844`, `430x932`, `768x1024`, `1024x768`, `1280x720`, `1440x1000`, `1920x1080`, and `2560x1440`. All 250 route/viewport combinations finished with zero console warnings/errors, zero horizontal overflow, a maximum mobile app-bar height of 57px, and minimum mobile target height of 44px.
- Live unauthenticated browser QA of `/admin/guide?guild_id=1521789484956516402` correctly reached the Discord-login page in `discord_rbac` mode; `/ready` and `/health` stayed public and OK.
- Final host verification after the UI shell pass passed `cargo fmt --all -- --check`, `cargo check -p tjarvis_ui`, `cargo check -p tjarvisd`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`. The daemon was rebuilt/restarted as PID `582527`; `/ready` reports `{"status":"ready","database_ready":true,"error":null}` and `/health` reports status `ok`.
- A forward migration links Automod actions to materialized moderation cases/actions and escalation rows. Host verification after the Automod materialization slice passed `cargo fmt --all -- --check`, targeted crate checks for `tjarvis_automod`, `tjarvis_db`, `tjarvis_jobs`, `tjarvis_discord`, `tjarvis_web`, and `tjarvis_ui`, then `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`.
- The daemon was rebuilt/restarted as PID `589026`; `/ready` and `/health` return OK. A controlled no-Discord-REST worker smoke inserted Automod warn action `8c9e05a9-fced-4302-970e-60e61c5429d0`; `automod.action.execute` materialized moderation case `4` and moderation action `61b2a521-e0ca-4fa1-b08a-f054c9285aa5`; `moderation.action.execute` completed `warned` and warning `a97d35e3-9fb0-4514-acc7-06589b65dc0a` was recorded. Audit rows exist for `moderation.case.create_from_automod`, `moderation.action.record_from_automod`, `automod.action.execute`, and `moderation.action.execute`.
- Browser QA for the updated `/admin/automod` form passed at `390x844` using the static render harness: no console warnings/errors, no horizontal overflow, 57px mobile app bar, no visible sub-44px controls, and the new `Timeout seconds` and `Escalation level` fields render.
- `moderation.action.execute` now supports guarded Discord `kick`, `ban`, and `unban` in addition to local `warn` and guarded Discord `timeout`. `kick` requires global live mode, guild live mode, bot token, target member fetch, cached Kick Members permission, and bot role hierarchy above the target member. `ban` requires the same live gates plus cached Ban Members permission, target member hierarchy, and bounded delete-message metadata. `unban` requires live gates and guild-level Ban Members permission; a missing ban is treated as a terminal no-op instead of a retry loop.
- Ban delete-message metadata is accepted through second/minute/hour/day aliases and is bounded to Discord's 0-7 day range before any REST request is attempted.
- The moderation owner-console action selector now exposes `Unban` and no longer offers the stale `Note` action. Shared admin controls were tightened so visible links, buttons, form inputs, summaries, and table actions maintain a 44px target floor across the moderation QA matrix.
- Host verification after the moderation member-action slice passed `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build -p tjarvisd`.
- A controlled no-Discord-mutation worker smoke inserted fake-target `kick` action `aa00cb4d-ac12-4a3b-89c1-b25d224d54eb`. Job `56029344-ad78-48f8-9d24-38ac46cd6da3` reached terminal `blocked` at target-member role preflight with `failed to fetch target member roles for moderation preflight: failed to fetch Discord guild member for RBAC`; the `moderation.action.execute` audit row exists and no kick REST mutation was attempted.
- Static-render Browser QA for `/admin/moderation` passed at `390x844`, `768x1024`, and `1366x768`: no console warnings/errors, no horizontal overflow, no visible sub-44px controls, and the action selector renders `Warn`, `Timeout`, `Kick`, `Ban`, and `Unban` with no `Note` option.
- The latest safety disarm rebuilt/restarted `tjarvisd` as PID `597827`, bound on `100.72.197.69:8787`. `/ready` and `/health` return OK on that address. Global `TJARVIS_WRITE_MODE` is now `dry_run`; the guild still has `/tjarvis live` requested and the target webhook is active, but live-smoke status correctly reports blocker `set TJARVIS_WRITE_MODE=live and restart tjarvisd` and `ready_for_live_message: false`.
- Polls/Giveaways lifecycle is now verified against the host. The existing DB/API/UI/worker slice supports poll results, manual poll close, giveaway close, giveaway winner draw, reroll, winner disqualification, winner audit rows, lifecycle jobs, and webhook delivery receipts for publish/update messages. In global dry-run, Discord delivery jobs materialize to `dry_run` without sending.
- Manual lifecycle smoke ran through an isolated loopback `tailscale_only` daemon with Discord gateway disabled and global `TJARVIS_WRITE_MODE=dry_run`: poll `f71cb412-f3c6-40af-861a-d83f5e6f8a26` closed with results `Alpha=1`, `Beta=0`; giveaway `ffe4ad8e-f79d-44a3-b89b-6fcd148b4a68` closed, drew, rerolled, then disqualified winner `100000000000000102`, leaving the giveaway back in `closed` state with audit/dry-run delivery receipts.
- Scheduled lifecycle worker smoke also passed after the normal worker cadence: poll close job `a0d2d887-66c1-4d30-b080-34f94670a141` and giveaway lifecycle job `530231cb-c299-4b08-bf69-79efbcc7761f` both reached `succeeded` on attempt 1; poll `01530457-c23e-4753-938e-fe8418b23573` reached `closed`; giveaway `418f6cf1-87f3-4656-b0a7-f8914c18e829` reached `drawn` with winner `100000000000000302`; linked polls-module webhook deliveries reached terminal `dry_run` and polls audit rows exist.

## Next

- Run `/tjarvis status` and `/tjarvis doctor` in the V3 test server while the host daemon is running.
- When ready for the final live Translation Mesh smoke, run `scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3`, confirm `/tjarvis live` in the V3 test server if needed, send one human message in `#general`, then run `tjarvisctl translation live-smoke-observe --guild-id 1521789484956516402 --source-channel-id 1521789485925531659 --target-channel-id 1521789485925531660` and verify live translated webhook output, translation receipts, webhook receipts, and message links.
- After a message link exists, reply/react to prove reply context and reaction mirror receipts.
- Current safety state is already disarmed with global `TJARVIS_WRITE_MODE=dry_run`; keep it that way unless actively starting the live smoke.
- Prove the new Events and Onboarding owner-console controls with real admin UI clicks or equivalent protected API calls.
- Prove onboarding join/leave with a real test account leaving/joining or an equivalent controlled Discord test after creating/enabling rules and active webhooks for their channels.
- Continue Jobs with automod delayed actions, webhook cleanup, retention, and broader lifecycle cleanup.
- Continue Events with RSVP/scheduled-event sync, live recurring calendar proof, and richer event-post history.
- Prove the real Discord OAuth callback with the production V3 Discord app's `DISCORD_CLIENT_SECRET` and registered `<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback` redirect URI.
- Continue Automod with richer rule coverage, exemption rules, UI readiness updates, real Discord human-message proof for a safely controlled live action, and a controlled timeout proof against a safe target user.
- Continue Moderation with real test-guild proof for controlled timeout/kick/ban/unban, purge/slowmode/lock executors, UI live controls, and deeper permission Doctor checks.
- Continue Onboarding with a real join/leave and autorole live smoke using a target role below the TJARVIS bot role.
- Continue Roles with real Discord proof for reaction-role add/remove against a safe target role below the bot role, live proof for role-panel publish/edit output, and later button/select/exclusive-group roles.
- Prove Polls/Giveaways live Discord publish/update output in the test guild after intentionally re-arming global live mode and confirming active channel webhook readiness.
- Replace remaining dry-run module executors with live Discord workers once final V3 secrets and permission checks are ready.
