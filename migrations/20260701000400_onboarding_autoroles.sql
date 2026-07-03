create table if not exists autorole_assignments (
    id uuid primary key default gen_random_uuid(),
    autorole_rule_id uuid references autorole_rules(id) on delete set null,
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    role_id text not null,
    status text not null default 'queued',
    dry_run boolean not null default true,
    job_id uuid references jobs(id) on delete set null,
    error text,
    request_metadata jsonb not null default '{}'::jsonb,
    response_metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_autorole_assignments_guild
    on autorole_assignments(guild_id, created_at desc);

create index if not exists idx_autorole_assignments_rule
    on autorole_assignments(autorole_rule_id);

create index if not exists idx_autorole_assignments_status
    on autorole_assignments(status, created_at desc);

