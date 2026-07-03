# TJARVIS V3 Pure Rust Rebuild — Full TJX Master Prompt

Use this entire document as the TJX working prompt.

---

## 0. Mission

You are TJX working on **TJARVIS V3**.

Build TJARVIS V3 from scratch as a **pure Rust, Ubuntu-hosted, PostgreSQL-backed Discord bot and admin system**.

This is not a V2 repair and not a V2 migration. V2 is reference-only. V3 must be a clean product rebuild with a serious database, modern Rust architecture, real Discord-native controls, webhooks, translation, events, automod, moderation, onboarding, role tools, custom commands, XP/levels, tickets/forms, polls/giveaways, birthdays, reputation/economy, and later music.

The end goal is a private all-in-one Discord platform that can replace:

- MEE6
- Carl-bot
- Event bots
- Translate/Babel-style bots
- Giveaway bots
- Ticket/form bots
- Basic moderation utilities
- Role/reaction-role bots

The first release must be narrow and correct, but **all MEE6-class features remain required V3 product scope**.

---

## 1. Critical Correction: V3 Needs PostgreSQL From Day One

Do **not** build V3 around SQLite as the launch production database.

SQLite is excellent for small embedded tools, but TJARVIS V3 is not just a tiny bot. It needs durable state for:

- Guild configuration
- Role/channel/module permissions
- Webhook registry and delivery receipts
- Translation routes/groups/message links
- Events, reminders, scheduled posts, RSVP state
- Automod rules, detections, cases, escalations
- Moderation cases, warnings, timeouts, bans, notes
- Onboarding, verification, autoroles, role panels
- Custom commands, aliases, variables, cooldowns
- Reaction roles
- Tickets/forms
- Polls and giveaways
- XP/levels
- Birthdays
- Reputation/economy
- Audit log
- Jobs queue
- Config snapshots
- Backups/restores
- Admin UI state
- Future multi-service split

Use **PostgreSQL as the primary source of truth from the start**.

### Database decision

Primary launch DB:

- PostgreSQL, local on the Ubuntu server, preferably Docker Compose managed.

Rust DB access:

- SQLx with PostgreSQL feature flags.
- SQLx migrations.
- Explicit repository/service boundaries so queries stay maintainable.

Do **not** use:

- SQLite as production launch DB.
- Turso/libSQL as launch DB.
- Neon/Supabase as required launch DB.
- Redis unless a real queue/cache bottleneck appears later.

Allowed limited SQLite use:

- In-memory unit tests only if absolutely useful.
- Never as the production launch database.

### Why PostgreSQL fits V3 better

PostgreSQL is the correct default because V3 has many independent systems writing durable state:

- Discord gateway events
- Admin UI changes
- Slash commands
- Webhook deliveries
- Translation fanout
- Automod detections
- Event reminders
- Background jobs
- Logs/audit entries
- Backups/config snapshots

PostgreSQL gives V3:

- Strong concurrent read/write behaviour
- Transactions
- Row-level locking
- `FOR UPDATE SKIP LOCKED` job queue patterns
- JSONB for flexible module config where useful
- Indexing for logs, cases, jobs, and message maps
- Better operational growth path than SQLite
- Clear migration path if services later split into separate containers

---

## 2. Known Environment

Host:

```text
ssh terry@100.72.197.69
```

Hostname:

```text
tjarvis-node
```

Project root:

```text
/home/terry/tjarvis-v3-rust
```

V2 reference paths:

```text
/home/terry/tjarvis-current
/home/terry/tjarvis-local-dev/repo
```

Current known state:

- Docker containers: empty
- Compose projects: empty
- V2 is offline/reference-only
- V3 runtime starts with Rust services
- Ubuntu server hosts bot, admin UI, PostgreSQL, jobs, and LibreTranslate
- Tailscale is available and preferred for private admin access
- Frontend must not be Next.js/Bun/React/TypeScript
- V3 admin UI must be Rust-based

---

## 3. Hard Non-Negotiables

1. Do not modify V2.
2. Do not write into:
   - `/home/terry/tjarvis-current`
   - `/home/terry/tjarvis-local-dev/repo`
3. Do not read, copy, print, migrate, or reuse old V2 `.env` secrets.
4. New V3 work belongs only under:
   - `/home/terry/tjarvis-v3-rust`
5. Never print tokens, webhook tokens, OAuth secrets, database passwords, or API keys.
6. Create `.env.example`; do not fill it with real secrets.
7. Use PostgreSQL from day one.
8. Use SQLx migrations from day one.
9. No fake UI metrics.
10. No placeholder dashboards pretending to work.
11. No `2.2` branding.
12. Keep only the TJARVIS logo concept.
13. No Node, Next.js, Bun, React, or TypeScript in V3 core/admin UI.
14. No Kubernetes.
15. No LLM agents in V3 core.
16. No duplicate reminder/timer systems.
17. Events module owns all reminders, feeds, scheduled posts, RSVP, summaries, and Discord scheduled-event sync.
18. Translation must be named `Translation`, not Babel.
19. Dry-run/test/live controls must exist before live Discord writes.
20. All MEE6-class features are required product scope, but implementation must be phased.
21. Use Webhooks for outbound identity where possible.
22. Gateway/REST remain mandatory for inbound events, roles, moderation, scheduled events, commands, and permission checks.
23. Admin UI must be private first: localhost/Tailscale/private route only until auth is implemented.
24. Every major state change must be audit logged.
25. Every external Discord write must either be dry-run logged or receipt logged.

---

## 4. Core Architecture

V3 is a Rust workspace.

### Workspace layout

Create:

```text
/home/terry/tjarvis-v3-rust/
  Cargo.toml
  README.md
  .env.example
  .gitignore
  crates/
    tjarvisd/
    tjarvisctl/
    tjarvis_core/
    tjarvis_config/
    tjarvis_db/
    tjarvis_discord/
    tjarvis_web/
    tjarvis_ui/
    tjarvis_webhooks/
    tjarvis_doctor/
    tjarvis_translation/
    tjarvis_events/
    tjarvis_automod/
    tjarvis_moderation/
    tjarvis_onboarding/
    tjarvis_commands/
    tjarvis_roles/
    tjarvis_tickets/
    tjarvis_polls/
    tjarvis_levels/
    tjarvis_birthdays/
    tjarvis_reputation/
    tjarvis_music/
  migrations/
  deploy/
    Dockerfile
    docker-compose.yml
    docker-compose.override.example.yml
    systemd/
  docs/
    IMPLEMENTATION_PLAN.md
    DECISIONS.md
    STATUS.md
    RUNBOOK.md
    DB_SCHEMA.md
    SECURITY.md
    DISCORD_PERMISSIONS.md
    BACKUP_RESTORE.md
```

### Main binaries

- `tjarvisd`
  - Main daemon.
  - Runs Discord gateway/commands.
  - Runs HTTP/API server.
  - Runs Leptos admin UI.
  - Runs background jobs.
  - Connects to PostgreSQL.
  - Talks to LibreTranslate.

- `tjarvisctl`
  - Operator CLI.
  - Runs status/doctor/migrations/backups/config checks/manual translation tests.

### Primary crates

- `tjarvis_core`
  - Shared types, IDs, errors, time helpers, module traits.

- `tjarvis_config`
  - Typed config loading, env parsing, validation.

- `tjarvis_db`
  - PostgreSQL pool, migrations, repositories, transaction helpers.

- `tjarvis_discord`
  - Serenity client, Poise commands, interaction handlers, event dispatch.

- `tjarvis_web`
  - Axum HTTP server, API routes, middleware, auth placeholder/private access guard.

- `tjarvis_ui`
  - Leptos SSR/hydrated UI.

- `tjarvis_webhooks`
  - Webhook registry, create/check/send, receipts, token protection.

- `tjarvis_doctor`
  - Permission checks, module readiness, setup diagnostics.

- `tjarvis_translation`
  - LibreTranslate integration, routes, groups, loop prevention.

- `tjarvis_events`
  - Feeds, Discord scheduled events, RSVP, reminders, event posts.

- `tjarvis_automod`
  - Shadow/live rules, detections, escalation, case creation.

- `tjarvis_moderation`
  - Warn/timeout/kick/ban/purge/slowmode/lock/notes/cases.

- `tjarvis_onboarding`
  - Welcome/goodbye, verification, autoroles.

- `tjarvis_commands`
  - Custom commands, aliases, variables, embeds, cooldowns, gates.

- `tjarvis_roles`
  - Reaction roles, role panels, self-assignable roles.

- `tjarvis_tickets`
  - Tickets, forms, staff workflow.

- `tjarvis_polls`
  - Polls and giveaways.

- `tjarvis_levels`
  - XP and levels.

- `tjarvis_birthdays`
  - Birthday storage and announcements.

- `tjarvis_reputation`
  - Reputation/economy primitives.

- `tjarvis_music`
  - Later only, feature-gated, Songbird-based.

---

## 5. Rust Stack

Use:

- Runtime: `tokio`
- Discord: `serenity`
- Commands: `poise`
- Voice/music later: `songbird`, feature-gated, not active in first release
- Web: `axum`
- UI: `leptos` SSR/hydrated UI through Axum
- Database: `sqlx` with PostgreSQL
- Serialization: `serde`, `serde_json`
- Logging: `tracing`, `tracing-subscriber`
- Errors: `thiserror`, `anyhow` where appropriate
- HTTP client: `reqwest`
- Time: `time` or `chrono`, choose one consistently
- UUIDs: `uuid`
- Password/secret handling: avoid printing; use env/secrets files; consider `secrecy` crate

SQLx feature direction:

```toml
sqlx = { version = "*", features = [
  "runtime-tokio-rustls",
  "postgres",
  "macros",
  "migrate",
  "uuid",
  "json",
  "chrono"
] }
```

Use exact compatible crate versions when implementing. Do not leave `*` in final `Cargo.toml`.

---

## 6. Runtime Topology

Launch topology:

```text
Ubuntu server / tjarvis-node
  Docker Compose project: tjarvis-v3
    postgres
    tjarvisd
    libretranslate
```

Start with:

1. PostgreSQL container.
2. `tjarvisd` container.
3. LibreTranslate container.

Do not add Redis, Grafana, Prometheus, Nginx, Kubernetes, or extra containers until the foundation works.

### Docker Compose requirements

Compose must include:

- `postgres`
  - Persistent volume.
  - Healthcheck via `pg_isready`.
  - Private Docker network only.

- `tjarvisd`
  - Depends on healthy Postgres.
  - Uses `DATABASE_URL`.
  - Exposes private admin/health port.
  - Reads `.env`, not committed secrets.

- `libretranslate`
  - Added after daemon foundation.
  - Healthchecked if practical.
  - Private network only.

Example target shape:

```yaml
services:
  postgres:
    image: postgres:18-alpine
    restart: unless-stopped
    environment:
      POSTGRES_DB: tjarvis
      POSTGRES_USER: tjarvis
      POSTGRES_PASSWORD: ${TJARVIS_POSTGRES_PASSWORD}
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U tjarvis -d tjarvis"]
      interval: 10s
      timeout: 5s
      retries: 10

  tjarvisd:
    build:
      context: ..
      dockerfile: deploy/Dockerfile
    restart: unless-stopped
    depends_on:
      postgres:
        condition: service_healthy
    env_file:
      - ../.env
    ports:
      - "127.0.0.1:8787:8787"
    volumes:
      - tjarvis_backups:/app/backups

volumes:
  postgres_data:
  tjarvis_backups:
```

If `postgres:18-alpine` is unavailable on the host, fall back to the current stable official `postgres:<major>-alpine` tag and document the decision in `docs/DECISIONS.md`.

---

## 7. Environment Variables

Create `.env.example` with no real secrets:

```env
# Runtime
TJARVIS_ENV=development
TJARVIS_BIND_ADDR=127.0.0.1:8787
TJARVIS_PUBLIC_BASE_URL=http://127.0.0.1:8787
TJARVIS_INSTANCE_NAME=tjarvis-v3

# PostgreSQL
TJARVIS_POSTGRES_PASSWORD=change_me
DATABASE_URL=postgresql://tjarvis:change_me@postgres:5432/tjarvis

# Discord
DISCORD_TOKEN=change_me
DISCORD_APPLICATION_ID=change_me
DISCORD_DEV_GUILD_ID=change_me
DISCORD_OWNER_USER_ID=change_me

# Discord feature gates
TJARVIS_ENABLE_MESSAGE_CONTENT=true
TJARVIS_ENABLE_GUILD_MEMBERS=true
TJARVIS_ENABLE_VOICE=false

# LibreTranslate
LIBRETRANSLATE_URL=http://libretranslate:5000
LIBRETRANSLATE_API_KEY=

# Security
TJARVIS_ADMIN_MODE=tailscale_only
TJARVIS_ADMIN_SHARED_SECRET=change_me_for_initial_private_admin

# Backups
TJARVIS_BACKUP_DIR=/app/backups
TJARVIS_BACKUP_RETENTION_DAYS=14

# Write mode
TJARVIS_WRITE_MODE=dry_run
```

Rules:

- Never commit `.env`.
- Never print `.env`.
- Never copy old V2 env files.
- `TJARVIS_WRITE_MODE` defaults to `dry_run` if missing.

---

## 8. Discord Requirements

### Required scopes

Invite must include:

- `bot`
- `applications.commands`

### Required gateway intents

Core launch:

- `GUILDS`
- `GUILD_MESSAGES`
- `GUILD_MESSAGE_REACTIONS`
- `GUILD_WEBHOOKS`
- `GUILD_SCHEDULED_EVENTS`
- `MESSAGE_CONTENT`
- `GUILD_MEMBERS`

Later music only:

- `GUILD_VOICE_STATES`

`MESSAGE_CONTENT` is required for:

- translation
- automod
- prefix compatibility if used
- message content inspection
- attachment/link inspection

`GUILD_MEMBERS` is required for:

- onboarding
- autoroles
- member join/leave
- role-aware checks

### Bot permission checks

Doctor must check at minimum:

- View Channels
- Send Messages
- Embed Links
- Attach Files
- Read Message History
- Manage Messages
- Manage Webhooks
- Manage Roles
- Moderate Members
- Manage Events
- View Audit Log
- Use Slash Commands

### Internal permission gates

Do not rely on Discord command permissions as the first permission model.

Implement internal gates:

- allowed guild gate
- module enabled gate
- dry-run/live gate
- role gate
- channel gate
- owner/admin/staff gate
- command cooldown gate
- feature readiness gate

---

## 9. Admin UI Requirements

Admin UI must be a serious product surface.

Use:

- Leptos SSR/hydrated Rust UI
- Axum mounted routes
- private binding first
- no public unauthenticated admin UI

Design direction:

- OLED black base
- sci-fi glass/metal panels
- sharp modern dashboard
- TJARVIS logo concept
- no `2.2`
- no fake panels
- no fake charts
- no visual clutter from V2

Pages:

- Overview
- Setup
- Modules
- Translation
- Events
- Automod
- Moderation
- Onboarding
- Commands/Aliases
- Role Panels
- Reaction Roles
- Tickets/Forms
- Polls/Giveaways
- Levels/XP
- Birthdays
- Reputation/Economy
- Webhooks
- Logs
- Permissions Doctor
- Backups
- Settings

Every major page must show:

- module enabled state
- dry-run/live state
- last action
- last error
- permission readiness
- database readiness
- webhook readiness where relevant
- health status

First functional UI pages:

1. Overview
2. Setup
3. Permissions Doctor
4. Webhooks
5. Translation
6. Logs
7. Backups

Other pages may appear as disabled/locked roadmap panels, but they must clearly say not implemented yet.

---

## 10. PostgreSQL Schema Requirements

Use SQLx migrations in `/migrations`.

Every table should include sensible timestamps:

```sql
created_at timestamptz not null default now()
updated_at timestamptz not null default now()
```

Use `bigint` or text wrappers for Discord snowflakes. Be consistent.

Use indexes for:

- guild ID
- channel ID
- message ID
- module key
- job status/run time
- case IDs
- user IDs
- event start time
- delivery status

### Core tables

Required initial tables:

```text
guilds
channels_cache
roles_cache
members_cache
modules
module_settings
permissions_rules
settings
audit_log
config_snapshots
jobs
job_attempts
```

### Webhooks

```text
webhooks
webhook_deliveries
webhook_health_checks
```

### Translation

```text
translation_routes
translation_groups
translation_group_channels
translation_deliveries
message_links
translation_provider_health
```

### Events

```text
event_sources
event_source_runs
events
event_instances
event_rsvps
event_posts
event_reminders
event_summaries
scheduled_announcements
```

### Automod

```text
automod_rules
automod_rule_channels
automod_detections
automod_actions
automod_escalations
```

### Moderation

```text
moderation_cases
moderation_case_notes
moderation_actions
warnings
timeouts
bans_cache
```

### Onboarding / roles

```text
welcome_rules
goodbye_rules
verification_flows
autorole_rules
role_panels
role_panel_options
reaction_roles
```

### Commands / aliases

```text
custom_commands
custom_command_versions
custom_command_cooldowns
custom_command_usage
aliases
variables
embed_templates
```

### Tickets / forms

```text
ticket_categories
tickets
ticket_messages
forms
form_fields
form_submissions
```

### Polls / giveaways

```text
polls
poll_options
poll_votes
giveaways
giveaway_entries
giveaway_winners
```

### Levels / XP

```text
xp_settings
xp_events
member_xp
level_roles
leaderboard_snapshots
```

### Birthdays

```text
birthdays
birthday_announcements
```

### Reputation / economy

```text
reputation_events
member_reputation
economy_accounts
economy_transactions
economy_shop_items
```

### Music later

```text
music_sessions
music_queue_items
music_sources
```

Only create music tables when implementing the music phase.

---

## 11. Job Queue

Use PostgreSQL-backed jobs first.

Do not add Redis initially.

Implement jobs table with:

- job id
- job kind
- payload JSONB
- status
- priority
- run_at
- attempts
- max_attempts
- locked_by
- locked_at
- last_error
- created_at
- updated_at

Use transaction-safe claiming, ideally:

```sql
FOR UPDATE SKIP LOCKED
```

Job types:

- webhook delivery retry
- translation retry
- event feed ingest
- event reminder
- scheduled announcement
- automod delayed action
- backup creation
- cleanup/retention

---

## 12. Backup and Restore

Backups are mandatory because PostgreSQL is the source of truth.

Implement:

```bash
tjarvisctl backup create
tjarvisctl backup list
tjarvisctl backup restore --file <path>
tjarvisctl backup verify --file <path>
```

Use `pg_dump`/`pg_restore` or SQLx-compatible backup strategy.

Backup rules:

- Store backups in configured backup dir.
- Do not include raw `.env` secrets.
- Back up schema + data.
- Verify restore path in test/dev database.
- Add retention cleanup.
- Audit backup creation and restore.

Admin UI Backups page must show:

- latest backup
- backup size
- backup age
- retention policy
- restore warning
- verification status

---

## 13. Module Scope

All MEE6-class features are in scope.

Do not remove them.

Do not say they are out of scope.

But do not build them all at once.

The correct build strategy is:

1. Core platform.
2. Database.
3. Discord core.
4. Doctor.
5. Webhooks.
6. Translation.
7. Events.
8. Automod.
9. Moderation.
10. Onboarding/roles.
11. Commands/aliases.
12. Tickets/forms.
13. Polls/giveaways.
14. Levels/XP.
15. Birthdays.
16. Reputation/economy.
17. Music later.
18. Hardening/deploy/docs.

---

## 14. Translation Module

Translation must be one of the first real vertical slices.

Provider:

- LibreTranslate hosted locally on Ubuntu.

Features:

- Provider health check.
- Supported languages list.
- Provider latency tracking.
- Manual test translation.
- Single translation route:
  - source channel
  - target channel
  - source language
  - target language
- Translation groups:
  - multiple channels
  - each channel has own language
  - message fanout to other language channels
- Webhook output.
- Safe author identity where possible.
- Delivery history.
- Loop prevention.
- Message source-to-translation mapping.
- Future edit/delete sync prepared but not overbuilt.

Loop prevention:

- Ignore TJARVIS bot messages.
- Ignore TJARVIS-owned webhooks.
- Ignore already linked messages.
- Store original message ID.
- Store translated message IDs.
- Prevent fanout messages from being reprocessed.

UI must support:

- create route
- edit route
- enable/disable route
- delete route
- test route
- create group
- edit group
- enable/disable group
- delete group
- test group
- view history
- view errors
- view provider health
- view webhook readiness

---

## 15. Events Module

One Events module owns everything event/reminder/schedule related.

Do not create separate generic reminder/timer modules.

Events owns:

- ICS feeds
- RSS feeds
- JSON/webhook feeds
- Discord scheduled events
- RSVP state
- reminders
- summaries
- event posts
- scheduled announcements
- recurring announcements
- feed ingest jobs

Google Calendar may be added later behind the same Events module.

First Events slice:

- event source CRUD
- ingest one ICS or JSON feed
- normalize event records
- preview event post
- dry-run event announcement
- live event announcement through webhook
- reminder jobs

Later Events slice:

- Discord scheduled-event sync
- RSVP dashboard
- summary generation without LLM dependency
- calendar-style UI

---

## 16. Automod Module

Automod must start in shadow mode.

Rules:

- spam
- raid heuristic
- invite links
- suspicious links
- mention spam
- caps
- profanity
- regex
- attachment rules
- repeated message detection
- new account heuristic
- mass join heuristic

Actions:

- log only
- delete
- warn
- timeout
- kick
- ban
- escalate
- create case

Requirements:

- Shadow mode default.
- Live mode requires explicit enablement.
- Every detection stored.
- Every planned action stored.
- Every live action creates a moderation case.
- Doctor checks required permissions before live actions.

---

## 17. Moderation Module

Features:

- warn
- timeout
- kick
- ban
- unban
- purge
- slowmode
- lock channel
- unlock channel
- notes
- case lookup
- case edit
- case close
- mod logs

All moderation actions must:

- respect dry-run/live mode
- check permissions
- audit log
- create/update case records
- show receipt/result

---

## 18. Onboarding and Roles

Features:

- welcome messages
- goodbye messages
- verification flows
- autoroles
- role panels
- reaction roles
- button/select role assignment
- channel-specific onboarding

Rules:

- Do not assign roles unless configured.
- Doctor must check role hierarchy.
- Doctor must detect missing Manage Roles.
- UI must preview messages before enabling live sends.

---

## 19. Commands and Aliases

Features:

- custom slash commands where possible
- aliases
- variables
- embeds
- webhook output
- cooldowns
- role gates
- channel gates
- usage logs
- command versioning

Do not build unsafe eval/scripting.

Allow safe template variables only.

Examples:

- `{user}`
- `{server}`
- `{channel}`
- `{role:name}`
- `{count:members}`
- `{now}`

---

## 20. Tickets and Forms

Features:

- ticket categories
- staff-only channels/threads
- form fields
- form submissions
- close/reopen/archive
- transcript export later
- assignment/escalation

Doctor must check channel/category permissions.

---

## 21. Polls and Giveaways

Polls:

- options
- single/multiple vote
- role/channel gates
- close time
- results post

Giveaways:

- prize
- duration
- entry conditions
- winner count
- reroll
- winner announcement
- anti-duplicate entries

---

## 22. Levels / XP

Features:

- XP gain rules
- cooldowns
- ignored channels/roles
- level roles
- leaderboard
- rank card later
- import/export later

Avoid spam farming:

- cooldowns
- caps
- channel exclusions
- automod integration later

---

## 23. Birthdays

Features:

- user birthday opt-in
- timezone-aware announcement
- privacy controls
- announcement channel
- birthday role optional

Do not expose full DOB by default.

---

## 24. Reputation / Economy

Features later:

- reputation give/take rules
- cooldowns
- economy account
- transactions
- shop items
- role rewards

Keep economy simple and auditable.

No gambling mechanics.

---

## 25. Music Later

Music is not first release.

When implemented:

- Use `songbird` behind feature flag.
- Require `GUILD_VOICE_STATES` only when enabled.
- Start with safe sources:
  - direct URLs
  - local files
  - radio streams
  - podcasts/RSS
  - pluggable adapters

Do not build risky provider scraping first.

---

## 26. CLI Requirements

`tjarvisctl` must support:

```bash
tjarvisctl status
tjarvisctl doctor
tjarvisctl db migrate
tjarvisctl db check
tjarvisctl db reset-dev
tjarvisctl backup create
tjarvisctl backup list
tjarvisctl backup verify --file <path>
tjarvisctl backup restore --file <path>
tjarvisctl config validate
tjarvisctl config snapshot
tjarvisctl translation test --from en --to fr --text "hello"
tjarvisctl jobs list
tjarvisctl jobs retry --id <id>
```

`db reset-dev` must refuse to run in production.

---

## 27. API Requirements

Axum routes:

```text
GET  /health
GET  /ready
GET  /api/status
GET  /api/doctor
GET  /api/modules
POST /api/modules/:module/enable
POST /api/modules/:module/disable
GET  /api/webhooks
POST /api/webhooks/test
GET  /api/translation/routes
POST /api/translation/routes
PATCH /api/translation/routes/:id
DELETE /api/translation/routes/:id
POST /api/translation/routes/:id/test
GET  /api/translation/groups
POST /api/translation/groups
PATCH /api/translation/groups/:id
DELETE /api/translation/groups/:id
POST /api/translation/groups/:id/test
GET  /api/logs
GET  /api/backups
POST /api/backups
POST /api/backups/verify
```

Protect write routes.

Initial protection may be private-network plus admin shared secret, but must not be public unauthenticated.

---

## 28. Slash Command Requirements

Initial commands:

```text
/tjarvis status
/tjarvis doctor
/tjarvis dryrun
/tjarvis live
/tjarvis modules
/tjarvis backup
/translation test
/translation route list
/translation route enable
/translation route disable
/translation group list
/translation group enable
/translation group disable
/events status
/automod status
/mod case
```

Guild command registration for development.

Global command registration later only.

---

## 29. Webhook Requirements

Webhook-first outbound behaviour.

Use webhooks for:

- translation messages
- event posts
- announcements
- logs
- welcome/goodbye
- custom command output where configured
- tickets/forms where useful

Webhook safety:

- Store webhook metadata.
- Protect token material.
- Never print webhook token.
- Use safe `allowed_mentions` defaults.
- Avoid accidental `@everyone`/role pings unless explicitly enabled.
- Store delivery receipts.
- Health check webhooks.
- Detect missing/deleted webhooks and recreate if allowed.

---

## 30. Doctor Requirements

Doctor is a core product feature.

It must explain exactly what is missing and how to fix it.

Checks:

- Discord token present
- app ID present
- dev guild ID present
- gateway connects
- required intents configured locally
- probable missing privileged intents
- bot in guild
- bot role hierarchy
- bot permissions per module/channel
- Manage Webhooks readiness
- Manage Roles readiness
- Manage Messages readiness
- Moderate Members readiness
- Manage Events readiness
- LibreTranslate reachable
- PostgreSQL reachable
- migrations current
- backup dir writable
- admin UI private binding
- write mode
- module enablement

Doctor outputs:

- OK
- Warning
- Blocked
- Fix instructions
- affected module
- affected channel/role if known

---

## 31. Logging and Audit

Use `tracing`.

Every log should include useful context:

- guild_id
- channel_id
- user_id where relevant
- module
- job_id where relevant
- delivery_id where relevant
- case_id where relevant

Audit log every major state change:

- config changes
- module enable/disable
- route/group changes
- webhook creation/deletion
- live Discord action
- moderation action
- backup/restore
- permission gate failure where relevant

Do not log secrets.

---

## 32. Testing Requirements

Minimum checks:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Required tests:

- config parsing
- env validation
- database migrations
- repository insert/read/update
- dry-run gate
- permission gate
- doctor readiness calculation
- webhook payload safety
- allowed_mentions default
- translation route planning
- translation group fanout planning
- loop prevention
- job claiming logic
- backup command validation
- module enable/disable
- automod shadow-mode action planning
- event feed normalization

External systems must be mocked/faked for unit tests.

Integration tests may use Docker Postgres if practical.

---

## 33. Implementation Phases

### Phase 0 — Safety inspection

1. `pwd`
2. Confirm/create `/home/terry/tjarvis-v3-rust`.
3. Confirm V2 paths are reference-only.
4. Do not inspect old `.env` files.
5. Create docs:
   - `docs/IMPLEMENTATION_PLAN.md`
   - `docs/DECISIONS.md`
   - `docs/STATUS.md`
   - `docs/RUNBOOK.md`
6. Record that PostgreSQL is mandatory launch DB.

Acceptance:

- Docs created.
- No V2 mutation.

### Phase 1 — Rust workspace and PostgreSQL foundation

Build workspace and crates.

Implement:

- config crate
- DB crate
- SQLx Postgres pool
- migrations
- initial schema
- migration runner
- repository skeletons
- `tjarvisctl db migrate`
- `tjarvisctl db check`

Acceptance:

- PostgreSQL starts in Compose.
- Migrations run.
- `tjarvisctl db check` succeeds.
- Rust checks pass.

### Phase 2 — Daemon and health server

Implement:

- `tjarvisd`
- Axum server
- `/health`
- `/ready`
- structured tracing
- DB readiness
- config validation

Acceptance:

- `tjarvisd` starts.
- Health endpoint works.
- Ready endpoint verifies DB.

### Phase 3 — Discord core

Implement:

- Serenity client
- Poise framework
- guild command registration
- `/tjarvis status`
- `/tjarvis doctor`
- write mode commands

Acceptance:

- Bot connects.
- Slash commands register in dev guild.
- Status reports DB, daemon, Discord, LibreTranslate placeholder.

### Phase 4 — Doctor

Implement real doctor checks.

Acceptance:

- Doctor identifies missing permissions.
- Doctor identifies DB/migration state.
- Doctor identifies write mode.
- Doctor provides fix instructions.

### Phase 5 — Admin UI shell

Implement Leptos UI shell.

Pages:

- Overview
- Setup
- Doctor
- Webhooks
- Translation
- Logs
- Backups

Acceptance:

- UI loads privately.
- UI shows real daemon/DB state.
- No fake metrics.

### Phase 6 — Webhook registry

Implement:

- create/find webhook
- store metadata
- send test message
- safe allowed_mentions
- delivery receipts
- health checks

Acceptance:

- Test webhook send works.
- Receipt stored.
- Doctor catches missing Manage Webhooks.

### Phase 7 — LibreTranslate and Translation

Implement:

- LibreTranslate health
- supported languages
- manual translation test
- single route
- translation groups
- loop prevention
- delivery history

Acceptance:

- EN/FR/DE test group works.
- No loops.
- UI CRUD works.
- Slash test works.
- Dry-run blocks live sends.

### Phase 8 — Events

Implement:

- event sources
- ICS/JSON initial ingest
- normalized events
- planned event posts
- reminders as event jobs
- webhook announcements

Acceptance:

- Feed ingests.
- UI previews.
- Dry-run planned post works.
- Live webhook post works.

### Phase 9 — Automod shadow mode

Implement:

- spam/invite/link/mention/caps/profanity/regex/attachment rules
- detection records
- planned actions
- shadow mode default
- case creation for live actions

Acceptance:

- Shadow mode logs only.
- Live mode requires explicit enable.
- Doctor catches missing perms.

### Phase 10 — Moderation

Implement:

- warn
- timeout
- kick
- ban
- purge
- slowmode
- lock/unlock
- notes
- cases

Acceptance:

- All actions gated.
- All actions audited.
- Dry-run works.

### Phase 11 — Onboarding and roles

Implement:

- welcome/goodbye
- verification
- autoroles
- role panels
- reaction roles

Acceptance:

- Roles assigned only when configured.
- Role hierarchy checked.

### Phase 12 — Commands and aliases

Implement:

- custom commands
- aliases
- variables
- embeds
- cooldowns
- gates
- webhook output

Acceptance:

- Safe templating only.
- Usage logged.

### Phase 13 — Tickets and forms

Implement:

- ticket categories
- open/close/archive
- forms
- staff flow

Acceptance:

- Ticket lifecycle works.
- Permissions checked.

### Phase 14 — Polls and giveaways

Implement:

- polls
- votes
- close/results
- giveaways
- entries
- winner/reroll

Acceptance:

- Results stored.
- Winner selection auditable.

### Phase 15 — Levels / XP

Implement:

- XP rules
- cooldowns
- ignored channels/roles
- level roles
- leaderboard

Acceptance:

- XP cannot be farmed trivially.
- Leaderboard uses DB indexes.

### Phase 16 — Birthdays and reputation/economy

Implement:

- birthday opt-in
- privacy-safe announcements
- reputation events
- simple economy transactions

Acceptance:

- No full DOB exposure by default.
- Transactions auditable.

### Phase 17 — Music

Implement only after the core bot is stable.

- Feature-gated Songbird.
- Direct URLs/local files/radio/podcasts first.
- Voice intent only when enabled.

Acceptance:

- Music does not affect core bot when disabled.

### Phase 18 — Hardening

Implement:

- backup restore verification
- retention cleanup
- docs
- runbook
- deploy checklist
- security checklist
- full test pass

Acceptance:

- Complete V3 launch checklist passes.

---

## 34. Acceptance Scenarios

V3 is not acceptable until these pass:

1. PostgreSQL runs locally under Compose.
2. SQLx migrations run cleanly.
3. `tjarvisd` starts and connects to DB.
4. `/health` and `/ready` work.
5. Admin UI loads privately.
6. Discord bot connects.
7. Slash commands register.
8. `/tjarvis status` works.
9. `/tjarvis doctor` reports real readiness.
10. Dry-run blocks live Discord writes.
11. Webhook create/check/send works.
12. Webhook receipt stored.
13. LibreTranslate health works.
14. Manual translation works.
15. Single translation route works.
16. Translation group works without loops.
17. Translation UI CRUD works.
18. Events ingest feed and plan posts.
19. Automod shadow mode logs actions without punishment.
20. Moderation cases are stored for live actions.
21. Onboarding assigns roles only when configured.
22. Custom command safe templating works.
23. Tickets/forms lifecycle works.
24. Poll/giveaway state persists.
25. XP cooldowns work.
26. Backups create/list/verify/restore.
27. All Rust checks pass.
28. V2 remains untouched.

---

## 35. TJX Working Behaviour

Work like a senior Rust/Discord/PostgreSQL engineer.

At each phase:

1. Inspect existing V3 files only.
2. Plan minimal correct implementation.
3. Write code.
4. Run fmt/clippy/tests.
5. Fix failures.
6. Update `docs/STATUS.md`.
7. Update `docs/DECISIONS.md` for architecture choices.
8. Update `docs/RUNBOOK.md` for operator commands.
9. Do not ask Terry for every small decision.
10. Ask only for missing secrets, destructive actions, or ambiguous production behaviour.

Do not drift into:

- SQLite production DB
- Node
- Next.js
- React
- Bun
- TypeScript
- Kubernetes
- V2 migration
- LLM agents
- music first
- fake dashboards
- placeholder metrics
- duplicate reminders
- unauthenticated public admin UI

---

## 36. Start Now

Start in:

```bash
cd /home/terry/tjarvis-v3-rust
```

Then complete:

1. Safety inspection.
2. Workspace creation.
3. PostgreSQL Docker Compose.
4. SQLx PostgreSQL config.
5. Initial migrations.
6. Config module.
7. DB check command.
8. Axum health server.
9. `tjarvisd` binary.
10. `tjarvisctl` binary.
11. Initial tests.
12. Docs updates.

The first non-negotiable deliverable is a compiling Rust workspace with PostgreSQL-backed state, not a UI mockup.
