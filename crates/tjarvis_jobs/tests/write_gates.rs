//! Exercise receipt processing without starting the daemon or a Discord client.
#[path = "../../../tests/support/postgres.rs"]
mod postgres;

use anyhow::{ensure, Context, Result};
use serde_json::json;
use sqlx::PgPool;
use tjarvis_config::AppConfig;
use tjarvis_core::WriteMode;
use tjarvis_db as db;
use tjarvis_jobs::run_once;
use uuid::Uuid;

const GUILD: &str = "fixture-guild";
const CHANNEL: &str = "fixture-channel";

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn queued_writes_obey_current_guild_and_daemon_gates() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_worker(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_worker(pool: &PgPool) -> Result<()> {
    let mut config = AppConfig::from_source(|_| None)?;
    let case =
        db::create_moderation_case(pool, GUILD, "member", None, "warn", None, json!({})).await?;
    // A warning exercises both the allowed and blocked paths entirely in PostgreSQL.
    for (global, requested, expected) in [
        (WriteMode::Live, None, "blocked"),
        (WriteMode::Live, Some("malformed"), "blocked"),
        (WriteMode::Live, Some("dry_run"), "blocked"),
        (WriteMode::DryRun, Some("live"), "blocked"),
        (WriteMode::Live, Some("live"), "warned"),
    ] {
        config.write_mode = global;
        let action = db::record_moderation_action(
            pool,
            db::ModerationActionDraft {
                moderation_case_id: Some(case.id),
                guild_id: GUILD,
                actor_user_id: None,
                action_kind: "warn",
                status: "queued",
                dry_run: false,
                result: json!({}),
            },
        )
        .await?;
        // Change the preference after enqueue so a cached decision would fail the test.
        if let Some(mode) = requested {
            db::set_guild_setting(
                pool,
                GUILD,
                "runtime.write_mode",
                json!({"write_mode": mode}),
                None,
            )
            .await?;
        }
        ensure!(run_once(&config, pool, "fixture").await?);
        let updated = db::get_moderation_action_execution(pool, action.id)
            .await?
            .context("missing action")?;
        ensure!(
            updated.status == expected,
            "unexpected warning outcome for {global:?}, {requested:?}"
        );
    }
    let warnings: i64 = sqlx::query_scalar("select count(*) from warnings")
        .fetch_one(pool)
        .await?;
    ensure!(warnings == 1);

    for (dry_run, retry_status) in [
        (true, None),
        (false, None),
        (false, Some("retrying")),
        (false, Some("failed")),
    ] {
        let (assignment, job) = db::queue_autorole_assignment(
            pool,
            db::NewAutoroleAssignment {
                autorole_rule_id: None,
                guild_id: GUILD,
                user_id: "member",
                role_id: "role",
                dry_run,
                request_metadata: json!({}),
                actor_user_id: None,
            },
        )
        .await?;
        if let Some(status) = retry_status {
            // Simulate a transient first attempt, including legacy "failed" receipts.
            // The next claim must evaluate the current module gate instead of skipping.
            let claimed = db::claim_next_job(pool, "fixture")
                .await?
                .context("missing first claim")?;
            ensure!(claimed.id == job.id && claimed.attempts == 1);
            db::update_autorole_assignment_status(
                pool,
                assignment.id,
                status,
                false,
                json!({"job_id": job.id}),
                Some("synthetic 503"),
            )
            .await?;
            db::mark_job_failed(pool, &claimed, "synthetic 503").await?;
            sqlx::query("update jobs set run_at = now() where id = $1")
                .bind(job.id)
                .execute(pool)
                .await?;
        }
        if !dry_run {
            db::set_module_enabled(pool, GUILD, "onboarding", false, None).await?;
        }
        ensure!(run_once(&config, pool, "fixture").await?);
        let updated = db::get_autorole_assignment(pool, assignment.id)
            .await?
            .context("missing assignment")?;
        let blockers = &updated.response_metadata["blockers"];
        if dry_run {
            ensure!(updated.status == "dry_run" && blockers == &json!([]));
        } else {
            ensure!(updated.status == "blocked" && blockers.to_string().contains("onboarding"));
            db::set_module_enabled(pool, GUILD, "onboarding", true, None).await?;
        }
    }

    // Synthetic presence flags isolate write gates from Doctor's missing-config checks.
    // No webhook in this fixture has stored token material, even on a regression.
    config = AppConfig::from_source(|key| match key {
        "DISCORD_TOKEN" | "TJARVIS_WEBHOOK_TOKEN_KEY" => Some("fixture".into()),
        _ => None,
    })?;
    let webhook = db::create_webhook(
        pool,
        db::NewWebhookRecord {
            guild_id: GUILD,
            channel_id: CHANNEL,
            name: "Synthetic webhook",
            avatar_url: None,
            discord_webhook_id: Some("fixture-webhook"),
            token_ciphertext: None,
            status: "active",
            actor_user_id: None,
        },
    )
    .await?;
    db::record_webhook_health_check(pool, webhook.id, "dry_run", None, Some("skipped")).await?;
    let current = db::get_webhook_private(pool, webhook.id).await?.unwrap();
    ensure!(
        current.status == "active"
            && current.last_checked_at.is_none()
            && current.last_error.is_none()
    );
    let id = queue_delivery(pool, webhook.id, CHANNEL).await?;
    check_delivery(pool, &config, id, "dry_run", "TJARVIS_WRITE_MODE").await?;
    config.write_mode = WriteMode::Live;
    db::enqueue_webhook_delivery_job(pool, id, None).await?;
    check_delivery(pool, &config, id, "dry_run", "").await?;

    for module in ["translation", "webhooks"] {
        let id = queue_delivery(pool, webhook.id, CHANNEL).await?;
        db::set_module_enabled(pool, GUILD, module, false, None).await?;
        check_delivery(pool, &config, id, "dry_run", module).await?;
        db::set_module_enabled(pool, GUILD, module, true, None).await?;
    }
    let scheduled =
        queue_module_delivery(pool, webhook.id, CHANNEL, "scheduled_announcements").await?;
    db::set_module_enabled(pool, GUILD, "events", false, None).await?;
    check_delivery(pool, &config, scheduled, "dry_run", "events").await?;
    check_panel_changes(pool, &config, webhook.id).await?;

    let wrong = queue_delivery(pool, webhook.id, "other-channel").await?;
    check_delivery(pool, &config, wrong, "blocked", "active webhook").await?;
    let disabled = queue_delivery(pool, webhook.id, CHANNEL).await?;
    db::update_webhook_identity(pool, webhook.id, &webhook.name, None, "disabled", None).await?;
    db::record_webhook_health_check(pool, webhook.id, "active", Some(1), None).await?;
    let current = db::get_webhook_private(pool, webhook.id).await?.unwrap();
    ensure!(current.status == "disabled" && current.last_checked_at.is_none());
    let checks: i64 =
        sqlx::query_scalar("select count(*) from webhook_health_checks where webhook_id = $1")
            .bind(webhook.id)
            .fetch_one(pool)
            .await?;
    ensure!(
        checks == 2,
        "skipped and stale checks should remain in the audit history"
    );
    check_delivery(pool, &config, disabled, "blocked", "active webhook").await?;

    let denied = queue_delivery(pool, webhook.id, CHANNEL).await?;
    sqlx::query("update guilds set is_allowed = false where guild_id = $1")
        .bind(GUILD)
        .execute(pool)
        .await?;
    check_delivery(pool, &config, denied, "dry_run", "guild").await?;

    let pending: i64 = sqlx::query_scalar("select count(*) from jobs where status <> 'succeeded'")
        .fetch_one(pool)
        .await?;
    ensure!(
        pending == 0,
        "disabled or blocked jobs should not be retried"
    );
    Ok(())
}

async fn check_panel_changes(pool: &PgPool, config: &AppConfig, webhook_id: Uuid) -> Result<()> {
    let panel = db::create_role_panel(pool, GUILD, Some(CHANNEL), "Fixture", None).await?;
    db::set_role_panel_enabled(pool, panel.id, true, None).await?;
    let queue = || async {
        let id = queue_module_delivery(pool, webhook_id, CHANNEL, "roles").await?;
        sqlx::query(
            "update webhook_deliveries set request_metadata = request_metadata || $2 where id = $1",
        )
        .bind(id)
        .bind(json!({"role_panel_id":panel.id,"operation":"send"}))
        .execute(pool)
        .await?;
        Ok::<_, anyhow::Error>(id)
    };
    // An enabled panel reaches the fixture's deliberately absent token.
    check_delivery(pool, config, queue().await?, "blocked", "token is missing").await?;
    let paused = queue().await?;
    db::set_role_panel_enabled(pool, panel.id, false, None).await?;
    check_delivery(pool, config, paused, "dry_run", "role panel").await?;
    db::set_role_panel_enabled(pool, panel.id, true, None).await?;
    let pending = queue().await?;
    let moved = queue().await?;
    // Model a send already in flight when an operator pauses the panel.
    let late: Uuid = sqlx::query_scalar(
        "insert into webhook_deliveries (guild_id, channel_id, module_key, status, dry_run,
              discord_message_id, request_metadata)
         values ($1,$2,'roles','sent',false,'fixture-message',$3) returning id",
    )
    .bind(GUILD)
    .bind(CHANNEL)
    .bind(json!({"role_panel_id":panel.id}))
    .fetch_one(pool)
    .await?;
    db::set_role_panel_enabled(pool, panel.id, false, None).await?;
    let attach = || {
        db::materialize_role_panel_webhook_delivery(
            pool,
            late,
            "sent",
            false,
            Some("fixture-message"),
        )
    };
    ensure!(attach().await? == 1);
    let updated = db::get_role_panel(pool, panel.id)
        .await?
        .context("missing panel")?;
    ensure!(!updated.enabled && updated.message_id.as_deref() == Some("fixture-message"));
    // Once a message exists, a second queued send cannot create another one.
    db::set_role_panel_enabled(pool, panel.id, true, None).await?;
    check_delivery(pool, config, pending, "dry_run", "role panel").await?;
    let updated = db::update_role_panel(
        pool,
        panel.id,
        Some("new-channel"),
        &panel.title,
        true,
        None,
    )
    .await?
    .context("missing moved panel")?;
    ensure!(updated.message_id.is_none() && attach().await? == 0);
    check_delivery(pool, config, moved, "dry_run", "role panel").await?;
    Ok(())
}

async fn queue_delivery(pool: &PgPool, webhook_id: Uuid, channel_id: &str) -> Result<Uuid> {
    queue_module_delivery(pool, webhook_id, channel_id, "translation").await
}

async fn queue_module_delivery(
    pool: &PgPool,
    webhook_id: Uuid,
    channel_id: &str,
    module_key: &str,
) -> Result<Uuid> {
    let payload = tjarvis_webhooks::WebhookPayload::dry_run_test("fixture");
    let id = db::record_webhook_delivery_event(
        pool,
        db::WebhookDeliveryDraft {
            webhook_id: Some(webhook_id),
            guild_id: GUILD,
            channel_id,
            module_key,
            idempotency_key: None,
            status: "queued",
            dry_run: false,
            discord_message_id: None,
            request_metadata: json!({"payload": payload}),
            response_metadata: json!({}),
            error: None,
        },
    )
    .await?;
    let queued = db::enqueue_webhook_delivery_job(pool, id, None)
        .await?
        .context("missing job")?;
    let duplicate = db::enqueue_webhook_delivery_job(pool, id, None)
        .await?
        .context("missing job")?;
    ensure!(
        queued.id == duplicate.id,
        "duplicate enqueue created a new job"
    );
    Ok(id)
}

async fn check_delivery(
    pool: &PgPool,
    config: &AppConfig,
    id: Uuid,
    status: &str,
    reason: &str,
) -> Result<()> {
    ensure!(run_once(config, pool, "fixture").await?);
    let receipt = db::get_webhook_delivery(pool, id)
        .await?
        .context("missing delivery")?;
    ensure!(receipt.status == status && receipt.dry_run == (status == "dry_run"));
    ensure!(receipt.discord_message_id.is_none());
    if reason.is_empty() {
        ensure!(receipt.response_metadata["blockers"] == json!([]));
    } else if let Some(error) = receipt.error {
        ensure!(error.contains(reason));
    } else {
        ensure!(receipt.response_metadata["blockers"]
            .to_string()
            .contains(reason));
    }
    Ok(())
}
