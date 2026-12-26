use anyhow::{bail, Context, Result};
use chrono::{
    DateTime, Datelike, Duration as ChronoDuration, LocalResult, NaiveDate, NaiveDateTime,
    NaiveTime, TimeZone, Utc,
};
use chrono_tz::Tz;
use secrecy::ExposeSecret;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::time::Duration;
use tjarvis_config::AppConfig;
use url::Url;
use uuid::Uuid;

pub const MODULE_KEY: &str = "jobs";
const POLLS_MODULE_KEY: &str = "polls";
const BACKUP_CREATE_JOB: &str = "backup.create";
const EVENT_SERIES_HORIZON_DAYS: i64 = 180;
const EVENT_SERIES_TOP_UP_DAYS: i64 = 30;
const RUNTIME_WRITE_MODE_SETTING: &str = "runtime.write_mode";
const PERMISSION_KICK_MEMBERS: u64 = 1 << 1;
const PERMISSION_BAN_MEMBERS: u64 = 1 << 2;
const PERMISSION_ADMINISTRATOR: u64 = 1 << 3;
const PERMISSION_MANAGE_ROLES: u64 = 1 << 28;
const PERMISSION_MODERATE_MEMBERS: u64 = 1 << 40;

struct PollsLifecycleReceipt<'a> {
    guild_id: &'a str,
    channel_id: &'a str,
    entity_key: &'a str,
    entity_id: Uuid,
    action: &'a str,
    status: &'a str,
    detail: Value,
    payload: tjarvis_webhooks::WebhookPayload,
    target_message_id: Option<&'a str>,
    actor_user_id: Option<&'a str>,
}

struct PollsDeliveryQueue {
    delivery_id: Uuid,
    delivery_job_id: Option<Uuid>,
    dry_run: bool,
    operation: &'static str,
}

pub fn spawn_worker(config: AppConfig, pool: PgPool) {
    tokio::spawn(async move {
        if let Err(error) = run_worker(config, pool).await {
            tracing::error!(error = %error, "job worker stopped");
        }
    });
}

pub async fn run_worker(config: AppConfig, pool: PgPool) -> Result<()> {
    let worker_id = format!("{}-{}", config.instance_name, std::process::id());
    let mut interval = tokio::time::interval(Duration::from_secs(5));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        interval.tick().await;
        if let Err(error) = run_once(&config, &pool, &worker_id).await {
            tracing::warn!(error = %error, "job worker tick failed");
        }
    }
}

pub async fn run_once(config: &AppConfig, pool: &PgPool, worker_id: &str) -> Result<bool> {
    let Some(job) = tjarvis_db::claim_next_job(pool, worker_id).await? else {
        return Ok(false);
    };

    tracing::info!(
        job_id = %job.id,
        job_kind = %job.job_kind,
        attempt = job.attempts,
        "claimed job"
    );

    let result = execute_job(config, pool, &job).await;
    match result {
        Ok(metadata) => {
            tjarvis_db::mark_job_succeeded(pool, &job).await?;
            tracing::info!(job_id = %job.id, metadata = %metadata, "job succeeded");
        }
        Err(error) => {
            let error = error.to_string();
            let record = tjarvis_db::mark_job_failed(pool, &job, &error).await?;
            tracing::warn!(
                job_id = %job.id,
                status = %record.status,
                error = %error,
                "job failed"
            );
        }
    }

    Ok(true)
}

async fn execute_job(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    match job.job_kind.as_str() {
        BACKUP_CREATE_JOB => {
            let config = config.clone();
            let outcome = tokio::task::spawn_blocking(move || {
                tjarvis_db::backups::create(
                    &config.backup_dir,
                    config.database_url.expose_secret(),
                    &config.env,
                )
            })
            .await
            .context("backup job panicked")??;
            Ok(json!({
                "path": outcome.path.display().to_string(),
                "size_bytes": outcome.size_bytes,
                "dump_method": outcome.dump_method,
                "verify_method": outcome.verify_method,
            }))
        }
        tjarvis_db::WEBHOOK_DELIVERY_JOB_KIND => {
            process_webhook_delivery(
                config,
                pool,
                job,
                tjarvis_webhooks::DiscordWebhookClient::new,
            )
            .await
        }
        tjarvis_db::EVENT_SOURCE_INGEST_JOB_KIND => process_event_source_ingest(pool, job).await,
        tjarvis_db::EVENT_REMINDER_DISPATCH_JOB_KIND => {
            process_event_reminder(config, pool, job).await
        }
        tjarvis_db::EVENT_SERIES_MATERIALIZE_JOB_KIND => {
            process_event_series_materialize(pool, job).await
        }
        tjarvis_db::AUTOROLE_ASSIGNMENT_JOB_KIND => {
            process_autorole_assignment(config, pool, job).await
        }
        tjarvis_db::REACTION_ROLE_ASSIGNMENT_JOB_KIND => {
            process_reaction_role_assignment(config, pool, job).await
        }
        tjarvis_db::SCHEDULED_ANNOUNCEMENT_JOB_KIND => {
            process_scheduled_announcement(config, pool, job).await
        }
        tjarvis_db::TRANSLATION_REACTION_MIRROR_JOB_KIND => {
            process_translation_reaction_mirror(config, pool, job).await
        }
        tjarvis_db::AUTOMOD_ACTION_JOB_KIND => process_automod_action(config, pool, job).await,
        tjarvis_db::MODERATION_ACTION_JOB_KIND => {
            process_moderation_action(config, pool, job).await
        }
        tjarvis_db::POLL_CLOSE_JOB_KIND => process_poll_close(config, pool, job).await,
        tjarvis_db::GIVEAWAY_LIFECYCLE_JOB_KIND => {
            process_giveaway_lifecycle(config, pool, job).await
        }
        other => bail!("unsupported job kind: {other}"),
    }
}

async fn process_poll_close(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let poll_id = parse_poll_id(&job.payload)?;
    let Some(poll) = tjarvis_db::get_poll(pool, poll_id).await? else {
        bail!("poll {poll_id} no longer exists");
    };

    if poll.status != "open" {
        return Ok(json!({
            "poll_id": poll.id,
            "status": "skipped",
            "reason": format!("status is {}", poll.status),
        }));
    }

    let Some(closes_at) = poll.closes_at else {
        return Ok(json!({
            "poll_id": poll.id,
            "status": "skipped",
            "reason": "poll has no close time",
        }));
    };

    if closes_at > Utc::now() {
        return Ok(json!({
            "poll_id": poll.id,
            "status": "skipped",
            "reason": "not due yet",
            "closes_at": closes_at,
        }));
    }

    let actor_user_id = payload_actor_user_id(&job.payload);
    let closed = tjarvis_db::close_poll(pool, &poll, actor_user_id).await?;
    let results = tjarvis_db::poll_results(pool, closed.id).await?;
    let delivery = match closed.channel_id.as_deref() {
        Some(channel_id) => Some(
            record_polls_lifecycle_delivery(
                config,
                pool,
                PollsLifecycleReceipt {
                    guild_id: &closed.guild_id,
                    channel_id,
                    entity_key: "poll_id",
                    entity_id: closed.id,
                    action: "scheduled_close",
                    status: &closed.status,
                    detail: json!({
                        "results": &results,
                        "source_job_id": job.id,
                        "closed_at": closed.updated_at,
                    }),
                    payload: poll_results_payload(&closed, &results, "Poll closed")?,
                    target_message_id: closed.message_id.as_deref(),
                    actor_user_id,
                },
            )
            .await?,
        ),
        None => None,
    };

    Ok(json!({
        "poll_id": closed.id,
        "status": closed.status,
        "delivery_id": delivery.as_ref().map(|delivery| delivery.delivery_id),
        "delivery_job_id": delivery.as_ref().and_then(|delivery| delivery.delivery_job_id),
        "delivery_operation": delivery.as_ref().map(|delivery| delivery.operation),
        "dry_run": delivery.as_ref().map(|delivery| delivery.dry_run).unwrap_or(true),
    }))
}

async fn process_giveaway_lifecycle(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let giveaway_id = parse_giveaway_id(&job.payload)?;
    let Some(giveaway) = tjarvis_db::get_giveaway(pool, giveaway_id).await? else {
        bail!("giveaway {giveaway_id} no longer exists");
    };

    if giveaway.status == "drawn" {
        return Ok(json!({
            "giveaway_id": giveaway.id,
            "status": "skipped",
            "reason": "already drawn",
        }));
    }

    if giveaway.closes_at > Utc::now() {
        return Ok(json!({
            "giveaway_id": giveaway.id,
            "status": "skipped",
            "reason": "not due yet",
            "closes_at": giveaway.closes_at,
        }));
    }

    let actor_user_id = payload_actor_user_id(&job.payload);
    let closed = if giveaway.status == "open" {
        tjarvis_db::close_giveaway(pool, &giveaway, actor_user_id).await?
    } else {
        giveaway
    };

    let entries = tjarvis_db::list_giveaway_entries(pool, closed.id).await?;
    let existing_winners = tjarvis_db::list_giveaway_winners(pool, closed.id).await?;
    let (final_giveaway, winners, outcome) = if !existing_winners.is_empty() {
        (closed, existing_winners, "already_has_winners")
    } else if entries.is_empty() {
        (closed, Vec::new(), "closed_no_entries")
    } else {
        let (drawn, winners) =
            tjarvis_db::draw_giveaway_winners(pool, &closed, actor_user_id, false).await?;
        (drawn, winners, "drawn")
    };

    let delivery = match final_giveaway.channel_id.as_deref() {
        Some(channel_id) => Some(
            record_polls_lifecycle_delivery(
                config,
                pool,
                PollsLifecycleReceipt {
                    guild_id: &final_giveaway.guild_id,
                    channel_id,
                    entity_key: "giveaway_id",
                    entity_id: final_giveaway.id,
                    action: "scheduled_close_draw",
                    status: &final_giveaway.status,
                    detail: json!({
                        "entry_count": entries.len(),
                        "winners": &winners,
                        "outcome": outcome,
                        "source_job_id": job.id,
                    }),
                    payload: giveaway_lifecycle_payload(
                        &final_giveaway,
                        entries.len(),
                        &winners,
                        "Giveaway result",
                    )?,
                    target_message_id: final_giveaway.message_id.as_deref(),
                    actor_user_id,
                },
            )
            .await?,
        ),
        None => None,
    };

    Ok(json!({
        "giveaway_id": final_giveaway.id,
        "status": final_giveaway.status,
        "outcome": outcome,
        "delivery_id": delivery.as_ref().map(|delivery| delivery.delivery_id),
        "delivery_job_id": delivery.as_ref().and_then(|delivery| delivery.delivery_job_id),
        "delivery_operation": delivery.as_ref().map(|delivery| delivery.operation),
        "dry_run": delivery.as_ref().map(|delivery| delivery.dry_run).unwrap_or(true),
    }))
}

async fn record_polls_lifecycle_delivery(
    config: &AppConfig,
    pool: &PgPool,
    receipt: PollsLifecycleReceipt<'_>,
) -> Result<PollsDeliveryQueue> {
    let active_webhook =
        tjarvis_db::get_active_webhook_for_channel(pool, receipt.guild_id, receipt.channel_id)
            .await?;
    let requested_write_mode = requested_write_mode(pool, receipt.guild_id).await?;
    let mut blockers = webhook_write_blockers(config, requested_write_mode.as_deref());
    if active_webhook.is_none() {
        blockers.push("no active webhook configured for channel".to_owned());
    }

    let dry_run = !blockers.is_empty();
    let webhook_id = if dry_run {
        None
    } else {
        active_webhook.as_ref().map(|webhook| webhook.id)
    };
    let operation = if receipt.target_message_id.is_some() {
        "edit"
    } else {
        "send"
    };
    let mut metadata = json!({
        "action": receipt.action,
        "status": receipt.status,
        "detail": receipt.detail,
        "operation": operation,
        "payload": receipt.payload,
        "target_discord_message_id": receipt.target_message_id,
        "actor_user_id": receipt.actor_user_id,
        "configured_webhook_id": active_webhook.as_ref().map(|webhook| webhook.id),
        "resolved_webhook_id": webhook_id,
        "requested_write_mode": requested_write_mode,
        "blockers": blockers,
        "note": if dry_run {
            "poll/giveaway delivery queued as test mode"
        } else if operation == "edit" {
            "poll/giveaway Discord message update queued"
        } else {
            "poll/giveaway Discord message publish queued"
        },
    });
    if let Value::Object(ref mut object) = metadata {
        object.insert(receipt.entity_key.to_owned(), json!(receipt.entity_id));
    }
    let idempotency_key = format!(
        "polls:{}:{}:{}",
        receipt.entity_key, receipt.entity_id, receipt.action
    );

    let delivery_id = tjarvis_db::record_webhook_delivery_event(
        pool,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id,
            guild_id: receipt.guild_id,
            channel_id: receipt.channel_id,
            module_key: POLLS_MODULE_KEY,
            idempotency_key: Some(&idempotency_key),
            status: "queued",
            dry_run,
            discord_message_id: receipt.target_message_id,
            request_metadata: metadata,
            response_metadata: Value::Object(Default::default()),
            error: None,
        },
    )
    .await?;
    let delivery_job =
        tjarvis_db::enqueue_webhook_delivery_job(pool, delivery_id, receipt.actor_user_id).await?;
    tjarvis_db::audit_polls_delivery(
        pool,
        receipt.guild_id,
        receipt.actor_user_id,
        "polls.discord.delivery_queued",
        if receipt.entity_key == "poll_id" {
            "poll"
        } else {
            "giveaway"
        },
        &receipt.entity_id.to_string(),
        json!({
            "webhook_delivery_id": delivery_id,
            "webhook_delivery_job_id": delivery_job.as_ref().map(|job| job.id),
            "dry_run": dry_run,
            "operation": operation,
            "action": receipt.action,
        }),
    )
    .await?;

    Ok(PollsDeliveryQueue {
        delivery_id,
        delivery_job_id: delivery_job.map(|job| job.id),
        dry_run,
        operation,
    })
}

async fn requested_write_mode(pool: &PgPool, guild_id: &str) -> Result<Option<String>> {
    Ok(
        tjarvis_db::get_guild_setting(pool, guild_id, RUNTIME_WRITE_MODE_SETTING)
            .await?
            .and_then(|setting| {
                setting
                    .value
                    .get("write_mode")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            }),
    )
}

fn webhook_write_blockers(config: &AppConfig, requested: Option<&str>) -> Vec<String> {
    let live_allowed = config.write_mode.for_guild(requested).allows_live_writes();
    tjarvis_doctor::guild_webhook_blockers(config, live_allowed)
}

async fn guild_write_blocker(
    config: &AppConfig,
    pool: &PgPool,
    guild_id: &str,
    module_key: &str,
) -> Result<Option<String>> {
    let live_allowed = config.write_mode.allows_live_writes()
        && config
            .write_mode
            .for_guild(requested_write_mode(pool, guild_id).await?.as_deref())
            .allows_live_writes();
    if let Some(blocker) = tjarvis_doctor::write_mode_blocker(config, live_allowed) {
        return Ok(Some(blocker.to_owned()));
    }
    module_blocker(pool, Some(guild_id), module_key).await
}

async fn module_blocker(
    pool: &PgPool,
    guild_id: Option<&str>,
    module_key: &str,
) -> Result<Option<String>> {
    let Some(guild_id) = guild_id else {
        return Ok(Some("receipt has no guild_id".to_owned()));
    };
    // Existing scheduled receipts use their own provenance key, while the
    // admin's enable/disable policy belongs to the Events module.
    let module_key = match module_key {
        "scheduled_announcements" => tjarvis_events::MODULE_KEY,
        key => key,
    };
    if !tjarvis_db::guild_allows_module(pool, guild_id, module_key).await? {
        return Ok(Some(format!("guild or {module_key} module is disabled")));
    }
    Ok(None)
}

fn poll_results_payload(
    poll: &tjarvis_db::PollRecord,
    results: &[tjarvis_db::PollResultRecord],
    heading: &str,
) -> Result<tjarvis_webhooks::WebhookPayload> {
    let total_votes = results.iter().map(|result| result.vote_count).sum::<i64>();
    let result_lines = if results.is_empty() {
        "No options are recorded yet.".to_owned()
    } else {
        results
            .iter()
            .map(|result| {
                format!(
                    "{}. {} - {} {}",
                    result.position + 1,
                    result.label,
                    result.vote_count,
                    plural(result.vote_count, "vote", "votes")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let closes = poll
        .closes_at
        .map(|time| format!("\nCloses: {}", time.to_rfc3339()))
        .unwrap_or_default();
    polls_webhook_payload(format!(
        "**{heading}**\n{}\n\n{}\n\nStatus: {} | Total: {} {}{}",
        poll.question,
        result_lines,
        poll.status,
        total_votes,
        plural(total_votes, "vote", "votes"),
        closes,
    ))
}

fn giveaway_lifecycle_payload(
    giveaway: &tjarvis_db::GiveawayRecord,
    entry_count: usize,
    winners: &[tjarvis_db::GiveawayWinnerRecord],
    heading: &str,
) -> Result<tjarvis_webhooks::WebhookPayload> {
    let winner_lines = if winners.is_empty() {
        "No winners selected yet.".to_owned()
    } else {
        winners
            .iter()
            .map(|winner| format!("- <@{}>", winner.user_id))
            .collect::<Vec<_>>()
            .join("\n")
    };
    polls_webhook_payload(format!(
        "**{heading}**\nPrize: {}\nStatus: {}\nEntries: {}\nWinners requested: {}\nCloses: {}\n\n{}",
        giveaway.prize,
        giveaway.status,
        entry_count,
        giveaway.winner_count,
        giveaway.closes_at.to_rfc3339(),
        winner_lines,
    ))
}

fn polls_webhook_payload(content: String) -> Result<tjarvis_webhooks::WebhookPayload> {
    let content = clamp_discord_content(content);
    tjarvis_webhooks::validate_content(&content)?;
    let mut payload = tjarvis_webhooks::WebhookPayload::dry_run_test(content);
    payload.username = Some("TJARVIS V3".to_owned());
    Ok(payload)
}

fn clamp_discord_content(content: String) -> String {
    if content.chars().count() <= 1900 {
        return content;
    }

    let mut truncated = content.chars().take(1875).collect::<String>();
    truncated.push_str("\n\n... truncated by TJARVIS V3");
    truncated
}

fn plural<'a>(count: i64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 {
        singular
    } else {
        plural
    }
}

// Role and reaction PUT/DELETE jobs own their receipts. Only the original
// job may resume a failed operation, including an explicit retry after exhaustion.
fn mutation_job_is_current(
    status: &str,
    owner: Option<Uuid>,
    job: &tjarvis_db::ClaimedJob,
) -> bool {
    owner == Some(job.id)
        && (matches!(status, "queued" | "dry_run_queued")
            || (job.attempts > 1 && matches!(status, "retrying" | "failed")))
}

fn mutation_failure_status(
    job: &tjarvis_db::ClaimedJob,
    http_status: Option<reqwest::StatusCode>,
) -> &'static str {
    if http_status.is_some_and(|status| {
        status.is_client_error()
            && !matches!(
                status,
                reqwest::StatusCode::REQUEST_TIMEOUT | reqwest::StatusCode::TOO_MANY_REQUESTS
            )
    }) {
        "blocked"
    } else if job.attempts < job.max_attempts {
        "retrying"
    } else {
        "failed"
    }
}

async fn process_translation_reaction_mirror(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let mirror_id = parse_reaction_mirror_id(&job.payload)?;
    let Some(mirror) = tjarvis_db::get_translation_reaction_mirror(pool, mirror_id).await? else {
        bail!("translation reaction mirror {mirror_id} no longer exists");
    };
    if !mutation_job_is_current(&mirror.status, mirror.job_id, job) {
        return Ok(json!({
            "reaction_mirror_id": mirror.id,
            "status": "skipped",
            "reason": "receipt is terminal or belongs to another job",
        }));
    }

    let requested_write_mode = match mirror.guild_id.as_deref() {
        Some(guild_id) => requested_write_mode(pool, guild_id).await?,
        None => None,
    };
    let mut blockers = live_reaction_mirror_blockers(config, requested_write_mode.as_deref());
    if !mirror.dry_run && blockers.is_empty() {
        blockers.extend(module_blocker(pool, mirror.guild_id.as_deref(), "translation").await?);
    }
    if mirror.dry_run || !blockers.is_empty() {
        tjarvis_db::update_translation_reaction_mirror_status(
            pool,
            mirror.id,
            "dry_run",
            true,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "requested_write_mode": requested_write_mode,
                "blockers": blockers,
                "note": "test mode reaction mirror; no Discord reaction request was sent"
            }),
            None,
        )
        .await?;
        return Ok(json!({
            "reaction_mirror_id": mirror.id,
            "status": "dry_run",
            "blockers": blockers,
        }));
    }

    let token = config
        .discord
        .token
        .as_ref()
        .context("DISCORD_TOKEN is not configured")?;
    let client = reqwest::Client::builder()
        .user_agent("tjarvis-v3/0.1")
        .timeout(Duration::from_secs(20))
        .build()
        .context("failed to build Discord reaction HTTP client")?;
    let url = format!(
        "https://discord.com/api/v10/channels/{}/messages/{}/reactions/{}/@me",
        mirror.target_channel_id, mirror.target_message_id, mirror.emoji_api
    );
    let request = match mirror.action.as_str() {
        "add" => client.put(url),
        "remove" => client.delete(url),
        other => bail!("unsupported translation reaction mirror action: {other}"),
    }
    .header(
        reqwest::header::AUTHORIZATION,
        format!("Bot {}", token.expose_secret()),
    );
    let response = request.send().await;
    let http_status = response.as_ref().ok().map(reqwest::Response::status);
    if let Some(status) = http_status.filter(|status| {
        status.is_success()
            || (mirror.action == "remove" && *status == reqwest::StatusCode::NOT_FOUND)
    }) {
        tjarvis_db::update_translation_reaction_mirror_status(
            pool,
            mirror.id,
            "sent",
            false,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "http_status": status.as_u16(),
                "note": if status == reqwest::StatusCode::NOT_FOUND {
                    "target reaction was already absent"
                } else {
                    "reaction mirror request succeeded"
                },
            }),
            None,
        )
        .await?;
        Ok(json!({
            "reaction_mirror_id": mirror.id,
            "status": "sent",
            "http_status": status.as_u16(),
        }))
    } else {
        let error = match response {
            Ok(response) => format!(
                "Discord reaction mirror returned HTTP {}",
                response.status()
            ),
            Err(error) => format!(
                "Discord reaction mirror request failed: {}",
                error.without_url()
            ),
        };
        let status = mutation_failure_status(job, http_status);
        tjarvis_db::update_translation_reaction_mirror_status(
            pool,
            mirror.id,
            status,
            false,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "http_status": http_status.map(|status| status.as_u16()),
            }),
            Some(error.as_str()),
        )
        .await?;
        if status != "blocked" {
            bail!(error)
        }
        Ok(json!({
            "reaction_mirror_id": mirror.id,
            "status": "blocked",
            "error": error,
        }))
    }
}

async fn process_event_series_materialize(
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let series_id = parse_series_id(&job.payload)?;
    let Some(series) = tjarvis_db::get_event_series(pool, series_id).await? else {
        bail!("event series {series_id} no longer exists");
    };

    if series.job_id != Some(job.id) {
        return Ok(
            json!({"series_id": series.id, "status": "skipped", "reason": "superseded series job"}),
        );
    }
    if !series.enabled {
        return Ok(json!({
            "series_id": series.id,
            "status": "skipped",
            "reason": "series disabled",
        }));
    }

    let actor_user_id = job
        .payload
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let now = Utc::now();
    let materialized_until = now + ChronoDuration::days(EVENT_SERIES_HORIZON_DAYS);
    let next_run_at = now + ChronoDuration::days(EVENT_SERIES_TOP_UP_DAYS);
    let occurrences = event_series_occurrences(&series, now, materialized_until)?;
    let mut planned = Vec::new();
    for (date, send_at) in occurrences {
        if send_at < now {
            continue;
        }
        planned.push(tjarvis_db::PlannedOccurrence {
            date,
            send_at,
            reminder_offset: None,
            content: series.content.clone(),
        });
        for offset in normalized_reminder_offsets(&series.reminder_offsets_minutes) {
            let reminder_at = send_at - ChronoDuration::minutes(i64::from(offset));
            if reminder_at >= now {
                planned.push(tjarvis_db::PlannedOccurrence {
                    date,
                    send_at: reminder_at,
                    reminder_offset: Some(offset),
                    content: reminder_content(&series.content, offset)?,
                });
            }
        }
    }
    let Some(result) = tjarvis_db::materialize_event_series(
        pool,
        series.id,
        job.id,
        actor_user_id,
        planned,
        materialized_until,
        next_run_at,
    )
    .await?
    else {
        return Ok(
            json!({"series_id": series.id, "status": "skipped", "reason": "paused or superseded series"}),
        );
    };

    Ok(json!({
        "series_id": series.id,
        "status": "materialized",
        "main_posts_created": result.main_count,
        "reminders_created": result.reminder_count,
        "materialized_until": materialized_until,
        "next_materialization_job_id": result.next_job_id,
        "next_materialization_run_at": next_run_at,
    }))
}

fn parse_series_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("series_id")
        .and_then(Value::as_str)
        .context("events.series.materialize payload requires series_id")?
        .parse::<Uuid>()
        .context("events.series.materialize series_id must be a UUID")
}

fn event_series_occurrences(
    series: &tjarvis_db::EventSeriesRecord,
    now: DateTime<Utc>,
    horizon: DateTime<Utc>,
) -> Result<Vec<(NaiveDate, DateTime<Utc>)>> {
    let tz: Tz = series
        .timezone
        .parse()
        .with_context(|| format!("invalid event series timezone: {}", series.timezone))?;
    let send_time = NaiveTime::parse_from_str(&series.send_time, "%H:%M")
        .with_context(|| format!("invalid event series send_time: {}", series.send_time))?;
    let cadence = match series.cadence.as_str() {
        "daily" => EventSeriesCadence::Days(1),
        "weekly" => EventSeriesCadence::Weeks(1),
        "biweekly" => EventSeriesCadence::Weeks(2),
        "triweekly" => EventSeriesCadence::Weeks(3),
        other => bail!("unsupported event series cadence: {other}"),
    };

    let local_today = now.with_timezone(&tz).date_naive();
    let horizon_local_date = horizon.with_timezone(&tz).date_naive();
    let mut occurrence_date = match cadence {
        EventSeriesCadence::Days(_) => series.start_date,
        EventSeriesCadence::Weeks(_) => align_to_weekday(series.start_date, series.send_weekday)?,
    };
    while occurrence_date < local_today {
        occurrence_date = cadence.advance(occurrence_date);
    }

    let mut occurrences = Vec::new();
    while occurrence_date <= horizon_local_date {
        if let Some(end_date) = series.end_date {
            if occurrence_date > end_date {
                break;
            }
        }
        let send_at = local_datetime_to_utc(tz, occurrence_date, send_time)?;
        if send_at >= now && send_at <= horizon {
            occurrences.push((occurrence_date, send_at));
        }
        occurrence_date = cadence.advance(occurrence_date);
    }

    Ok(occurrences)
}

#[derive(Debug, Clone, Copy)]
enum EventSeriesCadence {
    Days(i64),
    Weeks(i64),
}

impl EventSeriesCadence {
    fn advance(self, date: NaiveDate) -> NaiveDate {
        match self {
            Self::Days(days) => date + ChronoDuration::days(days),
            Self::Weeks(weeks) => date + ChronoDuration::weeks(weeks),
        }
    }
}

fn align_to_weekday(start_date: NaiveDate, send_weekday: i32) -> Result<NaiveDate> {
    if !(1..=7).contains(&send_weekday) {
        bail!("send_weekday must be between 1 and 7");
    }
    let current = start_date.weekday().number_from_monday() as i32;
    let days_until = (send_weekday - current).rem_euclid(7);
    Ok(start_date + ChronoDuration::days(i64::from(days_until)))
}

fn local_datetime_to_utc(tz: Tz, date: NaiveDate, time: NaiveTime) -> Result<DateTime<Utc>> {
    let mut naive = NaiveDateTime::new(date, time);
    for _ in 0..180 {
        match tz.from_local_datetime(&naive) {
            LocalResult::Single(value) => return Ok(value.with_timezone(&Utc)),
            LocalResult::Ambiguous(earliest, _) => return Ok(earliest.with_timezone(&Utc)),
            LocalResult::None => naive += ChronoDuration::minutes(1),
        }
    }
    bail!("could not resolve local event time {naive} in timezone {tz}")
}

fn normalized_reminder_offsets(offsets: &[i32]) -> Vec<i32> {
    let mut offsets = offsets
        .iter()
        .copied()
        .filter(|offset| (1..=43_200).contains(offset))
        .collect::<Vec<_>>();
    offsets.sort_unstable();
    offsets.dedup();
    offsets
}

fn reminder_content(content: &Value, offset_minutes: i32) -> Result<Value> {
    let (mut payload, webhook_id) = scheduled_announcement_payload(content)?;
    payload.content = format!(
        "Reminder: starts in {}\n{}",
        reminder_offset_label(offset_minutes),
        payload.content
    );
    let mut content = json!({ "payload": payload });
    if let Some(webhook_id) = webhook_id {
        content["webhook_id"] = json!(webhook_id.to_string());
    }
    Ok(content)
}

fn reminder_offset_label(offset_minutes: i32) -> String {
    if offset_minutes % 1440 == 0 {
        let days = offset_minutes / 1440;
        if days == 1 {
            "1 day".to_owned()
        } else {
            format!("{days} days")
        }
    } else if offset_minutes % 60 == 0 {
        let hours = offset_minutes / 60;
        if hours == 1 {
            "1 hour".to_owned()
        } else {
            format!("{hours} hours")
        }
    } else if offset_minutes == 1 {
        "1 minute".to_owned()
    } else {
        format!("{offset_minutes} minutes")
    }
}

// A one-off queued in Test mode must stay a test even when both switches
// are armed later. Older jobs carry no field and retain dispatch-time policy.
fn scheduled_as_test(payload: &Value) -> bool {
    payload
        .get("dry_run")
        .is_some_and(|flag| flag.as_bool() != Some(false))
}

async fn process_scheduled_announcement(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let announcement_id = parse_announcement_id(&job.payload)?;
    let Some(announcement) = tjarvis_db::get_scheduled_announcement(pool, announcement_id).await?
    else {
        bail!("scheduled announcement {announcement_id} no longer exists");
    };

    if !matches!(announcement.status.as_str(), "queued" | "dispatching") {
        return Ok(json!({
            "announcement_id": announcement.id,
            "status": "skipped",
            "reason": format!("status is {}", announcement.status),
        }));
    }

    if announcement.scheduled_for > Utc::now() {
        return Ok(json!({
            "announcement_id": announcement.id,
            "status": "skipped",
            "reason": "not due yet",
            "scheduled_for": announcement.scheduled_for,
        }));
    }

    let (payload, configured_webhook_id) = scheduled_announcement_payload(&announcement.content)?;
    let channel_webhook_id = if configured_webhook_id.is_none() {
        tjarvis_db::get_active_webhook_for_channel(
            pool,
            &announcement.guild_id,
            &announcement.channel_id,
        )
        .await?
        .map(|webhook| webhook.id)
    } else {
        None
    };
    let webhook_id = configured_webhook_id.or(channel_webhook_id);
    let requested_write_mode = requested_write_mode(pool, &announcement.guild_id).await?;
    let blockers = webhook_write_blockers(config, requested_write_mode.as_deref());
    let queued_as_test = scheduled_as_test(&job.payload);
    let dry_run = queued_as_test || !blockers.is_empty() || webhook_id.is_none();
    let actor_user_id = job
        .payload
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let request_metadata = json!({
        "payload": payload,
        "scheduled_announcement_id": announcement.id,
        "scheduled_for": announcement.scheduled_for,
        "source_job_id": job.id,
        "queued_as_test": queued_as_test,
        "configured_webhook_id": configured_webhook_id,
        "resolved_webhook_id": webhook_id,
        "requested_write_mode": requested_write_mode,
        "blockers": blockers,
        "note": if dry_run {
            "scheduled announcement queued as test mode delivery"
        } else {
            "scheduled announcement queued for live webhook delivery"
        },
    });

    match tjarvis_db::dispatch_scheduled_announcement_delivery(
        pool,
        announcement.id,
        job.id,
        webhook_id,
        dry_run,
        request_metadata,
        actor_user_id,
    )
    .await?
    {
        Some((updated, delivery_id, delivery_job)) => Ok(json!({
            "announcement_id": updated.id,
            "status": updated.status,
            "delivery_id": delivery_id,
            "delivery_job_id": delivery_job.id,
            "dry_run": dry_run,
        })),
        None => Ok(json!({
            "announcement_id": announcement.id,
            "status": "skipped",
            "reason": "announcement was not queued",
        })),
    }
}

fn parse_announcement_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("announcement_id")
        .and_then(Value::as_str)
        .context("scheduled.announcement.dispatch payload requires announcement_id")?
        .parse::<Uuid>()
        .context("scheduled.announcement.dispatch announcement_id must be a UUID")
}

fn scheduled_announcement_payload(
    content: &Value,
) -> Result<(tjarvis_webhooks::WebhookPayload, Option<Uuid>)> {
    let webhook_id = content
        .get("webhook_id")
        .and_then(Value::as_str)
        .map(|value| value.parse::<Uuid>().context("webhook_id must be a UUID"))
        .transpose()?;

    if let Some(payload) = content.get("payload") {
        let payload = serde_json::from_value::<tjarvis_webhooks::WebhookPayload>(payload.clone())
            .context("scheduled announcement payload is not a valid webhook payload")?;
        tjarvis_webhooks::validate_content(&payload.content)?;
        return Ok((payload, webhook_id));
    }

    let message = content
        .get("content")
        .and_then(Value::as_str)
        .or_else(|| content.as_str())
        .context("scheduled announcement content requires content string or payload object")?;
    tjarvis_webhooks::validate_content(message)?;
    Ok((
        tjarvis_webhooks::WebhookPayload::dry_run_test(message),
        webhook_id,
    ))
}

async fn process_event_reminder(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let reminder_id = parse_reminder_id(&job.payload)?;
    let Some(reminder) = tjarvis_db::get_event_reminder(pool, reminder_id).await? else {
        bail!("event reminder {reminder_id} no longer exists");
    };

    if !matches!(reminder.status.as_str(), "queued" | "dispatching") {
        return Ok(json!({
            "event_reminder_id": reminder.id,
            "status": "skipped",
            "reason": format!("status is {}", reminder.status),
        }));
    }

    if reminder.remind_at > Utc::now() {
        return Ok(json!({
            "event_reminder_id": reminder.id,
            "status": "skipped",
            "reason": "not due yet",
            "remind_at": reminder.remind_at,
        }));
    }

    let channel_id = reminder
        .channel_id
        .as_deref()
        .context("event reminder channel_id is missing")?;
    let (payload, configured_webhook_id) = event_reminder_payload(&reminder.content)?;
    let channel_webhook_id = if configured_webhook_id.is_none() {
        tjarvis_db::get_active_webhook_for_channel(pool, &reminder.guild_id, channel_id)
            .await?
            .map(|webhook| webhook.id)
    } else {
        None
    };
    let webhook_id = configured_webhook_id.or(channel_webhook_id);
    let requested_write_mode = requested_write_mode(pool, &reminder.guild_id).await?;
    let blockers = webhook_write_blockers(config, requested_write_mode.as_deref());
    let queued_as_test = scheduled_as_test(&job.payload);
    let dry_run = queued_as_test || !blockers.is_empty() || webhook_id.is_none();
    let actor_user_id = job
        .payload
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let request_metadata = json!({
        "payload": payload,
        "event_reminder_id": reminder.id,
        "event_id": reminder.event_id,
        "event_instance_id": reminder.event_instance_id,
        "remind_at": reminder.remind_at,
        "source_job_id": job.id,
        "queued_as_test": queued_as_test,
        "configured_webhook_id": configured_webhook_id,
        "resolved_webhook_id": webhook_id,
        "requested_write_mode": requested_write_mode,
        "blockers": blockers,
        "note": if dry_run {
            "event reminder queued as test mode delivery"
        } else {
            "event reminder queued for live webhook delivery"
        },
    });

    match tjarvis_db::dispatch_event_reminder_delivery(
        pool,
        reminder.id,
        job.id,
        webhook_id,
        dry_run,
        request_metadata,
        actor_user_id,
    )
    .await?
    {
        Some((updated, delivery_id, delivery_job)) => Ok(json!({
            "event_reminder_id": updated.id,
            "status": updated.status,
            "delivery_id": delivery_id,
            "delivery_job_id": delivery_job.id,
            "dry_run": dry_run,
        })),
        None => Ok(json!({
            "event_reminder_id": reminder.id,
            "status": "skipped",
            "reason": "reminder was not queued",
        })),
    }
}

fn parse_reminder_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("reminder_id")
        .and_then(Value::as_str)
        .context("events.reminder.dispatch payload requires reminder_id")?
        .parse::<Uuid>()
        .context("events.reminder.dispatch reminder_id must be a UUID")
}

fn event_reminder_payload(
    content: &Value,
) -> Result<(tjarvis_webhooks::WebhookPayload, Option<Uuid>)> {
    let webhook_id = content
        .get("webhook_id")
        .and_then(Value::as_str)
        .map(|value| value.parse::<Uuid>().context("webhook_id must be a UUID"))
        .transpose()?;

    if let Some(payload) = content.get("payload") {
        let payload = serde_json::from_value::<tjarvis_webhooks::WebhookPayload>(payload.clone())
            .context("event reminder payload is not a valid webhook payload")?;
        tjarvis_webhooks::validate_content(&payload.content)?;
        return Ok((payload, webhook_id));
    }

    let message = content
        .get("content")
        .and_then(Value::as_str)
        .or_else(|| content.as_str())
        .context("event reminder content requires content string or payload object")?;
    tjarvis_webhooks::validate_content(message)?;
    Ok((
        tjarvis_webhooks::WebhookPayload::dry_run_test(message),
        webhook_id,
    ))
}

async fn process_autorole_assignment(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let assignment_id = parse_autorole_assignment_id(&job.payload)?;
    let Some(assignment) = tjarvis_db::get_autorole_assignment(pool, assignment_id).await? else {
        bail!("autorole assignment {assignment_id} no longer exists");
    };

    if !mutation_job_is_current(&assignment.status, assignment.job_id, job) {
        return Ok(json!({
            "autorole_assignment_id": assignment.id,
            "status": "skipped",
            "reason": "receipt is terminal or belongs to another job",
        }));
    }

    let blockers = if assignment.dry_run {
        Vec::new()
    } else {
        live_autorole_blockers(config, pool, &assignment).await?
    };
    if assignment.dry_run || !blockers.is_empty() {
        let status = if assignment.dry_run {
            "dry_run"
        } else {
            "blocked"
        };
        let dry_run = assignment.dry_run;
        let updated = tjarvis_db::update_autorole_assignment_status(
            pool,
            assignment.id,
            status,
            dry_run,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "blockers": blockers,
                "note": if dry_run {
                    "test mode autorole worker; no Discord role was assigned"
                } else {
                    "live autorole worker blocked before Discord role assignment"
                }
            }),
            None,
        )
        .await?;
        return Ok(json!({
            "autorole_assignment_id": assignment.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": dry_run,
            "blockers": blockers,
        }));
    }

    let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
    match client
        .add_member_role(
            &assignment.guild_id,
            &assignment.user_id,
            &assignment.role_id,
        )
        .await
    {
        Ok(()) => {
            tjarvis_db::update_autorole_assignment_status(
                pool,
                assignment.id,
                "assigned",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "discord_action": "add_member_role"
                }),
                None,
            )
            .await?;
            Ok(json!({
                "autorole_assignment_id": assignment.id,
                "status": "assigned",
                "dry_run": false,
            }))
        }
        Err(error) => {
            let error_string = error.to_string();
            let status = mutation_failure_status(
                job,
                error
                    .downcast_ref::<reqwest::Error>()
                    .and_then(reqwest::Error::status),
            );
            tjarvis_db::update_autorole_assignment_status(
                pool,
                assignment.id,
                status,
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "discord_action": "add_member_role"
                }),
                Some(error_string.as_str()),
            )
            .await?;
            if status == "blocked" {
                return Ok(json!({"autorole_assignment_id": assignment.id, "status": status}));
            }
            bail!(error_string)
        }
    }
}

fn parse_autorole_assignment_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("assignment_id")
        .and_then(Value::as_str)
        .context("onboarding.autorole.assign payload requires assignment_id")?
        .parse::<Uuid>()
        .context("onboarding.autorole.assign assignment_id must be a UUID")
}

async fn process_reaction_role_assignment(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let assignment_id = parse_reaction_role_assignment_id(&job.payload)?;
    let Some(assignment) = tjarvis_db::get_reaction_role_assignment(pool, assignment_id).await?
    else {
        bail!("reaction role assignment {assignment_id} no longer exists");
    };

    if !mutation_job_is_current(&assignment.status, assignment.job_id, job) {
        return Ok(json!({
            "reaction_role_assignment_id": assignment.id,
            "status": "skipped",
            "reason": "receipt is terminal or belongs to another job",
        }));
    }

    if !matches!(assignment.action.as_str(), "add" | "remove") {
        tjarvis_db::update_reaction_role_assignment_status(
            pool,
            assignment.id,
            "failed",
            assignment.dry_run,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "reason": "unsupported action"
            }),
            Some("reaction role assignment action must be add or remove"),
        )
        .await?;
        bail!("reaction role assignment action must be add or remove");
    }

    let blockers = if assignment.dry_run {
        Vec::new()
    } else {
        live_role_assignment_blockers(
            config,
            pool,
            &assignment.guild_id,
            &assignment.role_id,
            "roles",
        )
        .await?
    };
    if assignment.dry_run || !blockers.is_empty() {
        let status = if assignment.dry_run {
            "dry_run"
        } else {
            "blocked"
        };
        let dry_run = assignment.dry_run;
        let updated = tjarvis_db::update_reaction_role_assignment_status(
            pool,
            assignment.id,
            status,
            dry_run,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "blockers": blockers,
                "action": assignment.action,
                "note": if dry_run {
                    "test mode reaction role worker; no Discord role was changed"
                } else {
                    "live reaction role worker blocked before Discord role mutation"
                }
            }),
            None,
        )
        .await?;
        return Ok(json!({
            "reaction_role_assignment_id": assignment.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": dry_run,
            "blockers": blockers,
        }));
    }

    let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
    let (discord_action, terminal_status, result) = match assignment.action.as_str() {
        "add" => (
            "add_member_role",
            "assigned",
            client
                .add_member_role(
                    &assignment.guild_id,
                    &assignment.user_id,
                    &assignment.role_id,
                )
                .await,
        ),
        "remove" => (
            "remove_member_role",
            "removed",
            client
                .remove_member_role(
                    &assignment.guild_id,
                    &assignment.user_id,
                    &assignment.role_id,
                )
                .await,
        ),
        _ => unreachable!("reaction role assignment action was validated before Discord REST"),
    };

    match result {
        Ok(()) => {
            tjarvis_db::update_reaction_role_assignment_status(
                pool,
                assignment.id,
                terminal_status,
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "discord_action": discord_action
                }),
                None,
            )
            .await?;
            Ok(json!({
                "reaction_role_assignment_id": assignment.id,
                "status": terminal_status,
                "dry_run": false,
            }))
        }
        Err(error) => {
            let error_string = error.to_string();
            let status = mutation_failure_status(
                job,
                error
                    .downcast_ref::<reqwest::Error>()
                    .and_then(reqwest::Error::status),
            );
            tjarvis_db::update_reaction_role_assignment_status(
                pool,
                assignment.id,
                status,
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "discord_action": discord_action
                }),
                Some(error_string.as_str()),
            )
            .await?;
            if status == "blocked" {
                return Ok(json!({"reaction_role_assignment_id": assignment.id, "status": status}));
            }
            bail!(error_string)
        }
    }
}

fn parse_reaction_role_assignment_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("assignment_id")
        .and_then(Value::as_str)
        .context("roles.reaction.assign payload requires assignment_id")?
        .parse::<Uuid>()
        .context("roles.reaction.assign assignment_id must be a UUID")
}

async fn process_moderation_action(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let action_id = parse_moderation_action_id(&job.payload)?;
    let Some(action) = tjarvis_db::get_moderation_action_execution(pool, action_id).await? else {
        bail!("moderation action {action_id} no longer exists");
    };

    if !matches!(action.status.as_str(), "queued" | "retrying") {
        return Ok(json!({
            "moderation_action_id": action.id,
            "status": "skipped",
            "reason": format!("status is {}", action.status),
        }));
    }

    if action.dry_run {
        let updated = tjarvis_db::update_moderation_action_status(
            pool,
            action.id,
            "dry_run",
            true,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "note": "test mode moderation action; no Discord request was sent"
            }),
        )
        .await?;
        return Ok(json!({
            "moderation_action_id": action.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": true,
        }));
    }

    let blockers = live_moderation_action_blockers(config, pool, &action).await?;
    if !blockers.is_empty() {
        let updated = tjarvis_db::update_moderation_action_status(
            pool,
            action.id,
            "blocked",
            false,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "blockers": blockers.clone(),
                "note": "live moderation worker blocked before Discord request"
            }),
        )
        .await?;
        return Ok(json!({
            "moderation_action_id": action.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": false,
            "blockers": blockers,
        }));
    }

    match action.action_kind.as_str() {
        "warn" => {
            let warning_id = tjarvis_db::record_warning_for_moderation_action(
                pool,
                &action,
                action.reason.as_deref(),
            )
            .await?;
            let updated = tjarvis_db::update_moderation_action_status(
                pool,
                action.id,
                "warned",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "warning_id": warning_id,
                    "note": "moderation warning recorded locally; no Discord request was required"
                }),
            )
            .await?;
            Ok(json!({
                "moderation_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
                "warning_id": warning_id,
            }))
        }
        "timeout" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("moderation timeout requires guild_id")?;
            let target_user_id = action
                .target_user_id
                .as_deref()
                .context("moderation timeout requires target_user_id")?;
            let duration = moderation_timeout_duration(&action)?;
            let until = Utc::now() + duration;
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            match client
                .timeout_guild_member(guild_id, target_user_id, until)
                .await
            {
                Ok(()) => {
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "sent",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "timeout_guild_member",
                            "target_user_id": target_user_id,
                            "until": until,
                            "duration_seconds": duration.num_seconds()
                        }),
                    )
                    .await?;
                    Ok(json!({
                        "moderation_action_id": action.id,
                        "status": "sent",
                        "dry_run": false,
                        "discord_action": "timeout_guild_member",
                    }))
                }
                Err(error) => {
                    let error_string = error.to_string();
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "failed",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "timeout_guild_member",
                            "target_user_id": target_user_id,
                            "error": error_string.as_str()
                        }),
                    )
                    .await?;
                    bail!(error_string)
                }
            }
        }
        "kick" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("moderation kick requires guild_id")?;
            let target_user_id = action
                .target_user_id
                .as_deref()
                .context("moderation kick requires target_user_id")?;
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            match client.kick_guild_member(guild_id, target_user_id).await {
                Ok(()) => {
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "sent",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "kick_guild_member",
                            "target_user_id": target_user_id
                        }),
                    )
                    .await?;
                    Ok(json!({
                        "moderation_action_id": action.id,
                        "status": "sent",
                        "dry_run": false,
                        "discord_action": "kick_guild_member",
                    }))
                }
                Err(error) => {
                    let error_string = error.to_string();
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "failed",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "kick_guild_member",
                            "target_user_id": target_user_id,
                            "error": error_string.as_str()
                        }),
                    )
                    .await?;
                    bail!(error_string)
                }
            }
        }
        "ban" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("moderation ban requires guild_id")?;
            let target_user_id = action
                .target_user_id
                .as_deref()
                .context("moderation ban requires target_user_id")?;
            let delete_message_seconds = moderation_ban_delete_message_seconds(&action)?;
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            match client
                .ban_guild_user(guild_id, target_user_id, delete_message_seconds)
                .await
            {
                Ok(()) => {
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "sent",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "ban_guild_user",
                            "target_user_id": target_user_id,
                            "delete_message_seconds": delete_message_seconds
                        }),
                    )
                    .await?;
                    Ok(json!({
                        "moderation_action_id": action.id,
                        "status": "sent",
                        "dry_run": false,
                        "discord_action": "ban_guild_user",
                    }))
                }
                Err(error) => {
                    let error_string = error.to_string();
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "failed",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "ban_guild_user",
                            "target_user_id": target_user_id,
                            "error": error_string.as_str()
                        }),
                    )
                    .await?;
                    bail!(error_string)
                }
            }
        }
        "unban" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("moderation unban requires guild_id")?;
            let target_user_id = action
                .target_user_id
                .as_deref()
                .context("moderation unban requires target_user_id")?;
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            match client.unban_guild_user(guild_id, target_user_id).await {
                Ok(()) => {
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "sent",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "unban_guild_user",
                            "target_user_id": target_user_id
                        }),
                    )
                    .await?;
                    Ok(json!({
                        "moderation_action_id": action.id,
                        "status": "sent",
                        "dry_run": false,
                        "discord_action": "unban_guild_user",
                    }))
                }
                Err(error) => {
                    let error_string = error.to_string();
                    tjarvis_db::update_moderation_action_status(
                        pool,
                        action.id,
                        "failed",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "unban_guild_user",
                            "target_user_id": target_user_id,
                            "error": error_string.as_str()
                        }),
                    )
                    .await?;
                    bail!(error_string)
                }
            }
        }
        other => {
            let error = format!("moderation live action {other} is not implemented yet");
            let updated = tjarvis_db::update_moderation_action_status(
                pool,
                action.id,
                "blocked",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "blockers": [error.clone()]
                }),
            )
            .await?;
            Ok(json!({
                "moderation_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
                "blockers": [error],
            }))
        }
    }
}

fn parse_moderation_action_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("action_id")
        .and_then(Value::as_str)
        .context("moderation.action.execute payload requires action_id")?
        .parse::<Uuid>()
        .context("moderation.action.execute action_id must be a UUID")
}

async fn live_moderation_action_blockers(
    config: &AppConfig,
    pool: &PgPool,
    action: &tjarvis_db::ModerationActionExecutionRecord,
) -> Result<Vec<String>> {
    let mut blockers = Vec::new();

    let Some(guild_id) = action.guild_id.as_deref() else {
        blockers.push("moderation action has no guild_id".to_owned());
        return Ok(blockers);
    };
    if let Some(blocker) =
        guild_write_blocker(config, pool, guild_id, tjarvis_moderation::MODULE_KEY).await?
    {
        blockers.push(blocker);
        return Ok(blockers);
    }

    if action.target_user_id.as_deref().is_none() {
        blockers.push("moderation action has no target_user_id".to_owned());
        return Ok(blockers);
    }

    match action.action_kind.as_str() {
        "warn" => {}
        "timeout" => {
            if let Err(error) = moderation_timeout_duration(action) {
                blockers.push(error.to_string());
                return Ok(blockers);
            }
            blockers.extend(
                live_moderation_member_blockers(
                    config,
                    guild_id,
                    action.target_user_id.as_deref(),
                    PERMISSION_MODERATE_MEMBERS,
                    "Moderate Members",
                )
                .await?,
            );
        }
        "kick" => {
            blockers.extend(
                live_moderation_member_blockers(
                    config,
                    guild_id,
                    action.target_user_id.as_deref(),
                    PERMISSION_KICK_MEMBERS,
                    "Kick Members",
                )
                .await?,
            );
        }
        "ban" => {
            if let Err(error) = moderation_ban_delete_message_seconds(action) {
                blockers.push(error.to_string());
                return Ok(blockers);
            }
            blockers.extend(
                live_moderation_member_blockers(
                    config,
                    guild_id,
                    action.target_user_id.as_deref(),
                    PERMISSION_BAN_MEMBERS,
                    "Ban Members",
                )
                .await?,
            );
        }
        "unban" => {
            blockers.extend(
                live_moderation_guild_permission_blockers(
                    config,
                    guild_id,
                    PERMISSION_BAN_MEMBERS,
                    "Ban Members",
                )
                .await?,
            );
        }
        other => blockers.push(format!(
            "moderation live action {other} is not implemented yet"
        )),
    }

    Ok(blockers)
}

async fn live_moderation_member_blockers(
    config: &AppConfig,
    guild_id: &str,
    target_user_id: Option<&str>,
    required_permission: u64,
    required_permission_name: &str,
) -> Result<Vec<String>> {
    let mut blockers = Vec::new();
    let Some(target_user_id) = target_user_id else {
        return Ok(blockers);
    };
    if config.discord.token.is_none() {
        blockers.push("DISCORD_TOKEN is not configured".to_owned());
        return Ok(blockers);
    }

    let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
    let bot_user_id = client.current_user_id().await?;
    let bot_role_ids = client
        .guild_member_roles(guild_id, &bot_user_id)
        .await
        .context("failed to fetch bot member roles for moderation preflight")?;
    let target_role_ids = match client.guild_member_roles(guild_id, target_user_id).await {
        Ok(role_ids) => role_ids,
        Err(error) => {
            blockers.push(format!(
                "failed to fetch target member roles for moderation preflight: {error}"
            ));
            return Ok(blockers);
        }
    };
    let guild_roles = client
        .guild_roles(guild_id)
        .await
        .context("failed to fetch guild roles for moderation preflight")?;
    blockers.extend(moderation_preflight_blockers(
        guild_id,
        &bot_role_ids,
        Some(&target_role_ids),
        &guild_roles,
        required_permission,
        required_permission_name,
    ));

    Ok(blockers)
}

async fn live_moderation_guild_permission_blockers(
    config: &AppConfig,
    guild_id: &str,
    required_permission: u64,
    required_permission_name: &str,
) -> Result<Vec<String>> {
    let mut blockers = Vec::new();
    if config.discord.token.is_none() {
        blockers.push("DISCORD_TOKEN is not configured".to_owned());
        return Ok(blockers);
    }

    let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
    let bot_user_id = client.current_user_id().await?;
    let bot_role_ids = client
        .guild_member_roles(guild_id, &bot_user_id)
        .await
        .context("failed to fetch bot member roles for moderation preflight")?;
    let guild_roles = client
        .guild_roles(guild_id)
        .await
        .context("failed to fetch guild roles for moderation preflight")?;
    blockers.extend(moderation_preflight_blockers(
        guild_id,
        &bot_role_ids,
        None,
        &guild_roles,
        required_permission,
        required_permission_name,
    ));

    Ok(blockers)
}

fn moderation_timeout_duration(
    action: &tjarvis_db::ModerationActionExecutionRecord,
) -> Result<ChronoDuration> {
    timeout_duration_seconds(&action.result["metadata"]).map(ChronoDuration::seconds)
}

fn timeout_duration_seconds(metadata: &Value) -> Result<i64> {
    let seconds = duration_seconds(
        metadata,
        &[
            ("duration_seconds", 1),
            ("timeout_seconds", 1),
            ("seconds", 1),
            ("duration_minutes", 60),
            ("timeout_minutes", 60),
            ("minutes", 60),
            ("duration_hours", 3600),
            ("timeout_hours", 3600),
            ("hours", 3600),
        ],
    )?
    .context("timeout action requires metadata.duration_seconds")?;
    if seconds <= 0 {
        bail!("timeout duration must be greater than zero seconds");
    }
    let max_seconds = 28 * 24 * 60 * 60;
    if seconds > max_seconds {
        bail!("timeout duration cannot exceed 28 days");
    }
    Ok(seconds)
}

fn moderation_ban_delete_message_seconds(
    action: &tjarvis_db::ModerationActionExecutionRecord,
) -> Result<Option<u32>> {
    let seconds = duration_seconds(
        &action.result["metadata"],
        &[
            ("delete_message_seconds", 1),
            ("message_delete_seconds", 1),
            ("delete_message_minutes", 60),
            ("message_delete_minutes", 60),
            ("delete_message_hours", 3600),
            ("message_delete_hours", 3600),
            ("delete_message_days", 86_400),
            ("message_delete_days", 86_400),
        ],
    )?;
    let Some(seconds) = seconds else {
        return Ok(None);
    };
    if seconds < 0 {
        bail!("ban delete-message duration cannot be negative");
    }
    let max_seconds = 7 * 24 * 60 * 60;
    if seconds > max_seconds {
        bail!("ban delete-message duration cannot exceed 7 days");
    }
    Ok(Some(seconds as u32))
}

fn duration_seconds(metadata: &Value, fields: &[(&str, i64)]) -> Result<Option<i64>> {
    for &(field, multiplier) in fields {
        if let Some(value) = metadata.get(field).filter(|value| !value.is_null()) {
            let seconds = value
                .as_i64()
                .and_then(|duration| duration.checked_mul(multiplier))
                .with_context(|| format!("{field} must be an integer within the duration range"))?;
            return Ok(Some(seconds));
        }
    }
    Ok(None)
}

async fn process_automod_action(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
) -> Result<Value> {
    let action_id = parse_automod_action_id(&job.payload)?;
    let Some(action) = tjarvis_db::get_automod_action_execution(pool, action_id).await? else {
        bail!("automod action {action_id} no longer exists");
    };

    if !matches!(action.status.as_str(), "queued" | "retrying") {
        return Ok(json!({
            "automod_action_id": action.id,
            "status": "skipped",
            "reason": format!("status is {}", action.status),
        }));
    }

    if action.dry_run {
        let updated = tjarvis_db::update_automod_action_status(
            pool,
            action.id,
            "dry_run",
            true,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "note": "test mode automod action; no Discord request was sent"
            }),
        )
        .await?;
        return Ok(json!({
            "automod_action_id": action.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": true,
        }));
    }

    let blockers = live_automod_action_blockers(config, pool, &action).await?;
    if !blockers.is_empty() {
        let updated = tjarvis_db::update_automod_action_status(
            pool,
            action.id,
            "blocked",
            false,
            json!({
                "job_id": job.id,
                "processed_at": Utc::now(),
                "blockers": blockers.clone(),
                "note": "live automod worker blocked before Discord request"
            }),
        )
        .await?;
        return Ok(json!({
            "automod_action_id": action.id,
            "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
            "dry_run": false,
            "blockers": blockers,
        }));
    }

    match action.action_kind.as_str() {
        "log" => {
            let updated = tjarvis_db::update_automod_action_status(
                pool,
                action.id,
                "logged",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "note": "automod log action recorded; no Discord write was required"
                }),
            )
            .await?;
            Ok(json!({
                "automod_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
            }))
        }
        "delete" => {
            let channel_id = action
                .channel_id
                .as_deref()
                .context("automod delete requires channel_id")?;
            let message_id = action
                .message_id
                .as_deref()
                .context("automod delete requires message_id")?;
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            match client.delete_channel_message(channel_id, message_id).await {
                Ok(()) => {
                    tjarvis_db::update_automod_action_status(
                        pool,
                        action.id,
                        "sent",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "delete_channel_message",
                            "channel_id": channel_id,
                            "message_id": message_id
                        }),
                    )
                    .await?;
                    Ok(json!({
                        "automod_action_id": action.id,
                        "status": "sent",
                        "dry_run": false,
                        "discord_action": "delete_channel_message",
                    }))
                }
                Err(error) => {
                    let error_string = error.to_string();
                    tjarvis_db::update_automod_action_status(
                        pool,
                        action.id,
                        "failed",
                        false,
                        json!({
                            "job_id": job.id,
                            "processed_at": Utc::now(),
                            "discord_action": "delete_channel_message",
                            "channel_id": channel_id,
                            "message_id": message_id,
                            "error": error_string.as_str()
                        }),
                    )
                    .await?;
                    bail!(error_string)
                }
            }
        }
        "warn" | "timeout" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("automod moderation materialization requires guild_id")?;
            let target_user_id = action
                .user_id
                .as_deref()
                .context("automod moderation materialization requires user_id")?;
            let moderation_kind = tjarvis_moderation::ActionKind::parse(&action.action_kind)?;
            let reason = automod_action_reason(&action);
            let metadata = automod_moderation_metadata(&action);
            let moderation_plan =
                tjarvis_moderation::plan_action(moderation_kind, reason.clone(), metadata, false);
            let moderation_case_kind = format!("automod_{}", action.action_kind);
            let materialization = tjarvis_db::materialize_automod_moderation_action(
                pool,
                tjarvis_db::AutomodModerationActionDraft {
                    automod_action_id: action.id,
                    guild_id,
                    target_user_id,
                    moderation_case_kind: &moderation_case_kind,
                    moderation_action_kind: moderation_plan.action_kind.as_str(),
                    reason: reason.as_deref(),
                    case_metadata: automod_case_metadata(&action),
                    action_result: moderation_plan.result.clone(),
                },
            )
            .await?;
            let updated = tjarvis_db::update_automod_action_status(
                pool,
                action.id,
                "materialized",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "moderation_case_id": materialization.moderation_case_id,
                    "moderation_action_id": materialization.moderation_action_id,
                    "moderation_action_job_id": materialization.moderation_action_job_id,
                    "reused": materialization.reused,
                    "note": "automod action materialized into the moderation executor"
                }),
            )
            .await?;
            Ok(json!({
                "automod_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
                "moderation_case_id": materialization.moderation_case_id,
                "moderation_action_id": materialization.moderation_action_id,
                "moderation_action_job_id": materialization.moderation_action_job_id,
                "reused": materialization.reused,
            }))
        }
        "escalate" => {
            let guild_id = action
                .guild_id
                .as_deref()
                .context("automod escalation materialization requires guild_id")?;
            let target_user_id = action
                .user_id
                .as_deref()
                .context("automod escalation materialization requires user_id")?;
            let reason = automod_action_reason(&action);
            let level = automod_escalation_level(&action)?;
            let materialization = tjarvis_db::materialize_automod_escalation(
                pool,
                tjarvis_db::AutomodEscalationDraft {
                    automod_action_id: action.id,
                    guild_id,
                    target_user_id,
                    level,
                    reason: reason.as_deref(),
                    case_metadata: automod_case_metadata(&action),
                },
            )
            .await?;
            let updated = tjarvis_db::update_automod_action_status(
                pool,
                action.id,
                "escalated",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "moderation_case_id": materialization.moderation_case_id,
                    "automod_escalation_id": materialization.escalation_id,
                    "escalation_level": level,
                    "reused": materialization.reused,
                    "note": "automod escalation materialized into a moderation case"
                }),
            )
            .await?;
            Ok(json!({
                "automod_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
                "moderation_case_id": materialization.moderation_case_id,
                "automod_escalation_id": materialization.escalation_id,
                "escalation_level": level,
                "reused": materialization.reused,
            }))
        }
        other => {
            let error = format!("automod live action {other} is not implemented yet");
            let updated = tjarvis_db::update_automod_action_status(
                pool,
                action.id,
                "blocked",
                false,
                json!({
                    "job_id": job.id,
                    "processed_at": Utc::now(),
                    "blockers": [error.clone()]
                }),
            )
            .await?;
            Ok(json!({
                "automod_action_id": action.id,
                "status": updated.as_ref().map(|record| record.status.as_str()).unwrap_or("missing"),
                "dry_run": false,
                "blockers": [error],
            }))
        }
    }
}

fn parse_automod_action_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("action_id")
        .and_then(Value::as_str)
        .context("automod.action.execute payload requires action_id")?
        .parse::<Uuid>()
        .context("automod.action.execute action_id must be a UUID")
}

async fn live_automod_action_blockers(
    config: &AppConfig,
    pool: &PgPool,
    action: &tjarvis_db::AutomodActionExecutionRecord,
) -> Result<Vec<String>> {
    let mut blockers = Vec::new();

    let Some(guild_id) = action.guild_id.as_deref() else {
        blockers.push("automod action has no guild_id".to_owned());
        return Ok(blockers);
    };
    if let Some(blocker) = guild_write_blocker(config, pool, guild_id, "automod").await? {
        blockers.push(blocker);
        return Ok(blockers);
    }

    match action.action_kind.as_str() {
        "log" => {}
        "delete" => {
            if config.discord.token.is_none() {
                blockers.push("DISCORD_TOKEN is not configured".to_owned());
            }
            let Some(channel_id) = action.channel_id.as_deref() else {
                blockers.push("automod delete action has no channel_id".to_owned());
                return Ok(blockers);
            };
            if action.message_id.as_deref().is_none() {
                blockers.push("automod delete action has no message_id".to_owned());
            }
            match tjarvis_db::get_discord_channel_cache(pool, guild_id, channel_id).await? {
                Some(channel) if channel.bot_can_manage_messages => {}
                Some(_) => blockers
                    .push("bot is missing Manage Messages in the cached source channel".to_owned()),
                None => blockers.push(
                    "source channel is not present in the Discord channel cache; sync channels first"
                        .to_owned(),
                ),
            }
        }
        "warn" | "escalate" => {
            if action.user_id.as_deref().is_none() {
                blockers.push(format!(
                    "automod {} action has no user_id",
                    action.action_kind
                ));
            }
            if action.action_kind == "escalate" {
                if let Err(error) = automod_escalation_level(action) {
                    blockers.push(error.to_string());
                }
            }
        }
        "timeout" => {
            if action.user_id.as_deref().is_none() {
                blockers.push("automod timeout action has no user_id".to_owned());
            }
            if let Err(error) = timeout_duration_seconds(&automod_moderation_metadata(action)) {
                blockers.push(error.to_string());
            }
        }
        other => blockers.push(format!(
            "automod live action {other} is not implemented yet"
        )),
    }

    Ok(blockers)
}

fn automod_action_reason(action: &tjarvis_db::AutomodActionExecutionRecord) -> Option<String> {
    json_string_field(&action.result, &["reason"])
        .or_else(|| json_string_field(&action.detection, &["reason"]))
}

fn automod_moderation_metadata(action: &tjarvis_db::AutomodActionExecutionRecord) -> Value {
    let mut metadata = serde_json::Map::new();
    metadata.insert("source".to_owned(), json!("automod"));
    metadata.insert("automod_action_id".to_owned(), json!(action.id.to_string()));
    if let Some(detection_id) = action.automod_detection_id {
        metadata.insert(
            "automod_detection_id".to_owned(),
            json!(detection_id.to_string()),
        );
    }
    if let Some(channel_id) = action.channel_id.as_deref() {
        metadata.insert("channel_id".to_owned(), json!(channel_id));
    }
    if let Some(message_id) = action.message_id.as_deref() {
        metadata.insert("message_id".to_owned(), json!(message_id));
    }
    merge_json_object(&mut metadata, action.result.get("metadata"));
    merge_json_object(&mut metadata, action.detection.get("action_metadata"));
    Value::Object(metadata)
}

fn automod_case_metadata(action: &tjarvis_db::AutomodActionExecutionRecord) -> Value {
    let mut metadata = serde_json::Map::new();
    metadata.insert("source".to_owned(), json!("automod"));
    metadata.insert("automod_action_id".to_owned(), json!(action.id.to_string()));
    if let Some(detection_id) = action.automod_detection_id {
        metadata.insert(
            "automod_detection_id".to_owned(),
            json!(detection_id.to_string()),
        );
    }
    if let Some(channel_id) = action.channel_id.as_deref() {
        metadata.insert("channel_id".to_owned(), json!(channel_id));
    }
    if let Some(message_id) = action.message_id.as_deref() {
        metadata.insert("message_id".to_owned(), json!(message_id));
    }
    if let Some(user_id) = action.user_id.as_deref() {
        metadata.insert("target_user_id".to_owned(), json!(user_id));
    }
    if let Some(rule_kind) = json_string_field(&action.detection, &["rule_kind"]) {
        metadata.insert("rule_kind".to_owned(), json!(rule_kind));
    }
    if let Some(score) = action.result.get("score").and_then(Value::as_f64) {
        metadata.insert("score".to_owned(), json!(score));
    }
    Value::Object(metadata)
}

fn automod_escalation_level(action: &tjarvis_db::AutomodActionExecutionRecord) -> Result<i32> {
    let metadata = automod_moderation_metadata(action);
    let Some(level) = metadata
        .get("escalation_level")
        .or_else(|| metadata.get("level"))
        .filter(|level| !level.is_null())
    else {
        return Ok(1);
    };
    level
        .as_i64()
        .and_then(|level| i32::try_from(level).ok())
        .context("escalation level must be a 32-bit integer")
}

fn merge_json_object(target: &mut serde_json::Map<String, Value>, value: Option<&Value>) {
    if let Some(Value::Object(object)) = value {
        for (key, value) in object {
            target.insert(key.clone(), value.clone());
        }
    }
}

fn json_string_field(value: &Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        value
            .get(*name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

async fn live_autorole_blockers(
    config: &AppConfig,
    pool: &PgPool,
    assignment: &tjarvis_db::AutoroleAssignmentRecord,
) -> Result<Vec<String>> {
    live_role_assignment_blockers(
        config,
        pool,
        &assignment.guild_id,
        &assignment.role_id,
        "onboarding",
    )
    .await
}

async fn live_role_assignment_blockers(
    config: &AppConfig,
    pool: &PgPool,
    guild_id: &str,
    role_id: &str,
    module_key: &str,
) -> Result<Vec<String>> {
    let mut blockers = Vec::new();
    if config.discord.token.is_none() {
        blockers.push("DISCORD_TOKEN is not configured".to_owned());
    }
    blockers.extend(guild_write_blocker(config, pool, guild_id, module_key).await?);
    if !blockers.is_empty() {
        return Ok(blockers);
    }

    let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
    let bot_user_id = client.current_user_id().await?;
    let bot_role_ids = client
        .guild_member_roles(guild_id, &bot_user_id)
        .await
        .with_context(|| format!("failed to fetch bot member roles for {module_key} preflight"))?;
    let guild_roles = client
        .guild_roles(guild_id)
        .await
        .with_context(|| format!("failed to fetch guild roles for {module_key} preflight"))?;
    blockers.extend(autorole_role_preflight_blockers(
        guild_id,
        role_id,
        &bot_role_ids,
        &guild_roles,
    ));

    Ok(blockers)
}

fn autorole_role_preflight_blockers(
    guild_id: &str,
    target_role_id: &str,
    bot_role_ids: &[String],
    guild_roles: &[tjarvis_discord::DiscordRoleSummary],
) -> Vec<String> {
    let mut blockers = Vec::new();
    if target_role_id == guild_id {
        blockers.push("cannot assign the @everyone role".to_owned());
    }

    let mut bot_permissions = 0_u64;
    let mut bot_highest_position: Option<i32> = None;
    let mut target_position = None;
    let mut target_known = false;

    for role in guild_roles {
        let permissions = role
            .permissions
            .as_deref()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or_default();
        if role.role_id == guild_id || bot_role_ids.iter().any(|role_id| role_id == &role.role_id) {
            bot_permissions |= permissions;
            if role.role_id != guild_id {
                if let Some(position) = role.position {
                    bot_highest_position = Some(
                        bot_highest_position.map_or(position, |current| current.max(position)),
                    );
                }
            }
        }
        if role.role_id == target_role_id {
            target_known = true;
            target_position = role.position;
        }
    }

    if !target_known {
        blockers.push("target role is not present in the current Discord role list".to_owned());
    } else if target_position.is_none() {
        blockers.push("target role has no known hierarchy position".to_owned());
    }
    if (bot_permissions & PERMISSION_ADMINISTRATOR) == 0
        && (bot_permissions & PERMISSION_MANAGE_ROLES) == 0
    {
        blockers.push("bot role is missing Manage Roles permission".to_owned());
    }
    match (bot_highest_position, target_position) {
        (Some(bot_position), Some(target_position)) if bot_position > target_position => {}
        (Some(_), Some(_)) => {
            blockers.push("bot highest role must be above the target role".to_owned());
        }
        (None, Some(_)) => {
            blockers.push("bot has no assignable role hierarchy position".to_owned());
        }
        _ => {}
    }

    blockers
}

fn moderation_preflight_blockers(
    guild_id: &str,
    bot_role_ids: &[String],
    target_role_ids: Option<&[String]>,
    guild_roles: &[tjarvis_discord::DiscordRoleSummary],
    required_permission: u64,
    required_permission_name: &str,
) -> Vec<String> {
    let mut blockers = Vec::new();
    let mut bot_permissions = 0_u64;
    let mut bot_highest_position: Option<i32> = None;

    for role in guild_roles {
        let permissions = role
            .permissions
            .as_deref()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or_default();
        if role.role_id == guild_id || bot_role_ids.iter().any(|role_id| role_id == &role.role_id) {
            bot_permissions |= permissions;
            if role.role_id != guild_id {
                if let Some(position) = role.position {
                    bot_highest_position = Some(
                        bot_highest_position.map_or(position, |current| current.max(position)),
                    );
                }
            }
        }
    }

    if (bot_permissions & PERMISSION_ADMINISTRATOR) == 0
        && (bot_permissions & required_permission) == 0
    {
        blockers.push(format!(
            "bot role is missing {required_permission_name} permission"
        ));
    }

    // Unban only needs the guild permission. A member with no custom roles still
    // requires a verified bot role above @everyone.
    let Some(target_role_ids) = target_role_ids else {
        return blockers;
    };
    let mut target_highest_position = 0;
    for id in target_role_ids {
        let Some(position) = guild_roles
            .iter()
            .find(|role| &role.role_id == id)
            .and_then(|role| role.position)
        else {
            blockers.push("target member role hierarchy is incomplete".to_owned());
            return blockers;
        };
        target_highest_position = target_highest_position.max(position);
    }

    match bot_highest_position {
        Some(bot_position) if bot_position > target_highest_position => {}
        Some(_) => blockers.push("bot highest role must be above the target member".to_owned()),
        None => blockers.push("bot has no moderation role hierarchy position".to_owned()),
    }

    blockers
}

async fn process_event_source_ingest(pool: &PgPool, job: &tjarvis_db::ClaimedJob) -> Result<Value> {
    let source_id = parse_source_id(&job.payload)?;
    let Some(source) = tjarvis_db::get_event_source(pool, source_id).await? else {
        bail!("event source {source_id} no longer exists");
    };

    if !source.enabled {
        let run_id = tjarvis_db::record_event_source_run(
            pool,
            source.id,
            "skipped",
            Some("source disabled"),
        )
        .await?;
        return Ok(json!({
            "source_id": source.id,
            "run_id": run_id,
            "status": "skipped",
            "reason": "source disabled",
        }));
    }

    let actor_user_id = job
        .payload
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let payload = match load_event_source_payload(&source).await {
        Ok(payload) => payload,
        Err(error) => {
            let error_string = error.to_string();
            let _ = tjarvis_db::record_event_source_run(
                pool,
                source.id,
                "failed",
                Some(error_string.as_str()),
            )
            .await;
            bail!(error_string);
        }
    };
    let kind = match tjarvis_events::EventSourceKind::parse(&source.source_kind) {
        Ok(kind) => kind,
        Err(error) => {
            let error_string = error.to_string();
            let _ = tjarvis_db::record_event_source_run(
                pool,
                source.id,
                "failed",
                Some(error_string.as_str()),
            )
            .await;
            bail!(error_string);
        }
    };
    let events = match tjarvis_events::parse_events(kind, &payload) {
        Ok(events) => events,
        Err(error) => {
            let error_string = error.to_string();
            let _ = tjarvis_db::record_event_source_run(
                pool,
                source.id,
                "failed",
                Some(error_string.as_str()),
            )
            .await;
            bail!(error_string);
        }
    };
    let drafts = events.into_iter().map(event_draft).collect::<Vec<_>>();

    match tjarvis_db::insert_events_from_source(pool, &source, &drafts, actor_user_id).await {
        Ok((run_id, records)) => Ok(json!({
            "source_id": source.id,
            "run_id": run_id,
            "status": "succeeded",
            "count": records.len(),
        })),
        Err(error) => {
            let error_string = error.to_string();
            let _ = tjarvis_db::record_event_source_run(
                pool,
                source.id,
                "failed",
                Some(error_string.as_str()),
            )
            .await;
            bail!(error_string)
        }
    }
}

fn parse_source_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("source_id")
        .and_then(Value::as_str)
        .context("events.source.ingest payload requires source_id")?
        .parse::<Uuid>()
        .context("events.source.ingest source_id must be a UUID")
}

async fn load_event_source_payload(source: &tjarvis_db::EventSourceRecord) -> Result<String> {
    if let Some(payload) = config_string(&source.config, &["payload", "feed_payload"]) {
        return Ok(payload);
    }

    let url = config_string(&source.config, &["url", "feed_url"])
        .context("event source config requires payload, feed_payload, url, or feed_url")?;
    let parsed = Url::parse(&url).context("event source url is invalid")?;
    match parsed.scheme() {
        "http" | "https" => {}
        scheme => bail!("event source url scheme must be http or https, not {scheme}"),
    }

    let response = reqwest::Client::builder()
        .user_agent("tjarvis-v3/0.1")
        .timeout(Duration::from_secs(20))
        .build()
        .context("failed to build event feed HTTP client")?
        .get(parsed)
        .send()
        .await
        .context("failed to fetch event feed")?;
    let status = response.status();
    if !status.is_success() {
        bail!("event feed returned HTTP status {status}");
    }

    response
        .text()
        .await
        .context("failed to read event feed body")
}

fn config_string(config: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        config
            .get(*key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

fn event_draft(event: tjarvis_events::NormalizedEvent) -> tjarvis_db::EventDraft {
    tjarvis_db::EventDraft {
        external_id: event.external_id,
        title: event.title,
        description: event.description,
        starts_at: event.starts_at,
        ends_at: event.ends_at,
        location: event.location,
        metadata: event.metadata,
    }
}

fn webhook_job_is_current(status: &str, response: &Value, job_id: Uuid) -> bool {
    let owner = match status {
        // Scheduled deliveries are created alongside their job without queue metadata.
        "queued" => match response.get("queued_job_id") {
            Some(owner) => owner,
            None => return true,
        },
        "failed" if response["terminal"] != true => &response["job_id"],
        _ => return false,
    };
    owner.as_str().and_then(|id| id.parse::<Uuid>().ok()) == Some(job_id)
}

async fn process_webhook_delivery(
    config: &AppConfig,
    pool: &PgPool,
    job: &tjarvis_db::ClaimedJob,
    make_client: impl FnOnce(secrecy::SecretString) -> Result<tjarvis_webhooks::DiscordWebhookClient>,
) -> Result<Value> {
    let delivery_id = parse_delivery_id(&job.payload)?;
    let Some(delivery) = tjarvis_db::get_webhook_delivery_private(pool, delivery_id).await? else {
        bail!("webhook delivery {delivery_id} no longer exists");
    };
    if delivery.status == "sending"
        && metadata_uuid(&delivery.response_metadata, "job_id") == Some(job.id)
        && delivery.response_metadata["attempt"]
            .as_i64()
            .is_some_and(|attempt| attempt < i64::from(job.attempts))
    {
        let reason = "Previous webhook POST has no confirmed receipt. Check the destination before retrying.";
        mark_delivery_terminal(
            pool,
            delivery.id,
            "failed",
            false,
            job,
            json!({"operation":"send","reconciliation_required":true}),
            Some(reason),
        )
        .await?;
        return Ok(
            json!({"delivery_id":delivery.id,"status":"failed","reconciliation_required":true}),
        );
    }
    if !webhook_job_is_current(&delivery.status, &delivery.response_metadata, job.id) {
        return Ok(json!({
            "delivery_id": delivery.id,
            "status": "skipped",
            "reason": "receipt is terminal or belongs to another job",
        }));
    }

    let payload = match delivery_payload(&delivery) {
        Ok(payload) => payload,
        Err(error) => {
            let error = error.to_string();
            mark_delivery_terminal(
                pool,
                delivery.id,
                "blocked",
                delivery.dry_run,
                job,
                json!({ "blocked_reason": error }),
                Some(&error),
            )
            .await?;
            return Ok(json!({
                "delivery_id": delivery.id,
                "status": "blocked",
                "error": error,
            }));
        }
    };

    let broad_ping_detected = payload.contains_broad_ping();
    let requested_write_mode = match delivery.guild_id.as_deref() {
        Some(guild_id) => requested_write_mode(pool, guild_id).await?,
        None => None,
    };
    let mut blockers = webhook_write_blockers(config, requested_write_mode.as_deref());
    if let Some(id) = metadata_uuid(&delivery.request_metadata, "scheduled_announcement_id") {
        if !tjarvis_db::scheduled_series_active(pool, id).await? {
            blockers.push("event series is paused".to_owned());
        }
    }
    let operation = webhook_delivery_operation(&delivery.request_metadata);
    if !delivery.dry_run && blockers.is_empty() {
        let guild = delivery.guild_id.as_deref();
        blockers.extend(module_blocker(pool, guild, &delivery.module_key).await?);
        if delivery.module_key != tjarvis_webhooks::MODULE_KEY && blockers.is_empty() {
            blockers.extend(module_blocker(pool, guild, tjarvis_webhooks::MODULE_KEY).await?);
        }
        if delivery.module_key == "roles" && blockers.is_empty() {
            let panel = match metadata_uuid(&delivery.request_metadata, "role_panel_id") {
                Some(id) => tjarvis_db::get_role_panel(pool, id).await?,
                None => None,
            };
            let target = delivery.request_metadata["target_discord_message_id"]
                .as_str()
                .filter(|id| !id.trim().is_empty());
            if !panel.is_some_and(|panel| {
                panel.enabled
                    && Some(panel.guild_id.as_str()) == guild
                    && panel.channel_id.is_some()
                    && panel.channel_id == delivery.channel_id
                    && panel
                        .message_id
                        .as_deref()
                        .filter(|id| !id.trim().is_empty())
                        == target
                    && (operation == "edit") == target.is_some()
            }) {
                blockers.push("role panel was paused, removed or retargeted".to_owned());
            }
        }
    }
    if delivery.dry_run || !blockers.is_empty() {
        let response_metadata = json!({
            "job_id": job.id,
            "processed_at": Utc::now(),
            "requested_write_mode": requested_write_mode,
            "blockers": blockers,
            "broad_ping_detected": broad_ping_detected,
            "operation": operation,
            "note": "test mode worker; no Discord webhook request was sent"
        });
        tjarvis_db::update_webhook_delivery_status(
            pool,
            delivery.id,
            tjarvis_db::WebhookDeliveryStatusUpdate {
                status: "dry_run",
                dry_run: true,
                discord_message_id: None,
                response_metadata,
                error: None,
            },
        )
        .await?;
        materialize_translation_delivery_status(pool, delivery.id, "dry_run", true, None, None)
            .await;
        materialize_event_post_delivery_status(pool, delivery.id, "dry_run", true, None).await;
        materialize_event_reminder_delivery_status(pool, delivery.id, "dry_run", true, None).await;
        materialize_polls_delivery_status(pool, delivery.id, "dry_run", true, None, None).await;
        materialize_role_panel_delivery_status(pool, delivery.id, "dry_run", true, None).await;
        return Ok(json!({
            "delivery_id": delivery.id,
            "status": "dry_run",
            "blockers": blockers,
            "operation": operation,
        }));
    }

    if let Err(error) = tjarvis_webhooks::validate_content(&payload.content) {
        let error = error.to_string();
        mark_delivery_terminal(
            pool,
            delivery.id,
            "blocked",
            false,
            job,
            json!({ "blocked_reason": error }),
            Some(&error),
        )
        .await?;
        return Ok(json!({
            "delivery_id": delivery.id,
            "status": "blocked",
            "error": error,
        }));
    }
    if broad_ping_detected {
        let error = "live webhook worker refuses @everyone and @here".to_owned();
        mark_delivery_terminal(
            pool,
            delivery.id,
            "blocked",
            false,
            job,
            json!({ "blocked_reason": error }),
            Some(&error),
        )
        .await?;
        return Ok(json!({
            "delivery_id": delivery.id,
            "status": "blocked",
            "error": error,
        }));
    }

    let discord_webhook_id = match (
        delivery.webhook_status.as_deref(),
        delivery.webhook_discord_webhook_id.as_deref(),
    ) {
        (Some("active"), Some(id)) if !id.trim().is_empty() => id,
        _ => {
            let error = "delivery requires an active webhook for its guild and channel".to_owned();
            mark_delivery_terminal(
                pool,
                delivery.id,
                "blocked",
                false,
                job,
                json!({ "blocked_reason": error }),
                Some(&error),
            )
            .await?;
            return Ok(json!({
                "delivery_id": delivery.id,
                "status": "blocked",
                "error": error,
            }));
        }
    };
    let token_ciphertext = match delivery.webhook_token_ciphertext.as_deref() {
        Some(token_ciphertext) => token_ciphertext,
        None => {
            let error = "stored Discord webhook token is missing".to_owned();
            mark_delivery_terminal(
                pool,
                delivery.id,
                "blocked",
                false,
                job,
                json!({ "blocked_reason": error }),
                Some(&error),
            )
            .await?;
            return Ok(json!({
                "delivery_id": delivery.id,
                "status": "blocked",
                "error": error,
            }));
        }
    };

    let key = config
        .webhook_token_key
        .as_ref()
        .context("TJARVIS_WEBHOOK_TOKEN_KEY is not configured")?;
    let webhook_token = tjarvis_webhooks::WebhookTokenCipher::new(key)?.open(token_ciphertext)?;
    let bot_token = config
        .discord
        .token
        .clone()
        .context("DISCORD_TOKEN is not configured")?;
    let client = make_client(bot_token)?;

    let send_result = if operation == "edit" {
        let Some(target_message_id) = delivery
            .request_metadata
            .get("target_discord_message_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
        else {
            let error = "webhook edit delivery is missing target_discord_message_id".to_owned();
            mark_delivery_terminal(
                pool,
                delivery.id,
                "blocked",
                false,
                job,
                json!({ "blocked_reason": error }),
                Some(&error),
            )
            .await?;
            return Ok(json!({
                "delivery_id": delivery.id,
                "status": "blocked",
                "error": error,
            }));
        };
        client
            .edit_webhook_message(
                discord_webhook_id,
                &webhook_token,
                target_message_id,
                &payload,
            )
            .await
    } else {
        if !tjarvis_db::begin_webhook_post(pool, delivery.id, job).await? {
            return Ok(
                json!({"delivery_id": delivery.id, "status": "skipped", "reason":"already dispatched"}),
            );
        }
        client
            .send_webhook(discord_webhook_id, &webhook_token, &payload)
            .await
    };

    match send_result {
        Ok(message) => {
            tjarvis_db::update_webhook_delivery_status(
                pool,
                delivery.id,
                tjarvis_db::WebhookDeliveryStatusUpdate {
                    status: "sent",
                    dry_run: false,
                    discord_message_id: Some(message.message_id.as_str()),
                    response_metadata: json!({
                        "job_id": job.id,
                        "processed_at": Utc::now(),
                        "discord_message_id": message.message_id,
                        "operation": operation,
                    }),
                    error: None,
                },
            )
            .await?;
            materialize_translation_delivery_status(
                pool,
                delivery.id,
                "sent",
                false,
                Some(message.message_id.as_str()),
                None,
            )
            .await;
            materialize_event_post_delivery_status(
                pool,
                delivery.id,
                "sent",
                false,
                Some(message.message_id.as_str()),
            )
            .await;
            materialize_event_reminder_delivery_status(
                pool,
                delivery.id,
                "sent",
                false,
                Some(message.message_id.as_str()),
            )
            .await;
            materialize_polls_delivery_status(
                pool,
                delivery.id,
                "sent",
                false,
                Some(message.message_id.as_str()),
                None,
            )
            .await;
            materialize_role_panel_delivery_status(
                pool,
                delivery.id,
                "sent",
                false,
                Some(message.message_id.as_str()),
            )
            .await;
            Ok(json!({
                "delivery_id": delivery.id,
                "status": "sent",
                "operation": operation,
            }))
        }
        Err(error) => {
            let error_string = error.to_string();
            let http = error.downcast_ref::<reqwest::Error>();
            let status = http.and_then(reqwest::Error::status);
            let rejected = status.is_some_and(|code| {
                code.is_client_error()
                    && !matches!(
                        code,
                        reqwest::StatusCode::REQUEST_TIMEOUT
                            | reqwest::StatusCode::TOO_MANY_REQUESTS
                    )
            });
            // PATCH targets one existing message. A POST can already have
            // succeeded when the peer closes or sends an unreadable response.
            let retryable = status == Some(reqwest::StatusCode::TOO_MANY_REQUESTS)
                || http.is_some_and(reqwest::Error::is_connect)
                || (operation == "edit" && http.is_some() && !rejected);
            if !retryable {
                let uncertain = operation == "send" && http.is_some() && !rejected;
                let outcome = if uncertain { "failed" } else { "blocked" };
                let reason = if uncertain {
                    format!(
                        "{error_string}. Check the destination before retrying this webhook POST."
                    )
                } else {
                    error_string
                };
                mark_delivery_terminal(
                    pool,
                    delivery.id,
                    outcome,
                    false,
                    job,
                    json!({"operation":operation,"reconciliation_required":uncertain}),
                    Some(&reason),
                )
                .await?;
                return Ok(
                    json!({"delivery_id":delivery.id,"status":outcome,"reconciliation_required":uncertain}),
                );
            }
            tjarvis_db::update_webhook_delivery_status(
                pool,
                delivery.id,
                tjarvis_db::WebhookDeliveryStatusUpdate {
                    status: "failed",
                    dry_run: false,
                    discord_message_id: None,
                    response_metadata: json!({
                        "job_id": job.id,
                        "processed_at": Utc::now(),
                        "operation": operation,
                    }),
                    error: Some(error_string.as_str()),
                },
            )
            .await?;
            materialize_translation_delivery_status(
                pool,
                delivery.id,
                "failed",
                false,
                None,
                Some(error_string.as_str()),
            )
            .await;
            materialize_event_post_delivery_status(pool, delivery.id, "failed", false, None).await;
            materialize_event_reminder_delivery_status(pool, delivery.id, "failed", false, None)
                .await;
            materialize_polls_delivery_status(
                pool,
                delivery.id,
                "failed",
                false,
                None,
                Some(error_string.as_str()),
            )
            .await;
            materialize_role_panel_delivery_status(pool, delivery.id, "failed", false, None).await;
            bail!(error_string)
        }
    }
}

fn parse_delivery_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("delivery_id")
        .and_then(Value::as_str)
        .context("webhook.delivery payload requires delivery_id")?
        .parse::<Uuid>()
        .context("webhook.delivery delivery_id must be a UUID")
}

fn parse_poll_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("poll_id")
        .and_then(Value::as_str)
        .context("polls.poll.close_due payload requires poll_id")?
        .parse::<Uuid>()
        .context("polls.poll.close_due poll_id must be a UUID")
}

fn parse_giveaway_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("giveaway_id")
        .and_then(Value::as_str)
        .context("polls.giveaway.lifecycle_due payload requires giveaway_id")?
        .parse::<Uuid>()
        .context("polls.giveaway.lifecycle_due giveaway_id must be a UUID")
}

fn payload_actor_user_id(payload: &Value) -> Option<&str> {
    payload
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
}

fn parse_reaction_mirror_id(payload: &Value) -> Result<Uuid> {
    payload
        .get("reaction_mirror_id")
        .and_then(Value::as_str)
        .context("translation.reaction_mirror payload requires reaction_mirror_id")?
        .parse::<Uuid>()
        .context("translation.reaction_mirror reaction_mirror_id must be a UUID")
}

fn live_reaction_mirror_blockers(config: &AppConfig, requested: Option<&str>) -> Vec<String> {
    let mut blockers = Vec::new();
    let live_allowed = config.write_mode.for_guild(requested).allows_live_writes();
    if let Some(blocker) = tjarvis_doctor::write_mode_blocker(config, live_allowed) {
        blockers.push(blocker.to_owned());
    }
    if config.discord.token.is_none() {
        blockers.push("DISCORD_TOKEN is not configured".to_owned());
    }
    blockers
}

fn delivery_payload(
    delivery: &tjarvis_db::WebhookDeliveryPrivateRecord,
) -> Result<tjarvis_webhooks::WebhookPayload> {
    let metadata = &delivery.request_metadata;
    if let Some(payload) = metadata
        .pointer("/request/payload")
        .or_else(|| metadata.get("payload"))
    {
        return serde_json::from_value::<tjarvis_webhooks::WebhookPayload>(payload.clone())
            .context("delivery payload is not a valid webhook payload");
    }

    if let Some(content) = metadata.pointer("/preview/content").and_then(Value::as_str) {
        return Ok(tjarvis_webhooks::WebhookPayload::dry_run_test(content));
    }

    bail!("delivery request metadata does not contain payload or preview.content")
}

async fn mark_delivery_terminal(
    pool: &PgPool,
    delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    job: &tjarvis_db::ClaimedJob,
    extra_metadata: Value,
    error: Option<&str>,
) -> Result<()> {
    let response_metadata = json!({
        "job_id": job.id,
        "processed_at": Utc::now(),
        "terminal": true,
        "details": extra_metadata,
    });
    tjarvis_db::update_webhook_delivery_status(
        pool,
        delivery_id,
        tjarvis_db::WebhookDeliveryStatusUpdate {
            status,
            dry_run,
            discord_message_id: None,
            response_metadata,
            error,
        },
    )
    .await?;
    materialize_translation_delivery_status(pool, delivery_id, status, dry_run, None, error).await;
    materialize_event_post_delivery_status(pool, delivery_id, status, dry_run, None).await;
    materialize_event_reminder_delivery_status(pool, delivery_id, status, dry_run, None).await;
    materialize_polls_delivery_status(pool, delivery_id, status, dry_run, None, error).await;
    materialize_role_panel_delivery_status(pool, delivery_id, status, dry_run, None).await;
    Ok(())
}

async fn materialize_translation_delivery_status(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
    error: Option<&str>,
) {
    match tjarvis_db::materialize_translation_webhook_delivery(
        pool,
        webhook_delivery_id,
        status,
        dry_run,
        discord_message_id,
        error,
    )
    .await
    {
        Ok(Some(materialization)) => {
            tracing::info!(
                webhook_delivery_id = %webhook_delivery_id,
                translation_delivery_id = %materialization.translation_delivery.id,
                message_link_id = ?materialization.message_link.as_ref().map(|link| link.id),
                status,
                "materialized translation delivery status"
            );
        }
        Ok(None) => {}
        Err(error) => {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                error = %error,
                "failed to materialize translation delivery status"
            );
        }
    }
}

async fn materialize_event_post_delivery_status(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) {
    match tjarvis_db::materialize_event_post_webhook_delivery(
        pool,
        webhook_delivery_id,
        status,
        dry_run,
        discord_message_id,
    )
    .await
    {
        Ok(updated) if updated > 0 => {
            tracing::info!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                dry_run,
                updated,
                "materialized event post webhook delivery"
            );
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                error = %error,
                "failed to materialize event post webhook delivery"
            );
        }
    }
}

async fn materialize_event_reminder_delivery_status(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) {
    match tjarvis_db::materialize_event_reminder_webhook_delivery(
        pool,
        webhook_delivery_id,
        status,
        dry_run,
        discord_message_id,
    )
    .await
    {
        Ok(updated) if updated > 0 => {
            tracing::info!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                dry_run,
                updated,
                "materialized event reminder webhook delivery"
            );
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                error = %error,
                "failed to materialize event reminder webhook delivery"
            );
        }
    }
}

async fn materialize_polls_delivery_status(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
    error: Option<&str>,
) {
    let delivery = match tjarvis_db::get_webhook_delivery_private(pool, webhook_delivery_id).await {
        Ok(Some(delivery)) => delivery,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                error = %error,
                "failed to load polls webhook delivery for materialization"
            );
            return;
        }
    };

    if delivery.module_key != POLLS_MODULE_KEY {
        return;
    }

    let metadata = &delivery.request_metadata;
    let actor_user_id = metadata
        .get("actor_user_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let action = metadata
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("delivery");
    let operation = webhook_delivery_operation(metadata);
    let guild_id = delivery.guild_id.as_deref().unwrap_or("system");
    let audit_metadata = json!({
        "webhook_delivery_id": webhook_delivery_id,
        "webhook_id": delivery.webhook_id,
        "channel_id": delivery.channel_id,
        "status": status,
        "dry_run": dry_run,
        "discord_message_id": discord_message_id,
        "operation": operation,
        "delivery_action": action,
        "error": error,
    });

    if let Some(poll_id) = metadata_uuid(metadata, "poll_id") {
        let target_id = poll_id.to_string();
        if status == "sent" && !dry_run {
            if let Some(message_id) = discord_message_id {
                if let Err(error) =
                    tjarvis_db::update_poll_message_id(pool, poll_id, message_id).await
                {
                    tracing::warn!(
                        webhook_delivery_id = %webhook_delivery_id,
                        poll_id = %poll_id,
                        error = %error,
                        "failed to update poll Discord message id"
                    );
                }
            }
        }
        if let Err(error) = tjarvis_db::audit_polls_delivery(
            pool,
            guild_id,
            actor_user_id,
            "polls.discord.delivery_terminal",
            "poll",
            &target_id,
            audit_metadata,
        )
        .await
        {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                poll_id = %poll_id,
                error = %error,
                "failed to audit poll delivery terminal status"
            );
        }
        return;
    }

    if let Some(giveaway_id) = metadata_uuid(metadata, "giveaway_id") {
        let target_id = giveaway_id.to_string();
        if status == "sent" && !dry_run {
            if let Some(message_id) = discord_message_id {
                if let Err(error) =
                    tjarvis_db::update_giveaway_message_id(pool, giveaway_id, message_id).await
                {
                    tracing::warn!(
                        webhook_delivery_id = %webhook_delivery_id,
                        giveaway_id = %giveaway_id,
                        error = %error,
                        "failed to update giveaway Discord message id"
                    );
                }
            }
        }
        if let Err(error) = tjarvis_db::audit_polls_delivery(
            pool,
            guild_id,
            actor_user_id,
            "polls.discord.delivery_terminal",
            "giveaway",
            &target_id,
            audit_metadata,
        )
        .await
        {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                giveaway_id = %giveaway_id,
                error = %error,
                "failed to audit giveaway delivery terminal status"
            );
        }
    }
}

async fn materialize_role_panel_delivery_status(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) {
    match tjarvis_db::materialize_role_panel_webhook_delivery(
        pool,
        webhook_delivery_id,
        status,
        dry_run,
        discord_message_id,
    )
    .await
    {
        Ok(updated) if updated > 0 => {
            tracing::info!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                dry_run,
                updated,
                "materialized role panel webhook delivery"
            );
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(
                webhook_delivery_id = %webhook_delivery_id,
                status,
                error = %error,
                "failed to materialize role panel webhook delivery"
            );
        }
    }
}

fn webhook_delivery_operation(metadata: &Value) -> &'static str {
    match metadata.get("operation").and_then(Value::as_str) {
        Some("edit") => "edit",
        _ => "send",
    }
}

fn metadata_uuid(metadata: &Value, key: &str) -> Option<Uuid> {
    metadata
        .get(key)
        .and_then(Value::as_str)
        .and_then(|value| value.parse::<Uuid>().ok())
}

#[cfg(test)]
mod tests {
    mod webhook_ack;

    use super::*;
    use serde_json::json;
    use tjarvis_core::WriteMode;

    #[test]
    fn scheduled_jobs_retain_dry_run_intent_and_reject_malformed_flags() {
        assert!(!scheduled_as_test(&json!({}))); // legacy dispatch
        assert!(!scheduled_as_test(&json!({"dry_run":false})));
        for flag in [json!(true), json!("false"), json!(null), json!(0)] {
            assert!(scheduled_as_test(&json!({"dry_run":flag})));
        }
    }

    #[test]
    fn webhook_and_reaction_workers_require_two_live_gates() {
        let mut config = AppConfig::from_source(|key| match key {
            "DISCORD_TOKEN" | "TJARVIS_WEBHOOK_TOKEN_KEY" => Some("fixture".into()),
            _ => None,
        })
        .unwrap();
        for (global, guild, allowed) in [
            (WriteMode::DryRun, Some("live"), false),
            (WriteMode::Live, None, false),
            (WriteMode::Live, Some("malformed"), false),
            (WriteMode::Live, Some("dry_run"), false),
            (WriteMode::Live, Some("live"), true),
        ] {
            config.write_mode = global;
            assert_eq!(webhook_write_blockers(&config, guild).is_empty(), allowed);
            assert_eq!(
                live_reaction_mirror_blockers(&config, guild).is_empty(),
                allowed
            );
        }
    }

    #[test]
    fn role_and_reaction_retries_require_the_owning_job_and_attempt_budget() {
        use reqwest::StatusCode;

        let mut job = tjarvis_db::ClaimedJob {
            id: Uuid::new_v4(),
            job_kind: tjarvis_db::REACTION_ROLE_ASSIGNMENT_JOB_KIND.to_owned(),
            payload: json!({}),
            attempts: 1,
            max_attempts: 2,
            run_at: Utc::now(),
        };
        let owner = Some(job.id);
        assert!(mutation_job_is_current("queued", owner, &job));
        assert!(!mutation_job_is_current("failed", owner, &job));
        for status in [
            None,
            Some(StatusCode::SERVICE_UNAVAILABLE),
            Some(StatusCode::TOO_MANY_REQUESTS),
            Some(StatusCode::REQUEST_TIMEOUT),
        ] {
            assert_eq!(mutation_failure_status(&job, status), "retrying");
        }
        assert_eq!(
            mutation_failure_status(&job, Some(StatusCode::FORBIDDEN)),
            "blocked"
        );
        job.attempts = 2;
        assert_eq!(
            mutation_failure_status(&job, Some(StatusCode::SERVICE_UNAVAILABLE)),
            "failed"
        );
        for status in ["queued", "dry_run_queued", "retrying", "failed"] {
            assert!(mutation_job_is_current(status, owner, &job));
            assert!(!mutation_job_is_current(status, Some(Uuid::new_v4()), &job));
            assert!(!mutation_job_is_current(status, None, &job));
        }
        for status in ["sent", "assigned", "removed", "blocked", "dry_run"] {
            assert!(!mutation_job_is_current(status, owner, &job));
        }
    }

    #[test]
    fn webhook_worker_only_processes_current_jobs_and_their_retries() {
        let id = Uuid::new_v4();
        let other = Uuid::new_v4();
        let queued = json!({"queued_job_id": id});
        let failed = json!({"job_id": id});
        assert!(!webhook_job_is_current(
            "failed",
            &json!({"job_id":id,"terminal":true}),
            id
        ));
        assert!(webhook_job_is_current("queued", &json!({}), id));
        assert!(webhook_job_is_current("queued", &queued, id));
        assert!(webhook_job_is_current("failed", &failed, id));
        assert!(!webhook_job_is_current("queued", &queued, other));
        assert!(!webhook_job_is_current("failed", &failed, other));
        for status in ["sent", "blocked", "dry_run", "planned"] {
            assert!(!webhook_job_is_current(status, &queued, id));
        }
    }

    #[test]
    fn event_series_occurrences_respect_timezone_and_cadence() {
        let series = tjarvis_db::EventSeriesRecord {
            id: Uuid::new_v4(),
            guild_id: "guild".to_owned(),
            channel_id: "channel".to_owned(),
            name: "Week Ahead".to_owned(),
            cadence: "biweekly".to_owned(),
            timezone: "Europe/London".to_owned(),
            send_weekday: 1,
            send_time: "00:00".to_owned(),
            start_date: NaiveDate::from_ymd_opt(2026, 7, 6).unwrap(),
            end_date: None,
            enabled: true,
            content: json!({ "payload": tjarvis_webhooks::WebhookPayload::dry_run_test("hello") }),
            reminder_offsets_minutes: vec![10],
            materialized_until: None,
            job_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let now = DateTime::parse_from_rfc3339("2026-07-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let horizon = DateTime::parse_from_rfc3339("2026-08-10T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let occurrences = event_series_occurrences(&series, now, horizon).unwrap();

        let dates = occurrences
            .iter()
            .map(|(date, _)| date.to_string())
            .collect::<Vec<_>>();
        assert_eq!(dates, vec!["2026-07-06", "2026-07-20", "2026-08-03"]);
        assert_eq!(occurrences[0].1.to_rfc3339(), "2026-07-05T23:00:00+00:00");
    }

    #[test]
    fn event_series_occurrences_support_daily_cadence() {
        let series = tjarvis_db::EventSeriesRecord {
            id: Uuid::new_v4(),
            guild_id: "guild".to_owned(),
            channel_id: "channel".to_owned(),
            name: "Daily Standup".to_owned(),
            cadence: "daily".to_owned(),
            timezone: "UTC".to_owned(),
            send_weekday: 1,
            send_time: "00:00".to_owned(),
            start_date: NaiveDate::from_ymd_opt(2026, 7, 3).unwrap(),
            end_date: Some(NaiveDate::from_ymd_opt(2026, 7, 6).unwrap()),
            enabled: true,
            content: json!({ "payload": tjarvis_webhooks::WebhookPayload::dry_run_test("hello") }),
            reminder_offsets_minutes: vec![10],
            materialized_until: None,
            job_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let now = DateTime::parse_from_rfc3339("2026-07-03T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let horizon = DateTime::parse_from_rfc3339("2026-07-10T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let occurrences = event_series_occurrences(&series, now, horizon).unwrap();

        let dates = occurrences
            .iter()
            .map(|(date, _)| date.to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            dates,
            vec!["2026-07-03", "2026-07-04", "2026-07-05", "2026-07-06"]
        );
    }

    #[test]
    fn reminder_offsets_are_sorted_deduped_and_bounded() {
        assert_eq!(
            normalized_reminder_offsets(&[10, 1, 10, -5, 43_201, 60]),
            vec![1, 10, 60]
        );
    }

    #[test]
    fn reminder_content_prefixes_payload_and_keeps_mentions() {
        let content = json!({
            "payload": {
                "content": "<@&123>\n**This Week**",
                "allowed_mentions": { "parse": [], "users": [], "roles": ["123"], "replied_user": false },
                "username": "Events"
            }
        });

        let content = reminder_content(&content, 10).unwrap();
        let payload = content.get("payload").unwrap();
        assert!(payload
            .get("content")
            .and_then(Value::as_str)
            .unwrap()
            .starts_with("Reminder: starts in 10 minutes"));
        assert_eq!(
            payload
                .pointer("/allowed_mentions/roles/0")
                .and_then(Value::as_str),
            Some("123")
        );
    }

    #[test]
    fn autorole_preflight_requires_manage_roles() {
        let roles = vec![
            discord_role("guild", Some(0), 0),
            discord_role("bot-role", Some(10), 0),
            discord_role("member-role", Some(1), 0),
        ];

        let blockers = autorole_role_preflight_blockers(
            "guild",
            "member-role",
            &[String::from("bot-role")],
            &roles,
        );

        assert_eq!(
            blockers,
            vec!["bot role is missing Manage Roles permission".to_owned()]
        );
    }

    #[test]
    fn autorole_preflight_blocks_higher_target_role() {
        let roles = vec![
            discord_role("guild", Some(0), PERMISSION_MANAGE_ROLES),
            discord_role("bot-role", Some(5), 0),
            discord_role("member-role", Some(6), 0),
        ];

        let blockers = autorole_role_preflight_blockers(
            "guild",
            "member-role",
            &[String::from("bot-role")],
            &roles,
        );

        assert_eq!(
            blockers,
            vec!["bot highest role must be above the target role".to_owned()]
        );
    }

    #[test]
    fn autorole_preflight_allows_lower_target_role() {
        let roles = vec![
            discord_role("guild", Some(0), 0),
            discord_role("bot-role", Some(10), PERMISSION_MANAGE_ROLES),
            discord_role("member-role", Some(1), 0),
        ];

        let blockers = autorole_role_preflight_blockers(
            "guild",
            "member-role",
            &[String::from("bot-role")],
            &roles,
        );

        assert!(blockers.is_empty());
    }

    #[test]
    fn role_and_member_actions_require_known_hierarchy_positions() {
        let roles = [
            discord_role("guild", Some(0), PERMISSION_ADMINISTRATOR),
            discord_role("bot", Some(2), 0),
            discord_role("unknown", None, 0),
        ];
        let bot = ["bot".to_owned()];
        for target in ["unknown", "missing"] {
            assert!(!autorole_role_preflight_blockers("guild", target, &bot, &roles).is_empty());
            assert!(!moderation_preflight_blockers(
                "guild",
                &bot,
                Some(&[target.to_owned()]),
                &roles,
                PERMISSION_BAN_MEMBERS,
                "Ban Members",
            )
            .is_empty());
        }
        let check = |target: Option<&[String]>| {
            moderation_preflight_blockers(
                "guild",
                &[],
                target,
                &roles,
                PERMISSION_BAN_MEMBERS,
                "Ban Members",
            )
        };
        assert!(!check(Some(&[])).is_empty());
        assert!(check(None).is_empty());
    }

    #[test]
    fn moderation_preflight_requires_moderate_members() {
        let roles = vec![
            discord_role("guild", Some(0), 0),
            discord_role("bot-role", Some(10), 0),
            discord_role("target-role", Some(1), 0),
        ];

        let blockers = moderation_preflight_blockers(
            "guild",
            &[String::from("bot-role")],
            Some(&[String::from("target-role")]),
            &roles,
            PERMISSION_MODERATE_MEMBERS,
            "Moderate Members",
        );

        assert_eq!(
            blockers,
            vec!["bot role is missing Moderate Members permission".to_owned()]
        );
    }

    #[test]
    fn moderation_preflight_blocks_higher_target_member() {
        let roles = vec![
            discord_role("guild", Some(0), PERMISSION_MODERATE_MEMBERS),
            discord_role("bot-role", Some(5), 0),
            discord_role("target-role", Some(6), 0),
        ];

        let blockers = moderation_preflight_blockers(
            "guild",
            &[String::from("bot-role")],
            Some(&[String::from("target-role")]),
            &roles,
            PERMISSION_MODERATE_MEMBERS,
            "Moderate Members",
        );

        assert_eq!(
            blockers,
            vec!["bot highest role must be above the target member".to_owned()]
        );
    }

    #[test]
    fn moderation_preflight_allows_lower_target_member() {
        let roles = vec![
            discord_role("guild", Some(0), 0),
            discord_role("bot-role", Some(10), PERMISSION_MODERATE_MEMBERS),
            discord_role("target-role", Some(1), 0),
        ];

        let blockers = moderation_preflight_blockers(
            "guild",
            &[String::from("bot-role")],
            Some(&[String::from("target-role")]),
            &roles,
            PERMISSION_MODERATE_MEMBERS,
            "Moderate Members",
        );

        assert!(blockers.is_empty());
    }

    #[test]
    fn moderation_ban_delete_message_seconds_are_bounded() {
        let mut action = moderation_action("ban", json!({ "delete_message_days": 7 }));
        assert_eq!(
            moderation_ban_delete_message_seconds(&action).unwrap(),
            Some(604_800)
        );

        action.result = json!({ "metadata": { "delete_message_days": 8 } });
        assert!(moderation_ban_delete_message_seconds(&action).is_err());
    }

    #[test]
    fn moderation_durations_reject_overflow_and_invalid_units() {
        for metadata in [
            json!({"duration_minutes": i64::MAX}),
            json!({"timeout_hours": i64::MIN}),
            json!({"duration_seconds": u64::MAX}),
            json!({"duration_hours": 673}),
        ] {
            let action = moderation_action("timeout", metadata);
            assert!(moderation_timeout_duration(&action).is_err());
        }
        let action = moderation_action("timeout", json!({"timeout_hours": 672}));
        assert_eq!(
            moderation_timeout_duration(&action).unwrap(),
            ChronoDuration::days(28)
        );
        for metadata in [
            json!({"delete_message_days": i64::MAX}),
            json!({"delete_message_hours": u64::MAX}),
            json!({"message_delete_minutes": -1}),
            json!({"message_delete_seconds": 1.25}),
        ] {
            let action = moderation_action("ban", metadata);
            assert!(moderation_ban_delete_message_seconds(&action).is_err());
        }
    }

    fn moderation_action(
        action_kind: &str,
        metadata: Value,
    ) -> tjarvis_db::ModerationActionExecutionRecord {
        tjarvis_db::ModerationActionExecutionRecord {
            id: Uuid::new_v4(),
            moderation_case_id: Some(1),
            guild_id: Some("guild".to_owned()),
            action_kind: action_kind.to_owned(),
            status: "queued".to_owned(),
            dry_run: false,
            result: json!({ "metadata": metadata }),
            job_id: None,
            target_user_id: Some("user".to_owned()),
            moderator_user_id: None,
            case_kind: Some(action_kind.to_owned()),
            reason: Some("test".to_owned()),
            case_metadata: json!({}),
        }
    }

    fn discord_role(
        role_id: &str,
        position: Option<i32>,
        permissions: u64,
    ) -> tjarvis_discord::DiscordRoleSummary {
        tjarvis_discord::DiscordRoleSummary {
            guild_id: "guild".to_owned(),
            role_id: role_id.to_owned(),
            name: Some(role_id.to_owned()),
            position,
            permissions: Some(permissions.to_string()),
        }
    }
}
