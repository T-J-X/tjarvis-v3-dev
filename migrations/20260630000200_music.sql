create table music_queues (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    voice_channel_id text not null,
    text_channel_id text not null,
    status text not null default 'idle',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table music_tracks (
    id uuid primary key default gen_random_uuid(),
    queue_id uuid not null references music_queues(id) on delete cascade,
    requester_user_id text not null,
    source_url text not null,
    title text,
    duration_seconds integer,
    position integer not null default 0,
    status text not null default 'queued',
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index idx_music_queues_guild on music_queues(guild_id);
create index idx_music_tracks_queue_status on music_tracks(queue_id, status, position);
