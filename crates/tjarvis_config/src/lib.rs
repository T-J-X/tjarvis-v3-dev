use anyhow::{bail, Context, Result};
use secrecy::{ExposeSecret, SecretString};
use std::{net::SocketAddr, path::PathBuf, str::FromStr};
use tjarvis_core::WriteMode;

#[derive(Clone)]
pub struct AppConfig {
    pub env: String,
    pub bind_addr: SocketAddr,
    pub public_base_url: String,
    pub instance_name: String,
    pub database_url: SecretString,
    pub discord: DiscordConfig,
    pub feature_gates: FeatureGates,
    pub libretranslate_url: String,
    pub libretranslate_api_key: Option<SecretString>,
    pub webhook_token_key: Option<SecretString>,
    pub admin_mode: String,
    pub admin_frontend_origin: Option<String>,
    pub admin_shared_secret: SecretString,
    pub admin_session_secret: Option<SecretString>,
    pub admin_dev_login: Option<DevLogin>,
    pub admin_session_ttl_seconds: u64,
    pub backup_dir: PathBuf,
    pub backup_retention_days: u16,
    pub write_mode: WriteMode,
}

#[derive(Clone)]
pub struct DevLogin {
    pub username: SecretString,
    pub password: SecretString,
}

#[derive(Clone)]
pub struct DiscordConfig {
    pub token: Option<SecretString>,
    pub application_id: Option<String>,
    pub client_secret: Option<SecretString>,
    pub dev_guild_id: Option<String>,
    pub owner_user_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureGates {
    pub message_content: bool,
    pub guild_members: bool,
    pub voice: bool,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        Self::from_source(|key| std::env::var(key).ok())
    }

    pub fn from_source<F>(get: F) -> Result<Self>
    where
        F: Fn(&str) -> Option<String>,
    {
        let env = get_or(&get, "TJARVIS_ENV", "development");
        // Never infer an owner-login opt-in from the default development label.
        let explicit_dev_env = get_trimmed(&get, "TJARVIS_ENV")
            .is_some_and(|value| matches!(value.as_str(), "development" | "test"));
        let dev_login_enabled = parse_bool(&get, "TJARVIS_ADMIN_DEV_LOGIN_ENABLED", false)?;
        let admin_dev_login = if dev_login_enabled && explicit_dev_env {
            get_secret(&get, "TJARVIS_ADMIN_DEV_LOGIN_USERNAME")
                .zip(get_secret(&get, "TJARVIS_ADMIN_DEV_LOGIN_PASSWORD"))
                .map(|(username, password)| DevLogin { username, password })
        } else {
            None
        };
        let bind_addr = get_or(&get, "TJARVIS_BIND_ADDR", "127.0.0.1:8787")
            .parse::<SocketAddr>()
            .context("TJARVIS_BIND_ADDR must be a socket address such as 127.0.0.1:8787")?;
        let public_base_url = get_or(&get, "TJARVIS_PUBLIC_BASE_URL", "http://127.0.0.1:8787");
        let instance_name = get_or(&get, "TJARVIS_INSTANCE_NAME", "tjarvis-v3");
        let database_url = get_secret_or(
            &get,
            "DATABASE_URL",
            "postgresql://tjarvis:change_me@127.0.0.1:5432/tjarvis",
        );
        let write_mode = WriteMode::from_str(&get_or(&get, "TJARVIS_WRITE_MODE", "dry_run"))
            .context("TJARVIS_WRITE_MODE must be dry_run or live")?;

        let config = Self {
            env,
            bind_addr,
            public_base_url,
            instance_name,
            database_url,
            discord: DiscordConfig {
                token: get_secret(&get, "DISCORD_TOKEN"),
                application_id: get_trimmed(&get, "DISCORD_APPLICATION_ID"),
                client_secret: get_secret(&get, "DISCORD_CLIENT_SECRET"),
                dev_guild_id: get_trimmed(&get, "DISCORD_DEV_GUILD_ID"),
                owner_user_id: get_trimmed(&get, "DISCORD_OWNER_USER_ID"),
            },
            feature_gates: FeatureGates {
                message_content: parse_bool(&get, "TJARVIS_ENABLE_MESSAGE_CONTENT", true)?,
                guild_members: parse_bool(&get, "TJARVIS_ENABLE_GUILD_MEMBERS", true)?,
                voice: parse_bool(&get, "TJARVIS_ENABLE_VOICE", false)?,
            },
            libretranslate_url: get_or(&get, "LIBRETRANSLATE_URL", "http://libretranslate:5000"),
            libretranslate_api_key: get_secret(&get, "LIBRETRANSLATE_API_KEY"),
            webhook_token_key: get_secret(&get, "TJARVIS_WEBHOOK_TOKEN_KEY"),
            admin_mode: get_or(&get, "TJARVIS_ADMIN_MODE", "tailscale_only"),
            admin_frontend_origin: get_trimmed(&get, "TJARVIS_ADMIN_FRONTEND_ORIGIN"),
            admin_shared_secret: get_secret_or(
                &get,
                "TJARVIS_ADMIN_SHARED_SECRET",
                "change_me_for_initial_private_admin",
            ),
            admin_session_secret: get_secret(&get, "TJARVIS_ADMIN_SESSION_SECRET"),
            admin_dev_login,
            admin_session_ttl_seconds: get_or(&get, "TJARVIS_ADMIN_SESSION_TTL_SECONDS", "86400")
                .parse::<u64>()
                .context("TJARVIS_ADMIN_SESSION_TTL_SECONDS must be a positive integer")?,
            backup_dir: PathBuf::from(get_or(&get, "TJARVIS_BACKUP_DIR", "/app/backups")),
            backup_retention_days: get_or(&get, "TJARVIS_BACKUP_RETENTION_DAYS", "14")
                .parse::<u16>()
                .context("TJARVIS_BACKUP_RETENTION_DAYS must be a positive integer")?,
            write_mode,
        };

        config.validate_initial()?;
        Ok(config)
    }

    /// Developer owner access is limited to one explicitly configured synthetic guild.
    /// Normal Discord OAuth sessions do not use this override.
    pub fn development_login_for(&self, guild_id: &str) -> Option<&DevLogin> {
        if !matches!(self.env.as_str(), "development" | "test")
            || self.admin_mode != "discord_rbac"
            || self.discord.dev_guild_id.as_deref() != Some(guild_id)
            || !(5..=25).contains(&guild_id.len())
            || !guild_id.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        self.admin_dev_login.as_ref()
    }

    pub fn validate_initial(&self) -> Result<()> {
        if self.instance_name.trim().is_empty() {
            bail!("TJARVIS_INSTANCE_NAME cannot be empty");
        }

        if self.backup_retention_days == 0 {
            bail!("TJARVIS_BACKUP_RETENTION_DAYS must be greater than zero");
        }

        if !matches!(self.admin_mode.as_str(), "tailscale_only" | "discord_rbac") {
            bail!("TJARVIS_ADMIN_MODE must be tailscale_only or discord_rbac");
        }

        if self.admin_mode == "discord_rbac" {
            if self.discord.token.is_none() {
                bail!("discord_rbac admin mode requires DISCORD_TOKEN");
            }
            if self.discord.application_id.is_none() {
                bail!("discord_rbac admin mode requires DISCORD_APPLICATION_ID");
            }
            if self.discord.client_secret.is_none() {
                bail!("discord_rbac admin mode requires DISCORD_CLIENT_SECRET");
            }
            if self.discord.owner_user_id.is_none() {
                bail!("discord_rbac admin mode requires DISCORD_OWNER_USER_ID for owner bootstrap");
            }
            let Some(secret) = self.admin_session_secret.as_ref() else {
                bail!("discord_rbac admin mode requires TJARVIS_ADMIN_SESSION_SECRET");
            };
            if secret.expose_secret().len() < 32 {
                bail!("TJARVIS_ADMIN_SESSION_SECRET must be at least 32 characters");
            }
            if self.admin_session_ttl_seconds == 0 {
                bail!("TJARVIS_ADMIN_SESSION_TTL_SECONDS must be greater than zero");
            }
            if !(self.public_base_url.starts_with("http://")
                || self.public_base_url.starts_with("https://"))
            {
                bail!("TJARVIS_PUBLIC_BASE_URL must start with http:// or https://");
            }
        }

        Ok(())
    }
}

fn get_or<F>(get: &F, key: &str, default: &str) -> String
where
    F: Fn(&str) -> Option<String>,
{
    get_trimmed(get, key).unwrap_or_else(|| default.to_owned())
}

fn get_trimmed<F>(get: &F, key: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    get(key)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn get_secret<F>(get: &F, key: &str) -> Option<SecretString>
where
    F: Fn(&str) -> Option<String>,
{
    get_trimmed(get, key).map(SecretString::from)
}

fn get_secret_or<F>(get: &F, key: &str, default: &str) -> SecretString
where
    F: Fn(&str) -> Option<String>,
{
    SecretString::from(get_or(get, key, default))
}

fn parse_bool<F>(get: &F, key: &str, default: bool) -> Result<bool>
where
    F: Fn(&str) -> Option<String>,
{
    match get_trimmed(get, key) {
        None => Ok(default),
        Some(value) => match value.to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => bail!("{key} must be true or false"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::ExposeSecret;
    use std::collections::HashMap;

    #[test]
    fn defaults_are_private_and_dry_run() {
        let config = AppConfig::from_source(|_| None).unwrap();

        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:8787");
        assert_eq!(config.write_mode, WriteMode::DryRun);
        assert!(config
            .database_url
            .expose_secret()
            .contains("postgresql://"));
    }

    #[test]
    fn developer_owner_override_requires_explicit_isolated_configuration() {
        let guild = "100000000000000001";
        let foreign = "100000000000000002";
        let mut pairs = HashMap::from([
            ("TJARVIS_ENV", "test"),
            ("TJARVIS_ADMIN_DEV_LOGIN_ENABLED", "true"),
            ("TJARVIS_ADMIN_DEV_LOGIN_USERNAME", "fixture"),
            ("TJARVIS_ADMIN_DEV_LOGIN_PASSWORD", "synthetic form value"),
            ("DISCORD_DEV_GUILD_ID", guild),
        ]);
        let build = |pairs: &HashMap<&str, &str>| {
            let mut config =
                AppConfig::from_source(|key| pairs.get(key).map(|value| value.to_string()))
                    .unwrap();
            config.admin_mode = "discord_rbac".into();
            config
        };
        let config = build(&pairs);
        assert!(config.development_login_for(guild).is_some());
        assert!(config.development_login_for(foreign).is_none());
        assert!(config.development_login_for("").is_none());

        pairs.remove("TJARVIS_ADMIN_DEV_LOGIN_ENABLED");
        assert!(build(&pairs).development_login_for(guild).is_none());
        pairs.insert("TJARVIS_ADMIN_DEV_LOGIN_ENABLED", "true");
        pairs.remove("TJARVIS_ENV");
        assert!(build(&pairs).development_login_for(guild).is_none());
        pairs.insert("TJARVIS_ENV", "production");
        assert!(build(&pairs).development_login_for(guild).is_none());
        pairs.insert("TJARVIS_ENV", "test");
        pairs.remove("TJARVIS_ADMIN_DEV_LOGIN_PASSWORD");
        assert!(build(&pairs).development_login_for(guild).is_none());
        pairs.insert("TJARVIS_ADMIN_DEV_LOGIN_PASSWORD", "synthetic form value");
        pairs.remove("DISCORD_DEV_GUILD_ID");
        assert!(build(&pairs).development_login_for(guild).is_none());
    }

    #[test]
    fn parses_custom_values() {
        let pairs = HashMap::from([
            ("TJARVIS_BIND_ADDR", "127.0.0.1:9999"),
            ("TJARVIS_WRITE_MODE", "live"),
            ("TJARVIS_ENABLE_VOICE", "true"),
        ]);

        let config =
            AppConfig::from_source(|key| pairs.get(key).map(|value| value.to_string())).unwrap();

        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:9999");
        assert_eq!(config.write_mode, WriteMode::Live);
        assert!(config.feature_gates.voice);
    }

    #[test]
    fn discord_rbac_requires_oauth_secrets() {
        let pairs = HashMap::from([("TJARVIS_ADMIN_MODE", "discord_rbac")]);

        let error =
            match AppConfig::from_source(|key| pairs.get(key).map(|value| value.to_string())) {
                Ok(_) => panic!("discord_rbac config without OAuth secrets should fail"),
                Err(error) => error.to_string(),
            };

        assert!(error.contains("DISCORD_TOKEN"));
    }

    #[test]
    fn parses_discord_rbac_values() {
        let pairs = HashMap::from([
            ("TJARVIS_ADMIN_MODE", "discord_rbac"),
            ("DISCORD_TOKEN", "bot-token"),
            ("DISCORD_APPLICATION_ID", "123"),
            ("DISCORD_CLIENT_SECRET", "client-secret"),
            ("DISCORD_OWNER_USER_ID", "456"),
            (
                "TJARVIS_ADMIN_SESSION_SECRET",
                "0123456789abcdef0123456789abcdef",
            ),
            ("TJARVIS_ADMIN_SESSION_TTL_SECONDS", "3600"),
        ]);

        let config =
            AppConfig::from_source(|key| pairs.get(key).map(|value| value.to_string())).unwrap();

        assert_eq!(config.admin_mode, "discord_rbac");
        assert_eq!(config.admin_session_ttl_seconds, 3600);
        assert_eq!(config.discord.application_id.as_deref(), Some("123"));
    }
}
