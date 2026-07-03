# Auth Repair Writeup — 2026-07-03

## TL;DR

The repeated “sign out on every click” behavior was almost certainly due API base URL normalization for `/api` paths, not the translation component itself.

I fixed three auth-path choke points and kept the UI behavior aligned to existing login/session contracts:

1. Middleware session checks now call a normalized admin-session endpoint that does not double-prefix `/api`.
2. Next.js rewrite target now handles env values that already include `/api` (no more `/api/api/...`).
3. Translation and settings studio surfaces now compile cleanly and keep server/client auth state in sane sync.

I also verified lint/build end-to-end (`npm run -s lint`, `npm run -s build`) after the fixes.

## What was inspected

- `apps/admin/src/lib/admin-session-guard.ts`
- `apps/admin/middleware.ts`
- `apps/admin/src/lib/rust-proxy.ts`
- `apps/admin/next.config.ts`
- `apps/admin/src/app/admin/login/page.tsx`
- `apps/admin/src/components/studio/translation-workbench.tsx`
- `apps/admin/src/components/settings/user-settings-page.tsx`
- `apps/admin/src/components/studio/events-workbench.tsx`
- `apps/admin/src/components/studio/studio-page.tsx`
- Rust admin endpoints in `crates/tjarvis_web/src/lib.rs` (cookie/session flow)
- `docs/NEXT_ADMIN_FRONTEND.md` and current status/repair handovers for environmental context.

## Why pages appeared “data-less” after login

If `TJARVIS_API_BASE_URL` was set to an `/api/`-ending URL (which existed in deployment notes), the old rewrite logic built destinations like:

- Next rewrite old: `destination = ${base}/api/:path*`
- Result when base already had `/api`: `/api/api/...`

That breaks session check and protected API reads:

- middleware calling `/admin/session` repeatedly got unsigned responses
- client queries for overview/events/translation could all fail
- UI looked logged-in visually in one frame and bounced on route changes

## Exact fixes made

### 1) Normalize Rust API base for admin session checks

File: `apps/admin/src/lib/admin-session-guard.ts`

- Added helper to normalize base before appending `admin/session`:
  - if base already ends in `/api`, do not duplicate
  - otherwise append `/api`

Result: session check URL is always one canonical path.

### 2) Normalize Next rewrite destination for `/api/:path*`

File: `apps/admin/next.config.ts`

- Added normalized base builder:
  - if env ends in `/api`, use that path as-is
  - else add `/api`
- rewrites now point to `${normalizedApiBase}/:path*` (not always `.../api/:path*`).

Result: works both with:

- `http://host:8787`
- `http://host:8787/api/`

### 3) Translation workbench compile/state cleanup

File: `apps/admin/src/components/studio/translation-workbench.tsx`

- removed unused `TranslationProofPayload` type
- removed forced effect that only flips query enablement at mount
- kept proof queries enabled by default for deterministic load
- replaced plain `<a href="/admin/doctor">` with Next `<Link href="/admin/doctor">`

### 4) Settings page form sync cleanup

File: `apps/admin/src/components/settings/user-settings-page.tsx`

- replaced effect-based mutation that triggered lint errors with a simpler one-time sync path
- still supports local edit state for roles/owner-bypass
- kept mutation path and query invalidation behavior intact
- improved dirty-state behavior by marking local edits explicitly.

### 5) Minor warning cleanup

- `events-workbench.tsx` catch arg unused -> switched to empty catch
- removed unused `BorderBeam` import in `studio-page.tsx`

## Validation

Commands run in `apps/admin`:

```bash
npm run -s lint
npm run -s build
```

Outcome: zero lint/build errors after this set of changes.

## Known constraints

- I could not directly hit the live Ubuntu service from this environment, so I did not fully re-run browser automation against `/admin` in your remote tailnet path.
- This repo-side fix makes session verification resilient to `/api/`-typed endpoints; if any auth issue persists, it now likely points to:
  - wrong Discord callback URI in Rust env
  - cookie domain/path mismatch at the proxy edge
  - bot/rust service mode mismatch (`discord_rbac` vs fallback mode) on the live process.
