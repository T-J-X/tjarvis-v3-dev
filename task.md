# V3 dashboard visual review

The [readiness board](docs/STATUS.md#v3-readiness) tracks wider project work. This review covers only the existing V3 console. Use the [dashboard skill](.agents/skills/v3-dashboard-review/SKILL.md) and [isolation guide](docs/ISOLATED_VALIDATION.md).

## Source and scope

- Target `T-J-X/tjarvis-v3-dev` on `main` at verified commit `717c3cf79a4b8c871c9c2e9457443baa747f8fdb`, tree `197820d9f45d29ae0a8c1af248366be22bd58ab8`.
- Review branch `cloud/v3-glass-review-717c3cf` preserves the earlier `cc16e16c4ab18ae8deedc9dd6575e6023e11993a` comparison separately. Apply only one cumulative patch.
- The console reuses the navy panel tokens, login glass and local display face. Keep the original login, Verify with Discord, publishing gates, settings, copyright and dependencies intact.

## Acceptance evidence

- Tested `apps/admin` tree `d12dc849a1e73cc7313d41f3b82a7d1f6e2e50d6` and `tests/support/dashboard.py` blob `a3faf0523c45dcfbd466ddeedbc6a8d5da533d66`. The private handoff identifies the full replay tree including these instructions.
- From `apps/admin`, the individual `npm run check` steps passed (lint, both type checkers and production build). `npm test` passed 45 of 45.
- In isolation, `tests/support/dashboard.py` → `dashboard_smoke` passed 90 checks with Chromium, a disposable PostgreSQL fixture and the existing Rust example. This focused review excluded the full CLI and daemon run.
- Browser evidence covers 16 overview widths from 320 to 1440 px, 11 safety layouts, keyboard and touch navigation, and 14 contrast pairs. Login captures at 390 and 1440 px matched signed main byte for byte. All 39 route keys resolved uniquely.
- GitHub and private Library connectors were available. The separate Browser plugin was absent. Local Playwright provided browser interaction and capture. No new connector, external font or plugin is required.

## Pending owner review

- [ ] TJX reviews the original login, previous console and navy glass candidate in the private comparison package.
- [ ] After approval, verify the unchanged base and patch checksum, replay once, compare `git write-tree` with the handoff, then sign locally with the owner's GPG key. Reconcile any branch movement first. No deployment is part of this review.
