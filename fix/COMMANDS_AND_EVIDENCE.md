# Commands and Evidence

Run from `apps/admin`:

```bash
npm run -s lint
npm run -s build
```

Observed status: both exit 0 after fixes.

## Key paths to re-check in review

- `apps/admin/src/lib/admin-session-guard.ts`
- `apps/admin/next.config.ts`
- `apps/admin/src/components/studio/translation-workbench.tsx`
- `apps/admin/src/components/settings/user-settings-page.tsx`

## Live-ops checklist before enabling full use

1. Confirm Rust callback URI is registered and matches deployed `TJARVIS_PUBLIC_BASE_URL` domain.
2. Confirm `tjarvis-admin-next.service` restarts cleanly after any env updates.
3. Confirm `tjarvisd` sees `discord_rbac` mode when expected.
4. Confirm browser no longer gets forced back to `/admin/login` on route transitions.
