alter table event_series
    drop constraint if exists event_series_cadence_check;

alter table event_series
    add constraint event_series_cadence_check
    check (cadence in ('daily', 'weekly', 'biweekly', 'triweekly'));
