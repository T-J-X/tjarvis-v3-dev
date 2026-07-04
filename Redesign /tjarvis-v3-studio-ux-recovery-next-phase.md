# TJARVIS V3 — Studio UX Recovery Checkpoint and Next Phase

## Current Recovery Checkpoint

This is strong. Treat this as the first genuinely safe recovery checkpoint.

## What This Proves

- The dashboard now has a stable behaviour layer.
- Rust/mock flicker has been addressed at the root.
- Sonner is now actually used.
- Buttons are no longer allowed to silently pretend.
- Placeholder modules are explicitly labelled.
- Login is still protected.
- Build, typecheck, and lint are clean.

That directly closes the critical gaps from the Phase 0 audit:

- unused Sonner
- mock `initialData` flicker
- duplicate Proof Queue / Logs behaviour
- fake Doctor action
- hardcoded/mock state bleeding into real UI state

---

## My Read

Accept this as the behavioural foundation.

Do **not** call the dashboard fixed yet.

This is the layer that stops the app feeling broken. The next layer is what makes it feel obvious, deep, and premium.

Right now, Phase 2/3 sounds like it mostly solved:

```txt
Stability
Feedback
Health state
No-op buttons
Basic shell consistency
```

The next work needs to solve:

```txt
Ease of use
Page purpose
Events Studio flow
Translation Mesh depth
Studio consistency
Real previews
Action hierarchy
Owner-friendly workflows
```

---

## One Thing To Check Before Merging

The smoke list is good, but the implementation agent should also smoke the routes that were in the audit but not clearly listed in the report:

```txt
/admin/user-settings
/admin/webhooks
/admin/guilds
/admin/role-panels
/admin/polls
/admin/automod
/admin/channels
```

Even if some are planning pages, they should load cleanly, show a clear state, and avoid fake live controls.

Also make sure **Welcome / Onboarding Studio** received mutation smoke, not just file changes.

---

# TJARVIS V3 — Next Phase: Actual Studio UX Recovery

## Current Status

The behavioural recovery pass is accepted as the new baseline.

Already completed:

- Rust/mock flicker fixed
- `ApiHealthProvider` added
- Sonner `ToastBridge` added
- `ActionButton` added
- no-op buttons banned
- planning modules clearly labelled
- Overview metrics cleaned up
- login page remains protected

Do not regress any of this.

The next goal is not more infrastructure. The next goal is to make the dashboard genuinely intuitive and premium.

The dashboard should now move from:

```txt
stable but still dense
```

to:

```txt
obvious, guided, deep, owner-friendly
```

---

# Non-Negotiables

Do **not** touch the approved login page.

Do **not** reintroduce:

- mock data as live state
- silent no-op buttons
- fake metrics
- duplicate Proof Queue / Logs behaviour
- global Rust status flicker
- active controls on planning pages
- visual-only widgets that do not bind to real Rust data

All new actions must use:

- `ActionButton` where appropriate
- `ToastBridge`
- loading state
- disabled pending state
- success toast
- error toast
- visible receipt/result when useful

---

# Phase A — Route Coverage Final Check

Before UX work, smoke every route from the audit.

## Required Routes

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

## Route Smoke Requirements

For each route, confirm:

- page loads
- page purpose is clear
- primary CTA is obvious or explicitly absent
- no active no-op buttons
- Rust/offline badge is stable
- planning pages are clearly marked as planning
- mobile layout does not break

Output a short table before continuing.

---

# Phase B — Events Studio UX Rebuild

## Goal

Events Studio must stop feeling like a backend control dump.

Rebuild it around this workflow:

```txt
Source → Schedule → Preview → Test / Publish
```

Use the existing Rust-backed events workbench logic.

Do **not** replace it with fake or static UI.

## Required Layout

### Top

- Events Studio title
- current mode: dry-run/live
- Rust/offline state
- primary action based on current step

### Main

- Stepper or tabs
- One active step at a time
- Right-side preview/proof rail on desktop
- Collapsed rail or sheet on mobile

### Bottom

- recent events / receipts / results
- advanced debug collapsed by default

---

## Step 1 — Source

The owner chooses the event source:

- Manual event
- JSON feed
- ICS feed
- Discord scheduled event sync, if supported by the existing backend
- Existing source edit, if editing

Only show fields for the selected source.

Do not show raw JSON by default.

Raw payloads, feed previews, ingest logs, and technical IDs go inside:

```txt
Advanced
```

---

## Step 2 — Schedule

Fields should be grouped clearly.

### Event Basics

- title
- description
- image/embed options if already supported

### Time

- start date
- start time
- end date/time if supported
- timezone

### Recurrence

- none
- daily/weekly/monthly/custom if supported
- series toggle if the existing backend supports series

### Discord Delivery

- target channel
- mention role
- reminder timing
- posting identity/webhook if supported

Do not show every advanced field at once.

---

## Step 3 — Preview

Create a realistic Discord preview card.

It should show:

- event title
- time
- channel
- mention role
- message body
- embed preview if supported
- reminder preview
- recurrence summary

The preview should update as the owner edits fields.

Do not make this decorative only. It must reflect the form state.

---

## Step 4 — Test / Publish

Actions:

- Send test
- Run validation/doctor if supported
- Queue event
- Set live / publish only when allowed

Rules:

- No live publish without explicit owner click.
- Offline Rust state disables mutating actions.
- Invalid form shows field errors and error toast.
- Successful test shows success toast and visible receipt.
- Failed test shows error toast with useful HTTP/status detail.

---

## Events Studio Smoke

Run these after implementation:

1. Open `/admin/events/studio`.
2. Confirm the stepper appears.
3. Create a manual event draft.
4. Confirm Discord preview updates.
5. Send test.
6. Confirm success toast.
7. Confirm visible receipt/result.
8. Enter invalid required fields.
9. Confirm error toast and field errors.
10. Toggle recurrence/reminder if supported.
11. Confirm raw JSON/debug is hidden until Advanced is opened.
12. Simulate Rust offline.
13. Confirm mutating buttons disable and no fake success appears.
14. Confirm mobile layout remains usable.

---

# Phase C — Translation Mesh UX Rebuild

## Goal

Translation Studio must become a real visual mesh builder.

It should not be a table with a decorative graphic. The mesh must represent actual route data.

Use the existing Rust-backed translation workbench logic.

## Required Layout

### Top

- Translation Mesh title
- provider/model status
- dry-run/live mode
- primary CTA: Send test message / Create route

### Main

- left: route builder
- center/right: visual mesh map
- bottom: route table and receipts
- advanced/debug collapsed

---

## Visual Mesh Requirements

Nodes represent real:

- channels
- languages
- route groups

Lines represent actual saved routes.

## Route States

```txt
Live        = cyan/teal
Dry-run     = blue
Paused      = grey
Needs proof = amber
Failed      = red
```

## Interactions

- click node to inspect channel/language
- click route line to inspect route
- selected route highlights
- test message animates along route
- failed route shows clear failure state
- paused route is visually muted

The animation should explain message flow, not just look cool.

Respect `prefers-reduced-motion`.

---

## Route Builder Flow

Make route creation feel obvious:

1. Pick source channel
2. Pick source language
3. Pick target channel
4. Pick target language
5. Choose direction: one-way or mirrored
6. Send test
7. Set live

For mirrored mesh routes:

- generate the implied reciprocal routes
- show them before saving
- do not publish live without explicit owner confirmation

---

## Translation Smoke

Run these after implementation:

1. Open `/admin/translation/studio`.
2. Confirm mesh map uses real route query data.
3. Create a route.
4. Confirm route appears visually.
5. Send test message.
6. Confirm route animation.
7. Confirm success toast.
8. Confirm visible receipt/result.
9. Pause route.
10. Confirm visual state changes.
11. Re-enable route.
12. Confirm visual state changes.
13. Delete route.
14. Confirm route disappears.
15. Trigger failed/invalid mutation.
16. Confirm error toast and no fake success.
17. Simulate Rust offline.
18. Confirm mutating controls disable.

---

# Phase D — Studio Consistency Pass

Apply the same product structure to all active studios:

```txt
Configure → Preview → Test → Proof → Publish
```

## Studios

- Welcome / Onboarding
- Tickets
- Roles
- Commands
- Posting Identities
- Events
- Translation

## Requirements Per Studio

Each studio must have:

- clear page purpose
- one obvious primary action
- preview area where useful
- test action where supported
- proof/receipt output
- advanced/debug collapsed by default
- no active no-op buttons
- proper empty state
- proper offline state

Do not make every studio visually identical, but they must feel like one product.

---

# Phase E — Overview and Navigation Polish

Now that behaviour is stable, make the overview feel like a command center.

Overview should answer:

```txt
Is TJARVIS healthy?
What needs attention?
What should I do next?
What changed recently?
```

Use real data only.

## Allowed Metrics

- modules live
- needs proof
- events queued
- translations today if real
- doctor warnings if real
- webhook routes if real
- recent receipts if real

## Do Not Invent

- fake uptime
- fake server counts
- fake analytics
- fake usage graphs

## Sidebar

- keep sections clean
- active state subtle but premium
- planning routes clearly marked
- Proof Queue and Logs remain distinct
- bottom owner/Rust/Discord state compact

---

# Phase F — Final Verification

Run:

```bash
npm run lint
npm run typecheck
npm run build
```

Then provide a completion report.

## Files Changed

Group by:

- Events
- Translation
- Shared components
- Studio shell
- Overview/navigation
- styles/tokens

## Behaviour Preserved

Confirm:

- login untouched
- mock fallback not reintroduced
- `ApiHealthProvider` still canonical
- `ToastBridge` still used
- `ActionButton` still used
- no no-op buttons

## Route Smoke

List every admin route smoked.

## Mutation Smoke

List success and failure mutation tested for:

- Events
- Translation
- Welcome
- Tickets
- Roles
- Commands
- Posting Identities

## Screenshots

Provide screenshots of:

- Overview
- Events Studio stepper
- Events Discord preview
- Translation Mesh map
- Translation route selected state
- Mobile nav/studio layout

---

# Bottom Line

This is the point where the app can start becoming **properly good**.

The foundation now sounds sane. Next target is:

```txt
Events becomes guided.
Translation becomes visual.
Every studio gets a clear flow.
Every page tells the owner what to do next.
```

That is the difference between:

```txt
stable admin panel
```

and:

```txt
TJARVIS command console
```
