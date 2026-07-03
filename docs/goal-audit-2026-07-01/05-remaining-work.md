# Remaining Work

## Critical Launch Blockers

1. Run `/tjarvis status` and `/tjarvis doctor` in the V3 test server while the current dry-run daemon is running.
2. Arm live mode only when ready: `scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3`.
3. Run `/tjarvis live` in Discord.
4. Send the controlled human test message through the Translation Mesh.
5. Prove non-dry-run translation delivery, sent webhook delivery, message link, reply context, and reaction mirror receipts.
6. Add deeper Doctor checks for guild membership, bot role hierarchy, and channel/module permissions.
7. Add Discord OAuth/session login and enforce the saved Frontend RBAC role policy on admin pages/APIs.

## Live Discord Executors

Still needed:

- Moderation live executor: warn, timeout, kick, ban, unban, purge, slowmode, lock/unlock.
- Automod live executor and escalation/case materialization.
- Onboarding live welcome/goodbye proof, verification, and final live autorole role-hierarchy proof.
- Role assignment executor and role panel publishing.
- Custom command live output and richer embeds/cooldowns/gates.
- Ticket Discord channel lifecycle: open, close, archive, staff flow.
- Poll/giveaway publish, close, results, winner, reroll.
- Recurring weekly/biweekly/triweekly event schedules, RSVP flow, calendar-specific desktop/mobile polish, and Discord scheduled-event sync.
- Birthday scheduled/live delivery.
- Music Songbird/live playback, once core bot is stable.

## Admin UI Completion

The admin UI shell and several owner-console pages are real, but still need deeper CRUD/control pages for:

- Webhooks
- Translation route/group history and diagnostics
- Events recurrence, RSVP, calendar views, and richer event history
- Automod rules
- Moderation cases/actions
- Discord OAuth/session login and Frontend RBAC enforcement
- Onboarding verification and live role hierarchy checks
- Role panels and role assignment publishing
- Commands/aliases
- Tickets/forms
- Polls/giveaways
- Levels
- Birthdays/reputation/economy
- Music

## Background Jobs

Still needed:

- Broader translation retry/fanout sweeps.
- Automod delayed action jobs.
- Webhook cleanup/recreate checks.
- Retention cleanup.
- Scheduled backup policy/retention.

## Hardening

Still needed:

- Restore drill verification.
- Full deployment checklist.
- Full security checklist.
- Production env launch checklist.
- Test-server acceptance run.
- Real Discord permission matrix.
- Final MEE6-class workflow verification.
