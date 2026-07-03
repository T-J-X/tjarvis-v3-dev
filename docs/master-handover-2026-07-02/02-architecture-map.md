# Architecture Map

## Workspace

Rust workspace root:

```text
/home/terry/tjarvis-v3-rust
```

Main packages:

- `crates/tjarvisd`: daemon entrypoint.
- `crates/tjarvisctl`: operator CLI.
- `crates/tjarvis_config`: environment/config loading and validation.
- `crates/tjarvis_db`: SQLx/PostgreSQL data access.
- `crates/tjarvis_web`: Axum HTTP API and admin routes.
- `crates/tjarvis_ui`: Leptos SSR admin UI, CSS, and browser-side JS.
- `crates/tjarvis_discord`: Discord REST/gateway integration and slash commands.
- `crates/tjarvis_jobs`: durable background workers.
- `crates/tjarvis_webhooks`: webhook payload planning and delivery safety.
- `crates/tjarvis_translation`: Translation Mesh planning/provider logic.
- `crates/tjarvis_events`: feed parsing and event payload planning.
- `crates/tjarvis_onboarding`: welcome/departure/autorole planning.
- `crates/tjarvis_automod`: automod rule evaluation.
- `crates/tjarvis_moderation`: moderation case/action planning.
- `crates/tjarvis_roles`: role panels/reaction roles.
- `crates/tjarvis_tickets`: tickets/forms validation.
- `crates/tjarvis_polls`: polls/giveaways validation.
- `crates/tjarvis_levels`: XP/levels.
- `crates/tjarvis_birthdays`: birthday profiles/announcements.
- `crates/tjarvis_reputation`: reputation/economy.
- `crates/tjarvis_music`: queue/track state.

## Data Layer

PostgreSQL is the source of truth for:

- module settings
- admin RBAC policy
- Discord guild/channel/role cache
- webhooks and webhook delivery receipts
- translation routes/groups/deliveries/message links/reaction mirrors
- event sources/events/instances/posts/reminders/series
- onboarding rules and autorole assignment receipts
- automod detections/actions
- moderation cases/actions
- commands/aliases
- roles/reaction roles
- tickets/forms/submissions
- polls/giveaways/votes/entries
- levels/birthdays/reputation/economy/music
- audit logs
- durable jobs
- backups metadata

Migrations live in:

```text
migrations/
```

## Admin UI

The frontend is server-rendered Rust/Leptos through `tjarvis_ui`, served by Axum in `tjarvis_web`.

Framework decision:

- Keep V3 owner console on Rust + Axum + Leptos SSR.
- Do not switch to Dioxus/other Rust frontend frameworks unless TJARVIS later needs a native app.

Key UI files:

```text
crates/tjarvis_ui/src/lib.rs
crates/tjarvis_web/src/lib.rs
```

The UI has a single embedded CSS/JS payload in `tjarvis_ui`.

## Auth

Admin auth mode is currently:

```text
TJARVIS_ADMIN_MODE=discord_rbac
```

The owner console uses Discord OAuth plus an HTTP-only signed session cookie.

Access is granted by:

- `DISCORD_OWNER_USER_ID` owner bypass, or
- cached Discord role IDs selected in `/admin/setup` Frontend RBAC.

## Live Writes

Global write mode is currently:

```text
TJARVIS_WRITE_MODE=live
```

That is not enough by itself. Live Discord writes still depend on module gates, guild runtime write mode, active channel webhooks, token permissions, and Doctor checks.

