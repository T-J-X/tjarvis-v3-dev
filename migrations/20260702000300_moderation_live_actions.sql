alter table moderation_actions
    add column if not exists job_id uuid references jobs(id) on delete set null;

alter table warnings
    add column if not exists moderation_action_id uuid references moderation_actions(id) on delete set null;

create index if not exists idx_moderation_actions_job_id
    on moderation_actions(job_id)
    where job_id is not null;

create unique index if not exists idx_warnings_moderation_action_id
    on warnings(moderation_action_id)
    where moderation_action_id is not null;
