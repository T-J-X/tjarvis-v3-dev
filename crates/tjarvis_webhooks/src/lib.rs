use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    ChaCha20Poly1305, Key, Nonce,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

pub const MODULE_KEY: &str = "webhooks";
const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const TOKEN_PREFIX: &str = "v1";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AllowedMentions {
    pub parse: Vec<String>,
    pub users: Vec<String>,
    pub roles: Vec<String>,
    pub replied_user: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookPayload {
    pub content: String,
    pub allowed_mentions: AllowedMentions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreatedWebhook {
    pub id: String,
    pub token: String,
    pub name: Option<String>,
    pub channel_id: Option<String>,
    pub guild_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckedWebhook {
    pub id: String,
    pub name: Option<String>,
    pub channel_id: Option<String>,
    pub guild_id: Option<String>,
    pub latency_ms: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SentWebhookMessage {
    pub message_id: String,
}

#[derive(Debug, Deserialize)]
struct DiscordWebhookResponse {
    id: String,
    token: Option<String>,
    name: Option<String>,
    channel_id: Option<String>,
    guild_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordMessageResponse {
    #[serde(deserialize_with = "message_snowflake")]
    id: String,
}

fn message_snowflake<'de, D: serde::Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let id = String::deserialize(input)?;
    validate_snowflake("message_id", &id).map_err(serde::de::Error::custom)?;
    Ok(id)
}

impl WebhookPayload {
    pub fn dry_run_test(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            allowed_mentions: AllowedMentions::default(),
            username: None,
            avatar_url: None,
        }
    }

    pub fn with_identity(
        mut self,
        username: Option<impl Into<String>>,
        avatar_url: Option<impl Into<String>>,
    ) -> Self {
        self.username = username
            .map(Into::into)
            .map(|name| truncate_webhook_username(&name))
            .filter(|name| !name.trim().is_empty());
        self.avatar_url = avatar_url.map(Into::into).filter(|url| is_http_url(url));
        self
    }

    pub fn contains_broad_ping(&self) -> bool {
        let lowered = self.content.to_ascii_lowercase();
        lowered.contains("@everyone") || lowered.contains("@here")
    }

    pub fn live_message(content: impl Into<String>) -> Result<Self> {
        let payload = Self::dry_run_test(content);
        validate_content(&payload.content)?;
        if payload.contains_broad_ping() {
            bail!("live webhook sends refuse @everyone and @here");
        }
        Ok(payload)
    }
}

#[derive(Debug, Clone)]
pub struct DiscordWebhookClient {
    http: reqwest::Client,
    bot_token: SecretString,
    api_base: String,
}

impl DiscordWebhookClient {
    pub fn new(bot_token: SecretString) -> Result<Self> {
        Self::with_api_base(bot_token, DISCORD_API_BASE)
    }

    pub fn with_api_base(bot_token: SecretString, api_base: impl Into<String>) -> Result<Self> {
        let api_base = api_base.into().trim_end_matches('/').to_owned();
        if api_base.is_empty() {
            bail!("Discord API base URL cannot be empty");
        }

        Ok(Self {
            http: reqwest::Client::builder()
                .user_agent("tjarvis-v3/0.1")
                .timeout(Duration::from_secs(20))
                .redirect(reqwest::redirect::Policy::none())
                .retry(reqwest::retry::never())
                .build()
                .context("failed to build Discord webhook HTTP client")?,
            bot_token,
            api_base,
        })
    }

    pub async fn create_webhook(&self, channel_id: &str, name: &str) -> Result<CreatedWebhook> {
        validate_snowflake("channel_id", channel_id)?;
        validate_name(name)?;

        let url = format!("{}/channels/{channel_id}/webhooks", self.api_base);
        let response = self
            .http
            .post(url)
            .bearer_auth_bot(&self.bot_token)
            .json(&serde_json::json!({ "name": name }))
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("failed to create Discord webhook")?;
        let webhook = decode_discord_response::<DiscordWebhookResponse>(response).await?;
        let token = webhook
            .token
            .context("Discord create webhook response did not include a token")?;

        Ok(CreatedWebhook {
            id: webhook.id,
            token,
            name: webhook.name,
            channel_id: webhook.channel_id,
            guild_id: webhook.guild_id,
        })
    }

    pub async fn check_webhook(
        &self,
        webhook_id: &str,
        webhook_token: &SecretString,
    ) -> Result<CheckedWebhook> {
        validate_snowflake("webhook_id", webhook_id)?;
        validate_token(webhook_token.expose_secret())?;

        let started_at = Instant::now();
        let url = format!(
            "{}/webhooks/{}/{}",
            self.api_base,
            webhook_id,
            webhook_token.expose_secret()
        );
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("failed to check Discord webhook")?;
        let webhook = decode_discord_response::<DiscordWebhookResponse>(response).await?;

        Ok(CheckedWebhook {
            id: webhook.id,
            name: webhook.name,
            channel_id: webhook.channel_id,
            guild_id: webhook.guild_id,
            latency_ms: elapsed_ms(started_at),
        })
    }

    pub async fn send_webhook(
        &self,
        webhook_id: &str,
        webhook_token: &SecretString,
        payload: &WebhookPayload,
    ) -> Result<SentWebhookMessage> {
        validate_snowflake("webhook_id", webhook_id)?;
        validate_token(webhook_token.expose_secret())?;
        validate_content(&payload.content)?;
        if payload.contains_broad_ping() {
            bail!("live webhook sends refuse @everyone and @here");
        }

        let url = format!(
            "{}/webhooks/{}/{}?wait=true",
            self.api_base,
            webhook_id,
            webhook_token.expose_secret()
        );
        let response = self
            .http
            .post(url)
            .json(payload)
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("failed to send Discord webhook")?;
        let message = decode_discord_response::<DiscordMessageResponse>(response).await?;

        Ok(SentWebhookMessage {
            message_id: message.id,
        })
    }

    pub async fn edit_webhook_message(
        &self,
        webhook_id: &str,
        webhook_token: &SecretString,
        message_id: &str,
        payload: &WebhookPayload,
    ) -> Result<SentWebhookMessage> {
        validate_snowflake("webhook_id", webhook_id)?;
        validate_snowflake("message_id", message_id)?;
        validate_token(webhook_token.expose_secret())?;
        validate_content(&payload.content)?;
        if payload.contains_broad_ping() {
            bail!("live webhook edits refuse @everyone and @here");
        }

        let url = format!(
            "{}/webhooks/{}/{}/messages/{}",
            self.api_base,
            webhook_id,
            webhook_token.expose_secret(),
            message_id
        );
        let response = self
            .http
            .patch(url)
            .json(payload)
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("failed to edit Discord webhook message")?;
        let message = decode_discord_response::<DiscordMessageResponse>(response).await?;

        Ok(SentWebhookMessage {
            message_id: message.id,
        })
    }
}

trait DiscordAuth {
    fn bearer_auth_bot(self, token: &SecretString) -> Self;
}

impl DiscordAuth for reqwest::RequestBuilder {
    fn bearer_auth_bot(self, token: &SecretString) -> Self {
        self.header(
            reqwest::header::AUTHORIZATION,
            format!("Bot {}", token.expose_secret()),
        )
    }
}

pub struct WebhookTokenCipher {
    key: [u8; 32],
}

impl WebhookTokenCipher {
    pub fn new(secret: &SecretString) -> Result<Self> {
        let material = secret.expose_secret().trim();
        if material.len() < 32 {
            bail!("TJARVIS_WEBHOOK_TOKEN_KEY must be at least 32 characters");
        }

        let digest = Sha256::digest(material.as_bytes());
        let mut key = [0_u8; 32];
        key.copy_from_slice(&digest);
        Ok(Self { key })
    }

    #[allow(deprecated)]
    pub fn seal(&self, token: &SecretString) -> Result<String> {
        validate_token(token.expose_secret())?;
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.key));
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, token.expose_secret().as_bytes())
            .map_err(|_| anyhow::anyhow!("failed to encrypt webhook token"))?;

        Ok(format!(
            "{TOKEN_PREFIX}:{}:{}",
            URL_SAFE_NO_PAD.encode(nonce),
            URL_SAFE_NO_PAD.encode(ciphertext)
        ))
    }

    #[allow(deprecated)]
    pub fn open(&self, sealed: &str) -> Result<SecretString> {
        let mut parts = sealed.split(':');
        let version = parts.next().unwrap_or_default();
        let nonce = parts.next().unwrap_or_default();
        let ciphertext = parts.next().unwrap_or_default();
        if version != TOKEN_PREFIX || parts.next().is_some() {
            bail!("unsupported webhook token ciphertext format");
        }

        let nonce = URL_SAFE_NO_PAD
            .decode(nonce)
            .context("failed to decode webhook token nonce")?;
        let ciphertext = URL_SAFE_NO_PAD
            .decode(ciphertext)
            .context("failed to decode webhook token ciphertext")?;
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.key));
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&nonce), ciphertext.as_slice())
            .map_err(|_| anyhow::anyhow!("failed to decrypt webhook token"))?;
        let token = String::from_utf8(plaintext).context("webhook token was not UTF-8")?;
        validate_token(&token)?;
        Ok(SecretString::from(token))
    }
}

pub fn validate_name(name: &str) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        bail!("webhook name cannot be empty");
    }
    if trimmed.len() > 80 {
        bail!("webhook name must be 80 characters or fewer");
    }
    if trimmed.eq_ignore_ascii_case("clyde") {
        bail!("Discord does not allow webhooks named Clyde");
    }
    Ok(())
}

pub fn validate_content(content: &str) -> Result<()> {
    if content.trim().is_empty() {
        bail!("webhook content cannot be empty");
    }
    if content.chars().count() > 2000 {
        bail!("webhook content must be 2000 characters or fewer");
    }
    Ok(())
}

fn truncate_webhook_username(username: &str) -> String {
    const LIMIT: usize = 80;
    if username.chars().count() > LIMIT {
        username.chars().take(LIMIT).collect()
    } else {
        username.to_owned()
    }
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn validate_snowflake(label: &str, value: &str) -> Result<()> {
    if value.len() < 5 || value.len() > 32 || !value.chars().all(|ch| ch.is_ascii_digit()) {
        bail!("{label} must be a Discord snowflake");
    }
    Ok(())
}

fn validate_token(token: &str) -> Result<()> {
    if token.trim().is_empty() {
        bail!("webhook token cannot be empty");
    }
    Ok(())
}

async fn decode_discord_response<T>(response: reqwest::Response) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let status = response.status();
    if !status.is_success() {
        // Retain the HTTP status for retry decisions without logging a token
        // in the URL or copying an upstream error body into durable receipts.
        response
            .error_for_status_ref()
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("Discord webhook API returned {status}"))?;
        bail!("Discord webhook API returned {status}");
    }

    response
        .json::<T>()
        .await
        .map_err(reqwest::Error::without_url)
        .context("failed to decode Discord webhook API response")
}

fn elapsed_ms(started_at: Instant) -> i32 {
    started_at.elapsed().as_millis().min(i32::MAX as u128) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_send_receipt_requires_a_message_id() {
        for invalid in [r#"{}"#, r#"{"id":""}"#, r#"{"id":"not-an-id"}"#] {
            assert!(serde_json::from_str::<DiscordMessageResponse>(invalid).is_err());
        }
        assert!(
            serde_json::from_str::<DiscordMessageResponse>(r#"{"id":"500000000000000001"}"#)
                .is_ok()
        );
    }

    #[test]
    fn payload_disables_allowed_mentions_by_default() {
        let payload = WebhookPayload::dry_run_test("hello @everyone");

        assert!(payload.allowed_mentions.parse.is_empty());
        assert!(payload.allowed_mentions.users.is_empty());
        assert!(payload.allowed_mentions.roles.is_empty());
        assert!(!payload.allowed_mentions.replied_user);
        assert!(payload.username.is_none());
        assert!(payload.avatar_url.is_none());
        assert!(payload.contains_broad_ping());
    }

    #[test]
    fn payload_identity_is_optional_and_sanitized() {
        let payload = WebhookPayload::dry_run_test("hello")
            .with_identity(Some("a".repeat(90)), Some("https://cdn.example/avatar.png"));

        assert_eq!(payload.username.as_ref().unwrap().chars().count(), 80);
        assert_eq!(
            payload.avatar_url.as_deref(),
            Some("https://cdn.example/avatar.png")
        );

        let payload = WebhookPayload::dry_run_test("hello")
            .with_identity(Some(""), Some("file:///avatar.png"));
        assert!(payload.username.is_none());
        assert!(payload.avatar_url.is_none());
    }

    #[test]
    fn live_payload_blocks_broad_pings() {
        let error = WebhookPayload::live_message("hello @here").unwrap_err();
        assert!(error.to_string().contains("refuse"));
    }

    #[test]
    fn validates_webhook_names() {
        assert!(validate_name("TJarvis").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name("Clyde").is_err());
    }

    #[test]
    fn token_cipher_round_trips_and_rejects_wrong_key() {
        let cipher =
            WebhookTokenCipher::new(&SecretString::from("0123456789abcdef0123456789abcdef"))
                .unwrap();
        let other =
            WebhookTokenCipher::new(&SecretString::from("abcdef0123456789abcdef0123456789"))
                .unwrap();

        let sealed = cipher
            .seal(&SecretString::from("discord-webhook-token"))
            .unwrap();
        let opened = cipher.open(&sealed).unwrap();
        assert_eq!(opened.expose_secret(), "discord-webhook-token");
        assert!(other.open(&sealed).is_err());
    }
}
