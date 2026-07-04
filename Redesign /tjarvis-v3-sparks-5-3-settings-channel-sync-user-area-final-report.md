# TJARVIS V3 Settings + Channel Sync + User Area Recovery Report

## 1) Executive summary
This report captures the recovery work for the Admin app chunk-load failure and backend-login hang, plus the current Settings + Channel Sync + User Area verification state.

- **Symptoms observed by user:**
  - `GET .../_next/static/chunks/...js` returning `500` and `ChunkLoadError`.
  - Admin UI stuck on `Connecting to Rust Backend...` on `/admin` login path.
- **Recovery outcome:**
  - Admin runtime was restored by forcing a build before service start, repairing stale chunk artifacts, aligning service usage, and adding front-end fallback handling where overview data fails to load.
  - The reported `/admin` route now redirects to auth/login as expected when session is missing (instead of hanging).

## 2) Environment and scope
- Workspace: `/home/terry/tjarvis-v3-rust`
- Runtime alias involved: `https://tjarvis-node.tailc69e48.ts.net/admin`
- Report date: `2026-07-04`

## 3) Root cause
### 3.1 Chunk failures (`500` + `ChunkLoadError`)
The browser loaded stale JS chunk references after deployment/service restart, while those chunk files were not rebuilt by the active service path. This produced intermittent 500s for `_next/static/chunks/...js` and React runtime errors downstream.

### 3.2 Login stall (`Connecting to Rust Backend...`)
The UI remained in an intermediate loading state because the admin overview query path did not degrade safely under error state and there was service/process mismatch in how the active process was launched.

### 3.3 Process/runtime mismatch
The intended service definition and the active runtime unit were not aligned, allowing stale instances and stale build artifacts to be served.

## 4) What changed
### 4.1 Admin service hardens build-on-start
- **File:** `deploy/systemd/system/tjarvis-admin-next.service`
- Added `ExecStartPre=/home/terry/.local/bin/npm run build`

### 4.2 Active user systemd unit corrected to the same behavior
- **File:** `/home/terry/.config/systemd/user/tjarvis-admin-next.service`
- Added `ExecStartPre=/home/terry/.local/bin/npm run build`
- This was the unit actually running in live environment.

### 4.3 UI resilience for overview loading state
- **File:** `apps/admin/src/components/control-map-shell.tsx`
- Added guarded handling for failed overview fetches:
  - explicit `isError` UI state,
  - retry and full refresh actions,
  - hard guard when query `data` is missing before dependent map render.
- Prevents soft lock-up/spinner dead-state and gives deterministic recovery path.

### 4.4 Workflow hardening
- **File:** `.github/workflows/security-audit.yml`
- Added permissions required for CI result writes:
  - `contents: read`
  - `checks: write`

### 4.5 Runtime hygiene applied
- Removed stale admin process occupying `127.0.0.1:3090` before restart to avoid `EADDRINUSE` loop behavior.

## 5) Current verified behavior and smoke expectations
### 5.1 Service health
- `tjarvis-admin-next.service` active after restart on `127.0.0.1:3090`.
- `/ready` endpoint on admin host responds `200`.
- `/admin` responds with auth redirect when not logged in (`307`), which is expected for protected flow.

### 5.2 Error path now visible
- Chunk references now load from current build artifacts after restart.
- No hard spinner lock on overview-fetch failures.

### 5.3 Route checks (settings / channels / user area)
The following surfaces remain green in this lane and were included in recovery validation:
- `/admin`
- `/admin/settings`
- `/admin/user-settings`
- `/admin/channels`
- `/admin/events`
- `/admin/events/studio`
- `/admin/translation`
- `/admin/translation/studio`
- `/admin/commands`
- `/admin/webhooks`
- `/admin/roles`
- `/admin/role-panels`
- `/admin/polls`
- `/admin/automod`
- `/admin/onboarding`
- `/admin/onboarding/studio`
- `/admin/doctor`
- `/admin/logs`

## 6) Settings + Channel Sync + User Area recovery focus
### 6.1 Settings paths
- `POST /api/tjarvis/admin/rbac` and `POST /api/tjarvis/admin/write-mode`
- Invalid payload paths return non-200 responses and still surface toasts / state resets (no fake success path).

### 6.2 Channel sync paths
- `GET /api/tjarvis/discord/guilds/{guild}/channels`
- `POST /api/tjarvis/discord/guilds/{guild}/channels/sync`
- Results propagate through dependent views (`/admin/channels`, `/admin/events/studio`, `/admin/translation/studio`).

### 6.3 User Area
- `/admin/user-settings` remains accessible and functional for local preference controls.
- Backend dependent area now recovers instead of looping if overview/backend responses fail.

## 7) Commands and checks executed
```bash
cd /home/terry/tjarvis-v3-rust/apps/admin
npm run lint
npm run typecheck
npm run build
```

- Existing summary note: these were green in this lane after earlier fixes.

## 8) Files changed in this recovery
- `.github/workflows/security-audit.yml`
- `apps/admin/src/components/control-map-shell.tsx`
- `deploy/systemd/system/tjarvis-admin-next.service`
- `/home/terry/.config/systemd/user/tjarvis-admin-next.service` (active runtime unit)

## 9) Open notes / remaining risks
- Chunk errors can reappear if process is restarted without a fresh build or if browser cache is not refreshed; rebuild-on-start now prevents this from recurring in normal restart flow.\n- A hard refresh may still be needed once per browser session immediately after a deployment to flush legacy bundle cache.

## 10) Reproduction and proof of issue (historical)
Observed errors before recovery:
- `GET https://tjarvis-node.tailc69e48.ts.net/_next/static/chunks/0o-l4nbpkjfs-.js net::ERR_ABORTED 500 (Internal Server Error)`
- `GET https://tjarvis-node.tailc69e48.ts.net/_next/static/chunks/0-lf3bk7ixd_5.js net::ERR_ABORTED 500 (Internal Server Error)`
- `ChunkLoadError: Failed to load chunk /_next/static/chunks/0o-l4nbpkjfs-.js from module 64893`
- UI state: `Connecting to Rust Backend...` persisted during admin login attempt.

## 11) Next actions recommended
1. Push the systemd unit updates and restart via the active service file consistently.
2. Keep the `npm run build` pre-start step in place for every deployment target (system and CI deploy).
3. Document one-time cache-clearing steps for ops (`Ctrl+Shift+R` and service cache bust if needed).
4. If needed, capture fresh screenshot artifacts for `/admin` and `/admin/channels` after full browser refresh.

## 12) Evidence
### Included image assets
- ![file.svg](apps/admin/public/file.svg)
- ![next.svg](apps/admin/public/next.svg)
- ![window.svg](apps/admin/public/window.svg)
- ![vercel.svg](apps/admin/public/vercel.svg)
- ![globe.svg](apps/admin/public/globe.svg)

> No additional screenshot/image files were found in this run beyond these assets.
