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
    #[arg(long, default_value = "General Translation Mesh")]
    mesh_name: String,
    #[arg(long = "channel", required = true)]
    channels: Vec<String>,
    #[arg(long, default_value = "TJARVIS Translation")]
    webhook_name: String,
    #[arg(long)]
    actor_user_id: Option<String>,
    #[arg(long)]
    replace_existing: bool,
    #[arg(long)]
    set_live: bool,
    #[arg(long)]
    confirm: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    if (args.replace_existing || args.set_live)
        && args.confirm.as_deref() != Some(LIVE_CONFIRMATION)
    {
        bail!("--replace-existing or --set-live requires --confirm {LIVE_CONFIRMATION}");
    }

    let config = tjarvis_config::AppConfig::from_env()?;
    let guild_id = args
        .guild_id
        .or_else(|| config.discord.dev_guild_id.clone())
        .context("--guild-id or DISCORD_DEV_GUILD_ID is required")?;
    let actor_user_id = args
        .actor_user_id
        .or_else(|| config.discord.owner_user_id.clone());
    let channels = parse_channels(&args.channels)?;

    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    tjarvis_db::ensure_guild(&pool, &guild_id).await?;
    validate_channels_ready(&pool, &guild_id, &channels).await?;

    if args.replace_existing {
        for group in tjarvis_db::list_translation_groups(&pool, &guild_id).await? {
            if let Some(deleted) =
                tjarvis_db::delete_translation_group(&pool, group.id, actor_user_id.as_deref())
                    .await?
            {
                println!("deleted_group id={} name={}", deleted.id, deleted.name);
            }
        }
        for route in tjarvis_db::list_translation_routes(&pool, &guild_id).await? {
            if let Some(deleted) =
                tjarvis_db::delete_translation_route(&pool, route.id, actor_user_id.as_deref())
                    .await?
            {
                println!(
                    "deleted_route id={} source={} target={}",
                    deleted.id, deleted.source_channel_id, deleted.target_channel_id
                );
            }
        }
    }

    tjarvis_db::set_module_enabled(
        &pool,
        &guild_id,
        tjarvis_translation::MODULE_KEY,
        true,
        actor_user_id.as_deref(),
    )
    .await?;
    tjarvis_db::set_module_enabled(
        &pool,
        &guild_id,
        tjarvis_webhooks::MODULE_KEY,
        true,
        actor_user_id.as_deref(),
    )
    .await?;

    let created_group = tjarvis_db::create_translation_group(
        &pool,
        &guild_id,
        &args.mesh_name,
        &channels,
        actor_user_id.as_deref(),
    )
    .await?;
    let enabled_group = tjarvis_db::set_translation_group_enabled(
        &pool,
        created_group.id,
        true,
        actor_user_id.as_deref(),
    )
    .await?
    .context("created translation group disappeared before enable")?;
    println!(
        "mesh_group id={} name={} enabled={}",
        enabled_group.id, enabled_group.name, enabled_group.enabled
    );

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

    for channel in &channels {
        if let Some(existing) =
            tjarvis_db::get_active_webhook_for_channel(&pool, &guild_id, &channel.channel_id)
                .await?
        {
            println!(
                "webhook channel={} reused id={} status={} discord_webhook_id={}",
                channel.channel_id,
                existing.id,
                existing.status,
                existing.discord_webhook_id.as_deref().unwrap_or("none")
            );
            continue;
        }

        let created = webhook_client
            .create_webhook(&channel.channel_id, &args.webhook_name)
            .await
            .with_context(|| {
                format!(
                    "failed to create Discord webhook for channel {}",
                    channel.channel_id
                )
            })?;
        let created_token = SecretString::from(created.token);
        let sealed = cipher.seal(&created_token)?;
        let record = tjarvis_db::create_webhook(
            &pool,
            tjarvis_db::NewWebhookRecord {
                guild_id: &guild_id,
                channel_id: &channel.channel_id,
                name: &args.webhook_name,
                avatar_url: None,
                discord_webhook_id: Some(&created.id),
                token_ciphertext: Some(&sealed),
                status: "active",
                actor_user_id: actor_user_id.as_deref(),
            },
        )
        .await?;
        let checked = webhook_client
            .check_webhook(&created.id, &created_token)
            .await?;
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
            channel.channel_id, record.id, created.id
        );
    }

    if args.set_live {
        tjarvis_db::set_guild_setting(
            &pool,
            &guild_id,
            RUNTIME_WRITE_MODE_SETTING,
            json!({ "write_mode": "live", "source": "provision_live_mesh" }),
            actor_user_id.as_deref(),
        )
        .await?;
        println!("guild_write_mode=live");
    }

    Ok(())
}

fn parse_channels(values: &[String]) -> Result<Vec<tjarvis_db::NewTranslationGroupChannel>> {
    let mut channels = Vec::with_capacity(values.len());
    for value in values {
        let (channel_id, language) = value
            .split_once(':')
            .with_context(|| format!("channel must be CHANNEL_ID:LANGUAGE, got {value}"))?;
        let channel_id = channel_id.trim();
        let language = language.trim();
        if channel_id.is_empty() || !channel_id.bytes().all(|byte| byte.is_ascii_digit()) {
            bail!("invalid Discord channel id in {value}");
        }
        if language.is_empty() {
            bail!("language cannot be empty in {value}");
        }
        channels.push(tjarvis_db::NewTranslationGroupChannel {
            channel_id: channel_id.to_owned(),
            language: language.to_owned(),
        });
    }
    if channels.len() < 2 {
        bail!("at least two channels are required");
    }
    Ok(channels)
}

async fn validate_channels_ready(
    pool: &sqlx::PgPool,
    guild_id: &str,
    channels: &[tjarvis_db::NewTranslationGroupChannel],
) -> Result<()> {
    for channel in channels {
        let record = tjarvis_db::get_discord_channel_cache(pool, guild_id, &channel.channel_id)
            .await?
            .with_context(|| {
                format!(
                    "channel {} is not in the synced Discord cache; sync channels and try again",
                    channel.channel_id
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
                "translation channel #{name} ({}) is not ready for live mesh provisioning: {}",
                record.channel_id,
                blockers.join("; ")
            );
        }
    }

    Ok(())
}
