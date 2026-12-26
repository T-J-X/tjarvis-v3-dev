//! Loopback-only companion for tests/isolated_runtime.py --dashboard.
//! No .env, gateway, bot token, OAuth traffic or existing application tables.

#[path = "../../../tests/support/postgres.rs"]
mod postgres;

use anyhow::{ensure, Result};
use std::sync::Arc;
use tjarvis_config::AppConfig;
use uuid::Uuid;

const GUILD: &str = "100000000000000001";

#[tokio::main]
async fn main() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = serve(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn serve(pool: &sqlx::PgPool) -> Result<()> {
    tjarvis_db::ensure_guild(pool, GUILD).await?;
    sqlx::query("update guilds set name = 'Synthetic studio' where guild_id = $1")
        .bind(GUILD)
        .execute(pool)
        .await?;
    sqlx::query(
        "insert into channels_cache (guild_id,channel_id,name,kind,bot_can_view,
             bot_can_send_messages,bot_can_manage_webhooks,bot_can_embed_links)
         values ($1,'500000000000000001','qa-announcements','text',true,true,true,true),
                ($1,'500000000000000002','general','text',true,true,true,true),
                ($1,'500000000000000003','qa-mesh','text',true,true,true,true),
                ($1,'500000000000000004','qa-replacement','text',true,true,true,true)",
    )
    .bind(GUILD)
    .execute(pool)
    .await?;
    sqlx::query(
        "insert into roles_cache (guild_id,role_id,name,position)
         values ($1,'300000000000000001','QA Operator',2), ($1,$1,'@everyone',0)",
    )
    .bind(GUILD)
    .execute(pool)
    .await?;
    tjarvis_db::create_role_panel(
        pool,
        GUILD,
        Some("500000000000000002"),
        "Synthetic panel",
        None,
    )
    .await?;
    let mut config = AppConfig::from_source(|key| match key {
        "TJARVIS_ADMIN_DEV_LOGIN_ENABLED" => Some("true".into()),
        "TJARVIS_ADMIN_SESSION_SECRET" => Some(Uuid::new_v4().to_string()),
        "TJARVIS_ADMIN_DEV_LOGIN_USERNAME" => Some("fixture".into()),
        "TJARVIS_ADMIN_DEV_LOGIN_PASSWORD" => Some("synthetic form value".into()),
        "DISCORD_DEV_GUILD_ID" => Some(GUILD.into()),
        "DISCORD_APPLICATION_ID" => Some("400000000000000001".into()),
        "TJARVIS_WRITE_MODE" => Some("dry_run".into()),
        "LIBRETRANSLATE_URL" => Some("http://127.0.0.1:0".into()),
        "TJARVIS_ENV" => Some("test".into()),
        _ => None,
    })?;
    // Exercise the signed session path without the real OAuth prerequisites.
    config.admin_mode = "discord_rbac".into();
    config.backup_dir = std::env::temp_dir().join(format!("dashboard-{}", Uuid::new_v4()));
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    config.bind_addr = listener.local_addr()?;
    let port = config.bind_addr.port();
    let worker = tokio::spawn(tjarvis_jobs::run_worker(config.clone(), pool.clone()));
    let app = tjarvis_web::router(tjarvis_web::AppState {
        config: Arc::new(config),
        pool: pool.clone(),
        started_at: chrono::Utc::now(),
    });
    println!("READY {port}");
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            // The test runner closes the pipe when the browser has finished.
            let _ = tokio::task::spawn_blocking(|| std::io::stdin().read_line(&mut String::new()))
                .await;
        })
        .await;
    worker.abort();
    let _ = worker.await;
    result?;
    let receipts: (i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where module_key = 'events' and dry_run
            and status = 'dry_run' and discord_message_id is null) from webhook_deliveries",
    )
    .fetch_one(pool)
    .await?;
    ensure!(receipts == (1, 1), "expected one completed test delivery");
    let done: i64 = sqlx::query_scalar(
        "select count(*) from jobs where job_kind = 'webhook.delivery' and status = 'succeeded'",
    )
    .fetch_one(pool)
    .await?;
    ensure!(done == 1, "expected one completed delivery job");
    Ok(())
}
