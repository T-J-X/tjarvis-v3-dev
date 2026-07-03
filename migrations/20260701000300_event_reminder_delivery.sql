alter table event_reminders
    add column if not exists channel_id text,
    add column if not exists content jsonb not null default '{}'::jsonb,
    add column if not exists webhook_delivery_id uuid references webhook_deliveries(id) on delete set null,
    add column if not exists message_id text;

create index if not exists idx_event_reminders_webhook_delivery
    on event_reminders(webhook_delivery_id);
