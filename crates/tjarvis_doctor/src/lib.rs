use secrecy::ExposeSecret;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sqlx::PgPool;
use std::{
    fs,
    io::Write,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tjarvis_config::AppConfig;
use tjarvis_core::Readiness;

pub const MODULE_KEY: &str = "doctor";
const DEFAULT_ADMIN_SHARED_SECRET: &str = "change_me_for_initial_private_admin";
const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const INITIAL_SLASH_COMMAND_COUNT: usize = 16;
const INITIAL_TOP_LEVEL_COMMAND_COUNT: usize = 5;
const DISCORD_BOT_INVITE_PERMISSIONS: u64 = (1_u64 << 6)
    | (1_u64 << 10)
    | (1_u64 << 11)
    | (1_u64 << 14)
    | (1_u64 << 15)
    | (1_u64 << 16)
    | (1_u64 << 18)
    | (1_u64 << 29)
    | (1_u64 << 31);
const REQUIRED_BOT_PERMISSIONS: &[&str] = &[
    "View Channels",
    "Use Slash Commands",
    "Send Messages",
    "Embed Links",
    "Attach Files",
    "Read Message History",
    "Add Reactions",
    "Use External Emojis",
    "Manage Webhooks",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub overall: Readiness,
    pub checks: Vec<DoctorCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub key: String,
    pub status: Readiness,
    pub message: String,
    pub fix: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordCurrentUser {
    id: String,
    username: String,
    bot: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct DiscordGuild {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct DiscordApplicationCommand {
    #[serde(rename = "name")]
    _name: String,
}

enum DiscordApiResult<T> {
    Ok(T),
    Status(reqwest::StatusCode, String),
    Transport(String),
}

impl DoctorReport {
    pub fn from_checks(checks: Vec<DoctorCheck>) -> Self {
        let overall = if checks
            .iter()
            .any(|check| check.status == Readiness::Blocked)
        {
            Readiness::Blocked
        } else if checks
            .iter()
            .any(|check| check.status == Readiness::Warning)
        {
            Readiness::Warning
        } else {
            Readiness::Ok
        };

        Self { overall, checks }
    }
}

/// Scope Discord guild and command checks to the selected server. Keep the
/// instance's configured development guild for CLI diagnostics only.
pub async fn run_for_guild(config: &AppConfig, pool: &PgPool, guild_id: &str) -> DoctorReport {
    let mut scoped = config.clone();
    scoped.discord.dev_guild_id = Some(guild_id.to_owned());
    run_initial(&scoped, pool).await
}

pub async fn run_initial(config: &AppConfig, pool: &PgPool) -> DoctorReport {
    let mut checks = Vec::new();

    checks.push(if config.bind_addr.ip().is_loopback() {
        ok(
            "admin.private_bind",
            "admin HTTP bind address is loopback/private",
        )
    } else if config.admin_mode == "discord_rbac" {
        ok(
            "admin.private_bind",
            "admin HTTP bind address is protected by Discord RBAC",
        )
    } else {
        blocked(
            "admin.private_bind",
            "admin HTTP bind address is not loopback",
            "Bind to 127.0.0.1 or enable TJARVIS_ADMIN_MODE=discord_rbac before exposing the admin UI beyond loopback.",
        )
    });

    checks.push(if config.admin_shared_secret.expose_secret() == DEFAULT_ADMIN_SHARED_SECRET {
        warning(
            "admin.shared_secret",
            "admin shared secret is still the bootstrap default",
            "Set TJARVIS_ADMIN_SHARED_SECRET to a new high-entropy value before exposing the admin UI beyond loopback.",
        )
    } else {
        ok("admin.shared_secret", "admin shared secret is configured")
    });

    checks.push(if config.write_mode.allows_live_writes() {
        warning(
            "writes.mode",
            "write mode is live",
            "Run Doctor and permission checks before enabling live Discord writes.",
        )
    } else {
        ok("writes.mode", "write mode is Test mode")
    });

    checks.push(match tjarvis_db::check(pool).await {
        Ok(check) => ok(
            "postgres.ready",
            format!(
                "PostgreSQL is reachable: {} {}",
                check.database, check.server_version
            ),
        ),
        Err(error) => blocked(
            "postgres.ready",
            format!("PostgreSQL readiness failed: {error}"),
            "Start Postgres and run migrations.",
        ),
    });

    checks.push(match migration_count(pool).await {
        Ok(count) if count > 0 => ok(
            "postgres.migrations",
            format!("{count} SQLx migration(s) applied"),
        ),
        Ok(_) => blocked(
            "postgres.migrations",
            "no SQLx migrations have been applied",
            "Run `tjarvisctl db migrate`.",
        ),
        Err(error) => blocked(
            "postgres.migrations",
            format!("could not inspect SQLx migrations: {error}"),
            "Run `tjarvisctl db migrate` and check database permissions.",
        ),
    });

    checks.push(if config.discord.token.is_some() {
        ok("discord.token", "Discord token is configured")
    } else if config.write_mode.allows_live_writes() {
        blocked(
            "discord.token",
            "Discord token is not configured",
            "Set a new V3 DISCORD_TOKEN before enabling live Discord writes.",
        )
    } else {
        warning(
            "discord.token",
            "Discord token is not configured",
            "Set a new V3 DISCORD_TOKEN before starting Discord gateway work.",
        )
    });

    checks.push(if config.webhook_token_key.is_some() {
        ok(
            "webhooks.token_key",
            "webhook token encryption key is configured",
        )
    } else if config.write_mode.allows_live_writes() {
        blocked(
            "webhooks.token_key",
            "webhook token encryption key is not configured",
            "Set TJARVIS_WEBHOOK_TOKEN_KEY before creating live Discord webhooks.",
        )
    } else {
        warning(
            "webhooks.token_key",
            "webhook token encryption key is not configured",
            "Set TJARVIS_WEBHOOK_TOKEN_KEY before live webhook creation.",
        )
    });

    checks.push(discord_snowflake_check(
        "discord.application_id",
        "Discord application id",
        config.discord.application_id.as_deref(),
        config.write_mode.allows_live_writes(),
        "Set DISCORD_APPLICATION_ID for slash command registration.",
    ));

    checks.push(discord_snowflake_check(
        "discord.dev_guild_id",
        "Discord dev guild id",
        config.discord.dev_guild_id.as_deref(),
        config.write_mode.allows_live_writes(),
        "Set DISCORD_DEV_GUILD_ID so TJARVIS can register its initial slash command catalog.",
    ));

    checks.push(discord_snowflake_check(
        "discord.owner_user_id",
        "Discord owner user id",
        config.discord.owner_user_id.as_deref(),
        false,
        "Set DISCORD_OWNER_USER_ID for owner-only slash command break-glass access.",
    ));

    checks.push(if config.feature_gates.message_content {
        ok(
            "discord.intent.message_content",
            "message content intent feature gate is enabled",
        )
    } else if config.write_mode.allows_live_writes() {
        blocked(
            "discord.intent.message_content",
            "message content intent feature gate is disabled",
            "Enable TJARVIS_ENABLE_MESSAGE_CONTENT before live automod, custom commands, and message-driven workflows.",
        )
    } else {
        warning(
            "discord.intent.message_content",
            "message content intent feature gate is disabled",
            "Enable TJARVIS_ENABLE_MESSAGE_CONTENT before exercising automod, custom commands, and message-driven workflows.",
        )
    });

    checks.push(if config.feature_gates.guild_members {
        ok(
            "discord.intent.guild_members",
            "guild members intent feature gate is enabled",
        )
    } else if config.write_mode.allows_live_writes() {
        blocked(
            "discord.intent.guild_members",
            "guild members intent feature gate is disabled",
            "Enable TJARVIS_ENABLE_GUILD_MEMBERS before live onboarding, role, and reputation workflows.",
        )
    } else {
        warning(
            "discord.intent.guild_members",
            "guild members intent feature gate is disabled",
            "Enable TJARVIS_ENABLE_GUILD_MEMBERS before exercising onboarding, role, and reputation workflows.",
        )
    });

    checks.push(if config.feature_gates.voice {
        ok(
            "discord.intent.voice_states",
            "voice state intent feature gate is enabled",
        )
    } else {
        warning(
            "discord.intent.voice_states",
            "voice state intent feature gate is disabled",
            "Enable TJARVIS_ENABLE_VOICE before using live music or voice-state workflows.",
        )
    });

    checks.push(ok(
        "discord.commands.initial_catalog",
        format!(
            "initial slash command catalog contains {INITIAL_SLASH_COMMAND_COUNT} command path(s)"
        ),
    ));

    checks.push(discord_invite_check(config));
    checks.extend(discord_rest_checks(config).await);

    checks.push(backup_dir_check(config));

    DoctorReport::from_checks(checks)
}

pub fn discord_invite_permissions() -> u64 {
    DISCORD_BOT_INVITE_PERMISSIONS
}

pub fn discord_invite_url(application_id: &str) -> Option<String> {
    let application_id = application_id.trim();
    if !is_valid_discord_snowflake(application_id) {
        return None;
    }

    Some(format!(
        "https://discord.com/oauth2/authorize?client_id={application_id}&permissions={DISCORD_BOT_INVITE_PERMISSIONS}&scope=bot%20applications.commands"
    ))
}

pub fn write_mode_blocker(config: &AppConfig, live_allowed: bool) -> Option<&'static str> {
    if !config.write_mode.allows_live_writes() {
        Some("TJARVIS_WRITE_MODE is dry_run (Test mode)")
    } else if !live_allowed {
        Some("guild runtime write mode is Test mode")
    } else {
        None
    }
}

pub fn live_webhook_blockers(config: &AppConfig) -> Vec<String> {
    guild_webhook_blockers(config, true)
}

/// A guild preference can restrict daemon writes, never remove a Doctor blocker.
pub fn guild_webhook_blockers(config: &AppConfig, live_allowed: bool) -> Vec<String> {
    let mut blockers = Vec::new();
    if let Some(blocker) = write_mode_blocker(config, live_allowed) {
        blockers.push(blocker.to_owned());
    }
    if config.discord.token.is_none() {
        blockers.push("DISCORD_TOKEN is not configured".to_owned());
    }
    if config.webhook_token_key.is_none() {
        blockers.push("TJARVIS_WEBHOOK_TOKEN_KEY is not configured".to_owned());
    }
    blockers
}

fn discord_snowflake_check(
    key: &'static str,
    label: &'static str,
    value: Option<&str>,
    block_if_missing: bool,
    missing_fix: &'static str,
) -> DoctorCheck {
    match value {
        Some(value) if is_valid_discord_snowflake(value) => {
            ok(key, format!("{label} is configured"))
        }
        Some(_) => blocked(
            key,
            format!("{label} is not a valid Discord snowflake"),
            "Use the numeric Discord id value, not a name, URL, or placeholder.",
        ),
        None if block_if_missing => blocked(key, format!("{label} is not configured"), missing_fix),
        None => warning(key, format!("{label} is not configured"), missing_fix),
    }
}

fn is_valid_discord_snowflake(value: &str) -> bool {
    let value = value.trim();
    value.len() >= 17
        && value.len() <= 20
        && value.chars().all(|character| character.is_ascii_digit())
        && value.parse::<u64>().is_ok_and(|id| id > 0)
}

fn discord_invite_check(config: &AppConfig) -> DoctorCheck {
    let permissions = REQUIRED_BOT_PERMISSIONS.join(", ");
    match config
        .discord
        .application_id
        .as_deref()
        .and_then(discord_invite_url)
    {
        Some(url) => warning(
            "discord.invite.url",
            format!("bot invite URL is ready with permissions: {permissions}"),
            format!("Open this URL for the V3 test server invite: {url}"),
        ),
        None => warning(
            "discord.invite.url",
            format!("bot invite URL cannot be built yet; permissions needed: {permissions}"),
            "Set DISCORD_APPLICATION_ID to the new V3 Discord application id.",
        ),
    }
}

async fn discord_rest_checks(config: &AppConfig) -> Vec<DoctorCheck> {
    let Some(token) = config.discord.token.as_ref() else {
        return Vec::new();
    };

    let mut checks = Vec::new();
    let client = match reqwest::Client::builder()
        .user_agent("tjarvis-v3-doctor/0.1")
        .timeout(Duration::from_secs(10))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            checks.push(blocked(
                "discord.rest.client",
                format!("Discord REST client could not be built: {error}"),
                "Check the host TLS/network configuration.",
            ));
            return checks;
        }
    };

    checks.push(
        match discord_get::<DiscordCurrentUser>(&client, token.expose_secret(), "/users/@me").await
        {
            DiscordApiResult::Ok(user) if user.bot.unwrap_or(false) => ok(
                "discord.rest.token",
                format!(
                    "Discord REST accepted the bot token as {} ({})",
                    user.username, user.id
                ),
            ),
            DiscordApiResult::Ok(user) => warning(
                "discord.rest.token",
                format!(
                    "Discord REST token authenticated as a non-bot user {} ({})",
                    user.username, user.id
                ),
                "Use the Bot token from the new V3 Discord application, not a user OAuth token.",
            ),
            DiscordApiResult::Status(status, body) => blocked(
                "discord.rest.token",
                format!("Discord REST rejected the bot token with HTTP {status}: {body}"),
                "Regenerate and set DISCORD_TOKEN from the new V3 Discord application's Bot page.",
            ),
            DiscordApiResult::Transport(error) => rest_transport_check(
                config,
                "discord.rest.token",
                format!("Discord REST token probe could not reach Discord: {error}"),
            ),
        },
    );

    if let Some(guild_id) = config
        .discord
        .dev_guild_id
        .as_deref()
        .filter(|value| is_valid_discord_snowflake(value))
    {
        checks.push(
            match discord_get::<DiscordGuild>(
                &client,
                token.expose_secret(),
                &format!("/guilds/{guild_id}"),
            )
            .await
            {
                DiscordApiResult::Ok(guild) => ok(
                    "discord.rest.dev_guild",
                    format!("bot can read dev guild {} ({})", guild.name, guild.id),
                ),
                DiscordApiResult::Status(status, body) => blocked(
                    "discord.rest.dev_guild",
                    format!("bot cannot read dev guild {guild_id}; HTTP {status}: {body}"),
                    "Invite the V3 bot to DISCORD_DEV_GUILD_ID using the Doctor invite URL.",
                ),
                DiscordApiResult::Transport(error) => rest_transport_check(
                    config,
                    "discord.rest.dev_guild",
                    format!("Discord dev guild probe could not reach Discord: {error}"),
                ),
            },
        );
    }

    if let (Some(application_id), Some(guild_id)) = (
        config
            .discord
            .application_id
            .as_deref()
            .filter(|value| is_valid_discord_snowflake(value)),
        config
            .discord
            .dev_guild_id
            .as_deref()
            .filter(|value| is_valid_discord_snowflake(value)),
    ) {
        let path = format!("/applications/{application_id}/guilds/{guild_id}/commands");
        checks.push(
            match discord_get::<Vec<DiscordApplicationCommand>>(
                &client,
                token.expose_secret(),
                &path,
            )
            .await
            {
                DiscordApiResult::Ok(commands) => dev_commands_check(&commands),
                DiscordApiResult::Status(status, body) => blocked(
                    "discord.rest.dev_commands",
                    format!(
                        "could not inspect dev guild application commands; HTTP {status}: {body}"
                    ),
                    "Confirm DISCORD_APPLICATION_ID belongs to the same bot token and invite the bot to DISCORD_DEV_GUILD_ID.",
                ),
                DiscordApiResult::Transport(error) => rest_transport_check(
                    config,
                    "discord.rest.dev_commands",
                    format!("Discord command probe could not reach Discord: {error}"),
                ),
            },
        );
    }

    checks
}

fn dev_commands_check(commands: &[DiscordApplicationCommand]) -> DoctorCheck {
    if commands.len() >= INITIAL_TOP_LEVEL_COMMAND_COUNT {
        ok(
            "discord.rest.dev_commands",
            format!(
                "{} dev guild top-level application command(s) are registered",
                commands.len()
            ),
        )
    } else {
        warning(
            "discord.rest.dev_commands",
            format!(
                "{} dev guild top-level application command(s) are registered; expected at least {INITIAL_TOP_LEVEL_COMMAND_COUNT}",
                commands.len()
            ),
            "Start tjarvisd with the new V3 Discord credentials so the gateway ready event can register commands.",
        )
    }
}

async fn discord_get<T>(client: &reqwest::Client, token: &str, path: &str) -> DiscordApiResult<T>
where
    T: DeserializeOwned,
{
    let response = match client
        .get(format!("{DISCORD_API_BASE}{path}"))
        .header(reqwest::header::AUTHORIZATION, format!("Bot {token}"))
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) => return DiscordApiResult::Transport(error.to_string()),
    };

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return DiscordApiResult::Status(status, trim_discord_error(&body));
    }

    match response.json::<T>().await {
        Ok(value) => DiscordApiResult::Ok(value),
        Err(error) => DiscordApiResult::Transport(format!("invalid Discord response: {error}")),
    }
}

fn rest_transport_check(
    config: &AppConfig,
    key: &'static str,
    message: impl Into<String>,
) -> DoctorCheck {
    if config.write_mode.allows_live_writes() {
        blocked(
            key,
            message,
            "Restore outbound HTTPS access to discord.com.",
        )
    } else {
        warning(
            key,
            message,
            "Restore outbound HTTPS access to discord.com.",
        )
    }
}

fn trim_discord_error(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        "empty body".to_owned()
    } else {
        trimmed.chars().take(240).collect()
    }
}

fn backup_dir_check(config: &AppConfig) -> DoctorCheck {
    if !config.backup_dir.exists() {
        return warning(
            "backups.dir",
            "backup directory does not exist yet",
            "Create the configured backup directory before enabling scheduled backups.",
        );
    }

    let metadata = match fs::metadata(&config.backup_dir) {
        Ok(metadata) => metadata,
        Err(error) => {
            return blocked(
                "backups.dir",
                format!("backup directory cannot be inspected: {error}"),
                "Fix filesystem permissions for TJARVIS_BACKUP_DIR.",
            );
        }
    };

    if !metadata.is_dir() {
        return blocked(
            "backups.dir",
            "backup path exists but is not a directory",
            "Set TJARVIS_BACKUP_DIR to a writable directory.",
        );
    }

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let probe_path = config.backup_dir.join(format!(
        ".tjarvis-doctor-write-check-{}-{nonce}",
        std::process::id()
    ));

    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe_path)
    {
        Ok(mut probe) => {
            let write_result = probe
                .write_all(b"tjarvis doctor backup-dir probe\n")
                .and_then(|_| probe.sync_all());
            drop(probe);
            let _ = fs::remove_file(&probe_path);

            match write_result {
                Ok(()) => ok("backups.dir", "backup directory exists and is writable"),
                Err(error) => blocked(
                    "backups.dir",
                    format!("backup directory write probe failed: {error}"),
                    "Fix filesystem permissions for TJARVIS_BACKUP_DIR.",
                ),
            }
        }
        Err(error) => blocked(
            "backups.dir",
            format!("backup directory is not writable: {error}"),
            "Fix filesystem permissions for TJARVIS_BACKUP_DIR.",
        ),
    }
}

async fn migration_count(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>("select count(*) from _sqlx_migrations")
        .fetch_one(pool)
        .await
}

fn ok(key: impl Into<String>, message: impl Into<String>) -> DoctorCheck {
    DoctorCheck {
        key: key.into(),
        status: Readiness::Ok,
        message: message.into(),
        fix: None,
    }
}

fn warning(
    key: impl Into<String>,
    message: impl Into<String>,
    fix: impl Into<String>,
) -> DoctorCheck {
    DoctorCheck {
        key: key.into(),
        status: Readiness::Warning,
        message: message.into(),
        fix: Some(fix.into()),
    }
}

fn blocked(
    key: impl Into<String>,
    message: impl Into<String>,
    fix: impl Into<String>,
) -> DoctorCheck {
    DoctorCheck {
        key: key.into(),
        status: Readiness::Blocked,
        message: message.into(),
        fix: Some(fix.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_prefers_blocked_over_warning() {
        let report = DoctorReport::from_checks(vec![
            warning("a", "warning", "fix"),
            blocked("b", "blocked", "fix"),
            ok("c", "ok"),
        ]);

        assert_eq!(report.overall, Readiness::Blocked);
    }

    #[test]
    fn validates_discord_snowflakes() {
        assert!(is_valid_discord_snowflake("111111111111111111"));
        assert!(is_valid_discord_snowflake("1111111111111111111"));
        assert!(!is_valid_discord_snowflake("change_me"));
        assert!(!is_valid_discord_snowflake("12345"));
    }

    #[test]
    fn builds_discord_invite_url() {
        let url = discord_invite_url("111111111111111111").unwrap();

        assert!(url.contains("client_id=111111111111111111"));
        assert!(url.contains(&format!("permissions={}", discord_invite_permissions())));
        assert!(url.contains("scope=bot%20applications.commands"));
        assert!(discord_invite_url("change_me").is_none());
    }

    #[test]
    fn dev_commands_check_expects_discord_top_level_commands() {
        let commands = (0..INITIAL_TOP_LEVEL_COMMAND_COUNT)
            .map(|index| DiscordApplicationCommand {
                _name: format!("command-{index}"),
            })
            .collect::<Vec<_>>();

        let check = dev_commands_check(&commands);

        assert_eq!(check.status, Readiness::Ok);
        assert!(check.message.contains("top-level application command"));
    }

    #[test]
    fn dev_commands_check_warns_when_top_level_commands_are_missing() {
        let commands = (0..INITIAL_TOP_LEVEL_COMMAND_COUNT - 1)
            .map(|index| DiscordApplicationCommand {
                _name: format!("command-{index}"),
            })
            .collect::<Vec<_>>();

        let check = dev_commands_check(&commands);

        assert_eq!(check.status, Readiness::Warning);
        assert!(check.message.contains("expected at least 5"));
    }

    #[test]
    fn backup_dir_check_detects_writable_directory() {
        let path = std::env::temp_dir().join(format!("tjarvis-doctor-test-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();

        let mut config = AppConfig::from_source(|_| None).unwrap();
        config.backup_dir = path.clone();

        let check = backup_dir_check(&config);
        std::fs::remove_dir_all(&path).unwrap();

        assert_eq!(check.status, Readiness::Ok);
    }

    #[test]
    fn live_webhook_blockers_require_live_secrets() {
        let config = AppConfig::from_source(|_| None).unwrap();
        let blockers = live_webhook_blockers(&config);

        assert!(blockers.iter().any(|item| item.contains("dry_run")));
        assert!(blockers.iter().any(|item| item.contains("DISCORD_TOKEN")));
        assert!(blockers
            .iter()
            .any(|item| item.contains("TJARVIS_WEBHOOK_TOKEN_KEY")));
    }

    #[test]
    fn guild_live_preference_cannot_remove_doctor_blockers() {
        let mut config = AppConfig::from_source(|_| None).unwrap();
        assert_eq!(
            guild_webhook_blockers(&config, true),
            live_webhook_blockers(&config)
        );

        config.write_mode = tjarvis_core::WriteMode::Live;
        let blockers = guild_webhook_blockers(&config, false);
        assert!(blockers.iter().any(|item| item.contains("guild runtime")));
        assert!(blockers.iter().any(|item| item.contains("DISCORD_TOKEN")));
        assert_eq!(
            guild_webhook_blockers(&config, true),
            live_webhook_blockers(&config)
        );
    }
}
