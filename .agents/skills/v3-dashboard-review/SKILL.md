---
name: v3-dashboard-review
description: Review TJARVIS V3 dashboard changes in apps/admin, compare the approved login and signed-in console with synthetic browser fixtures, and prepare a source-only patch for owner signing. Use for V3 visual, navigation, accessibility and responsive regression work.
---

# Review the V3 dashboard

1. Read `AGENTS.md`, `.agents/AGENTS.md`, `apps/admin/AGENTS.md`, `task.md` and the relevant guides in `apps/admin/node_modules/next/dist/docs`. Check the GitHub base SHA, tree and signature against the checkout. Preserve unpushed work and prior handoffs.
2. Compare like-for-like captures with the approved build. Use the checked-in login, `globals.css` and local fonts for reference. Keep the login, Discord verification, session boundaries, settings and Test/Live gates intact. Treat guild names as data.
3. For design review, use `product-design:audit` when available. Apply `vercel:react-best-practices` to component changes and `build-web-apps:frontend-testing-debugging` for browser checks. Discover capabilities per session. Do not install integrations for routine review.
4. In `apps/admin`, run `npm run check` and `npm test`. For the full isolated run, follow [the project recipe](../../../docs/ISOLATED_VALIDATION.md#optional-browser-check) from the repository root. It requires Rust, cached dependencies, disposable PostgreSQL, Python Playwright and Chromium. For a focused rerun, record the exact fixture and entry point reused. Keep real services, credentials and live data out of the test.
5. Check 320 and 390 px phones, both sides of 560 and 900 px, tablet, laptop and 1440 px desktop. Exercise actual keyboard, touch, focus return, navigation selection and action states. Inspect text contrast, fallback surfaces, overlap, overflow, page errors and blocked network attempts. Verify progress and disabled actions with the API fixture. Capture comparable unedited images outside the repository.
6. Record exact acceptance results and gaps in the current handoff. Follow the root signing instructions, including clean replay and a fresh base check. Keep screenshots and the signed-off source patch separate. Use the approved private Library for requested transfers and verify the returned IDs and bytes. Stop for visual approval before the owner signs.
