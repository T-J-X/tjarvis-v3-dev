# Remaining Work

The active goal is not complete. This file lists the main unfinished work to continue.

## Highest Priority

1. Prove end-to-end live Translation Mesh in the Discord test guild.
2. Prove Polls/Giveaways live Discord publish/update output after intentionally re-arming live mode.
3. Continue mobile UI polish across every dense page, not just Guilds.
4. Finish Discord live executors for the modules that still stop at dry-run/planning.
5. Run a requirement-by-requirement completion audit against the original master prompt before marking the goal complete.

## Polls/Giveaways

Currently in place:

- Poll create/list/get.
- Poll options.
- Poll voting.
- Poll results.
- Manual poll close.
- Giveaway create/list/get.
- Giveaway entry recording.
- Manual giveaway close.
- Winner draw.
- Winner reroll.
- Entry/winner disqualification.
- Winner rows and audit trail.
- Due-time poll close and giveaway close/draw workers.
- Polls-module webhook delivery receipts for publish/update messages.
- Admin page composer and preview.
- Admin page lifecycle operations for close/results/draw/reroll/disqualify.

Still needed:

- Controlled live Discord test-guild proof that poll/giveaway publish/update deliveries can send or edit real Discord webhook messages after global live mode, guild live mode, and active webhook gates are intentionally clear.
- Richer public member-facing Discord interaction surfaces, such as reaction/button/menu entry flows, if TJARVIS needs self-service participation rather than admin/API-driven participation.
- More polished lifecycle tables/cards in the owner console after real data accumulates.

## Translation Mesh Live Proof

Still needed:

- Confirm active target-channel webhook.
- Confirm guild live mode through `/tjarvis live`.
- Send controlled human test message in source channel.
- Verify translated webhook output in target channel.
- Verify translation delivery status is non-dry-run.
- Verify webhook delivery status is sent.
- Verify message link exists.
- Verify reply/reaction smoke once message link exists.

Useful commands:

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- translation live-smoke-readiness --guild-id 1521789484956516402 --source-channel-id 1521789485925531659 --target-channel-id 1521789485925531660
cargo run -p tjarvisctl -- translation live-smoke-observe --guild-id 1521789484956516402 --source-channel-id 1521789485925531659 --target-channel-id 1521789485925531660
```

## Live Executors

Still incomplete or not fully proven:

- Automod live actions and escalation/case materialization.
- Moderation warn/timeout/kick/ban/unban/purge/slowmode/lock execution.
- Reaction-role add/remove has a guarded assignment executor and dry-run/blocked smoke proof, but still needs real Discord proof against a safe target role. Role panel publishing has API/UI/worker support and dry-run proof, but still needs real Discord publish/edit proof. Button roles, select-menu roles, exclusive groups, and repair flows remain unfinished.
- Ticket Discord channel lifecycle: open, staff flow, close, archive, transcript.
- Custom command live output with richer embeds, cooldowns, permissions, and gates.
- Birthday scheduled/live delivery.
- Music live playback.
- Event RSVP and Discord scheduled-event sync.

## Admin UI Completion

Keep improving:

- Mobile-specific layouts for each module page.
- Dense tables on phones.
- Channel/role pickers everywhere a Discord channel/role is required.
- Preview-first UX for Discord output modules.
- Toast coverage for every action.
- Empty states and error states.
- Search/filter interactions inside large tables.
- Module-specific guide sections.

## Hardening

Still needed:

- Restore drill.
- Production deployment checklist.
- Security checklist.
- Permission matrix per module.
- Retention cleanup jobs.
- Webhook cleanup/recreate jobs.
- Test-server acceptance run.
- Final no-old-label source/UI audit.
