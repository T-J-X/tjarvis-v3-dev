# V3 dashboard visual review

The [readiness board](docs/STATUS.md#v3-readiness) tracks wider project work. This review covers only the existing V3 console. Use the [dashboard skill](.agents/skills/v3-dashboard-review/SKILL.md) and [isolation guide](docs/ISOLATED_VALIDATION.md).

## Page headings and publishing status after PR #55

- [x] Base `cloud/v3-visual-finish-2d63c9e` on signed `main` at `2d63c9ecbce947b5ad5d3ad2caf29268ccf8b672`, tree `ddee2c92dc7070824d3c2b24435a51a0aa06b282`. Keep both login pages, permissions and publishing rules unchanged.
- [x] Put one spaced uppercase page heading on navy above the light banner. Keep one visible publishing state. Preserve the channel graph, the orbit mark and reduced motion. Edit palette and title tokens in `apps/admin/src/components/control-map-shell.module.css`, the heading in `shell/page-header.tsx`, the task banner in `console/task-banner.tsx` and the glass in `shell/navigation-glass.module.css` under the same components directory. Standalone styles live in `crates/tjarvis_ui/src/console.css`.
- [x] On admin tree `3c168e9097164fed65f196256bbe7fd3c3036549`, run `npm run check` and `npm test` in `apps/admin` (45 passed). On UI tree `2e9e5ef54fc8d4336337c681da8fba9ac447873b`, run `cargo fmt --check -p tjarvis_ui`, `cargo test --locked --offline -p tjarvis_ui --lib` (2 passed) and rebuild the `tjarvis_web` example `isolated_dashboard`.
- [x] Run `dashboard_smoke` in `tests/support/dashboard.py` (blob `1294caced4d39fe076e26e952ef05cf75061afb0`) with that example, Chromium and disposable PostgreSQL. All 143 checks passed. The private browser review covers 110 views at 1440 and 390 px, including alternate paths and open menus. All 214 non-login frames have one heading outside and above the banner. All 206 signed-in frames have one Test indicator.
- [ ] Review the private comparison before owner-local signing. Confirm the current base, reconcile any parallel edits and replay the source patch against the exact parent. Native devices and live delivery remain separate checks.

## Approved Translation Mesh typography after PR #54

- Work on `cloud/v3-mesh-osd-0ac84ee` from verified `main` at `0ac84ee79e08b8b67cfdd5406ddfe6b571415955`. The tree matches the signed PR #54 head below. Prior trees remain available for the Settings and studios review (`da4454756698744656c0c7fbf7ce3ab859435951`) and typography A (`6ffdd49ed23566d4704d09a64303acb6bd448aa1`).
- Option B uses Saira Condensed Bold for the two Mesh headings and Titillium Web for the workspace. The four original TTFs and both SIL OFL 1.1 notices are served from `apps/admin/public/fonts`. Source files are pinned to [Google Fonts](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl) under `sairacondensed` and `titilliumweb`.
- In `apps/admin`, `npm run check` and all 45 tests in `npm test` passed on admin tree `822cd8d448b8aab92c8a4625e316fcbc325d66ee`. The focused `tests/support/dashboard.py` → `dashboard_smoke` run passed 102 checks with test blob `9f6b88b892220ffb2c62a329b937503f1c0b9da3`, the existing Rust `isolated_dashboard` example and disposable PostgreSQL.
- Chromium matched the approved heading and breadcrumb metrics at 39 widths from 320 to 1440 px. Graph selection, touch, 2× zoom and blocked-font fallback passed. Five login, overview and menu captures matched their references byte for byte. Native Safari, physical phones and live services were outside this review.
- [ ] Before owner signing, recheck `main` and unpublished parallel work. Apply one patch matching the local starting tree. Verify the replay tree against the private handoff.

## Earlier Settings and studios review on PR #54

- Review the isolated `cloud/v3-visual-review-072cc0a` changes against the [signed PR head](https://github.com/T-J-X/tjarvis-v3-dev/pull/54) on `cloud/v3-glass-review-717c3cf`. The parent is `072cc0aabda948041217be07e2bf98b4195d5ec4`, tree `d8091d1f387125c10c1423b5fb55fa9f4b8d73eb`. The original cumulative patch is already in that parent.
- The review covers Settings access controls, Events records and Translation Mesh channel selection. Compare the mobile layouts with the original login, overview and menu. Preserve user-supplied names, the Test gate and Discord permissions.
- Tested `apps/admin` tree `f7ae5731fd7be4a7325227b0eba9a007bb96f823` and `tests/support/dashboard.py` blob `1cae09b12b59e03c2ec4b39aaa1b17ccf6867094`. From `apps/admin`, `npm run check` and all 45 tests in `npm test` passed.
- `dashboard_smoke` in `tests/support/dashboard.py` passed 100 checks on the built Next app, cached Rust example and disposable PostgreSQL fixture. The focused Playwright review checked each page at 27 widths from 320 to 1440 px. The login, overview and menu matched five reference PNGs byte for byte.
- This work carries forward into the current cumulative patch. The original PR-head patch remains available for comparison.

## Prior signed console and original base

- Target `T-J-X/tjarvis-v3-dev` on `main` at verified commit `717c3cf79a4b8c871c9c2e9457443baa747f8fdb`, tree `197820d9f45d29ae0a8c1af248366be22bd58ab8`.
- Review branch `cloud/v3-glass-review-717c3cf` preserves the earlier `cc16e16c4ab18ae8deedc9dd6575e6023e11993a` comparison separately.
- The console reuses the navy panel tokens, login glass and local display face. Keep the original login, Verify with Discord, publishing gates, settings, copyright and dependencies intact.

### Prior acceptance evidence

- Tested `apps/admin` tree `d12dc849a1e73cc7313d41f3b82a7d1f6e2e50d6` and `tests/support/dashboard.py` blob `a3faf0523c45dcfbd466ddeedbc6a8d5da533d66`. The private handoff identifies the full replay tree including these instructions.
- From `apps/admin`, the individual `npm run check` steps passed (lint, both type checkers and production build). `npm test` passed 45 of 45.
- In isolation, `tests/support/dashboard.py` → `dashboard_smoke` passed 90 checks with Chromium, a disposable PostgreSQL fixture and the existing Rust example. This focused review excluded the full CLI and daemon run.
- Browser evidence covers 16 overview widths from 320 to 1440 px, 11 safety layouts, keyboard and touch navigation, and 14 contrast pairs. Login captures at 390 and 1440 px matched signed main byte for byte. All 39 route keys resolved uniquely.
- GitHub and private Library connectors were available. The separate Browser plugin was absent. Local Playwright provided browser interaction and capture. No new connector, external font or plugin is required.
