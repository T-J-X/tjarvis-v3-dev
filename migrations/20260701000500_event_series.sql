create table if not exists event_series (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    name text not null,
    cadence text not null default 'weekly'
        check (cadence in ('weekly', 'biweekly', 'triweekly')),
    timezone text not null default 'UTC',
    send_weekday integer not null default 1
        check (send_weekday between 1 and 7),
    send_time text not null default '00:00',
    start_date date not null default current_date,
    end_date date,
    enabled boolean not null default true,
    content jsonb not null,
    reminder_offsets_minutes integer[] not null default '{}'::integer[],
    materialized_until timestamptz,
    job_id uuid references jobs(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_event_series_guild
    on event_series(guild_id, enabled, created_at desc);

create table if not exists event_series_occurrences (
    id uuid primary key default gen_random_uuid(),
    series_id uuid not null references event_series(id) on delete cascade,
    occurrence_date date not null,
    send_at timestamptz not null,
    kind text not null check (kind in ('main', 'reminder')),
    reminder_offset_minutes integer not null default -1,
    scheduled_announcement_id uuid references scheduled_announcements(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (series_id, occurrence_date, kind, reminder_offset_minutes)
);

create index if not exists idx_event_series_occurrences_series
    on event_series_occurrences(series_id, send_at);

create index if not exists idx_event_series_occurrences_announcement
    on event_series_occurrences(scheduled_announcement_id);
