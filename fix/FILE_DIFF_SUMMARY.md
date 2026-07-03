# File Change Summary (2026-07-03)

- `apps/admin/src/lib/admin-session-guard.ts`
  - Added `normalizeRustApiBase()`.
  - `/admin/session` URL now avoids double `/api` prefix.

- `apps/admin/next.config.ts`
  - Added `normalizeApiBase()` to support both base forms.
  - rewrite destination changed to `${normalizedApiBase}/:path*`.

- `apps/admin/src/components/studio/translation-workbench.tsx`
  - Added `next/link` import + fixed `Open doctor` action to use Link.
  - Removed unused `TranslationProofPayload`.
  - Removed mount effect solely used to enable queries; simplified query config.

- `apps/admin/src/components/settings/user-settings-page.tsx`
  - Added local dirty-tracking via `isPristineForm` ref.
  - Kept initial policy hydration from server query.
  - Removed extra duplicate state (`selectedRoleCount`) in favor of derived `selectedRoleIds.length`.

- `apps/admin/src/components/studio/events-workbench.tsx`
  - Removed unused catch variable.

- `apps/admin/src/components/studio/studio-page.tsx`
  - Removed unused import.
