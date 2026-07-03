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

## Safety Rules

- Do not commit `.env`.
- Do not print or copy old secrets.
- Use PostgreSQL as the production launch database.
- Keep admin binding private until authentication is implemented.
