# Next Admin Frontend

Status: scaffolded, server-hosted, and browser-verified on 2026-07-02.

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

The intended production boundary is:

```text
Next.js admin UI on Vercel
  -> REST through Rust Axum for data/actions
  -> SSE or WebSocket through Rust Axum for live logs/events
  -> Discord OAuth/session contract agreed before production promotion

Rust service
  -> Axum API
  -> Discord bot worker
  -> Durable jobs
  -> Database
  -> Webhook and live-write safety gates
```

Set this environment variable when the Rust API contract is ready:

```bash
TJARVIS_API_BASE_URL=http://100.72.197.69:8787/api/
```

On the Ubuntu host this still reaches the Rust daemon directly. From external tailnet clients, Tailscale Serve currently maps `100.72.197.69:8787` to the Next frontend for UI comparison.

Without that variable, `/api/tjarvis/admin/overview` returns safe preview data so the UI can be designed and deployed as a preview without touching Discord.

## Local Commands

From `apps/admin`:

```bash
npm run dev -- --hostname 127.0.0.1 --port 3090
npm run lint
npm run typecheck
npm run typecheck:native
npm run build
```

Full local frontend gate:

```bash
npm run check
```

## Current UI Direction

The implemented direction is now a TJARVIS owner console rather than a generic KPI dashboard:

- route-aware AdminShell for `/admin` plus catch-all `/admin/[...route]`
- five primary areas: Overview, Modules, Automate, Activity, Settings
- Module Dock search for the full workflow catalog
- first viewport answers: next action, publish-gate stack, server health, launch path, flagship Translation Mesh, recent proof
- honest module readiness states: Ready, Dry-run, Watch, Planning, Needs proof, Blocked
- mobile top app bar, bottom nav, and searchable module drawer
- standalone `/legal/privacy` and `/legal/gdpr` pages
- no external-builder or competitor-style labels in the frontend
- footer remains `Created by TJX © 2026`

## Browser QA

Verified locally at:

```text
http://127.0.0.1:3090/admin
```

Verified on the Ubuntu/Tailscale live comparison URL at:

```text
http://100.72.197.69:8787/admin
```

Server process state:

```text
Next production service: systemctl --user status tjarvis-admin-next.service
Next internal bind:      127.0.0.1:3090
External comparison URL: tailscale serve --tcp=8787 -> 127.0.0.1:3090
Rust daemon:             still running as tjarvisd; no bot restart was performed
Restore Rust admin URL:  tailscale serve --tcp=8787 off
```

Server dependency/tooling state:

```text
Node: v24.18.0 in /home/terry/.local
npm: 11.16.0
TypeScript native preview: @typescript/native-preview 7.0.0-dev.20260702.3
Audit hygiene: npm audit --omit=dev reports 0 vulnerabilities
```

Local Browser QA covered `/admin`, `/admin/guide`, `/admin/modules`, `/admin/polls`, `/legal/privacy`, and `/legal/gdpr` at desktop `1440x900`, tablet `820x1180`, mobile `390x844`, and small mobile `320x740`.

Results:

- title: `TJARVIS V3 Admin`
- no forbidden frontend wording from external-builder or old competitor labels
- no horizontal overflow
- desktop sidebar visible only on desktop
- mobile app bar and bottom nav visible on admin routes below `900px`
- 320px header hides the guild subtitle to prevent clipped text
- publish-gate stack renders on `/admin`
- legal pages render without admin chrome

Server-hosted Browser QA on `http://100.72.197.69:8787/admin` passed after the Ubuntu deploy: `Server Console` rendered, Module Dock access was present, the publish-gate stack rendered, no forbidden wording appeared, and page-width overflow was `0`.

## Remaining Work

- Replace preview data with real Axum overview endpoints.
- Decide whether Discord OAuth/session is owned by Next or proxied through Rust.
- Add CSRF/CORS/cookie-domain rules before production promotion.
- Add SSE or WebSocket live event stream from Rust.
- Deploy a Vercel preview after env and repo ownership are confirmed.
- Keep Rust SSR admin available until the Next frontend has authentication and live API parity.
