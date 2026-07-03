# Acceptance Checklist Against Original Prompt

| # | Acceptance Scenario | Current State | Notes |
|---:|---|---:|---|
| 1 | PostgreSQL runs locally under Compose | Pass | `tjarvis-v3-postgres-1` healthy |
| 2 | SQLx migrations run cleanly | Pass | Migrations applied; DB checks pass |
| 3 | `tjarvisd` starts and connects to DB | Pass | Multiple runtime smokes passed |
| 4 | `/health` and `/ready` work | Pass | Verified in daemon smokes |
| 5 | Admin UI loads privately | Pass | `/admin` and `/admin/doctor` runtime smokes passed |
| 6 | Discord bot connects | Pass for dry-run test daemon | Credentialed daemon smoke started the gateway and reached ready state |
| 7 | Slash commands register | Pass for dev guild registration | Five top-level dev-guild commands registered: `/tjarvis`, `/translation`, `/events`, `/automod`, `/mod` |
| 8 | `/tjarvis status` works | Code ready, manual Discord smoke pending | Handler exists and command registration is proven; still needs in-Discord invocation evidence |
| 9 | `/tjarvis doctor` reports real readiness | Code ready, manual Discord smoke pending | Handler exists; HTTP/CLI Doctor and live-smoke preflight verified |
| 10 | Dry-run blocks live Discord writes | Pass | Dry-run/live gates in webhooks/jobs and Doctor blockers |
| 11 | Webhook create/check/send works | Partial+ | Dry-run and live-gated paths exist; live requires real credentials |
| 12 | Webhook receipt stored | Pass | Delivery receipts and worker verified |
| 13 | LibreTranslate health works | Pass | Provider health and CLI language/test paths verified |
| 14 | Manual translation works | Pass | CLI/API test path verified previously |
| 15 | Single translation route works | Partial+ | Route planning/API/test delivery exists |
| 16 | Translation group works without loops | Partial+ | Group fanout and loop-prevention tests exist |
| 17 | Translation UI CRUD works | Partial+ | Admin mesh controls exist; deeper diagnostics/history polish remains |
| 18 | Events ingest feed and plan posts | Partial+ | JSON/ICS ingest, dry-run posts, reminders, scheduled announcements, and composer preview exist; recurrence/RSVP/live proof remain |
| 19 | Automod shadow mode logs actions without punishment | Pass | Shadow tests record detections/actions without Discord enforcement |
| 20 | Moderation cases are stored for live actions | Pass | Cases, notes, dry-run actions persist |
| 21 | Onboarding assigns roles only when configured | Partial+ | Auto-role rules and dry-run assignment jobs exist; live role hierarchy proof remains before arming |
| 22 | Custom command safe templating works | Partial+ | Safe template rendering and usage records exist |
| 23 | Tickets/forms lifecycle works | Partial | Open/submission persistence exists; close/archive/staff flow unfinished |
| 24 | Poll/giveaway state persists | Partial+ | Poll/giveaway create/vote/entry persists; close/winner/reroll unfinished |
| 25 | XP cooldowns work | Not yet | Awards/leaderboard exist; cooldown/message ingestion unfinished |
| 26 | Backups create/list/verify/restore | Partial+ | Create/list/verify and restore command exist; restore drill/hardening pending |
| 27 | All Rust checks pass | Pass | Last full fmt/clippy/test gate passed |
| 28 | V2 remains untouched | Superseded by explicit decommission | Initial build avoided V2 secrets; later user explicitly requested retiring active pre-V3 leftovers |
