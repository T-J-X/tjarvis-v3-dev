alter table channels_cache
    add column if not exists bot_can_manage_messages boolean not null default false;

alter table automod_actions
    add column if not exists job_id uuid references jobs(id) on delete set null;

create index if not exists idx_automod_actions_job_id
    on automod_actions(job_id)
    where job_id is not null;
