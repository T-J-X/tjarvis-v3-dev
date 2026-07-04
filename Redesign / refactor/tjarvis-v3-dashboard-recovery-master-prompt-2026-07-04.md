# TJARVIS V3 Dashboard Recovery Master Prompt for Antigravity

## Purpose

You are working on **TJARVIS V3**, a Discord automation/admin dashboard. The current login screen is now close to the intended visual quality and should be treated as the **quality reference**, not as something to redesign.

The rest of the authenticated dashboard still feels inconsistent, too dense, not intuitive enough, and in places like a backend debug panel rather than a guided owner workflow. Some pages have useful UI pieces, but the experience is random across pages. Some buttons do nothing, toasts are inconsistent, and live/Rust data state appears to randomly change between connected and disconnected.

Your job is to perform a structured, phase-by-phase dashboard recovery pass with smoke checks after every meaningful step.

---

## Non-Negotiable Context

- Frontend uses **shadcn/ui**.
- Bot/backend is **Rust**.
- The frontend talks to a Rust/Axum API.
- Existing Rust API contracts must not be broken.
- Existing routes must not be removed unless explicitly replaced with redirects.
- Existing test/live safety rules must be preserved.
- Nothing should publish live to Discord without explicit owner action.
- The login page is loved and should not be redesigned.
- The login page can be used as the visual quality benchmark.
- The dashboard needs to feel like a premium Discord owner command console, not a generic SaaS analytics panel.

---

## Absolute Rule: Do Not Break Login

The login screen is currently the best visual reference in the app.

Do not redesign:

- Login card layout
- Login typography direction
- Login background direction
- Login button style
- Login copy, unless fixing a bug only
- Logout toast behaviour, unless expanding the global toast system without changing the current logout success

Use the login screen as the reference for:

- Premium dark OLED background
- Controlled cyan/blue/purple glow
- Space Grotesk-style typography
- Clean button rhythm
- Reduced noise
- Clear product identity

Smoke check before starting major dashboard work:

```bash
# Start the app using the project’s existing dev command.
# Then manually confirm:
# 1. /admin/login loads.
# 2. signed_out=1 toast still appears.
# 3. Discord login button still renders.
# 4. Return to console button still renders.
# 5. No console errors on the login route.
```

---

## Current Problems to Fix

### 1. Pages feel random

The dashboard pages do not feel like one product system. Each page appears to invent its own panel/card structure.

### 2. Events Studio is not intuitive

Events Studio is too dense. It exposes source data, schedules, JSON, recurrence controls, previews, ingest state, and publish controls all at once. The owner cannot immediately tell what to do first.

### 3. Translation Studio needs depth

Translation Mesh has a strong concept, but the UI should visually explain routes, languages, channels, live/test state, and mirrored mesh behaviour. It should feel interactive, not just form/table based.

### 4. Buttons and actions are unreliable

Some buttons appear to do nothing. Every visible button must either:

- Perform the intended action
- Open a modal/sheet/drawer
- Navigate somewhere valid
- Be visibly disabled with a tooltip explaining why
- Be removed until implemented

### 5. Toasts are missing

The only reliable toast appears to be logout. The dashboard needs toast/feedback coverage for save, test, publish, failed API, copied ID, doctor run, route created, event queued, and validation failures.

### 6. Rust/live data state feels unstable

The UI randomly switches between live Rust data and not-live/placeholder state. This needs a real health/data-state model, not random per-card badges.

### 7. Too much backend/debug language

The owner workflow should not constantly say Rust/Axum, executor proof, mutation proof, lifecycle executor, session required, etc. Technical language belongs in Doctor, Advanced, Logs, or Debug areas.

### 8. Too much visible at once

Dense studio pages need progressive disclosure:

- Primary flow first
- Preview beside it
- Proof/status rail
- Advanced/debug collapsed

---

## Target Product Direction

TJARVIS V3 should feel like:

```text
A premium Discord owner workflow console.
Dark OLED command centre.
Rust-backed but not Rust-debug-first.
Guided studios instead of backend forms.
Configure → Preview → Test → Proof → Publish.
```

The UI should make the owner feel:

- “I know what to do next.”
- “I can test safely.”
- “I know what is live.”
- “I know what needs proof.”
- “I can trust this won’t spam Discord accidentally.”

---

# Phase 0 — Baseline Audit and Safety Lock

## Objective

Before changing UI, audit the current project and lock the baseline.

## Tasks

1. Inspect the frontend structure.
2. Identify framework, router, component paths, styling system, and shadcn setup.
3. Identify existing admin routes.
4. Identify current API client utilities.
5. Identify toast provider implementation.
6. Identify live/test mode state handling.
7. Identify all dashboard buttons and their handlers.
8. Identify all pages that show Rust/live data badges.
9. Confirm login page files and mark them as protected.

## Output Required From Antigravity

Create or update a short internal file:

```text
/docs/ui-recovery-audit.md
```

Include:

- Route list
- Component list
- Known broken buttons
- Toast provider status
- API health/data-state source
- Login files to avoid touching
- Proposed shared component files

## Smoke Checks

After audit only, run:

```bash
npm run lint
npm run typecheck
npm run build
```

If this repo uses different scripts, inspect `package.json` and use the closest equivalents.

Manual smoke:

```text
/admin/login loads unchanged.
/admin loads without crash.
Sidebar renders.
At least one studio page renders.
Browser console has no new errors from the audit-only work.
```

Do not proceed to Phase 1 until this passes.

---

# Phase 1 — Design System Foundation

## Objective

Stop every page inventing its own UI. Create a shared dashboard component system using shadcn/ui primitives.

## Build Shared Components

Create or refactor shared components similar to:

```text
components/admin/shell/DashboardShell.tsx
components/admin/shell/DashboardSidebar.tsx
components/admin/shell/DashboardTopbar.tsx
components/admin/shell/PageHeader.tsx
components/admin/cards/GlassPanel.tsx
components/admin/cards/MetricTile.tsx
components/admin/cards/ProofCard.tsx
components/admin/cards/LiveDiscordCard.tsx
components/admin/cards/RustHealthCard.tsx
components/admin/badges/StatusBadge.tsx
components/admin/buttons/ActionButton.tsx
components/admin/studio/StudioStepper.tsx
components/admin/studio/StudioActionRail.tsx
components/admin/studio/DiscordPreviewCard.tsx
components/admin/studio/AdvancedDebugDrawer.tsx
components/admin/feedback/EmptyState.tsx
components/admin/feedback/ToastBridge.tsx
```

Names can differ, but the architecture must be shared.

## Design Tokens

Create shared Tailwind/CSS variables for TJARVIS dashboard colours.

Suggested baseline:

```css
:root {
  --tj-bg: #03050b;
  --tj-panel: rgba(12, 16, 28, 0.78);
  --tj-panel-strong: rgba(18, 24, 40, 0.92);
  --tj-border: rgba(120, 150, 255, 0.16);
  --tj-border-strong: rgba(80, 210, 255, 0.32);
  --tj-cyan: #22d3ee;
  --tj-blue: #3b82f6;
  --tj-purple: #8b5cf6;
  --tj-teal: #14b8a6;
  --tj-amber: #f59e0b;
  --tj-red: #ef4444;
}
```

## Typography Rules

Use:

```css
--font-sans: "Space Grotesk", system-ui, sans-serif;
--font-mono: "Geist Mono", "IBM Plex Mono", ui-monospace, monospace;
```

Rules:

- Use sans for almost everything.
- Use mono only for IDs, route tokens, JSON, technical payloads.
- Do not use mono for normal labels and button copy.

## Shared Status Badge System

Implement one status badge component with variants:

```text
live          teal/cyan
ready         teal
connected     teal
test          blue
needs-proof   amber
warning       amber
failed        red
paused        muted blue/grey
planning      muted amber
session       amber/red
rust-data     teal, but only where genuinely useful
```

Do not hand-style badges per page.

## Smoke Checks

Run:

```bash
npm run lint
npm run typecheck
npm run build
```

Manual checks:

```text
/admin/login unchanged.
/admin renders.
Sidebar renders with no layout collapse.
Existing pages still route correctly.
StatusBadge variants render in Storybook/test page or temporary dev area if available.
No hydration errors.
```

Stop and fix before Phase 2 if anything fails.

---

# Phase 2 — Shell, Sidebar, and Global Navigation Recovery

## Objective

Make the dashboard shell feel modern and consistent while preserving real routes.

## Sidebar Direction

Use a premium dark command-centre sidebar inspired by the latest concept, but grounded in actual TJARVIS routes.

Recommended nav structure:

```text
Overview

WORKFLOW
Launch Guide
Modules
Events Studio
Translation Mesh
Welcome Studio
Tickets Studio

OPERATE
Run Doctor
Proof Queue
Logs
Analytics

ADMIN
Servers
Members
Settings
```

Only show nav items that exist or can route to a real placeholder page with clear “coming soon” state.

## Sidebar Rules

- Active item has cyan/blue glow, not a giant bright slab.
- Search uses shadcn `Command` style.
- Bottom owner/status card is compact.
- Discord/Rust status indicators should be small and stable.
- No giant status blocks competing with navigation.
- Sidebar must not feel like the old outdated panel.

## Topbar Rules

Topbar should show:

- Server/guild name
- Current mode: Test / Live
- Rust/API health state
- Actions dropdown
- Optional notifications/proof count

Do not duplicate the same live/Rust badges across every card.

## Smoke Checks

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

Manual:

```text
Click every sidebar item.
Every nav item either routes correctly or shows an intentional coming-soon/disabled state.
No button does nothing silently.
Active state follows current route.
Search opens and closes.
Search result click navigates.
Owner/status card does not overlap content.
Mobile width collapses sidebar or uses sheet/drawer.
Login remains unchanged.
```

---

# Phase 3 — Global Toast and Action Feedback System

## Objective

Make every user action provide clear feedback.

## Problem

Currently the logout toast works, but most dashboard actions appear silent.

## Required Toast Coverage

Add toasts for:

```text
Save success
Save failed
Validation failed
Route created
Route paused
Route enabled
Test sent
Test failed
Publish/set-live success
Publish blocked by proof
Doctor started
Doctor completed
Doctor failed
Event queued
Event deleted
Translation test delivered
Translation test failed
Copied to clipboard
API offline
Rust API recovered
Session expired
```

## Toast Rules

- Success: concise and confident.
- Error: include next step or reason.
- Warning: explain what is blocking live publish.
- Loading: use promise/loading state where appropriate.
- Do not spam duplicate toasts on polling refresh.

## Required Button Contract

Every button must satisfy one of these:

```text
1. Calls a real handler and shows loading/success/error.
2. Navigates to a real route.
3. Opens a real modal/sheet/drawer.
4. Is disabled with tooltip explaining why.
5. Is removed until implemented.
```

No silent buttons.

## Smoke Checks

Manual per page:

```text
Click every visible button.
Confirm either action, navigation, modal, disabled tooltip, or toast.
Trigger at least one success toast.
Trigger at least one validation error toast.
Trigger one API failure state if possible by mocking/failing request.
Logout toast still works exactly as before.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 4 — Stable Rust/Data Health Model

## Objective

Fix random live Rust data state changes.

## Problem

The UI randomly flips from live Rust data to not-live and back. This makes the app feel unreliable.

## Required Architecture

Create one central health/data-state model.

Possible shape:

```ts
type ApiHealthState = {
  status: "healthy" | "degraded" | "offline" | "unknown";
  source: "rust-api" | "cache" | "mock" | "unknown";
  lastCheckedAt: string | null;
  lastSuccessfulAt: string | null;
  message?: string;
};
```

Rules:

- Health state should come from one hook/provider.
- Polling must not cause flicker.
- Use stale-while-revalidate behaviour where possible.
- If data is cached, label it as cached quietly.
- Do not randomly show `Rust data` on every card.
- Use one global health pill and local data labels only where meaningful.

## UI States

Healthy:

```text
Rust API healthy
Live Discord connected
```

Degraded:

```text
Rust API degraded. Showing last known data.
```

Offline:

```text
Rust API offline. Actions are disabled until connection recovers.
```

Unknown/loading:

```text
Checking Rust API…
```

## Smoke Checks

Manual:

```text
Refresh /admin 5 times.
Health state does not flicker randomly.
Disconnect or mock failed API request.
UI shows degraded/offline state.
Buttons that require Rust API disable with tooltip.
Reconnect/mock recovery.
UI returns to healthy and shows one recovery toast.
No repeated toast spam during polling.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 5 — Overview Page Redesign

## Objective

Make `/admin` useful as a real owner cockpit.

## Current Problem

The overview should not be a cluttered module dump. It should answer:

```text
Is TJARVIS healthy?
What needs my attention?
What should I do next?
What changed recently?
```

## Layout

Create an overview page with:

### 1. System Hero

```text
TJARVIS is ready.
All systems are online and workflows are healthy.
```

If degraded:

```text
TJARVIS needs attention.
Some workflows are blocked or waiting for proof.
```

### 2. Real Metrics

Use actual data only. Suggested metrics:

```text
Modules live
Needs proof
Webhook routes
Events queued
Translations today
Doctor warnings
```

Do not invent fake metrics such as server counts or uptime unless the API really provides them.

### 3. Primary Actions

Show 2–3 top actions:

```text
Events Studio
Translation Mesh
Run Doctor
```

### 4. Needs Proof Rail

Show items that block live publishing.

### 5. Recent Receipts

Show recent Rust/Discord action receipts:

```text
Test message sent
Route paused
Event queued
Doctor warning cleared
Webhook delivery failed
```

## Smoke Checks

Manual:

```text
/admin loads quickly.
Hero reflects real health state.
Metrics do not use fake static values unless clearly labelled mock/dev.
Primary action buttons work.
Needs proof items navigate to relevant module/studio.
Recent receipts render empty state if no data exists.
No random Rust/live badge flicker.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 6 — Events Studio Full UX Rebuild

## Objective

Events Studio must become intuitive, guided, and safe.

This is a priority page. Current Events Studio is too messy and exposes too much at once.

## Required Owner Flow

Rebuild Events Studio around this stepper:

```text
Source → Schedule → Preview → Test / Publish
```

Every event action should move through this mental model.

## Page Layout

Use:

```text
Top: Page title, mode, proof status, actions
Middle: Stepper
Main left: Current step configuration
Main right: Discord preview + proof checklist
Bottom: Recent events/receipts table
Advanced: collapsed debug/raw JSON drawer
```

## Step 1 — Source

Owner chooses event source:

```text
Manual event
JSON feed
ICS feed
Discord scheduled event sync
```

Only show fields relevant to selected source.

Do not show raw JSON in the main flow.

Advanced drawer may show:

```text
Raw JSON
Feed payload
Ingest logs
Webhook IDs
Rust debug output
```

## Step 2 — Schedule

Fields:

```text
Title
Description
Start date
Start time
End date/time
Timezone
Recurrence
Reminder timing
Posting channel
Mention role
Webhook/posting identity
```

Use sensible defaults.

Show a human summary:

```text
Posts every Friday at 20:00 UTC to #events, with a 10-minute reminder.
```

## Step 3 — Preview

Show realistic Discord preview:

```text
Event title
Description
Date/time
Role mention
Channel
Reminder copy
Embed preview if relevant
```

Preview should update as the form changes.

## Step 4 — Test / Publish

Actions:

```text
Send test
Run Doctor
Queue event
Set live
```

Rules:

- `Set live` disabled until required proof passes.
- Test mode posts only to selected test channel or safe configured destination.
- Show Rust receipt after every test/publish.
- Show clear error if Discord webhook/channel is missing.

## Buttons

Every visible button must work or be disabled with tooltip.

## Acceptance Criteria

Events Studio is done when:

```text
Owner can create a manual event without reading debug text.
Owner can connect/select a feed source without seeing raw JSON by default.
Owner can schedule recurrence from a simple form.
Owner can preview exact Discord output.
Owner can send test and see toast + receipt.
Owner cannot set live until proof requirements pass.
Owner can open Advanced to inspect raw payloads if needed.
```

## Smoke Checks

Manual happy path:

```text
Open Events Studio.
Select Manual event.
Enter title, description, date, time, channel.
Preview updates.
Click Send test.
Loading state appears.
Success or failure toast appears.
Receipt appears.
If proof passed, Set live enables.
Click Set live only in safe dev/test guild if appropriate.
Confirm publish path is explicit and not automatic.
```

Manual validation path:

```text
Clear required title.
Try Send test.
Button blocks or validation toast appears.
No API request is sent with invalid payload.
```

Manual feed path:

```text
Select JSON feed.
Enter sample/feed source.
Preview/ingest action works or shows clear disabled state.
Raw JSON remains hidden until Advanced is opened.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 7 — Translation Mesh Visual Builder

## Objective

Make Translation Mesh feel powerful and understandable.

## Current Problem

The concept is strong, but the UI is still too form/table driven. The owner should understand channel-language routing visually.

## Required Visual Model

Add a visual mesh map using lightweight SVG/CSS/React components.

Example:

```text
#english EN  ⇄  #french FR
#english EN  ⇄  #german DE
#french FR   ⇄  #german DE
```

Each node should represent a channel/language pair.

Each route line should represent actual saved route data.

## Route States

```text
Cyan  = live
Blue  = test mode
Amber = needs proof
Red   = failed
Grey  = paused
```

## Interactions

- Click node to edit channel/language.
- Click route line to edit route.
- Add channel/language node.
- Create one-way route.
- Create mirrored mesh.
- Send test message.
- Animate message pulse along route during test.
- Show receipt after test.
- Set live only after proof passes.

## Mesh Builder Flow

```text
1. Choose source channel
2. Choose source language
3. Choose target channel
4. Choose target language
5. Choose one-way or mirrored
6. Send test message
7. Review proof
8. Set live
```

## Do Not

- Do not make the mesh decorative only.
- Do not show fake language nodes unless sample/demo mode is explicitly active.
- Do not set routes live automatically.
- Do not hide current route table; keep it below the visual builder.

## Smoke Checks

Manual:

```text
Open Translation Mesh.
Existing routes appear as nodes/lines.
Click a node.
Edit panel opens.
Click a route line.
Route details open.
Create a test route.
Send test message.
Line animates.
Toast appears.
Receipt appears.
Set live remains blocked until proof passes.
Pause route updates visual state.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 8 — Studio Pattern Standardisation

## Objective

Every studio page must use the same mental model.

Required pattern:

```text
Configure → Preview → Test → Proof → Publish
```

Apply this to:

```text
Welcome Studio
Tickets Studio
Events Studio
Translation Mesh
Reaction Roles
Role Self-Serve
Future Automod
```

## Shared Studio Page Structure

Each studio page should have:

```text
Page header
Mode toggle
Proof state
Stepper or tabbed flow
Main configuration area
Preview area
Test action
Publish/set-live action
Recent receipts
Advanced/debug drawer
```

## Welcome Studio Specifics

Group fields into:

```text
Message
Channel
Role assignment
Test user
Preview
Proof
```

Discord preview should look realistic.

Autonrole table should be clearer.

## Tickets Studio Specifics

Separate:

```text
Intake builder
Routing rules
Lifecycle preview
Discord preview
Proof/receipt
```

Add lifecycle visual:

```text
Opened → Assigned → In Progress → Closed → Transcript Saved
```

Hide raw field JSON in Advanced.

## Modules Page Specifics

Make modules page a real launcher, not a giant list.

Use groups:

```text
Get Ready
Member Setup
Community Tools
Operations
Planned
```

Each module card shows:

```text
Status
One-line purpose
Primary action
Proof state
Last updated/receipt if available
```

## Launch Guide Specifics

Launch Guide is one of the stronger pages. Keep the fast path but polish:

```text
Connect Discord
Sync server
Run Doctor
Choose modules
Preview output
Publish safely
```

Make `Run Doctor` highly visible.

## Settings Specifics

Settings is clean but sparse. Add:

```text
Owner profile card
Density preview
Motion preview
Default landing preview
Session/security section
```

No giant empty areas.

## Smoke Checks

For each studio page:

```text
Open page.
Identify Configure area.
Identify Preview area.
Identify Test action.
Identify Proof state.
Identify Publish/Set-live action or clear reason it is unavailable.
Click all buttons.
No silent buttons.
Advanced/debug content is collapsed by default.
Toasts work.
```

Automated after each page:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 9 — Button and Route Exhaustive Audit

## Objective

No dead buttons. No fake affordances. No confusing controls.

## Task

Create a table internally and audit every interactive element:

```text
Page
Button/control text
Expected action
Current handler
Result
Toast?
Loading state?
Disabled state?
Needs fix?
```

Fix all failures.

## Required Behaviour

For every action:

- Loading state during async work
- Toast on success/failure
- Error surfaced inline where useful
- Disabled state when blocked
- Tooltip for disabled state
- Keyboard accessible

## Smoke Checks

Manual:

```text
Click every button on:
/admin
/admin/guide
/admin/modules
/admin/events
/admin/events/studio
/admin/translation-studio
/admin/tickets
/admin/tickets/studio
/admin/onboarding-studio
/admin/user-settings
```

Every button must produce visible feedback.

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 10 — Responsive and Accessibility Pass

## Objective

Make the UI usable on desktop, laptop, tablet, and mobile.

## Required Responsive Behaviour

Desktop:

- Sidebar fixed/visible.
- Main content uses clear max width.
- Right rail appears only where useful.

Tablet:

- Sidebar collapses or becomes a sheet.
- Studio panels stack cleanly.
- No horizontal overflow.

Mobile:

- Sidebar in drawer/sheet.
- Stepper becomes vertical or horizontally scrollable.
- Right rail moves below content.
- Cards become single column.
- Buttons full width where needed.

## Accessibility

- Keyboard navigation works.
- Focus rings visible.
- Buttons have accessible labels.
- Icon-only buttons have aria-label.
- Dialogs/sheets trap focus.
- Colour is not the only status indicator.
- Text contrast is acceptable.

## Smoke Checks

Manual viewport checks:

```text
1440px desktop
1280px laptop
1024px tablet
768px tablet
430px mobile
390px mobile
```

Check:

```text
No horizontal overflow.
Sidebar usable.
Stepper usable.
Modals/sheets usable.
Buttons tappable.
Preview cards readable.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 11 — Animation and Depth Pass

## Objective

Add depth and premium interaction without hurting performance.

## Good Animations

Use restrained animation for:

```text
Sidebar active glow
Button hover glow
Stepper completion pulse
Translation route message pulse
Test message sending
Receipt card appearing
Proof checklist completion
Live/Test toggle transition
Panel entrance on route change
```

## Bad Animations

Avoid:

```text
Heavy blur loops
Large animated backgrounds
Constant card shimmer
Everything glowing all the time
Canvas-heavy effects where SVG/CSS is enough
4K OLED performance regressions
```

## Translation Animation

When sending a test translation:

```text
Source node pulses.
Route line animates toward target.
Target node pulses.
Receipt appears.
Toast confirms delivery or failure.
```

## Events Animation

When sending a test event:

```text
Preview card highlights.
Test/Publish panel shows loading.
Receipt appears.
Proof checklist updates.
```

## Reduced Motion

Respect:

```css
@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.001ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.001ms !important;
  }
}
```

## Smoke Checks

Manual:

```text
Hover sidebar and buttons.
Trigger translation test animation.
Trigger event test animation.
Set system/browser reduced motion if possible.
Confirm animations reduce/disable.
Confirm no 4K flicker or heavy jank.
```

Automated:

```bash
npm run lint
npm run typecheck
npm run build
```

---

# Phase 12 — Final Integration and Regression Pass

## Objective

Ensure the recovery pass is stable and production-safe.

## Required Final Smoke Script

Run:

```bash
npm run lint
npm run typecheck
npm run build
```

If tests exist:

```bash
npm test
```

If no tests exist, create minimal smoke tests where practical for:

```text
Dashboard shell renders
Sidebar nav renders
StatusBadge renders variants
StudioStepper renders steps
Toast provider exists
Health provider handles healthy/offline states
```

## Manual Final Smoke

Perform this checklist:

```text
1. Login page loads unchanged.
2. Logout toast still appears.
3. Admin overview loads.
4. Sidebar nav works.
5. Topbar health state is stable.
6. Events Studio stepper works.
7. Events test action gives feedback.
8. Translation Mesh visual renders real routes or empty state.
9. Translation test action gives feedback.
10. Welcome Studio follows Configure → Preview → Test → Proof → Publish.
11. Tickets Studio follows Configure → Preview → Test → Proof → Publish.
12. Settings saves or clearly explains unavailable save.
13. Run Doctor button works or shows disabled tooltip.
14. Proof items route to relevant pages.
15. No dead buttons.
16. No random Rust/live flicker.
17. Mobile layout is usable.
18. Browser console has no errors.
```

---

# Final Acceptance Criteria

This entire recovery is complete only when:

```text
Login remains unchanged and still looks premium.
Dashboard visual quality approaches login quality.
Pages feel like one product system.
Events Studio is step-based and intuitive.
Translation Mesh has a real visual route map.
Studio pages follow Configure → Preview → Test → Proof → Publish.
Raw JSON/debug content is hidden by default.
Every visible button works, navigates, opens something, or is disabled with explanation.
Toasts exist for all major actions.
Rust/API health state is centralised and does not flicker randomly.
No fake SaaS metrics are shown as real data.
No live Discord action happens without explicit owner action.
shadcn/ui primitives are used consistently.
Responsive layout works.
Accessibility basics are preserved.
Build/lint/typecheck pass.
```

---

 Working Instruction

Work in small commits/patches by phase.

Do not attempt to rebuild the entire dashboard in one uncontrolled pass.

After every phase:

1. Run automated smoke checks.
2. Manually check the routes touched.
3. Fix breakages before continuing.
4. Do not move to the next phase with silent buttons or broken routes.

The main product principle is:

```text
TJARVIS should guide the owner safely from idea to Discord proof to live publish.
```

Everything else is secondary.
