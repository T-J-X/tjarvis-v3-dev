# Master Codex Goal Prompt for Next Chat

You are continuing the TJARVIS V3 admin consolidation effort.

Current objective:

- Keep the Ubuntu-hosted Next admin (`/home/terry/tjarvis-v3-rust/apps/admin`) as the only operational frontend.
- Keep Rust SSR service as backend data source.
- Complete auth hardening and finish the UI polish so no route returns blank content when logged in.

Known state before you start:

1) Auth/session and `/api` routing have been updated to avoid `/api/api/...` duplication:
- `apps/admin/src/lib/admin-session-guard.ts` now normalizes base URL before calling `/admin/session`.
- `apps/admin/next.config.ts` now normalizes base API path and rewrites to `${normalizedApiBase}/:path*`.

2) Translation mesh workbench is implemented and wired:
- `apps/admin/src/components/studio/translation-workbench.tsx`
- route cards in studio module render configure/preview/proof for this surface.

3) Settings RBAC panel is usable and no-op-safe:
- `apps/admin/src/components/settings/user-settings-page.tsx`

4) Lint + production build pass for frontend:
- `npm run -s lint`
- `npm run -s build`

What still needs completion:

- End-to-end live validation on HTTPS tailnet host
  - `https://tjarvis-node.tailc69e48.ts.net`-style URL equivalent.
- Browser smoke with real Discord OAuth session:
  - confirm callback lands, and session survives `/admin` page-to-page navigation.
- Verify Rust callback config and cookie behavior in live env.

Next required actions:

1. Run live check script against running admin:
   - `curl -i https://<frontend>/api/admin/session`
   - confirm endpoint returns `authenticated: true` after OAuth login
2. Open pages by click chain:
   - `/admin` → `/admin/translation` → `/admin/events` → `/admin/user-settings` → `/admin/doctor` → back to `/admin`
   - ensure no unexpected redirect to `/admin/login`.
3. If still dropping session, validate Rust env vars:
   - `TJARVIS_ADMIN_MODE=discord_rbac`
   - `TJARVIS_PUBLIC_BASE_URL=https://<frontend-host>`
   - `TJARVIS_ADMIN_FRONTEND_ORIGIN=https://<frontend-host>`
   - ensure `TJARVIS_API_BASE_URL` and `TJARVIS_RUST_BASE_URL` are set consistently.
4. Complete phase-7 UI plan:
   - modular CSS split
   - professional responsive polish
   - consistent status badge usage (`StatusPill`) across studio/settings modules.
