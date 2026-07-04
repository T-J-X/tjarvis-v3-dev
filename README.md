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

A parallel Vercel-ready Next.js admin frontend now lives in:

```text
apps/admin
```

It implements the TJARVIS V3 Control Map direction and keeps Rust/Axum as the backend authority.

Current Ubuntu comparison routing maps the old tailnet URL to Next:

```text
http://100.72.197.69:8787/admin -> 127.0.0.1:3090/admin
```

The Rust daemon and Discord bot remain running behind that comparison route. Use `tailscale serve --tcp=8787 off` on the server to reveal the Rust/Axum admin surface externally again. See `docs/NEXT_ADMIN_FRONTEND.md` for service commands, TypeScript 7 native-preview checks, API boundary notes, and remaining production wiring.

## Developer admin login

You can enable the dev override login by setting both:

```text
TJARVIS_ADMIN_DEV_LOGIN_USERNAME=<your-dev-username>
TJARVIS_ADMIN_DEV_LOGIN_PASSWORD=<your-dev-password>
```

When both values are set (trimmed, non-empty), `/admin/login` shows a developer login form in addition to Discord login. Bad credentials now return to `/admin/login` with `error=dev`, and correct credentials proceed through normal admin session flow.

Tip: keep these values in `.env` for local/UAT and `.env.production` on the host, and do not commit either file. Restart the Next service after changes.

Startup logs are emitted from both the dev-login route and admin login page:
- `[admin-startup] environment ...`
- `[admin-login-startup] environment ...`

These logs include only boolean presence and string lengths, never plain credentials.

## Safety Rules

- Do not commit `.env`.
- Do not print or copy old secrets.
- Use PostgreSQL as the production launch database.
- Keep admin binding private until authentication is implemented.
