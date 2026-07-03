# Next Chat Prompt

Use this prompt in a new chat:

```text
You are continuing TJARVIS V3, a Rust/PostgreSQL Discord admin platform by TJX. The active repo is /home/terry/tjarvis-v3-rust on terry@100.72.197.69, with local mirror /Users/terry/tjarvis-v3-rust. Read docs/master-handover-2026-07-02/README.md first, then follow the rest of that handover pack.

Rules:
- Product is TJARVIS V3.
- Author/creator is TJX.
- Do not revive or depend on V1/V2 runtime paths, containers, volumes, env files, or secrets.
- Do not introduce old product labels into code, docs, UI, logs, or screenshots.
- Do not print secrets.
- Use the current worktree and live host as authoritative.
- The owner approved a parallel Next.js/Vercel admin frontend track on 2026-07-02 because the Rust SSR UI still felt too generic. Do not delete the Rust SSR admin yet; keep Rust/Axum and the bot worker as backend authority while continuing the Next frontend in apps/admin.

Current host:
- SSH: terry@100.72.197.69
- Remote repo: /home/terry/tjarvis-v3-rust
- Live URL: http://100.72.197.69:8787
- Test guild: 1521789484956516402
- Admin mode: discord_rbac
- Current global write mode reported by host env: dry_run after the latest safety disarm

Continue the active goal:
Build TJARVIS into a beautiful, snappy, modern Discord owner console with Translation Mesh, events/calendar, onboarding/arrivals/departures, RBAC via Discord roles, guides, toasts, login/logout UX, and complete module workflows.

Newest completed slice:
- A new Vercel-ready Next.js admin frontend exists in `/Users/terry/tjarvis-v3-rust/apps/admin`. It uses Next.js App Router 16.2.10, React 19.2, Tailwind CSS v4, shadcn/ui Radix/Nova, TanStack Query, TanStack Table, Zustand, Framer Motion, Recharts, and TypeScript 7 native preview through `@typescript/native-preview` / `tsgo`.
- The new `/admin` screen implements the TJARVIS owner-console direction: route-aware AdminShell, Module Dock search, publish-gate stack, safe-to-post signals, launch path, flagship Translation Mesh panel, mobile topbar/bottom nav/drawer, and `Created by TJX © 2026` footer.
- Frontend gates passed in `apps/admin`: `npm run lint`, `npm run typecheck`, `npm run typecheck:native`, and `npm run build`. Browser QA passed desktop 1280x720 and mobile 390x844 with no console errors and no horizontal overflow.
- `docs/NEXT_ADMIN_FRONTEND.md` documents the frontend/backend boundary, local commands, TypeScript 7 setup, and remaining work to wire real Rust API/auth/live events before Vercel promotion.
- Mobile/admin UI shell, moderation member-action executors, and Automod moderation materialization were improved on 2026-07-02.
- Polls/Giveaways lifecycle is DB/API/UI/worker-backed and host-verified in global dry-run: poll results/close, giveaway close/draw/reroll/disqualify, winner/audit rows, due-time jobs, and webhook delivery receipts.
- Reaction-role add/remove is DB/API/UI/gateway/worker-backed and host-verified in global dry-run/blocked mode: durable bindings, enable/disable, assignment receipts, `roles.reaction.assign`, gateway reaction add/remove queueing, Manage Roles and bot-role hierarchy preflight, plus Browser QA for `/admin/reaction-roles` through a loopback-only temporary daemon. Real Discord role mutation is not yet live-proven.
- Role panel publishing is API/UI/worker-backed and host-verified in global dry-run: `/admin/role-panels` renders configured panels with Publish/Enable controls, `POST /api/roles/panels/{id}/publish` queues roles-module webhook deliveries, worker terminal dry-run receipts do not fake `message_id`, and Browser QA proved the publish interaction through a loopback-only temporary daemon. Real Discord panel publish/edit output is not yet live-proven.
- Translation reaction mirroring now handles translated-message sibling fanout: reacting on a French translated webhook-alias message resolves the original root and queues mirrors to the German sibling as well as the original, and vice versa. Host synthetic smoke verified both sibling targets reached terminal `dry_run`.
- Footer/legal pages are in place and branding scans are clean.

Recommended next task:
Continue the Next admin frontend track by wiring real Axum overview/API data into `apps/admin`, deciding whether Discord OAuth/session is owned by Next or Rust, adding SSE/WebSocket live activity from Rust, and deploying a Vercel preview when env/project ownership is confirmed. In parallel, keep the backend dry-run-safe and prove the next real Discord vertical only when intentionally re-arming live writes.
```
