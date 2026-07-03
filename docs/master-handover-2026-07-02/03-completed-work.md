# Completed Work

This list summarizes what is currently in place. It is not a completion claim for the full premium owner-console goal.

## Foundation

- V3-only Rust workspace created.
- PostgreSQL migrations and SQLx data access implemented.
- Daemon serves health/readiness/status/admin/API routes.
- CLI exists for doctor, Discord setup, channel sync, translation, webhooks, jobs, backups, and live-smoke helpers.
- Durable jobs exist with worker claim/retry/dead state.
- Audit log exists for admin/module state changes.
- Backups and backup verification paths exist.

## Discord

- Discord credentials configured on the Ubuntu host.
- Gateway starts with required intents.
- Slash commands register into the test guild.
- CLI can list visible guilds, sync channels/roles, list channels, and run channel Doctor.
- Test guild ID: `1521789484956516402`.
- The prior mistaken channel ID is not the guild ID.

## Admin RBAC

- Discord OAuth admin login exists.
- HTTP-only signed admin session cookie exists.
- `/api/admin/session` reports current session state.
- Frontend RBAC role selector is backed by cached Discord roles.
- Owner bypass is supported.
- Shared-secret write guard remains for `tailscale_only`, not as a fallback in `discord_rbac`.

## Owner Console UI

Real pages exist for:

- Overview
- Setup
- Guide
- Guilds
- Channels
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
- Music

Branding:

- Animated TJARVIS V3 logo.
- Dark modern theme.
- Icon navigation.
- Modern font stack: Geist, Inter, Aptos, SF/Segoe system fallbacks.
- Footer: `Created by TJX © 2026`.
- Legal pages: Privacy and GDPR.

## Mobile UI

Updated on 2026-07-02:

- Mobile sidebar was reduced from a tall cramped block to a compact sticky command rail.
- Module navigation is now a two-row horizontal rail with readable labels.
- Mobile labels are no longer forced into single-line ellipses.
- Mobile status cards now render as a compact two-column dashboard.
- Mobile content starts much higher than before.
- No horizontal page overflow in the validated phone viewport.

Validation metrics from the live Guilds page:

```text
Viewport: 390x844
Before sidebar height: 371px
After sidebar height: 251px
Before content top: 387px
After content top: 265px
Horizontal overflow: none
Console issues: 0
```

## Translation Mesh

Implemented:

- LibreTranslate provider health and manual test.
- Translation routes.
- Translation groups.
- Mesh Doctor.
- Channel cache mesh summaries.
- Gateway message fanout planning.
- Durable translation deliveries.
- Webhook delivery handoff.
- Retry enqueue for translation deliveries.
- Message links for original-to-translated mappings.
- Reply metadata support with safe target-message URL prefix.
- Reaction mirror receipts/jobs.
- Webhook alias/avatar support for translated messages.
- CLI list/create/enable/disable/test paths for groups.
- CLI delivery/message-link/reaction-mirror inspection.

Current test mesh:

```text
Guild: 1521789484956516402
Source: #general / 1521789485925531659 / en
Target: #clips-and-highlights / 1521789485925531660 / fr
Mesh name: v3 smoke mesh
```

## Events

Implemented:

- Event sources.
- JSON and ICS ingest.
- Event instances.
- Event announcements.
- Scheduled announcements.
- Event reminder jobs.
- Recurring weekly/biweekly/triweekly event series.
- Timezone-aware local send time.
- Monday-Sunday activity editor.
- Role mention support.
- Alias/avatar identity.
- Channel selectors.
- Discord-style preview.
- Calendar view that adapts across mobile and desktop.

## Onboarding

Implemented:

- Welcome/arrival rules.
- Departure/goodbye rules.
- Channel selectors.
- Alias/avatar identity.
- Dry-run preview/test.
- Gateway join/leave handling.
- Autorole rules.
- Autorole assignment receipts/jobs.

## Other Modules

Implemented at least partially:

- Webhooks
- Automod rule evaluation and dry-run action planning
- Moderation cases and dry-run action planning
- Commands and aliases
- Role panels and reaction role registrations
- Tickets and forms
- Poll creation/voting
- Giveaway creation/entry
- Levels/XP
- Birthdays
- Reputation/economy
- Music queue/track state
