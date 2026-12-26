//! Exercise the real webhook transport against a loopback-only Discord fixture.
#[path = "../../../../tests/support/postgres.rs"]
mod postgres;

use super::*;
use anyhow::ensure;
use secrecy::SecretString;
use tjarvis_db as db;
use tjarvis_webhooks::{DiscordWebhookClient, WebhookPayload, WebhookTokenCipher};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

const GUILD: &str = "100000000000000001";
const CHANNEL: &str = "200000000000000001";
const TOKEN: &str = "fixture-path-value";
const BODY_MARKER: &str = "fixture-upstream-body";
type Reply = Option<(&'static str, &'static str)>;
const SUCCESS: Reply = Some(("200 OK", r#"{"id":"400000000000000001"}"#));

// Consume the full POST before dropping its acknowledgement. Keep the listener
// alive for the entire operation so automatic duplicate requests are observable.
async fn serve(listener: &TcpListener, reply: Reply, requests: &mut usize) -> Result<()> {
    loop {
        let (mut socket, _) = listener.accept().await?;
        let mut input = BufReader::new(&mut socket);
        let mut line = String::new();
        input.read_line(&mut line).await?;
        ensure!(line.starts_with("POST /api/v10/webhooks/") && line.contains("?wait=true "));
        let mut length = 0;
        loop {
            line.clear();
            ensure!(input.read_line(&mut line).await? > 0);
            if line == "\r\n" {
                break;
            }
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse()?;
            }
        }
        ensure!((1..=4096).contains(&length));
        let mut body = vec![0; length];
        input.read_exact(&mut body).await?;
        ensure!(serde_json::from_slice::<Value>(&body)?["content"] == "Synthetic announcement");
        *requests += 1;
        if let Some((status, body)) = reply {
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(response.as_bytes()).await?;
        }
    }
}

async fn attempt(
    config: &AppConfig,
    pool: &PgPool,
    job: &db::ClaimedJob,
    reply: Reply,
    expected_requests: usize,
) -> Result<db::WebhookDeliveryRecord> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let base = format!("http://{}/api/v10", listener.local_addr()?);
    let mut requests = 0;
    // Both futures are dropped on timeout or test cancellation. There is no
    // detached server thread waiting for an unexpected connection.
    let result = tokio::select! {
        result = process_webhook_delivery(config, pool, job, |token| {
            DiscordWebhookClient::with_api_base(token, base)
        }) => result,
        server = serve(&listener, reply, &mut requests) => {
            server?;
            bail!("the loopback fixture stopped unexpectedly");
        }
        _ = tokio::time::sleep(Duration::from_secs(20)) => bail!("webhook fixture timed out"),
    };
    ensure!(
        requests == expected_requests,
        "unexpected webhook POST count"
    );
    let receipt = db::get_webhook_delivery(pool, parse_delivery_id(&job.payload)?)
        .await?
        .context("missing webhook receipt")?;
    let diagnostics = format!(
        "{result:?} {:?} {}",
        receipt.error, receipt.response_metadata
    );
    for marker in [TOKEN, BODY_MARKER, "http://", "https://"] {
        ensure!(
            !diagnostics.contains(marker),
            "webhook diagnostics exposed private data"
        );
    }
    if matches!(reply, Some(("429 Too Many Requests", _))) {
        ensure!(result.is_err(), "rate limit did not signal a retry");
    } else {
        ensure!(result.is_ok(), "unexpected automatic retry");
    }
    Ok(receipt)
}

async fn enqueue(pool: &PgPool, webhook_id: Uuid) -> Result<db::ClaimedJob> {
    let id = db::record_webhook_delivery_event(
        pool,
        db::WebhookDeliveryDraft {
            webhook_id: Some(webhook_id),
            guild_id: GUILD,
            channel_id: CHANNEL,
            module_key: tjarvis_webhooks::MODULE_KEY,
            idempotency_key: None,
            status: "queued",
            dry_run: false,
            discord_message_id: None,
            request_metadata: json!({"payload": WebhookPayload::dry_run_test("Synthetic announcement")}),
            response_metadata: json!({}),
            error: None,
        },
    ).await?;
    let owner = db::enqueue_webhook_delivery_job(pool, id, None)
        .await?
        .context("missing queue record")?;
    let job = db::claim_next_job(pool, "fixture")
        .await?
        .context("missing job")?;
    ensure!(job.id == owner.id && parse_delivery_id(&job.payload)? == id);
    Ok(job)
}

async fn reclaim(pool: &PgPool, job: &db::ClaimedJob) -> Result<db::ClaimedJob> {
    let pending = db::mark_job_failed(pool, job, "synthetic interruption").await?;
    ensure!(pending.status == "queued");
    sqlx::query("update jobs set run_at=now() where id=$1")
        .bind(job.id)
        .execute(pool)
        .await?;
    let retry = db::claim_next_job(pool, "fixture")
        .await?
        .context("missing retry")?;
    ensure!(retry.id == job.id && retry.attempts == job.attempts + 1);
    Ok(retry)
}

#[tokio::test]
#[ignore = "requires TJARVIS_TEST_DATABASE_URL pointing to the disposable PostgreSQL fixture"]
async fn lost_post_acknowledgements_never_trigger_automatic_resends() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise(pool: &PgPool) -> Result<()> {
    let mut config = AppConfig::from_source(|key| match key {
        "DISCORD_TOKEN" => Some("fixture".into()),
        "TJARVIS_WEBHOOK_TOKEN_KEY" => Some(Uuid::new_v4().to_string()),
        _ => None,
    })?;
    config.write_mode = WriteMode::Live;
    db::set_guild_setting(
        pool,
        GUILD,
        RUNTIME_WRITE_MODE_SETTING,
        json!({"write_mode":"live"}),
        None,
    )
    .await?;
    let cipher = WebhookTokenCipher::new(config.webhook_token_key.as_ref().unwrap())?;
    let sealed = cipher.seal(&SecretString::from(TOKEN))?;
    let webhook = db::create_webhook(
        pool,
        db::NewWebhookRecord {
            guild_id: GUILD,
            channel_id: CHANNEL,
            name: "Synthetic identity",
            avatar_url: None,
            discord_webhook_id: Some("300000000000000001"),
            token_ciphertext: Some(&sealed),
            status: "active",
            actor_user_id: None,
        },
    )
    .await?;

    for (reply, expected) in [
        (SUCCESS, "sent"),
        (None, "failed"),
        (Some(("200 OK", BODY_MARKER)), "failed"),
        (Some(("200 OK", r#"{"id":""}"#)), "failed"),
        (
            Some(("200 OK", r#"{"id":"fixture-upstream-body"}"#)),
            "failed",
        ),
        (Some(("502 Bad Gateway", BODY_MARKER)), "failed"),
        (Some(("403 Forbidden", BODY_MARKER)), "blocked"),
    ] {
        let job = enqueue(pool, webhook.id).await?;
        let first = attempt(&config, pool, &job, reply, 1).await?;
        ensure!(first.status == expected && !first.dry_run);
        if expected == "sent" {
            ensure!(first.discord_message_id.as_deref() == Some("400000000000000001"));
        } else {
            ensure!(
                first.discord_message_id.is_none() && first.response_metadata["terminal"] == true
            );
            ensure!(
                first.response_metadata["details"]["reconciliation_required"]
                    == (expected == "failed")
            );
        }
        // Re-enter the worker before the outer loop marks the job complete.
        let replay = attempt(&config, pool, &job, SUCCESS, 0).await?;
        ensure!(replay.status == expected && replay.updated_at == first.updated_at);
        db::mark_job_succeeded(pool, &job).await?;
    }

    // Interrupt the job after its POST reservation, before an acknowledgement.
    // A concurrent copy must leave the in-flight owner untouched. A later
    // attempt must ask for reconciliation without sending the POST again.
    let interrupted = enqueue(pool, webhook.id).await?;
    let id = parse_delivery_id(&interrupted.payload)?;
    ensure!(db::begin_webhook_post(pool, id, &interrupted).await?);
    ensure!(!db::begin_webhook_post(pool, id, &interrupted).await?);
    let active = attempt(&config, pool, &interrupted, SUCCESS, 0).await?;
    ensure!(active.status == "sending");
    let resumed = reclaim(pool, &interrupted).await?;
    let interrupted_receipt = attempt(&config, pool, &resumed, SUCCESS, 0).await?;
    ensure!(
        interrupted_receipt.status == "failed"
            && interrupted_receipt.response_metadata["terminal"] == true
    );
    ensure!(interrupted_receipt.response_metadata["details"]["reconciliation_required"] == true);
    db::mark_job_succeeded(pool, &resumed).await?;

    // An explicit enqueue after operator review creates a fresh owner.
    let owner = db::enqueue_webhook_delivery_job(pool, id, None)
        .await?
        .context("missing manual enqueue")?;
    let manual = db::claim_next_job(pool, "fixture")
        .await?
        .context("missing manual claim")?;
    ensure!(manual.id == owner.id && manual.id != interrupted.id);
    let confirmed = attempt(&config, pool, &manual, SUCCESS, 1).await?;
    ensure!(confirmed.id == id && confirmed.status == "sent");
    db::mark_job_succeeded(pool, &manual).await?;

    let job = enqueue(pool, webhook.id).await?;
    let limited = Some(("429 Too Many Requests", BODY_MARKER));
    let receipt = attempt(&config, pool, &job, limited, 1).await?;
    ensure!(receipt.status == "failed" && receipt.response_metadata["terminal"] != true);
    ensure!(receipt.response_metadata["job_id"] == json!(job.id));
    let retry = reclaim(pool, &job).await?;
    let sent = attempt(&config, pool, &retry, SUCCESS, 1).await?;
    ensure!(sent.id == receipt.id && sent.status == "sent");
    ensure!(sent.discord_message_id.as_deref() == Some("400000000000000001"));
    db::mark_job_succeeded(pool, &retry).await?;
    Ok(())
}
