alter table channels_cache
    add column if not exists nsfw boolean not null default false,
    add column if not exists permission_summary_json jsonb not null default '{}'::jsonb,
    add column if not exists bot_can_view boolean not null default false,
    add column if not exists bot_can_send_messages boolean not null default false,
    add column if not exists bot_can_read_message_history boolean not null default false,
    add column if not exists bot_can_manage_webhooks boolean not null default false,
    add column if not exists bot_can_add_reactions boolean not null default false,
    add column if not exists bot_can_embed_links boolean not null default false,
    add column if not exists bot_can_attach_files boolean not null default false,
    add column if not exists bot_can_use_external_emojis boolean not null default false,
    add column if not exists webhook_exists boolean not null default false,
    add column if not exists webhook_healthy boolean not null default false,
    add column if not exists translation_language_code text,
    add column if not exists translation_enabled boolean not null default false,
    add column if not exists translation_mesh_count integer not null default 0,
    add column if not exists single_route_count integer not null default 0,
    add column if not exists last_synced_at timestamptz,
    add column if not exists last_error text;

create index if not exists channels_cache_guild_parent_position_idx
    on channels_cache (guild_id, parent_channel_id, position);

create index if not exists channels_cache_guild_translation_idx
    on channels_cache (guild_id, translation_enabled, translation_language_code);
