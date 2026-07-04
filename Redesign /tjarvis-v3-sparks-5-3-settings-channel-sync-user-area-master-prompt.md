# TJARVIS V3 — Sparks 5.3 Master Recovery Prompt

## Paste this whole file into Sparks 5.3

You are working inside the real TJARVIS V3 repository.

This is not another visual-only polish pass. The dashboard already had partial recovery work, but the product is still not good enough because important owner workflows are not reliable or intuitive.

The immediate known pain points are:

- Settings do not reliably save.
- Channel sync still does not actually sync the channels.
- The user/settings area is not a proper owner area.
- Some pages still feel random and under-designed.
- Some controls may still look interactive without producing a meaningful result.
- The app must feel like the approved login screen expanded into a real command console.

The approved login page is the benchmark and must remain untouched.

---

# 0. Current Known Stack

The previous Phase 0 audit identified the app as:

- Next.js 16 App Router
- React 19
- Tailwind CSS 4
- shadcn/ui
- Radix UI
- TanStack React Query 5
- Zustand 5
- Framer Motion
- Sonner
- Space Grotesk as the intended dominant UI font
- Rust/Axum backend proxied through `/api/tjarvis/...`

Important architecture:

- Authenticated admin routes are rendered through `src/app/admin/[...route]/page.tsx`
- `/admin` renders through `src/app/admin/page.tsx`
- Both delegate into `ControlMapShell`
- Route handling is client-side inside `src/components/control-map-shell.tsx`
- Existing workbenches already contain real Rust mutations
- API calls should generally go through `/api/tjarvis/...`, which proxies to Rust

Protected login files:

```txt
src/app/admin/login/page.tsx
src/app/admin/login/login-session-toast.tsx
src/app/admin/login/login-page.module.css
```

Do not modify these files unless there is a critical security or build bug, and if so, stop first and report why.

---

# 1. Hard Non-Negotiables

Do not regress any completed recovery work.

Do not reintroduce:

- mock data as live state
- fake success messages
- silent no-op buttons
- fake metrics
- generic SaaS dashboard metrics
- duplicate Proof Queue / Logs behaviour
- Rust/live status flicker
- active controls on planning pages
- decorative-only widgets that do not bind to real data
- buttons that appear enabled but cannot complete their advertised action

All mutating actions must have:

- loading state
- disabled pending state
- success toast
- error toast
- visible result, receipt, or updated UI state
- query invalidation/refetch where required
- no success toast until persistence is confirmed

Do not make unsupported features look live.

If a backend endpoint is missing, either:

1. implement it end-to-end if the Rust backend is present in this repo and it is safe to do so, or
2. mark the feature as blocked/coming soon with an explicit reason and no fake success.

Do not fake persistence with frontend state for bot/guild settings.

Pure personal UI preferences may use localStorage only if no Rust-backed preference endpoint exists, but bot/guild settings must persist server-side.

---

# 2. Canonical Review URL

When reporting review links, always use HTTPS.

Use this origin:

```txt
https://tjarvis-node.tailc69e48.ts.net
```

Do not output the HTTP version.

All route links in the completion report must use:

```txt
https://tjarvis-node.tailc69e48.ts.net/admin
```

Examples:

```txt
https://tjarvis-node.tailc69e48.ts.net/admin
https://tjarvis-node.tailc69e48.ts.net/admin/settings
https://tjarvis-node.tailc69e48.ts.net/admin/user-settings
https://tjarvis-node.tailc69e48.ts.net/admin/channels
https://tjarvis-node.tailc69e48.ts.net/admin/events/studio
https://tjarvis-node.tailc69e48.ts.net/admin/translation/studio
```

---

# 3. Work Protocol

Do not start by redesigning UI.

Follow this exact order:

```txt
Phase 0: Repo audit and bug map
Phase 1: Settings save diagnosis and fix
Phase 2: Channel sync diagnosis and fix
Phase 3: Proper user/settings area rebuild
Phase 4: Cross-workbench selector refresh and query invalidation
Phase 5: UX cleanup and visual polish
Phase 6: Final smoke, build, and report
```

After each phase:

- run the phase-specific smoke checks
- fix failures before moving on
- keep a concise report of what changed and why

If you cannot satisfy a phase because a Rust endpoint is missing, stop and produce a blocker report with:

- missing endpoint
- frontend action needing it
- proposed request method/path/body
- proposed response shape
- affected UI routes
- safe temporary disabled UI state

---

# 4. Phase 0 — Repo Audit And Bug Map

Before editing, inspect the repository.

Run or manually perform equivalent searches:

```bash
git status --short
find src -maxdepth 4 -type f | sort | sed -n '1,220p'

rg -n "user-settings|settings|access settings|save settings|channels|sync|guilds|discord channels|channel list|ToastBridge|ActionButton|ApiHealthProvider|api/tjarvis|useMutation|invalidateQueries|refetch" src

rg -n "http://tjarvis-node|https://tjarvis-node|NEXT_PUBLIC|PUBLIC_ORIGIN|SITE_URL|ADMIN_URL|BASE_URL|callback|redirect" .

rg -n "Router|route|admin|channels|settings|guild|discord" . --glob "*.rs"
```

If Rust source is present, inspect the Axum router and handlers.

If Rust source is not present, inspect only the frontend and the Next proxy.

Produce a short audit before editing.

Required audit table:

| Item | Finding |
|---|---|
| Frontend framework | |
| API proxy file | |
| Rust route files found? | |
| Settings page files | |
| User settings page files | |
| Access/guild settings files | |
| Channel sync UI files | |
| Channel-related API functions | |
| Existing settings endpoints | |
| Existing channel endpoints | |
| Existing query keys | |
| ToastBridge location | |
| ActionButton location | |
| ApiHealthProvider location | |
| No-op buttons found | |
| Login files touched? | must be No |

Also produce this bug map:

| Broken flow | Route | Button/control | Current request | Current result | Root cause hypothesis |
|---|---|---|---|---|---|
| Settings save | | | | | |
| User settings save | | | | | |
| Channel sync | | | | | |
| Channel selectors stale after sync | | | | | |

Do not proceed until this is written.

---

# 5. Phase 1 — Settings Save Diagnosis And Fix

## Goal

Every settings page must either save correctly or clearly explain that the backend route is missing.

Known concern:

```txt
Settings do not save.
```

You must identify exactly which settings page or pages fail.

Likely routes to inspect:

```txt
/admin/settings
/admin/user-settings
/admin/guilds
/admin/channels
/admin/role-panels
/admin/webhooks
```

Likely files to inspect:

```txt
src/components/control-map-shell.tsx
src/components/settings/*
src/components/user-settings/*
src/components/shell/owner-menu.tsx
src/components/studio/*
src/lib/admin-api.ts
src/lib/rust-proxy.ts
src/app/api/tjarvis/[...path]/route.ts
```

Actual filenames may differ. Use repo search; do not assume.

---

## 5.1 Settings Save Contract

A setting is not considered saved until this whole chain succeeds:

```txt
User changes field
→ UI marks form dirty
→ User clicks Save
→ Save button enters loading state
→ request goes to correct `/api/tjarvis/...` path
→ backend returns non-error HTTP status
→ response body confirms saved state or updated record
→ React Query invalidates/refetches relevant query keys
→ UI exits dirty state
→ success toast appears
→ refresh/reopen shows persisted value
```

A failure must do this:

```txt
request fails or returns 4xx/5xx
→ Save button exits loading state
→ form remains dirty
→ error toast appears with useful detail
→ inline error area appears if appropriate
→ no fake success state
```

Do not show "Saved" if persistence did not happen.

---

## 5.2 Required Settings API Inspection

Find existing frontend functions or inline fetches for:

```txt
GET user settings
PATCH/PUT user settings
GET admin/access settings
PATCH/PUT admin/access settings
GET guild settings
PATCH/PUT guild settings
GET channels/settings
PATCH/PUT channels/settings
```

If no clean API client exists, create one.

Preferred new files if needed:

```txt
src/lib/admin-settings-api.ts
src/lib/admin-channels-api.ts
```

Do not duplicate fetch logic in every component.

Use the existing `/api/tjarvis/...` proxy pattern.

Recommended functions:

```ts
export async function getUserSettings(): Promise<UserSettings>
export async function updateUserSettings(input: UpdateUserSettingsInput): Promise<UserSettings>

export async function getAccessSettings(): Promise<AccessSettings>
export async function updateAccessSettings(input: UpdateAccessSettingsInput): Promise<AccessSettings>

export async function getGuildSettings(guildId?: string): Promise<GuildSettings>
export async function updateGuildSettings(input: UpdateGuildSettingsInput): Promise<GuildSettings>

export async function getDiscordChannels(guildId?: string): Promise<DiscordChannelsResponse>
export async function syncDiscordChannels(input?: SyncChannelsInput): Promise<SyncChannelsResult>
```

The exact endpoint paths must be discovered from the repo/Rust backend.

Do not invent paths if existing paths differ.

If no Rust endpoint exists, implement the frontend blocked state and include the exact endpoint proposal in the completion report.

---

## 5.3 Query Key Contract

Use stable React Query keys.

Recommended:

```ts
["admin", "overview"]
["admin", "session"]
["admin", "user-settings"]
["admin", "access-settings"]
["admin", "guild-settings", guildId]
["admin", "channels", guildId]
["admin", "channel-sync", guildId]
["studio", "translation", guildId]
["studio", "events", guildId]
["studio", "tickets", guildId]
["studio", "onboarding", guildId]
```

After settings save, invalidate only the relevant keys plus any route that uses the changed data.

Examples:

```ts
queryClient.invalidateQueries({ queryKey: ["admin", "user-settings"] })
queryClient.invalidateQueries({ queryKey: ["admin", "access-settings"] })
queryClient.invalidateQueries({ queryKey: ["admin", "overview"] })
queryClient.invalidateQueries({ queryKey: ["admin", "session"] })
```

Do not invalidate everything blindly if avoidable.

Do not reset UI to mock/fallback data while refetching.

Use stale previous data while refetching.

---

## 5.4 User Preference Settings

Personal user preferences may include:

```txt
theme preference
density preference
motion preference
default admin landing route
default write mode preference
toast verbosity preference
sidebar collapsed/default state
```

If Rust user preference endpoint exists, persist there.

If no Rust endpoint exists, use localStorage only for pure UI preferences and label them as "Stored on this device".

Do not store bot/guild settings in localStorage.

---

## 5.5 Access/Guild Settings

Server-affecting settings must persist server-side.

Examples:

```txt
admin role IDs
owner role IDs
allowed guild
default channels
logging channel
proof channel
events channel
tickets channel
welcome channel
translation source/target channels
write mode policy
live publish safeguards
```

These must not fake-save.

If endpoint missing, show:

```txt
Backend route required
This setting cannot be saved until the Rust API exposes a persistence endpoint.
```

The Save button should be disabled or marked unavailable, not silently successful.

---

## 5.6 Dirty State And Unsaved Changes

Settings pages must clearly show dirty state.

Required:

- Save button disabled when no changes
- Reset button appears/enables when dirty
- Unsaved changes message appears when dirty
- Save button shows loading while pending
- Saving disabled when Rust offline
- User cannot accidentally think changes persisted when they did not

Optional but preferred:

- browser navigation warning for dirty forms
- section-level dirty badges
- "Last saved" timestamp when available

---

## 5.7 Phase 1 Smoke Checks

Run these manually and report results.

```txt
/admin/settings
/admin/user-settings
/admin/guilds
```

For each applicable settings page:

1. Open page.
2. Confirm current values load from backend or explicitly labelled local device state.
3. Change one field.
4. Confirm Save enables.
5. Click Save.
6. Confirm loading state.
7. Confirm success toast only after request succeeds.
8. Confirm visible saved/receipt state.
9. Refresh page.
10. Confirm value persists.
11. Change field again.
12. Force/trigger invalid request if possible.
13. Confirm error toast.
14. Confirm form remains dirty after failure.
15. Simulate Rust offline.
16. Confirm Save disables or shows offline block.
17. Restore Rust.
18. Confirm page recovers without mock flicker.

Required commands after Phase 1:

```bash
npm run lint
npm run typecheck
npm run build
```

Do not continue if these fail.

---

# 6. Phase 2 — Channel Sync Diagnosis And Fix

## Goal

Channel sync must actually sync Discord channels or explicitly show why it cannot.

Known concern:

```txt
Sync does not sync the channels.
```

First identify what "sync channels" currently means in this repo.

Possible meanings:

```txt
A. Pull Discord channel list into the admin UI.
B. Push configured TJARVIS channel settings into Discord.
C. Sync channel permissions.
D. Refresh target channel selectors used by events/translation/tickets/welcome.
E. Sync webhooks/posting identities tied to channels.
```

Do not guess. Inspect the code and UI labels.

---

## 6.1 Channel Sync Contract

A channel sync is not considered successful until:

```txt
User clicks Sync channels
→ button enters loading state
→ request goes to correct backend endpoint
→ backend talks to Discord or its stored cache
→ backend returns concrete result
→ UI shows counts or clear result
→ channel list updates
→ relevant selectors update
→ query keys invalidate/refetch
→ success toast appears
→ refresh/reopen still shows synced channels if persisted
```

A good sync result should show as much of this as available:

```txt
guild id
guild name
requested at
completed at
source: Discord API / cache / Rust store
channels scanned
channels added
channels updated
channels unchanged
channels removed/archived
channels failed
permissions warning if any
last synced timestamp
request id / receipt id if available
```

If the backend only returns a list, derive safe counts on the frontend.

If the backend returns no useful result, show a blocker and propose a better response shape.

---

## 6.2 Required Channel UI

If `/admin/channels` is currently only a planning page, replace it with a real Channel Control page if the backend supports channels.

If the backend does not support it, keep it as a planning/blocked page but do not show a fake sync button.

A proper channel page should include:

```txt
Header:
- Discord Channels
- guild/server name
- Rust health
- last synced timestamp
- Sync channels primary action

Summary cards:
- total channels
- text channels
- voice channels
- categories
- forums/stage if available
- missing permissions warnings

Main list:
- search
- filter by type
- channel name
- type
- id
- parent/category
- permissions status if available
- usable by modules? yes/no

Usage map:
- Events target channels
- Translation source/target channels
- Tickets category/channel targets
- Welcome channel
- Logs/proof channel
```

Do not overload the page. Use tabs if needed:

```txt
Channels
Usage
Sync History
Advanced
```

Advanced should hold raw JSON, IDs, request details, and debug output.

---

## 6.3 Channel Selectors Across Studios

After sync, channel dropdowns/selectors must update in:

```txt
/admin/events/studio
/admin/translation/studio
/admin/onboarding/studio
/admin/tickets/studio
/admin/settings
/admin/webhooks or posting identities if applicable
```

Search the code for duplicated channel options.

Do not maintain separate hardcoded channel lists in each studio.

Create or consolidate shared channel query/helper if needed:

```ts
useDiscordChannels(guildId?)
```

or:

```ts
getDiscordChannels()
```

Selector rules:

- show loading state while channels load
- show empty state if no channels
- show "Sync channels" action if list is empty/stale
- disable selector if Rust offline
- do not show fake channel options
- support search if channel list is long
- display channel name and type
- store channel ID, not display name
- handle deleted/missing channels gracefully

If an already-saved channel ID no longer exists, show:

```txt
Missing channel: <id>
Sync channels or choose a replacement.
```

---

## 6.4 Backend Endpoint Discovery

Search for existing endpoints that may already do this:

```txt
channels
guild channels
discord channels
sync channels
refresh guild
cache channels
channel list
```

Possible paths may include:

```txt
/api/tjarvis/admin/channels
/api/tjarvis/admin/channels/sync
/api/tjarvis/admin/guilds/:guildId/channels
/api/tjarvis/admin/discord/channels
/api/tjarvis/admin/guild/channels
```

Do not assume the exact path. Discover it.

If endpoint exists but frontend uses wrong path/method/payload, fix the frontend.

If frontend is correct but backend returns stale data, inspect query invalidation/cache.

If backend is missing and Rust source exists in repo, implement the minimal Rust endpoint safely:

```txt
GET channels for current guild
POST sync channels for current guild
```

Only do this if you can build/test the Rust side.

If Rust source is not present, do not fake it. Mark backend blocker.

---

## 6.5 Channel Sync Failure Modes To Handle

Handle these clearly:

```txt
401/403 session expired
403 Discord permission missing
404 guild not found
409 sync already running
429 Discord rate limited
500 Rust/backend error
Network offline
Rust API offline
Empty guild/channel list
Bot not in guild
Bot cannot view channels
```

Each must produce:

- error toast
- inline error or blocked state
- no fake success
- retry path where appropriate

---

## 6.6 Phase 2 Smoke Checks

Run and report:

1. Open `/admin/channels` or the actual channel sync route.
2. Confirm page is real if backend exists, or clearly blocked if not.
3. Click Sync channels.
4. Confirm loading state.
5. Confirm request URL and HTTP status.
6. Confirm success toast only on success.
7. Confirm visible sync result.
8. Confirm channel list updates.
9. Refresh page.
10. Confirm channels persist or reload from Rust.
11. Open `/admin/events/studio`.
12. Confirm event channel selector uses synced channels.
13. Open `/admin/translation/studio`.
14. Confirm source/target channel selectors use synced channels.
15. Open `/admin/tickets/studio`.
16. Confirm channel/category selectors use synced channels where applicable.
17. Simulate Rust offline.
18. Confirm sync disables and selectors do not fake data.
19. Force an invalid/error response if possible.
20. Confirm error toast and no fake success.

Required commands after Phase 2:

```bash
npm run lint
npm run typecheck
npm run build
```

Do not continue if these fail.

---

# 7. Phase 3 — Proper User Area And Settings UX

## Goal

Build a proper owner/user area instead of a thin settings page.

This should feel like a high-quality owner control surface, not placeholder settings.

Recommended route structure:

```txt
/admin/user-settings     → personal owner workspace/preferences
/admin/settings          → guild/admin access settings
/admin/guilds            → server/guild context and readiness
/admin/channels          → Discord channel sync/control, if backend exists
```

If existing routing differs, preserve URLs but improve the mapped page.

---

## 7.1 User Area Purpose

The user area should answer:

```txt
Who am I signed in as?
Which guild am I controlling?
Is my session healthy?
What are my UI/operator preferences?
What is my default safety mode?
What has recently changed?
What should I do if something is blocked?
```

It should not be a random form dump.

---

## 7.2 `/admin/user-settings` Required Sections

Build or polish these sections.

### A. Owner Profile Card

Show available real data:

```txt
Discord display name
Discord username
avatar
user id
admin/owner status
current session state
current guild
auth method
```

Actions:

```txt
Re-check session
Return to dashboard
Sign out
```

Do not show unavailable fake fields.

### B. Session And Security

Show:

```txt
session authenticated yes/no
session expiry if available
guild id
role/access status
last checked timestamp
Rust API state
```

Actions:

```txt
Refresh session
Open access settings
```

If session expired:

- disable mutation actions
- show re-auth action
- clear error copy

### C. Personal UI Preferences

Settings:

```txt
theme: system/dark/OLED if supported
density: compact/comfortable/spacious
motion: full/reduced
default landing page
sidebar default: expanded/collapsed if supported
toast verbosity: minimal/normal/detailed
```

Persistence:

- Rust-backed if endpoint exists
- localStorage only for pure UI preferences if endpoint missing
- clearly label local-only settings as "Stored on this device"

### D. Operator Defaults

Settings:

```txt
default write mode: dry-run/live
default preview mode
require proof before live publish
show advanced debug by default yes/no
```

Server-impacting defaults must be Rust-backed.

If not supported, disable with reason.

### E. Recent Owner Activity

Use real data if available:

```txt
recent saves
recent tests
recent publishes
recent channel sync
recent failed actions
```

If not available, use a clean empty state:

```txt
No recent owner activity yet.
Actions you run from studios will appear here once the Rust API exposes receipts.
```

Do not invent activity.

### F. Danger Zone

Actions:

```txt
Sign out
Clear local UI preferences
Reset local layout preference
```

Danger actions must:

- be visually distinct
- require confirmation if destructive
- use toast feedback
- never run silently

---

## 7.3 `/admin/settings` Required Sections

This should be admin/guild settings, not personal preferences.

Recommended sections:

### A. Access Control

```txt
owner user id
admin role ids
allowed guild id
role requirements
current role check
```

### B. Default Channels

```txt
welcome channel
events channel
tickets channel/category
logs channel
proof/receipts channel
translation defaults if supported
```

Use synced channel selectors.

If channels are stale or empty:

- show "Sync channels"
- disable Save if required channel is missing
- do not show fake channel names

### C. Safety Defaults

```txt
default write mode
require dry-run before live
require proof checklist before publish
disable live actions when Rust offline
```

### D. Integrations

```txt
Discord connection state
Rust API state
webhook/posting identity readiness
```

### E. Advanced

Raw ids, JSON, endpoint state, debug.

Collapsed by default.

---

## 7.4 Settings Page UX Rules

Use a clear two-column desktop layout:

```txt
Left: settings sections / tabs
Right: context card, health, last saved, channel sync state
```

Mobile:

```txt
Single column
Sticky save bar at bottom if dirty
Tabs or accordion sections
```

Required UX:

- one obvious Save action
- Reset/Revert action when dirty
- per-section dirty state
- success/error toast
- inline errors
- disabled state when offline
- channel selectors with search
- advanced debug collapsed
- no random tiny controls with unclear purpose

Use shadcn/ui primitives:

```txt
Card
Button
Badge
Tabs
Accordion
Select
Switch
Input
Field
Tooltip
Alert
Dialog
Sheet
ScrollArea
Separator
```

Use existing shared components where possible:

```txt
GlassPanel
ActionButton
ToastBridge
ApiHealthProvider
MetricTile
ProofChecklist
LiveDiscordCard
Empty
```

---

## 7.5 Phase 3 Smoke Checks

Run and report:

### `/admin/user-settings`

1. Page loads.
2. Owner profile shows real session data.
3. Preferences load.
4. Change density/motion/default landing.
5. Save.
6. Success toast.
7. Refresh.
8. Value persists or local-only label is clear.
9. Reset local prefs works if present.
10. Offline state behaves cleanly.

### `/admin/settings`

1. Page loads.
2. Access settings load.
3. Channel selectors show real synced channels or clear empty state.
4. Change one safe setting.
5. Save.
6. Success toast only after backend confirms.
7. Refresh.
8. Value persists.
9. Trigger invalid setting.
10. Error toast and inline error.
11. Rust offline disables save.
12. Advanced stays collapsed by default.

Required commands after Phase 3:

```bash
npm run lint
npm run typecheck
npm run build
```

Do not continue if these fail.

---

# 8. Phase 4 — Cross-Workbench Refresh And Data Integrity

## Goal

When settings or channel sync changes shared data, all studios must see it.

Affected pages:

```txt
/admin/events/studio
/admin/translation/studio
/admin/onboarding/studio
/admin/tickets/studio
/admin/roles
/admin/commands
/admin/webhooks
/admin/settings
/admin/user-settings
/admin/channels
/admin
```

After saving settings or syncing channels, invalidate/refetch:

- overview if counts/readiness change
- settings query
- channel query
- each studio query that uses channels/settings
- session query if access settings change
- proof/readiness query if present

Do not reload the entire app unless necessary.

Do not produce empty selector flicker while refetching.

---

## 8.1 Shared Channel Selector

If multiple studios independently build channel dropdowns, consolidate.

Create a shared component if useful:

```txt
components/shared/channel-select.tsx
```

or:

```txt
components/settings/channel-select.tsx
```

Requirements:

- uses real channel list query
- searchable
- displays `#channel-name`
- stores channel ID
- shows type badge
- handles missing saved channel ID
- shows sync CTA if list empty/stale
- disables when offline
- supports allowed channel types if passed as props

Example prop shape:

```ts
type ChannelSelectProps = {
  value?: string | null
  onValueChange: (channelId: string) => void
  allowedTypes?: Array<"text" | "voice" | "category" | "forum" | "stage">
  placeholder?: string
  disabled?: boolean
  guildId?: string
  showSyncAction?: boolean
}
```

---

## 8.2 Save/Sync Receipts

Important owner actions should leave a visible receipt:

```txt
settings saved
channel sync completed
test sent
publish queued
route tested
event queued
```

A receipt can be small, but it should be visible after the toast disappears.

Recommended receipt data:

```txt
action
status
timestamp
backend source
request id if available
changed count if available
```

Do not hide all proof inside transient toasts.

---

## 8.3 Phase 4 Smoke Checks

1. Sync channels.
2. Open Events Studio; selector updates.
3. Open Translation Studio; selector updates.
4. Save default channel in Settings.
5. Open Overview; readiness updates if applicable.
6. Refresh browser.
7. Confirm saved data still appears.
8. Turn Rust offline.
9. Confirm stale data remains visible but mutation disabled.
10. Turn Rust online.
11. Confirm recovery without mock/fake data.

Required commands:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# 9. Phase 5 — Visual And UX Polish

Only after functional save/sync/user-area issues are fixed, apply visual polish.

Use approved login page as benchmark:

```txt
premium dark OLED
controlled cyan/blue/purple glow
Space Grotesk
clean button rhythm
glass panels
sharp state feedback
no generic SaaS
```

Do not touch login files.

---

## 9.1 Global Visual Polish

Apply carefully:

- OLED `#03050b` / black base
- calm glass panels
- subtle cyan/purple borders
- no muddy grey backgrounds
- no over-glowing every element
- no heavy constant animation
- visible focus states
- improved form spacing
- readable contrast

Use glow to communicate state:

```txt
active
selected
live
ready
needs proof
failed
focused
```

Do not glow every card.

---

## 9.2 Settings/User Area Visual Target

User/settings pages should feel like:

```txt
Owner cockpit
not generic account settings
not backend debug table
```

Visual structure:

```txt
Hero card:
- signed-in owner
- current guild
- session/Rust status
- primary action

Main settings:
- clean tabs/sections
- generous spacing
- clear save bar

Side rail:
- last saved
- channel sync status
- access state
- safety state
```

Buttons:

- primary: gradient/cyan-blue
- secondary: glass/outline
- danger: red restrained
- disabled: clearly unavailable with reason

Inputs:

- soft glass background
- clear border
- cyan focus ring
- helper text
- field errors

---

## 9.3 Channel Page Visual Target

Channel sync page should feel like:

```txt
Discord inventory + module usage map
```

Not a raw debug page.

Sections:

```txt
Sync status hero
Channel type metrics
Searchable channel list
Module usage map
Sync history / receipt
Advanced debug
```

Animations:

- sync button loading
- receipt appearing
- channel rows updating
- no constant noisy motion

---

## 9.4 Phase 5 Smoke Checks

Visual route smoke:

```txt
/admin
/admin/settings
/admin/user-settings
/admin/channels
/admin/events/studio
/admin/translation/studio
/admin/tickets/studio
/admin/onboarding/studio
```

Confirm:

- page looks like one product
- primary action is obvious
- no layout feels random
- no form wall
- no fake live controls
- no unreadable glow/blur
- mobile works
- focus states visible
- reduced-motion respected

Required commands:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# 10. Phase 6 — Final Global Smoke

Run full route smoke.

Routes:

```txt
/admin
/admin/guide
/admin/modules
/admin/user-settings
/admin/settings
/admin/translation
/admin/translation/studio
/admin/events
/admin/events/studio
/admin/onboarding
/admin/onboarding/studio
/admin/tickets
/admin/tickets/studio
/admin/webhooks
/admin/commands
/admin/roles
/admin/role-panels
/admin/polls
/admin/automod
/admin/doctor
/admin/guilds
/admin/channels
/admin/logs
```

For each route confirm:

- page loads
- purpose is clear
- primary CTA is clear or intentionally absent
- no active no-op buttons
- Rust/offline badge stable
- planning pages labelled clearly
- no fake metrics
- mobile does not break

Run mutation smoke.

Mutations:

```txt
Settings save success/failure
User settings save success/failure
Channel sync success/failure
Events save/test success/failure
Translation route save/test success/failure
Welcome save/test success/failure
Tickets save/test success/failure
Roles save/test success/failure
Commands save/test success/failure
Posting identities save/test success/failure
```

For each mutation confirm:

- loading state
- disabled pending state
- success toast
- error toast
- visible result/receipt
- persisted state if saving
- no fake success

Run command smoke:

```bash
npm run lint
npm run typecheck
npm run build
```

If tests exist, run the relevant tests:

```bash
npm test
```

or the repo-specific test command if present.

Do not mark complete if lint/typecheck/build fail.

---

# 11. Expected Completion Report Format

Return a report in this exact format.

```md
# TJARVIS V3 Settings + Channel Sync + User Area Recovery Report

## 1. Summary

Short summary of what was fixed.

## 2. Login Protection

Confirm these files were not modified:

- `src/app/admin/login/page.tsx`
- `src/app/admin/login/login-session-toast.tsx`
- `src/app/admin/login/login-page.module.css`

## 3. Files Changed

Group by:

### API / Data
### Settings
### User Area
### Channels / Sync
### Shared Components
### Styling
### Other

## 4. Settings Save Result

| Route | Setting tested | Request | Status | Persisted after refresh? | Toast? |
|---|---|---|---|---|---|

## 5. Channel Sync Result

| Route | Request | Status | Channels returned | Selectors updated? | Persisted after refresh? |
|---|---|---|---|---|---|

## 6. Query Invalidation

List exact query keys invalidated after:

- settings save
- user settings save
- channel sync

## 7. Backend Blockers

If any endpoint was missing, list:

| Missing endpoint | Needed by UI | Proposed method/path | Proposed body | Proposed response |
|---|---|---|---|---|

If there are no blockers, write:

```txt
No backend blockers remain for settings save and channel sync.
```

## 8. User Area

Explain:

- sections created
- what persists to Rust
- what is local-only
- what is disabled due to backend limits

## 9. Route Smoke

| Route | Loads | CTA clear | No no-op buttons | Rust badge stable | Mobile OK |
|---|---:|---:|---:|---:|---:|

## 10. Mutation Smoke

| Flow | Success tested | Failure tested | Toasts | Receipt/result | Refresh persistence |
|---|---:|---:|---:|---:|---:|

## 11. Commands

```bash
npm run lint
npm run typecheck
npm run build
```

Paste pass/fail result.

## 12. Review Links

Use HTTPS only.

```txt
Overview:
https://tjarvis-node.tailc69e48.ts.net/admin

Settings:
https://tjarvis-node.tailc69e48.ts.net/admin/settings

User Settings:
https://tjarvis-node.tailc69e48.ts.net/admin/user-settings

Channels:
https://tjarvis-node.tailc69e48.ts.net/admin/channels

Events Studio:
https://tjarvis-node.tailc69e48.ts.net/admin/events/studio

Translation Studio:
https://tjarvis-node.tailc69e48.ts.net/admin/translation/studio
```

## 13. Screenshots To Provide

Provide screenshots of:

- `/admin`
- `/admin/settings`
- `/admin/user-settings`
- `/admin/channels`
- `/admin/events/studio`
- `/admin/translation/studio`
- mobile settings page
- channel sync result
```

---

# 12. Definition Of Done

This task is complete only when:

- settings actually persist after refresh
- user preferences save or are explicitly labelled local-only
- bot/guild settings never fake-save
- channel sync either works or is clearly blocked by a missing backend endpoint
- channel selectors update from real synced data
- all relevant mutations use ToastBridge/ActionButton behaviour
- Rust/offline state remains stable
- no mock/live flicker returns
- no active no-op buttons remain
- `/admin/user-settings` feels like a proper owner area
- `/admin/settings` feels like real guild/admin settings
- `/admin/channels` is real if supported, or honestly blocked if unsupported
- visual polish matches the approved login direction
- HTTPS review links are used
- lint/typecheck/build pass
- login files remain untouched

The goal is not "more glow".

The goal is:

```txt
A real TJARVIS owner command console where settings save, channels sync, every button tells the truth, and the UI feels as premium as the login screen.
```
