//! Exercise recurring announcements through the worker on a synthetic schema.
#[path = "../../../tests/support/postgres.rs"]
mod postgres;

use anyhow::{ensure, Context, Result};
use chrono::{Datelike, Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use tjarvis_config::AppConfig;
use tjarvis_db as db;
use tjarvis_jobs::run_once;
use uuid::Uuid;

async fn one_date(pool: &PgPool) -> Result<(Uuid, Uuid)> {
    let date = Utc::now().date_naive() + Duration::days(2);
    let (series, job) = db::create_event_series(
        pool,
        db::NewEventSeries {
            guild_id: "fixture-guild",
            channel_id: "fixture-channel",
            name: "Fixture series",
            cadence: "weekly",
            timezone: "UTC",
            send_weekday: date.weekday().number_from_monday() as i32,
            send_time: "12:00",
            start_date: date,
            end_date: Some(date),
            content: json!({"content": "Fixture event"}),
            reminder_offsets_minutes: vec![30],
            actor_user_id: None,
        },
    )
    .await?;
    Ok((series.id, job.id))
}

async fn owner(pool: &PgPool, id: Uuid) -> Result<Uuid> {
    db::get_event_series(pool, id)
        .await?
        .and_then(|s| s.job_id)
        .context("missing materialization job")
}

async fn due(pool: &PgPool, job_id: Uuid) -> Result<()> {
    // Bring this claim ahead of any ready jobs without sleeping or changing the server clock.
    sqlx::query("update jobs set run_at=now()-interval '1 hour' where id=$1")
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn retry_and_reenable_keep_one_chain_and_pause_stops_both_posts() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_series(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_series(pool: &PgPool) -> Result<()> {
    let config = AppConfig::from_source(|_| None)?;
    let (id, initial) = one_date(pool).await?;
    sqlx::query("alter table jobs add constraint reject_dispatch check (job_kind <> 'scheduled.announcement.dispatch')")
        .execute(pool).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let jobs = db::list_jobs(pool, 10).await?;
    ensure!(
        jobs.len() == 1
            && jobs[0].id == initial
            && jobs[0].status == "queued"
            && jobs[0].attempts == 1
            && jobs[0].last_error.is_some()
    );
    let empty: bool = sqlx::query_scalar(
        "select not exists (select from event_series_occurrences)
        and not exists (select from scheduled_announcements)",
    )
    .fetch_one(pool)
    .await?;
    ensure!(
        empty,
        "failed dispatch creation left an occurrence or announcement"
    );
    sqlx::query("alter table jobs drop constraint reject_dispatch")
        .execute(pool)
        .await?;
    due(pool, initial).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let kinds: Vec<String> = sqlx::query_scalar(
        "select o.kind from event_series_occurrences o
        join scheduled_announcements a on a.id=o.scheduled_announcement_id
        join jobs j on j.id=a.job_id where o.series_id=$1 and j.job_kind=$2 order by o.kind",
    )
    .bind(id)
    .bind(db::SCHEDULED_ANNOUNCEMENT_JOB_KIND)
    .fetch_all(pool)
    .await?;
    ensure!(
        kinds == ["main", "reminder"],
        "retry did not link both posts"
    );

    let previous = owner(pool, id).await?;
    db::set_event_series_enabled(pool, id, false, None).await?;
    db::set_event_series_enabled(pool, id, true, None).await?;
    let current = owner(pool, id).await?;
    ensure!(previous != current);
    // Simulate a superseded top-up left queued by an older release.
    sqlx::query("update jobs set status='queued' where id=$1")
        .bind(previous)
        .execute(pool)
        .await?;
    due(pool, previous).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    ensure!(
        owner(pool, id).await? == current,
        "stale job took over the series"
    );
    ensure!(run_once(&config, pool, "fixture").await?);
    let active = owner(pool, id).await?;
    let queued: Vec<Uuid> =
        sqlx::query_scalar("select id from jobs where job_kind=$1 and status='queued'")
            .bind(db::EVENT_SERIES_MATERIALIZE_JOB_KIND)
            .fetch_all(pool)
            .await?;
    ensure!(
        active != current && queued == [active],
        "unexpected top-up chain"
    );

    db::set_event_series_enabled(pool, id, false, None).await?;
    let dispatches: Vec<Uuid> = sqlx::query_scalar(
        "update scheduled_announcements set scheduled_for=now() returning job_id",
    )
    .fetch_all(pool)
    .await?;
    ensure!(dispatches.len() == 2);
    for job_id in dispatches {
        due(pool, job_id).await?;
        ensure!(run_once(&config, pool, "fixture").await?);
    }
    let skipped: i64 = sqlx::query_scalar(
        "select count(*) from scheduled_announcements a
        join jobs j on j.id=a.job_id where a.status='skipped' and j.status='succeeded'",
    )
    .fetch_one(pool)
    .await?;
    ensure!(skipped == 2 && db::list_webhook_deliveries(pool, None, 1).await?.is_empty());
    Ok(())
}

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn pause_after_dispatch_is_rechecked_by_the_webhook_worker() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_pending_delivery(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_pending_delivery(pool: &PgPool) -> Result<()> {
    let config = AppConfig::from_source(|_| None)?;
    let (id, _) = one_date(pool).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let (announcement, dispatch): (Uuid, Uuid) = sqlx::query_as(
        "update scheduled_announcements set scheduled_for=now()
        where id=(select scheduled_announcement_id from event_series_occurrences
        where series_id=$1 and kind='reminder') returning id,job_id",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    due(pool, dispatch).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let deliveries = db::list_webhook_deliveries(pool, None, 2).await?;
    ensure!(deliveries.len() == 1 && deliveries[0].status == "queued");
    let pending = db::get_scheduled_announcement(pool, announcement)
        .await?
        .context("missing scheduled reminder")?;
    ensure!(pending.status == "dry_run_queued");
    db::set_event_series_enabled(pool, id, false, None).await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let receipt = db::get_webhook_delivery(pool, deliveries[0].id)
        .await?
        .context("missing delivery")?;
    ensure!(receipt.status == "dry_run" && receipt.dry_run && receipt.discord_message_id.is_none());
    // The synthetic service is always in Test mode. Require the series gate itself.
    ensure!(receipt.response_metadata["blockers"]
        .to_string()
        .contains("series"));
    let completed = db::get_scheduled_announcement(pool, announcement)
        .await?
        .context("missing completed reminder")?;
    ensure!(
        completed.status == receipt.status && completed.job_id == Some(dispatch),
        "scheduled reminder did not reflect its final delivery"
    );
    ensure!(!run_once(&config, pool, "fixture").await?);
    Ok(())
}

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn stale_dispatch_cannot_complete_another_scheduled_post() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_stale_dispatch(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_stale_dispatch(pool: &PgPool) -> Result<()> {
    let config = AppConfig::from_source(|_| None)?;
    let (announcement, job) = db::create_scheduled_announcement(
        pool,
        db::NewScheduledAnnouncement {
            guild_id: "fixture-guild",
            channel_id: "fixture-channel",
            content: json!({"content":"Current post"}),
            scheduled_for: Utc::now() - Duration::minutes(1),
            dry_run: false,
            actor_user_id: None,
        },
    )
    .await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    // Simulate a stale receipt in the same guild and channel. Only the
    // owning dispatch job differs from the current scheduled post.
    let delivery: Uuid = sqlx::query_scalar(
        "update webhook_deliveries
         set request_metadata = jsonb_set(request_metadata, '{source_job_id}', to_jsonb($1::uuid))
         where request_metadata->>'source_job_id'=$2 returning id",
    )
    .bind(Uuid::new_v4())
    .bind(job.id.to_string())
    .fetch_one(pool)
    .await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    let receipt = db::get_webhook_delivery(pool, delivery)
        .await?
        .context("missing stale receipt")?;
    ensure!(receipt.status == "dry_run" && receipt.discord_message_id.is_none());
    let current = db::get_scheduled_announcement(pool, announcement.id)
        .await?
        .context("missing current post")?;
    ensure!(
        current.job_id == Some(job.id) && current.status == "dry_run_queued",
        "a stale delivery changed the current scheduled post"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn repair_only_unambiguous_legacy_reservations() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_legacy_repair(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_legacy_repair(pool: &PgPool) -> Result<()> {
    let config = AppConfig::from_source(|_| None)?;
    let (id, initial) = one_date(pool).await?;
    let series = db::get_event_series(pool, id)
        .await?
        .context("missing series")?;
    let send_at = series.start_date.and_hms_opt(12, 0, 0).unwrap().and_utc();
    let remind_at = send_at - Duration::minutes(30);
    // Before atomic materialization the worker could stop after reserving
    // (reminder), or after also committing a dispatch but before linking (main).
    let reservations: Vec<Uuid> = sqlx::query_scalar(
        "insert into event_series_occurrences
            (series_id, occurrence_date, send_at, kind, reminder_offset_minutes)
         values ($1,$2,$3,'main',-1), ($1,$2,$4,'reminder',30) returning id",
    )
    .bind(id)
    .bind(series.start_date)
    .bind(send_at)
    .bind(remind_at)
    .fetch_all(pool)
    .await?;
    let (existing, existing_job) = db::create_scheduled_announcement(
        pool,
        db::NewScheduledAnnouncement {
            guild_id: &series.guild_id,
            channel_id: &series.channel_id,
            content: series.content,
            scheduled_for: send_at,
            dry_run: false,
            actor_user_id: None,
        },
    )
    .await?;
    ensure!(run_once(&config, pool, "fixture").await?);
    ensure!(owner(pool, id).await? != initial, "top-up chain stopped");
    let rows: Vec<(Uuid, String, Option<Uuid>)> = sqlx::query_as(
        "select id,kind,scheduled_announcement_id from event_series_occurrences
         where series_id=$1 order by kind",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    ensure!(rows.len() == 2 && rows.iter().all(|row| reservations.contains(&row.0)));
    ensure!(
        rows[0].1 == "main" && rows[0].2.is_none(),
        "an ambiguous post was replaced or silently adopted"
    );
    let reminder = rows[1].2.context("unambiguous reminder was not repaired")?;
    let repaired = db::get_scheduled_announcement(pool, reminder)
        .await?
        .context("missing repaired reminder")?;
    ensure!(rows[1].1 == "reminder" && repaired.scheduled_for == remind_at);
    let announcements = db::list_scheduled_announcements(pool, None, 10).await?;
    ensure!(
        announcements.len() == 2
            && announcements.iter().any(|a| {
                a.id == existing.id && a.job_id == Some(existing_job.id) && a.status == "queued"
            }),
        "the existing scheduled post was changed or duplicated"
    );
    let dispatches: i64 =
        sqlx::query_scalar("select count(*) from jobs where job_kind=$1 and status='queued'")
            .bind(db::SCHEDULED_ANNOUNCEMENT_JOB_KIND)
            .fetch_one(pool)
            .await?;
    ensure!(dispatches == 2, "expected exactly two future dispatches");
    let flagged: i64 = sqlx::query_scalar(
        "select count(*) from audit_log where guild_id=$1 and action='events.series.repair_required'",
    )
    .bind(&series.guild_id)
    .fetch_one(pool)
    .await?;
    ensure!(flagged == 1, "the ambiguous reservation needs owner review");
    Ok(())
}
