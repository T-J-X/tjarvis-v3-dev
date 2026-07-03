create table if not exists reaction_role_assignments (
    id uuid primary key default gen_random_uuid(),
    reaction_role_id uuid references reaction_roles(id) on delete set null,
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    message_id text not null,
    user_id text not null,
    role_id text not null,
    emoji text not null,
    action text not null check (action in ('add', 'remove')),
    status text not null,
    dry_run boolean not null default true,
    job_id uuid references jobs(id) on delete set null,
    request_metadata jsonb not null default '{}'::jsonb,
    response_metadata jsonb not null default '{}'::jsonb,
    error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index if not exists idx_reaction_role_assignments_guild
    on reaction_role_assignments(guild_id, created_at desc);

create index if not exists idx_reaction_role_assignments_reaction_role
    on reaction_role_assignments(reaction_role_id);

create index if not exists idx_reaction_role_assignments_status
    on reaction_role_assignments(status, created_at desc);

create index if not exists idx_reaction_role_assignments_job
    on reaction_role_assignments(job_id);
