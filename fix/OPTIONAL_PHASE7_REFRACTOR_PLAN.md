# Phase-7 Optional Refactor Plan (Monolithic CSS -> Modular)

## Goal

Finish the UI clean-up and make the admin platform visually consistent and responsive without changing auth contracts.

## 1) CSS modularization

- Split large global style file into module-level CSS for:
  - shell (`admin-shell`, sidebar, app bars)
  - studios (`translation`, `events`, `doctor`, `modules`)
  - settings/user settings
  - route badges and panel cards
- Keep shared tokens in `:root` and legacy utility classes in `globals.css`.
- Export per-module classes with clear naming (`studio-translation-*`, `studio-events-*`, etc.).

## 2) Translation Mesh (requested completion)

- Keep `Workbench / Preview / Proof` tabs stable.
- Add status-pill-first row using existing `StatusPill`:
  - `ready`, `watch`, `needs-proof`, `blocked`
- Ensure read-only vs write actions are explicit:
  - read path always visible
  - write controls gated by signed session.
- Reuse dropdown + channel sync actions for both create and read states.

## 3) RBAC UX / owner controls

- Keep owner-session gating model:
  - `/admin` pages still require auth in middleware.
  - `admin-rbac` save/write actions still require signed-in session.
- In settings:
  - show current policy summary card
  - show selected-role chips
  - show clear "owner bypass" status
  - save controls disabled with explicit guidance when not signed in.

## 4) Responsive polish

- Enforce consistent breakpoints at:
  - desktop >= 1024
  - tablet 768-1023
  - mobile <= 767
- Normalize horizontal overflow for studio panels and module cards.
- Ensure status rows and pills do not wrap poorly.

## 5) Smoke checks to pass after this phase

- `/admin`, `/admin/settings`, `/admin/user-settings`, `/admin/translation`, `/admin/events`, `/admin/role-panels`, `/admin/polls`, `/admin/doctor`
- Click between routes 3+ times without a forced login prompt when session exists
- `/api/admin/session` should return JSON with `authenticated: true` during active session.
