# Current Live State

Last checked: 2026-07-02

## Host

```text
Host: tjarvis-node
SSH: terry@100.72.197.69
Repo: /home/terry/tjarvis-v3-rust
Bind: 100.72.197.69:8787
Public base URL: http://100.72.197.69:8787
Admin mode: discord_rbac
Write mode: dry_run
Admin session TTL: 86400 seconds
Test guild: 1521789484956516402
```

Health from the Ubuntu host:

```bash
curl -fsS http://100.72.197.69:8787/ready
```

Expected shape:

```json
{"status":"ready","database_ready":true,"error":null}
```

Current daemon after the latest safety disarm:

```text
672041 ./target/debug/tjarvisd
```

External browser routing:

```text
Tailscale Serve maps tcp://100.72.197.69:8787 to the Next frontend at 127.0.0.1:3090.
The Rust daemon remains running and still owns the host-local 100.72.197.69:8787 listener.
Disable the comparison route with: tailscale serve --tcp=8787 off
```

## Access

Admin UI currently shown to tailnet browsers:

```text
http://100.72.197.69:8787/admin
```

Parallel Next admin frontend:

```text
Local path: /Users/terry/tjarvis-v3-rust/apps/admin
Server path: /home/terry/tjarvis-v3-rust/apps/admin
Server service: systemctl --user status tjarvis-admin-next.service
Internal URL: http://127.0.0.1:3090/admin
External comparison URL: http://100.72.197.69:8787/admin
Status: Vercel-ready preview app scaffolded, server-hosted, and browser-verified.
Backend boundary: Rust/Axum remains authority; preview data is active until real API overview endpoints are wired.
```

Rust SSR admin routes are externally paused while the Tailscale comparison route is active. Restore them with `tailscale serve --tcp=8787 off` before using these Rust-rendered pages from a browser:

Setup/RBAC:

```text
http://100.72.197.69:8787/admin/setup?guild_id=1521789484956516402
```

Events:

```text
http://100.72.197.69:8787/admin/events?guild_id=1521789484956516402
```

Role Panels:

```text
http://100.72.197.69:8787/admin/role-panels?guild_id=1521789484956516402
```

Reaction Roles:

```text
http://100.72.197.69:8787/admin/reaction-roles?guild_id=1521789484956516402
```

Translation:

```text
http://100.72.197.69:8787/admin/translation?guild_id=1521789484956516402
```

Legal:

```text
http://100.72.197.69:8787/legal/privacy
http://100.72.197.69:8787/legal/gdpr
```

## Naming And Legal Posture

- Product name: TJARVIS / TJARVIS V3.
- Creator/author: TJX.
- Footer: `Created by TJX © 2026`.
- Privacy/GDPR pages say TJARVIS does not use advertising trackers, profiling, resale datasets, marketing pixels, or cross-site profiling.
- Operational Discord/admin data is stored only for enabled server features.

## Clean-State Rules

- V3 path is `/home/terry/tjarvis-v3-rust`.
- Do not pull config, secrets, compose files, or runtime state from V1/V2.
- Legacy material is archive/reference only.
- Old product labels must not appear in UI, source, docs, or generated handovers.
