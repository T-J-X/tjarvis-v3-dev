# Discord Setup

This flow is for a fresh V3-only Discord application and test guild.

Do not copy tokens, application IDs, guild IDs, or env files from any retired V1/V2 archive.

## Developer Portal

1. Create a new Discord application for TJARVIS V3.
2. Create/reset the Bot token.
3. Enable the privileged intents needed for this milestone:
   - Message Content Intent
   - Server Members Intent
   - Presence Intent is optional for this milestone. Enabling it is fine, but V3 does not currently request presence events.
4. Copy the new bot token once. Do not paste it into chat, logs, docs, or shell history.

## Safe `.env` Setup

Run from the V3 project root on the Ubuntu host:

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- setup discord-env
```

From the Mac workspace, you can open that same remote setup flow in Terminal so the token is entered locally with hidden input:

```bash
cd /Users/terry/tjarvis-v3-rust
scripts/open-discord-setup-terminal.sh
```

The setup helper:

- refuses to run outside `/home/terry/tjarvis-v3-rust`;
- does not inspect legacy env files;
- reads the bot token with hidden input;
- validates the token through Discord REST;
- derives the application ID when Discord exposes it;
- prompts for dev/test guild ID and owner user ID;
- backs up any existing `.env` without printing it;
- writes `.env` atomically with `0600` permissions;
- defaults `TJARVIS_WRITE_MODE=dry_run`;
- prints the test-server invite URL.

For host-side CLI usability, `.env` uses `DATABASE_URL=postgresql://...@127.0.0.1:5432/tjarvis`. The Compose daemon service overrides `DATABASE_URL` to `postgresql://...@postgres:5432/tjarvis` inside Docker.

## Invite Flow

The invite URL uses these scopes:

```text
bot applications.commands
```

The milestone permission bitset is intentionally not Administrator. It includes:

- View Channels
- Send Messages
- Embed Links
- Attach Files
- Read Message History
- Manage Webhooks
- Add Reactions
- Use External Emojis
- Use Slash Commands

After inviting the bot to the test server, run:

```bash
cargo run -p tjarvisctl -- config validate
cargo run -p tjarvisctl -- db check
cargo run -p tjarvisctl -- translation languages
cargo run -p tjarvisctl -- translation test --from en --to fr --text "sup bro"
cargo run -p tjarvisctl -- discord live-smoke-checklist
cargo run -p tjarvisctl -- discord live-smoke-preflight
cargo run -p tjarvisctl -- discord invite-url
cargo run -p tjarvisctl -- doctor
```

`discord live-smoke-preflight` is safe to run before credentials are configured. It checks PostgreSQL, LibreTranslate, Doctor readiness, Discord config presence, invite readiness, cached channel state, and prints the next required action without printing secrets.

`discord live-smoke-checklist` prints the credentialed live-smoke sequence without touching Discord or printing secrets.

After setup and bot invite, run the channel census:

```bash
cargo run -p tjarvisctl -- discord guilds
cargo run -p tjarvisctl -- discord channels sync --guild "$DISCORD_DEV_GUILD_ID"
cargo run -p tjarvisctl -- discord channels list --guild "$DISCORD_DEV_GUILD_ID"
cargo run -p tjarvisctl -- discord channels doctor --guild "$DISCORD_DEV_GUILD_ID"
```

If `discord guilds` shows a different guild id than the value entered during setup, update `DISCORD_DEV_GUILD_ID` to the guild id returned by Discord REST and rerun the channel sync. Channel ids, category ids, and guild ids are all snowflakes and are easy to confuse during first setup.

## Owner Console Discord Login

The bot token setup flow configures the Discord bot. The owner console login also needs OAuth app settings from the same Discord application.

In Discord Developer Portal:

1. Open the V3 application's OAuth2 page.
2. Add this redirect URI:

```text
<TJARVIS_PUBLIC_BASE_URL>/admin/auth/discord/callback
```

3. Copy the client secret into `.env` as `DISCORD_CLIENT_SECRET`.
4. Set a random session secret:

```bash
TJARVIS_ADMIN_MODE=discord_rbac
DISCORD_CLIENT_SECRET=<client secret from portal>
TJARVIS_ADMIN_SESSION_SECRET=<random 32+ character secret>
TJARVIS_ADMIN_SESSION_TTL_SECONDS=86400
```

Admin login uses Discord OAuth `identify` for the browser user and the V3 bot token to check that user's guild roles. The owner can always enter when `owner_bypass` is enabled and the user id matches `DISCORD_OWNER_USER_ID`; additional roles such as `assistant admin` are selected from `/admin/setup?guild_id=<guild-id>` after channel/role sync.

From Termius on the Ubuntu server, use the guided helper:

```bash
cd /home/terry/tjarvis-v3-rust
scripts/setup-admin-rbac-oauth.sh
```

The helper reads the client/session secrets with hidden input, sets `TJARVIS_ADMIN_MODE=discord_rbac`, refreshes the current test-server role cache, validates config, and restarts the daemon in dry-run mode.

## First Live Discord Proof

After the bot is invited:

1. Start `tjarvisd`.
2. Confirm the gateway connects.
3. Confirm guild slash commands register.
4. Run `/tjarvis status` in the test server.
5. Run `/tjarvis doctor` in the test server.
6. Keep live writes blocked until Doctor is clear and live mode is explicitly enabled.

The Discord REST command count should report five top-level guild commands. The internal Doctor catalog reports 16 command paths because it includes nested subcommands such as `/translation route list`.
