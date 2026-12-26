# Decisions

## PostgreSQL From Day One

V3 uses PostgreSQL as the launch source of truth. SQLite, Turso/libSQL, Neon, and Supabase are not launch production databases for this project.

## Docker Image

`postgres:18-alpine` is used for the initial Compose database. The tag was checked on the target host before implementation.

PostgreSQL 18 stores data under a major-version-specific directory, so the Compose volume is mounted at `/var/lib/postgresql` rather than `/var/lib/postgresql/data`.

## Rustls

SQLx and HTTP-facing dependencies use Rustls-compatible feature sets where practical. The host does not require `libssl-dev` for the initial foundation.

## Admin Binding

The initial daemon binds to `127.0.0.1:8787`. Public unauthenticated admin access is not allowed.

## LibreTranslate

LibreTranslate runs as a private Docker Compose service. The host maps `127.0.0.1:5000` only for local verification; V3 code reads the provider URL from `LIBRETRANSLATE_URL`.

## Webhook Token Storage

Live Discord webhook tokens are sealed with a key derived from `TJARVIS_WEBHOOK_TOKEN_KEY` before PostgreSQL storage. Missing token-key configuration blocks live webhook create/check/send while dry-run registry and receipt paths remain available.

## Admin UI

The private admin surface is Rust-rendered through `tjarvis_ui` using Leptos SSR and mounted from Axum at `/admin`. The first UI slice is data-backed and intentionally avoids fake charts or placeholder metrics; locked pages show real readiness/module state until their richer controls are implemented.

## Backup API

The HTTP backup endpoint enqueues a durable PostgreSQL `backup.create` job. The worker and CLI share one implementation. Both use the configured database, verify the archive before publishing it and keep credentials out of command-line arguments. The non-root daemon image includes PostgreSQL 18 client tools.

A missing local tool can use the verified development Compose instance only when its database, user, explicit loopback endpoint and container identity match. Command failures never switch databases. See [the backup guide](BACKUP_RESTORE.md).

## Webhook Delivery Jobs

Webhook sends are modeled receipt-first through `webhook_deliveries`. The `webhook.delivery` job reprocesses a durable receipt rather than accepting ad-hoc send payloads, so operators can audit the original request, queue/retry it, and inspect the final status from PostgreSQL.

Dry-run receipts remain dry-run even after a mode change. The global and guild switches must both explicitly allow Live. The worker checks guild and module state, target ownership and the active webhook again before delivery. Browser Test actions can restrict execution further. No client request can raise the daemon's write limit.

A non-idempotent webhook POST takes a durable reservation. An unreadable acknowledgement, lost reply or server-side failure can follow an accepted message. The worker marks the receipt for reconciliation and stops automatic replay. A confirmed rate limit or connection failure may retry within the job budget. Review the destination before explicitly enqueuing an uncertain delivery. A completed worker job may therefore have a failed or blocked delivery receipt.

## Event Source Ingest Jobs

Event feed polling is modeled as `events.source.ingest` jobs against durable `event_sources`. The worker reads source-owned configuration (`payload`, `feed_payload`, `url`, or `feed_url`), records every attempt in `event_source_runs`, and inserts normalized events through the same PostgreSQL path as manual ingest.

Ingestion locks the enabled source and commits its run, event records and instances as one transaction. For a nonempty external ID or ICS UID, the source and start instant identify a repeated occurrence. Re-import updates it in place, preserving links to posts and RSVPs. Different start times remain distinct. Entries without IDs remain independent. Preview is read-only. Reminder and announcement delivery use separate jobs.

Recurring materialization links occurrences to dispatch jobs and the next top-up in one transaction. A superseded job cannot replace the current chain. A missing legacy link is repaired only when no matching unlinked announcement is present. Otherwise the worker records `events.series.repair_required` for an operator and leaves both records untouched. Pausing a series gates both dispatch and final delivery.

## Scheduled Announcement Dispatch Jobs

Scheduled announcements use a two-step job boundary. `scheduled.announcement.dispatch` owns due-time evaluation and creates a durable `webhook_deliveries` receipt, while `webhook.delivery` owns the final dry-run/live send result.

For one-off announcements and event reminders, the dispatch job carries the Test restriction from enqueue. A later mode change can disarm a Live request. It cannot promote a Test request. The dispatcher verifies the owning job ID while holding the schedule row lock. Recurring series still evaluate each occurrence when due. Pre-existing jobs without a mode field keep their previous dispatch-time behavior.

This keeps schedule state, audit rows, delivery receipts, and retry behavior inspectable in PostgreSQL. The worker uses the specified webhook or the active identity for the selected channel. Without a usable target or with a Doctor blocker the worker records a dry run. The final receipt updates the source schedule only if the original job, guild, channel and announcement ID still match.

## Discord Command Registration

The first Discord command slice registers guild-scoped slash commands into `DISCORD_DEV_GUILD_ID` during gateway startup. Guild-scoped registration keeps iteration fast and avoids global command propagation delays until the V3 bot has been verified with real new credentials and permissions.

The initial operator catalog is intentionally small and high-signal: status, Doctor, write-mode request, module status, backup status, translation route/group controls, event status, automod status, and moderation case lookup.

## Doctor Reporting

Guild-specific checks use `tjarvis_doctor::run_for_guild`. Instance-only checks use `tjarvis_doctor::run_initial`. CLI output prints check keys, status, messages, and fix hints, while never printing secrets.

## Discord Test Server Preflight

Doctor owns the safe Discord setup bridge before live writes. It can build the V3 bot invite URL from `DISCORD_APPLICATION_ID`, and when a new V3 bot token/dev guild are configured it probes Discord REST for token validity, dev-guild visibility, and registered command count.

These checks report only accepted/rejected/reachable state plus public Discord ids/names. They do not print bot tokens, and they keep live-mode decisions gated behind Doctor rather than relying on manual Developer Portal inspection.

## Safe Discord Env Setup

`scripts/setup-v3-discord-env.sh` is the operator-owned bridge from a fresh Discord Developer Portal bot to the V3 `.env`. It prompts for the new V3 bot token with hidden input, validates it through Discord REST, backs up any existing `.env` without printing it, writes the new `.env` atomically with `0600` permissions, keeps write mode at `dry_run`, and prints the test-server invite URL.

The generated host `.env` uses `DATABASE_URL=postgresql://...@127.0.0.1:5432/tjarvis`, `LIBRETRANSLATE_URL=http://127.0.0.1:5000`, and `TJARVIS_BACKUP_DIR=/home/terry/tjarvis-v3-rust/backups` so `cargo run -p tjarvisctl ...` and host-run `tjarvisd` work from SSH. Docker Compose continues to override the daemon container's `DATABASE_URL` to `postgresql://...@postgres:5432/tjarvis`, `LIBRETRANSLATE_URL` to `http://libretranslate:5000`, and `TJARVIS_BACKUP_DIR` to `/app/backups` inside the private Compose network.

The Translation Mesh invite permission set is intentionally not Administrator. It includes the minimum milestone permissions for visible channel census, webhook output, message/reaction handling, attachments, embeds, external emojis, and slash commands. Later modules add their own permissions through Doctor checks.

## Discord Channel Census Cache

The owner console reads Discord guild/channel state from PostgreSQL, not from fake UI fixtures. Channel sync uses Discord REST to fetch bot-visible channels, compute the bot's effective channel permissions from guild roles and channel overwrites, and cache the result in `channels_cache`.

Sync marks old channel rows deleted before upserting the currently visible set. That keeps the admin UI honest about what the bot can currently see while preserving room for last-error/history surfaces.

The cache records webhook health and Translation Mesh summary fields alongside permission readiness so guild, channel, Doctor, and mesh setup pages can share one inspected source of truth.

## Admin Guild And Channel Console

The admin owner console exposes `/admin/guilds` and `/admin/channels` as server-rendered Rust pages backed by the Discord cache. The pages show real cached guild rows, channel readiness, webhook state, Translation Mesh summary fields, last sync/error state, and per-channel detail selected through query parameters.

The console does not invent activity charts or synthetic server metrics. Until real Discord credentials are configured and a live channel sync runs, the pages show the existing PostgreSQL cache and empty channel states.

## Translation Mesh Channel Summary

Translation route/group mutations refresh the channel cache instead of making the owner console recompute mesh state on every render. This keeps per-channel language, enabled translation state, mesh membership count, and single-route count inspectable from one PostgreSQL row.

The mesh Doctor treats enabled mesh membership plus enabled single-route overlap as blocked before live fanout. Multiple language assignments on the same channel are warnings unless they also create a mesh/route conflict.

## Translation Message Fanout

Gateway message fanout is receipt-first. A matching Discord user message is translated through LibreTranslate, recorded in `translation_deliveries`, and then handed to `webhook.delivery` through a durable `webhook_deliveries` receipt instead of sending directly from the gateway handler.

Live fanout requires live write gates, no source-channel mesh conflict, and an active target-channel webhook. If any of those are missing, the translation receipt remains dry-run. Bot messages, webhook messages, empty messages, and known looped messages are ignored before planning.

`webhook.delivery` materializes its outcome back into the translation receipt. Dry-run, blocked, failed, and sent outcomes update `translation_deliveries`; successful live sends also insert a `message_links` row connecting the original Discord message to the translated webhook message.

When an inbound Discord message is itself a reply, fanout resolves existing `message_links` in either direction. If a target-side translated counterpart is known, the outgoing translated content is prefixed with a safe Discord message URL and the receipt records source/target reply metadata. Discord's current Execute Webhook payload does not expose `message_reference`, so native webhook reply objects are intentionally not sent until the official API supports them.

Translated webhook payloads include optional Discord webhook `username` and `avatar_url` overrides from the source author. The display name is trimmed and capped to Discord's webhook username limit, avatar overrides are restricted to HTTP(S) URLs, and allowed mentions remain disabled in the payload. The identity fields live in the durable `webhook_deliveries.request_metadata` receipt so operators can inspect exactly what would be sent before live mode is enabled.

Reaction mirroring follows the same receipt-first model. Gateway reaction add/remove events create `translation_reaction_mirrors` rows through existing `message_links` and enqueue `translation.reaction_mirror` jobs. The worker dry-runs while write gates or Discord credentials are missing, then performs live bot reaction add/remove calls only when live gates are clear.

Translation delivery retry is also receipt-first. Operators enqueue a translation delivery by id; V3 finds the paired `webhook_deliveries` row, refuses already queued or already sent translation receipts, queues a new `webhook.delivery` job, clears the prior receipt errors, and records an audit row under `module_key = translation`. Retry reuses the translated payload already stored in the webhook receipt instead of re-calling the translation provider.

Current route/group setup uses the latest active webhook for the target channel when no explicit webhook is attached to the route/group record. Reply behavior should stay on the receipt-backed URL context path unless Discord adds native reply support to incoming webhook execution.

## Legacy Retirement

V3 is the only active TJARVIS lineage on the host. Pre-V3 directories and old Docker runtime state are not part of V3 operation and must not be used as source, configuration, or secret material.

The retired material was moved out of active `/home/terry` paths into `/home/terry/legacy-archive/tjarvis-pre-v3-20260701T040920Z`, and old pre-V3 Docker volumes/networks were removed. V3 uses only `/home/terry/tjarvis-v3-rust` plus the `tjarvis-v3` Compose project.
