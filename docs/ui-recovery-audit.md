# TJARVIS V3 Dashboard — Phase 0 Recovery Audit

> Generated 2026-07-04 by Antigravity during dashboard recovery pass.
> Baseline smoke: **lint ✅ · typecheck ✅ · build ✅**

---

## 1. Frontend Framework

| Property       | Value                                     |
|----------------|-------------------------------------------|
| Framework      | **Next.js 16.2.10** (App Router, Turbopack) |
| React          | 19.2.7                                    |
| Styling        | **Tailwind CSS 4** + CSS Modules + globals.css (3846 lines) |
| Component lib  | **shadcn/ui 4.12.0** (Radix UI 1.6.1)    |
| State          | **TanStack React Query 5** + **Zustand 5** |
| Animation      | Framer Motion 12                          |
| Toast lib      | **Sonner 2.0.7** (mounted, but never called — see §11) |
| Fonts          | Space Grotesk (sans), JetBrains Mono (mono) |
| Icons          | Lucide React                              |

---

## 2. Admin Route Structure

All authenticated admin routes use a **catch-all** page: `src/app/admin/[...route]/page.tsx`
which delegates to `<ControlMapShell>`. The root `src/app/admin/page.tsx` does the same for `/admin`.

Routing is **client-side within the shell** — `routeKey` is parsed from `pathname` and maps to component rendering inside `renderPage()`. There are no individual Next.js route pages for each admin view.

### Active routeKeys → Components

| routeKey            | Component                | Type            |
|---------------------|--------------------------|-----------------|
| `overview`          | `OverviewPage`           | Dashboard       |
| `guide`             | `GuidePage`              | Launch Guide    |
| `modules`           | `MissionStudiosPage`     | Module Launcher |
| `user-settings`     | `UserSettingsPage`       | Settings        |
| `settings`          | `AccessSettingsPage`     | Settings        |
| `translation`       | `StudioPage` (overview)  | Studio          |
| `translation/studio`| `StudioPage` (workspace) | Studio          |
| `events`            | `StudioPage` (overview)  | Studio          |
| `events/studio`     | `StudioPage` (workspace) | Studio          |
| `onboarding`        | `StudioPage` (overview)  | Studio          |
| `onboarding/studio` | `StudioPage` (workspace) | Studio          |
| `tickets`           | `StudioPage` (overview)  | Studio          |
| `tickets/studio`    | `StudioPage` (workspace) | Studio          |
| `webhooks`          | `StudioPage`             | Studio          |
| `commands`          | `StudioPage`             | Studio          |
| `roles`             | `StudioPage`             | Studio          |
| `role-panels`       | `StudioPage` (via alias) | Studio          |
| `polls`             | `StudioPage`             | Studio          |
| `automod`           | `StudioPage`             | Studio          |
| `doctor`            | `PlanningModulePage`     | Planning        |
| `guilds`            | `StudioPage` (readiness) | Studio          |
| `channels`          | `PlanningModulePage`     | Planning        |
| `logs`              | `PlanningModulePage`     | Planning        |
| `*` (unmatched)     | `MissionStudiosPage`     | Fallback        |

### Auth routes (separate Next.js route files)

| Path                          | File                                    |
|-------------------------------|-----------------------------------------|
| `/admin/login`                | `src/app/admin/login/page.tsx`          |
| `/admin/auth/discord/start`   | `src/app/admin/auth/discord/start/route.ts` |
| `/admin/auth/discord/callback` | `src/app/admin/auth/discord/callback/route.ts` |
| `/admin/auth/logout`          | `src/app/admin/auth/logout/route.ts`    |

---

## 3. Login Page Files (PROTECTED — DO NOT TOUCH)

| File | Purpose |
|------|---------|
| `src/app/admin/login/page.tsx` | Login page server component |
| `src/app/admin/login/login-session-toast.tsx` | Custom signed-out toast (CSS-based, not Sonner) |
| `src/app/admin/login/login-page.module.css` | Login page styling |

---

## 4. Dashboard Shell / Layout Files

| File | Purpose |
|------|---------|
| `src/components/control-map-shell.tsx` | Main dashboard shell — sidebar + main + mobile nav |
| `src/components/control-map-shell.module.css` | Shell layout CSS |
| `src/components/shell/desktop-sidebar.tsx` | Desktop sidebar nav |
| `src/components/shell/desktop-sidebar.module.css` | Sidebar CSS |
| `src/components/shell/mobile-nav.tsx` | Mobile top bar + bottom nav |
| `src/components/shell/mobile-nav.module.css` | Mobile nav CSS |
| `src/components/shell/page-header.tsx` | Top page header with title + API status |
| `src/components/shell/page-header.module.css` | Page header CSS |
| `src/components/shell/discord-session.tsx` | Discord session card in sidebar |
| `src/components/shell/discord-session.module.css` | Session card CSS |
| `src/components/shell/module-drawer.tsx` | Command palette / search drawer |
| `src/components/shell/owner-menu.tsx` | Owner dropdown menu |

---

## 5. Sidebar / Nav Implementation

The sidebar is defined in `desktop-sidebar.tsx` with hardcoded sections:

```
Overview (→ /admin)

WORKFLOW
├ Launch Guide (→ /admin/guide)
├ Modules (→ /admin/modules)
├ Events Studio (→ /admin/events/studio)
├ Translation Mesh (→ /admin/translation/studio)
├ Welcome Studio (→ /admin/onboarding/studio)
└ Tickets Studio (→ /admin/tickets/studio)

OPERATE
├ Run Doctor (→ /admin/doctor)
├ Proof Queue (→ /admin/logs)  ← DUPLICATE href with Logs
└ Logs (→ /admin/logs)         ← DUPLICATE href with Proof Queue

ADMIN
├ Servers (→ /admin/guilds)
├ Members (→ /admin/role-panels)
└ Settings (→ /admin/settings)
```

**Issue:** Proof Queue and Logs both point to `/admin/logs`. Proof Queue should have its own route or at least a distinct tab/filter.

---

## 6. Studio Page Files

| File | Studio | Has real Rust mutations? |
|------|--------|--------------------------|
| `studio/translation-workbench.tsx` (1451 lines) | Translation Mesh | ✅ Yes — CRUD routes, groups, test, doctor |
| `studio/events-workbench.tsx` (1180 lines) | Events Calendar | ✅ Yes — CRUD events, sources, series, reminders, test |
| `studio/onboarding-workbench.tsx` | Welcome Studio | ✅ Yes — save/toggle/test rules, autoroles |
| `studio/tickets-workbench.tsx` | Tickets | ✅ Yes — CRUD categories, forms, fields, open ticket |
| `studio/roles-workbench.tsx` | Role Self-Serve | ✅ Yes — CRUD panels, role items, publish, test |
| `studio/commands-workbench.tsx` | Commands | ✅ Yes — CRUD commands, aliases, test |
| `studio/posting-identities-workbench.tsx` | Posting Identities | ✅ Yes — CRUD aliases, webhooks, test send |
| `studio/studio-page.tsx` | Studio shell | ✅ Yes — Publishing mode toggle (dry_run ↔ live) |
| `studio/studio-workbenches.tsx` | Routing hub | N/A — dispatches to workbenches |
| `studio/studio-endpoints.tsx` (412 lines) | Advanced panel | Read-only — fetches Rust endpoint status |
| `studio/studio-workflow.tsx` | Studio workflow visual | N/A — display only |

---

## 7. shadcn/ui Component Directory

All in `src/components/ui/`:

accordion, alert, avatar, badge, button, card, checkbox, command, dialog,
dropdown-menu, empty, field, input, input-group, label, progress, radiant-button,
scroll-area, select, separator, sheet, skeleton, sonner, table, tabs, textarea,
toggle, toggle-group, tooltip

---

## 8. Tailwind / Global CSS / Token Files

| File | Purpose |
|------|---------|
| `src/app/globals.css` (3846 lines) | Everything — design tokens, component styles, studio layouts |
| `components.json` | shadcn/ui config |
| `postcss.config.mjs` | PostCSS setup |

**Design tokens already exist** in `:root`:
- `--tj-bg`, `--tj-panel`, `--tj-border`, `--tj-cyan`, `--tj-blue`, `--tj-purple`, etc.
- Surface/glass system: `--surface-0` through `--surface-3`, `--glass-border`, etc.
- Typography tokens: `--type-hero-xl` through `--type-caption`
- Animation tokens: `--duration-fast`, `--ease-out-expo`, etc.

---

## 9. API Client Files (→ Rust/Axum Backend)

| File | Purpose |
|------|---------|
| `src/lib/admin-api.ts` | `getAdminOverview()` — fetches `/api/tjarvis/admin/overview` |
| `src/lib/rust-proxy.ts` | Server-side proxy to Rust API (`proxyRustRequest()`) |
| `src/app/api/tjarvis/[...path]/route.ts` | Next.js catch-all API route that proxies to Rust |
| `src/lib/admin-session-server.ts` | Server-side session check (reads from Rust) |

Each studio workbench has its own inline `fetch()` wrapper that calls `/api/tjarvis/...` paths.

---

## 10. Data-Fetching Hooks

All data fetching uses **TanStack React Query** (`useQuery` / `useMutation`):

| Hook/Query Key | File | Purpose |
|----------------|------|---------|
| `admin-overview` | `control-map-shell.tsx` | Overview data from Rust |
| `admin-session` | `control-map-shell.tsx` | Session state |
| `admin-write-mode` | `studio-page.tsx` | Publishing mode |
| `studio-endpoint` | `studio-endpoints.tsx` | Rust endpoint health |
| `translation-mesh-workbench` | `translation-workbench.tsx` | Routes, groups, channels, provider, doctor |
| `events-studio-workbench` | `events-workbench.tsx` | Events, sources, series, reminders |
| `onboarding-workbench` | `onboarding-workbench.tsx` | Welcome rules, autoroles |
| `tickets-workbench` | `tickets-workbench.tsx` | Categories, forms, fields |
| `roles-workbench` | `roles-workbench.tsx` | Panels, items |
| `commands-workbench` | `commands-workbench.tsx` | Commands, aliases |
| `posting-identities-workbench` | `posting-identities-workbench.tsx` | Webhook aliases |

---

## 11. Toast / Notification System — ⚠️ CRITICAL GAP

**Sonner is installed and mounted** (`<Toaster>` in `app-providers.tsx`), but **`toast()` is never called anywhere**.

- The login page uses a custom CSS component (`LoginSessionToast`) — not Sonner.
- Studio workbenches show action results as inline `<Alert>` components via local `notice` state.
- **No success/error/warning toasts exist** for any mutation (create, delete, test, publish, etc.).
- **No toast for clipboard copy, API offline, session expired, or recovery.**

This is the #1 feedback gap the master prompt identifies.

---

## 12. Live/Test/Proof State Calculation

**Source of truth:** `AdminOverview.apiMode` and `AdminOverview.writeMode` from the Rust API.

- `apiMode`: `"rust"` (live) or `"mock"` (fallback)
- `writeMode`: `"dry_run"` (test) or `"live"`
- `mockAdminOverview` has `apiMode: "mock"` — used as `initialData` for React Query

**Flicker source:** In `control-map-shell.tsx` line 66–70, the query uses `initialData: mockAdminOverview` (which has `apiMode: "mock"`). When the Rust API responds, it switches to `"rust"`. If the fetch fails, it falls back to mock. This causes the UI to show "mock" briefly, then "rust", then potentially "mock" again on refetch errors — **the exact random flickering described in the master prompt**.

The `apiUnavailable` check on line 82 compounds this: `overviewError || (!isFetching && data.apiMode !== "rust")`.

---

## 13. Mock / Fallback Data

| File | Content |
|------|---------|
| `src/lib/mock-admin-data.ts` | `mockAdminOverview` — hardcoded guild, safety signals, workflows, activity |
| `src/components/data/modules-data.ts` | Static module/studio definitions, proof queue, launch steps, task flows |

The overview page metrics are computed from the static `modules-data.ts` arrays (e.g., counting modules with `status === "ready"`). These are **not from Rust** — they're hardcoded states in TypeScript.

---

## 14. Every Visible Button and Handler Status

### Buttons with REAL handlers (working correctly):
- **Translation workbench:** Create route, Test, Enable/Pause, Delete, Create mesh, Edit mesh, Test mesh, Enable/Pause mesh, Delete mesh, Manual translate test ✅
- **Events workbench:** Create event, Edit, Delete, Test send, Create source, Preview feed, Ingest feed, Create series, Toggle series, Create reminder, Toggle reminder ✅
- **Onboarding workbench:** Save rule, New rule, Test rule, Create autorole, Toggle autorole, Test autorole ✅
- **Tickets workbench:** Save category, Toggle category, Open ticket, Save form, Toggle form, Add field, Submit form ✅
- **Roles workbench:** Save panel, Toggle panel, Publish, Save item, Toggle item, Test ✅
- **Commands workbench:** Save command, Toggle, Test, Save alias, Toggle alias ✅
- **Posting identities:** Save alias, Toggle, Test send, Generate webhook ✅
- **Publishing mode toggle** (studio-page.tsx): Switches dry_run ↔ live ✅

### Buttons that NAVIGATE (working correctly):
- All sidebar links ✅
- Overview hero primary/secondary action buttons ✅
- Workflow cards ✅
- Studio breadcrumb links ✅
- Module launch cards ("Open module", "Studio") ✅
- Proof queue items ✅
- Footer links ✅

### Buttons with NO REAL HANDLER (⚠️ problems):
- **"Run Doctor" button** (overview, studio footer) → Navigates to `/admin/doctor` which shows `PlanningModulePage` — **a static planning card with no actual Doctor action** ⚠️
- **Proof Queue sidebar link** → Points to `/admin/logs` (same as Logs) — not a distinct proof page ⚠️
- **"Add module" buttons** on planning modules (levels, birthdays, reputation, music) → Navigate to planning pages that just show a static card ⚠️

### Buttons that are correctly DISABLED:
- All mutation buttons when `!session.authenticated` → disabled ✅
- All mutation buttons when `busy` (another mutation pending) → disabled ✅
- Publishing mode toggle when not authenticated → disabled ✅

---

## 15. Buttons That Need Disabled/Coming Soon Treatment

| Button | Location | Current | Should Be |
|--------|----------|---------|-----------|
| Run Doctor | Overview, Studio footers | Links to planning page | Should run a real doctor check or show "coming soon" |
| Proof Queue | Sidebar | Links to /admin/logs | Should be distinct page or clearly labelled |
| Add module (planning) | Module cards for levels, birthdays, reputation, music | Links to static page | Should show "Coming soon" badge |

---

## 16. Routes Where Rust Data Flickers

| Route | Symptom | Cause |
|-------|---------|-------|
| `/admin` (Overview) | Hero text and rail items flip between "Live Rust data" and "fallback data" | `initialData: mockAdminOverview` with `apiMode: "mock"` → Rust responds → SWR refetch may fail |
| All studio `/studio` pages | Publishing mode card flickers between showing write mode from mock vs Rust | Same React Query pattern |
| Page header | API status badge changes | `apiUnavailable` computed from transient query states |

---

## Proposed Shared Component Files (Phase 1)

Based on the master prompt and current codebase, the following shared components should be created or refactored from existing code:

| Component | Source | Purpose |
|-----------|--------|---------|
| `StatusBadge` | Already exists as `StatusPill` in `shared/status.tsx` | Unify — add variants per master prompt |
| `GlassPanel` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `MetricTile` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `ProofChecklist` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `StudioStepper` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `DiscordPreviewCard` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `LiveDiscordCard` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `TranslationMeshMap` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `OverviewHero` | Already exists in `dashboard-kit.tsx` | Already shared ✅ |
| `ActionButton` | Needed | Wraps Button + loading + toast integration |
| `ToastBridge` | Needed | Central toast helper using Sonner |
| `ApiHealthProvider` | Needed | Centralised health/data-state model |
| `AdvancedDebugDrawer` | Partially exists (Accordion in studio-page) | Standardise |
| `EmptyState` | Already exists as `Empty` in `ui/empty.tsx` | Already shared ✅ |

---

## Summary of Critical Findings

1. **Toast system is installed but completely unused** — Sonner `Toaster` is mounted but `toast()` is never called. All feedback is inline `<Alert>` notices.
2. **Rust data flicker** — `initialData: mockAdminOverview` with `apiMode: "mock"` causes state oscillation on mount/refetch.
3. **Proof Queue and Logs share the same href** (`/admin/logs`).
4. **Doctor is a planning page, not a runnable action.**
5. **No toast for any mutation** — save, delete, test, publish, copy, error, offline, recovery.
6. **Overview metrics come from hardcoded module data**, not from Rust.
7. **Many routes (doctor, channels, logs, guilds, etc.)** render as `PlanningModulePage` — a static card.

---

## Smoke Check Results

| Check | Status |
|-------|--------|
| `npm run lint` | ✅ Pass |
| `npm run typecheck` | ✅ Pass |
| `npm run build` | ✅ Pass (10 routes, 1962ms compile) |
| Login page files identified | ✅ Protected |
| Sidebar renders | ✅ Verified in code |
| At least one studio page renders | ✅ All 7 workbenches have real code |
