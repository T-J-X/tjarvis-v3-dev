create table if not exists translation_reaction_mirrors (
    id uuid primary key default gen_random_uuid(),
    guild_id text references guilds(guild_id) on delete cascade,
    message_link_id uuid references message_links(id) on delete set null,
    source_channel_id text not null,
    source_message_id text not null,
    target_channel_id text not null,
    target_message_id text not null,
    emoji text not null,
    emoji_api text not null,
    action text not null check (action in ('add', 'remove')),
    actor_user_id text,
    status text not null default 'queued',
    dry_run boolean not null default true,
    job_id uuid references jobs(id) on delete set null,
    response_metadata jsonb not null default '{}'::jsonb,
    error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_translation_reaction_mirrors_guild_created
    on translation_reaction_mirrors(guild_id, created_at desc);

create index if not exists idx_translation_reaction_mirrors_status
    on translation_reaction_mirrors(status, created_at desc);

create index if not exists idx_translation_reaction_mirrors_source
    on translation_reaction_mirrors(source_message_id);
