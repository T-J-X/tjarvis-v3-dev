# Acceptance Checklist Against Original Prompt

| # | Acceptance Scenario | Current State | Notes |
|---:|---|---:|---|
| 1 | PostgreSQL runs locally under Compose | Pass | `tjarvis-v3-postgres-1` healthy |
| 2 | SQLx migrations run cleanly | Pass | Migrations applied; DB checks pass |
| 3 | `tjarvisd` starts and connects to DB | Pass | Multiple runtime smokes passed |
| 4 | `/health` and `/ready` work | Pass | Verified in daemon smokes |
| 5 | Admin UI loads privately | Pass | `/admin` and `/admin/doctor` runtime smokes passed |
| 6 | Discord bot connects | Not yet | Requires fresh V3 bot token and gateway smoke |
| 7 | Slash commands register | Code ready, unproven live | Registration code exists; needs real test guild proof |
| 8 | `/tjarvis status` works | Code ready, unproven live | Handler exists; needs Discord runtime smoke |
| 9 | `/tjarvis doctor` reports real readiness | Code ready, unproven live | Handler exists; HTTP/CLI Doctor verified |
| 10 | Dry-run blocks live Discord writes | Pass | Dry-run/live gates in webhooks/jobs and Doctor blockers |
| 11 | Webhook create/check/send works | Partial+ | Dry-run and live-gated paths exist; live requires real credentials |
| 12 | Webhook receipt stored | Pass | Delivery receipts and worker verified |
| 13 | LibreTranslate health works | Pass | Provider health and CLI language/test paths verified |
| 14 | Manual translation works | Pass | CLI/API test path verified previously |
| 15 | Single translation route works | Partial+ | Route planning/API/test delivery exists |
| 16 | Translation group works without loops | Partial+ | Group fanout and loop-prevention tests exist |
| 17 | Translation UI CRUD works | Partial | Admin UI exists; full CRUD controls need depth |
| 18 | Events ingest feed and plan posts | Partial+ | JSON/ICS ingest and dry-run posts exist; live posts/reminders remain |
| 19 | Automod shadow mode logs actions without punishment | Pass | Shadow tests record detections/actions without Discord enforcement |
| 20 | Moderation cases are stored for live actions | Pass | Cases, notes, dry-run actions persist |
| 21 | Onboarding assigns roles only when configured | Not yet live | Rule state exists; live role assignment not implemented |
| 22 | Custom command safe templating works | Partial+ | Safe template rendering and usage records exist |
| 23 | Tickets/forms lifecycle works | Partial | Open/submission persistence exists; close/archive/staff flow unfinished |
| 24 | Poll/giveaway state persists | Partial+ | Poll/giveaway create/vote/entry persists; close/winner/reroll unfinished |
| 25 | XP cooldowns work | Not yet | Awards/leaderboard exist; cooldown/message ingestion unfinished |
| 26 | Backups create/list/verify/restore | Partial+ | Create/list/verify and restore command exist; restore drill/hardening pending |
| 27 | All Rust checks pass | Pass | Last full fmt/clippy/test gate passed |
| 28 | V2 remains untouched | Superseded by explicit decommission | Initial build avoided V2 secrets; later user explicitly requested retiring active pre-V3 leftovers |

