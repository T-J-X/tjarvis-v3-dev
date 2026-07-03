# Executive Summary

TJARVIS V3 is now the only active TJARVIS lineage on the host. Pre-V3 filesystem material has been moved into a locked legacy archive, and old Docker volumes/networks have been removed.

## Active Host State

```text
/home/terry/tjarvis-v3-rust
tjarvis-v3-postgres-1
tjarvis-v3-libretranslate-1
tjarvis-v3_postgres_data
tjarvis-v3_tjarvis_private
```

## What V3 Is Today

- Pure Rust workspace.
- PostgreSQL-backed source of truth.
- Docker Compose for Postgres and LibreTranslate.
- Axum daemon with health/readiness/status/admin APIs.
- Rust/Leptos private admin UI.
- Operator CLI: `tjarvisctl`.
- SQLx migrations and DB helpers.
- Durable jobs queue and worker loop.
- Webhook registry, sealed webhook tokens, delivery receipts, and delivery worker.
- Translation routes/groups and LibreTranslate health/test paths.
- Events source ingest, JSON/ICS parsing, event storage, dry-run announcements, scheduled announcement worker.
- Automod shadow evaluation and detection/action records.
- Moderation cases, notes, and dry-run action planning.
- Onboarding, roles, commands, tickets/forms, polls/giveaways, levels, birthdays, reputation/economy, and music data/dry-run slices.
- Doctor checks plus Discord invite URL, REST preflight, credentialed dry-run gateway startup, channel/role cache, and dev-guild command registration proof.
- Owner-console Events/Onboarding controls, Frontend RBAC policy selection, and the polished dark Leptos SSR admin UI.

## What V3 Is Not Yet

V3 is not yet the complete live MEE6-class replacement. The system still needs the intentional live Translation Mesh proof, `/tjarvis status` and `/tjarvis doctor` manual Discord smoke, Discord OAuth/session enforcement for Frontend RBAC, live Discord permission/role hierarchy checks, live module executors, full admin CRUD/control depth, recurrence/RSVP/event depth, retention jobs, and launch hardening.

## Latest Verification

The last full Rust gate passed on the remote host:

```bash
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Runtime smoke checks also passed for `/ready`, admin setup/events pages, Discord role cache, Events preview, Discord preflight, channel Doctor, and dry-run daemon startup.
