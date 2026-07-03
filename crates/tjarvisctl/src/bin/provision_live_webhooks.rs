use anyhow::{bail, Context, Result};
use clap::Parser;
use secrecy::{ExposeSecret, SecretString};
use serde_json::json;

const LIVE_CONFIRMATION: &str = "LIVE_TJARVIS_V3";
const RUNTIME_WRITE_MODE_SETTING: &str = "runtime.write_mode";

#[derive(Parser)]
struct Args {
    #[arg(long)]
    guild_id: Option<String>,
    #[arg(long = "channel-id", required = true)]
    channel_ids: Vec<String>,
    #[arg(long, default_value = "TJARVIS")]
    webhook_name: String,
    #[arg(long = "enable-module")]
    enable_modules: Vec<String>,
    #[arg(long)]
    actor_user_id: Option<String>,
    #[arg(long)]
    set_live: bool,
    #[arg(long)]
    confirm: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    if args.set_live && args.confirm.as_deref() != Some(LIVE_CONFIRMATION) {
        bail!("--set-live requires --confirm {LIVE_CONFIRMATION}");
    }

    let config = tjarvis_config::AppConfig::from_env()?;
    let guild_id = args
        .guild_id
        .or_else(|| config.discord.dev_guild_id.clone())
        .context("--guild-id or DISCORD_DEV_GUILD_ID is required")?;
    let actor_user_id = args
        .actor_user_id
        .or_else(|| config.discord.owner_user_id.clone());
    for channel_id in &args.channel_ids {
        validate_snowflake(channel_id)?;
    }

    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    tjarvis_db::ensure_guild(&pool, &guild_id).await?;
    validate_channels_ready(&pool, &guild_id, &args.channel_ids).await?;

    for module in &args.enable_modules {
        tjarvis_db::set_module_enabled(&pool, &guild_id, module, true, actor_user_id.as_deref())
            .await?;
        println!("module_enabled={module}");
    }

    let webhook_client = tjarvis_webhooks::DiscordWebhookClient::new(
        config
            .discord
            .token
            .clone()
            .context("DISCORD_TOKEN is required to create Discord webhooks")?,
    )?;
    let cipher = tjarvis_webhooks::WebhookTokenCipher::new(
        config
            .webhook_token_key
            .as_ref()
            .context("TJARVIS_WEBHOOK_TOKEN_KEY is required to store live webhooks")?,
    )?;

    for channel_id in &args.channel_ids {
        if let Some(existing) =
            tjarvis_db::get_active_webhook_for_channel(&pool, &guild_id, channel_id).await?
        {
            println!(
                "webhook channel={} reused id={} status={} discord_webhook_id={}",
                channel_id,
                existing.id,
                existing.status,
                existing.discord_webhook_id.as_deref().unwrap_or("none")
            );
            continue;
        }

        let created = webhook_client
            .create_webhook(channel_id, &args.webhook_name)
            .await
            .with_context(|| {
                format!("failed to create Discord webhook for channel {channel_id}")
            })?;
        let token = SecretString::from(created.token);
        let sealed = cipher.seal(&token)?;
        let record = tjarvis_db::create_webhook(
            &pool,
            tjarvis_db::NewWebhookRecord {
                guild_id: &guild_id,
                channel_id,
                name: &args.webhook_name,
                avatar_url: None,
                discord_webhook_id: Some(&created.id),
                token_ciphertext: Some(&sealed),
                status: "active",
                actor_user_id: actor_user_id.as_deref(),
            },
        )
        .await?;
        let checked = webhook_client.check_webhook(&created.id, &token).await?;
        tjarvis_db::record_webhook_health_check(
            &pool,
            record.id,
            "active",
            Some(checked.latency_ms),
            None,
        )
        .await?;
        println!(
            "webhook channel={} created record={} discord_webhook_id={} status=active",
            channel_id, record.id, created.id
        );
    }

    if args.set_live {
        tjarvis_db::set_guild_setting(
            &pool,
            &guild_id,
            RUNTIME_WRITE_MODE_SETTING,
            json!({ "write_mode": "live", "source": "provision_live_webhooks" }),
            actor_user_id.as_deref(),
        )
        .await?;
        println!("guild_write_mode=live");
    }

    Ok(())
}

fn validate_snowflake(value: &str) -> Result<()> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        bail!("invalid Discord channel id: {value}");
    }
    Ok(())
}

async fn validate_channels_ready(
    pool: &sqlx::PgPool,
    guild_id: &str,
    channel_ids: &[String],
) -> Result<()> {
    for channel_id in channel_ids {
        let record = tjarvis_db::get_discord_channel_cache(pool, guild_id, channel_id)
            .await?
            .with_context(|| {
                format!(
                    "channel {channel_id} is not in the synced Discord cache; sync channels and try again"
                )
            })?;
        let mut blockers = Vec::new();
        if !matches!(record.kind.as_str(), "text" | "announcement") {
            blockers.push(format!("channel kind is {}", record.kind));
        }
        if !record.bot_can_view {
            blockers.push("missing View Channel".to_owned());
        }
        if !record.bot_can_send_messages {
            blockers.push("missing Send Messages".to_owned());
        }
        if !record.bot_can_manage_webhooks {
            blockers.push("missing Manage Webhooks".to_owned());
        }
        if !blockers.is_empty() {
            let name = record.name.as_deref().unwrap_or(&record.channel_id);
            bail!(
                "webhook channel #{name} ({}) is not ready for live provisioning: {}",
                record.channel_id,
                blockers.join("; ")
            );
        }
    }

    Ok(())
}
