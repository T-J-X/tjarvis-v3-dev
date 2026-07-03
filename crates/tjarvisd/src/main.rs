use anyhow::Result;
use secrecy::ExposeSecret;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let config = tjarvis_config::AppConfig::from_env()?;
    tracing::info!(
        instance_name = %config.instance_name,
        bind_addr = %config.bind_addr,
        write_mode = %config.write_mode,
        "starting tjarvisd"
    );

    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    start_discord_if_configured(&config, pool.clone());
    tjarvis_jobs::spawn_worker(config.clone(), pool.clone());
    tjarvis_web::serve(config, pool).await
}

fn start_discord_if_configured(config: &tjarvis_config::AppConfig, pool: sqlx::PgPool) {
    let discord_plan = tjarvis_discord::plan(config);
    if !discord_plan.configured {
        tracing::warn!(
            missing = %discord_plan.missing.join(","),
            "Discord gateway disabled until V3 Discord config is present"
        );
        return;
    }

    let discord_config = config.clone();
    tokio::spawn(async move {
        if let Err(error) = tjarvis_discord::start_gateway(discord_config, pool).await {
            tracing::error!(error = %error, "Discord gateway stopped");
        }
    });
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=info")),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
