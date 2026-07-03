alter table polls
    add column if not exists close_job_id uuid references jobs(id) on delete set null;

alter table giveaways
    add column if not exists lifecycle_job_id uuid references jobs(id) on delete set null;

create index if not exists idx_polls_close_job
    on polls(close_job_id)
    where close_job_id is not null;

create index if not exists idx_giveaways_lifecycle_job
    on giveaways(lifecycle_job_id)
    where lifecycle_job_id is not null;
