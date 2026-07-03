# Frontend Framework Decision

Date: 2026-07-01

## Decision

Keep the TJARVIS V3 owner console on Rust + Axum + Leptos SSR.

Do not switch the admin frontend to Dioxus, Yew, Sycamore, Seed, or a JavaScript SPA at this stage.

## Why

The V3 admin console is an operator surface: status panels, forms, channel/role selectors, Doctor output, queues, receipts, and audit tables. That shape benefits from server-rendered HTML, low client weight, and direct access to the Rust/PostgreSQL domain layer.

Leptos SSR is the clean fit because:

- It stays inside the Rust workspace.
- It runs through the existing Axum daemon path.
- It gives fast server-rendered first paint.
- It avoids a separate frontend build/runtime stack for the private admin panel.
- It can grow into targeted hydration/islands for richer controls without hydrating the whole app.

The current UI already uses this path through `tjarvis_ui` and `tjarvis_web`.

## What Was Checked

The user supplied a 2026 Rust frontend framework article that ranks Leptos highly and also discusses Yew, Dioxus, Sycamore, and Seed:

`https://medium.com/@priya.raimagiya/the-5-best-rust-frontend-frameworks-reviewed-for-2026-4694dad8f181`

Official Leptos docs confirm the current V3 direction is valid for this shape:

- SSR docs: `https://book.leptos.dev/ssr/index.html`
- Islands docs: `https://book.leptos.dev/islands.html`

Dioxus remains a good future option if TJARVIS later needs a native desktop/mobile app from one Rust UI codebase:

`https://dioxuslabs.com/`

## Practical Frontend Path

1. Keep `/admin` server-rendered in Rust.
2. Keep operator actions as protected HTTP calls to the existing Axum API.
3. Use progressive JavaScript only for small snappy interactions already present today: form actions, previews, inline status updates, and secret session storage.
4. Add Leptos hydration/islands only where a control clearly needs richer client state.
5. Keep the design dark, fast, dense, and polished rather than turning the console into a marketing page.

## Current Design Pass

The latest visual pass added:

- Animated TJARVIS V3 orbit/comet logo based on the older login/header direction.
- Icon navigation and active page icon treatment.
- Dark glass shell with flatter data panels for scan speed.
- Modern font stack: `Geist`, `Inter`, `Aptos`, Apple/SF, Segoe, system fallback.
- Responsive mobile/tablet app shell with safe-area navigation, accessible drawer controls, 44px touch targets, contained tables/forms, and no page-width overflow in tested desktop/mobile viewports.
- Reduced-motion handling for decorative animations.

## Status

Decision accepted for V3: Leptos SSR stays.

Next frontend work should focus on feature depth, auth/RBAC enforcement, and polished interaction details, not a framework migration.
