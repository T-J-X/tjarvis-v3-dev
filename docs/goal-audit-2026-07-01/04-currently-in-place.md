# Currently In Place

## Core Platform

- Rust workspace with planned V3 crates.
- PostgreSQL 18 through Docker Compose.
- SQLx migrations and DB pool.
- `tjarvisd` daemon with Axum HTTP server.
- Structured tracing.
- Config parsing and validation.
- Owner-console binding model.
- `.env.example` for fresh V3-only secrets.

## CLI

`tjarvisctl` currently supports:

- `status`
- `doctor`
- `discord invite-url`
- `discord live-smoke-preflight`
- `discord live-smoke-checklist`
- `discord guilds`
- `discord channels sync/list/doctor`
- `db migrate`
- `db check`
- `backup create/list/verify/restore`
- `config validate/snapshot`
- `translation languages/test`
- `jobs list/retry`
- `jobs webhook-deliveries`
- `jobs enqueue-webhook-delivery`
- `jobs enqueue-event-source-ingest`
- `jobs schedule-announcement`
- `jobs scheduled-announcements`

## Admin UI

- Rust/Leptos SSR, mounted at `/admin`.
- Data-backed Overview, Setup, Modules, Guilds, Channels, Translation, Events, Onboarding, Webhooks, Logs, Doctor, and Backups pages.
- Animated TJARVIS V3 orbit/comet brand mark, icon navigation, dark glass shell, flatter data panels, modern font stack, mobile app shell, and reduced-motion handling.
- Setup page includes Frontend RBAC role-policy selection backed by cached Discord roles.
- Events page includes source ingest, scheduled announcements, reminders, role mentions, alias/avatar identity, and a Discord-style composer preview.
- Onboarding page includes welcome/departure rules, alias/avatar identity, auto-role rules, assignment receipts, and dry-run tests.
- Roadmap pages that are still incomplete are visibly locked and show real readiness/module state.
- No fake metrics.

## Discord

- Serenity/Poise gateway code.
- Initial guild slash command catalog.
- Slash handlers for status, Doctor, dry-run/live requests, modules, backup, translation controls, event status, automod status, and moderation case lookup.
- Invite URL generator and Doctor REST preflight.
- Real Discord gateway/test-guild proof exists for dry-run startup and dev-guild command registration.
- Guild/channel sync and channel Doctor are backed by Discord REST.
- Guild role cache feeds Frontend RBAC and role mention selectors.
- The final live Translation Mesh message proof is still pending.

## Jobs

- Durable PostgreSQL job queue.
- Worker loop with attempts, retries, success/dead state.
- Implemented workers:
  - `backup.create`
- `webhook.delivery`
- `events.source.ingest`
- `scheduled.announcement.dispatch`
- `events.reminder.dispatch`
- `onboarding.autorole.assign`
- `translation.reaction_mirror`

## Modules

- Webhooks: registry, sealed tokens, checks/sends, receipts.
- Translation: provider health, manual test, routes, groups, loop prevention.
- Events: sources, JSON/ICS ingest, normalized events, dry-run announcements, scheduled announcements.
- Automod: invite/mention/caps/regex shadow rules and detections.
- Moderation: cases, notes, dry-run actions.
- Onboarding/Roles: templates, join/leave delivery receipts, auto-role rules/assignments, panels, reaction-role registration, previews.
- Commands: custom templates, aliases, usage/dry-run receipts.
- Tickets/Forms: categories, tickets, form fields, submissions.
- Polls/Giveaways: create/get/vote/entry.
- Levels: settings, awards, member totals, leaderboard, level-role mappings.
- Birthdays: profiles and dry-run announcements.
- Reputation/Economy: reputation events, balances, transactions, shop.
- Music: durable queue/track model and dry-run status changes.
