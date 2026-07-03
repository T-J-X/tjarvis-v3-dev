create extension if not exists pgcrypto;

create table guilds (
    guild_id text primary key,
    name text,
    icon_hash text,
    is_allowed boolean not null default false,
    first_seen_at timestamptz not null default now(),
    last_seen_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table channels_cache (
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    parent_channel_id text,
    name text,
    kind text not null,
    position integer,
    is_deleted boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, channel_id)
);

create table roles_cache (
    guild_id text not null references guilds(guild_id) on delete cascade,
    role_id text not null,
    name text,
    position integer,
    permissions text,
    is_deleted boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, role_id)
);

create table members_cache (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    display_name text,
    roles jsonb not null default '[]'::jsonb,
    joined_at timestamptz,
    is_deleted boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table modules (
    guild_id text not null references guilds(guild_id) on delete cascade,
    module_key text not null,
    enabled boolean not null default false,
    write_mode text not null default 'dry_run' check (write_mode in ('dry_run', 'live')),
    last_action_at timestamptz,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, module_key)
);

create table module_settings (
    guild_id text not null references guilds(guild_id) on delete cascade,
    module_key text not null,
    settings jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, module_key)
);

create table permissions_rules (
    id bigserial primary key,
    guild_id text not null references guilds(guild_id) on delete cascade,
    module_key text not null,
    scope_type text not null,
    scope_id text,
    rule_kind text not null,
    effect text not null check (effect in ('allow', 'deny')),
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table settings (
    guild_id text not null references guilds(guild_id) on delete cascade,
    setting_key text not null,
    value jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, setting_key)
);

create table audit_log (
    id bigserial primary key,
    guild_id text references guilds(guild_id) on delete set null,
    actor_user_id text,
    module_key text,
    action text not null,
    target_type text,
    target_id text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table config_snapshots (
    id uuid primary key default gen_random_uuid(),
    guild_id text references guilds(guild_id) on delete cascade,
    snapshot jsonb not null,
    created_by text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table jobs (
    id uuid primary key default gen_random_uuid(),
    job_kind text not null,
    payload jsonb not null default '{}'::jsonb,
    status text not null default 'queued' check (status in ('queued', 'running', 'succeeded', 'failed', 'dead', 'cancelled')),
    priority integer not null default 0,
    run_at timestamptz not null default now(),
    attempts integer not null default 0,
    max_attempts integer not null default 5,
    locked_by text,
    locked_at timestamptz,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table job_attempts (
    id bigserial primary key,
    job_id uuid not null references jobs(id) on delete cascade,
    attempt_no integer not null,
    status text not null,
    error text,
    started_at timestamptz not null default now(),
    finished_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table webhooks (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    name text not null,
    discord_webhook_id text,
    token_ciphertext text,
    owned_by_tjarvis boolean not null default true,
    recreate_allowed boolean not null default true,
    status text not null default 'unknown',
    last_checked_at timestamptz,
    last_error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table webhook_deliveries (
    id uuid primary key default gen_random_uuid(),
    webhook_id uuid references webhooks(id) on delete set null,
    guild_id text references guilds(guild_id) on delete set null,
    channel_id text,
    module_key text not null,
    idempotency_key text,
    status text not null,
    dry_run boolean not null default true,
    discord_message_id text,
    request_metadata jsonb not null default '{}'::jsonb,
    response_metadata jsonb not null default '{}'::jsonb,
    error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table webhook_health_checks (
    id uuid primary key default gen_random_uuid(),
    webhook_id uuid not null references webhooks(id) on delete cascade,
    status text not null,
    latency_ms integer,
    error text,
    checked_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table translation_routes (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    source_channel_id text not null,
    target_channel_id text not null,
    source_language text not null,
    target_language text not null,
    enabled boolean not null default false,
    webhook_id uuid references webhooks(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table translation_groups (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table translation_group_channels (
    group_id uuid not null references translation_groups(id) on delete cascade,
    channel_id text not null,
    language text not null,
    webhook_id uuid references webhooks(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (group_id, channel_id)
);

create table translation_deliveries (
    id uuid primary key default gen_random_uuid(),
    route_id uuid references translation_routes(id) on delete set null,
    group_id uuid references translation_groups(id) on delete set null,
    guild_id text references guilds(guild_id) on delete set null,
    source_channel_id text not null,
    source_message_id text not null,
    target_channel_id text not null,
    translated_message_id text,
    source_language text,
    target_language text,
    status text not null,
    dry_run boolean not null default true,
    error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table message_links (
    id uuid primary key default gen_random_uuid(),
    guild_id text references guilds(guild_id) on delete cascade,
    module_key text not null default 'translation',
    original_channel_id text not null,
    original_message_id text not null,
    linked_channel_id text not null,
    linked_message_id text not null,
    relation text not null default 'translation',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (original_message_id, linked_message_id)
);

create table translation_provider_health (
    id uuid primary key default gen_random_uuid(),
    provider text not null default 'libretranslate',
    status text not null,
    latency_ms integer,
    supported_languages jsonb not null default '[]'::jsonb,
    error text,
    checked_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_sources (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    source_kind text not null,
    name text not null,
    config jsonb not null default '{}'::jsonb,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_source_runs (
    id uuid primary key default gen_random_uuid(),
    event_source_id uuid not null references event_sources(id) on delete cascade,
    status text not null,
    started_at timestamptz not null default now(),
    finished_at timestamptz,
    error text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table events (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    event_source_id uuid references event_sources(id) on delete set null,
    external_id text,
    title text not null,
    description text,
    starts_at timestamptz not null,
    ends_at timestamptz,
    location text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_instances (
    id uuid primary key default gen_random_uuid(),
    event_id uuid not null references events(id) on delete cascade,
    starts_at timestamptz not null,
    ends_at timestamptz,
    status text not null default 'scheduled',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_rsvps (
    id uuid primary key default gen_random_uuid(),
    event_instance_id uuid not null references event_instances(id) on delete cascade,
    user_id text not null,
    response text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (event_instance_id, user_id)
);

create table event_posts (
    id uuid primary key default gen_random_uuid(),
    event_instance_id uuid references event_instances(id) on delete set null,
    channel_id text not null,
    message_id text,
    webhook_delivery_id uuid references webhook_deliveries(id) on delete set null,
    status text not null,
    dry_run boolean not null default true,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_reminders (
    id uuid primary key default gen_random_uuid(),
    event_instance_id uuid not null references event_instances(id) on delete cascade,
    job_id uuid references jobs(id) on delete set null,
    remind_at timestamptz not null,
    status text not null default 'queued',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table event_summaries (
    id uuid primary key default gen_random_uuid(),
    event_instance_id uuid not null references event_instances(id) on delete cascade,
    summary text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table scheduled_announcements (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    content jsonb not null,
    scheduled_for timestamptz not null,
    status text not null default 'queued',
    job_id uuid references jobs(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table automod_rules (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    rule_kind text not null,
    mode text not null default 'shadow' check (mode in ('shadow', 'live')),
    enabled boolean not null default false,
    config jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table automod_rule_channels (
    automod_rule_id uuid not null references automod_rules(id) on delete cascade,
    channel_id text not null,
    effect text not null default 'include',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (automod_rule_id, channel_id)
);

create table automod_detections (
    id uuid primary key default gen_random_uuid(),
    automod_rule_id uuid references automod_rules(id) on delete set null,
    guild_id text references guilds(guild_id) on delete set null,
    channel_id text,
    user_id text,
    message_id text,
    detection jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table automod_actions (
    id uuid primary key default gen_random_uuid(),
    automod_detection_id uuid references automod_detections(id) on delete cascade,
    action_kind text not null,
    status text not null default 'planned',
    dry_run boolean not null default true,
    result jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table automod_escalations (
    id uuid primary key default gen_random_uuid(),
    guild_id text references guilds(guild_id) on delete cascade,
    user_id text not null,
    level integer not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table moderation_cases (
    id bigserial primary key,
    guild_id text not null references guilds(guild_id) on delete cascade,
    target_user_id text not null,
    moderator_user_id text,
    case_kind text not null,
    status text not null default 'open',
    reason text,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table moderation_case_notes (
    id bigserial primary key,
    moderation_case_id bigint not null references moderation_cases(id) on delete cascade,
    author_user_id text,
    note text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table moderation_actions (
    id uuid primary key default gen_random_uuid(),
    moderation_case_id bigint references moderation_cases(id) on delete set null,
    guild_id text references guilds(guild_id) on delete cascade,
    action_kind text not null,
    status text not null,
    dry_run boolean not null default true,
    result jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table warnings (
    id uuid primary key default gen_random_uuid(),
    moderation_case_id bigint references moderation_cases(id) on delete set null,
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table timeouts (
    id uuid primary key default gen_random_uuid(),
    moderation_case_id bigint references moderation_cases(id) on delete set null,
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    until_at timestamptz not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table bans_cache (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    reason text,
    banned_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table welcome_rules (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    enabled boolean not null default false,
    template jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table goodbye_rules (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    enabled boolean not null default false,
    template jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table verification_flows (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    enabled boolean not null default false,
    config jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table autorole_rules (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    role_id text not null,
    enabled boolean not null default false,
    config jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table role_panels (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text,
    message_id text,
    title text not null,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table role_panel_options (
    id uuid primary key default gen_random_uuid(),
    role_panel_id uuid not null references role_panels(id) on delete cascade,
    role_id text not null,
    label text not null,
    description text,
    emoji text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table reaction_roles (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text not null,
    message_id text not null,
    role_id text not null,
    emoji text not null,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table custom_commands (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    enabled boolean not null default false,
    current_version integer not null default 1,
    config jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (guild_id, name)
);

create table custom_command_versions (
    id uuid primary key default gen_random_uuid(),
    custom_command_id uuid not null references custom_commands(id) on delete cascade,
    version integer not null,
    template jsonb not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (custom_command_id, version)
);

create table custom_command_cooldowns (
    id uuid primary key default gen_random_uuid(),
    custom_command_id uuid not null references custom_commands(id) on delete cascade,
    scope_key text not null,
    expires_at timestamptz not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table custom_command_usage (
    id uuid primary key default gen_random_uuid(),
    custom_command_id uuid references custom_commands(id) on delete set null,
    guild_id text references guilds(guild_id) on delete set null,
    user_id text,
    channel_id text,
    result text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table aliases (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    alias text not null,
    target text not null,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (guild_id, alias)
);

create table variables (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    variable_key text not null,
    value jsonb not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (guild_id, variable_key)
);

create table embed_templates (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    template jsonb not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (guild_id, name)
);

create table ticket_categories (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    config jsonb not null default '{}'::jsonb,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table tickets (
    id uuid primary key default gen_random_uuid(),
    ticket_category_id uuid references ticket_categories(id) on delete set null,
    guild_id text not null references guilds(guild_id) on delete cascade,
    opener_user_id text not null,
    channel_id text,
    status text not null default 'open',
    subject text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table ticket_messages (
    id uuid primary key default gen_random_uuid(),
    ticket_id uuid not null references tickets(id) on delete cascade,
    author_user_id text,
    message_id text,
    content_summary text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table forms (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table form_fields (
    id uuid primary key default gen_random_uuid(),
    form_id uuid not null references forms(id) on delete cascade,
    field_key text not null,
    label text not null,
    field_kind text not null,
    required boolean not null default false,
    position integer not null default 0,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table form_submissions (
    id uuid primary key default gen_random_uuid(),
    form_id uuid not null references forms(id) on delete cascade,
    submitter_user_id text,
    answers jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table polls (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text,
    message_id text,
    question text not null,
    multiple_choice boolean not null default false,
    closes_at timestamptz,
    status text not null default 'open',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table poll_options (
    id uuid primary key default gen_random_uuid(),
    poll_id uuid not null references polls(id) on delete cascade,
    label text not null,
    position integer not null default 0,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table poll_votes (
    poll_id uuid not null references polls(id) on delete cascade,
    poll_option_id uuid not null references poll_options(id) on delete cascade,
    user_id text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (poll_option_id, user_id)
);

create table giveaways (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    channel_id text,
    message_id text,
    prize text not null,
    winner_count integer not null default 1,
    closes_at timestamptz not null,
    status text not null default 'open',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table giveaway_entries (
    giveaway_id uuid not null references giveaways(id) on delete cascade,
    user_id text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (giveaway_id, user_id)
);

create table giveaway_winners (
    id uuid primary key default gen_random_uuid(),
    giveaway_id uuid not null references giveaways(id) on delete cascade,
    user_id text not null,
    selected_at timestamptz not null default now(),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table xp_settings (
    guild_id text primary key references guilds(guild_id) on delete cascade,
    settings jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table xp_events (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    channel_id text,
    amount integer not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table member_xp (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    xp bigint not null default 0,
    level integer not null default 0,
    last_gain_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table level_roles (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    level integer not null,
    role_id text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    unique (guild_id, level, role_id)
);

create table leaderboard_snapshots (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    snapshot jsonb not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table birthdays (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    month integer not null check (month between 1 and 12),
    day integer not null check (day between 1 and 31),
    timezone text not null default 'UTC',
    privacy text not null default 'month_day_only',
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table birthday_announcements (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    channel_id text not null,
    announced_for date not null,
    webhook_delivery_id uuid references webhook_deliveries(id) on delete set null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table reputation_events (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    giver_user_id text,
    target_user_id text not null,
    amount integer not null,
    reason text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table member_reputation (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    reputation integer not null default 0,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table economy_accounts (
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    balance bigint not null default 0,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    primary key (guild_id, user_id)
);

create table economy_transactions (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    user_id text not null,
    amount bigint not null,
    reason text not null,
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table economy_shop_items (
    id uuid primary key default gen_random_uuid(),
    guild_id text not null references guilds(guild_id) on delete cascade,
    name text not null,
    price bigint not null check (price >= 0),
    config jsonb not null default '{}'::jsonb,
    enabled boolean not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create index idx_channels_cache_guild on channels_cache(guild_id);
create index idx_roles_cache_guild on roles_cache(guild_id);
create index idx_members_cache_guild on members_cache(guild_id);
create index idx_modules_module_key on modules(module_key);
create index idx_permissions_rules_guild_module on permissions_rules(guild_id, module_key);
create index idx_audit_log_guild_created on audit_log(guild_id, created_at desc);
create index idx_jobs_claim on jobs(status, run_at, priority desc);
create index idx_webhooks_guild_channel on webhooks(guild_id, channel_id);
create index idx_webhook_deliveries_status on webhook_deliveries(status, created_at desc);
create index idx_translation_routes_guild_source on translation_routes(guild_id, source_channel_id);
create index idx_translation_deliveries_source on translation_deliveries(source_message_id);
create index idx_message_links_original on message_links(original_message_id);
create index idx_events_guild_starts on events(guild_id, starts_at);
create index idx_event_reminders_status on event_reminders(status, remind_at);
create index idx_automod_detections_guild on automod_detections(guild_id, created_at desc);
create index idx_moderation_cases_guild_target on moderation_cases(guild_id, target_user_id);
create index idx_custom_command_usage_guild on custom_command_usage(guild_id, created_at desc);
create index idx_tickets_guild_status on tickets(guild_id, status);
create index idx_polls_guild_status on polls(guild_id, status);
create index idx_giveaways_guild_status on giveaways(guild_id, status);
create index idx_xp_events_guild_user on xp_events(guild_id, user_id, created_at desc);
create index idx_member_xp_leaderboard on member_xp(guild_id, xp desc);
create index idx_birthdays_guild_day on birthdays(guild_id, month, day);
create index idx_reputation_events_guild_target on reputation_events(guild_id, target_user_id);
create index idx_economy_transactions_guild_user on economy_transactions(guild_id, user_id, created_at desc);

