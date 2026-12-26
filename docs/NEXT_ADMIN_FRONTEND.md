# Next Admin Frontend

The V3 console uses Next.js for rendering and Rust for protected operations.

## Purpose

`apps/admin` is a parallel, Vercel-ready TJARVIS V3 admin frontend. It exists to unlock a more modern product UI while keeping Rust/Axum and the bot worker as the source of truth.

The current Rust SSR admin remains available. This Next app should be treated as the new frontend track until it is fully wired, authenticated, and promoted.

## Stack

- Next.js App Router 16.2.10
- React 19.2
- TypeScript stable plus TypeScript 7 native preview through `@typescript/native-preview`
- Tailwind CSS v4
- shadcn/ui with Radix base
- TanStack Query
- TanStack Table
- Zustand
- Framer Motion
- Recharts
- lucide-react

## TypeScript 7

The app follows the VS Code TypeScript 7 preview path:

```bash
npm run typecheck
npm run typecheck:native
```

`typecheck:native` runs:

```bash
tsgo --noEmit -p tsconfig.json
```

`@typescript/native-preview` is pinned through npm and exposes `tsgo`. Keep normal `next build` on the stable Next toolchain until TS7 native compiler support is ready for production builds.

## Backend Boundary

The browser calls the same-origin `/api/tjarvis/*` routes. Next forwards each request once to the configured Rust service. It preserves status codes, redirects and session cookies. A network failure after a write can mean the server committed the change. Re-read the resource before submitting again.

Configure the processes separately.

- On Next, `TJARVIS_RUST_BASE_URL` selects the Rust origin for auth and `TJARVIS_API_BASE_URL` can specify a separate API base. A trailing `/api` is optional. With neither value, Next uses `TJARVIS_BIND_ADDR` or the loopback Rust listener on port 8787. Keep both paths on the intended instance.
- On Rust, `TJARVIS_ADMIN_FRONTEND_ORIGIN` can point to the private Next listener to forward console pages, nested studios and Next assets. Keep it distinct from the Rust listener. The Rust API remains authoritative.
- Use `discord_rbac` for signed browser sessions. Next does not turn the private admin shared secret into a browser credential. See [the runbook](RUNBOOK.md#discord-admin-login-and-rbac) for login and role refresh.

An unavailable session service produces an unavailable screen. An explicitly signed-out user goes to login. A missing or inconsistent server response blocks sensitive controls. The dashboard never selects a sample guild on failure. Publishing reads the effective guild mode, confirms changes through Rust and refreshes after ambiguous replies. A Test click carries an explicit dry-run instruction, including when another browser recently armed Live.

Overview tiles count reported checks. Activity and Analytics use up to 100 recent guild entries from `/api/logs?summary=true`. The summary excludes raw audit metadata and actor and target identifiers. The counts describe that window only. Delivery proof comes from the selected guild and module, with pending, failed and dry-run states kept separate.

## Local Commands

From `apps/admin`:

```bash
npm run dev -- --hostname 127.0.0.1 --port 3090
npm run lint
npm run typecheck
npm run typecheck:native
npm run build
```

The full frontend gate builds Next before exercising the production route handlers against a loopback fixture.

```bash
npm run check
npm test
```

## Current UI Direction

The TJARVIS owner console keeps these navigation and design conventions.

- route-aware AdminShell for `/admin` plus catch-all `/admin/[...route]`
- five primary areas: Overview, Modules, Automate, Activity, Settings
- Module Dock search for the full workflow catalog
- first viewport answers: next action, publish-gate stack, server health, launch path, flagship Translation Mesh, recent proof
- honest module readiness states: Ready, Dry-run, Watch, Planning, Needs proof, Blocked
- mobile top app bar, bottom nav, and searchable module drawer
- standalone `/legal/privacy` and `/legal/gdpr` pages
- no external-builder or competitor-style labels in the frontend
- footer remains `Created by TJX © 2026`

Overview counts passed launch and module checks from Rust. A workflow score counts each reported destination once, even if multiple tasks open it. A destination with no matching report shows `No check` and stays out of the denominator. Studio headers display the check for that route. The overview displays the reported metric. Use the posting mode control and delivery receipts to confirm how a write ran.

## Browser QA

Follow the [isolated validation guide](ISOLATED_VALIDATION.md) for both test paths. The route tests in `npm test` pair a temporary production Next server with an in-memory API on loopback. The optional `--dashboard` check runs Chromium against the same compiled routes, the Rust router and worker, and a disposable PostgreSQL database. It also opens the Rust console directly and inspects its Test requests. Neither path needs an existing developer login, OAuth account or Discord connection.

For visual review, check a narrow mobile viewport and the desktop sidebar. Include login redirects, publishing feedback, lost receipts and a guild change.

The July 2026 handover records earlier deployment and visual comparisons. A local build makes no assertion about a currently running host. Service routing, real OAuth, external provider behavior and live Discord delivery require separate authorized validation.
