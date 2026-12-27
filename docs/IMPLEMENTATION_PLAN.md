# Implementation Plan

TJARVIS V3 is built as a phased Rust/PostgreSQL Discord platform.

## Historical plan

See the [V3 readiness board](STATUS.md#v3-readiness) for the current scope. The phases below describe the earlier implementation plan.

The V3 foundation, broad dry-run/admin API surface, PostgreSQL schema, private Leptos SSR admin shell, backup/job CLI primitives, `backup.create`, `webhook.delivery`, `events.source.ingest`, `scheduled.announcement.dispatch`, `events.reminder.dispatch`, `onboarding.autorole.assign`, and `translation.reaction_mirror` workers, initial Discord slash command catalog/handlers, Doctor checks with Discord test-server preflight, safe Discord env setup, Discord REST guild/channel/role cache APIs, admin guild/channel/setup pages, Frontend RBAC role-policy selection, Translation Mesh channel-cache summaries, mesh conflict Doctor, owner-console mesh controls, owner-console Events/Onboarding controls, worker-backed manual event announcements/reminders, gateway-driven LibreTranslate fanout receipts, onboarding join/leave and auto-role delivery receipts, translation delivery materialization, message-link recording, reply-context metadata/prefixing, reaction mirror receipts, translated webhook display identity overrides, translation delivery retry orchestration, and module planning crates are in place.

Implemented vertical slices include Webhooks, Translation, Events, Automod shadow testing, Moderation cases/dry-run actions, Onboarding messages, Role panels/reaction-role registration, Commands/Aliases, Tickets/Forms, Polls/Giveaways, Levels/XP, Birthdays, Reputation/Economy, and a durable dry-run Music queue model.

The earlier delivery milestone was `Live Discord foundation + TJARVIS Translation Mesh + owner-console polish`. Broad module expansion was paused pending proof of safe setup, gateway/slash readiness, channel/role census/cache, admin guild/channel/setup pages, Translation Mesh setup, dry-run mesh tests, live mesh fanout, reply mapping, reaction tracking, delivery receipts, Doctor troubleshooting, and full Rust gates.

## Phases from the original plan

1. Live Discord foundation: real gateway verification with new V3 secrets, guild command registration proof, `/tjarvis status`, `/tjarvis doctor`, and live test-server smoke evidence.
2. Channel census and owner console: live channel sync proof against the test server plus deeper history/error surfaces as real sync data arrives.
3. Translation Mesh live proof: create/check target-channel webhooks in the test server, enable a minimal route/group, send real Discord messages, verify translated webhook output, and inspect `translation_deliveries`, `webhook_deliveries`, `message_links`, and `translation_reaction_mirrors`.
4. Mesh natural behavior: allowed-mentions safety, receipt-backed reply URL context, and loop prevention hardening from real test-server evidence. Native webhook reply objects are deferred unless Discord adds `message_reference` support to Execute Webhook.
5. Owner-console auth: Discord OAuth/session login and actual page/API enforcement from the saved Frontend RBAC role policy.
6. Remaining job/live executors after mesh: event recurrence, onboarding verification/live autoroles, automod delayed actions, moderation/roles/commands/tickets/polls/birthdays live execution, webhook cleanup, and cleanup/retention.
7. Deployment hardening: restore verification, retention worker, launch checklist, security checklist, and production runbook.
