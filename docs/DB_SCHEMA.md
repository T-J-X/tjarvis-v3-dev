# Database Schema

Initial migrations create the core platform, jobs, webhook, and translation tables. Later migrations add or deepen feature-specific module behavior without replacing PostgreSQL as the source of truth.

## Discord Guild/Channel Cache

`guilds` is the durable guild cache and ownership root. Discord channel census updates this table with the guild name/icon when the bot can read them.

`channels_cache` stores the channel browser source of truth for the admin owner console:

- `guild_id`
- `channel_id`
- `parent_channel_id`
- `name`
- `kind`
- `position`
- `nsfw`
- `permission_summary_json`
- `bot_can_view`
- `bot_can_send_messages`
- `bot_can_read_message_history`
- `bot_can_manage_webhooks`
- `bot_can_add_reactions`
- `bot_can_embed_links`
- `bot_can_attach_files`
- `bot_can_use_external_emojis`
- `webhook_exists`
- `webhook_healthy`
- `translation_language_code`
- `translation_enabled`
- `translation_mesh_count`
- `single_route_count`
- `last_synced_at`
- `last_error`
- `is_deleted`

Channel sync marks previous rows deleted before upserting the currently visible Discord channels. This makes the admin UI honest: it can show what the bot currently sees without pretending hidden/private channels exist.

`permission_summary_json` records the computed Discord permission bitset and channel type metadata returned by the Discord adapter. Higher-level Doctor/UI code renders the specific fix instructions.

Translation route/group mutations refresh the `translation_*` summary fields. These fields are cache summaries of `translation_routes`, `translation_groups`, and `translation_group_channels`; the route/group tables remain the ownership source of truth for mesh configuration.

## Translation Mesh Runtime Receipts

`translation_deliveries` records source-to-target message translation attempts.

Translation fanout creates paired `webhook_deliveries` receipts with `request_metadata.translation_delivery_id`, `request_metadata.payload.content`, safe `allowed_mentions`, and optional `payload.username`/`payload.avatar_url` source-author webhook overrides. The same metadata also records source author id/display/avatar fields for audit and troubleshooting. Translation delivery enqueue/retry uses this metadata link to requeue the paired `webhook.delivery` job without calling the translation provider again.

`message_links` connects original Discord messages to translated webhook messages after successful live sends.

`translation_reaction_mirrors` records reaction add/remove mirror attempts across those message links. Each row can point to a `jobs` row through `job_id`, stores source/target message ids, the display emoji, the Discord API emoji path, dry-run/live status, response metadata, and terminal errors.
