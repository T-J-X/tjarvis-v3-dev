use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use secrecy::ExposeSecret;
use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command as ProcessCommand,
};
use tjarvis_core::WriteMode;

const RUNTIME_WRITE_MODE_SETTING: &str = "runtime.write_mode";

#[derive(Debug, Parser)]
#[command(name = "tjarvisctl", about = "TJARVIS V3 operator CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Status,
    Doctor,
    Setup {
        #[command(subcommand)]
        command: SetupCommand,
    },
    Discord {
        #[command(subcommand)]
        command: DiscordCommand,
    },
    Db {
        #[command(subcommand)]
        command: DbCommand,
    },
    Backup {
        #[command(subcommand)]
        command: BackupCommand,
    },
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    Translation {
        #[command(subcommand)]
        command: TranslationCommand,
    },
    Webhooks {
        #[command(subcommand)]
        command: WebhooksCommand,
    },
    Jobs {
        #[command(subcommand)]
        command: JobsCommand,
    },
}

#[derive(Debug, Subcommand)]
enum DbCommand {
    Migrate,
    Check,
    PruneStaleGuilds {
        #[arg(long)]
        confirm: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    ResetDev,
}

#[derive(Debug, Subcommand)]
enum SetupCommand {
    DiscordEnv,
}

#[derive(Debug, Subcommand)]
enum DiscordCommand {
    InviteUrl,
    LiveSmokeChecklist,
    LiveSmokePreflight,
    Guilds,
    Channels {
        #[command(subcommand)]
        command: DiscordChannelsCommand,
    },
}

#[derive(Debug, Subcommand)]
enum DiscordChannelsCommand {
    Sync {
        #[arg(long)]
        guild: String,
    },
    List {
        #[arg(long)]
        guild: String,
    },
    Doctor {
        #[arg(long)]
        guild: String,
    },
}

#[derive(Debug, Subcommand)]
enum BackupCommand {
    Create,
    List,
    Verify {
        #[arg(long)]
        file: PathBuf,
    },
    Restore {
        #[arg(long)]
        file: PathBuf,
        /// Exact database name in the configured development or test URL.
        #[arg(long)]
        confirm_database: String,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    Validate,
    Snapshot,
}

#[derive(Debug, Subcommand)]
enum TranslationCommand {
    Languages,
    Test {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        text: String,
    },
    Deliveries {
        #[arg(long)]
        guild_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    EnqueueDelivery {
        #[arg(long)]
        id: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    MessageLinks {
        #[arg(long)]
        guild_id: Option<String>,
        #[arg(long)]
        original_message_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    ReactionMirrors {
        #[arg(long)]
        guild_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    Groups {
        #[command(subcommand)]
        command: TranslationGroupsCommand,
    },
    LiveSmokeReadiness {
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        source_channel_id: String,
        #[arg(long)]
        target_channel_id: String,
    },
    LiveSmokeObserve {
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        source_channel_id: String,
        #[arg(long)]
        target_channel_id: String,
        #[arg(long, default_value_t = 25)]
        limit: i64,
    },
}

#[derive(Debug, Subcommand)]
enum TranslationGroupsCommand {
    List {
        #[arg(long)]
        guild_id: String,
    },
    Create {
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        name: String,
        #[arg(long = "channel", required = true)]
        channels: Vec<String>,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    Enable {
        #[arg(long)]
        id: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    Disable {
        #[arg(long)]
        id: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    Test {
        #[arg(long)]
        id: String,
        #[arg(long)]
        source_channel_id: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum WebhooksCommand {
    List {
        #[arg(long)]
        guild_id: String,
    },
    Create {
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        channel_id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    Ensure {
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        channel_id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    Check {
        #[arg(long)]
        id: String,
    },
    Send {
        #[arg(long)]
        id: String,
        #[arg(long)]
        content: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum JobsCommand {
    List,
    Retry {
        #[arg(long)]
        id: String,
    },
    WebhookDeliveries {
        #[arg(long)]
        guild_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    EnqueueWebhookDelivery {
        #[arg(long)]
        id: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    EnqueueEventSourceIngest {
        #[arg(long)]
        id: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
    ScheduledAnnouncements {
        #[arg(long)]
        guild_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    ScheduleAnnouncement {
        /// Keep this post in Test mode even if Live is enabled before delivery.
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        guild_id: String,
        #[arg(long)]
        channel_id: String,
        #[arg(long)]
        content: String,
        #[arg(long)]
        scheduled_for: String,
        #[arg(long)]
        actor_user_id: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Setup { command } => setup(command),
        command => {
            let config = tjarvis_config::AppConfig::from_env()?;
            match command {
                Command::Status => status(&config).await,
                Command::Doctor => doctor(&config).await,
                Command::Setup { .. } => {
                    unreachable!("setup command handled before config loading")
                }
                Command::Discord { command } => discord(command, &config).await,
                Command::Db { command } => db(command, &config).await,
                Command::Backup { command } => backup(command, &config),
                Command::Config { command } => config_command(command, &config),
                Command::Translation { command } => translation(command, &config).await,
                Command::Webhooks { command } => webhooks(command, &config).await,
                Command::Jobs { command } => jobs(command, &config).await,
            }
        }
    }
}

fn setup(command: SetupCommand) -> Result<()> {
    match command {
        SetupCommand::DiscordEnv => {
            let script = Path::new("scripts/setup-v3-discord-env.sh");
            if !script.is_file() {
                bail!(
                    "setup script not found at {}; run from the TJARVIS V3 project root",
                    script.display()
                );
            }
            let status = ProcessCommand::new(script)
                .status()
                .context("failed to launch Discord env setup script")?;
            if !status.success() {
                bail!("Discord env setup script failed with status {status}");
            }
        }
    }
    Ok(())
}

async fn status(config: &tjarvis_config::AppConfig) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let check = tjarvis_db::check(&pool).await?;
    println!(
        "status=ok instance={} env={} write_mode={} database={} user={} postgres={}",
        config.instance_name,
        config.env,
        config.write_mode,
        check.database,
        check.user,
        check.server_version
    );
    Ok(())
}

async fn discord(command: DiscordCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    match command {
        DiscordCommand::InviteUrl => {
            let application_id = config
                .discord
                .application_id
                .as_deref()
                .context("DISCORD_APPLICATION_ID is not configured")?;
            let url = tjarvis_doctor::discord_invite_url(application_id)
                .context("DISCORD_APPLICATION_ID must be a Discord snowflake")?;
            println!("discord invite url: {url}");
            println!(
                "permissions={} scopes=bot,applications.commands",
                tjarvis_doctor::discord_invite_permissions()
            );
        }
        DiscordCommand::LiveSmokeChecklist => {
            print_live_smoke_checklist(config);
        }
        DiscordCommand::LiveSmokePreflight => {
            discord_live_smoke_preflight(config).await?;
        }
        DiscordCommand::Guilds => {
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            let guilds = client.guilds().await?;
            if guilds.is_empty() {
                println!("no guilds visible to the V3 bot");
            } else {
                for guild in guilds {
                    println!(
                        "{} name={} icon={}",
                        guild.guild_id,
                        guild.name.as_deref().unwrap_or("unknown"),
                        guild.icon_hash.as_deref().unwrap_or("none")
                    );
                }
            }
        }
        DiscordCommand::Channels { command } => {
            discord_channels(command, config).await?;
        }
    }
    Ok(())
}

fn print_live_smoke_checklist(config: &tjarvis_config::AppConfig) {
    let guild = config
        .discord
        .dev_guild_id
        .as_deref()
        .unwrap_or("$DISCORD_DEV_GUILD_ID");

    println!("discord_live_smoke_checklist");
    println!("1. Create a fresh V3 Discord Developer Portal bot and copy the bot token locally.");
    println!("2. Run: cargo run -p tjarvisctl -- setup discord-env");
    println!("3. Run: cargo run -p tjarvisctl -- discord live-smoke-preflight");
    println!("4. Invite the bot with: cargo run -p tjarvisctl -- discord invite-url");
    println!("5. Start the daemon: cargo run -p tjarvisd");
    println!("6. In Discord, run /tjarvis status and /tjarvis doctor in the test server.");
    println!("7. Sync channels: cargo run -p tjarvisctl -- discord channels sync --guild {guild}");
    println!(
        "8. Review channels: cargo run -p tjarvisctl -- discord channels doctor --guild {guild}"
    );
    println!(
        "9. Create/check target-channel webhooks with `cargo run -p tjarvisctl -- webhooks ...` while still test mode."
    );
    println!(
        "10. Create/test a minimal two-channel Translation Mesh group with `cargo run -p tjarvisctl -- translation groups ...`."
    );
    println!(
        "11. Switch live only after Doctor and channel checks are clear, then send one human test message."
    );
    println!(
        "12. Inspect: translation deliveries, webhook deliveries, message links, and reaction mirrors."
    );
}

async fn discord_live_smoke_preflight(config: &tjarvis_config::AppConfig) -> Result<()> {
    println!("discord_live_smoke_preflight");
    println!("instance: {}", config.instance_name);
    println!("env_write_mode: {}", config.write_mode);

    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let db_check = tjarvis_db::check(&pool).await?;
    println!(
        "database: ok database={} user={} postgres={}",
        db_check.database, db_check.user, db_check.server_version
    );

    let translation_client = tjarvis_translation::LibreTranslateClient::new(
        config.libretranslate_url.clone(),
        config
            .libretranslate_api_key
            .as_ref()
            .map(|secret| secret.expose_secret().to_owned()),
    )?;
    let translation_health = translation_client.health().await;
    println!(
        "libretranslate: {} languages={} error={}",
        translation_health.status,
        translation_health.supported_languages.len(),
        translation_health.error.as_deref().unwrap_or("none")
    );

    let report = tjarvis_doctor::run_initial(config, &pool).await;
    let blocked = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Blocked)
        .count();
    let warnings = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Warning)
        .count();
    println!(
        "doctor: overall={} blocked={} warning={}",
        readiness_label(report.overall),
        blocked,
        warnings
    );

    let discord_plan = tjarvis_discord::plan(config);
    println!(
        "discord_config: configured={} missing={}",
        discord_plan.configured,
        if discord_plan.missing.is_empty() {
            "none".to_owned()
        } else {
            discord_plan.missing.join(",")
        }
    );

    match config
        .discord
        .application_id
        .as_deref()
        .and_then(tjarvis_doctor::discord_invite_url)
    {
        Some(url) => println!("invite_url: {url}"),
        None => println!("invite_url: unavailable until DISCORD_APPLICATION_ID is configured"),
    }

    let mut cached_channel_count = 0_usize;
    let mut blocked_channel_count = 0_usize;
    let mut warning_channel_count = 0_usize;
    if let Some(guild_id) = config.discord.dev_guild_id.as_deref() {
        let channels = tjarvis_db::list_discord_channels_cache(&pool, guild_id).await?;
        cached_channel_count = channels.len();
        for channel in &channels {
            match channel_readiness(channel).0 {
                "blocked" => blocked_channel_count += 1,
                "warning" => warning_channel_count += 1,
                _ => {}
            }
        }
        println!(
            "channel_cache: guild={} channels={} blocked={} warning={}",
            guild_id, cached_channel_count, blocked_channel_count, warning_channel_count
        );
    } else {
        println!("channel_cache: unavailable until DISCORD_DEV_GUILD_ID is configured");
    }

    let requested = match config.discord.dev_guild_id.as_deref() {
        Some(guild_id) => requested_write_mode(&pool, guild_id).await?,
        None => None,
    };
    println!(
        "next_action: {}",
        live_smoke_next_action(
            config,
            &discord_plan,
            blocked,
            cached_channel_count,
            blocked_channel_count,
            requested.as_deref(),
        )
    );

    Ok(())
}

fn live_smoke_next_action(
    config: &tjarvis_config::AppConfig,
    discord_plan: &tjarvis_discord::DiscordPlan,
    doctor_blocked: usize,
    cached_channel_count: usize,
    blocked_channel_count: usize,
    requested: Option<&str>,
) -> String {
    if !discord_plan.configured {
        return "run `cargo run -p tjarvisctl -- setup discord-env` with the new V3 Discord bot token"
            .to_owned();
    }
    if doctor_blocked > 0 {
        return "run `cargo run -p tjarvisctl -- doctor` and clear blocked checks".to_owned();
    }
    if cached_channel_count == 0 {
        if let Some(guild_id) = config.discord.dev_guild_id.as_deref() {
            return format!(
                "run `cargo run -p tjarvisctl -- discord channels sync --guild {guild_id}`"
            );
        }
        return "configure DISCORD_DEV_GUILD_ID, then run channel sync".to_owned();
    }
    if blocked_channel_count > 0 {
        return "fix blocked channel permissions, then rerun channel sync".to_owned();
    }
    if !config.write_mode.allows_live_writes() {
        return "start `tjarvisd`, verify `/tjarvis status` and `/tjarvis doctor`, then switch live only after Doctor is clear"
            .to_owned();
    }
    if !config.write_mode.for_guild(requested).allows_live_writes() {
        return "guild is in Test mode. Review `/tjarvis status` and `/tjarvis doctor` first"
            .to_owned();
    }
    "verify target webhook and module readiness with `translation live-smoke-readiness`".to_owned()
}

async fn requested_write_mode(pool: &sqlx::PgPool, guild_id: &str) -> Result<Option<String>> {
    let setting = tjarvis_db::get_guild_setting(pool, guild_id, RUNTIME_WRITE_MODE_SETTING).await?;
    Ok(setting
        .as_ref()
        .and_then(|record| record.value.get("write_mode"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned))
}

async fn discord_channels(
    command: DiscordChannelsCommand,
    config: &tjarvis_config::AppConfig,
) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    match command {
        DiscordChannelsCommand::Sync { guild } => {
            let client = tjarvis_discord::DiscordRestClient::from_config(config)?;
            let guilds = client.guilds().await?;
            let guild_summary = guilds
                .iter()
                .find(|candidate| candidate.guild_id == guild)
                .cloned()
                .unwrap_or(tjarvis_discord::DiscordGuildSummary {
                    guild_id: guild.clone(),
                    name: None,
                    icon_hash: None,
                });
            let channels = client.guild_channels(&guild).await?;
            let roles = client.guild_roles(&guild).await?;
            let channel_upserts = channels
                .iter()
                .map(discord_channel_cache_upsert)
                .collect::<Vec<_>>();
            let role_upserts = roles
                .iter()
                .map(discord_role_cache_upsert)
                .collect::<Vec<_>>();
            let cached = tjarvis_db::sync_discord_channels_cache(
                &pool,
                tjarvis_db::DiscordGuildCacheUpsert {
                    guild_id: &guild_summary.guild_id,
                    name: guild_summary.name.as_deref(),
                    icon_hash: guild_summary.icon_hash.as_deref(),
                },
                &channel_upserts,
                None,
            )
            .await?;
            let cached_roles = tjarvis_db::sync_discord_roles_cache(
                &pool,
                tjarvis_db::DiscordGuildCacheUpsert {
                    guild_id: &guild_summary.guild_id,
                    name: guild_summary.name.as_deref(),
                    icon_hash: guild_summary.icon_hash.as_deref(),
                },
                &role_upserts,
                None,
            )
            .await?;
            println!(
                "synced {} channel(s) and {} role(s) for guild {}",
                cached.len(),
                cached_roles.len(),
                guild
            );
        }
        DiscordChannelsCommand::List { guild } => {
            let channels = tjarvis_db::list_discord_channels_cache(&pool, &guild).await?;
            if channels.is_empty() {
                println!("no cached channels found; run `tjarvisctl discord channels sync --guild {guild}`");
            } else {
                print_channel_list(&channels);
            }
        }
        DiscordChannelsCommand::Doctor { guild } => {
            let channels = tjarvis_db::list_discord_channels_cache(&pool, &guild).await?;
            if channels.is_empty() {
                println!("blocked: no cached channels found for guild {guild}; run channel sync");
            } else {
                for channel in channels {
                    let status = channel_readiness(&channel);
                    println!(
                        "{} #{} type={} ready={} fix={}",
                        channel.channel_id,
                        channel.name.as_deref().unwrap_or("unknown"),
                        channel.kind,
                        status.0,
                        status.1
                    );
                }
            }
        }
    }
    Ok(())
}

fn discord_channel_cache_upsert(
    channel: &tjarvis_discord::DiscordChannelSummary,
) -> tjarvis_db::DiscordChannelCacheUpsert<'_> {
    tjarvis_db::DiscordChannelCacheUpsert {
        guild_id: &channel.guild_id,
        channel_id: &channel.channel_id,
        parent_channel_id: channel.parent_channel_id.as_deref(),
        name: channel.name.as_deref(),
        kind: &channel.kind,
        position: channel.position,
        nsfw: channel.nsfw,
        permission_summary_json: channel.permission_summary.clone(),
        bot_can_view: channel.bot_can_view,
        bot_can_send_messages: channel.bot_can_send_messages,
        bot_can_manage_messages: channel.bot_can_manage_messages,
        bot_can_read_message_history: channel.bot_can_read_message_history,
        bot_can_manage_webhooks: channel.bot_can_manage_webhooks,
        bot_can_add_reactions: channel.bot_can_add_reactions,
        bot_can_embed_links: channel.bot_can_embed_links,
        bot_can_attach_files: channel.bot_can_attach_files,
        bot_can_use_external_emojis: channel.bot_can_use_external_emojis,
        last_error: channel.last_error.as_deref(),
    }
}

fn discord_role_cache_upsert(
    role: &tjarvis_discord::DiscordRoleSummary,
) -> tjarvis_db::DiscordRoleCacheUpsert<'_> {
    tjarvis_db::DiscordRoleCacheUpsert {
        guild_id: &role.guild_id,
        role_id: &role.role_id,
        name: role.name.as_deref(),
        position: role.position,
        permissions: role.permissions.as_deref(),
    }
}

fn print_channel_list(channels: &[tjarvis_db::DiscordChannelCacheRecord]) {
    let mut current_parent: Option<&str> = None;
    for channel in channels {
        let parent = channel.parent_channel_id.as_deref();
        if parent != current_parent {
            current_parent = parent;
            println!();
            println!("# category: {}", parent.unwrap_or("uncategorized"));
        }
        let status = channel_readiness(channel);
        println!(
            "  #{} {:<14} lang={} mesh={} webhooks={} ready={}",
            channel.name.as_deref().unwrap_or("unknown"),
            channel.kind,
            channel
                .translation_language_code
                .as_deref()
                .unwrap_or("none"),
            channel.translation_mesh_count,
            if channel.webhook_healthy {
                "ok"
            } else if channel.webhook_exists {
                "warning"
            } else {
                "none"
            },
            status.0
        );
    }
}

fn channel_readiness(
    channel: &tjarvis_db::DiscordChannelCacheRecord,
) -> (&'static str, &'static str) {
    if !channel.bot_can_view {
        return (
            "blocked",
            "grant View Channel to the TJARVIS role and sync channels again",
        );
    }
    if matches!(
        channel.kind.as_str(),
        "text" | "announcement" | "forum" | "media"
    ) {
        if !channel.bot_can_send_messages {
            return ("blocked", "grant Send Messages to the TJARVIS role");
        }
        if !channel.bot_can_read_message_history {
            return ("blocked", "grant Read Message History to the TJARVIS role");
        }
        if !channel.bot_can_manage_webhooks {
            return ("blocked", "grant Manage Webhooks to the TJARVIS role");
        }
        if !channel.bot_can_add_reactions {
            return ("warning", "grant Add Reactions for reaction sync");
        }
        if !channel.bot_can_embed_links {
            return ("warning", "grant Embed Links for richer translated output");
        }
    }
    ("ok", "none")
}

async fn doctor(config: &tjarvis_config::AppConfig) -> Result<()> {
    println!("doctor: initial checks");
    println!("instance: {}", config.instance_name);
    println!("admin_bind: {}", config.bind_addr);
    println!("write_mode: {}", config.write_mode);
    println!("discord_token_present: {}", config.discord.token.is_some());
    println!(
        "discord_application_id_present: {}",
        config.discord.application_id.is_some()
    );
    println!(
        "discord_dev_guild_id_present: {}",
        config.discord.dev_guild_id.is_some()
    );
    let discord_plan = tjarvis_discord::plan(config);
    println!("discord_configured: {}", discord_plan.configured);
    println!("discord_missing: {}", discord_plan.missing.join(","));
    println!(
        "discord_required_intents: {}",
        discord_plan.required_intents.join(",")
    );
    println!(
        "discord_initial_command_count: {}",
        discord_plan.initial_commands.len()
    );

    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let report = tjarvis_doctor::run_initial(config, &pool).await;
    println!("doctor_overall: {}", readiness_label(report.overall));
    for check in report.checks {
        println!(
            "check key={} status={} message={}",
            check.key,
            readiness_label(check.status),
            check.message
        );
        if let Some(fix) = check.fix {
            println!("fix key={} hint={}", check.key, fix);
        }
    }
    Ok(())
}

fn readiness_label(readiness: tjarvis_core::Readiness) -> &'static str {
    match readiness {
        tjarvis_core::Readiness::Ok => "ok",
        tjarvis_core::Readiness::Warning => "warning",
        tjarvis_core::Readiness::Blocked => "blocked",
    }
}

async fn db(command: DbCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;

    match command {
        DbCommand::Migrate => {
            tjarvis_db::run_migrations(&pool).await?;
            println!("database migrations applied");
        }
        DbCommand::Check => {
            let check = tjarvis_db::check(&pool).await?;
            println!(
                "database ok: database={} user={} postgres={}",
                check.database, check.user, check.server_version
            );
        }
        DbCommand::PruneStaleGuilds {
            confirm,
            actor_user_id,
        } => {
            if confirm != "TJARVIS_V3_PRUNE_STALE_GUILDS" {
                bail!("refusing to prune stale guilds without exact confirmation");
            }
            let stale = tjarvis_db::list_non_snowflake_guild_ids(&pool).await?;
            if stale.is_empty() {
                println!("no stale guild cache rows found");
                return Ok(());
            }
            println!("stale guild cache rows:");
            for guild_id in &stale {
                println!("  {guild_id}");
            }
            let pruned =
                tjarvis_db::prune_non_snowflake_guilds(&pool, actor_user_id.as_deref()).await?;
            println!("pruned {} stale guild cache row(s)", pruned.len());
        }
        DbCommand::ResetDev => {
            if config.env == "production" {
                bail!("db reset-dev refuses to run in production");
            }
            bail!("db reset-dev is not implemented yet; refusing to destroy database state");
        }
    }

    Ok(())
}

fn backup(command: BackupCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    match command {
        BackupCommand::Create => {
            let backup = tjarvis_db::backups::create(
                &config.backup_dir,
                config.database_url.expose_secret(),
                &config.env,
            )?;
            println!(
                "backup created: {} bytes={}",
                backup.path.display(),
                backup.size_bytes
            );
            Ok(())
        }
        BackupCommand::List => backup_list(config),
        BackupCommand::Verify { file } => {
            tjarvis_db::backups::verify_local(
                &file,
                config.database_url.expose_secret(),
                &config.env,
            )?;
            println!("backup verified: {}", file.display());
            Ok(())
        }
        BackupCommand::Restore {
            file,
            confirm_database,
        } => {
            // AppConfig supplies development defaults for ordinary commands.
            // Never use an implicit environment or database for a destructive restore.
            for key in ["TJARVIS_ENV", "DATABASE_URL"] {
                if !std::env::var(key).is_ok_and(|value| !value.trim().is_empty()) {
                    bail!("backup restore requires an explicit {key}");
                }
            }
            tjarvis_db::backups::restore(
                &file,
                config.database_url.expose_secret(),
                &config.env,
                &confirm_database,
            )?;
            println!("backup restored: {}", file.display());
            Ok(())
        }
    }
}

fn backup_list(config: &tjarvis_config::AppConfig) -> Result<()> {
    if !config.backup_dir.exists() {
        println!(
            "no backups: directory does not exist ({})",
            config.backup_dir.display()
        );
        return Ok(());
    }

    let mut entries = fs::read_dir(&config.backup_dir)
        .with_context(|| {
            format!(
                "failed to read backup directory {}",
                config.backup_dir.display()
            )
        })?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = entry.metadata().ok()?;
            if metadata.is_file() && path.extension().is_some_and(|ext| ext == "dump") {
                Some((path, metadata.len(), metadata.modified().ok()))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    entries.sort_by_key(|entry| Reverse(entry.2));

    if entries.is_empty() {
        println!("no backups found in {}", config.backup_dir.display());
    } else {
        for (path, size, _) in entries {
            println!("{} bytes={size}", path.display());
        }
    }

    Ok(())
}

fn config_command(command: ConfigCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    match command {
        ConfigCommand::Validate => {
            config.validate_initial()?;
            println!(
                "config ok: instance={} bind_addr={} write_mode={}",
                config.instance_name, config.bind_addr, config.write_mode
            );
        }
        ConfigCommand::Snapshot => println!("config snapshot is planned; no snapshot was written"),
    }
    Ok(())
}

async fn translation(
    command: TranslationCommand,
    config: &tjarvis_config::AppConfig,
) -> Result<()> {
    let client = tjarvis_translation::LibreTranslateClient::new(
        config.libretranslate_url.clone(),
        config
            .libretranslate_api_key
            .as_ref()
            .map(|secret| secret.expose_secret().to_owned()),
    )?;

    match command {
        TranslationCommand::Languages => {
            let languages = client.languages().await?;
            println!("languages={}", languages.len());
            for language in languages {
                println!(
                    "{} {} targets={}",
                    language.code,
                    language.name,
                    language.targets.len()
                );
            }
        }
        TranslationCommand::Test { from, to, text } => {
            let translated = client.translate(&from, &to, &text).await?;
            println!(
                "translation ok: from={from} to={to} input_chars={} output_chars={}",
                text.chars().count(),
                translated.translated_text.chars().count()
            );
            println!("{}", translated.translated_text);
        }
        TranslationCommand::Deliveries { guild_id, limit } => {
            let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
            let deliveries =
                tjarvis_db::list_translation_deliveries(&pool, guild_id.as_deref(), limit).await?;
            if deliveries.is_empty() {
                println!("no translation deliveries found");
            } else {
                for delivery in deliveries {
                    println!(
                        "{} guild={} source={}/{} target={}/{} route={} group={} status={} test_mode={} translated_message={} error={}",
                        delivery.id,
                        delivery.guild_id.as_deref().unwrap_or("none"),
                        delivery.source_channel_id,
                        delivery.source_message_id,
                        delivery.target_channel_id,
                        delivery.target_language.as_deref().unwrap_or("unknown"),
                        delivery.route_id.map(|id| id.to_string()).unwrap_or_else(|| "none".to_owned()),
                        delivery.group_id.map(|id| id.to_string()).unwrap_or_else(|| "none".to_owned()),
                        delivery.status,
                        delivery.dry_run,
                        delivery.translated_message_id.as_deref().unwrap_or("none"),
                        delivery.error.as_deref().unwrap_or("none"),
                    );
                }
            }
        }
        TranslationCommand::EnqueueDelivery { id, actor_user_id } => {
            let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
            let id = uuid::Uuid::parse_str(&id).context("invalid translation delivery id")?;
            match tjarvis_db::enqueue_translation_delivery_job(
                &pool,
                id,
                actor_user_id.as_deref(),
            )
            .await?
            {
                Some(result) => println!(
                    "translation delivery queued: delivery={} status={} test_mode={} webhook_delivery={} job={} kind={}",
                    result.translation_delivery.id,
                    result.translation_delivery.status,
                    result.translation_delivery.dry_run,
                    result.webhook_delivery.id,
                    result.job.id,
                    result.job.job_kind,
                ),
                None => println!("translation delivery not found: {id}"),
            }
        }
        TranslationCommand::MessageLinks {
            guild_id,
            original_message_id,
            limit,
        } => {
            let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
            let links = tjarvis_db::list_message_links(
                &pool,
                guild_id.as_deref(),
                original_message_id.as_deref(),
                limit,
            )
            .await?;
            if links.is_empty() {
                println!("no message links found");
            } else {
                for link in links {
                    println!(
                        "{} guild={} module={} relation={} original={}/{} linked={}/{}",
                        link.id,
                        link.guild_id.as_deref().unwrap_or("none"),
                        link.module_key,
                        link.relation,
                        link.original_channel_id,
                        link.original_message_id,
                        link.linked_channel_id,
                        link.linked_message_id,
                    );
                }
            }
        }
        TranslationCommand::ReactionMirrors { guild_id, limit } => {
            let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
            let mirrors =
                tjarvis_db::list_translation_reaction_mirrors(&pool, guild_id.as_deref(), limit)
                    .await?;
            if mirrors.is_empty() {
                println!("no translation reaction mirrors found");
            } else {
                for mirror in mirrors {
                    println!(
                        "{} guild={} action={} emoji={} source={}/{} target={}/{} status={} test_mode={} job={} error={}",
                        mirror.id,
                        mirror.guild_id.as_deref().unwrap_or("none"),
                        mirror.action,
                        mirror.emoji,
                        mirror.source_channel_id,
                        mirror.source_message_id,
                        mirror.target_channel_id,
                        mirror.target_message_id,
                        mirror.status,
                        mirror.dry_run,
                        mirror.job_id.map(|id| id.to_string()).unwrap_or_else(|| "none".to_owned()),
                        mirror.error.as_deref().unwrap_or("none"),
                    );
                }
            }
        }
        TranslationCommand::Groups { command } => {
            translation_groups(command, config).await?;
        }
        TranslationCommand::LiveSmokeReadiness {
            guild_id,
            source_channel_id,
            target_channel_id,
        } => {
            translation_live_smoke_readiness(
                config,
                &guild_id,
                &source_channel_id,
                &target_channel_id,
            )
            .await?;
        }
        TranslationCommand::LiveSmokeObserve {
            guild_id,
            source_channel_id,
            target_channel_id,
            limit,
        } => {
            translation_live_smoke_observe(
                config,
                &guild_id,
                &source_channel_id,
                &target_channel_id,
                limit,
            )
            .await?;
        }
    }
    Ok(())
}

async fn translation_live_smoke_observe(
    config: &tjarvis_config::AppConfig,
    guild_id: &str,
    source_channel_id: &str,
    target_channel_id: &str,
    limit: i64,
) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let bounded_limit = limit.clamp(1, 200);

    let translation_deliveries =
        tjarvis_db::list_translation_deliveries(&pool, Some(guild_id), bounded_limit).await?;
    let matching_translations = translation_deliveries
        .iter()
        .filter(|delivery| {
            delivery.source_channel_id == source_channel_id
                && delivery.target_channel_id == target_channel_id
        })
        .collect::<Vec<_>>();

    let webhook_deliveries =
        tjarvis_db::list_webhook_deliveries(&pool, Some(guild_id), bounded_limit).await?;
    let matching_webhooks = webhook_deliveries
        .iter()
        .filter(|delivery| delivery.channel_id.as_deref() == Some(target_channel_id))
        .collect::<Vec<_>>();

    let message_links =
        tjarvis_db::list_message_links(&pool, Some(guild_id), None, bounded_limit).await?;
    let matching_links = message_links
        .iter()
        .filter(|link| {
            link.module_key == "translation"
                && link.original_channel_id == source_channel_id
                && link.linked_channel_id == target_channel_id
        })
        .collect::<Vec<_>>();

    let reaction_mirrors =
        tjarvis_db::list_translation_reaction_mirrors(&pool, Some(guild_id), bounded_limit).await?;
    let matching_mirrors = reaction_mirrors
        .iter()
        .filter(|mirror| {
            (mirror.source_channel_id == source_channel_id
                && mirror.target_channel_id == target_channel_id)
                || (mirror.source_channel_id == target_channel_id
                    && mirror.target_channel_id == source_channel_id)
        })
        .collect::<Vec<_>>();

    println!("translation_live_smoke_observe");
    println!("guild: {guild_id}");
    println!("source_channel: {source_channel_id}");
    println!("target_channel: {target_channel_id}");
    println!("limit: {bounded_limit}");
    println!(
        "translation_deliveries: matching={} recent={}",
        matching_translations.len(),
        translation_deliveries.len()
    );
    for delivery in matching_translations.iter().take(5) {
        println!(
            "translation_delivery: id={} status={} test_mode={} source_message={} translated_message={} target_language={} error={}",
            delivery.id,
            delivery.status,
            delivery.dry_run,
            delivery.source_message_id,
            delivery.translated_message_id.as_deref().unwrap_or("none"),
            delivery.target_language.as_deref().unwrap_or("unknown"),
            delivery.error.as_deref().unwrap_or("none")
        );
    }

    println!(
        "webhook_deliveries: matching_target={} recent={}",
        matching_webhooks.len(),
        webhook_deliveries.len()
    );
    for delivery in matching_webhooks.iter().take(5) {
        println!(
            "webhook_delivery: id={} module={} status={} test_mode={} webhook={} discord_message={} error={}",
            delivery.id,
            delivery.module_key,
            delivery.status,
            delivery.dry_run,
            delivery.webhook_id.map(|id| id.to_string()).unwrap_or_else(|| "none".to_owned()),
            delivery.discord_message_id.as_deref().unwrap_or("none"),
            delivery.error.as_deref().unwrap_or("none")
        );
    }

    println!(
        "message_links: matching_translation={} recent={}",
        matching_links.len(),
        message_links.len()
    );
    for link in matching_links.iter().take(5) {
        println!(
            "message_link: id={} original_message={} linked_message={} relation={}",
            link.id, link.original_message_id, link.linked_message_id, link.relation
        );
    }

    println!(
        "reaction_mirrors: matching_pair={} recent={}",
        matching_mirrors.len(),
        reaction_mirrors.len()
    );
    for mirror in matching_mirrors.iter().take(5) {
        println!(
            "reaction_mirror: id={} action={} emoji={} status={} test_mode={} source_message={} target_message={} error={}",
            mirror.id,
            mirror.action,
            mirror.emoji,
            mirror.status,
            mirror.dry_run,
            mirror.source_message_id,
            mirror.target_message_id,
            mirror.error.as_deref().unwrap_or("none")
        );
    }

    let live_translation_sent = matching_translations.iter().any(|delivery| {
        delivery.status == "sent" && !delivery.dry_run && delivery.translated_message_id.is_some()
    });
    let live_webhook_sent = matching_webhooks.iter().any(|delivery| {
        delivery.module_key == "translation"
            && delivery.status == "sent"
            && !delivery.dry_run
            && delivery.discord_message_id.is_some()
    });
    let message_link_present = !matching_links.is_empty();

    println!("live_translation_sent: {live_translation_sent}");
    println!("live_webhook_sent: {live_webhook_sent}");
    println!("message_link_present: {message_link_present}");
    println!(
        "ready_for_reply_reaction_smoke: {}",
        live_translation_sent && live_webhook_sent && message_link_present
    );
    println!(
        "next_action: {}",
        observe_next_action(
            live_translation_sent,
            live_webhook_sent,
            message_link_present
        )
    );

    Ok(())
}

fn observe_next_action(
    live_translation_sent: bool,
    live_webhook_sent: bool,
    message_link_present: bool,
) -> &'static str {
    if live_translation_sent && live_webhook_sent && message_link_present {
        "reply/react to the translated message, then inspect reaction mirrors"
    } else if !live_translation_sent {
        "send one human message in the source channel after live readiness is true"
    } else if !live_webhook_sent {
        "inspect translation webhook delivery status and retry if needed"
    } else {
        "inspect message link materialization for the sent translation"
    }
}

async fn translation_live_smoke_readiness(
    config: &tjarvis_config::AppConfig,
    guild_id: &str,
    source_channel_id: &str,
    target_channel_id: &str,
) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();

    println!("translation_live_smoke_readiness");
    println!("guild: {guild_id}");
    println!("source_channel: {source_channel_id}");
    println!("target_channel: {target_channel_id}");
    println!("env_write_mode: {}", config.write_mode);

    match get_json(config, "/ready").await {
        Ok(value) => println!(
            "daemon_ready: status={} database_ready={}",
            value
                .get("status")
                .and_then(|value| value.as_str())
                .unwrap_or("unknown"),
            value
                .get("database_ready")
                .and_then(|value| value.as_bool())
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_owned())
        ),
        Err(error) => {
            println!("daemon_ready: error={error}");
            blockers.push("start tjarvisd and confirm /ready is reachable".to_owned());
        }
    }

    let report = tjarvis_doctor::run_initial(config, &pool).await;
    let doctor_blocked = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Blocked)
        .count();
    let doctor_warnings = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Warning)
        .count();
    println!(
        "doctor: overall={} blocked={} warning={}",
        readiness_label(report.overall),
        doctor_blocked,
        doctor_warnings
    );
    if doctor_blocked > 0 {
        blockers.push("clear blocked Doctor checks".to_owned());
    }

    let channels = tjarvis_db::list_discord_channels_cache(&pool, guild_id).await?;
    let source_channel = channels
        .iter()
        .find(|channel| channel.channel_id == source_channel_id);
    let target_channel = channels
        .iter()
        .find(|channel| channel.channel_id == target_channel_id);
    check_live_smoke_channel("source", source_channel, &mut blockers, &mut warnings);
    check_live_smoke_channel("target", target_channel, &mut blockers, &mut warnings);

    let groups = tjarvis_db::list_translation_groups(&pool, guild_id).await?;
    let mut matching_groups = Vec::new();
    for group in groups {
        if !group.enabled {
            continue;
        }
        let group_channels = tjarvis_db::list_translation_group_channels(&pool, group.id).await?;
        let has_source = group_channels
            .iter()
            .any(|channel| channel.channel_id == source_channel_id);
        let has_target = group_channels
            .iter()
            .any(|channel| channel.channel_id == target_channel_id);
        if has_source && has_target {
            matching_groups.push((group, group_channels));
        }
    }
    match matching_groups.as_slice() {
        [] => blockers.push(
            "enable a Translation Mesh group containing source and target channels".to_owned(),
        ),
        [(group, channels)] => {
            let channel_summary = channels
                .iter()
                .map(|channel| format!("{}:{}", channel.channel_id, channel.language))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "mesh_group: id={} name={} channels={}",
                group.id, group.name, channel_summary
            );
        }
        groups => {
            warnings.push(format!(
                "{} enabled mesh groups contain both source and target; keep one smoke mesh active",
                groups.len()
            ));
            let (group, channels) = &groups[0];
            let channel_summary = channels
                .iter()
                .map(|channel| format!("{}:{}", channel.channel_id, channel.language))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "mesh_group: id={} name={} channels={} note=multiple_matches",
                group.id, group.name, channel_summary
            );
        }
    }

    let mesh_doctor = build_translation_mesh_doctor(&pool, guild_id).await?;
    println!("mesh_doctor: status={}", mesh_doctor.status);
    for issue in &mesh_doctor.issues {
        println!(
            "mesh_doctor_issue: channel={} status={} issue={} fix={} languages={}",
            issue.channel_id,
            issue.status,
            issue.issue,
            issue.fix,
            issue.languages.join(",")
        );
    }
    if mesh_doctor.status == "blocked" {
        blockers.push("clear Translation Mesh Doctor issues".to_owned());
    }

    let requested = requested_write_mode(&pool, guild_id).await?;
    let guild_mode = requested
        .as_deref()
        .and_then(|value| value.parse::<WriteMode>().ok())
        .unwrap_or_default();
    println!("guild_requested_write_mode: {guild_mode}");
    if !config.write_mode.allows_live_writes() {
        blockers.push("set TJARVIS_WRITE_MODE=live and restart tjarvisd".to_owned());
    }

    match tjarvis_db::get_active_webhook_for_channel(&pool, guild_id, target_channel_id).await? {
        Some(webhook) => println!(
            "target_webhook: id={} status={} discord_webhook_id={}",
            webhook.id,
            webhook.status,
            webhook.discord_webhook_id.as_deref().unwrap_or("none")
        ),
        None => blockers.push(
            "create/check an active Discord webhook for the target channel after enabling TJARVIS_WRITE_MODE=live"
                .to_owned(),
        ),
    }

    if !guild_mode.allows_live_writes() {
        blockers.push("run `/tjarvis live` in the V3 test server".to_owned());
    }
    for module in [
        tjarvis_translation::MODULE_KEY,
        tjarvis_webhooks::MODULE_KEY,
    ] {
        if !tjarvis_db::guild_allows_module(&pool, guild_id, module).await? {
            blockers.push(format!("guild or {module} module is disabled"));
        }
    }

    for warning in &warnings {
        println!("warning: {warning}");
    }
    for blocker in &blockers {
        println!("blocker: {blocker}");
    }
    println!("ready_for_live_message: {}", blockers.is_empty());
    println!("next_action: {}", live_translation_next_action(&blockers));

    Ok(())
}

fn check_live_smoke_channel(
    label: &str,
    channel: Option<&tjarvis_db::DiscordChannelCacheRecord>,
    blockers: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    let Some(channel) = channel else {
        blockers.push(format!(
            "{label} channel is missing from Discord channel cache"
        ));
        return;
    };
    let readiness = channel_readiness(channel);
    println!(
        "{label}_channel: id={} name={} kind={} language={} mesh={} single_routes={} ready={}",
        channel.channel_id,
        channel.name.as_deref().unwrap_or("unknown"),
        channel.kind,
        channel
            .translation_language_code
            .as_deref()
            .unwrap_or("none"),
        channel.translation_mesh_count,
        channel.single_route_count,
        readiness.0
    );
    if readiness.0 == "blocked" {
        blockers.push(format!("{label} channel permission issue: {}", readiness.1));
    } else if readiness.0 == "warning" {
        warnings.push(format!(
            "{label} channel permission warning: {}",
            readiness.1
        ));
    }
    if channel.single_route_count > 0 {
        blockers.push(format!(
            "{label} channel has single-route overlap; clear mesh Doctor issues"
        ));
    }
}

#[derive(Default)]
struct TranslationMeshChannelState {
    enabled_mesh_count: usize,
    enabled_route_count: usize,
    languages: BTreeSet<String>,
}

struct TranslationMeshDoctorIssue {
    channel_id: String,
    status: &'static str,
    issue: &'static str,
    fix: &'static str,
    languages: Vec<String>,
}

struct TranslationMeshDoctorReport {
    status: &'static str,
    issues: Vec<TranslationMeshDoctorIssue>,
}

async fn build_translation_mesh_doctor(
    pool: &sqlx::PgPool,
    guild_id: &str,
) -> Result<TranslationMeshDoctorReport> {
    let mut channels = HashMap::<String, TranslationMeshChannelState>::new();

    for route in tjarvis_db::list_translation_routes(pool, guild_id).await? {
        if route.enabled {
            let source = channels.entry(route.source_channel_id).or_default();
            source.enabled_route_count += 1;
            source.languages.insert(route.source_language);

            let target = channels.entry(route.target_channel_id).or_default();
            target.enabled_route_count += 1;
            target.languages.insert(route.target_language);
        }
    }

    for group in tjarvis_db::list_translation_groups(pool, guild_id).await? {
        let group_channels = tjarvis_db::list_translation_group_channels(pool, group.id).await?;
        if group.enabled {
            for channel in group_channels {
                let state = channels.entry(channel.channel_id).or_default();
                state.enabled_mesh_count += 1;
                state.languages.insert(channel.language);
            }
        }
    }

    let mut issues = Vec::new();
    let mut channel_states = channels.into_iter().collect::<Vec<_>>();
    channel_states.sort_by(|left, right| left.0.cmp(&right.0));
    for (channel_id, state) in channel_states {
        let languages = state.languages.iter().cloned().collect::<Vec<_>>();
        if state.enabled_mesh_count > 1 {
            issues.push(TranslationMeshDoctorIssue {
                channel_id: channel_id.clone(),
                status: "blocked",
                issue: "channel_in_multiple_enabled_meshes",
                fix: "Keep each channel in one enabled mesh group.",
                languages: languages.clone(),
            });
        }
        if state.enabled_mesh_count > 0 && state.enabled_route_count > 0 {
            issues.push(TranslationMeshDoctorIssue {
                channel_id: channel_id.clone(),
                status: "blocked",
                issue: "mesh_and_single_route_overlap",
                fix: "Disable either the mesh membership or the overlapping single route.",
                languages: languages.clone(),
            });
        }
        if languages.len() > 1 {
            issues.push(TranslationMeshDoctorIssue {
                channel_id,
                status: "warning",
                issue: "multiple_language_assignments",
                fix: "Use one language per channel before live mesh fanout.",
                languages,
            });
        }
    }

    let status = if issues.iter().any(|issue| issue.status == "blocked") {
        "blocked"
    } else if issues.is_empty() {
        "ok"
    } else {
        "warning"
    };

    Ok(TranslationMeshDoctorReport { status, issues })
}

async fn get_json(config: &tjarvis_config::AppConfig, path: &str) -> Result<serde_json::Value> {
    let url = format!(
        "{}/{}",
        config.public_base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .context("failed to call local tjarvisd API")?;
    let status = response.status();
    let body = response
        .text()
        .await
        .context("failed to read tjarvisd API response body")?;
    if !status.is_success() {
        bail!("local tjarvisd API returned HTTP {status}: {body}");
    }
    serde_json::from_str(&body).context("local tjarvisd API returned invalid JSON")
}

fn live_translation_next_action(blockers: &[String]) -> String {
    if blockers.is_empty() {
        return "send one human message in the source channel and inspect translation/webhook/message-link receipts"
            .to_owned();
    }
    blockers
        .first()
        .cloned()
        .unwrap_or_else(|| "review blockers".to_owned())
}

async fn translation_groups(
    command: TranslationGroupsCommand,
    config: &tjarvis_config::AppConfig,
) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    match command {
        TranslationGroupsCommand::List { guild_id } => {
            let groups = tjarvis_db::list_translation_groups(&pool, &guild_id).await?;
            if groups.is_empty() {
                println!("no translation groups found for guild {guild_id}");
            } else {
                for group in groups {
                    print_translation_group(&pool, group).await?;
                }
            }
        }
        TranslationGroupsCommand::Create {
            guild_id,
            name,
            channels,
            actor_user_id,
        } => {
            if channels.len() < 2 {
                bail!("translation groups require at least two --channel values");
            }
            let channels = channels
                .iter()
                .map(|value| parse_translation_group_channel(value))
                .collect::<Result<Vec<_>>>()?;
            let group = tjarvis_db::create_translation_group(
                &pool,
                guild_id.trim(),
                name.trim(),
                &channels,
                actor_user_id.as_deref(),
            )
            .await?;
            println!(
                "translation group created: id={} guild={} name={} enabled={}",
                group.id, group.guild_id, group.name, group.enabled
            );
            print_translation_group(&pool, group).await?;
        }
        TranslationGroupsCommand::Enable { id, actor_user_id } => {
            set_translation_group_enabled(&pool, &id, true, actor_user_id.as_deref()).await?;
        }
        TranslationGroupsCommand::Disable { id, actor_user_id } => {
            set_translation_group_enabled(&pool, &id, false, actor_user_id.as_deref()).await?;
        }
        TranslationGroupsCommand::Test {
            id,
            source_channel_id,
        } => {
            let id = uuid::Uuid::parse_str(&id).context("invalid translation group id")?;
            let group = tjarvis_db::get_translation_group(&pool, id)
                .await?
                .with_context(|| format!("translation group not found: {id}"))?;
            let channels = tjarvis_db::list_translation_group_channels(&pool, group.id).await?;
            if channels.is_empty() {
                bail!("translation group has no channels");
            }
            let fanout_channels = channels
                .iter()
                .map(|channel| tjarvis_translation::TranslationGroupChannel {
                    channel_id: channel.channel_id.clone(),
                    language: channel.language.clone(),
                })
                .collect::<Vec<_>>();
            let source_channel_id = source_channel_id.unwrap_or_else(|| {
                fanout_channels
                    .first()
                    .expect("channels is not empty")
                    .channel_id
                    .clone()
            });
            let plans = tjarvis_translation::plan_group_fanout(
                &fanout_channels,
                &source_channel_id,
                &tjarvis_translation::MessageContext::user_message(),
                true,
            );
            if plans.is_empty() {
                bail!("translation group fanout could not be planned");
            }

            for plan in plans {
                let draft = tjarvis_db::TranslationGroupDeliveryDraft {
                    source_channel_id: plan.source_channel_id.clone(),
                    target_channel_id: plan.target_channel_id.clone(),
                    source_language: plan.source_language.clone(),
                    target_language: plan.target_language.clone(),
                    status: "dry_run".to_owned(),
                    dry_run: true,
                };
                let delivery_id =
                    tjarvis_db::record_translation_group_test_delivery(&pool, &group, &draft)
                        .await?;
                println!(
                    "translation group test mode delivery: id={} group={} source={}/{} target={}/{}",
                    delivery_id,
                    group.id,
                    plan.source_channel_id,
                    plan.source_language,
                    plan.target_channel_id,
                    plan.target_language
                );
            }
        }
    }
    Ok(())
}

fn parse_translation_group_channel(value: &str) -> Result<tjarvis_db::NewTranslationGroupChannel> {
    let (channel_id, language) = value.split_once(':').with_context(|| {
        format!("--channel must be formatted as <channel_id>:<language>: {value}")
    })?;
    let channel_id = channel_id.trim();
    let language = language.trim();
    if channel_id.is_empty() || language.is_empty() {
        bail!("--channel must include a non-empty channel id and language");
    }
    Ok(tjarvis_db::NewTranslationGroupChannel {
        channel_id: channel_id.to_owned(),
        language: language.to_owned(),
    })
}

async fn set_translation_group_enabled(
    pool: &sqlx::PgPool,
    id: &str,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<()> {
    let id = uuid::Uuid::parse_str(id).context("invalid translation group id")?;
    match tjarvis_db::set_translation_group_enabled(pool, id, enabled, actor_user_id).await? {
        Some(group) => {
            println!(
                "translation group updated: id={} guild={} name={} enabled={}",
                group.id, group.guild_id, group.name, group.enabled
            );
        }
        None => println!("translation group not found: {id}"),
    }
    Ok(())
}

async fn print_translation_group(
    pool: &sqlx::PgPool,
    group: tjarvis_db::TranslationGroupRecord,
) -> Result<()> {
    let channels = tjarvis_db::list_translation_group_channels(pool, group.id).await?;
    let channel_summary = channels
        .iter()
        .map(|channel| format!("{}:{}", channel.channel_id, channel.language))
        .collect::<Vec<_>>()
        .join(",");
    println!(
        "{} guild={} name={} enabled={} channels={}",
        group.id, group.guild_id, group.name, group.enabled, channel_summary
    );
    Ok(())
}

async fn webhooks(command: WebhooksCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    match command {
        WebhooksCommand::List { guild_id } => {
            let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
            let webhooks = tjarvis_db::list_webhooks(&pool, &guild_id).await?;
            if webhooks.is_empty() {
                println!("no webhooks found for guild {guild_id}");
            } else {
                for webhook in webhooks {
                    print_webhook_record(&webhook);
                }
            }
        }
        WebhooksCommand::Create {
            guild_id,
            channel_id,
            name,
            actor_user_id,
        } => {
            let payload = serde_json::json!({
                "guild_id": guild_id,
                "channel_id": channel_id,
                "name": name,
                "actor_user_id": actor_user_id,
            });
            let response = post_admin_json(config, "/api/webhooks", payload).await?;
            print_webhook_api_response("webhook created", &response);
        }
        WebhooksCommand::Ensure {
            guild_id,
            channel_id,
            name,
            actor_user_id,
        } => {
            ensure_webhook(
                config,
                &guild_id,
                &channel_id,
                &name,
                actor_user_id.as_deref(),
            )
            .await?;
        }
        WebhooksCommand::Check { id } => {
            let response = post_admin_json(
                config,
                &format!("/api/webhooks/{id}/check"),
                serde_json::json!({}),
            )
            .await?;
            print_webhook_api_response("webhook check", &response);
        }
        WebhooksCommand::Send {
            id,
            content,
            actor_user_id,
        } => {
            let payload = serde_json::json!({
                "content": content,
                "actor_user_id": actor_user_id,
            });
            let response =
                post_admin_json(config, &format!("/api/webhooks/{id}/send"), payload).await?;
            print_webhook_api_response("webhook send", &response);
        }
    }
    Ok(())
}

async fn ensure_webhook(
    config: &tjarvis_config::AppConfig,
    guild_id: &str,
    channel_id: &str,
    name: &str,
    actor_user_id: Option<&str>,
) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    let requested = requested_write_mode(&pool, guild_id).await?;
    let live = config
        .write_mode
        .for_guild(requested.as_deref())
        .allows_live_writes();
    let existing = if live {
        tjarvis_db::get_active_webhook_for_channel(&pool, guild_id, channel_id).await?
    } else {
        tjarvis_db::get_latest_webhook_for_channel(&pool, guild_id, channel_id).await?
    };

    let webhook_id = if let Some(webhook) = existing {
        println!(
            "webhook ensure: reusing id={} guild={} channel={} name={} status={} live_mode={}",
            webhook.id, webhook.guild_id, webhook.channel_id, webhook.name, webhook.status, live
        );
        webhook.id.to_string()
    } else {
        let payload = serde_json::json!({
            "guild_id": guild_id,
            "channel_id": channel_id,
            "name": name,
            "actor_user_id": actor_user_id,
        });
        let response = post_admin_json(config, "/api/webhooks", payload).await?;
        print_webhook_api_response("webhook ensure created", &response);
        webhook_id_from_response(&response)?
    };

    let response = post_admin_json(
        config,
        &format!("/api/webhooks/{webhook_id}/check"),
        serde_json::json!({}),
    )
    .await?;
    print_webhook_api_response("webhook ensure check", &response);
    Ok(())
}

fn webhook_id_from_response(response: &serde_json::Value) -> Result<String> {
    response
        .get("webhook")
        .and_then(|webhook| webhook.get("id"))
        .and_then(|id| id.as_str())
        .map(str::to_owned)
        .context("webhook API response did not include webhook.id")
}

fn print_webhook_record(webhook: &tjarvis_db::WebhookRecord) {
    println!(
        "{} guild={} channel={} name={} status={} discord_webhook_id={} last_error={}",
        webhook.id,
        webhook.guild_id,
        webhook.channel_id,
        webhook.name,
        webhook.status,
        webhook.discord_webhook_id.as_deref().unwrap_or("none"),
        webhook.last_error.as_deref().unwrap_or("none")
    );
}

async fn post_admin_json(
    config: &tjarvis_config::AppConfig,
    path: &str,
    payload: serde_json::Value,
) -> Result<serde_json::Value> {
    let url = format!(
        "{}/{}",
        config.public_base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let response = reqwest::Client::new()
        .post(url)
        .header(
            "x-tjarvis-admin-secret",
            config.admin_shared_secret.expose_secret(),
        )
        .json(&payload)
        .send()
        .await
        .context("failed to call local tjarvisd admin API")?;
    let status = response.status();
    let body = response
        .text()
        .await
        .context("failed to read admin API response body")?;
    if !status.is_success() {
        bail!("admin API returned HTTP {status}: {body}");
    }
    if body.trim().is_empty() {
        Ok(serde_json::json!({}))
    } else {
        serde_json::from_str(&body).context("admin API returned invalid JSON")
    }
}

fn print_webhook_api_response(label: &str, response: &serde_json::Value) {
    if let Some(webhook) = response.get("webhook") {
        println!(
            "{label}: id={} guild={} channel={} name={} status={} test_mode={} blockers={}",
            json_str(webhook, "id"),
            json_str(webhook, "guild_id"),
            json_str(webhook, "channel_id"),
            json_str(webhook, "name"),
            response
                .get("status")
                .and_then(|value| value.as_str())
                .or_else(|| webhook.get("status").and_then(|value| value.as_str()))
                .unwrap_or("unknown"),
            response
                .get("dry_run")
                .and_then(|value| value.as_bool())
                .map(|value| value.to_string())
                .unwrap_or_else(|| "unknown".to_owned()),
            response
                .get("blockers")
                .map(|value| value.to_string())
                .unwrap_or_else(|| "[]".to_owned())
        );
    } else {
        println!("{label}: {response}");
    }
}

fn json_str<'a>(value: &'a serde_json::Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or("unknown")
}

async fn jobs(command: JobsCommand, config: &tjarvis_config::AppConfig) -> Result<()> {
    let pool = tjarvis_db::connect(config.database_url.expose_secret()).await?;
    match command {
        JobsCommand::List => {
            let jobs = tjarvis_db::list_jobs(&pool, 50).await?;
            if jobs.is_empty() {
                println!("no jobs found");
            } else {
                for job in jobs {
                    println!(
                        "{} kind={} status={} priority={} attempts={}/{} run_at={} last_error={}",
                        job.id,
                        job.job_kind,
                        job.status,
                        job.priority,
                        job.attempts,
                        job.max_attempts,
                        job.run_at,
                        job.last_error.unwrap_or_else(|| "none".to_owned())
                    );
                }
            }
        }
        JobsCommand::Retry { id } => {
            let id = uuid::Uuid::parse_str(&id).context("invalid job id")?;
            match tjarvis_db::retry_job(&pool, id).await? {
                Some(job) => println!("job queued: {} kind={}", job.id, job.job_kind),
                None => {
                    println!("job not retried: {id} is not failed/dead/cancelled or does not exist")
                }
            }
        }
        JobsCommand::WebhookDeliveries { guild_id, limit } => {
            let deliveries =
                tjarvis_db::list_webhook_deliveries(&pool, guild_id.as_deref(), limit).await?;
            if deliveries.is_empty() {
                println!("no webhook deliveries found");
            } else {
                for delivery in deliveries {
                    println!(
                        "{} guild={} module={} channel={} webhook={} status={} test_mode={} message={} error={}",
                        delivery.id,
                        delivery.guild_id.as_deref().unwrap_or("none"),
                        delivery.module_key,
                        delivery.channel_id.as_deref().unwrap_or("none"),
                        delivery.webhook_id.map(|id| id.to_string()).unwrap_or_else(|| "none".to_owned()),
                        delivery.status,
                        delivery.dry_run,
                        delivery.discord_message_id.as_deref().unwrap_or("none"),
                        delivery.error.as_deref().unwrap_or("none"),
                    );
                }
            }
        }
        JobsCommand::EnqueueWebhookDelivery { id, actor_user_id } => {
            let id = uuid::Uuid::parse_str(&id).context("invalid webhook delivery id")?;
            match tjarvis_db::enqueue_webhook_delivery_job(&pool, id, actor_user_id.as_deref())
                .await?
            {
                Some(job) => println!(
                    "webhook delivery queued: delivery={} job={} kind={}",
                    id, job.id, job.job_kind
                ),
                None => println!("webhook delivery not found: {id}"),
            }
        }
        JobsCommand::EnqueueEventSourceIngest { id, actor_user_id } => {
            let id = uuid::Uuid::parse_str(&id).context("invalid event source id")?;
            match tjarvis_db::enqueue_event_source_ingest_job(&pool, id, actor_user_id.as_deref())
                .await?
            {
                Some(job) => println!(
                    "event source ingest queued: source={} job={} kind={}",
                    id, job.id, job.job_kind
                ),
                None => println!("event source not found: {id}"),
            }
        }
        JobsCommand::ScheduledAnnouncements { guild_id, limit } => {
            let announcements =
                tjarvis_db::list_scheduled_announcements(&pool, guild_id.as_deref(), limit).await?;
            if announcements.is_empty() {
                println!("no scheduled announcements found");
            } else {
                for announcement in announcements {
                    println!(
                        "{} guild={} channel={} status={} scheduled_for={} job={} content={}",
                        announcement.id,
                        announcement.guild_id,
                        announcement.channel_id,
                        announcement.status,
                        announcement.scheduled_for,
                        announcement
                            .job_id
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "none".to_owned()),
                        announcement.content,
                    );
                }
            }
        }
        JobsCommand::ScheduleAnnouncement {
            dry_run,
            guild_id,
            channel_id,
            content,
            scheduled_for,
            actor_user_id,
        } => {
            let scheduled_for = DateTime::parse_from_rfc3339(&scheduled_for)
                .context("scheduled-for must be an RFC3339 timestamp")?
                .with_timezone(&Utc);
            let requested = requested_write_mode(&pool, guild_id.trim()).await?;
            let dry_run = dry_run
                || !config
                    .write_mode
                    .for_guild(requested.as_deref())
                    .allows_live_writes();
            let (announcement, job) = tjarvis_db::create_scheduled_announcement(
                &pool,
                tjarvis_db::NewScheduledAnnouncement {
                    guild_id: guild_id.trim(),
                    channel_id: channel_id.trim(),
                    content: serde_json::json!({ "content": content }),
                    scheduled_for,
                    dry_run,
                    actor_user_id: actor_user_id.as_deref(),
                },
            )
            .await?;
            println!(
                "scheduled announcement queued: announcement={} job={} scheduled_for={} dry_run={dry_run}",
                announcement.id, job.id, announcement.scheduled_for
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_guidance_does_not_treat_global_live_as_guild_consent() {
        let mut config = tjarvis_config::AppConfig::from_source(|_| None).unwrap();
        config.write_mode = WriteMode::Live;
        let mut plan = tjarvis_discord::plan(&config);
        plan.configured = true;
        for request in [None, Some("invalid"), Some("dry_run")] {
            let next = live_smoke_next_action(&config, &plan, 0, 2, 0, request);
            assert!(next.contains("Test mode"));
        }
        let next = live_smoke_next_action(&config, &plan, 0, 2, 0, Some("live"));
        assert!(next.contains("live-smoke-readiness"));
    }
}
