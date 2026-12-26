use anyhow::{bail, Context as AnyhowContext, Result};
use secrecy::ExposeSecret;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use serenity::{
    async_trait,
    builder::{
        CreateAllowedMentions, CreateCommand, CreateCommandOption, CreateInteractionResponse,
        CreateInteractionResponseMessage,
    },
    client::{Client, Context as SerenityContext, EventHandler},
    model::{
        application::{
            CommandDataOption, CommandDataOptionValue, CommandInteraction, CommandOptionType,
            Interaction,
        },
        channel::{Message, Reaction},
        gateway::{GatewayIntents, Ready},
        guild::Member,
        id::{GuildId, UserId},
        user::User,
        Permissions,
    },
};
use sqlx::PgPool;
use std::{
    collections::{HashMap, HashSet},
    fs,
    sync::Arc,
    time::Duration,
};
use tjarvis_config::{AppConfig, FeatureGates};
use tjarvis_core::WriteMode;
use uuid::Uuid;

pub const MODULE_KEY: &str = "discord";
const RUNTIME_WRITE_MODE_SETTING: &str = "runtime.write_mode";
const DISCORD_API_BASE: &str = "https://discord.com/api/v10";

const PERMISSION_ADMINISTRATOR: u64 = 1 << 3;
const PERMISSION_ADD_REACTIONS: u64 = 1 << 6;
const PERMISSION_VIEW_CHANNEL: u64 = 1 << 10;
const PERMISSION_SEND_MESSAGES: u64 = 1 << 11;
const PERMISSION_MANAGE_MESSAGES: u64 = 1 << 13;
const PERMISSION_EMBED_LINKS: u64 = 1 << 14;
const PERMISSION_ATTACH_FILES: u64 = 1 << 15;
const PERMISSION_READ_MESSAGE_HISTORY: u64 = 1 << 16;
const PERMISSION_USE_EXTERNAL_EMOJIS: u64 = 1 << 18;
const PERMISSION_MANAGE_WEBHOOKS: u64 = 1 << 29;

#[derive(Debug, Clone, Serialize)]
pub struct DiscordPlan {
    pub configured: bool,
    pub missing: Vec<&'static str>,
    pub required_intents: Vec<&'static str>,
    pub initial_commands: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscordGuildSummary {
    pub guild_id: String,
    pub name: Option<String>,
    pub icon_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscordRoleSummary {
    pub guild_id: String,
    pub role_id: String,
    pub name: Option<String>,
    pub position: Option<i32>,
    pub permissions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscordChannelSummary {
    pub guild_id: String,
    pub channel_id: String,
    pub parent_channel_id: Option<String>,
    pub name: Option<String>,
    pub kind: String,
    pub position: Option<i32>,
    pub nsfw: bool,
    pub permission_summary: serde_json::Value,
    pub bot_can_view: bool,
    pub bot_can_send_messages: bool,
    pub bot_can_manage_messages: bool,
    pub bot_can_read_message_history: bool,
    pub bot_can_manage_webhooks: bool,
    pub bot_can_add_reactions: bool,
    pub bot_can_embed_links: bool,
    pub bot_can_attach_files: bool,
    pub bot_can_use_external_emojis: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordCurrentUser {
    id: String,
}

#[derive(Debug, Deserialize)]
struct DiscordGuildResponse {
    roles: Option<Vec<DiscordRoleResponse>>,
}

#[derive(Debug, Deserialize)]
struct DiscordUserGuildResponse {
    id: String,
    name: String,
    icon: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordRoleResponse {
    id: String,
    name: Option<String>,
    position: Option<i32>,
    permissions: String,
}

#[derive(Debug, Deserialize)]
struct DiscordMemberResponse {
    roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordChannelResponse {
    id: String,
    #[serde(rename = "type")]
    kind: i32,
    guild_id: Option<String>,
    parent_id: Option<String>,
    name: Option<String>,
    position: Option<i32>,
    nsfw: Option<bool>,
    permission_overwrites: Option<Vec<DiscordPermissionOverwriteResponse>>,
}

#[derive(Debug, Deserialize)]
struct DiscordPermissionOverwriteResponse {
    id: String,
    #[serde(rename = "type")]
    kind: i32,
    allow: String,
    deny: String,
}

#[derive(Debug, Serialize)]
struct DiscordMemberTimeoutRequest<'a> {
    communication_disabled_until: &'a str,
}

#[derive(Debug, Serialize)]
struct DiscordBanRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    delete_message_seconds: Option<u32>,
}

pub struct DiscordRestClient {
    http: reqwest::Client,
    bot_token: String,
    api_base: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandReply {
    pub content: String,
    pub ephemeral: bool,
}

impl CommandReply {
    fn ephemeral(content: impl Into<String>) -> Self {
        Self {
            content: truncate_discord_message(content.into()),
            ephemeral: true,
        }
    }
}

pub fn plan(config: &AppConfig) -> DiscordPlan {
    let mut missing = Vec::new();

    if config.discord.token.is_none() {
        missing.push("DISCORD_TOKEN");
    }
    if config.discord.application_id.is_none() {
        missing.push("DISCORD_APPLICATION_ID");
    }
    if config.discord.dev_guild_id.is_none() {
        missing.push("DISCORD_DEV_GUILD_ID");
    }

    DiscordPlan {
        configured: missing.is_empty(),
        missing,
        required_intents: required_intent_names(&config.feature_gates),
        initial_commands: initial_command_names(),
    }
}

impl DiscordRestClient {
    pub fn from_config(config: &AppConfig) -> Result<Self> {
        let bot_token = config
            .discord
            .token
            .as_ref()
            .context("DISCORD_TOKEN is not configured")?
            .expose_secret()
            .to_owned();
        Self::new(bot_token)
    }

    pub fn new(bot_token: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("tjarvis-v3-discord/0.1")
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build()
            .context("failed to build Discord REST client")?;
        Ok(Self {
            http,
            bot_token,
            api_base: DISCORD_API_BASE.to_owned(),
        })
    }

    pub async fn guilds(&self) -> Result<Vec<DiscordGuildSummary>> {
        let guilds = self
            .get::<Vec<DiscordUserGuildResponse>>("/users/@me/guilds")
            .await?;
        Ok(guilds
            .into_iter()
            .map(|guild| DiscordGuildSummary {
                guild_id: guild.id,
                name: Some(guild.name),
                icon_hash: guild.icon,
            })
            .collect())
    }

    pub async fn current_user_id(&self) -> Result<String> {
        let bot_user = self.get::<DiscordCurrentUser>("/users/@me").await?;
        Ok(bot_user.id)
    }

    pub async fn guild_channels(&self, guild_id: &str) -> Result<Vec<DiscordChannelSummary>> {
        validate_snowflake("guild_id", guild_id)?;
        let bot_user = self.get::<DiscordCurrentUser>("/users/@me").await?;
        let guild = self
            .get::<DiscordGuildResponse>(&format!("/guilds/{guild_id}"))
            .await
            .context("failed to fetch Discord guild for channel census")?;
        let bot_member = self
            .get::<DiscordMemberResponse>(&format!("/guilds/{guild_id}/members/{}", bot_user.id))
            .await
            .context("failed to fetch bot member for channel census")?;
        let channels = self
            .get::<Vec<DiscordChannelResponse>>(&format!("/guilds/{guild_id}/channels"))
            .await
            .context("failed to fetch Discord guild channels")?;

        let role_permissions = guild
            .roles
            .unwrap_or_default()
            .into_iter()
            .map(|role| {
                let permissions = role.permissions.parse::<u64>().unwrap_or_default();
                (role.id, permissions)
            })
            .collect::<HashMap<_, _>>();
        let bot_role_ids = bot_member.roles;
        let base_permissions = base_permissions(guild_id, &role_permissions, &bot_role_ids);

        Ok(channels
            .into_iter()
            .map(|channel| {
                channel_summary(
                    guild_id,
                    &bot_user.id,
                    base_permissions,
                    &bot_role_ids,
                    channel,
                )
            })
            .collect())
    }

    pub async fn guild_roles(&self, guild_id: &str) -> Result<Vec<DiscordRoleSummary>> {
        validate_snowflake("guild_id", guild_id)?;
        let guild = self
            .get::<DiscordGuildResponse>(&format!("/guilds/{guild_id}"))
            .await
            .context("failed to fetch Discord guild for role census")?;

        Ok(guild
            .roles
            .unwrap_or_default()
            .into_iter()
            .map(|role| DiscordRoleSummary {
                guild_id: guild_id.to_owned(),
                role_id: role.id,
                name: role.name,
                position: role.position,
                permissions: Some(role.permissions),
            })
            .collect())
    }

    pub async fn guild_member_roles(&self, guild_id: &str, user_id: &str) -> Result<Vec<String>> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        let member = self
            .get::<DiscordMemberResponse>(&format!("/guilds/{guild_id}/members/{user_id}"))
            .await
            .context("failed to fetch Discord guild member for RBAC")?;
        Ok(member.roles)
    }

    pub async fn add_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        validate_snowflake("role_id", role_id)?;
        let path = format!("/guilds/{guild_id}/members/{user_id}/roles/{role_id}");
        let response = self
            .http
            .put(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        role_response(response)
    }

    pub async fn remove_member_role(
        &self,
        guild_id: &str,
        user_id: &str,
        role_id: &str,
    ) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        validate_snowflake("role_id", role_id)?;
        let path = format!("/guilds/{guild_id}/members/{user_id}/roles/{role_id}");
        let response = self
            .http
            .delete(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(());
        }
        role_response(response)
    }

    pub async fn delete_channel_message(&self, channel_id: &str, message_id: &str) -> Result<()> {
        validate_snowflake("channel_id", channel_id)?;
        validate_snowflake("message_id", message_id)?;
        let path = format!("/channels/{channel_id}/messages/{message_id}");
        let response = self
            .http
            .delete(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if status.as_u16() == 404 {
            return Ok(());
        }
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        Ok(())
    }

    pub async fn timeout_guild_member(
        &self,
        guild_id: &str,
        user_id: &str,
        until: chrono::DateTime<chrono::Utc>,
    ) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        let path = format!("/guilds/{guild_id}/members/{user_id}");
        let until = until.to_rfc3339();
        let response = self
            .http
            .patch(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .json(&DiscordMemberTimeoutRequest {
                communication_disabled_until: &until,
            })
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        Ok(())
    }

    pub async fn kick_guild_member(&self, guild_id: &str, user_id: &str) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        let path = format!("/guilds/{guild_id}/members/{user_id}");
        let response = self
            .http
            .delete(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        Ok(())
    }

    pub async fn ban_guild_user(
        &self,
        guild_id: &str,
        user_id: &str,
        delete_message_seconds: Option<u32>,
    ) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        let path = format!("/guilds/{guild_id}/bans/{user_id}");
        let response = self
            .http
            .put(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .json(&DiscordBanRequest {
                delete_message_seconds,
            })
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        Ok(())
    }

    pub async fn unban_guild_user(&self, guild_id: &str, user_id: &str) -> Result<()> {
        validate_snowflake("guild_id", guild_id)?;
        validate_snowflake("user_id", user_id)?;
        let path = format!("/guilds/{guild_id}/bans/{user_id}");
        let response = self
            .http
            .delete(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if status.as_u16() == 404 {
            return Ok(());
        }
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        Ok(())
    }

    async fn get<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let response = self
            .http
            .get(format!("{}{}", self.api_base, path))
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.bot_token),
            )
            .send()
            .await
            .with_context(|| format!("failed to call Discord REST path {path}"))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let trimmed = body.trim().chars().take(240).collect::<String>();
            bail!("Discord REST path {path} returned HTTP {status}: {trimmed}");
        }
        response
            .json::<T>()
            .await
            .with_context(|| format!("failed to decode Discord REST path {path}"))
    }
}

pub fn required_gateway_intents(feature_gates: &FeatureGates) -> GatewayIntents {
    let mut intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::GUILD_WEBHOOKS
        | GatewayIntents::GUILD_SCHEDULED_EVENTS;

    if feature_gates.message_content {
        intents |= GatewayIntents::MESSAGE_CONTENT;
    }
    if feature_gates.guild_members {
        intents |= GatewayIntents::GUILD_MEMBERS;
    }
    if feature_gates.voice {
        intents |= GatewayIntents::GUILD_VOICE_STATES;
    }

    intents
}

pub fn required_intent_names(feature_gates: &FeatureGates) -> Vec<&'static str> {
    let mut names = vec![
        "GUILDS",
        "GUILD_MESSAGES",
        "GUILD_MESSAGE_REACTIONS",
        "GUILD_WEBHOOKS",
        "GUILD_SCHEDULED_EVENTS",
    ];

    if feature_gates.message_content {
        names.push("MESSAGE_CONTENT");
    }
    if feature_gates.guild_members {
        names.push("GUILD_MEMBERS");
    }
    if feature_gates.voice {
        names.push("GUILD_VOICE_STATES");
    }

    names
}

fn base_permissions(
    guild_id: &str,
    role_permissions: &HashMap<String, u64>,
    bot_role_ids: &[String],
) -> u64 {
    let mut permissions = role_permissions.get(guild_id).copied().unwrap_or_default();
    for role_id in bot_role_ids {
        if let Some(role_permissions) = role_permissions.get(role_id) {
            permissions |= *role_permissions;
        }
    }
    permissions
}

fn channel_summary(
    expected_guild_id: &str,
    bot_user_id: &str,
    base_permissions: u64,
    bot_role_ids: &[String],
    channel: DiscordChannelResponse,
) -> DiscordChannelSummary {
    let mut permissions = base_permissions;
    let mut last_error = None;
    let guild_id = channel
        .guild_id
        .unwrap_or_else(|| expected_guild_id.to_owned());

    if permissions & PERMISSION_ADMINISTRATOR != 0 {
        permissions = u64::MAX;
    } else if let Some(overwrites) = channel.permission_overwrites.as_ref() {
        permissions = apply_channel_overwrites(
            expected_guild_id,
            bot_user_id,
            bot_role_ids,
            permissions,
            overwrites,
        );
    } else {
        last_error =
            Some("Discord channel response did not include permission overwrites".to_owned());
    }

    let bot_can_view = has_permission(permissions, PERMISSION_VIEW_CHANNEL);
    let permission_summary = json!({
        "computed_permissions": permissions.to_string(),
        "administrator": has_permission(permissions, PERMISSION_ADMINISTRATOR),
        "channel_type": channel.kind,
        "channel_type_name": channel_kind_name(channel.kind),
        "visible_to_bot": bot_can_view,
    });

    DiscordChannelSummary {
        guild_id,
        channel_id: channel.id,
        parent_channel_id: channel.parent_id,
        name: channel.name,
        kind: channel_kind_name(channel.kind).to_owned(),
        position: channel.position,
        nsfw: channel.nsfw.unwrap_or(false),
        permission_summary,
        bot_can_view,
        bot_can_send_messages: has_permission(permissions, PERMISSION_SEND_MESSAGES),
        bot_can_manage_messages: has_permission(permissions, PERMISSION_MANAGE_MESSAGES),
        bot_can_read_message_history: has_permission(permissions, PERMISSION_READ_MESSAGE_HISTORY),
        bot_can_manage_webhooks: has_permission(permissions, PERMISSION_MANAGE_WEBHOOKS),
        bot_can_add_reactions: has_permission(permissions, PERMISSION_ADD_REACTIONS),
        bot_can_embed_links: has_permission(permissions, PERMISSION_EMBED_LINKS),
        bot_can_attach_files: has_permission(permissions, PERMISSION_ATTACH_FILES),
        bot_can_use_external_emojis: has_permission(permissions, PERMISSION_USE_EXTERNAL_EMOJIS),
        last_error,
    }
}

fn apply_channel_overwrites(
    guild_id: &str,
    bot_user_id: &str,
    bot_role_ids: &[String],
    mut permissions: u64,
    overwrites: &[DiscordPermissionOverwriteResponse],
) -> u64 {
    if let Some(overwrite) = overwrites
        .iter()
        .find(|overwrite| overwrite.kind == 0 && overwrite.id == guild_id)
    {
        permissions = apply_overwrite(permissions, overwrite);
    }

    let mut role_allow = 0_u64;
    let mut role_deny = 0_u64;
    for overwrite in overwrites.iter().filter(|overwrite| {
        overwrite.kind == 0 && bot_role_ids.iter().any(|id| id == &overwrite.id)
    }) {
        role_allow |= overwrite.allow.parse::<u64>().unwrap_or_default();
        role_deny |= overwrite.deny.parse::<u64>().unwrap_or_default();
    }
    permissions &= !role_deny;
    permissions |= role_allow;

    if let Some(overwrite) = overwrites
        .iter()
        .find(|overwrite| overwrite.kind == 1 && overwrite.id == bot_user_id)
    {
        permissions = apply_overwrite(permissions, overwrite);
    }

    permissions
}

fn apply_overwrite(permissions: u64, overwrite: &DiscordPermissionOverwriteResponse) -> u64 {
    let allow = overwrite.allow.parse::<u64>().unwrap_or_default();
    let deny = overwrite.deny.parse::<u64>().unwrap_or_default();
    (permissions & !deny) | allow
}

fn has_permission(permissions: u64, bit: u64) -> bool {
    permissions & PERMISSION_ADMINISTRATOR != 0 || permissions & bit != 0
}

fn channel_kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "text",
        2 => "voice",
        4 => "category",
        5 => "announcement",
        10 => "announcement_thread",
        11 => "public_thread",
        12 => "private_thread",
        13 => "stage_voice",
        15 => "forum",
        16 => "media",
        _ => "other",
    }
}

fn role_response(response: reqwest::Response) -> Result<()> {
    // The worker needs the typed HTTP status to distinguish retryable failures.
    // Do not store Discord's response body or URL in a durable receipt.
    let status = response.status();
    response
        .error_for_status_ref()
        .map_err(reqwest::Error::without_url)
        .with_context(|| format!("Discord role update returned HTTP {status}"))?;
    if !status.is_success() {
        bail!("Discord role update returned HTTP {status}");
    }
    Ok(())
}

fn validate_snowflake(label: &str, value: &str) -> Result<()> {
    if value.len() < 17 || value.len() > 20 || !value.chars().all(|ch| ch.is_ascii_digit()) {
        bail!("{label} must be a Discord snowflake");
    }
    Ok(())
}

pub fn initial_command_names() -> Vec<&'static str> {
    vec![
        "/tjarvis status",
        "/tjarvis doctor",
        "/tjarvis testmode",
        "/tjarvis live",
        "/tjarvis modules",
        "/tjarvis backup",
        "/translation test",
        "/translation route list",
        "/translation route enable",
        "/translation route disable",
        "/translation group list",
        "/translation group enable",
        "/translation group disable",
        "/events status",
        "/automod status",
        "/mod case",
    ]
}

pub fn initial_command_builders() -> Vec<CreateCommand> {
    vec![
        CreateCommand::new("tjarvis")
            .description("TJARVIS V3 operator controls")
            .dm_permission(false)
            .add_option(subcommand(
                "status",
                "Show daemon, DB, Discord, and write-mode status",
            ))
            .add_option(subcommand("doctor", "Run the readiness Doctor"))
            .add_option(subcommand("testmode", "Request test mode for this guild"))
            .add_option(subcommand(
                "live",
                "Request live mode after Doctor gates pass",
            ))
            .add_option(subcommand(
                "modules",
                "List module enabled state for this guild",
            ))
            .add_option(subcommand("backup", "Show recent backup status")),
        CreateCommand::new("translation")
            .description("Translation routes and provider checks")
            .dm_permission(false)
            .add_option(
                subcommand("test", "Translate text through the configured provider")
                    .add_sub_option(string_option("from", "Source language code", true))
                    .add_sub_option(string_option("to", "Target language code", true))
                    .add_sub_option(string_option("text", "Text to translate", true)),
            )
            .add_option(
                group("route", "Translation route controls")
                    .add_sub_option(subcommand("list", "List translation routes"))
                    .add_sub_option(
                        subcommand("enable", "Enable a translation route")
                            .add_sub_option(string_option("id", "Route UUID", true)),
                    )
                    .add_sub_option(
                        subcommand("disable", "Disable a translation route")
                            .add_sub_option(string_option("id", "Route UUID", true)),
                    ),
            )
            .add_option(
                group("group", "Translation group controls")
                    .add_sub_option(subcommand("list", "List translation groups"))
                    .add_sub_option(
                        subcommand("enable", "Enable a translation group")
                            .add_sub_option(string_option("id", "Group UUID", true)),
                    )
                    .add_sub_option(
                        subcommand("disable", "Disable a translation group")
                            .add_sub_option(string_option("id", "Group UUID", true)),
                    ),
            ),
        CreateCommand::new("events")
            .description("Event module status")
            .dm_permission(false)
            .add_option(subcommand(
                "status",
                "Show event source and instance status",
            )),
        CreateCommand::new("automod")
            .description("Automod module status")
            .dm_permission(false)
            .add_option(subcommand("status", "Show automod rule status")),
        CreateCommand::new("mod")
            .description("Moderation case lookup")
            .dm_permission(false)
            .add_option(
                subcommand("case", "Look up a moderation case").add_sub_option(integer_option(
                    "id",
                    "Moderation case ID",
                    true,
                )),
            ),
    ]
}

pub type PoiseError = poise::serenity_prelude::Error;

#[derive(Clone)]
struct Handler {
    config: Arc<AppConfig>,
    pool: PgPool,
}

struct TranslationMessageFanout {
    route_id: Option<Uuid>,
    group_id: Option<Uuid>,
    explicit_webhook_id: Option<Uuid>,
    plan: tjarvis_translation::TranslationDeliveryPlan,
}

struct TranslationReplyContext {
    source_channel_id: String,
    source_message_id: String,
    target_channel_id: Option<String>,
    target_message_id: Option<String>,
    target_message_url: Option<String>,
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: SerenityContext, ready: Ready) {
        tracing::info!(
            user_id = %ready.user.id,
            user_name = %ready.user.name,
            guild_count = ready.guilds.len(),
            "discord gateway ready"
        );

        if let Err(error) = register_dev_guild_commands(&ctx, &self.config).await {
            tracing::error!(error = %error, "failed to register dev guild slash commands");
        }
    }

    async fn interaction_create(&self, ctx: SerenityContext, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };

        let reply = match execute_slash_command(&self.config, &self.pool, &command).await {
            Ok(reply) => reply,
            Err(error) => CommandReply::ephemeral(format!("TJARVIS command failed: {error}")),
        };

        if let Err(error) = command
            .create_response(
                &ctx.http,
                CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new()
                        .content(reply.content)
                        .ephemeral(reply.ephemeral)
                        .allowed_mentions(
                            CreateAllowedMentions::new()
                                .all_users(false)
                                .all_roles(false)
                                .everyone(false),
                        ),
                ),
            )
            .await
        {
            tracing::warn!(error = %error, "failed to respond to slash command");
        }
    }

    async fn message(&self, _ctx: SerenityContext, message: Message) {
        let mut live_automod_action_count = 0_usize;
        match process_automod_message(&self.config, &self.pool, &message).await {
            Ok(outcome) => {
                live_automod_action_count = outcome.live_action_count;
                if outcome.detection_count > 0 {
                    tracing::info!(
                        message_id = %message.id,
                        channel_id = %message.channel_id,
                        detection_count = outcome.detection_count,
                        live_action_count = outcome.live_action_count,
                        "recorded automod detections from Discord gateway"
                    );
                }
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %message.id,
                    channel_id = %message.channel_id,
                    error = %error,
                    "automod message evaluation failed"
                );
            }
        }

        if live_automod_action_count > 0 {
            tracing::info!(
                message_id = %message.id,
                channel_id = %message.channel_id,
                live_action_count = live_automod_action_count,
                "skipping translation fanout for message with queued live automod action"
            );
            return;
        }

        match process_translation_message(&self.config, &self.pool, &message).await {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    message_id = %message.id,
                    channel_id = %message.channel_id,
                    delivery_count = count,
                    "queued translation fanout deliveries"
                );
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %message.id,
                    channel_id = %message.channel_id,
                    error = %error,
                    "translation message fanout failed"
                );
            }
        }
    }

    async fn guild_member_addition(&self, _ctx: SerenityContext, new_member: Member) {
        match process_onboarding_arrival(&self.config, &self.pool, &new_member).await {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    guild_id = %new_member.guild_id,
                    user_id = %new_member.user.id,
                    delivery_count = count,
                    "queued onboarding arrival deliveries"
                );
            }
            Err(error) => {
                tracing::warn!(
                    guild_id = %new_member.guild_id,
                    user_id = %new_member.user.id,
                    error = %error,
                    "onboarding arrival delivery failed"
                );
            }
        }
    }

    async fn guild_member_removal(
        &self,
        _ctx: SerenityContext,
        guild_id: GuildId,
        user: User,
        member_data_if_available: Option<Member>,
    ) {
        match process_onboarding_departure(
            &self.config,
            &self.pool,
            guild_id,
            &user,
            member_data_if_available.as_ref(),
        )
        .await
        {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    guild_id = %guild_id,
                    user_id = %user.id,
                    delivery_count = count,
                    "queued onboarding departure deliveries"
                );
            }
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    user_id = %user.id,
                    error = %error,
                    "onboarding departure delivery failed"
                );
            }
        }
    }

    async fn reaction_add(&self, ctx: SerenityContext, reaction: Reaction) {
        let bot_id = ctx.cache.current_user().id;
        match process_translation_reaction(&self.config, &self.pool, bot_id, &reaction, "add").await
        {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    mirror_count = count,
                    "queued translation reaction mirror deliveries"
                );
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    error = %error,
                    "translation reaction mirror failed"
                );
            }
        }

        match process_reaction_role(&self.config, &self.pool, &ctx, &reaction, "add").await {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    assignment_count = count,
                    "queued reaction role assignments"
                );
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    error = %error,
                    "reaction role assignment queueing failed"
                );
            }
        }
    }

    async fn reaction_remove(&self, ctx: SerenityContext, reaction: Reaction) {
        let bot_id = ctx.cache.current_user().id;
        match process_translation_reaction(&self.config, &self.pool, bot_id, &reaction, "remove")
            .await
        {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    mirror_count = count,
                    "queued translation reaction mirror removals"
                );
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    error = %error,
                    "translation reaction mirror removal failed"
                );
            }
        }

        match process_reaction_role(&self.config, &self.pool, &ctx, &reaction, "remove").await {
            Ok(0) => {}
            Ok(count) => {
                tracing::info!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    assignment_count = count,
                    "queued reaction role removals"
                );
            }
            Err(error) => {
                tracing::warn!(
                    message_id = %reaction.message_id,
                    channel_id = %reaction.channel_id,
                    error = %error,
                    "reaction role removal queueing failed"
                );
            }
        }
    }
}

pub async fn start_gateway(config: AppConfig, pool: PgPool) -> Result<()> {
    let discord_plan = plan(&config);
    if !discord_plan.configured {
        bail!(
            "discord gateway cannot start; missing {}",
            discord_plan.missing.join(",")
        );
    }

    let token = config
        .discord
        .token
        .as_ref()
        .expect("discord plan guarantees token presence")
        .expose_secret()
        .to_owned();
    let intents = required_gateway_intents(&config.feature_gates);
    let mut client = Client::builder(token, intents)
        .event_handler(Handler {
            config: Arc::new(config.clone()),
            pool,
        })
        .await
        .context("failed to build Discord client")?;

    tracing::info!(
        required_intents = ?discord_plan.required_intents,
        initial_command_count = discord_plan.initial_commands.len(),
        top_level_command_count = initial_command_builders().len(),
        "starting Discord gateway"
    );
    client
        .start_autosharded()
        .await
        .context("Discord gateway stopped with an error")
}

async fn register_dev_guild_commands(ctx: &SerenityContext, config: &AppConfig) -> Result<()> {
    let dev_guild_id = config
        .discord
        .dev_guild_id
        .as_deref()
        .context("DISCORD_DEV_GUILD_ID is not configured")?
        .parse::<u64>()
        .context("DISCORD_DEV_GUILD_ID must be a Discord snowflake")?;
    let commands = initial_command_builders();
    let registered = GuildId::new(dev_guild_id)
        .set_commands(&ctx.http, commands)
        .await
        .context("failed to set dev guild commands")?;

    tracing::info!(
        dev_guild_id = %dev_guild_id,
        registered_count = registered.len(),
        "registered dev guild slash commands"
    );
    Ok(())
}

#[derive(Debug, Clone, Copy, Default)]
struct AutomodGatewayOutcome {
    detection_count: usize,
    live_action_count: usize,
}

async fn process_automod_message(
    config: &AppConfig,
    pool: &PgPool,
    message: &Message,
) -> Result<AutomodGatewayOutcome> {
    let Some(guild_id) = message.guild_id else {
        return Ok(AutomodGatewayOutcome::default());
    };
    if message.author.bot || message.webhook_id.is_some() || message.content.trim().is_empty() {
        return Ok(AutomodGatewayOutcome::default());
    }

    let guild_id = guild_id.get().to_string();
    let channel_id = message.channel_id.get().to_string();
    let message_id = message.id.get().to_string();
    let user_id = message.author.id.get().to_string();
    let rules = tjarvis_db::list_automod_rules(pool, &guild_id).await?;
    if rules.iter().all(|rule| !rule.enabled)
        || !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_automod::MODULE_KEY).await?
    {
        return Ok(AutomodGatewayOutcome::default());
    }

    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_requested = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let context = tjarvis_automod::MessageContext {
        guild_id: guild_id.clone(),
        channel_id: channel_id.clone(),
        user_id: user_id.clone(),
        message_id: message_id.clone(),
        content: message.content.clone(),
    };

    let mut outcome = AutomodGatewayOutcome::default();
    for rule in rules {
        let automod_rule = automod_rule_from_record(&rule)
            .with_context(|| format!("failed to parse automod rule {}", rule.id))?;
        let Some(plan) = tjarvis_automod::evaluate_rule(&automod_rule, &context)? else {
            continue;
        };

        let dry_run = plan.dry_run || !live_requested;
        let live_action = !dry_run && plan.action_kind != "log";
        let status = if dry_run { "planned" } else { "queued" };
        let result = json!({
            "reason": plan.reason.as_str(),
            "score": plan.score,
            "metadata": plan.action_metadata.clone(),
            "source": "discord_gateway",
            "requested_write_mode": requested.as_deref(),
            "live_requested": live_requested,
            "note": if dry_run {
                "automod evaluated in test mode/shadow mode; no Discord action was queued"
            } else {
                "live automod action queued for the durable Discord executor"
            }
        });

        tjarvis_db::record_automod_detection_with_action(
            pool,
            tjarvis_db::AutomodDetectionDraft {
                rule_id: Some(rule.id),
                guild_id: &guild_id,
                channel_id: &channel_id,
                user_id: &user_id,
                message_id: &message_id,
                detection: enrich_automod_detection(plan.detection.clone(), &plan),
                action_kind: &plan.action_kind,
                status,
                dry_run,
                result,
            },
        )
        .await?;

        outcome.detection_count += 1;
        if live_action {
            outcome.live_action_count += 1;
        }
    }

    Ok(outcome)
}

fn enrich_automod_detection(mut detection: Value, plan: &tjarvis_automod::DetectionPlan) -> Value {
    if let Value::Object(ref mut object) = detection {
        object.insert(
            "action_kind".to_owned(),
            Value::String(plan.action_kind.clone()),
        );
        object.insert("reason".to_owned(), Value::String(plan.reason.clone()));
        object.insert("action_metadata".to_owned(), plan.action_metadata.clone());
    }
    detection
}

fn automod_rule_from_record(
    rule: &tjarvis_db::AutomodRuleRecord,
) -> Result<tjarvis_automod::AutomodRule> {
    Ok(tjarvis_automod::AutomodRule {
        id: Some(rule.id.to_string()),
        rule_kind: tjarvis_automod::RuleKind::parse(&rule.rule_kind)?,
        mode: tjarvis_automod::RuleMode::parse(&rule.mode)?,
        enabled: rule.enabled,
        config: tjarvis_automod::RuleConfig::from_json(rule.config.clone())?,
    })
}

async fn process_translation_message(
    config: &AppConfig,
    pool: &PgPool,
    message: &Message,
) -> Result<usize> {
    let Some(guild_id) = message.guild_id else {
        return Ok(0);
    };
    if message.author.bot || message.webhook_id.is_some() || message.content.trim().is_empty() {
        return Ok(0);
    }

    let guild_id = guild_id.get().to_string();
    let source_channel_id = message.channel_id.get().to_string();
    let source_message_id = message.id.get().to_string();
    let author_user_id = message.author.id.get().to_string();
    let author_display_name = translation_webhook_username(message.author.display_name());
    let author_avatar_url = message.author.face();
    let context = tjarvis_translation::MessageContext::user_message();

    let mut fanouts = Vec::new();
    let mut route_count = 0_usize;
    for route in tjarvis_db::list_translation_routes(pool, &guild_id).await? {
        // Mesh Doctor counts both ends of an enabled route as membership.
        if route.enabled
            && (route.source_channel_id == source_channel_id
                || route.target_channel_id == source_channel_id)
        {
            route_count += 1;
        }
        let route_plan = tjarvis_translation::TranslationRoute {
            source_channel_id: route.source_channel_id.clone(),
            target_channel_id: route.target_channel_id.clone(),
            source_language: route.source_language.clone(),
            target_language: route.target_language.clone(),
            enabled: route.enabled,
        };
        if let Some(plan) = tjarvis_translation::plan_route_delivery(
            &route_plan,
            &source_channel_id,
            &context,
            true,
        ) {
            fanouts.push(TranslationMessageFanout {
                route_id: Some(route.id),
                group_id: None,
                explicit_webhook_id: route.webhook_id,
                plan,
            });
        }
    }

    let mut enabled_group_count_for_source = 0_usize;
    for group in tjarvis_db::list_translation_groups(pool, &guild_id).await? {
        if !group.enabled {
            continue;
        }
        let group_channels = tjarvis_db::list_translation_group_channels(pool, group.id).await?;
        if group_channels
            .iter()
            .any(|channel| channel.channel_id == source_channel_id)
        {
            enabled_group_count_for_source += 1;
        }
        let planning_channels = group_channels
            .iter()
            .map(|channel| tjarvis_translation::TranslationGroupChannel {
                channel_id: channel.channel_id.clone(),
                language: channel.language.clone(),
            })
            .collect::<Vec<_>>();
        for plan in tjarvis_translation::plan_group_fanout(
            &planning_channels,
            &source_channel_id,
            &context,
            true,
        ) {
            let explicit_webhook_id = group_channels
                .iter()
                .find(|channel| channel.channel_id == plan.target_channel_id)
                .and_then(|channel| channel.webhook_id);
            fanouts.push(TranslationMessageFanout {
                route_id: None,
                group_id: Some(group.id),
                explicit_webhook_id,
                plan,
            });
        }
    }

    if fanouts.is_empty()
        || !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_translation::MODULE_KEY)
            .await?
        || !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_webhooks::MODULE_KEY).await?
        || tjarvis_db::is_translation_target(
            pool,
            &guild_id,
            &source_channel_id,
            &source_message_id,
        )
        .await?
    {
        return Ok(0);
    }

    let mesh_conflict_for_source =
        route_count > 0 && enabled_group_count_for_source > 0 || enabled_group_count_for_source > 1;
    if mesh_conflict_for_source {
        tracing::warn!(
            guild_id = %guild_id,
            channel_id = %source_channel_id,
            route_count,
            group_count = enabled_group_count_for_source,
            "translation fanout forced to test mode because mesh Doctor would block this source channel"
        );
    }

    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_requested = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let live_allowed = live_requested && !mesh_conflict_for_source;
    let client = tjarvis_translation::LibreTranslateClient::new(
        config.libretranslate_url.clone(),
        config
            .libretranslate_api_key
            .as_ref()
            .map(|secret| secret.expose_secret().to_owned()),
    )?;
    let mut queued = 0_usize;
    let mut seen = HashSet::new();
    let source_message_url = discord_message_url(&guild_id, &source_channel_id, &source_message_id);

    for fanout in fanouts {
        let dedupe_key = (
            fanout.plan.target_channel_id.clone(),
            fanout.plan.target_language.clone(),
        );
        if !seen.insert(dedupe_key) {
            continue;
        }

        let translated = match client
            .translate(
                &fanout.plan.source_language,
                &fanout.plan.target_language,
                &message.content,
            )
            .await
        {
            Ok(result) => result.translated_text,
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    source_channel_id = %source_channel_id,
                    target_channel_id = %fanout.plan.target_channel_id,
                    error = %error,
                    "translation provider failed for message fanout"
                );
                continue;
            }
        };
        let webhook_id = tjarvis_db::get_matching_active_webhook(
            pool,
            &guild_id,
            &fanout.plan.target_channel_id,
            fanout.explicit_webhook_id,
        )
        .await?
        .map(|webhook| webhook.id);
        let dry_run = translation_delivery_dry_run(live_allowed, webhook_id);
        let reply_context =
            translation_reply_context(pool, &guild_id, message, &fanout.plan.target_channel_id)
                .await?;
        let translated_text = translation_content_with_reply_prefix(
            translated,
            reply_context
                .as_ref()
                .and_then(|reply| reply.target_message_url.as_deref()),
        );
        let translated_text = truncate_discord_message(translated_text);
        let idempotency_key = format!(
            "translation:{}:{}:{}",
            source_message_id, fanout.plan.target_channel_id, fanout.plan.target_language
        );
        let delivery = tjarvis_db::record_translation_fanout_delivery(
            pool,
            tjarvis_db::TranslationFanoutDeliveryDraft {
                route_id: fanout.route_id,
                group_id: fanout.group_id,
                webhook_id,
                guild_id: &guild_id,
                source_channel_id: &fanout.plan.source_channel_id,
                source_message_id: &source_message_id,
                target_channel_id: &fanout.plan.target_channel_id,
                source_language: &fanout.plan.source_language,
                target_language: &fanout.plan.target_language,
                translated_text: &translated_text,
                dry_run,
                idempotency_key: &idempotency_key,
                source_author_id: Some(&author_user_id),
                source_author_display_name: Some(&author_display_name),
                source_author_avatar_url: Some(&author_avatar_url),
                source_message_url: Some(&source_message_url),
                source_reply_channel_id: reply_context
                    .as_ref()
                    .map(|reply| reply.source_channel_id.as_str()),
                source_reply_message_id: reply_context
                    .as_ref()
                    .map(|reply| reply.source_message_id.as_str()),
                target_reply_channel_id: reply_context
                    .as_ref()
                    .and_then(|reply| reply.target_channel_id.as_deref()),
                target_reply_message_id: reply_context
                    .as_ref()
                    .and_then(|reply| reply.target_message_id.as_deref()),
                target_reply_message_url: reply_context
                    .as_ref()
                    .and_then(|reply| reply.target_message_url.as_deref()),
            },
        )
        .await?;
        queued += usize::from(delivery.is_some());
    }

    Ok(queued)
}

async fn process_onboarding_arrival(
    config: &AppConfig,
    pool: &PgPool,
    member: &Member,
) -> Result<usize> {
    if member.user.bot {
        return Ok(0);
    }

    let guild_id = member.guild_id.get().to_string();
    if !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_onboarding::MODULE_KEY).await? {
        return Ok(0);
    }
    let user_id = member.user.id.get().to_string();
    let username = member.display_name().to_owned();
    let avatar_url = member.face();
    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_allowed = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let rules = tjarvis_db::list_welcome_rules(pool, &guild_id).await?;
    let mut queued = 0_usize;

    for rule in rules.into_iter().filter(|rule| rule.enabled) {
        match queue_onboarding_rule_delivery(
            pool,
            OnboardingRuleDelivery {
                event_kind: "arrival",
                rule_kind: "welcome",
                rule_id: rule.id,
                guild_id: &rule.guild_id,
                channel_id: &rule.channel_id,
                template: &rule.template,
                default_content: tjarvis_onboarding::default_welcome_content(),
                user_id: &user_id,
                username: &username,
                user_avatar_url: Some(avatar_url.as_str()),
                live_allowed,
            },
        )
        .await
        {
            Ok(true) => queued += 1,
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    rule_id = %rule.id,
                    user_id = %user_id,
                    error = %error,
                    "failed to queue onboarding arrival rule"
                );
            }
        }
    }

    let autorole_rules = tjarvis_db::list_autorole_rules(pool, &guild_id).await?;
    for rule in autorole_rules.into_iter().filter(|rule| rule.enabled) {
        if let Err(error) = validate_snowflake("role_id", &rule.role_id) {
            tracing::warn!(
                guild_id = %guild_id,
                rule_id = %rule.id,
                role_id = %rule.role_id,
                error = %error,
                "skipping invalid autorole rule"
            );
            continue;
        }
        let dry_run = !live_allowed;
        match tjarvis_db::queue_autorole_assignment(
            pool,
            tjarvis_db::NewAutoroleAssignment {
                autorole_rule_id: Some(rule.id),
                guild_id: &rule.guild_id,
                user_id: &user_id,
                role_id: &rule.role_id,
                dry_run,
                request_metadata: json!({
                    "event_kind": "arrival",
                    "rule_id": rule.id,
                    "user_id": &user_id,
                    "username": &username,
                    "role_id": &rule.role_id,
                    "live_allowed": live_allowed,
                    "note": if dry_run {
                        "autorole assignment queued as test mode"
                    } else {
                        "autorole assignment queued for live Discord role grant"
                    },
                }),
                actor_user_id: None,
            },
        )
        .await
        {
            Ok((_assignment, _job)) => queued += 1,
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    rule_id = %rule.id,
                    user_id = %user_id,
                    error = %error,
                    "failed to queue onboarding autorole rule"
                );
            }
        }
    }

    Ok(queued)
}

async fn process_onboarding_departure(
    config: &AppConfig,
    pool: &PgPool,
    guild_id: GuildId,
    user: &User,
    member_data_if_available: Option<&Member>,
) -> Result<usize> {
    if user.bot {
        return Ok(0);
    }

    let guild_id = guild_id.get().to_string();
    if !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_onboarding::MODULE_KEY).await? {
        return Ok(0);
    }
    let user_id = user.id.get().to_string();
    let username = member_data_if_available
        .map(Member::display_name)
        .unwrap_or_else(|| user.display_name())
        .to_owned();
    let avatar_url = member_data_if_available
        .map(Member::face)
        .unwrap_or_else(|| user.face());
    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_allowed = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let rules = tjarvis_db::list_goodbye_rules(pool, &guild_id).await?;
    let mut queued = 0_usize;

    for rule in rules.into_iter().filter(|rule| rule.enabled) {
        match queue_onboarding_rule_delivery(
            pool,
            OnboardingRuleDelivery {
                event_kind: "departure",
                rule_kind: "goodbye",
                rule_id: rule.id,
                guild_id: &rule.guild_id,
                channel_id: &rule.channel_id,
                template: &rule.template,
                default_content: tjarvis_onboarding::default_goodbye_content(),
                user_id: &user_id,
                username: &username,
                user_avatar_url: Some(avatar_url.as_str()),
                live_allowed,
            },
        )
        .await
        {
            Ok(true) => queued += 1,
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    rule_id = %rule.id,
                    user_id = %user_id,
                    error = %error,
                    "failed to queue onboarding departure rule"
                );
            }
        }
    }

    Ok(queued)
}

struct OnboardingRuleDelivery<'a> {
    event_kind: &'static str,
    rule_kind: &'static str,
    rule_id: Uuid,
    guild_id: &'a str,
    channel_id: &'a str,
    template: &'a serde_json::Value,
    default_content: &'static str,
    user_id: &'a str,
    username: &'a str,
    user_avatar_url: Option<&'a str>,
    live_allowed: bool,
}

async fn queue_onboarding_rule_delivery(
    pool: &PgPool,
    delivery: OnboardingRuleDelivery<'_>,
) -> Result<bool> {
    if !tjarvis_db::guild_allows_module(pool, delivery.guild_id, tjarvis_webhooks::MODULE_KEY)
        .await?
    {
        return Ok(false);
    }
    let template = tjarvis_onboarding::OnboardingTemplate::from_json(
        delivery.template.clone(),
        delivery.default_content,
    )?;
    let preview = tjarvis_onboarding::render_template(
        &template,
        &tjarvis_onboarding::MemberContext {
            guild_id: delivery.guild_id.to_owned(),
            user_id: delivery.user_id.to_owned(),
            username: Some(delivery.username.to_owned()),
        },
    )?;
    let alias = json_string_field(delivery.template, &["alias", "username"]);
    let avatar_url = json_string_field(delivery.template, &["avatar_url"]).or_else(|| {
        delivery
            .user_avatar_url
            .map(str::to_owned)
            .filter(|url| !url.trim().is_empty())
    });
    let payload = tjarvis_webhooks::WebhookPayload::dry_run_test(preview.content.clone())
        .with_identity(alias, avatar_url);
    let webhook_id = if delivery.live_allowed {
        tjarvis_db::get_active_webhook_for_channel(pool, delivery.guild_id, delivery.channel_id)
            .await?
            .map(|webhook| webhook.id)
    } else {
        None
    };
    let dry_run = onboarding_delivery_dry_run(delivery.live_allowed, webhook_id);
    let idempotency_key = format!(
        "onboarding:{}:{}:{}:{}:{}",
        delivery.event_kind,
        delivery.rule_id,
        delivery.guild_id,
        delivery.user_id,
        chrono::Utc::now().timestamp_millis()
    );
    let delivery_id = tjarvis_db::record_webhook_delivery_event(
        pool,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id,
            guild_id: delivery.guild_id,
            channel_id: delivery.channel_id,
            module_key: tjarvis_onboarding::MODULE_KEY,
            idempotency_key: Some(&idempotency_key),
            status: "queued",
            dry_run,
            discord_message_id: None,
            request_metadata: json!({
                "payload": payload,
                "preview": preview,
                "onboarding": {
                    "event_kind": delivery.event_kind,
                    "rule_kind": delivery.rule_kind,
                    "rule_id": delivery.rule_id,
                    "user_id": delivery.user_id,
                    "username": delivery.username,
                    "channel_id": delivery.channel_id,
                    "resolved_webhook_id": webhook_id,
                    "live_allowed": delivery.live_allowed,
                },
                "note": if dry_run {
                    "onboarding delivery queued as test mode"
                } else {
                    "onboarding delivery queued for live webhook delivery"
                },
            }),
            response_metadata: serde_json::Value::Object(Default::default()),
            error: None,
        },
    )
    .await?;

    if tjarvis_db::enqueue_webhook_delivery_job(pool, delivery_id, None)
        .await?
        .is_none()
    {
        tracing::warn!(
            delivery_id = %delivery_id,
            "onboarding delivery disappeared before enqueue"
        );
        return Ok(false);
    }

    Ok(true)
}

fn onboarding_delivery_dry_run(live_allowed: bool, webhook_id: Option<Uuid>) -> bool {
    !live_allowed || webhook_id.is_none()
}

fn translation_delivery_dry_run(live_allowed: bool, webhook_id: Option<Uuid>) -> bool {
    !live_allowed || webhook_id.is_none()
}

fn translation_webhook_username(display_name: &str) -> String {
    const LIMIT: usize = 80;
    let trimmed = display_name.trim();
    let fallback = if trimmed.is_empty() {
        "Discord User"
    } else {
        trimmed
    };
    if fallback.chars().count() > LIMIT {
        fallback.chars().take(LIMIT).collect()
    } else {
        fallback.to_owned()
    }
}

async fn process_translation_reaction(
    config: &AppConfig,
    pool: &PgPool,
    bot_id: UserId,
    reaction: &Reaction,
    action: &str,
) -> Result<usize> {
    let Some(guild_id) = reaction.guild_id else {
        return Ok(0);
    };
    let Some(actor_user_id) = reaction.user_id else {
        return Ok(0);
    };
    if actor_user_id == bot_id {
        return Ok(0);
    }

    let guild_id = guild_id.get().to_string();
    if !tjarvis_db::guild_allows_module(pool, &guild_id, tjarvis_translation::MODULE_KEY).await? {
        return Ok(0);
    }
    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_requested = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let source_channel_id = reaction.channel_id.get().to_string();
    let source_message_id = reaction.message_id.get().to_string();
    let actor_user_id = actor_user_id.get().to_string();
    let mirrors = tjarvis_db::record_translation_reaction_mirrors(
        pool,
        tjarvis_db::TranslationReactionMirrorDraft {
            guild_id: &guild_id,
            source_channel_id: &source_channel_id,
            source_message_id: &source_message_id,
            emoji: &reaction.emoji.to_string(),
            emoji_api: &reaction.emoji.as_data(),
            action,
            actor_user_id: Some(&actor_user_id),
            dry_run: !live_requested,
        },
    )
    .await?;

    Ok(mirrors.len())
}

async fn process_reaction_role(
    config: &AppConfig,
    pool: &PgPool,
    ctx: &SerenityContext,
    reaction: &Reaction,
    action: &str,
) -> Result<usize> {
    let Some(guild_id) = reaction.guild_id else {
        return Ok(0);
    };
    let Some(user_id) = reaction.user_id else {
        return Ok(0);
    };
    if user_id == ctx.cache.current_user().id {
        return Ok(0);
    }
    if !matches!(action, "add" | "remove") {
        bail!("reaction role action must be add or remove");
    }

    let guild_id = guild_id.get().to_string();
    if !tjarvis_db::guild_allows_module(pool, &guild_id, "roles").await? {
        return Ok(0);
    }
    let channel_id = reaction.channel_id.get().to_string();
    let message_id = reaction.message_id.get().to_string();
    let user_id = user_id.get().to_string();
    let requested = requested_write_mode(pool, &guild_id).await?;
    let live_requested = effective_write_mode(config, requested.as_deref()).allows_live_writes();
    let emoji_display = reaction.emoji.to_string();
    let emoji_api = reaction.emoji.as_data();
    let mut emoji_candidates = vec![emoji_display.clone()];
    if emoji_api != emoji_display {
        emoji_candidates.push(emoji_api.clone());
    }
    let roles = tjarvis_db::matching_reaction_roles(
        pool,
        &guild_id,
        &channel_id,
        &message_id,
        &emoji_candidates,
    )
    .await?;
    let mut queued = 0_usize;

    for role in roles {
        if let Err(error) = validate_snowflake("role_id", &role.role_id) {
            tracing::warn!(
                guild_id = %guild_id,
                reaction_role_id = %role.id,
                role_id = %role.role_id,
                error = %error,
                "skipping invalid reaction role target"
            );
            continue;
        }
        let dry_run = !live_requested;
        match tjarvis_db::queue_reaction_role_assignment(
            pool,
            tjarvis_db::NewReactionRoleAssignment {
                reaction_role_id: Some(role.id),
                guild_id: &guild_id,
                channel_id: &channel_id,
                message_id: &message_id,
                user_id: &user_id,
                role_id: &role.role_id,
                emoji: &role.emoji,
                action,
                dry_run,
                request_metadata: json!({
                    "event_kind": format!("reaction_{action}"),
                    "reaction_role_id": role.id,
                    "channel_id": &channel_id,
                    "message_id": &message_id,
                    "user_id": &user_id,
                    "role_id": &role.role_id,
                    "emoji": &role.emoji,
                    "emoji_display": &emoji_display,
                    "emoji_api": &emoji_api,
                    "live_requested": live_requested,
                    "note": if dry_run {
                        "reaction role assignment queued as test mode"
                    } else {
                        "reaction role assignment queued for live Discord role mutation"
                    },
                }),
                actor_user_id: Some(&user_id),
            },
        )
        .await
        {
            Ok((_assignment, _job)) => queued += 1,
            Err(error) => {
                tracing::warn!(
                    guild_id = %guild_id,
                    reaction_role_id = %role.id,
                    user_id = %user_id,
                    error = %error,
                    "failed to queue reaction role assignment"
                );
            }
        }
    }

    Ok(queued)
}

async fn translation_reply_context(
    pool: &PgPool,
    guild_id: &str,
    message: &Message,
    target_channel_id: &str,
) -> Result<Option<TranslationReplyContext>> {
    let Some((source_channel_id, source_message_id)) = source_reply_reference(message) else {
        return Ok(None);
    };

    let link = tjarvis_db::get_translation_reply_link(
        pool,
        guild_id,
        &source_channel_id,
        &source_message_id,
        target_channel_id,
    )
    .await?;
    let target_message_id = link
        .as_ref()
        .and_then(|link| {
            translation_reply_target_message_id(
                link,
                &source_channel_id,
                &source_message_id,
                target_channel_id,
            )
        })
        .map(str::to_owned);
    let target_message_url = target_message_id
        .as_ref()
        .map(|message_id| discord_message_url(guild_id, target_channel_id, message_id));

    Ok(Some(TranslationReplyContext {
        source_channel_id,
        source_message_id,
        target_channel_id: target_message_id
            .as_ref()
            .map(|_| target_channel_id.to_owned()),
        target_message_id,
        target_message_url,
    }))
}

fn source_reply_reference(message: &Message) -> Option<(String, String)> {
    if let Some(reference) = &message.message_reference {
        if let Some(message_id) = reference.message_id {
            return Some((
                reference.channel_id.get().to_string(),
                message_id.get().to_string(),
            ));
        }
    }

    message.referenced_message.as_ref().map(|referenced| {
        (
            referenced.channel_id.get().to_string(),
            referenced.id.get().to_string(),
        )
    })
}

fn translation_reply_target_message_id<'a>(
    link: &'a tjarvis_db::MessageLinkRecord,
    referenced_channel_id: &str,
    referenced_message_id: &str,
    target_channel_id: &str,
) -> Option<&'a str> {
    if link.original_channel_id == referenced_channel_id
        && link.original_message_id == referenced_message_id
        && link.linked_channel_id == target_channel_id
    {
        Some(link.linked_message_id.as_str())
    } else if link.linked_channel_id == referenced_channel_id
        && link.linked_message_id == referenced_message_id
        && link.original_channel_id == target_channel_id
    {
        Some(link.original_message_id.as_str())
    } else {
        None
    }
}

fn translation_content_with_reply_prefix(content: String, reply_url: Option<&str>) -> String {
    match reply_url {
        Some(reply_url) if !reply_url.trim().is_empty() => {
            format!("Replying to {reply_url}\n{content}")
        }
        _ => content,
    }
}

fn discord_message_url(guild_id: &str, channel_id: &str, message_id: &str) -> String {
    format!("https://discord.com/channels/{guild_id}/{channel_id}/{message_id}")
}

fn json_string_field(value: &serde_json::Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        value
            .get(*name)
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

async fn execute_slash_command(
    config: &AppConfig,
    pool: &PgPool,
    command: &CommandInteraction,
) -> Result<CommandReply> {
    let path = command_path(&command.data.name, &command.data.options);
    let path_segments = path.iter().map(String::as_str).collect::<Vec<_>>();
    let guild_id = guild_id_string(command)?;
    let actor_user_id = command.user.id.to_string();

    match path_segments.as_slice() {
        ["tjarvis", "status"] => tjarvis_status(config, pool, &guild_id).await,
        ["tjarvis", "doctor"] => tjarvis_doctor(config, pool, &guild_id).await,
        ["tjarvis", "testmode"] => {
            require_admin(config, command)?;
            set_runtime_write_mode(config, pool, &guild_id, &actor_user_id, WriteMode::DryRun).await
        }
        ["tjarvis", "live"] => {
            require_admin(config, command)?;
            request_live_mode(config, pool, &guild_id, &actor_user_id).await
        }
        ["tjarvis", "modules"] => tjarvis_modules(pool, &guild_id).await,
        ["tjarvis", "backup"] => {
            if config.discord.owner_user_id.as_deref() != Some(actor_user_id.as_str()) {
                bail!("admin gate blocked: only the configured owner can inspect instance backups");
            }
            tjarvis_backups(config)
        }
        ["translation", "test"] => {
            translation_test(config, leaf_options(&command.data.options)).await
        }
        ["translation", "route", "list"] => translation_route_list(pool, &guild_id).await,
        ["translation", "route", "enable"] => {
            require_admin(config, command)?;
            translation_route_toggle(
                pool,
                &guild_id,
                leaf_options(&command.data.options),
                true,
                Some(&actor_user_id),
            )
            .await
        }
        ["translation", "route", "disable"] => {
            require_admin(config, command)?;
            translation_route_toggle(
                pool,
                &guild_id,
                leaf_options(&command.data.options),
                false,
                Some(&actor_user_id),
            )
            .await
        }
        ["translation", "group", "list"] => translation_group_list(pool, &guild_id).await,
        ["translation", "group", "enable"] => {
            require_admin(config, command)?;
            translation_group_toggle(
                pool,
                &guild_id,
                leaf_options(&command.data.options),
                true,
                Some(&actor_user_id),
            )
            .await
        }
        ["translation", "group", "disable"] => {
            require_admin(config, command)?;
            translation_group_toggle(
                pool,
                &guild_id,
                leaf_options(&command.data.options),
                false,
                Some(&actor_user_id),
            )
            .await
        }
        ["events", "status"] => events_status(pool, &guild_id).await,
        ["automod", "status"] => automod_status(pool, &guild_id).await,
        ["mod", "case"] => {
            require_admin(config, command)?;
            moderation_case(pool, &guild_id, leaf_options(&command.data.options)).await
        }
        _ => Ok(CommandReply::ephemeral(format!(
            "Unsupported TJARVIS command path: {}",
            path.join(" ")
        ))),
    }
}

async fn tjarvis_status(config: &AppConfig, pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let database = match tjarvis_db::check(pool).await {
        Ok(check) => format!("ready ({} {})", check.database, check.server_version),
        Err(error) => format!("blocked ({error})"),
    };
    let requested = requested_write_mode(pool, guild_id).await?;
    let effective = effective_write_mode(config, requested.as_deref());
    let modules = tjarvis_db::list_modules(pool, guild_id)
        .await
        .unwrap_or_default();
    let enabled = modules.iter().filter(|module| module.enabled).count();
    let discord_plan = plan(config);

    Ok(CommandReply::ephemeral(format!(
        "TJARVIS V3 status\nDatabase: {database}\nEnv write mode: {}\nGuild requested write mode: {}\nEffective write mode: {}\nDiscord config: {}\nRequired intents: {}\nModules enabled: {enabled}/{}",
        write_mode_label(config.write_mode),
        requested
            .as_deref()
            .and_then(|value| value.parse::<WriteMode>().ok())
            .map(write_mode_label)
            .unwrap_or("Unset or invalid"),
        write_mode_label(effective),
        if discord_plan.configured { "configured" } else { "missing config" },
        discord_plan.required_intents.join(", "),
        modules.len(),
    )))
}

async fn tjarvis_doctor(config: &AppConfig, pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let report = tjarvis_doctor::run_for_guild(config, pool, guild_id).await;
    let ok = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Ok)
        .count();
    let warning = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Warning)
        .count();
    let blocked = report
        .checks
        .iter()
        .filter(|check| check.status == tjarvis_core::Readiness::Blocked)
        .count();
    let details = report
        .checks
        .iter()
        .take(8)
        .map(|check| format!("- {:?}: {} - {}", check.status, check.key, check.message))
        .collect::<Vec<_>>()
        .join("\n");

    Ok(CommandReply::ephemeral(format!(
        "TJARVIS Doctor: {:?}\nOK: {ok}  Warning: {warning}  Blocked: {blocked}\n{details}",
        report.overall
    )))
}

async fn set_runtime_write_mode(
    config: &AppConfig,
    pool: &PgPool,
    guild_id: &str,
    actor_user_id: &str,
    mode: WriteMode,
) -> Result<CommandReply> {
    tjarvis_db::set_guild_setting(
        pool,
        guild_id,
        RUNTIME_WRITE_MODE_SETTING,
        json!({ "write_mode": mode.as_str(), "source": "slash_command" }),
        Some(actor_user_id),
    )
    .await?;

    Ok(CommandReply::ephemeral(format!(
        "Guild requested write mode is now `{}`. Effective write mode is `{}`.",
        write_mode_label(mode),
        write_mode_label(effective_write_mode(config, Some(mode.as_str())))
    )))
}

async fn request_live_mode(
    config: &AppConfig,
    pool: &PgPool,
    guild_id: &str,
    actor_user_id: &str,
) -> Result<CommandReply> {
    if !config.write_mode.allows_live_writes() {
        return Ok(CommandReply::ephemeral(
            "Live mode blocked: the service is in Test mode. The server setting is unchanged.",
        ));
    }
    let report = tjarvis_doctor::run_for_guild(config, pool, guild_id).await;
    if report.overall == tjarvis_core::Readiness::Blocked {
        return Ok(CommandReply::ephemeral(
            "Live mode blocked: Doctor has blocked checks. Run `/tjarvis doctor` and fix them first.",
        ));
    }

    set_runtime_write_mode(config, pool, guild_id, actor_user_id, WriteMode::Live).await
}

async fn tjarvis_modules(pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let persisted = tjarvis_db::list_modules(pool, guild_id).await?;
    if persisted.is_empty() {
        return Ok(CommandReply::ephemeral(
            "No module rows are toggled for this guild yet. Use the admin UI or module enable commands to create state.",
        ));
    }

    let rows = persisted
        .iter()
        .take(15)
        .map(|module| {
            format!(
                "- {}: {} ({})",
                module.module_key,
                if module.enabled {
                    "enabled"
                } else {
                    "disabled"
                },
                module.write_mode
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(CommandReply::ephemeral(format!("Module state:\n{rows}")))
}

fn tjarvis_backups(config: &AppConfig) -> Result<CommandReply> {
    let mut backups = if config.backup_dir.exists() {
        fs::read_dir(&config.backup_dir)
            .with_context(|| format!("failed to read {}", config.backup_dir.display()))?
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| {
                let metadata = entry.metadata().ok()?;
                if metadata.is_file() && entry.path().extension().is_some_and(|ext| ext == "dump") {
                    Some((
                        entry.file_name().to_string_lossy().into_owned(),
                        metadata.len(),
                        metadata.modified().ok(),
                    ))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    backups.sort_by_key(|(_, _, modified)| std::cmp::Reverse(*modified));
    let latest = backups
        .iter()
        .take(3)
        .map(|(name, size, _)| format!("- {name} ({} bytes)", size))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(CommandReply::ephemeral(format!(
        "Backups: {} file(s)\n{}",
        backups.len(),
        if latest.is_empty() {
            "No backups found.".to_owned()
        } else {
            latest
        }
    )))
}

async fn translation_test(
    config: &AppConfig,
    options: &[CommandDataOption],
) -> Result<CommandReply> {
    let from = string_value(options, "from").context("missing from")?;
    let to = string_value(options, "to").context("missing to")?;
    let text = string_value(options, "text").context("missing text")?;
    let client = tjarvis_translation::LibreTranslateClient::new(
        config.libretranslate_url.clone(),
        config
            .libretranslate_api_key
            .as_ref()
            .map(|secret| secret.expose_secret().to_owned()),
    )?;
    let translated = client.translate(from, to, text).await?;
    Ok(CommandReply::ephemeral(format!(
        "Translation {from}->{to}: {}",
        translated.translated_text
    )))
}

async fn translation_route_list(pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let routes = tjarvis_db::list_translation_routes(pool, guild_id).await?;
    let rows = routes
        .iter()
        .take(10)
        .map(|route| {
            format!(
                "- {}: {} -> {} ({}->{}, {})",
                route.id,
                route.source_channel_id,
                route.target_channel_id,
                route.source_language,
                route.target_language,
                if route.enabled { "enabled" } else { "disabled" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(CommandReply::ephemeral(format!(
        "Translation routes: {}\n{}",
        routes.len(),
        if rows.is_empty() {
            "No routes found.".to_owned()
        } else {
            rows
        }
    )))
}

async fn translation_route_toggle(
    pool: &PgPool,
    guild_id: &str,
    options: &[CommandDataOption],
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<CommandReply> {
    let id = parse_uuid_option(options, "id")?;
    let Some(route) = tjarvis_db::set_translation_route_enabled_scoped(
        pool,
        Some(guild_id),
        id,
        enabled,
        actor_user_id,
    )
    .await?
    else {
        bail!("translation route not found: {id}");
    };
    Ok(CommandReply::ephemeral(format!(
        "Translation route {} is now {}.",
        route.id,
        if route.enabled { "enabled" } else { "disabled" }
    )))
}

async fn translation_group_list(pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let groups = tjarvis_db::list_translation_groups(pool, guild_id).await?;
    let rows = groups
        .iter()
        .take(10)
        .map(|group| {
            format!(
                "- {}: {} ({})",
                group.id,
                group.name,
                if group.enabled { "enabled" } else { "disabled" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(CommandReply::ephemeral(format!(
        "Translation groups: {}\n{}",
        groups.len(),
        if rows.is_empty() {
            "No groups found.".to_owned()
        } else {
            rows
        }
    )))
}

async fn translation_group_toggle(
    pool: &PgPool,
    guild_id: &str,
    options: &[CommandDataOption],
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<CommandReply> {
    let id = parse_uuid_option(options, "id")?;
    let Some(group) = tjarvis_db::set_translation_group_enabled_scoped(
        pool,
        Some(guild_id),
        id,
        enabled,
        actor_user_id,
    )
    .await?
    else {
        bail!("translation group not found: {id}");
    };
    Ok(CommandReply::ephemeral(format!(
        "Translation group {} is now {}.",
        group.id,
        if group.enabled { "enabled" } else { "disabled" }
    )))
}

async fn events_status(pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let sources = tjarvis_db::list_event_sources(pool, guild_id).await?;
    let events = tjarvis_db::list_event_summaries(pool, guild_id).await?;
    Ok(CommandReply::ephemeral(format!(
        "Events status: {} source(s), {} event instance(s).",
        sources.len(),
        events.len()
    )))
}

async fn automod_status(pool: &PgPool, guild_id: &str) -> Result<CommandReply> {
    let rules = tjarvis_db::list_automod_rules(pool, guild_id).await?;
    let enabled = rules.iter().filter(|rule| rule.enabled).count();
    Ok(CommandReply::ephemeral(format!(
        "Automod status: {enabled}/{} rule(s) enabled.",
        rules.len()
    )))
}

async fn moderation_case(
    pool: &PgPool,
    guild_id: &str,
    options: &[CommandDataOption],
) -> Result<CommandReply> {
    let id = integer_value(options, "id").context("missing moderation case id")?;
    let Some(case) = tjarvis_db::get_moderation_case_scoped(pool, Some(guild_id), id).await? else {
        bail!("moderation case not found: {id}");
    };
    Ok(CommandReply::ephemeral(format!(
        "Case #{}: {} target={} status={} reason={}",
        case.id,
        case.case_kind,
        case.target_user_id,
        case.status,
        case.reason.unwrap_or_else(|| "none".to_owned())
    )))
}

async fn requested_write_mode(pool: &PgPool, guild_id: &str) -> Result<Option<String>> {
    Ok(
        tjarvis_db::get_guild_setting(pool, guild_id, RUNTIME_WRITE_MODE_SETTING)
            .await?
            .and_then(|setting| {
                setting
                    .value
                    .get("write_mode")
                    .and_then(|value| value.as_str())
                    .map(str::to_owned)
            }),
    )
}

fn effective_write_mode(config: &AppConfig, requested: Option<&str>) -> WriteMode {
    config.write_mode.for_guild(requested)
}

fn write_mode_label(mode: WriteMode) -> &'static str {
    match mode {
        WriteMode::DryRun => "Test mode",
        WriteMode::Live => "Live",
    }
}

fn require_admin(config: &AppConfig, command: &CommandInteraction) -> Result<()> {
    let actor = command.user.id.to_string();
    if config.discord.owner_user_id.as_deref() == Some(actor.as_str()) {
        return Ok(());
    }

    let permissions = command
        .member
        .as_ref()
        .and_then(|member| member.permissions)
        .context("admin gate blocked: interaction did not include member permissions")?;
    if permissions.contains(Permissions::ADMINISTRATOR)
        || permissions.contains(Permissions::MANAGE_GUILD)
    {
        Ok(())
    } else {
        bail!("admin gate blocked: requires owner, Administrator, or Manage Server")
    }
}

fn guild_id_string(command: &CommandInteraction) -> Result<String> {
    command
        .guild_id
        .map(|guild_id| guild_id.to_string())
        .context("command must be used in a guild")
}

fn command_path(command_name: &str, options: &[CommandDataOption]) -> Vec<String> {
    let mut path = vec![command_name.to_owned()];
    append_subcommand_path(options, &mut path);
    path
}

fn append_subcommand_path(options: &[CommandDataOption], path: &mut Vec<String>) {
    if let Some(option) = options.first() {
        match &option.value {
            CommandDataOptionValue::SubCommand(nested)
            | CommandDataOptionValue::SubCommandGroup(nested) => {
                path.push(option.name.clone());
                append_subcommand_path(nested, path);
            }
            _ => {}
        }
    }
}

fn leaf_options(options: &[CommandDataOption]) -> &[CommandDataOption] {
    if let Some(option) = options.first() {
        match &option.value {
            CommandDataOptionValue::SubCommand(nested)
            | CommandDataOptionValue::SubCommandGroup(nested) => leaf_options(nested),
            _ => options,
        }
    } else {
        options
    }
}

fn string_value<'a>(options: &'a [CommandDataOption], name: &str) -> Option<&'a str> {
    options.iter().find_map(|option| {
        if option.name == name {
            if let CommandDataOptionValue::String(value) = &option.value {
                Some(value.as_str())
            } else {
                None
            }
        } else {
            None
        }
    })
}

fn integer_value(options: &[CommandDataOption], name: &str) -> Option<i64> {
    options.iter().find_map(|option| {
        if option.name == name {
            if let CommandDataOptionValue::Integer(value) = option.value {
                Some(value)
            } else {
                None
            }
        } else {
            None
        }
    })
}

fn parse_uuid_option(options: &[CommandDataOption], name: &str) -> Result<Uuid> {
    let value = string_value(options, name).with_context(|| format!("missing {name}"))?;
    Uuid::parse_str(value).with_context(|| format!("{name} must be a UUID"))
}

fn subcommand(name: &'static str, description: &'static str) -> CreateCommandOption {
    CreateCommandOption::new(CommandOptionType::SubCommand, name, description)
}

fn group(name: &'static str, description: &'static str) -> CreateCommandOption {
    CreateCommandOption::new(CommandOptionType::SubCommandGroup, name, description)
}

fn string_option(
    name: &'static str,
    description: &'static str,
    required: bool,
) -> CreateCommandOption {
    CreateCommandOption::new(CommandOptionType::String, name, description).required(required)
}

fn integer_option(
    name: &'static str,
    description: &'static str,
    required: bool,
) -> CreateCommandOption {
    CreateCommandOption::new(CommandOptionType::Integer, name, description).required(required)
}

fn truncate_discord_message(mut content: String) -> String {
    const LIMIT: usize = 1900;
    if content.chars().count() > LIMIT {
        content = content.chars().take(LIMIT - 3).collect::<String>();
        content.push_str("...");
    }
    content
}

#[cfg(test)]
#[path = "../../../tests/support/postgres.rs"]
mod postgres;

#[cfg(test)]
mod tests {
    use super::*;

    fn interaction(
        guild_id: &str,
        permissions: Permissions,
        name: &str,
        options: Value,
    ) -> CommandInteraction {
        serde_json::from_value(json!({
            "id": "1", "application_id": "2", "guild_id": guild_id, "channel_id": "301",
            "token": "", "version": 1, "locale": "en-US", "entitlements": [],
            "attachment_size_limit": 8192,
            "member": {
                "user": {"id": "21", "username": "fixture"},
                "roles": [], "mute": false, "deaf": false, "flags": 0,
                "permissions": permissions.bits().to_string()
            },
            "data": {"id": "3", "name": name, "type": 1, "options": options}
        }))
        .unwrap()
    }

    fn case_options(id: i64) -> Value {
        json!([{"name": "case", "type": 1, "options": [{"name": "id", "type": 4, "value": id}]}])
    }

    fn enable_options(kind: &str, id: Uuid) -> Value {
        json!([{"name": kind, "type": 2, "options": [
            {"name": "enable", "type": 1, "options": [{"name": "id", "type": 3, "value": id}]}
        ]}])
    }

    #[sqlx::test]
    async fn restricted_slash_commands_check_permissions_before_storage() -> Result<()> {
        let config = AppConfig::from_source(|_| None)?;
        let pool =
            PgPool::connect_lazy_with(sqlx::postgres::PgConnectOptions::new_without_pgpass());
        pool.close().await;
        for (name, options) in [
            ("mod", case_options(1)),
            (
                "tjarvis",
                json!([{"name": "backup", "type": 1, "options": []}]),
            ),
            ("translation", enable_options("route", Uuid::nil())),
            ("translation", enable_options("group", Uuid::nil())),
        ] {
            let command = interaction("101", Permissions::empty(), name, options);
            let error = execute_slash_command(&config, &pool, &command)
                .await
                .unwrap_err();
            assert!(error.to_string().contains("admin gate blocked"));
        }
        let command = interaction(
            "101",
            Permissions::MANAGE_GUILD,
            "tjarvis",
            json!([{"name": "backup", "type": 1, "options": []}]),
        );
        let mut owner = config.clone();
        owner.backup_dir = std::env::temp_dir().join(format!("v3-test-{}", Uuid::new_v4()));
        assert!(execute_slash_command(&owner, &pool, &command)
            .await
            .is_err());
        owner.discord.owner_user_id = Some("21".to_owned());
        let reply = execute_slash_command(&owner, &pool, &command).await?;
        assert!(reply.ephemeral && reply.content.contains("No backups found"));
        Ok(())
    }

    #[test]
    fn gateway_mode_requires_both_live_requests() {
        let mut config = AppConfig::from_source(|_| None).unwrap();
        assert_eq!(
            effective_write_mode(&config, Some("live")),
            WriteMode::DryRun
        );
        config.write_mode = WriteMode::Live;
        for requested in [None, Some("invalid"), Some("dry_run")] {
            assert_eq!(effective_write_mode(&config, requested), WriteMode::DryRun);
        }
        assert_eq!(effective_write_mode(&config, Some("live")), WriteMode::Live);
    }

    #[sqlx::test]
    #[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
    async fn slash_commands_do_not_cross_guilds() -> Result<()> {
        let pool = postgres::fixture_pool().await?;
        let config = AppConfig::from_source(|_| None)?;
        let case = tjarvis_db::create_moderation_case(
            &pool,
            "101",
            "91",
            None,
            "warn",
            Some("fixture reason"),
            json!({}),
        )
        .await?;
        let route =
            tjarvis_db::create_translation_route(&pool, "101", "301", "302", "en", "fr", None)
                .await?;
        let group =
            tjarvis_db::create_translation_group(&pool, "101", "fixture", &[], None).await?;
        for (name, options) in [
            ("mod", case_options(case.id)),
            ("translation", enable_options("route", route.id)),
            ("translation", enable_options("group", group.id)),
        ] {
            let foreign = interaction("102", Permissions::ADMINISTRATOR, name, options.clone());
            let error = execute_slash_command(&config, &pool, &foreign)
                .await
                .unwrap_err();
            assert!(error.to_string().contains("not found"));
            let local = interaction("101", Permissions::MANAGE_GUILD, name, options);
            let reply = execute_slash_command(&config, &pool, &local).await?;
            assert!(reply.ephemeral);
            assert!(reply.content.contains(if name == "mod" {
                "fixture reason"
            } else {
                "enabled"
            }));
        }
        let changes: i64 = sqlx::query_scalar(
            "select count(*) from audit_log where action in ('translation.group.enable', 'translation.route.enable')",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(changes, 2);
        let blocked = request_live_mode(&config, &pool, "101", "21").await?;
        assert!(blocked.content.contains("service is in Test mode"));
        assert!(requested_write_mode(&pool, "101").await?.is_none());
        // Simulate a previous live setting surviving a service restart into Test mode.
        let request = set_runtime_write_mode(&config, &pool, "101", "21", WriteMode::Live).await?;
        assert!(request
            .content
            .contains("Effective write mode is `Test mode`"));
        let status = tjarvis_status(&config, &pool, "101").await?;
        assert!(status
            .content
            .contains("Guild requested write mode: Live\nEffective write mode: Test mode"));
        postgres::close_fixture(pool).await
    }

    // Only accept synthetic requests on an ephemeral loopback port. An empty
    // connection stops the mock once all gateway operations have completed.
    fn serve_mock_http(
        listener: std::net::TcpListener,
        mut respond: impl FnMut(&str, &[u8]) -> Option<Value>,
    ) -> Result<usize> {
        use std::io::{BufRead, BufReader, Read, Write};
        let mut calls = 0;
        for stream in listener.incoming() {
            let mut stream = stream?;
            stream.set_read_timeout(Some(Duration::from_secs(2)))?;
            let mut reader = BufReader::new(&stream);
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                break;
            }
            let request = line
                .trim_end()
                .strip_suffix(" HTTP/1.1")
                .unwrap()
                .to_owned();
            let mut length = 0;
            loop {
                line.clear();
                if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse()?;
                }
            }
            assert!(length <= 4096);
            let mut body = vec![0; length];
            reader.read_exact(&mut body)?;
            let (status, output) = match respond(&request, &body) {
                Some(value) => ("200 OK", value.to_string()),
                None => ("403 Forbidden", "{}".to_owned()),
            };
            write!(stream, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{output}", output.len())?;
            calls += 1;
        }
        Ok(calls)
    }

    #[sqlx::test]
    async fn role_updates_preserve_the_http_status_without_echoing_the_response() -> Result<()> {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        let server = std::thread::spawn(move || serve_mock_http(listener, |_, _| None));
        let client = DiscordRestClient {
            api_base: format!("http://{address}/api/v10"),
            ..DiscordRestClient::new("fixture".to_owned())?
        };
        let id = "10000000000000001";
        for result in [
            client.add_member_role(id, id, id).await,
            client.remove_member_role(id, id, id).await,
        ] {
            let error = result.unwrap_err();
            let source = error.downcast_ref::<reqwest::Error>().unwrap();
            assert_eq!(source.status(), Some(reqwest::StatusCode::FORBIDDEN));
            assert!(source.url().is_none());
            assert!(!format!("{error:#}").contains("{}"));
        }
        drop(std::net::TcpStream::connect(address)?);
        assert_eq!(server.join().unwrap()?, 2);
        Ok(())
    }

    #[sqlx::test]
    async fn discord_census_requires_bot_roles_and_applies_channel_overwrites() -> Result<()> {
        const GUILD: &str = "10000000000000001";
        const BOT: &str = "10000000000000002";
        const ROLE: &str = "10000000000000003";
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        let server = std::thread::spawn(move || {
            let mut member_requests = 0;
            serve_mock_http(listener, |request, _| {
                let path = request.strip_prefix("GET /api/v10/").unwrap();
                match path.split('/').collect::<Vec<_>>().as_slice() {
                    ["users", "@me"] => Some(json!({"id": BOT})),
                    ["guilds", GUILD] => Some(json!({"roles": [
                        {"id": GUILD, "permissions": "3072"},
                        {"id": ROLE, "permissions": "73728", "position": 2}
                    ]})),
                    ["guilds", GUILD, "members", BOT] => {
                        member_requests += 1;
                        (member_requests <= 2).then(|| json!({"roles": [ROLE]}))
                    }
                    ["guilds", GUILD, "channels"] => Some(json!([{
                        "id": "10000000000000004", "type": 0, "permission_overwrites": [
                            {"id": GUILD, "type": 0, "allow": "0", "deny": "2048"},
                            {"id": ROLE, "type": 0, "allow": "2048", "deny": "0"},
                            {"id": BOT, "type": 1, "allow": "0", "deny": "8192"}
                        ]
                    }])),
                    _ => panic!("unexpected mock request"),
                }
            })
        });
        let client = DiscordRestClient {
            api_base: format!("http://{address}/api/v10"),
            ..DiscordRestClient::new("fixture".to_owned())?
        };
        assert_eq!(client.guild_roles(GUILD).await?[1].role_id, ROLE);
        assert_eq!(client.guild_member_roles(GUILD, BOT).await?, [ROLE]);
        let channels = client.guild_channels(GUILD).await?;
        assert_eq!(channels.len(), 1);
        let channel = &channels[0];
        assert!(channel.bot_can_view && channel.bot_can_send_messages);
        assert!(channel.bot_can_read_message_history && !channel.bot_can_manage_messages);
        let error = client.guild_channels(GUILD).await.unwrap_err();
        assert!(error.to_string().contains("bot member"));
        drop(std::net::TcpStream::connect(address)?);
        assert_eq!(server.join().unwrap()?, 9);
        Ok(())
    }

    #[sqlx::test]
    #[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
    async fn gateway_fanout_rolls_back_on_enqueue_failure_and_deduplicates_replays() -> Result<()> {
        let pool = postgres::fixture_pool().await?;
        let mut config = AppConfig::from_source(|_| None)?;
        let route =
            tjarvis_db::create_translation_route(&pool, "101", "301", "302", "en", "fr", None)
                .await?;
        tjarvis_db::set_translation_route_enabled(&pool, route.id, true, None).await?;
        set_runtime_write_mode(&config, &pool, "101", "21", WriteMode::Live).await?;
        sqlx::query("insert into webhooks (guild_id, channel_id, name, status) values ('101', '302', 'fixture', 'active')")
            .execute(&pool).await?;

        let mut message = Message::default();
        message.guild_id = Some(GuildId::new(101));
        message.channel_id = 301.into();
        message.id = 401.into();
        message.author.name = "fixture".to_owned();
        message.content = "hello".to_owned();

        let rule = tjarvis_db::create_automod_rule(
            &pool,
            "101",
            "fixture",
            "regex",
            "live",
            json!({"pattern":"hello", "action_kind":"delete"}),
            None,
        )
        .await?;
        tjarvis_db::set_automod_rule_enabled(&pool, rule.id, true, None).await?;
        tjarvis_db::set_module_enabled(&pool, "101", "automod", false, None).await?;
        config.write_mode = WriteMode::Live;
        let outcome = process_automod_message(&config, &pool, &message).await?;
        assert_eq!((outcome.detection_count, outcome.live_action_count), (0, 0));
        config.write_mode = WriteMode::DryRun;

        let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        config.libretranslate_url = format!("http://{address}");
        let provider = std::thread::spawn(move || {
            serve_mock_http(listener, |request, body| {
                assert_eq!(request, "POST /translate");
                assert_eq!(
                    serde_json::from_slice::<Value>(body).unwrap(),
                    json!({"q":"hello", "source":"en", "target":"fr", "format":"text"})
                );
                Some(json!({"translatedText":"bonjour"}))
            })
        });

        sqlx::query("alter table jobs add constraint fixture_fail_enqueue check (job_kind <> 'webhook.delivery')")
            .execute(&pool).await?;
        let failure = process_translation_message(&config, &pool, &message)
            .await
            .unwrap_err();
        assert!(format!("{failure:#}").contains("fixture_fail_enqueue"));
        assert!(tjarvis_db::list_translation_deliveries(&pool, None, 5)
            .await?
            .is_empty());
        assert!(tjarvis_db::list_webhook_deliveries(&pool, None, 5)
            .await?
            .is_empty());
        sqlx::query("alter table jobs drop constraint fixture_fail_enqueue")
            .execute(&pool)
            .await?;

        let (first, replay) = serenity::futures::future::try_join(
            process_translation_message(&config, &pool, &message),
            process_translation_message(&config, &pool, &message),
        )
        .await?;
        assert_eq!(first + replay, 1);
        let deliveries = tjarvis_db::list_translation_deliveries(&pool, None, 5).await?;
        let receipts = tjarvis_db::list_webhook_deliveries(&pool, None, 5).await?;
        let jobs = tjarvis_db::list_jobs(&pool, 5).await?;
        assert_eq!((deliveries.len(), receipts.len(), jobs.len()), (1, 1, 1));
        assert!(deliveries[0].dry_run && receipts[0].dry_run);
        assert!(receipts[0].webhook_id.is_some());
        assert_eq!(
            receipts[0].request_metadata["payload"]["content"],
            "bonjour"
        );
        assert_eq!(
            receipts[0].request_metadata["payload"]["allowed_mentions"]["parse"],
            json!([])
        );
        assert_eq!(jobs[0].payload["delivery_id"], receipts[0].id.to_string());
        assert!(
            tjarvis_db::enqueue_translation_delivery_job(&pool, deliveries[0].id, None)
                .await
                .is_err()
        );
        sqlx::query("insert into message_links (guild_id, original_channel_id, original_message_id,
            linked_channel_id, linked_message_id, relation) values ('101', '301', '401', '302', '402', 'translation')")
            .execute(&pool).await?;
        let reaction: Reaction = serde_json::from_value(json!({
            "guild_id": "101", "channel_id": "301", "message_id": "401",
            "user_id": "21", "emoji": {"name": "👍", "id": null}, "burst": false, "type": 0
        }))?;
        let bot = UserId::new(31);
        assert_eq!(
            process_translation_reaction(&config, &pool, bot, &reaction, "add").await?,
            1
        );
        let mirrors = tjarvis_db::list_translation_reaction_mirrors(&pool, None, 5).await?;
        assert_eq!(mirrors.len(), 1);
        assert!(mirrors[0].dry_run);
        message.id = 403.into();
        tjarvis_db::set_module_enabled(&pool, "101", "webhooks", false, None).await?;
        assert_eq!(
            process_translation_message(&config, &pool, &message).await?,
            0
        );
        tjarvis_db::set_module_enabled(&pool, "101", "webhooks", true, None).await?;
        tjarvis_db::set_module_enabled(&pool, "101", "translation", false, None).await?;
        assert_eq!(
            process_translation_message(&config, &pool, &message).await?,
            0
        );
        assert_eq!(
            process_translation_reaction(&config, &pool, bot, &reaction, "remove").await?,
            0
        );
        tjarvis_db::set_module_enabled(&pool, "101", "translation", true, None).await?;
        sqlx::query("update guilds set is_allowed = false where guild_id = '101'")
            .execute(&pool)
            .await?;
        assert_eq!(
            process_translation_message(&config, &pool, &message).await?,
            0
        );
        assert_eq!(
            process_translation_reaction(&config, &pool, bot, &reaction, "remove").await?,
            0
        );
        drop(std::net::TcpStream::connect(address)?);
        assert_eq!(provider.join().unwrap()?, 3);
        postgres::close_fixture(pool).await
    }

    fn feature_gates(message_content: bool, guild_members: bool, voice: bool) -> FeatureGates {
        FeatureGates {
            message_content,
            guild_members,
            voice,
        }
    }

    #[test]
    fn gateway_intents_follow_feature_gates() {
        let without_privileged = required_gateway_intents(&feature_gates(false, false, false));
        assert!(!without_privileged.contains(GatewayIntents::MESSAGE_CONTENT));
        assert!(!without_privileged.contains(GatewayIntents::GUILD_MEMBERS));
        assert!(!without_privileged.contains(GatewayIntents::GUILD_VOICE_STATES));

        let without_voice = required_gateway_intents(&feature_gates(true, true, false));
        assert!(without_voice.contains(GatewayIntents::MESSAGE_CONTENT));
        assert!(without_voice.contains(GatewayIntents::GUILD_MEMBERS));
        assert!(!without_voice.contains(GatewayIntents::GUILD_VOICE_STATES));

        let with_voice = required_gateway_intents(&feature_gates(true, true, true));
        assert!(with_voice.contains(GatewayIntents::GUILD_VOICE_STATES));
    }

    #[test]
    fn command_builders_cover_initial_top_level_commands() {
        assert_eq!(initial_command_builders().len(), 5);
        assert_eq!(initial_command_names().len(), 16);
    }

    #[test]
    fn extracts_nested_command_paths_and_leaf_options() {
        let options: Vec<CommandDataOption> = serde_json::from_value(json!([
            {
                "name": "route",
                "type": 2,
                "options": [
                    {
                        "name": "enable",
                        "type": 1,
                        "options": [
                            {
                                "name": "id",
                                "type": 3,
                                "value": "abc"
                            }
                        ]
                    }
                ]
            }
        ]))
        .unwrap();

        assert_eq!(
            command_path("translation", &options),
            ["translation", "route", "enable"]
        );
        assert_eq!(string_value(leaf_options(&options), "id"), Some("abc"));
    }

    #[test]
    fn translation_delivery_only_goes_live_when_mode_and_webhook_allow_it() {
        let webhook_id = Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();

        assert!(translation_delivery_dry_run(false, Some(webhook_id)));
        assert!(translation_delivery_dry_run(true, None));
        assert!(!translation_delivery_dry_run(true, Some(webhook_id)));
    }

    #[test]
    fn onboarding_delivery_only_goes_live_when_mode_and_webhook_allow_it() {
        let webhook_id = Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();

        assert!(onboarding_delivery_dry_run(false, Some(webhook_id)));
        assert!(onboarding_delivery_dry_run(true, None));
        assert!(!onboarding_delivery_dry_run(true, Some(webhook_id)));
    }

    #[test]
    fn json_string_field_reads_alias_identity() {
        let value = json!({
            "content": "Welcome {mention}",
            "alias": "Arrivals",
            "avatar_url": "https://example.com/avatar.png",
        });

        assert_eq!(
            json_string_field(&value, &["alias", "username"]),
            Some("Arrivals".to_owned())
        );
        assert_eq!(
            json_string_field(&value, &["avatar_url"]),
            Some("https://example.com/avatar.png".to_owned())
        );
        assert_eq!(json_string_field(&value, &["missing"]), None);
    }

    #[test]
    fn translation_webhook_username_uses_display_name_safely() {
        assert_eq!(translation_webhook_username(" Terry "), "Terry");
        assert_eq!(translation_webhook_username("   "), "Discord User");
        assert_eq!(
            translation_webhook_username(&"a".repeat(90))
                .chars()
                .count(),
            80
        );
    }

    #[test]
    fn discord_message_url_uses_guild_channel_and_message_ids() {
        assert_eq!(
            discord_message_url("111", "222", "333"),
            "https://discord.com/channels/111/222/333"
        );
    }

    #[test]
    fn translation_reply_target_supports_forward_and_reverse_links() {
        let link = tjarvis_db::MessageLinkRecord {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            guild_id: Some("guild".to_owned()),
            module_key: "translation".to_owned(),
            original_channel_id: "en".to_owned(),
            original_message_id: "source".to_owned(),
            linked_channel_id: "fr".to_owned(),
            linked_message_id: "translated".to_owned(),
            relation: "translation".to_owned(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        assert_eq!(
            translation_reply_target_message_id(&link, "en", "source", "fr"),
            Some("translated")
        );
        assert_eq!(
            translation_reply_target_message_id(&link, "fr", "translated", "en"),
            Some("source")
        );
        assert_eq!(
            translation_reply_target_message_id(&link, "en", "source", "de"),
            None
        );
    }

    #[test]
    fn translation_reply_prefix_is_safe_plain_text() {
        assert_eq!(
            translation_content_with_reply_prefix("bonjour".to_owned(), Some("https://example")),
            "Replying to https://example\nbonjour"
        );
        assert_eq!(
            translation_content_with_reply_prefix("bonjour".to_owned(), None),
            "bonjour"
        );
    }
}
