# Frontend And Mobile UI Notes

## Design Direction

TJARVIS should feel like a fast, modern 2026 Discord operations console:

- dark
- sleek
- snappy
- readable under repeated daily use
- beautiful, but not a landing page
- dense enough for admin workflows
- mobile-friendly without hiding the core controls

The current UI is Rust/Leptos SSR with embedded CSS/JS in:

```text
crates/tjarvis_ui/src/lib.rs
```

## Parallel Next Admin Track Added On 2026-07-02

After the owner explicitly approved a frontend split, a new Vercel-ready admin app was added at:

```text
apps/admin
```

This does not remove the Rust SSR admin. Rust/Axum and the bot worker remain the backend authority. The Next app is the modern frontend track for the 2026 Control Map direction.

Stack:

- Next.js App Router 16.2.10
- React 19.2
- Tailwind CSS v4
- shadcn/ui with Radix/Nova
- TanStack Query
- TanStack Table
- Zustand
- Framer Motion
- Recharts
- TypeScript native-preview support via `@typescript/native-preview` / `tsgo`

Local commands:

```bash
cd apps/admin
npm run dev -- --hostname 127.0.0.1 --port 3090
npm run lint
npm run typecheck
npm run typecheck:native
npm run build
```

The new `/admin` screen implements the TJARVIS owner-console concept:

- route-aware AdminShell plus catch-all `/admin/[...route]`
- five primary areas: Overview, Modules, Automate, Activity, Settings
- searchable Module Dock covering the workflow catalog
- next owner action as the visual anchor
- publish-gate stack instead of generic KPI tiles
- safe-to-post signal board
- flagship Translation Mesh panel
- honest readiness states for active, dry-run, planning, needs-proof, and blocked work
- mobile top app bar, bottom nav, and module drawer
- footer `Created by TJX © 2026`

Browser QA passed locally on `http://127.0.0.1:3091`:

```text
Routes: /admin, /admin/guide, /admin/modules, /admin/polls, /legal/privacy, /legal/gdpr
Viewports: 1440x900, 820x1180, 390x844, 320x740
Results: no forbidden frontend wording, no horizontal overflow, correct desktop/mobile nav, legal pages outside admin chrome.
```

The frontend-to-backend boundary is documented in:

```text
docs/NEXT_ADMIN_FRONTEND.md
```

## Branding

Current branding:

- TJARVIS V3 text lockup and TJX owner mark
- dark graphite operating-console shell
- Manrope display/body font with Geist Mono for technical labels
- icon navigation
- footer with TJX credit
- Privacy and GDPR pages

Do not introduce external-builder or competitor-style product labels in frontend code or pages.

## Server-Hosted Next Preview

The Ubuntu host is currently serving the Next frontend on the old comparison URL:

```text
http://100.72.197.69:8787/admin
```

Runtime state:

```text
Next service: systemctl --user status tjarvis-admin-next.service
Next internal bind: 127.0.0.1:3090
Tailscale Serve: tcp://100.72.197.69:8787 -> 127.0.0.1:3090
Rust daemon/bot: still running separately as ./target/debug/tjarvisd
```

Live Browser QA passed after deployment:

```text
Heading: Server Console
Module Dock access: present
Publish-gate stack: present
Forbidden frontend wording: none
Horizontal overflow: 0
```

## Mobile Patch Applied On 2026-07-02

Problem before:

- sidebar occupied too much first-screen height
- nav groups became cramped columns
- labels were forced into single-line ellipses
- user saw tiny/truncated module names instead of a modern dashboard

Fix:

- sidebar remains sticky but much shorter
- navigation becomes a two-row horizontal command rail
- group headings hide on mobile
- nav labels wrap up to two lines
- status metrics render in two columns on phone
- main content starts higher
- no horizontal page overflow

Validated live on:

```text
http://100.72.197.69:8787/admin/guilds?guild_id=1521789484956516402
```

Phone viewport:

```text
390x844
```

Results:

```text
Sidebar height: 251px
Content top: 265px
Body scroll width: 390px
Viewport width: 390px
Forced no-wrap nav labels: 0
Console issues: 0
```

Desktop viewport:

```text
1440x1000
```

Results:

```text
Body scroll width: 1440px
Viewport width: 1440px
Console issues: 0
```

## Continue Mobile Work

Next pages to inspect on phone:

- Events
- Translation
- Onboarding
- Tickets/Forms
- Polls/Giveaways
- Channels
- Webhooks
- Settings

For each page, validate:

- no horizontal body overflow
- tables are scrollable without breaking layout
- forms fit without clipped labels
- channel/role selectors are usable
- previews are visible and not buried
- toasts do not block critical controls
- footer/legal links still render
- console warnings/errors are zero
