alter table automod_actions
    add column if not exists moderation_case_id bigint references moderation_cases(id) on delete set null;

alter table automod_actions
    add column if not exists moderation_action_id uuid references moderation_actions(id) on delete set null;

create index if not exists idx_automod_actions_moderation_case_id
    on automod_actions(moderation_case_id)
    where moderation_case_id is not null;

create unique index if not exists idx_automod_actions_moderation_action_id
    on automod_actions(moderation_action_id)
    where moderation_action_id is not null;

alter table automod_escalations
    add column if not exists automod_action_id uuid references automod_actions(id) on delete set null;

alter table automod_escalations
    add column if not exists moderation_case_id bigint references moderation_cases(id) on delete set null;

create unique index if not exists idx_automod_escalations_action_id
    on automod_escalations(automod_action_id)
    where automod_action_id is not null;

create index if not exists idx_automod_escalations_moderation_case_id
    on automod_escalations(moderation_case_id)
    where moderation_case_id is not null;
