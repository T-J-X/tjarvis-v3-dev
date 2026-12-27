# TJARVIS V3

Author: TJX

TJARVIS V3 is a clean Rust/PostgreSQL rebuild of TJX's private Discord platform.

This repository is intentionally separate from every pre-V3 build. Legacy V1/V2 material is retired outside the active project tree and must not be read, copied, or used as a secret/config source.

## First Foundation

- Rust workspace
- PostgreSQL through Docker Compose
- SQLx migrations
- `tjarvisctl db migrate`
- `tjarvisctl db check`
- `tjarvisd` with `/health`, `/ready`, and `/api/status`
- Dry-run write mode defaults

## Admin Frontend

The Next.js console in `apps/admin` uses Rust/Axum for authentication, guild data and publishing decisions. The built-in Leptos console remains available when `TJARVIS_ADMIN_FRONTEND_ORIGIN` is unset. See [Next admin](docs/NEXT_ADMIN_FRONTEND.md) for the proxy contract and [the runbook](docs/RUNBOOK.md) for access policy.

## Developer admin login

The optional developer login grants an owner session only for the configured synthetic development guild. It is off by default and cannot be enabled in production. Both Next and Rust require explicit `TJARVIS_ENV=development` or `TJARVIS_ENV=test`, `TJARVIS_ADMIN_DEV_LOGIN_ENABLED=true`, `discord_rbac` admin mode, the exact `DISCORD_DEV_GUILD_ID`, and nonempty server-only `TJARVIS_ADMIN_DEV_LOGIN_USERNAME` and `TJARVIS_ADMIN_DEV_LOGIN_PASSWORD`. Restart both services after changing configuration; old developer sessions without a current credential binding are rejected.

Next sends credentials to Rust using a POST form. The browser receives the signed session cookie on success. Failed credentials return to the login page with `error=dev`. Removing the override disables existing developer sessions.

## Isolated checks

Start with the [V3 readiness board](docs/STATUS.md#v3-readiness) and [agent guidance](AGENTS.md).

[Run the fixture tests](docs/ISOLATED_VALIDATION.md) to exercise the CLI, daemon, workers and dashboard without a Discord account or an existing database.

## Safety Rules

- Do not commit `.env`.
- Do not print or copy old secrets.
- Use PostgreSQL as the production launch database.
- Keep admin access private. Treat the shared-secret and signed-session modes as separate authentication contracts.
- Discord output defaults to Test mode. Live requires explicit agreement from the daemon and the guild, followed by the applicable module and target checks.
