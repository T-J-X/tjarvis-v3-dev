# Remaining Work

## Critical Launch Blockers

1. Create fresh V3 Discord Developer Portal bot credentials.
2. Set only new V3 values in `.env`.
3. Run `tjarvisctl discord invite-url` and invite the bot to a test server.
4. Start `tjarvisd` with Discord credentials.
5. Prove gateway connection.
6. Prove guild slash command registration.
7. Run `/tjarvis status` and `/tjarvis doctor` in Discord.
8. Add deeper Doctor checks for guild membership, bot role hierarchy, and channel/module permissions.

## Live Discord Executors

Still needed:

- Moderation live executor: warn, timeout, kick, ban, unban, purge, slowmode, lock/unlock.
- Automod live executor and escalation/case materialization.
- Onboarding live welcome/goodbye, verification, autoroles.
- Role assignment executor and role panel publishing.
- Custom command live output and richer embeds/cooldowns/gates.
- Ticket Discord channel lifecycle: open, close, archive, staff flow.
- Poll/giveaway publish, close, results, winner, reroll.
- Event live webhook posts, reminders, Discord scheduled-event sync.
- Birthday scheduled/live delivery.
- Music Songbird/live playback, once core bot is stable.

## Admin UI Completion

The admin UI shell is real, but still needs deeper CRUD/control pages for:

- Webhooks
- Translation routes/groups
- Events and scheduled announcements
- Automod rules
- Moderation cases/actions
- Onboarding/roles
- Commands/aliases
- Tickets/forms
- Polls/giveaways
- Levels
- Birthdays/reputation/economy
- Music

## Background Jobs

Still needed:

- Translation retry/fanout jobs.
- Event reminder jobs.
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

