# Discord And RBAC Setup

## Discord Developer Portal

Required redirect URL for the current Tailscale-hosted admin:

```text
http://100.72.197.69:8787/admin/auth/discord/callback
```

If using local server browser from the host only, the loopback equivalent is:

```text
http://127.0.0.1:8787/admin/auth/discord/callback
```

Use the URL users actually visit. Discord OAuth redirect matching is exact.

## Required Intents

The Discord Developer Portal should have these enabled for this bot:

- Presence Intent: enabled in portal, not currently central to the gateway plan.
- Server Members Intent: required for join/leave and member role checks.
- Message Content Intent: required for Translation Mesh and message-driven features.

## Admin Login Flow

Admin mode:

```text
TJARVIS_ADMIN_MODE=discord_rbac
```

Auth routes:

```text
/admin/auth/discord/start
/admin/auth/discord/callback
/admin/auth/logout
/api/admin/session
```

Access is granted when:

- the Discord user matches `DISCORD_OWNER_USER_ID`, or
- their role IDs in guild `1521789484956516402` match the Frontend RBAC roles selected in `/admin/setup`.

## Frontend RBAC

1. Sync the guild cache.
2. Open `/admin/setup?guild_id=1521789484956516402`.
3. Confirm cached Discord roles appear.
4. Select roles allowed to use the frontend/admin panel.
5. Save Frontend RBAC.
6. Sign out and back in to prove the policy.

Useful command:

```bash
cargo run -p tjarvisctl -- discord channels sync --guild 1521789484956516402
```

## Safe Secret Rules

Never paste these into chat:

- Discord bot token
- Discord client secret
- admin session secret
- database URL
- webhook tokens
- sealed webhook token key

Use the setup scripts or direct SSH prompt only.

## Mobile Access Through Tailscale

On the phone, do not use `127.0.0.1` unless the server is on the phone itself.

Use:

```text
http://100.72.197.69:8787/admin?guild_id=1521789484956516402
```

