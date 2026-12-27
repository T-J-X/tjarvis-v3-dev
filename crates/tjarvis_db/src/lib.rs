pub mod backups;
mod endpoint;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");
pub const WEBHOOK_DELIVERY_JOB_KIND: &str = "webhook.delivery";
pub const EVENT_SOURCE_INGEST_JOB_KIND: &str = "events.source.ingest";
pub const EVENT_REMINDER_DISPATCH_JOB_KIND: &str = "events.reminder.dispatch";
pub const EVENT_SERIES_MATERIALIZE_JOB_KIND: &str = "events.series.materialize";
pub const AUTOROLE_ASSIGNMENT_JOB_KIND: &str = "onboarding.autorole.assign";
pub const REACTION_ROLE_ASSIGNMENT_JOB_KIND: &str = "roles.reaction.assign";
pub const SCHEDULED_ANNOUNCEMENT_JOB_KIND: &str = "scheduled.announcement.dispatch";
pub const TRANSLATION_REACTION_MIRROR_JOB_KIND: &str = "translation.reaction_mirror";
pub const POLL_CLOSE_JOB_KIND: &str = "polls.poll.close_due";
pub const GIVEAWAY_LIFECYCLE_JOB_KIND: &str = "polls.giveaway.lifecycle_due";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseCheck {
    pub ok: bool,
    pub database: String,
    pub user: String,
    pub server_version: String,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ClaimedJob {
    pub id: Uuid,
    pub job_kind: String,
    pub payload: Value,
    pub attempts: i32,
    pub max_attempts: i32,
    pub run_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: Uuid,
    pub job_kind: String,
    pub payload: Value,
    pub status: String,
    pub priority: i32,
    pub run_at: DateTime<Utc>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub locked_by: Option<String>,
    pub locked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewJob<'a> {
    pub job_kind: &'a str,
    pub payload: Value,
    pub priority: i32,
    pub run_at: DateTime<Utc>,
    pub max_attempts: i32,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ScheduledAnnouncementRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub content: Value,
    pub scheduled_for: DateTime<Utc>,
    pub status: String,
    pub job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewScheduledAnnouncement<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub content: Value,
    pub scheduled_for: DateTime<Utc>,
    pub dry_run: bool,
    pub actor_user_id: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EventSeriesRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub name: String,
    pub cadence: String,
    pub timezone: String,
    pub send_weekday: i32,
    pub send_time: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub enabled: bool,
    pub content: Value,
    pub reminder_offsets_minutes: Vec<i32>,
    pub materialized_until: Option<DateTime<Utc>>,
    pub job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewEventSeries<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub name: &'a str,
    pub cadence: &'a str,
    pub timezone: &'a str,
    pub send_weekday: i32,
    pub send_time: &'a str,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub content: Value,
    pub reminder_offsets_minutes: Vec<i32>,
    pub actor_user_id: Option<&'a str>,
}

pub struct PlannedOccurrence {
    pub date: NaiveDate,
    pub send_at: DateTime<Utc>,
    pub reminder_offset: Option<i32>,
    pub content: Value,
}

pub struct MaterializedSeries {
    pub main_count: usize,
    pub reminder_count: usize,
    pub next_job_id: Uuid,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EventReminderRecord {
    pub id: Uuid,
    pub event_instance_id: Uuid,
    pub event_id: Uuid,
    pub guild_id: String,
    pub title: String,
    pub channel_id: Option<String>,
    pub content: Value,
    pub webhook_delivery_id: Option<Uuid>,
    pub message_id: Option<String>,
    pub job_id: Option<Uuid>,
    pub remind_at: DateTime<Utc>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewEventReminder<'a> {
    pub event_instance_id: Uuid,
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub content: Value,
    pub remind_at: DateTime<Utc>,
    pub dry_run: bool,
    pub actor_user_id: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ModuleRecord {
    pub guild_id: String,
    pub module_key: String,
    pub enabled: bool,
    pub write_mode: String,
    pub last_action_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AuditLogRecord {
    pub id: i64,
    pub guild_id: Option<String>,
    pub actor_user_id: Option<String>,
    pub module_key: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct AuditLogSummary {
    pub id: i64,
    pub guild_id: Option<String>,
    pub module_key: Option<String>,
    pub action: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct GuildSettingRecord {
    pub guild_id: String,
    pub setting_key: String,
    pub value: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct DiscordGuildCacheRecord {
    pub guild_id: String,
    pub name: Option<String>,
    pub icon_hash: Option<String>,
    pub is_allowed: bool,
    pub first_seen_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct DiscordGuildCacheUpsert<'a> {
    pub guild_id: &'a str,
    pub name: Option<&'a str>,
    pub icon_hash: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct DiscordRoleCacheRecord {
    pub guild_id: String,
    pub role_id: String,
    pub name: Option<String>,
    pub position: Option<i32>,
    pub permissions: Option<String>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct DiscordRoleCacheUpsert<'a> {
    pub guild_id: &'a str,
    pub role_id: &'a str,
    pub name: Option<&'a str>,
    pub position: Option<i32>,
    pub permissions: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct DiscordChannelCacheRecord {
    pub guild_id: String,
    pub channel_id: String,
    pub parent_channel_id: Option<String>,
    pub name: Option<String>,
    pub kind: String,
    pub position: Option<i32>,
    pub nsfw: bool,
    pub permission_summary_json: Value,
    pub bot_can_view: bool,
    pub bot_can_send_messages: bool,
    pub bot_can_manage_messages: bool,
    pub bot_can_read_message_history: bool,
    pub bot_can_manage_webhooks: bool,
    pub bot_can_add_reactions: bool,
    pub bot_can_embed_links: bool,
    pub bot_can_attach_files: bool,
    pub bot_can_use_external_emojis: bool,
    pub webhook_exists: bool,
    pub webhook_healthy: bool,
    pub translation_language_code: Option<String>,
    pub translation_enabled: bool,
    pub translation_mesh_count: i32,
    pub single_route_count: i32,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct DiscordChannelCacheUpsert<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub parent_channel_id: Option<&'a str>,
    pub name: Option<&'a str>,
    pub kind: &'a str,
    pub position: Option<i32>,
    pub nsfw: bool,
    pub permission_summary_json: Value,
    pub bot_can_view: bool,
    pub bot_can_send_messages: bool,
    pub bot_can_manage_messages: bool,
    pub bot_can_read_message_history: bool,
    pub bot_can_manage_webhooks: bool,
    pub bot_can_add_reactions: bool,
    pub bot_can_embed_links: bool,
    pub bot_can_attach_files: bool,
    pub bot_can_use_external_emojis: bool,
    pub last_error: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct WebhookRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub discord_webhook_id: Option<String>,
    pub status: String,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WebhookPrivateRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub discord_webhook_id: Option<String>,
    pub token_ciphertext: Option<String>,
    pub owned_by_tjarvis: bool,
    pub recreate_allowed: bool,
    pub status: String,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl From<WebhookPrivateRecord> for WebhookRecord {
    fn from(record: WebhookPrivateRecord) -> Self {
        Self {
            id: record.id,
            guild_id: record.guild_id,
            channel_id: record.channel_id,
            name: record.name,
            avatar_url: record.avatar_url,
            discord_webhook_id: record.discord_webhook_id,
            status: record.status,
            last_checked_at: record.last_checked_at,
            last_error: record.last_error,
        }
    }
}

pub struct NewWebhookRecord<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub name: &'a str,
    pub avatar_url: Option<&'a str>,
    pub discord_webhook_id: Option<&'a str>,
    pub token_ciphertext: Option<&'a str>,
    pub status: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct WebhookDeliveryDraft<'a> {
    pub webhook_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub module_key: &'a str,
    pub idempotency_key: Option<&'a str>,
    pub status: &'a str,
    pub dry_run: bool,
    pub discord_message_id: Option<&'a str>,
    pub request_metadata: Value,
    pub response_metadata: Value,
    pub error: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct WebhookDeliveryRecord {
    pub id: Uuid,
    pub webhook_id: Option<Uuid>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub module_key: String,
    pub idempotency_key: Option<String>,
    pub status: String,
    pub dry_run: bool,
    pub discord_message_id: Option<String>,
    pub request_metadata: Value,
    pub response_metadata: Value,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WebhookDeliveryPrivateRecord {
    pub id: Uuid,
    pub webhook_id: Option<Uuid>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub module_key: String,
    pub idempotency_key: Option<String>,
    pub status: String,
    pub dry_run: bool,
    pub discord_message_id: Option<String>,
    pub request_metadata: Value,
    pub response_metadata: Value,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub webhook_discord_webhook_id: Option<String>,
    pub webhook_token_ciphertext: Option<String>,
    pub webhook_status: Option<String>,
}

impl From<WebhookDeliveryPrivateRecord> for WebhookDeliveryRecord {
    fn from(record: WebhookDeliveryPrivateRecord) -> Self {
        Self {
            id: record.id,
            webhook_id: record.webhook_id,
            guild_id: record.guild_id,
            channel_id: record.channel_id,
            module_key: record.module_key,
            idempotency_key: record.idempotency_key,
            status: record.status,
            dry_run: record.dry_run,
            discord_message_id: record.discord_message_id,
            request_metadata: record.request_metadata,
            response_metadata: record.response_metadata,
            error: record.error,
            created_at: record.created_at,
            updated_at: record.updated_at,
        }
    }
}

pub struct WebhookDeliveryStatusUpdate<'a> {
    pub status: &'a str,
    pub dry_run: bool,
    pub discord_message_id: Option<&'a str>,
    pub response_metadata: Value,
    pub error: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TranslationRouteRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub source_channel_id: String,
    pub target_channel_id: String,
    pub source_language: String,
    pub target_language: String,
    pub enabled: bool,
    pub webhook_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTranslationGroupChannel {
    pub channel_id: String,
    pub language: String,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TranslationGroupRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TranslationGroupChannelRecord {
    pub group_id: Uuid,
    pub channel_id: String,
    pub language: String,
    pub webhook_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationGroupDeliveryDraft {
    pub source_channel_id: String,
    pub target_channel_id: String,
    pub source_language: String,
    pub target_language: String,
    pub status: String,
    pub dry_run: bool,
}

pub struct TranslationFanoutDeliveryDraft<'a> {
    pub route_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub webhook_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub target_channel_id: &'a str,
    pub source_language: &'a str,
    pub target_language: &'a str,
    pub translated_text: &'a str,
    pub dry_run: bool,
    pub idempotency_key: &'a str,
    pub source_author_id: Option<&'a str>,
    pub source_author_display_name: Option<&'a str>,
    pub source_author_avatar_url: Option<&'a str>,
    pub source_message_url: Option<&'a str>,
    pub source_reply_channel_id: Option<&'a str>,
    pub source_reply_message_id: Option<&'a str>,
    pub target_reply_channel_id: Option<&'a str>,
    pub target_reply_message_id: Option<&'a str>,
    pub target_reply_message_url: Option<&'a str>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationFanoutDeliveryRecord {
    pub translation_delivery_id: Uuid,
    pub webhook_delivery_id: Uuid,
    pub webhook_delivery_job_id: Option<Uuid>,
    pub dry_run: bool,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TranslationDeliveryRecord {
    pub id: Uuid,
    pub route_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub guild_id: Option<String>,
    pub source_channel_id: String,
    pub source_message_id: String,
    pub target_channel_id: String,
    pub translated_message_id: Option<String>,
    pub source_language: Option<String>,
    pub target_language: Option<String>,
    pub status: String,
    pub dry_run: bool,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MessageLinkRecord {
    pub id: Uuid,
    pub guild_id: Option<String>,
    pub module_key: String,
    pub original_channel_id: String,
    pub original_message_id: String,
    pub linked_channel_id: String,
    pub linked_message_id: String,
    pub relation: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationDeliveryMaterialization {
    pub translation_delivery: TranslationDeliveryRecord,
    pub message_link: Option<MessageLinkRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationDeliveryEnqueueResult {
    pub translation_delivery: TranslationDeliveryRecord,
    pub webhook_delivery: WebhookDeliveryRecord,
    pub job: JobRecord,
}

pub struct TranslationReactionMirrorDraft<'a> {
    pub guild_id: &'a str,
    pub source_channel_id: &'a str,
    pub source_message_id: &'a str,
    pub emoji: &'a str,
    pub emoji_api: &'a str,
    pub action: &'a str,
    pub actor_user_id: Option<&'a str>,
    pub dry_run: bool,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TranslationReactionMirrorRecord {
    pub id: Uuid,
    pub guild_id: Option<String>,
    pub message_link_id: Option<Uuid>,
    pub source_channel_id: String,
    pub source_message_id: String,
    pub target_channel_id: String,
    pub target_message_id: String,
    pub emoji: String,
    pub emoji_api: String,
    pub action: String,
    pub actor_user_id: Option<String>,
    pub status: String,
    pub dry_run: bool,
    pub job_id: Option<Uuid>,
    pub response_metadata: Value,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EventSourceRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub source_kind: String,
    pub name: String,
    pub config: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EventRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub event_source_id: Option<Uuid>,
    pub external_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EventSummaryRecord {
    pub event_id: Uuid,
    pub instance_id: Uuid,
    pub guild_id: String,
    pub event_source_id: Option<Uuid>,
    pub external_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub metadata: Value,
    pub instance_status: String,
}

pub struct EventDraft {
    pub external_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub metadata: Value,
}

pub struct AutomodDetectionDraft<'a> {
    pub rule_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub user_id: &'a str,
    pub message_id: &'a str,
    pub detection: Value,
    pub action_kind: &'a str,
    pub status: &'a str,
    pub dry_run: bool,
    pub result: Value,
}

pub const AUTOMOD_ACTION_JOB_KIND: &str = "automod.action.execute";

pub struct AutomodModerationActionDraft<'a> {
    pub automod_action_id: Uuid,
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub moderation_case_kind: &'a str,
    pub moderation_action_kind: &'a str,
    pub reason: Option<&'a str>,
    pub case_metadata: Value,
    pub action_result: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomodModerationActionMaterialization {
    pub moderation_case_id: i64,
    pub moderation_action_id: Uuid,
    pub moderation_action_job_id: Option<Uuid>,
    pub reused: bool,
}

pub struct AutomodEscalationDraft<'a> {
    pub automod_action_id: Uuid,
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub level: i32,
    pub reason: Option<&'a str>,
    pub case_metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomodEscalationMaterialization {
    pub moderation_case_id: i64,
    pub escalation_id: Uuid,
    pub reused: bool,
}

pub struct ModerationActionDraft<'a> {
    pub moderation_case_id: Option<i64>,
    pub guild_id: &'a str,
    pub actor_user_id: Option<&'a str>,
    pub action_kind: &'a str,
    pub status: &'a str,
    pub dry_run: bool,
    pub result: Value,
}

pub const MODERATION_ACTION_JOB_KIND: &str = "moderation.action.execute";

pub struct NewReactionRole<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub role_id: &'a str,
    pub emoji: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewReactionRoleAssignment<'a> {
    pub reaction_role_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub user_id: &'a str,
    pub role_id: &'a str,
    pub emoji: &'a str,
    pub action: &'a str,
    pub dry_run: bool,
    pub request_metadata: Value,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewCustomCommand<'a> {
    pub guild_id: &'a str,
    pub name: &'a str,
    pub config: Value,
    pub template: Value,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewTicketCategory<'a> {
    pub guild_id: &'a str,
    pub name: &'a str,
    pub config: Value,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewTicket<'a> {
    pub ticket_category_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub opener_user_id: &'a str,
    pub channel_id: Option<&'a str>,
    pub status: &'a str,
    pub subject: Option<&'a str>,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewTicketMessage<'a> {
    pub ticket_id: Uuid,
    pub author_user_id: Option<&'a str>,
    pub message_id: Option<&'a str>,
    pub content_summary: Option<&'a str>,
}

pub struct NewForm<'a> {
    pub guild_id: &'a str,
    pub name: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewFormField<'a> {
    pub form_id: Uuid,
    pub field_key: &'a str,
    pub label: &'a str,
    pub field_kind: &'a str,
    pub required: bool,
    pub position: i32,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewFormSubmission<'a> {
    pub form_id: Uuid,
    pub submitter_user_id: Option<&'a str>,
    pub answers: Value,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewPoll<'a> {
    pub guild_id: &'a str,
    pub channel_id: Option<&'a str>,
    pub question: &'a str,
    pub multiple_choice: bool,
    pub closes_at: Option<DateTime<Utc>>,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewPollOption<'a> {
    pub label: &'a str,
    pub position: i32,
}

pub struct NewGiveaway<'a> {
    pub guild_id: &'a str,
    pub channel_id: Option<&'a str>,
    pub prize: &'a str,
    pub winner_count: i32,
    pub closes_at: DateTime<Utc>,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewXpAward<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub channel_id: Option<&'a str>,
    pub amount: i32,
    pub reason: Option<&'a str>,
    pub new_xp: i64,
    pub new_level: i32,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewLevelRole<'a> {
    pub guild_id: &'a str,
    pub level: i32,
    pub role_id: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewBirthday<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub month: i32,
    pub day: i32,
    pub timezone: &'a str,
    pub privacy: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewReputationEvent<'a> {
    pub guild_id: &'a str,
    pub giver_user_id: Option<&'a str>,
    pub target_user_id: &'a str,
    pub amount: i32,
    pub reason: Option<&'a str>,
    pub new_reputation: i32,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewEconomyTransaction<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub amount: i64,
    pub reason: &'a str,
    pub metadata: Value,
    pub new_balance: i64,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewEconomyShopItem<'a> {
    pub guild_id: &'a str,
    pub name: &'a str,
    pub price: i64,
    pub config: Value,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewMusicQueue<'a> {
    pub guild_id: &'a str,
    pub voice_channel_id: &'a str,
    pub text_channel_id: &'a str,
    pub actor_user_id: Option<&'a str>,
}

pub struct NewMusicTrack<'a> {
    pub queue_id: Uuid,
    pub requester_user_id: &'a str,
    pub source_url: &'a str,
    pub title: Option<&'a str>,
    pub duration_seconds: Option<i32>,
    pub position: i32,
    pub metadata: Value,
    pub actor_user_id: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutomodRuleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub rule_kind: String,
    pub mode: String,
    pub enabled: bool,
    pub config: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutomodDetectionRecord {
    pub id: Uuid,
    pub automod_rule_id: Option<Uuid>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub user_id: Option<String>,
    pub message_id: Option<String>,
    pub detection: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutomodActionRecord {
    pub id: Uuid,
    pub automod_detection_id: Option<Uuid>,
    pub action_kind: String,
    pub status: String,
    pub dry_run: bool,
    pub result: Value,
    pub job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutomodActionExecutionRecord {
    pub id: Uuid,
    pub automod_detection_id: Option<Uuid>,
    pub action_kind: String,
    pub status: String,
    pub dry_run: bool,
    pub result: Value,
    pub job_id: Option<Uuid>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub user_id: Option<String>,
    pub message_id: Option<String>,
    pub detection: Value,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ModerationCaseRecord {
    pub id: i64,
    pub guild_id: String,
    pub target_user_id: String,
    pub moderator_user_id: Option<String>,
    pub case_kind: String,
    pub status: String,
    pub reason: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ModerationCaseNoteRecord {
    pub id: i64,
    pub moderation_case_id: i64,
    pub author_user_id: Option<String>,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ModerationActionRecord {
    pub id: Uuid,
    pub moderation_case_id: Option<i64>,
    pub guild_id: Option<String>,
    pub action_kind: String,
    pub status: String,
    pub dry_run: bool,
    pub result: Value,
    pub job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ModerationActionExecutionRecord {
    pub id: Uuid,
    pub moderation_case_id: Option<i64>,
    pub guild_id: Option<String>,
    pub action_kind: String,
    pub status: String,
    pub dry_run: bool,
    pub result: Value,
    pub job_id: Option<Uuid>,
    pub target_user_id: Option<String>,
    pub moderator_user_id: Option<String>,
    pub case_kind: Option<String>,
    pub reason: Option<String>,
    pub case_metadata: Value,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct WelcomeRuleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub enabled: bool,
    pub template: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct GoodbyeRuleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub enabled: bool,
    pub template: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutoroleRuleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub role_id: String,
    pub enabled: bool,
    pub config: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewAutoroleRule<'a> {
    pub guild_id: &'a str,
    pub role_id: &'a str,
    pub config: Value,
    pub actor_user_id: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AutoroleAssignmentRecord {
    pub id: Uuid,
    pub autorole_rule_id: Option<Uuid>,
    pub guild_id: String,
    pub user_id: String,
    pub role_id: String,
    pub status: String,
    pub dry_run: bool,
    pub job_id: Option<Uuid>,
    pub error: Option<String>,
    pub request_metadata: Value,
    pub response_metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewAutoroleAssignment<'a> {
    pub autorole_rule_id: Option<Uuid>,
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub role_id: &'a str,
    pub dry_run: bool,
    pub request_metadata: Value,
    pub actor_user_id: Option<&'a str>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct RolePanelRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
    pub title: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct RolePanelOptionRecord {
    pub id: Uuid,
    pub role_panel_id: Uuid,
    pub role_id: String,
    pub label: String,
    pub description: Option<String>,
    pub emoji: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ReactionRoleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: String,
    pub message_id: String,
    pub role_id: String,
    pub emoji: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ReactionRoleAssignmentRecord {
    pub id: Uuid,
    pub reaction_role_id: Option<Uuid>,
    pub guild_id: String,
    pub channel_id: String,
    pub message_id: String,
    pub user_id: String,
    pub role_id: String,
    pub emoji: String,
    pub action: String,
    pub status: String,
    pub dry_run: bool,
    pub job_id: Option<Uuid>,
    pub error: Option<String>,
    pub request_metadata: Value,
    pub response_metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct CustomCommandRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub enabled: bool,
    pub current_version: i32,
    pub config: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct CustomCommandVersionRecord {
    pub id: Uuid,
    pub custom_command_id: Uuid,
    pub version: i32,
    pub template: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct AliasRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub alias: String,
    pub target: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TicketCategoryRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub config: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TicketRecord {
    pub id: Uuid,
    pub ticket_category_id: Option<Uuid>,
    pub guild_id: String,
    pub opener_user_id: String,
    pub channel_id: Option<String>,
    pub status: String,
    pub subject: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct TicketMessageRecord {
    pub id: Uuid,
    pub ticket_id: Uuid,
    pub author_user_id: Option<String>,
    pub message_id: Option<String>,
    pub content_summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct FormRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct FormFieldRecord {
    pub id: Uuid,
    pub form_id: Uuid,
    pub field_key: String,
    pub label: String,
    pub field_kind: String,
    pub required: bool,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct FormSubmissionRecord {
    pub id: Uuid,
    pub form_id: Uuid,
    pub submitter_user_id: Option<String>,
    pub answers: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PollRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
    pub question: String,
    pub multiple_choice: bool,
    pub closes_at: Option<DateTime<Utc>>,
    pub status: String,
    pub close_job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PollOptionRecord {
    pub id: Uuid,
    pub poll_id: Uuid,
    pub label: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PollVoteRecord {
    pub poll_id: Uuid,
    pub poll_option_id: Uuid,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PollResultRecord {
    pub poll_option_id: Uuid,
    pub label: String,
    pub position: i32,
    pub vote_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct GiveawayRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
    pub prize: String,
    pub winner_count: i32,
    pub closes_at: DateTime<Utc>,
    pub status: String,
    pub lifecycle_job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct GiveawayEntryRecord {
    pub giveaway_id: Uuid,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct GiveawayWinnerRecord {
    pub id: Uuid,
    pub giveaway_id: Uuid,
    pub user_id: String,
    pub selected_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct XpSettingsRecord {
    pub guild_id: String,
    pub settings: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct XpEventRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub user_id: String,
    pub channel_id: Option<String>,
    pub amount: i32,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MemberXpRecord {
    pub guild_id: String,
    pub user_id: String,
    pub xp: i64,
    pub level: i32,
    pub last_gain_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct LevelRoleRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub level: i32,
    pub role_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct BirthdayRecord {
    pub guild_id: String,
    pub user_id: String,
    pub month: i32,
    pub day: i32,
    pub timezone: String,
    pub privacy: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct BirthdayAnnouncementRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub user_id: String,
    pub channel_id: String,
    pub announced_for: NaiveDate,
    pub webhook_delivery_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ReputationEventRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub giver_user_id: Option<String>,
    pub target_user_id: String,
    pub amount: i32,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MemberReputationRecord {
    pub guild_id: String,
    pub user_id: String,
    pub reputation: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EconomyAccountRecord {
    pub guild_id: String,
    pub user_id: String,
    pub balance: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EconomyTransactionRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub user_id: String,
    pub amount: i64,
    pub reason: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct EconomyShopItemRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub name: String,
    pub price: i64,
    pub config: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MusicQueueRecord {
    pub id: Uuid,
    pub guild_id: String,
    pub voice_channel_id: String,
    pub text_channel_id: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MusicTrackRecord {
    pub id: Uuid,
    pub queue_id: Uuid,
    pub requester_user_id: String,
    pub source_url: String,
    pub title: Option<String>,
    pub duration_seconds: Option<i32>,
    pub position: i32,
    pub status: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn connect(database_url: &str) -> Result<PgPool> {
    let endpoint = endpoint::Endpoint::parse(database_url)?;
    PgPoolOptions::new()
        .max_connections(10)
        .connect_with(endpoint.options()?)
        .await
        .context("failed to connect to PostgreSQL")
}

pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    MIGRATOR
        .run(pool)
        .await
        .context("failed to run SQLx migrations")
}

pub async fn check(pool: &PgPool) -> Result<DatabaseCheck> {
    let row: (String, String, String) = sqlx::query_as(
        "select current_database()::text, current_user::text, current_setting('server_version')::text",
    )
    .fetch_one(pool)
    .await
    .context("database readiness query failed")?;

    Ok(DatabaseCheck {
        ok: true,
        database: row.0,
        user: row.1,
        server_version: row.2,
    })
}

pub async fn claim_next_job(pool: &PgPool, worker_id: &str) -> Result<Option<ClaimedJob>> {
    let job = sqlx::query_as::<_, ClaimedJob>(
        r#"
        with candidate as (
            select id
            from jobs
            where status = 'queued'
              and run_at <= now()
              and attempts < max_attempts
            order by priority desc, run_at asc, created_at asc
            for update skip locked
            limit 1
        )
        update jobs
        set status = 'running',
            locked_by = $1,
            locked_at = now(),
            attempts = attempts + 1,
            updated_at = now()
        from candidate
        where jobs.id = candidate.id
        returning jobs.id, jobs.job_kind, jobs.payload, jobs.attempts, jobs.max_attempts, jobs.run_at
        "#,
    )
    .bind(worker_id)
    .fetch_optional(pool)
    .await
    .context("failed to claim job")?;

    Ok(job)
}

pub async fn enqueue_job(pool: &PgPool, job: NewJob<'_>) -> Result<JobRecord> {
    let record = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, $3, $4, $5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(job.job_kind)
    .bind(job.payload)
    .bind(job.priority)
    .bind(job.run_at)
    .bind(job.max_attempts)
    .fetch_one(pool)
    .await
    .context("failed to enqueue job")?;

    Ok(record)
}

pub async fn list_jobs(pool: &PgPool, limit: i64) -> Result<Vec<JobRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let jobs = sqlx::query_as::<_, JobRecord>(
        r#"
        select id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
               locked_by, locked_at, last_error, created_at, updated_at
        from jobs
        order by created_at desc
        limit $1
        "#,
    )
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list jobs")?;

    Ok(jobs)
}

pub async fn retry_job(pool: &PgPool, id: Uuid) -> Result<Option<JobRecord>> {
    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        update jobs
        set status = 'queued',
            -- Give an exhausted job one more attempt without erasing its attempt history.
            max_attempts = greatest(max_attempts, attempts + 1),
            locked_by = null,
            locked_at = null,
            last_error = null,
            run_at = now(),
            updated_at = now()
        where id = $1
          and status in ('failed', 'dead', 'cancelled')
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to retry job")?;

    Ok(job)
}

pub async fn list_scheduled_announcements(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<ScheduledAnnouncementRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let announcements = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        select id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        from scheduled_announcements
        where ($1::text is null or guild_id = $1)
        order by scheduled_for desc, created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list scheduled announcements")?;

    Ok(announcements)
}

pub async fn get_scheduled_announcement(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ScheduledAnnouncementRecord>> {
    let announcement = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        select id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        from scheduled_announcements
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get scheduled announcement")?;

    Ok(announcement)
}

pub async fn create_scheduled_announcement(
    pool: &PgPool,
    new_announcement: NewScheduledAnnouncement<'_>,
) -> Result<(ScheduledAnnouncementRecord, JobRecord)> {
    ensure_guild(pool, new_announcement.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin scheduled announcement transaction")?;

    let result = create_scheduled_announcement_in_tx(&mut tx, new_announcement).await?;
    tx.commit()
        .await
        .context("failed to commit scheduled announcement transaction")?;
    Ok(result)
}

async fn create_scheduled_announcement_in_tx(
    tx: &mut sqlx::PgTransaction<'_>,
    new_announcement: NewScheduledAnnouncement<'_>,
) -> Result<(ScheduledAnnouncementRecord, JobRecord)> {
    let inserted = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        insert into scheduled_announcements (guild_id, channel_id, content, scheduled_for, status)
        values ($1, $2, $3, $4, 'queued')
        returning id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        "#,
    )
    .bind(new_announcement.guild_id)
    .bind(new_announcement.channel_id)
    .bind(new_announcement.content)
    .bind(new_announcement.scheduled_for)
    .fetch_one(&mut **tx)
    .await
    .context("failed to create scheduled announcement")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, $3, 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(SCHEDULED_ANNOUNCEMENT_JOB_KIND)
    .bind(json!({
        "announcement_id": inserted.id.to_string(),
        "dry_run": new_announcement.dry_run,
        "actor_user_id": new_announcement.actor_user_id,
    }))
    .bind(inserted.scheduled_for)
    .fetch_one(&mut **tx)
    .await
    .context("failed to enqueue scheduled announcement job")?;

    let announcement = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        update scheduled_announcements
        set job_id = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        "#,
    )
    .bind(inserted.id)
    .bind(job.id)
    .fetch_one(&mut **tx)
    .await
    .context("failed to link scheduled announcement job")?;

    audit_scheduled_announcement(
        tx,
        &announcement,
        new_announcement.actor_user_id,
        "scheduled_announcement.create",
        Some(job.id),
        None,
    )
    .await?;

    Ok((announcement, job))
}

pub async fn list_event_series(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<EventSeriesRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let series = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        select id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
               start_date, end_date, enabled, content, reminder_offsets_minutes,
               materialized_until, job_id, created_at, updated_at
        from event_series
        where ($1::text is null or guild_id = $1)
        order by enabled desc, created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list event series")?;

    Ok(series)
}

pub async fn get_event_series(pool: &PgPool, id: Uuid) -> Result<Option<EventSeriesRecord>> {
    let series = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        select id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
               start_date, end_date, enabled, content, reminder_offsets_minutes,
               materialized_until, job_id, created_at, updated_at
        from event_series
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get event series")?;

    Ok(series)
}

pub async fn create_event_series(
    pool: &PgPool,
    new_series: NewEventSeries<'_>,
) -> Result<(EventSeriesRecord, JobRecord)> {
    ensure_guild(pool, new_series.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event series transaction")?;

    let inserted = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        insert into event_series (
            guild_id,
            channel_id,
            name,
            cadence,
            timezone,
            send_weekday,
            send_time,
            start_date,
            end_date,
            enabled,
            content,
            reminder_offsets_minutes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, true, $10, $11)
        returning id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
                  start_date, end_date, enabled, content, reminder_offsets_minutes,
                  materialized_until, job_id, created_at, updated_at
        "#,
    )
    .bind(new_series.guild_id)
    .bind(new_series.channel_id)
    .bind(new_series.name)
    .bind(new_series.cadence)
    .bind(new_series.timezone)
    .bind(new_series.send_weekday)
    .bind(new_series.send_time)
    .bind(new_series.start_date)
    .bind(new_series.end_date)
    .bind(new_series.content)
    .bind(new_series.reminder_offsets_minutes)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create event series")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(EVENT_SERIES_MATERIALIZE_JOB_KIND)
    .bind(json!({
        "series_id": inserted.id.to_string(),
        "actor_user_id": new_series.actor_user_id,
    }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue event series materialization job")?;

    let series = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        update event_series
        set job_id = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
                  start_date, end_date, enabled, content, reminder_offsets_minutes,
                  materialized_until, job_id, created_at, updated_at
        "#,
    )
    .bind(inserted.id)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to link event series materialization job")?;

    audit_event_series(
        &mut tx,
        &series,
        new_series.actor_user_id,
        "events.series.create",
        Some(job.id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event series transaction")?;
    Ok((series, job))
}

pub async fn set_event_series_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<(EventSeriesRecord, Option<JobRecord>)>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event series patch transaction")?;

    let mut series = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        update event_series
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
                  start_date, end_date, enabled, content, reminder_offsets_minutes,
                  materialized_until, job_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update event series")?;

    let Some(mut series_record) = series.take() else {
        tx.rollback()
            .await
            .context("failed to rollback missing event series patch")?;
        return Ok(None);
    };

    if let Some(previous) = series_record.job_id {
        sqlx::query(
            "update jobs set status='cancelled', updated_at=now()
                     where id=$1 and job_kind=$2 and status='queued'",
        )
        .bind(previous)
        .bind(EVENT_SERIES_MATERIALIZE_JOB_KIND)
        .execute(&mut *tx)
        .await
        .context("failed to cancel superseded series job")?;
    }
    let job = if enabled {
        let job = sqlx::query_as::<_, JobRecord>(
            r#"
            insert into jobs (job_kind, payload, priority, run_at, max_attempts)
            values ($1, $2, 25, now(), 5)
            returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                      locked_by, locked_at, last_error, created_at, updated_at
            "#,
        )
        .bind(EVENT_SERIES_MATERIALIZE_JOB_KIND)
        .bind(json!({
            "series_id": series_record.id.to_string(),
            "actor_user_id": actor_user_id,
        }))
        .fetch_one(&mut *tx)
        .await
        .context("failed to enqueue event series materialization job")?;

        series_record = sqlx::query_as::<_, EventSeriesRecord>(
            r#"
            update event_series
            set job_id = $2,
                updated_at = now()
            where id = $1
            returning id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
                      start_date, end_date, enabled, content, reminder_offsets_minutes,
                      materialized_until, job_id, created_at, updated_at
            "#,
        )
        .bind(series_record.id)
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to link event series materialization job")?;
        Some(job)
    } else {
        None
    };

    audit_event_series(
        &mut tx,
        &series_record,
        actor_user_id,
        if enabled {
            "events.series.enable"
        } else {
            "events.series.disable"
        },
        job.as_ref().map(|job| job.id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event series patch transaction")?;
    Ok(Some((series_record, job)))
}

/// A materialization job owns one generation of a series. Lock the series
/// through publication of the next job, so pause/re-enable cannot fork the
/// chain or leave a reserved occurrence without its scheduled announcement.
pub async fn materialize_event_series(
    pool: &PgPool,
    series_id: Uuid,
    job_id: Uuid,
    actor_user_id: Option<&str>,
    occurrences: Vec<PlannedOccurrence>,
    materialized_until: DateTime<Utc>,
    next_run_at: DateTime<Utc>,
) -> Result<Option<MaterializedSeries>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin series materialization")?;
    let target: Option<(String, String)> = sqlx::query_as(
        "select guild_id, channel_id from event_series
         where id = $1 and job_id = $2 and enabled for update",
    )
    .bind(series_id)
    .bind(job_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((guild_id, channel_id)) = target else {
        return Ok(None);
    };

    let mut main_count = 0;
    let mut reminder_count = 0;
    for occurrence in occurrences {
        let kind = if occurrence.reminder_offset.is_some() {
            "reminder"
        } else {
            "main"
        };
        // Older versions committed reservation, scheduling and linking separately.
        // An unlinked reservation can already have a dispatch ready to run.
        let reserved = sqlx::query_scalar::<_, Uuid>(
            r#"
            insert into event_series_occurrences
                (series_id, occurrence_date, send_at, kind, reminder_offset_minutes)
            values ($1, $2, $3, $4, $5)
            on conflict (series_id, occurrence_date, kind, reminder_offset_minutes)
            do nothing
            returning id
            "#,
        )
        .bind(series_id)
        .bind(occurrence.date)
        .bind(occurrence.send_at)
        .bind(kind)
        .bind(occurrence.reminder_offset.unwrap_or(-1))
        .fetch_optional(&mut *tx)
        .await
        .context("failed to reserve event series occurrence")?;
        let id = if let Some(id) = reserved {
            id
        } else {
            let incomplete: Option<(Uuid, DateTime<Utc>)> = sqlx::query_as(
                "select id, send_at from event_series_occurrences
                 where series_id=$1 and occurrence_date=$2 and kind=$3 and reminder_offset_minutes=$4
                   and scheduled_announcement_id is null for update",
            )
            .bind(series_id)
            .bind(occurrence.date)
            .bind(kind)
            .bind(occurrence.reminder_offset.unwrap_or(-1))
            .fetch_optional(&mut *tx).await?;
            let Some((id, old_time)) = incomplete else {
                continue;
            };
            let ambiguous: bool = sqlx::query_scalar(
                "select exists(select 1 from scheduled_announcements a
                 where a.guild_id=$1 and a.channel_id=$2 and a.scheduled_for in ($3,$4) and a.content=$5
                   and not exists(select 1 from event_series_occurrences o where o.scheduled_announcement_id=a.id))",
            )
            .bind(&guild_id).bind(&channel_id).bind(old_time).bind(occurrence.send_at)
            .bind(&occurrence.content).fetch_one(&mut *tx).await?;
            if ambiguous {
                // A matching standalone post could also be unrelated. Neither
                // adopt it nor create a second one. Report this occurrence once.
                sqlx::query(
                    "insert into audit_log (guild_id,actor_user_id,module_key,action,target_type,target_id,metadata)
                     select $1,$2,'events','events.series.repair_required','event_series_occurrence',$3,$4
                     where not exists (select from audit_log where guild_id=$1 and target_id=$3
                         and action='events.series.repair_required')"
                ).bind(&guild_id).bind(actor_user_id).bind(id.to_string())
                    .bind(json!({"series_id":series_id,"send_at":old_time}))
                    .execute(&mut *tx).await?;
                continue;
            }
            id
        };
        let (announcement, _) = create_scheduled_announcement_in_tx(
            &mut tx,
            NewScheduledAnnouncement {
                guild_id: &guild_id,
                channel_id: &channel_id,
                content: occurrence.content,
                scheduled_for: occurrence.send_at,
                // A recurring rule is evaluated at each occurrence. It is
                // independent of the mode of the periodic top-up worker.
                dry_run: false,
                actor_user_id,
            },
        )
        .await?;
        sqlx::query("update event_series_occurrences set scheduled_announcement_id=$2, send_at=$3, updated_at=now() where id=$1")
            .bind(id).bind(announcement.id).bind(occurrence.send_at)
            .execute(&mut *tx)
            .await
            .context("failed to link event series occurrence")?;
        if occurrence.reminder_offset.is_some() {
            reminder_count += 1;
        } else {
            main_count += 1;
        }
    }

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, $3, 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(EVENT_SERIES_MATERIALIZE_JOB_KIND)
    .bind(json!({ "series_id": series_id.to_string() }))
    .bind(next_run_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue next event series materialization job")?;

    let series = sqlx::query_as::<_, EventSeriesRecord>(
        r#"
        update event_series
        set materialized_until = $2,
            job_id = $3,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, name, cadence, timezone, send_weekday, send_time,
                  start_date, end_date, enabled, content, reminder_offsets_minutes,
                  materialized_until, job_id, created_at, updated_at
        "#,
    )
    .bind(series_id)
    .bind(materialized_until)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update event series materialized horizon")?;

    audit_event_series(
        &mut tx,
        &series,
        None,
        "events.series.materialized",
        Some(job.id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event series materialized update")?;
    Ok(Some(MaterializedSeries {
        main_count,
        reminder_count,
        next_job_id: job.id,
    }))
}

pub async fn list_event_reminders(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<EventReminderRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let reminders = sqlx::query_as::<_, EventReminderRecord>(
        r#"
        select r.id,
               r.event_instance_id,
               e.id as event_id,
               e.guild_id,
               e.title,
               r.channel_id,
               r.content,
               r.webhook_delivery_id,
               r.message_id,
               r.job_id,
               r.remind_at,
               r.status,
               r.created_at,
               r.updated_at
        from event_reminders r
        join event_instances i on i.id = r.event_instance_id
        join events e on e.id = i.event_id
        where ($1::text is null or e.guild_id = $1)
        order by r.remind_at desc, r.created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list event reminders")?;

    Ok(reminders)
}

pub async fn get_event_reminder(pool: &PgPool, id: Uuid) -> Result<Option<EventReminderRecord>> {
    let reminder = sqlx::query_as::<_, EventReminderRecord>(
        r#"
        select r.id,
               r.event_instance_id,
               e.id as event_id,
               e.guild_id,
               e.title,
               r.channel_id,
               r.content,
               r.webhook_delivery_id,
               r.message_id,
               r.job_id,
               r.remind_at,
               r.status,
               r.created_at,
               r.updated_at
        from event_reminders r
        join event_instances i on i.id = r.event_instance_id
        join events e on e.id = i.event_id
        where r.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get event reminder")?;

    Ok(reminder)
}

pub async fn create_event_reminder(
    pool: &PgPool,
    new_reminder: NewEventReminder<'_>,
) -> Result<(EventReminderRecord, JobRecord)> {
    ensure_guild(pool, new_reminder.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event reminder transaction")?;

    let reminder_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into event_reminders (
            event_instance_id,
            channel_id,
            content,
            remind_at,
            status
        )
        values ($1, $2, $3, $4, 'queued')
        returning id
        "#,
    )
    .bind(new_reminder.event_instance_id)
    .bind(new_reminder.channel_id)
    .bind(new_reminder.content)
    .bind(new_reminder.remind_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create event reminder")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, $3, 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(EVENT_REMINDER_DISPATCH_JOB_KIND)
    .bind(json!({
        "reminder_id": reminder_id.to_string(),
        "dry_run": new_reminder.dry_run,
        "actor_user_id": new_reminder.actor_user_id,
    }))
    .bind(new_reminder.remind_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue event reminder job")?;

    sqlx::query(
        r#"
        update event_reminders
        set job_id = $2,
            updated_at = now()
        where id = $1
        "#,
    )
    .bind(reminder_id)
    .bind(job.id)
    .execute(&mut *tx)
    .await
    .context("failed to link event reminder job")?;

    let reminder = select_event_reminder_for_update(&mut tx, reminder_id, false)
        .await?
        .context("event reminder disappeared after insert")?;

    audit_event_reminder(
        &mut tx,
        &reminder,
        new_reminder.actor_user_id,
        "events.reminder.create",
        Some(job.id),
        None,
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event reminder transaction")?;
    Ok((reminder, job))
}

async fn select_event_reminder_for_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    for_update: bool,
) -> Result<Option<EventReminderRecord>> {
    let query = if for_update {
        r#"
        select r.id,
               r.event_instance_id,
               e.id as event_id,
               e.guild_id,
               e.title,
               r.channel_id,
               r.content,
               r.webhook_delivery_id,
               r.message_id,
               r.job_id,
               r.remind_at,
               r.status,
               r.created_at,
               r.updated_at
        from event_reminders r
        join event_instances i on i.id = r.event_instance_id
        join events e on e.id = i.event_id
        where r.id = $1
        for update of r
        "#
    } else {
        r#"
        select r.id,
               r.event_instance_id,
               e.id as event_id,
               e.guild_id,
               e.title,
               r.channel_id,
               r.content,
               r.webhook_delivery_id,
               r.message_id,
               r.job_id,
               r.remind_at,
               r.status,
               r.created_at,
               r.updated_at
        from event_reminders r
        join event_instances i on i.id = r.event_instance_id
        join events e on e.id = i.event_id
        where r.id = $1
        "#
    };

    let reminder = sqlx::query_as::<_, EventReminderRecord>(query)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .context("failed to select event reminder")?;

    Ok(reminder)
}

pub async fn dispatch_event_reminder_delivery(
    pool: &PgPool,
    reminder_id: Uuid,
    source_job_id: Uuid,
    webhook_id: Option<Uuid>,
    dry_run: bool,
    request_metadata: Value,
    actor_user_id: Option<&str>,
) -> Result<Option<(EventReminderRecord, Uuid, JobRecord)>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event reminder dispatch transaction")?;

    let Some(reminder) = select_event_reminder_for_update(&mut tx, reminder_id, true).await? else {
        tx.rollback()
            .await
            .context("failed to rollback missing event reminder transaction")?;
        return Ok(None);
    };

    if reminder.job_id != Some(source_job_id)
        || !matches!(reminder.status.as_str(), "queued" | "dispatching")
    {
        tx.rollback()
            .await
            .context("failed to rollback skipped event reminder transaction")?;
        return Ok(None);
    }

    let channel_id = reminder
        .channel_id
        .as_deref()
        .context("event reminder channel_id is missing")?;
    let delivery_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into webhook_deliveries (
            webhook_id,
            guild_id,
            channel_id,
            module_key,
            idempotency_key,
            status,
            dry_run,
            request_metadata,
            response_metadata
        )
        values ($1, $2, $3, 'events', $4, 'queued', $5, $6, '{}'::jsonb)
        returning id
        "#,
    )
    .bind(webhook_id)
    .bind(&reminder.guild_id)
    .bind(channel_id)
    .bind(format!("event-reminder:{}", reminder.id))
    .bind(dry_run)
    .bind(request_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create event reminder delivery")?;

    let delivery_job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(WEBHOOK_DELIVERY_JOB_KIND)
    .bind(json!({ "delivery_id": delivery_id.to_string() }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue event reminder delivery job")?;

    let status = if dry_run {
        "dry_run_queued"
    } else {
        "delivery_queued"
    };
    sqlx::query(
        r#"
        update event_reminders
        set status = $2,
            webhook_delivery_id = $3,
            updated_at = now()
        where id = $1
        "#,
    )
    .bind(reminder.id)
    .bind(status)
    .bind(delivery_id)
    .execute(&mut *tx)
    .await
    .context("failed to update event reminder status")?;

    let updated = select_event_reminder_for_update(&mut tx, reminder.id, false)
        .await?
        .context("event reminder disappeared after dispatch")?;

    audit_event_reminder(
        &mut tx,
        &updated,
        actor_user_id,
        "events.reminder.dispatch",
        Some(delivery_job.id),
        Some(delivery_id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event reminder dispatch transaction")?;
    Ok(Some((updated, delivery_id, delivery_job)))
}

/// Standalone announcements have no parent series. A linked item must still
/// belong to an enabled series, including after a delivery has been queued.
pub async fn scheduled_series_active<'c>(
    executor: impl sqlx::PgExecutor<'c>,
    announcement_id: Uuid,
) -> Result<bool> {
    let enabled = sqlx::query_scalar::<_, bool>(
        "select s.enabled from event_series_occurrences o
         join event_series s on s.id=o.series_id
         where o.scheduled_announcement_id=$1 for share of s",
    )
    .bind(announcement_id)
    .fetch_all(executor)
    .await
    .context("failed to check scheduled announcement series")?;
    Ok(enabled.into_iter().all(|enabled| enabled))
}

pub async fn dispatch_scheduled_announcement_delivery(
    pool: &PgPool,
    announcement_id: Uuid,
    source_job_id: Uuid,
    webhook_id: Option<Uuid>,
    dry_run: bool,
    request_metadata: Value,
    actor_user_id: Option<&str>,
) -> Result<Option<(ScheduledAnnouncementRecord, Uuid, JobRecord)>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin scheduled announcement dispatch transaction")?;

    let announcement = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        select id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        from scheduled_announcements
        where id = $1
        for update
        "#,
    )
    .bind(announcement_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock scheduled announcement")?;

    let Some(announcement) = announcement else {
        tx.rollback()
            .await
            .context("failed to rollback missing scheduled announcement transaction")?;
        return Ok(None);
    };

    if announcement.job_id != Some(source_job_id)
        || !matches!(announcement.status.as_str(), "queued" | "dispatching")
    {
        tx.rollback()
            .await
            .context("failed to rollback skipped scheduled announcement transaction")?;
        return Ok(None);
    }

    if !scheduled_series_active(&mut *tx, announcement_id).await? {
        sqlx::query(
            "update scheduled_announcements set status='skipped', updated_at=now() where id=$1",
        )
        .bind(announcement_id)
        .execute(&mut *tx)
        .await?;
        audit_scheduled_announcement(
            &mut tx,
            &announcement,
            actor_user_id,
            "scheduled_announcement.series_paused",
            None,
            None,
        )
        .await?;
        tx.commit().await?;
        return Ok(None);
    }

    let delivery_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into webhook_deliveries (
            webhook_id,
            guild_id,
            channel_id,
            module_key,
            idempotency_key,
            status,
            dry_run,
            request_metadata,
            response_metadata
        )
        values ($1, $2, $3, 'scheduled_announcements', $4, 'queued', $5, $6, '{}'::jsonb)
        returning id
        "#,
    )
    .bind(webhook_id)
    .bind(&announcement.guild_id)
    .bind(&announcement.channel_id)
    .bind(format!("scheduled-announcement:{}", announcement.id))
    .bind(dry_run)
    .bind(request_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create scheduled announcement delivery")?;

    let delivery_job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(WEBHOOK_DELIVERY_JOB_KIND)
    .bind(json!({ "delivery_id": delivery_id.to_string() }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue scheduled announcement delivery job")?;

    let status = if dry_run {
        "dry_run_queued"
    } else {
        "delivery_queued"
    };
    let updated = sqlx::query_as::<_, ScheduledAnnouncementRecord>(
        r#"
        update scheduled_announcements
        set status = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, content, scheduled_for, status, job_id, created_at, updated_at
        "#,
    )
    .bind(announcement.id)
    .bind(status)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update scheduled announcement status")?;

    audit_scheduled_announcement(
        &mut tx,
        &updated,
        actor_user_id,
        "scheduled_announcement.dispatch",
        Some(delivery_job.id),
        Some(delivery_id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit scheduled announcement dispatch transaction")?;
    Ok(Some((updated, delivery_id, delivery_job)))
}

pub async fn mark_job_succeeded(pool: &PgPool, job: &ClaimedJob) -> Result<JobRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin job success transaction")?;

    sqlx::query(
        r#"
        insert into job_attempts (job_id, attempt_no, status, finished_at)
        values ($1, $2, 'succeeded', now())
        "#,
    )
    .bind(job.id)
    .bind(job.attempts)
    .execute(&mut *tx)
    .await
    .context("failed to insert job success attempt")?;

    let record = sqlx::query_as::<_, JobRecord>(
        r#"
        update jobs
        set status = 'succeeded',
            locked_by = null,
            locked_at = null,
            last_error = null,
            updated_at = now()
        where id = $1
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to mark job succeeded")?;

    tx.commit()
        .await
        .context("failed to commit job success transaction")?;
    Ok(record)
}

pub async fn mark_job_failed(pool: &PgPool, job: &ClaimedJob, error: &str) -> Result<JobRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin job failure transaction")?;
    let final_status = if job.attempts >= job.max_attempts {
        "dead"
    } else {
        "queued"
    };
    let retry_delay_seconds = i64::from(job.attempts.clamp(1, 10)) * 30;
    let next_run_at = if final_status == "queued" {
        Utc::now() + chrono::Duration::seconds(retry_delay_seconds)
    } else {
        job.run_at
    };

    sqlx::query(
        r#"
        insert into job_attempts (job_id, attempt_no, status, error, finished_at)
        values ($1, $2, $3, $4, now())
        "#,
    )
    .bind(job.id)
    .bind(job.attempts)
    .bind(final_status)
    .bind(error)
    .execute(&mut *tx)
    .await
    .context("failed to insert job failure attempt")?;

    let record = sqlx::query_as::<_, JobRecord>(
        r#"
        update jobs
        set status = $2,
            locked_by = null,
            locked_at = null,
            last_error = $3,
            run_at = $4,
            updated_at = now()
        where id = $1
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(job.id)
    .bind(final_status)
    .bind(error)
    .bind(next_run_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to mark job failed")?;

    tx.commit()
        .await
        .context("failed to commit job failure transaction")?;
    Ok(record)
}

pub async fn ensure_guild(pool: &PgPool, guild_id: &str) -> Result<()> {
    sqlx::query(
        r#"
        insert into guilds (guild_id, is_allowed)
        values ($1, true)
        on conflict (guild_id) do update
        set last_seen_at = now(),
            updated_at = now()
        "#,
    )
    .bind(guild_id)
    .execute(pool)
    .await
    .context("failed to ensure guild row")?;

    Ok(())
}

pub async fn list_discord_guilds_cache(pool: &PgPool) -> Result<Vec<DiscordGuildCacheRecord>> {
    let guilds = sqlx::query_as::<_, DiscordGuildCacheRecord>(
        r#"
        select guild_id, name, icon_hash, is_allowed, first_seen_at, last_seen_at, created_at, updated_at
        from guilds
        order by coalesce(name, guild_id), guild_id
        "#,
    )
    .fetch_all(pool)
    .await
    .context("failed to list Discord guild cache")?;

    Ok(guilds)
}

pub async fn list_non_snowflake_guild_ids(pool: &PgPool) -> Result<Vec<String>> {
    let guild_ids = sqlx::query_scalar::<_, String>(
        r#"
        select guild_id
        from guilds
        where guild_id !~ '^[0-9]{5,25}$'
        order by guild_id
        "#,
    )
    .fetch_all(pool)
    .await
    .context("failed to list non-snowflake guild ids")?;

    Ok(guild_ids)
}

pub async fn prune_non_snowflake_guilds(
    pool: &PgPool,
    actor_user_id: Option<&str>,
) -> Result<Vec<String>> {
    let guild_ids = list_non_snowflake_guild_ids(pool).await?;
    if guild_ids.is_empty() {
        return Ok(guild_ids);
    }

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin stale guild prune transaction")?;

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        select guild_id,
               $1,
               'discord',
               'discord.guild.prune_stale',
               'guild',
               guild_id,
               jsonb_build_object('reason', 'non_snowflake_guild_id')
        from guilds
        where guild_id !~ '^[0-9]{5,25}$'
        "#,
    )
    .bind(actor_user_id)
    .execute(&mut *tx)
    .await
    .context("failed to audit stale guild prune")?;

    sqlx::query(
        r#"
        delete from guilds
        where guild_id !~ '^[0-9]{5,25}$'
        "#,
    )
    .execute(&mut *tx)
    .await
    .context("failed to prune stale guilds")?;

    tx.commit()
        .await
        .context("failed to commit stale guild prune transaction")?;

    Ok(guild_ids)
}

pub async fn upsert_discord_guild_cache(
    pool: &PgPool,
    guild: DiscordGuildCacheUpsert<'_>,
) -> Result<DiscordGuildCacheRecord> {
    let record = sqlx::query_as::<_, DiscordGuildCacheRecord>(
        r#"
        insert into guilds (guild_id, name, icon_hash, is_allowed)
        values ($1, $2, $3, true)
        on conflict (guild_id) do update
        set name = coalesce(excluded.name, guilds.name),
            icon_hash = excluded.icon_hash,
            last_seen_at = now(),
            updated_at = now()
        returning guild_id, name, icon_hash, is_allowed, first_seen_at, last_seen_at, created_at, updated_at
        "#,
    )
    .bind(guild.guild_id)
    .bind(guild.name)
    .bind(guild.icon_hash)
    .fetch_one(pool)
    .await
    .context("failed to upsert Discord guild cache")?;

    Ok(record)
}

pub async fn list_discord_roles_cache(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<DiscordRoleCacheRecord>> {
    let roles = sqlx::query_as::<_, DiscordRoleCacheRecord>(
        r#"
        select guild_id, role_id, name, position, permissions, is_deleted, created_at, updated_at
        from roles_cache
        where guild_id = $1
          and is_deleted = false
        order by position desc nulls last, name asc nulls last, role_id asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list Discord role cache")?;

    Ok(roles)
}

pub async fn sync_discord_roles_cache(
    pool: &PgPool,
    guild: DiscordGuildCacheUpsert<'_>,
    roles: &[DiscordRoleCacheUpsert<'_>],
    actor_user_id: Option<&str>,
) -> Result<Vec<DiscordRoleCacheRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin Discord role sync transaction")?;

    sqlx::query(
        r#"
        insert into guilds (guild_id, name, icon_hash, is_allowed)
        values ($1, $2, $3, true)
        on conflict (guild_id) do update
        set name = coalesce(excluded.name, guilds.name),
            icon_hash = excluded.icon_hash,
            last_seen_at = now(),
            updated_at = now()
        "#,
    )
    .bind(guild.guild_id)
    .bind(guild.name)
    .bind(guild.icon_hash)
    .execute(&mut *tx)
    .await
    .context("failed to upsert Discord guild during role sync")?;

    sqlx::query(
        r#"
        update roles_cache
        set is_deleted = true,
            updated_at = now()
        where guild_id = $1
        "#,
    )
    .bind(guild.guild_id)
    .execute(&mut *tx)
    .await
    .context("failed to mark old role cache rows deleted")?;

    for role in roles {
        sqlx::query(
            r#"
            insert into roles_cache (
                guild_id,
                role_id,
                name,
                position,
                permissions,
                is_deleted
            )
            values ($1, $2, $3, $4, $5, false)
            on conflict (guild_id, role_id) do update
            set name = excluded.name,
                position = excluded.position,
                permissions = excluded.permissions,
                is_deleted = false,
                updated_at = now()
            "#,
        )
        .bind(role.guild_id)
        .bind(role.role_id)
        .bind(role.name)
        .bind(role.position)
        .bind(role.permissions)
        .execute(&mut *tx)
        .await
        .context("failed to upsert Discord role cache row")?;
    }

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'discord', 'discord.roles.sync', 'guild', $1, jsonb_build_object('role_count', $3))
        "#,
    )
    .bind(guild.guild_id)
    .bind(actor_user_id)
    .bind(roles.len() as i64)
    .execute(&mut *tx)
    .await
    .context("failed to audit Discord role sync")?;

    tx.commit()
        .await
        .context("failed to commit Discord role sync transaction")?;

    list_discord_roles_cache(pool, guild.guild_id).await
}

pub async fn sync_discord_channels_cache(
    pool: &PgPool,
    guild: DiscordGuildCacheUpsert<'_>,
    channels: &[DiscordChannelCacheUpsert<'_>],
    actor_user_id: Option<&str>,
) -> Result<Vec<DiscordChannelCacheRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin Discord channel sync transaction")?;

    sqlx::query(
        r#"
        insert into guilds (guild_id, name, icon_hash, is_allowed)
        values ($1, $2, $3, true)
        on conflict (guild_id) do update
        set name = coalesce(excluded.name, guilds.name),
            icon_hash = excluded.icon_hash,
            last_seen_at = now(),
            updated_at = now()
        "#,
    )
    .bind(guild.guild_id)
    .bind(guild.name)
    .bind(guild.icon_hash)
    .execute(&mut *tx)
    .await
    .context("failed to upsert Discord guild during channel sync")?;

    sqlx::query(
        r#"
        update channels_cache
        set is_deleted = true,
            updated_at = now()
        where guild_id = $1
        "#,
    )
    .bind(guild.guild_id)
    .execute(&mut *tx)
    .await
    .context("failed to mark old channel cache rows deleted")?;

    for channel in channels {
        sqlx::query(
            r#"
            insert into channels_cache (
                guild_id,
                channel_id,
                parent_channel_id,
                name,
                kind,
                position,
                nsfw,
                permission_summary_json,
                bot_can_view,
                bot_can_send_messages,
                bot_can_manage_messages,
                bot_can_read_message_history,
                bot_can_manage_webhooks,
                bot_can_add_reactions,
                bot_can_embed_links,
                bot_can_attach_files,
                bot_can_use_external_emojis,
                webhook_exists,
                webhook_healthy,
                last_synced_at,
                last_error,
                is_deleted
            )
            values (
                $1, $2, $3, $4, $5, $6, $7, $8,
                $9, $10, $11, $12, $13, $14, $15, $16, $17,
                exists(select 1 from webhooks where guild_id = $1 and channel_id = $2),
                exists(select 1 from webhooks where guild_id = $1 and channel_id = $2 and status = 'active'),
                now(),
                $18,
                false
            )
            on conflict (guild_id, channel_id) do update
            set parent_channel_id = excluded.parent_channel_id,
                name = excluded.name,
                kind = excluded.kind,
                position = excluded.position,
                nsfw = excluded.nsfw,
                permission_summary_json = excluded.permission_summary_json,
                bot_can_view = excluded.bot_can_view,
                bot_can_send_messages = excluded.bot_can_send_messages,
                bot_can_manage_messages = excluded.bot_can_manage_messages,
                bot_can_read_message_history = excluded.bot_can_read_message_history,
                bot_can_manage_webhooks = excluded.bot_can_manage_webhooks,
                bot_can_add_reactions = excluded.bot_can_add_reactions,
                bot_can_embed_links = excluded.bot_can_embed_links,
                bot_can_attach_files = excluded.bot_can_attach_files,
                bot_can_use_external_emojis = excluded.bot_can_use_external_emojis,
                webhook_exists = excluded.webhook_exists,
                webhook_healthy = excluded.webhook_healthy,
                last_synced_at = excluded.last_synced_at,
                last_error = excluded.last_error,
                is_deleted = false,
                updated_at = now()
            "#,
        )
        .bind(channel.guild_id)
        .bind(channel.channel_id)
        .bind(channel.parent_channel_id)
        .bind(channel.name)
        .bind(channel.kind)
        .bind(channel.position)
        .bind(channel.nsfw)
        .bind(channel.permission_summary_json.clone())
        .bind(channel.bot_can_view)
        .bind(channel.bot_can_send_messages)
        .bind(channel.bot_can_manage_messages)
        .bind(channel.bot_can_read_message_history)
        .bind(channel.bot_can_manage_webhooks)
        .bind(channel.bot_can_add_reactions)
        .bind(channel.bot_can_embed_links)
        .bind(channel.bot_can_attach_files)
        .bind(channel.bot_can_use_external_emojis)
        .bind(channel.last_error)
        .execute(&mut *tx)
        .await
        .context("failed to upsert Discord channel cache row")?;
    }

    refresh_channel_translation_summary_in_tx(&mut tx, guild.guild_id).await?;

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'discord', 'discord.channels.sync', 'guild', $1, jsonb_build_object('channel_count', $3))
        "#,
    )
    .bind(guild.guild_id)
    .bind(actor_user_id)
    .bind(channels.len() as i64)
    .execute(&mut *tx)
    .await
    .context("failed to audit Discord channel sync")?;

    tx.commit()
        .await
        .context("failed to commit Discord channel sync transaction")?;

    list_discord_channels_cache(pool, guild.guild_id).await
}

pub async fn list_discord_channels_cache(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<DiscordChannelCacheRecord>> {
    let channels = sqlx::query_as::<_, DiscordChannelCacheRecord>(
        r#"
        select guild_id, channel_id, parent_channel_id, name, kind, position, nsfw,
               permission_summary_json, bot_can_view, bot_can_send_messages, bot_can_manage_messages,
               bot_can_read_message_history, bot_can_manage_webhooks, bot_can_add_reactions,
               bot_can_embed_links, bot_can_attach_files, bot_can_use_external_emojis,
               webhook_exists, webhook_healthy, translation_language_code, translation_enabled,
               translation_mesh_count, single_route_count, last_synced_at, last_error,
               created_at, updated_at
        from channels_cache
        where guild_id = $1 and is_deleted = false
        order by coalesce(parent_channel_id, ''), position nulls last, coalesce(name, channel_id), channel_id
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list Discord channel cache")?;

    Ok(channels)
}

pub async fn get_discord_channel_cache(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
) -> Result<Option<DiscordChannelCacheRecord>> {
    let channel = sqlx::query_as::<_, DiscordChannelCacheRecord>(
        r#"
        select guild_id, channel_id, parent_channel_id, name, kind, position, nsfw,
               permission_summary_json, bot_can_view, bot_can_send_messages, bot_can_manage_messages,
               bot_can_read_message_history, bot_can_manage_webhooks, bot_can_add_reactions,
               bot_can_embed_links, bot_can_attach_files, bot_can_use_external_emojis,
               webhook_exists, webhook_healthy, translation_language_code, translation_enabled,
               translation_mesh_count, single_route_count, last_synced_at, last_error,
               created_at, updated_at
        from channels_cache
        where guild_id = $1 and channel_id = $2 and is_deleted = false
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .fetch_optional(pool)
    .await
    .context("failed to get Discord channel cache")?;

    Ok(channel)
}

pub async fn guild_is_allowed(pool: &PgPool, guild_id: &str) -> Result<bool> {
    sqlx::query_scalar("select exists (select 1 from guilds where guild_id = $1 and is_allowed)")
        .bind(guild_id)
        .fetch_one(pool)
        .await
        .context("failed to check guild setting")
}

/// An explicit disable takes precedence over existing configured routes or links.
/// Guilds without a module override continue to use their own route settings.
pub async fn guild_allows_module(pool: &PgPool, guild_id: &str, module_key: &str) -> Result<bool> {
    sqlx::query_scalar(
        r#"
        select exists (
            select 1 from guilds g
            left join modules m on m.guild_id = g.guild_id and m.module_key = $2
            where g.guild_id = $1 and g.is_allowed and coalesce(m.enabled, true)
        )
        "#,
    )
    .bind(guild_id)
    .bind(module_key)
    .fetch_one(pool)
    .await
    .context("failed to check guild and module settings")
}

/// Register missing modules for automation setup. Unlike an explicit toggle,
/// setup must never overwrite a concurrent disable or leave half a setup.
pub async fn ensure_automation_modules(
    pool: &PgPool,
    guild_id: &str,
    keys: &[&str],
    actor_user_id: Option<&str>,
) -> Result<()> {
    let mut tx = pool.begin().await?;
    let allowed: Option<bool> =
        sqlx::query_scalar("select is_allowed from guilds where guild_id = $1 for share")
            .bind(guild_id)
            .fetch_optional(&mut *tx)
            .await?;
    if allowed != Some(true) {
        bail!("Server is disabled");
    }
    sqlx::query(
        r#"
        with registered as (
            insert into modules (guild_id, module_key, enabled, last_action_at)
            select $1, requested.key, true, now() from unnest($2::text[]) as requested(key)
            order by requested.key
            on conflict (guild_id, module_key) do nothing
            returning guild_id, module_key
        )
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        select guild_id, $3, module_key, 'module.enable', 'module', module_key, '{"enabled":true}'::jsonb
        from registered
        "#,
    )
    .bind(guild_id)
    .bind(keys)
    .bind(actor_user_id)
    .execute(&mut *tx)
    .await
    .context("failed to register automation modules")?;
    if let Some(key) = sqlx::query_scalar::<_, String>(
        "select module_key from modules where guild_id = $1 and module_key = any($2)
            and not enabled limit 1",
    )
    .bind(guild_id)
    .bind(keys)
    .fetch_optional(&mut *tx)
    .await?
    {
        bail!("Server or {key} module is disabled");
    }
    tx.commit().await?;
    Ok(())
}

pub async fn list_modules(pool: &PgPool, guild_id: &str) -> Result<Vec<ModuleRecord>> {
    let modules = sqlx::query_as::<_, ModuleRecord>(
        r#"
        select guild_id, module_key, enabled, write_mode, last_action_at, last_error
        from modules
        where guild_id = $1
        order by module_key asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list modules")?;

    Ok(modules)
}

pub async fn set_module_enabled(
    pool: &PgPool,
    guild_id: &str,
    module_key: &str,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<ModuleRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin module transaction")?;
    let record = sqlx::query_as::<_, ModuleRecord>(
        r#"
        insert into modules (guild_id, module_key, enabled, last_action_at)
        values ($1, $2, $3, now())
        on conflict (guild_id, module_key) do update
        set enabled = excluded.enabled,
            last_action_at = now(),
            updated_at = now()
        returning guild_id, module_key, enabled, write_mode, last_action_at, last_error
        "#,
    )
    .bind(guild_id)
    .bind(module_key)
    .bind(enabled)
    .fetch_one(&mut *tx)
    .await
    .context("failed to upsert module state")?;

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, $3, $4, 'module', $3, jsonb_build_object('enabled', $5))
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(module_key)
    .bind(if enabled {
        "module.enable"
    } else {
        "module.disable"
    })
    .bind(enabled)
    .execute(&mut *tx)
    .await
    .context("failed to audit module toggle")?;

    tx.commit()
        .await
        .context("failed to commit module transaction")?;
    Ok(record)
}

/// A dashboard list never needs actor identifiers, targets, or raw setting values.
pub async fn list_recent_audit_summary(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<AuditLogSummary>> {
    sqlx::query_as::<_, AuditLogSummary>(
        r#"
        select id, guild_id, module_key, action, created_at
        from audit_log
        where ($1::text is null or guild_id = $1)
        order by created_at desc, id desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(limit.clamp(1, 200))
    .fetch_all(pool)
    .await
    .context("failed to list audit summary")
}

pub async fn list_recent_audit_log(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<AuditLogRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let rows = sqlx::query_as::<_, AuditLogRecord>(
        r#"
        select id, guild_id, actor_user_id, module_key, action, target_type, target_id, metadata, created_at, updated_at
        from audit_log
        where ($1::text is null or guild_id = $1)
        order by created_at desc, id desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list audit log")?;

    Ok(rows)
}

pub async fn get_guild_setting(
    pool: &PgPool,
    guild_id: &str,
    setting_key: &str,
) -> Result<Option<GuildSettingRecord>> {
    let record = sqlx::query_as::<_, GuildSettingRecord>(
        r#"
        select guild_id, setting_key, value, created_at, updated_at
        from settings
        where guild_id = $1 and setting_key = $2
        "#,
    )
    .bind(guild_id)
    .bind(setting_key)
    .fetch_optional(pool)
    .await
    .context("failed to get guild setting")?;

    Ok(record)
}

pub async fn set_guild_setting(
    pool: &PgPool,
    guild_id: &str,
    setting_key: &str,
    value: Value,
    actor_user_id: Option<&str>,
) -> Result<GuildSettingRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin setting transaction")?;
    let record = sqlx::query_as::<_, GuildSettingRecord>(
        r#"
        insert into settings (guild_id, setting_key, value)
        values ($1, $2, $3)
        on conflict (guild_id, setting_key) do update
        set value = excluded.value,
            updated_at = now()
        returning guild_id, setting_key, value, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(setting_key)
    .bind(value.clone())
    .fetch_one(&mut *tx)
    .await
    .context("failed to upsert guild setting")?;

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'settings', 'settings.upsert', 'setting', $3, jsonb_build_object('setting_key', $3, 'value', $4))
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(setting_key)
    .bind(value)
    .execute(&mut *tx)
    .await
    .context("failed to audit guild setting")?;

    tx.commit()
        .await
        .context("failed to commit setting transaction")?;
    Ok(record)
}

pub async fn list_webhooks(pool: &PgPool, guild_id: &str) -> Result<Vec<WebhookRecord>> {
    let webhooks = sqlx::query_as::<_, WebhookRecord>(
        r#"
        select id, guild_id, channel_id, name, avatar_url, discord_webhook_id, status, last_checked_at, last_error
        from webhooks
        where guild_id = $1
        order by channel_id asc, name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list webhooks")?;

    Ok(webhooks)
}

pub async fn create_webhook(
    pool: &PgPool,
    new_webhook: NewWebhookRecord<'_>,
) -> Result<WebhookRecord> {
    ensure_guild(pool, new_webhook.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin webhook transaction")?;
    let webhook = sqlx::query_as::<_, WebhookRecord>(
        r#"
        insert into webhooks (
            guild_id,
            channel_id,
            name,
            avatar_url,
            discord_webhook_id,
            token_ciphertext,
            status
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, guild_id, channel_id, name, avatar_url, discord_webhook_id, status, last_checked_at, last_error
        "#,
    )
    .bind(new_webhook.guild_id)
    .bind(new_webhook.channel_id)
    .bind(new_webhook.name)
    .bind(new_webhook.avatar_url)
    .bind(new_webhook.discord_webhook_id)
    .bind(new_webhook.token_ciphertext)
    .bind(new_webhook.status)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create webhook record")?;

    audit_webhook(
        &mut tx,
        &webhook,
        new_webhook.actor_user_id,
        "webhook.create",
    )
    .await?;
    refresh_channel_webhook_summary_in_tx(&mut tx, new_webhook.guild_id, new_webhook.channel_id)
        .await?;

    tx.commit()
        .await
        .context("failed to commit webhook transaction")?;
    Ok(webhook)
}

pub async fn get_webhook_private(pool: &PgPool, id: Uuid) -> Result<Option<WebhookPrivateRecord>> {
    let webhook = sqlx::query_as::<_, WebhookPrivateRecord>(
        r#"
        select id, guild_id, channel_id, name, avatar_url, discord_webhook_id, token_ciphertext,
               owned_by_tjarvis, recreate_allowed, status, last_checked_at, last_error
        from webhooks
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get webhook")?;

    Ok(webhook)
}

pub async fn get_active_webhook_for_channel(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
) -> Result<Option<WebhookRecord>> {
    get_matching_active_webhook(pool, guild_id, channel_id, None).await
}

pub async fn get_matching_active_webhook(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    webhook_id: Option<Uuid>,
) -> Result<Option<WebhookRecord>> {
    let webhook = sqlx::query_as::<_, WebhookRecord>(
        r#"
        select id, guild_id, channel_id, name, avatar_url, discord_webhook_id, status, last_checked_at, last_error
        from webhooks
        where guild_id = $1
          and channel_id = $2
          and status = 'active'
          and ($3::uuid is null or id = $3)
        order by updated_at desc, created_at desc
        limit 1
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(webhook_id)
    .fetch_optional(pool)
    .await
    .context("failed to get active webhook for channel")?;

    Ok(webhook)
}

pub async fn get_latest_webhook_for_channel(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
) -> Result<Option<WebhookRecord>> {
    let webhook = sqlx::query_as::<_, WebhookRecord>(
        r#"
        select id, guild_id, channel_id, name, avatar_url, discord_webhook_id, status, last_checked_at, last_error
        from webhooks
        where guild_id = $1
          and channel_id = $2
        order by updated_at desc, created_at desc
        limit 1
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .fetch_optional(pool)
    .await
    .context("failed to get latest webhook for channel")?;

    Ok(webhook)
}

pub async fn update_webhook_identity(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    avatar_url: Option<&str>,
    status: &str,
    actor_user_id: Option<&str>,
) -> Result<Option<WebhookRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin webhook update transaction")?;
    let webhook = sqlx::query_as::<_, WebhookRecord>(
        r#"
        update webhooks
        set name = $2,
            avatar_url = $3,
            status = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, name, avatar_url, discord_webhook_id, status, last_checked_at, last_error
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(avatar_url)
    .bind(status)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update webhook identity")?;

    if let Some(webhook) = webhook.as_ref() {
        audit_webhook(&mut tx, webhook, actor_user_id, "webhook.update").await?;
        refresh_channel_webhook_summary_for_webhook_in_tx(&mut tx, webhook.id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit webhook update transaction")?;
    Ok(webhook)
}

pub async fn record_webhook_health_check(
    pool: &PgPool,
    webhook_id: Uuid,
    status: &str,
    latency_ms: Option<i32>,
    error: Option<&str>,
) -> Result<()> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin webhook health transaction")?;

    // A skipped check is historical only. A disable that happened while a
    // real check was in flight must also take precedence over its result.
    let updated = sqlx::query(
        r#"
        update webhooks
        set status = $2,
            last_checked_at = now(),
            last_error = $3,
            updated_at = now()
        where id = $1 and status <> 'disabled' and $2 <> 'dry_run'
        "#,
    )
    .bind(webhook_id)
    .bind(status)
    .bind(error)
    .execute(&mut *tx)
    .await
    .context("failed to update webhook health status")?;

    sqlx::query(
        r#"
        insert into webhook_health_checks (webhook_id, status, latency_ms, error)
        values ($1, $2, $3, $4)
        "#,
    )
    .bind(webhook_id)
    .bind(status)
    .bind(latency_ms)
    .bind(error)
    .execute(&mut *tx)
    .await
    .context("failed to record webhook health check")?;

    if updated.rows_affected() > 0 {
        refresh_channel_webhook_summary_for_webhook_in_tx(&mut tx, webhook_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit webhook health transaction")?;
    Ok(())
}

async fn refresh_channel_webhook_summary_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    channel_id: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        update channels_cache
        set webhook_exists = exists(
                select 1 from webhooks
                where guild_id = $1 and channel_id = $2
            ),
            webhook_healthy = exists(
                select 1 from webhooks
                where guild_id = $1 and channel_id = $2 and status = 'active'
            ),
            updated_at = now()
        where guild_id = $1 and channel_id = $2
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .execute(&mut **tx)
    .await
    .context("failed to refresh channel webhook summary")?;

    Ok(())
}

async fn refresh_channel_webhook_summary_for_webhook_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    webhook_id: Uuid,
) -> Result<()> {
    sqlx::query(
        r#"
        update channels_cache c
        set webhook_exists = exists(
                select 1 from webhooks
                where guild_id = w.guild_id and channel_id = w.channel_id
            ),
            webhook_healthy = exists(
                select 1 from webhooks
                where guild_id = w.guild_id and channel_id = w.channel_id and status = 'active'
            ),
            updated_at = now()
        from webhooks w
        where w.id = $1
          and c.guild_id = w.guild_id
          and c.channel_id = w.channel_id
        "#,
    )
    .bind(webhook_id)
    .execute(&mut **tx)
    .await
    .context("failed to refresh channel webhook summary for webhook")?;

    Ok(())
}

pub async fn record_webhook_delivery(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    module_key: &str,
    dry_run: bool,
    status: &str,
    request_metadata: Value,
) -> Result<Uuid> {
    record_webhook_delivery_event(
        pool,
        WebhookDeliveryDraft {
            webhook_id: None,
            guild_id,
            channel_id,
            module_key,
            idempotency_key: None,
            status,
            dry_run,
            discord_message_id: None,
            request_metadata,
            response_metadata: Value::Object(Default::default()),
            error: None,
        },
    )
    .await
}

pub async fn record_webhook_delivery_event(
    pool: &PgPool,
    draft: WebhookDeliveryDraft<'_>,
) -> Result<Uuid> {
    ensure_guild(pool, draft.guild_id).await?;
    insert_webhook_delivery(pool, draft).await
}

async fn insert_webhook_delivery<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    draft: WebhookDeliveryDraft<'_>,
) -> Result<Uuid> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into webhook_deliveries (
            webhook_id,
            guild_id,
            channel_id,
            module_key,
            idempotency_key,
            status,
            dry_run,
            discord_message_id,
            request_metadata,
            response_metadata,
            error
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        returning id
        "#,
    )
    .bind(draft.webhook_id)
    .bind(draft.guild_id)
    .bind(draft.channel_id)
    .bind(draft.module_key)
    .bind(draft.idempotency_key)
    .bind(draft.status)
    .bind(draft.dry_run)
    .bind(draft.discord_message_id)
    .bind(draft.request_metadata)
    .bind(draft.response_metadata)
    .bind(draft.error)
    .fetch_one(pool)
    .await
    .context("failed to record webhook delivery")?;

    Ok(id)
}

pub async fn list_webhook_deliveries(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<WebhookDeliveryRecord>> {
    list_module_webhook_deliveries(pool, guild_id, None, limit).await
}

pub async fn list_module_webhook_deliveries(
    pool: &PgPool,
    guild_id: Option<&str>,
    module_key: Option<&str>,
    limit: i64,
) -> Result<Vec<WebhookDeliveryRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let deliveries = sqlx::query_as::<_, WebhookDeliveryRecord>(
        r#"
        select id, webhook_id, guild_id, channel_id, module_key, idempotency_key,
               status, dry_run, discord_message_id, request_metadata, response_metadata,
               error, created_at, updated_at
        from webhook_deliveries
        where ($1::text is null or guild_id = $1)
          and ($2::text is null or module_key = $2)
        order by created_at desc, id desc
        limit $3
        "#,
    )
    .bind(guild_id)
    .bind(module_key)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list webhook deliveries")?;

    Ok(deliveries)
}

pub async fn get_webhook_delivery(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WebhookDeliveryRecord>> {
    Ok(get_webhook_delivery_private(pool, id)
        .await?
        .map(WebhookDeliveryRecord::from))
}

pub async fn get_webhook_delivery_private(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WebhookDeliveryPrivateRecord>> {
    let delivery = sqlx::query_as::<_, WebhookDeliveryPrivateRecord>(
        r#"
        select d.id,
               d.webhook_id,
               d.guild_id,
               d.channel_id,
               d.module_key,
               d.idempotency_key,
               d.status,
               d.dry_run,
               d.discord_message_id,
               d.request_metadata,
               d.response_metadata,
               d.error,
               d.created_at,
               d.updated_at,
               w.discord_webhook_id as webhook_discord_webhook_id,
               w.token_ciphertext as webhook_token_ciphertext,
               w.status as webhook_status
        from webhook_deliveries d
        left join webhooks w on w.id = d.webhook_id
                            and w.guild_id = d.guild_id
                            and w.channel_id = d.channel_id
        where d.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get webhook delivery")?;

    Ok(delivery)
}

/// Reserve a non-idempotent POST before sending. If the process loses its
/// acknowledgement, a later attempt must reconcile it instead of posting twice.
pub async fn begin_webhook_post(pool: &PgPool, id: Uuid, job: &ClaimedJob) -> Result<bool> {
    let result = sqlx::query(
        r#"
        update webhook_deliveries
        set status='sending', response_metadata=$3, updated_at=now()
        where id=$1 and not dry_run and (
            (status='queued' and (not response_metadata ? 'queued_job_id' or response_metadata->>'queued_job_id'=$2))
            or (status='failed' and response_metadata->>'job_id'=$2
                and response_metadata->>'terminal' is distinct from 'true')
        )
        "#,
    )
    .bind(id)
    .bind(job.id.to_string())
    .bind(json!({"job_id":job.id,"attempt":job.attempts,"operation":"send","started_at":Utc::now()}))
    .execute(pool).await.context("failed to reserve webhook POST")?;
    Ok(result.rows_affected() == 1)
}

pub async fn update_webhook_delivery_status(
    pool: &PgPool,
    id: Uuid,
    update: WebhookDeliveryStatusUpdate<'_>,
) -> Result<Option<WebhookDeliveryRecord>> {
    let delivery = sqlx::query_as::<_, WebhookDeliveryRecord>(
        r#"
        with receipt as (
            update webhook_deliveries
            set status = $2,
                dry_run = $3,
                discord_message_id = $4,
                response_metadata = $5,
                error = $6,
                updated_at = now()
            where id = $1
            returning id, webhook_id, guild_id, channel_id, module_key, idempotency_key,
                      status, dry_run, discord_message_id, request_metadata, response_metadata,
                      error, created_at, updated_at
        ), finalized as (
            update scheduled_announcements a
            set status = r.status, updated_at = now()
            from receipt r
            where r.module_key = 'scheduled_announcements'
              and r.status in ('sent','dry_run','blocked','failed')
              and a.status in ('delivery_queued','dry_run_queued','blocked','failed')
              and a.guild_id = r.guild_id and a.channel_id = r.channel_id
              and a.id::text = r.request_metadata->>'scheduled_announcement_id'
              and a.job_id::text = r.request_metadata->>'source_job_id'
              and r.idempotency_key = 'scheduled-announcement:' || a.id::text
        )
        select * from receipt
        "#,
    )
    .bind(id)
    .bind(update.status)
    .bind(update.dry_run)
    .bind(update.discord_message_id)
    .bind(update.response_metadata)
    .bind(update.error)
    .fetch_optional(pool)
    .await
    .context("failed to update webhook delivery status")?;

    Ok(delivery)
}

pub async fn enqueue_webhook_delivery_job(
    pool: &PgPool,
    delivery_id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<JobRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin webhook delivery enqueue transaction")?;
    let job = enqueue_webhook_delivery_job_in_tx(&mut tx, delivery_id, actor_user_id).await?;
    tx.commit()
        .await
        .context("failed to commit webhook delivery enqueue transaction")?;
    Ok(job)
}

async fn active_webhook_delivery_job(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    delivery_id: Uuid,
) -> Result<Option<JobRecord>> {
    sqlx::query_as::<_, JobRecord>(
        r#"
        select id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
               locked_by, locked_at, last_error, created_at, updated_at
        from jobs
        where job_kind = $1 and status in ('queued', 'running')
          and payload->>'delivery_id' = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(WEBHOOK_DELIVERY_JOB_KIND)
    .bind(delivery_id.to_string())
    .fetch_optional(&mut **tx)
    .await
    .context("failed to check for an active webhook job")
}

async fn enqueue_webhook_delivery_job_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    delivery_id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<JobRecord>> {
    let delivery = sqlx::query_as::<_, WebhookDeliveryRecord>(
        r#"
        select id, webhook_id, guild_id, channel_id, module_key, idempotency_key,
               status, dry_run, discord_message_id, request_metadata, response_metadata,
               error, created_at, updated_at
        from webhook_deliveries
        where id = $1
        for update
        "#,
    )
    .bind(delivery_id)
    .fetch_optional(&mut **tx)
    .await
    .context("failed to lock webhook delivery for enqueue")?;

    let Some(delivery) = delivery else {
        return Ok(None);
    };

    if delivery.status == "sent" {
        bail!("webhook delivery {delivery_id} has already been sent");
    }
    // Fresh receipts can already say 'queued'. The actual job is authoritative.
    if let Some(job) = active_webhook_delivery_job(tx, delivery_id).await? {
        return Ok(Some(job));
    }

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 20, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(WEBHOOK_DELIVERY_JOB_KIND)
    .bind(json!({ "delivery_id": delivery_id.to_string() }))
    .fetch_one(&mut **tx)
    .await
    .context("failed to enqueue webhook delivery job")?;

    let queue_metadata = json!({
        "queued_job_id": job.id.to_string(),
        "queued_by": actor_user_id,
        "queued_at": Utc::now(),
        "previous_status": delivery.status,
    });

    sqlx::query(
        r#"
        update webhook_deliveries
        set status = 'queued',
            response_metadata = response_metadata || $2,
            error = null,
            updated_at = now()
        where id = $1
        "#,
    )
    .bind(delivery_id)
    .bind(queue_metadata)
    .execute(&mut **tx)
    .await
    .context("failed to mark webhook delivery queued")?;

    audit_webhook_delivery(
        tx,
        &delivery,
        actor_user_id,
        "webhook_delivery.enqueue",
        Some(job.id),
    )
    .await?;

    Ok(Some(job))
}

pub async fn list_translation_routes(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<TranslationRouteRecord>> {
    let routes = sqlx::query_as::<_, TranslationRouteRecord>(
        r#"
        select id, guild_id, source_channel_id, target_channel_id, source_language,
               target_language, enabled, webhook_id, created_at, updated_at
        from translation_routes
        where guild_id = $1
        order by source_channel_id asc, target_channel_id asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list translation routes")?;

    Ok(routes)
}

pub async fn get_translation_route(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TranslationRouteRecord>> {
    let route = sqlx::query_as::<_, TranslationRouteRecord>(
        r#"
        select id, guild_id, source_channel_id, target_channel_id, source_language,
               target_language, enabled, webhook_id, created_at, updated_at
        from translation_routes
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get translation route")?;

    Ok(route)
}

pub async fn create_translation_route(
    pool: &PgPool,
    guild_id: &str,
    source_channel_id: &str,
    target_channel_id: &str,
    source_language: &str,
    target_language: &str,
    actor_user_id: Option<&str>,
) -> Result<TranslationRouteRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation route transaction")?;
    let route = sqlx::query_as::<_, TranslationRouteRecord>(
        r#"
        insert into translation_routes (
            guild_id,
            source_channel_id,
            target_channel_id,
            source_language,
            target_language,
            enabled
        )
        values ($1, $2, $3, $4, $5, false)
        returning id, guild_id, source_channel_id, target_channel_id, source_language,
                  target_language, enabled, webhook_id, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(source_channel_id)
    .bind(target_channel_id)
    .bind(source_language)
    .bind(target_language)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create translation route")?;

    audit_translation_route(&mut tx, &route, actor_user_id, "translation.route.create").await?;
    refresh_channel_translation_summary_in_tx(&mut tx, guild_id).await?;

    tx.commit()
        .await
        .context("failed to commit translation route transaction")?;
    Ok(route)
}

pub async fn set_translation_route_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationRouteRecord>> {
    set_translation_route_enabled_scoped(pool, None, id, enabled, actor_user_id).await
}

pub async fn set_translation_route_enabled_scoped(
    pool: &PgPool,
    guild_id: Option<&str>,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationRouteRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation route transaction")?;
    let route = sqlx::query_as::<_, TranslationRouteRecord>(
        r#"
        update translation_routes
        set enabled = $2,
            updated_at = now()
        where id = $1 and ($3::text is null or guild_id = $3)
        returning id, guild_id, source_channel_id, target_channel_id, source_language,
                  target_language, enabled, webhook_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .bind(guild_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update translation route")?;

    if let Some(route) = &route {
        audit_translation_route(
            &mut tx,
            route,
            actor_user_id,
            if enabled {
                "translation.route.enable"
            } else {
                "translation.route.disable"
            },
        )
        .await?;
        refresh_channel_translation_summary_in_tx(&mut tx, &route.guild_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit translation route transaction")?;
    Ok(route)
}

pub async fn delete_translation_route(
    pool: &PgPool,
    id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationRouteRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation route transaction")?;
    let route = sqlx::query_as::<_, TranslationRouteRecord>(
        r#"
        delete from translation_routes
        where id = $1
        returning id, guild_id, source_channel_id, target_channel_id, source_language,
                  target_language, enabled, webhook_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to delete translation route")?;

    if let Some(route) = &route {
        audit_translation_route(&mut tx, route, actor_user_id, "translation.route.delete").await?;
        refresh_channel_translation_summary_in_tx(&mut tx, &route.guild_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit translation route transaction")?;
    Ok(route)
}

pub async fn record_translation_route_test_delivery(
    pool: &PgPool,
    route: &TranslationRouteRecord,
    status: &str,
    dry_run: bool,
    error: Option<&str>,
) -> Result<Uuid> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into translation_deliveries (
            route_id,
            guild_id,
            source_channel_id,
            source_message_id,
            target_channel_id,
            source_language,
            target_language,
            status,
            dry_run,
            error
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        returning id
        "#,
    )
    .bind(route.id)
    .bind(&route.guild_id)
    .bind(&route.source_channel_id)
    .bind(format!("dry-run-test-{}", Utc::now().timestamp_millis()))
    .bind(&route.target_channel_id)
    .bind(&route.source_language)
    .bind(&route.target_language)
    .bind(status)
    .bind(dry_run)
    .bind(error)
    .fetch_one(pool)
    .await
    .context("failed to record translation test delivery")?;

    Ok(id)
}

pub async fn list_translation_groups(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<TranslationGroupRecord>> {
    let groups = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        select id, guild_id, name, enabled, created_at, updated_at
        from translation_groups
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list translation groups")?;

    Ok(groups)
}

pub async fn get_translation_group(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TranslationGroupRecord>> {
    let group = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        select id, guild_id, name, enabled, created_at, updated_at
        from translation_groups
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get translation group")?;

    Ok(group)
}

pub async fn list_translation_group_channels(
    pool: &PgPool,
    group_id: Uuid,
) -> Result<Vec<TranslationGroupChannelRecord>> {
    let channels = sqlx::query_as::<_, TranslationGroupChannelRecord>(
        r#"
        select group_id, channel_id, language, webhook_id, created_at, updated_at
        from translation_group_channels
        where group_id = $1
        order by language asc, channel_id asc
        "#,
    )
    .bind(group_id)
    .fetch_all(pool)
    .await
    .context("failed to list translation group channels")?;

    Ok(channels)
}

pub async fn create_translation_group(
    pool: &PgPool,
    guild_id: &str,
    name: &str,
    channels: &[NewTranslationGroupChannel],
    actor_user_id: Option<&str>,
) -> Result<TranslationGroupRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation group transaction")?;
    let group = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        insert into translation_groups (guild_id, name, enabled)
        values ($1, $2, false)
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(name)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create translation group")?;

    for channel in channels {
        sqlx::query(
            r#"
            insert into translation_group_channels (group_id, channel_id, language)
            values ($1, $2, $3)
            "#,
        )
        .bind(group.id)
        .bind(&channel.channel_id)
        .bind(&channel.language)
        .execute(&mut *tx)
        .await
        .context("failed to create translation group channel")?;
    }

    audit_translation_group(
        &mut tx,
        &group,
        actor_user_id,
        "translation.group.create",
        channels.len(),
    )
    .await?;
    refresh_channel_translation_summary_in_tx(&mut tx, guild_id).await?;

    tx.commit()
        .await
        .context("failed to commit translation group transaction")?;
    Ok(group)
}

pub async fn update_translation_group(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    channels: &[NewTranslationGroupChannel],
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationGroupRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation group transaction")?;
    let existing_webhooks = sqlx::query_as::<_, (String, Option<Uuid>)>(
        r#"
        select channel_id, webhook_id
        from translation_group_channels
        where group_id = $1
        "#,
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await
    .context("failed to list existing translation group webhooks")?
    .into_iter()
    .collect::<std::collections::HashMap<_, _>>();

    let group = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        update translation_groups
        set name = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(name)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update translation group")?;

    if let Some(group) = &group {
        sqlx::query(
            r#"
            delete from translation_group_channels
            where group_id = $1
            "#,
        )
        .bind(id)
        .execute(&mut *tx)
        .await
        .context("failed to replace translation group channels")?;

        for channel in channels {
            let webhook_id = existing_webhooks
                .get(&channel.channel_id)
                .copied()
                .flatten();
            sqlx::query(
                r#"
                insert into translation_group_channels (group_id, channel_id, language, webhook_id)
                values ($1, $2, $3, $4)
                "#,
            )
            .bind(group.id)
            .bind(&channel.channel_id)
            .bind(&channel.language)
            .bind(webhook_id)
            .execute(&mut *tx)
            .await
            .context("failed to update translation group channel")?;
        }

        audit_translation_group(
            &mut tx,
            group,
            actor_user_id,
            "translation.group.update",
            channels.len(),
        )
        .await?;
        refresh_channel_translation_summary_in_tx(&mut tx, &group.guild_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit translation group transaction")?;
    Ok(group)
}

pub async fn set_translation_group_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationGroupRecord>> {
    set_translation_group_enabled_scoped(pool, None, id, enabled, actor_user_id).await
}

pub async fn set_translation_group_enabled_scoped(
    pool: &PgPool,
    guild_id: Option<&str>,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationGroupRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation group transaction")?;
    let group = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        update translation_groups
        set enabled = $2,
            updated_at = now()
        where id = $1 and ($3::text is null or guild_id = $3)
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .bind(guild_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update translation group")?;

    if let Some(group) = &group {
        audit_translation_group(
            &mut tx,
            group,
            actor_user_id,
            if enabled {
                "translation.group.enable"
            } else {
                "translation.group.disable"
            },
            0,
        )
        .await?;
        refresh_channel_translation_summary_in_tx(&mut tx, &group.guild_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit translation group transaction")?;
    Ok(group)
}

pub async fn delete_translation_group(
    pool: &PgPool,
    id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationGroupRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation group transaction")?;
    let group = sqlx::query_as::<_, TranslationGroupRecord>(
        r#"
        delete from translation_groups
        where id = $1
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to delete translation group")?;

    if let Some(group) = &group {
        audit_translation_group(&mut tx, group, actor_user_id, "translation.group.delete", 0)
            .await?;
        refresh_channel_translation_summary_in_tx(&mut tx, &group.guild_id).await?;
    }

    tx.commit()
        .await
        .context("failed to commit translation group transaction")?;
    Ok(group)
}

pub async fn record_translation_group_test_delivery(
    pool: &PgPool,
    group: &TranslationGroupRecord,
    draft: &TranslationGroupDeliveryDraft,
) -> Result<Uuid> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into translation_deliveries (
            group_id,
            guild_id,
            source_channel_id,
            source_message_id,
            target_channel_id,
            source_language,
            target_language,
            status,
            dry_run
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        returning id
        "#,
    )
    .bind(group.id)
    .bind(&group.guild_id)
    .bind(&draft.source_channel_id)
    .bind(format!(
        "dry-run-group-test-{}",
        Utc::now().timestamp_millis()
    ))
    .bind(&draft.target_channel_id)
    .bind(&draft.source_language)
    .bind(&draft.target_language)
    .bind(&draft.status)
    .bind(draft.dry_run)
    .fetch_one(pool)
    .await
    .context("failed to record translation group test delivery")?;

    Ok(id)
}

pub async fn record_translation_fanout_delivery(
    pool: &PgPool,
    draft: TranslationFanoutDeliveryDraft<'_>,
) -> Result<Option<TranslationFanoutDeliveryRecord>> {
    ensure_guild(pool, draft.guild_id).await?;

    let delivery_status = if draft.dry_run {
        "dry_run_queued"
    } else {
        "queued"
    };
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation fanout transaction")?;
    // Serialize gateway replays for this target. The next statement sees any
    // receipt committed by the previous holder under PostgreSQL READ COMMITTED.
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(draft.idempotency_key)
        .execute(&mut *tx)
        .await
        .context("failed to lock translation fanout key")?;
    let Some(translation_delivery_id) = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into translation_deliveries (
            route_id,
            group_id,
            guild_id,
            source_channel_id,
            source_message_id,
            target_channel_id,
            source_language,
            target_language,
            status,
            dry_run
        )
        select $1, $2, $3, $4, $5, $6, $7, $8, $9, $10
        where not exists (
            select 1 from translation_deliveries
            where guild_id = $3 and source_channel_id = $4 and source_message_id = $5
              and target_channel_id = $6 and target_language = $8
        )
        returning id
        "#,
    )
    .bind(draft.route_id)
    .bind(draft.group_id)
    .bind(draft.guild_id)
    .bind(draft.source_channel_id)
    .bind(draft.source_message_id)
    .bind(draft.target_channel_id)
    .bind(draft.source_language)
    .bind(draft.target_language)
    .bind(delivery_status)
    .bind(draft.dry_run)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to record translation fanout delivery")?
    else {
        tx.rollback().await?;
        return Ok(None);
    };

    let webhook_delivery_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into webhook_deliveries (
            webhook_id,
            guild_id,
            channel_id,
            module_key,
            idempotency_key,
            status,
            dry_run,
            request_metadata,
            response_metadata
        )
        values ($1, $2, $3, 'translation', $4, 'planned', $5, $6, '{}'::jsonb)
        returning id
        "#,
    )
    .bind(draft.webhook_id)
    .bind(draft.guild_id)
    .bind(draft.target_channel_id)
    .bind(draft.idempotency_key)
    .bind(draft.dry_run)
    .bind(json!({
        "payload": {
            "content": draft.translated_text,
            "allowed_mentions": {
                "parse": [],
                "users": [],
                "roles": [],
                "replied_user": false
            },
            "username": draft.source_author_display_name,
            "avatar_url": draft.source_author_avatar_url
        },
        "translation_delivery_id": translation_delivery_id,
        "route_id": draft.route_id,
        "group_id": draft.group_id,
        "source": {
            "guild_id": draft.guild_id,
            "channel_id": draft.source_channel_id,
            "message_id": draft.source_message_id,
            "author_user_id": draft.source_author_id,
            "author_display_name": draft.source_author_display_name,
            "author_avatar_url": draft.source_author_avatar_url,
            "message_url": draft.source_message_url,
            "language": draft.source_language
        },
        "target": {
            "channel_id": draft.target_channel_id,
            "language": draft.target_language
        },
        "reply": {
            "source": {
                "channel_id": draft.source_reply_channel_id,
                "message_id": draft.source_reply_message_id
            },
            "target": {
                "channel_id": draft.target_reply_channel_id,
                "message_id": draft.target_reply_message_id,
                "message_url": draft.target_reply_message_url
            }
        }
    }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to record translation webhook delivery")?;

    let job =
        enqueue_webhook_delivery_job_in_tx(&mut tx, webhook_delivery_id, draft.source_author_id)
            .await?
            .context("new translation webhook receipt disappeared before enqueue")?;
    tx.commit()
        .await
        .context("failed to commit translation fanout transaction")?;

    Ok(Some(TranslationFanoutDeliveryRecord {
        translation_delivery_id,
        webhook_delivery_id,
        webhook_delivery_job_id: Some(job.id),
        dry_run: draft.dry_run,
    }))
}

pub async fn list_translation_deliveries(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<TranslationDeliveryRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let deliveries = sqlx::query_as::<_, TranslationDeliveryRecord>(
        r#"
        select id, route_id, group_id, guild_id, source_channel_id, source_message_id,
               target_channel_id, translated_message_id, source_language, target_language,
               status, dry_run, error, created_at, updated_at
        from translation_deliveries
        where ($1::text is null or guild_id = $1)
        order by created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list translation deliveries")?;

    Ok(deliveries)
}

pub async fn enqueue_translation_delivery_job(
    pool: &PgPool,
    translation_delivery_id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<TranslationDeliveryEnqueueResult>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation delivery enqueue transaction")?;

    let translation_delivery = sqlx::query_as::<_, TranslationDeliveryRecord>(
        r#"
        select id, route_id, group_id, guild_id, source_channel_id, source_message_id,
               target_channel_id, translated_message_id, source_language, target_language,
               status, dry_run, error, created_at, updated_at
        from translation_deliveries
        where id = $1
        for update
        "#,
    )
    .bind(translation_delivery_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock translation delivery for enqueue")?;

    let Some(translation_delivery) = translation_delivery else {
        tx.rollback()
            .await
            .context("failed to rollback missing translation delivery transaction")?;
        return Ok(None);
    };

    if translation_delivery.status == "sent" {
        bail!("translation delivery {translation_delivery_id} has already been sent");
    }

    let webhook_delivery = sqlx::query_as::<_, WebhookDeliveryRecord>(
        r#"
        select id, webhook_id, guild_id, channel_id, module_key, idempotency_key,
               status, dry_run, discord_message_id, request_metadata, response_metadata,
               error, created_at, updated_at
        from webhook_deliveries
        where module_key = 'translation'
          and request_metadata->>'translation_delivery_id' = $1
        order by created_at desc
        limit 1
        for update
        "#,
    )
    .bind(translation_delivery_id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock paired translation webhook delivery")?;

    let Some(webhook_delivery) = webhook_delivery else {
        bail!("translation delivery {translation_delivery_id} has no webhook delivery receipt");
    };

    if webhook_delivery.status == "sent" {
        bail!(
            "paired webhook delivery {} has already been sent",
            webhook_delivery.id
        );
    }
    if active_webhook_delivery_job(&mut tx, webhook_delivery.id)
        .await?
        .is_some()
    {
        bail!("translation delivery {translation_delivery_id} is already queued");
    }

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 20, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(WEBHOOK_DELIVERY_JOB_KIND)
    .bind(json!({ "delivery_id": webhook_delivery.id.to_string() }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue paired translation webhook delivery job")?;

    let queue_metadata = json!({
        "queued_job_id": job.id.to_string(),
        "queued_by": actor_user_id,
        "queued_at": Utc::now(),
        "previous_status": webhook_delivery.status,
        "translation_delivery_id": translation_delivery_id.to_string(),
    });

    let queued_webhook_delivery = sqlx::query_as::<_, WebhookDeliveryRecord>(
        r#"
        update webhook_deliveries
        set status = 'queued',
            response_metadata = response_metadata || $2,
            error = null,
            updated_at = now()
        where id = $1
        returning id, webhook_id, guild_id, channel_id, module_key, idempotency_key,
                  status, dry_run, discord_message_id, request_metadata, response_metadata,
                  error, created_at, updated_at
        "#,
    )
    .bind(webhook_delivery.id)
    .bind(queue_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to mark paired translation webhook delivery queued")?;

    let queued_translation_status = if queued_webhook_delivery.dry_run {
        "dry_run_queued"
    } else {
        "queued"
    };
    let queued_translation_delivery = sqlx::query_as::<_, TranslationDeliveryRecord>(
        r#"
        update translation_deliveries
        set status = $2,
            dry_run = $3,
            error = null,
            updated_at = now()
        where id = $1
        returning id, route_id, group_id, guild_id, source_channel_id, source_message_id,
                  target_channel_id, translated_message_id, source_language, target_language,
                  status, dry_run, error, created_at, updated_at
        "#,
    )
    .bind(translation_delivery_id)
    .bind(queued_translation_status)
    .bind(queued_webhook_delivery.dry_run)
    .fetch_one(&mut *tx)
    .await
    .context("failed to mark translation delivery queued")?;

    audit_translation_delivery_enqueue(
        &mut tx,
        &queued_translation_delivery,
        &queued_webhook_delivery,
        actor_user_id,
        job.id,
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit translation delivery enqueue transaction")?;

    Ok(Some(TranslationDeliveryEnqueueResult {
        translation_delivery: queued_translation_delivery,
        webhook_delivery: queued_webhook_delivery,
        job,
    }))
}

pub async fn list_message_links(
    pool: &PgPool,
    guild_id: Option<&str>,
    original_message_id: Option<&str>,
    limit: i64,
) -> Result<Vec<MessageLinkRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let links = sqlx::query_as::<_, MessageLinkRecord>(
        r#"
        select id, guild_id, module_key, original_channel_id, original_message_id,
               linked_channel_id, linked_message_id, relation, created_at, updated_at
        from message_links
        where ($1::text is null or guild_id = $1)
          and ($2::text is null or original_message_id = $2)
        order by created_at desc
        limit $3
        "#,
    )
    .bind(guild_id)
    .bind(original_message_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list message links")?;

    Ok(links)
}

pub async fn is_translation_target(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    message_id: &str,
) -> Result<bool> {
    sqlx::query_scalar(
        r#"
        select exists (
            select 1 from message_links
            where guild_id = $1 and module_key = 'translation' and relation = 'translation'
              and linked_channel_id = $2 and linked_message_id = $3
        )
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(message_id)
    .fetch_one(pool)
    .await
    .context("failed to check for a translated message")
}

pub async fn get_translation_reply_link(
    pool: &PgPool,
    guild_id: &str,
    referenced_channel_id: &str,
    referenced_message_id: &str,
    target_channel_id: &str,
) -> Result<Option<MessageLinkRecord>> {
    let link = sqlx::query_as::<_, MessageLinkRecord>(
        r#"
        select id, guild_id, module_key, original_channel_id, original_message_id,
               linked_channel_id, linked_message_id, relation, created_at, updated_at
        from message_links
        where guild_id = $1
          and module_key = 'translation'
          and relation = 'translation'
          and (
              (
                  original_channel_id = $2
                  and original_message_id = $3
                  and linked_channel_id = $4
              )
              or (
                  linked_channel_id = $2
                  and linked_message_id = $3
                  and original_channel_id = $4
              )
          )
        order by updated_at desc
        limit 1
        "#,
    )
    .bind(guild_id)
    .bind(referenced_channel_id)
    .bind(referenced_message_id)
    .bind(target_channel_id)
    .fetch_optional(pool)
    .await
    .context("failed to get translation reply link")?;

    Ok(link)
}

pub async fn record_translation_reaction_mirrors(
    pool: &PgPool,
    draft: TranslationReactionMirrorDraft<'_>,
) -> Result<Vec<TranslationReactionMirrorRecord>> {
    if !matches!(draft.action, "add" | "remove") {
        bail!("translation reaction mirror action must be add or remove");
    }
    ensure_guild(pool, draft.guild_id).await?;

    let status = if draft.dry_run {
        "dry_run_queued"
    } else {
        "queued"
    };
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation reaction mirror transaction")?;
    let targets = sqlx::query_as::<_, (Uuid, String, String)>(
        r#"
        with direct_links as (
            select id, original_channel_id, original_message_id, linked_channel_id,
                   linked_message_id, updated_at
            from message_links
            where guild_id = $1
              and module_key = 'translation'
              and relation = 'translation'
              and (
                  (original_channel_id = $2 and original_message_id = $3)
                  or (linked_channel_id = $2 and linked_message_id = $3)
              )
        ),
        roots as (
            select distinct original_channel_id, original_message_id
            from direct_links
        ),
        candidate_targets as (
            select ml.id as message_link_id,
                   ml.linked_channel_id as target_channel_id,
                   ml.linked_message_id as target_message_id,
                   ml.updated_at
            from message_links ml
            join roots r
              on r.original_channel_id = ml.original_channel_id
             and r.original_message_id = ml.original_message_id
            where ml.guild_id = $1
              and ml.module_key = 'translation'
              and ml.relation = 'translation'

            union all

            select dl.id as message_link_id,
                   dl.original_channel_id as target_channel_id,
                   dl.original_message_id as target_message_id,
                   dl.updated_at
            from direct_links dl
        )
        select distinct on (target_channel_id, target_message_id)
               message_link_id, target_channel_id, target_message_id
        from candidate_targets
        where not (target_channel_id = $2 and target_message_id = $3)
        order by target_channel_id, target_message_id, updated_at desc
        "#,
    )
    .bind(draft.guild_id)
    .bind(draft.source_channel_id)
    .bind(draft.source_message_id)
    .fetch_all(&mut *tx)
    .await
    .context("failed to find translation reaction mirror links")?;

    let mut mirrors = Vec::with_capacity(targets.len());
    for (message_link_id, target_channel_id, target_message_id) in targets {
        let mirror = sqlx::query_as::<_, TranslationReactionMirrorRecord>(
            r#"
            insert into translation_reaction_mirrors (
                guild_id,
                message_link_id,
                source_channel_id,
                source_message_id,
                target_channel_id,
                target_message_id,
                emoji,
                emoji_api,
                action,
                actor_user_id,
                status,
                dry_run
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            returning id, guild_id, message_link_id, source_channel_id, source_message_id,
                      target_channel_id, target_message_id, emoji, emoji_api, action,
                      actor_user_id, status, dry_run, job_id, response_metadata, error,
                      created_at, updated_at
            "#,
        )
        .bind(draft.guild_id)
        .bind(message_link_id)
        .bind(draft.source_channel_id)
        .bind(draft.source_message_id)
        .bind(&target_channel_id)
        .bind(&target_message_id)
        .bind(draft.emoji)
        .bind(draft.emoji_api)
        .bind(draft.action)
        .bind(draft.actor_user_id)
        .bind(status)
        .bind(draft.dry_run)
        .fetch_one(&mut *tx)
        .await
        .context("failed to record translation reaction mirror")?;

        let job = sqlx::query_as::<_, JobRecord>(
            r#"
            insert into jobs (job_kind, payload, priority, run_at, max_attempts)
            values ($1, $2, 15, now(), 5)
            returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                      locked_by, locked_at, last_error, created_at, updated_at
            "#,
        )
        .bind(TRANSLATION_REACTION_MIRROR_JOB_KIND)
        .bind(json!({ "reaction_mirror_id": mirror.id }))
        .fetch_one(&mut *tx)
        .await
        .context("failed to enqueue translation reaction mirror job")?;

        let mirror = sqlx::query_as::<_, TranslationReactionMirrorRecord>(
            r#"
            update translation_reaction_mirrors
            set job_id = $2,
                updated_at = now()
            where id = $1
            returning id, guild_id, message_link_id, source_channel_id, source_message_id,
                      target_channel_id, target_message_id, emoji, emoji_api, action,
                      actor_user_id, status, dry_run, job_id, response_metadata, error,
                      created_at, updated_at
            "#,
        )
        .bind(mirror.id)
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to attach translation reaction mirror job")?;
        mirrors.push(mirror);
    }

    tx.commit()
        .await
        .context("failed to commit translation reaction mirror transaction")?;
    Ok(mirrors)
}

pub async fn list_translation_reaction_mirrors(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<TranslationReactionMirrorRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let mirrors = sqlx::query_as::<_, TranslationReactionMirrorRecord>(
        r#"
        select id, guild_id, message_link_id, source_channel_id, source_message_id,
               target_channel_id, target_message_id, emoji, emoji_api, action, actor_user_id,
               status, dry_run, job_id, response_metadata, error, created_at, updated_at
        from translation_reaction_mirrors
        where ($1::text is null or guild_id = $1)
        order by created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list translation reaction mirrors")?;

    Ok(mirrors)
}

pub async fn get_translation_reaction_mirror(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TranslationReactionMirrorRecord>> {
    let mirror = sqlx::query_as::<_, TranslationReactionMirrorRecord>(
        r#"
        select id, guild_id, message_link_id, source_channel_id, source_message_id,
               target_channel_id, target_message_id, emoji, emoji_api, action, actor_user_id,
               status, dry_run, job_id, response_metadata, error, created_at, updated_at
        from translation_reaction_mirrors
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get translation reaction mirror")?;

    Ok(mirror)
}

pub async fn update_translation_reaction_mirror_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    dry_run: bool,
    response_metadata: Value,
    error: Option<&str>,
) -> Result<Option<TranslationReactionMirrorRecord>> {
    let mirror = sqlx::query_as::<_, TranslationReactionMirrorRecord>(
        r#"
        update translation_reaction_mirrors
        set status = $2,
            dry_run = $3,
            response_metadata = $4,
            error = $5,
            updated_at = now()
        where id = $1
        returning id, guild_id, message_link_id, source_channel_id, source_message_id,
                  target_channel_id, target_message_id, emoji, emoji_api, action,
                  actor_user_id, status, dry_run, job_id, response_metadata, error,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(dry_run)
    .bind(response_metadata)
    .bind(error)
    .fetch_optional(pool)
    .await
    .context("failed to update translation reaction mirror status")?;

    Ok(mirror)
}

pub async fn materialize_translation_webhook_delivery(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
    error: Option<&str>,
) -> Result<Option<TranslationDeliveryMaterialization>> {
    let Some((translation_delivery_id,)) = sqlx::query_as::<_, (Option<Uuid>,)>(
        r#"
        select (request_metadata->>'translation_delivery_id')::uuid as translation_delivery_id
        from webhook_deliveries
        where id = $1
          and module_key = 'translation'
          and request_metadata ? 'translation_delivery_id'
        "#,
    )
    .bind(webhook_delivery_id)
    .fetch_optional(pool)
    .await
    .context("failed to read translation delivery metadata")?
    else {
        return Ok(None);
    };
    let Some(translation_delivery_id) = translation_delivery_id else {
        return Ok(None);
    };

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin translation materialization transaction")?;
    let translation_delivery = sqlx::query_as::<_, TranslationDeliveryRecord>(
        r#"
        update translation_deliveries
        set status = $2,
            dry_run = $3,
            translated_message_id = $4,
            error = $5,
            updated_at = now()
        where id = $1
        returning id, route_id, group_id, guild_id, source_channel_id, source_message_id,
                  target_channel_id, translated_message_id, source_language, target_language,
                  status, dry_run, error, created_at, updated_at
        "#,
    )
    .bind(translation_delivery_id)
    .bind(status)
    .bind(dry_run)
    .bind(discord_message_id)
    .bind(error)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update translation delivery materialization")?;

    let message_link = if status == "sent" {
        match (translation_delivery.guild_id.as_deref(), discord_message_id) {
            (Some(guild_id), Some(linked_message_id)) => Some(
                sqlx::query_as::<_, MessageLinkRecord>(
                    r#"
                    insert into message_links (
                        guild_id,
                        module_key,
                        original_channel_id,
                        original_message_id,
                        linked_channel_id,
                        linked_message_id,
                        relation
                    )
                    values ($1, 'translation', $2, $3, $4, $5, 'translation')
                    on conflict (original_message_id, linked_message_id)
                    do update
                    set guild_id = excluded.guild_id,
                        module_key = excluded.module_key,
                        original_channel_id = excluded.original_channel_id,
                        linked_channel_id = excluded.linked_channel_id,
                        relation = excluded.relation,
                        updated_at = now()
                    returning id, guild_id, module_key, original_channel_id, original_message_id,
                              linked_channel_id, linked_message_id, relation, created_at, updated_at
                    "#,
                )
                .bind(guild_id)
                .bind(&translation_delivery.source_channel_id)
                .bind(&translation_delivery.source_message_id)
                .bind(&translation_delivery.target_channel_id)
                .bind(linked_message_id)
                .fetch_one(&mut *tx)
                .await
                .context("failed to record translation message link")?,
            ),
            _ => None,
        }
    } else {
        None
    };

    tx.commit()
        .await
        .context("failed to commit translation materialization transaction")?;

    Ok(Some(TranslationDeliveryMaterialization {
        translation_delivery,
        message_link,
    }))
}

pub async fn record_translation_provider_health(
    pool: &PgPool,
    provider: &str,
    status: &str,
    latency_ms: i32,
    supported_languages: Value,
    error: Option<&str>,
) -> Result<Uuid> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into translation_provider_health (
            provider,
            status,
            latency_ms,
            supported_languages,
            error
        )
        values ($1, $2, $3, $4, $5)
        returning id
        "#,
    )
    .bind(provider)
    .bind(status)
    .bind(latency_ms)
    .bind(supported_languages)
    .bind(error)
    .fetch_one(pool)
    .await
    .context("failed to record translation provider health")?;

    Ok(id)
}

pub async fn list_event_sources(pool: &PgPool, guild_id: &str) -> Result<Vec<EventSourceRecord>> {
    let sources = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        select id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        from event_sources
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list event sources")?;

    Ok(sources)
}

pub async fn get_event_source(pool: &PgPool, id: Uuid) -> Result<Option<EventSourceRecord>> {
    let source = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        select id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        from event_sources
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get event source")?;

    Ok(source)
}

pub async fn create_event_source(
    pool: &PgPool,
    guild_id: &str,
    source_kind: &str,
    name: &str,
    config: Value,
    actor_user_id: Option<&str>,
) -> Result<EventSourceRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event source transaction")?;
    let source = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        insert into event_sources (guild_id, source_kind, name, config, enabled)
        values ($1, $2, $3, $4, false)
        returning id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(source_kind)
    .bind(name)
    .bind(config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create event source")?;

    audit_event_source(&mut tx, &source, actor_user_id, "events.source.create").await?;

    tx.commit()
        .await
        .context("failed to commit event source transaction")?;
    Ok(source)
}

pub async fn set_event_source_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<EventSourceRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event source transaction")?;
    let source = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        update event_sources
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update event source")?;

    if let Some(source) = &source {
        audit_event_source(
            &mut tx,
            source,
            actor_user_id,
            if enabled {
                "events.source.enable"
            } else {
                "events.source.disable"
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit event source transaction")?;
    Ok(source)
}

pub async fn delete_event_source(
    pool: &PgPool,
    id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<EventSourceRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event source transaction")?;
    let source = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        delete from event_sources
        where id = $1
        returning id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to delete event source")?;

    if let Some(source) = &source {
        audit_event_source(&mut tx, source, actor_user_id, "events.source.delete").await?;
    }

    tx.commit()
        .await
        .context("failed to commit event source transaction")?;
    Ok(source)
}

pub async fn enqueue_event_source_ingest_job(
    pool: &PgPool,
    source_id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<JobRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event source ingest enqueue transaction")?;

    let source = sqlx::query_as::<_, EventSourceRecord>(
        r#"
        select id, guild_id, source_kind, name, config, enabled, created_at, updated_at
        from event_sources
        where id = $1
        for update
        "#,
    )
    .bind(source_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock event source for ingest enqueue")?;

    let Some(source) = source else {
        tx.rollback()
            .await
            .context("failed to rollback missing event source transaction")?;
        return Ok(None);
    };

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 30, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(EVENT_SOURCE_INGEST_JOB_KIND)
    .bind(json!({
        "source_id": source_id.to_string(),
        "actor_user_id": actor_user_id,
    }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue event source ingest job")?;

    audit_event_source_job(
        &mut tx,
        &source,
        actor_user_id,
        "events.source.ingest.enqueue",
        Some(job.id),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit event source ingest enqueue transaction")?;
    Ok(Some(job))
}

pub async fn record_event_source_run<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    event_source_id: Uuid,
    status: &str,
    error: Option<&str>,
) -> Result<Uuid> {
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into event_source_runs (event_source_id, status, finished_at, error)
        values ($1, $2, now(), $3)
        returning id
        "#,
    )
    .bind(event_source_id)
    .bind(status)
    .bind(error)
    .fetch_one(pool)
    .await
    .context("failed to record event source run")?;

    Ok(id)
}

pub async fn insert_events_from_source(
    pool: &PgPool,
    source: &EventSourceRecord,
    drafts: &[EventDraft],
    actor_user_id: Option<&str>,
) -> Result<(Uuid, Vec<EventRecord>)> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin event ingest transaction")?;
    let mut records = Vec::with_capacity(drafts.len());

    // Serialize duplicate polls and recheck an in-flight pause after parsing.
    let enabled: Option<bool> = sqlx::query_scalar(
        "select enabled from event_sources where id=$1 and guild_id=$2 for update",
    )
    .bind(source.id)
    .bind(&source.guild_id)
    .fetch_optional(&mut *tx)
    .await?;
    if enabled != Some(true) {
        bail!("event source is paused or no longer available");
    }

    for draft in drafts {
        // Recurrences may share a UID. Keep the same event and instance IDs for
        // each repeated source/UID/start triple so RSVP and post links survive.
        let external_id = draft
            .external_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty());
        let previous: Option<Uuid> = if let Some(key) = external_id {
            sqlx::query_scalar(
                "select id from events where guild_id=$1 and event_source_id=$2
                   and external_id=$3 and starts_at=$4 order by created_at,id limit 1 for update",
            )
            .bind(&source.guild_id)
            .bind(source.id)
            .bind(key)
            .bind(draft.starts_at)
            .fetch_optional(&mut *tx)
            .await?
        } else {
            None
        };
        let event = sqlx::query_as::<_, EventRecord>(
            r#"
            insert into events (
                id,
                guild_id,
                event_source_id,
                external_id,
                title,
                description,
                starts_at,
                ends_at,
                location,
                metadata
            )
            values (coalesce($10,gen_random_uuid()),$1,$2,$3,$4,$5,$6,$7,$8,$9)
            on conflict (id) do update
            set title=excluded.title, description=excluded.description,
                ends_at=excluded.ends_at, location=excluded.location,
                metadata=excluded.metadata, updated_at=now()
            returning id, guild_id, event_source_id, external_id, title, description,
                      starts_at, ends_at, location, metadata, created_at, updated_at
            "#,
        )
        .bind(&source.guild_id)
        .bind(source.id)
        .bind(external_id)
        .bind(&draft.title)
        .bind(&draft.description)
        .bind(draft.starts_at)
        .bind(draft.ends_at)
        .bind(&draft.location)
        .bind(&draft.metadata)
        .bind(previous)
        .fetch_one(&mut *tx)
        .await
        .context("failed to insert event")?;

        sqlx::query(
            r#"
            with revised as (
                update event_instances set ends_at=$3, updated_at=now()
                where event_id=$1 and starts_at=$2
                returning id
            )
            insert into event_instances (event_id, starts_at, ends_at, status)
            select $1, $2, $3, 'scheduled' where not exists (select from revised)
            "#,
        )
        .bind(event.id)
        .bind(event.starts_at)
        .bind(event.ends_at)
        .execute(&mut *tx)
        .await
        .context("failed to insert event instance")?;

        records.push(event);
    }

    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'events', 'events.ingest', 'event_source', $3, jsonb_build_object('count', $4))
        "#,
    )
    .bind(&source.guild_id)
    .bind(actor_user_id)
    .bind(source.id.to_string())
    .bind(records.len() as i64)
    .execute(&mut *tx)
    .await
    .context("failed to audit event ingest")?;

    // A success marker and its event instances form one unit. A failed
    // marker must not let a retry duplicate the events it was recording.
    let run_id = record_event_source_run(&mut *tx, source.id, "succeeded", None).await?;
    tx.commit()
        .await
        .context("failed to commit event ingest transaction")?;
    Ok((run_id, records))
}

pub async fn list_event_summaries(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<EventSummaryRecord>> {
    let events = sqlx::query_as::<_, EventSummaryRecord>(
        r#"
        select e.id as event_id,
               i.id as instance_id,
               e.guild_id,
               e.event_source_id,
               e.external_id,
               e.title,
               e.description,
               i.starts_at,
               i.ends_at,
               e.location,
               e.metadata,
               i.status as instance_status
        from events e
        join event_instances i on i.event_id = e.id
        where e.guild_id = $1
        order by (i.starts_at < now()),
                 case when i.starts_at >= now() then i.starts_at end,
                 i.starts_at desc, e.created_at desc, i.id
        limit 100
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list events")?;

    Ok(events)
}

pub async fn get_event_summary(pool: &PgPool, id: Uuid) -> Result<Option<EventSummaryRecord>> {
    let event = sqlx::query_as::<_, EventSummaryRecord>(
        r#"
        select e.id as event_id,
               i.id as instance_id,
               e.guild_id,
               e.event_source_id,
               e.external_id,
               e.title,
               e.description,
               i.starts_at,
               i.ends_at,
               e.location,
               e.metadata,
               i.status as instance_status
        from events e
        join event_instances i on i.event_id = e.id
        where e.id = $1
        order by i.starts_at asc
        limit 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get event")?;

    Ok(event)
}

/// Enqueue an immediate announcement with its two linked receipts. The
/// delivery worker must never observe a job without the matching event post.
pub async fn queue_event_announcement(
    pool: &PgPool,
    instance_id: Uuid,
    draft: WebhookDeliveryDraft<'_>,
    actor_user_id: Option<&str>,
) -> Result<(Uuid, Uuid, JobRecord)> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to start event announcement")?;
    let guild_id = draft.guild_id;
    let channel_id = draft.channel_id;
    let dry_run = draft.dry_run;
    let delivery_id = insert_webhook_delivery(&mut *tx, draft).await?;
    let post_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into event_posts (event_instance_id, channel_id, webhook_delivery_id, status, dry_run)
        select i.id, $2, $3, $4, $5
        from event_instances i join events e on e.id = i.event_id
        where i.id = $1 and e.guild_id = $6
        returning id
        "#,
    )
    .bind(instance_id)
    .bind(channel_id)
    .bind(delivery_id)
    .bind(if dry_run { "dry_run_queued" } else { "queued" })
    .bind(dry_run)
    .bind(guild_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record event post")?;
    let job = enqueue_webhook_delivery_job_in_tx(&mut tx, delivery_id, actor_user_id)
        .await?
        .context("event delivery disappeared before enqueue")?;
    tx.commit()
        .await
        .context("failed to commit event announcement")?;
    Ok((post_id, delivery_id, job))
}

pub async fn materialize_event_post_webhook_delivery(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) -> Result<u64> {
    let result = sqlx::query(
        r#"
        update event_posts
        set status = $2,
            dry_run = $3,
            message_id = coalesce($4, message_id),
            updated_at = now()
        where webhook_delivery_id = $1
        "#,
    )
    .bind(webhook_delivery_id)
    .bind(status)
    .bind(dry_run)
    .bind(discord_message_id)
    .execute(pool)
    .await
    .context("failed to materialize event post webhook delivery")?;

    Ok(result.rows_affected())
}

pub async fn materialize_event_reminder_webhook_delivery(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) -> Result<u64> {
    let result = sqlx::query(
        r#"
        update event_reminders
        set status = $2,
            message_id = coalesce($3, message_id),
            updated_at = now()
        where webhook_delivery_id = $1
        "#,
    )
    .bind(webhook_delivery_id)
    .bind(if dry_run { "dry_run" } else { status })
    .bind(discord_message_id)
    .execute(pool)
    .await
    .context("failed to materialize event reminder webhook delivery")?;

    Ok(result.rows_affected())
}

pub async fn list_automod_rules(pool: &PgPool, guild_id: &str) -> Result<Vec<AutomodRuleRecord>> {
    let rules = sqlx::query_as::<_, AutomodRuleRecord>(
        r#"
        select id, guild_id, name, rule_kind, mode, enabled, config, created_at, updated_at
        from automod_rules
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list automod rules")?;

    Ok(rules)
}

pub async fn get_automod_rule(pool: &PgPool, id: Uuid) -> Result<Option<AutomodRuleRecord>> {
    let rule = sqlx::query_as::<_, AutomodRuleRecord>(
        r#"
        select id, guild_id, name, rule_kind, mode, enabled, config, created_at, updated_at
        from automod_rules
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get automod rule")?;

    Ok(rule)
}

pub async fn create_automod_rule(
    pool: &PgPool,
    guild_id: &str,
    name: &str,
    rule_kind: &str,
    mode: &str,
    config: Value,
    actor_user_id: Option<&str>,
) -> Result<AutomodRuleRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod rule transaction")?;
    let rule = sqlx::query_as::<_, AutomodRuleRecord>(
        r#"
        insert into automod_rules (guild_id, name, rule_kind, mode, enabled, config)
        values ($1, $2, $3, $4, false, $5)
        returning id, guild_id, name, rule_kind, mode, enabled, config, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(name)
    .bind(rule_kind)
    .bind(mode)
    .bind(config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create automod rule")?;

    audit_automod_rule(&mut tx, &rule, actor_user_id, "automod.rule.create").await?;

    tx.commit()
        .await
        .context("failed to commit automod rule transaction")?;
    Ok(rule)
}

pub async fn set_automod_rule_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<AutomodRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod rule transaction")?;
    let rule = sqlx::query_as::<_, AutomodRuleRecord>(
        r#"
        update automod_rules
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, rule_kind, mode, enabled, config, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update automod rule")?;

    if let Some(rule) = &rule {
        audit_automod_rule(
            &mut tx,
            rule,
            actor_user_id,
            if enabled {
                "automod.rule.enable"
            } else {
                "automod.rule.disable"
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit automod rule transaction")?;
    Ok(rule)
}

pub async fn delete_automod_rule(
    pool: &PgPool,
    id: Uuid,
    actor_user_id: Option<&str>,
) -> Result<Option<AutomodRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod rule transaction")?;
    let rule = sqlx::query_as::<_, AutomodRuleRecord>(
        r#"
        delete from automod_rules
        where id = $1
        returning id, guild_id, name, rule_kind, mode, enabled, config, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to delete automod rule")?;

    if let Some(rule) = &rule {
        audit_automod_rule(&mut tx, rule, actor_user_id, "automod.rule.delete").await?;
    }

    tx.commit()
        .await
        .context("failed to commit automod rule transaction")?;
    Ok(rule)
}

pub async fn record_automod_detection_with_action(
    pool: &PgPool,
    draft: AutomodDetectionDraft<'_>,
) -> Result<(AutomodDetectionRecord, AutomodActionRecord)> {
    ensure_guild(pool, draft.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod detection transaction")?;
    let detection = sqlx::query_as::<_, AutomodDetectionRecord>(
        r#"
        insert into automod_detections (
            automod_rule_id,
            guild_id,
            channel_id,
            user_id,
            message_id,
            detection
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, automod_rule_id, guild_id, channel_id, user_id, message_id,
                  detection, created_at, updated_at
        "#,
    )
    .bind(draft.rule_id)
    .bind(draft.guild_id)
    .bind(draft.channel_id)
    .bind(draft.user_id)
    .bind(draft.message_id)
    .bind(draft.detection)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record automod detection")?;

    let action = sqlx::query_as::<_, AutomodActionRecord>(
        r#"
        insert into automod_actions (
            automod_detection_id,
            action_kind,
            status,
            dry_run,
            result
        )
        values ($1, $2, $3, $4, $5)
        returning id, automod_detection_id, action_kind, status, dry_run, result, job_id,
                  created_at, updated_at
        "#,
    )
    .bind(detection.id)
    .bind(draft.action_kind)
    .bind(draft.status)
    .bind(draft.dry_run)
    .bind(draft.result)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record automod action")?;

    let action = if !draft.dry_run && draft.status == "queued" {
        let job = sqlx::query_as::<_, JobRecord>(
            r#"
            insert into jobs (job_kind, payload, priority, run_at, max_attempts)
            values ($1, $2, 25, now(), 5)
            returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                      locked_by, locked_at, last_error, created_at, updated_at
            "#,
        )
        .bind(AUTOMOD_ACTION_JOB_KIND)
        .bind(json!({ "action_id": action.id.to_string() }))
        .fetch_one(&mut *tx)
        .await
        .context("failed to enqueue automod action job")?;

        sqlx::query_as::<_, AutomodActionRecord>(
            r#"
            update automod_actions
            set job_id = $2,
                updated_at = now()
            where id = $1
            returning id, automod_detection_id, action_kind, status, dry_run, result, job_id,
                      created_at, updated_at
            "#,
        )
        .bind(action.id)
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to link automod action job")?
    } else {
        action
    };

    audit_automod_action(&mut tx, &detection, &action, "automod.action.record").await?;

    tx.commit()
        .await
        .context("failed to commit automod detection transaction")?;
    Ok((detection, action))
}

pub async fn get_automod_action_execution(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AutomodActionExecutionRecord>> {
    let action = sqlx::query_as::<_, AutomodActionExecutionRecord>(
        r#"
        select action.id,
               action.automod_detection_id,
               action.action_kind,
               action.status,
               action.dry_run,
               action.result,
               action.job_id,
               detection.guild_id,
               detection.channel_id,
               detection.user_id,
               detection.message_id,
               coalesce(detection.detection, '{}'::jsonb) as detection
        from automod_actions action
        left join automod_detections detection on detection.id = action.automod_detection_id
        where action.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to load automod action execution")?;

    Ok(action)
}

pub async fn update_automod_action_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    dry_run: bool,
    result: Value,
) -> Result<Option<AutomodActionRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod action status transaction")?;
    let action = sqlx::query_as::<_, AutomodActionRecord>(
        r#"
        update automod_actions
        set status = $2,
            dry_run = $3,
            result = $4,
            updated_at = now()
        where id = $1
        returning id, automod_detection_id, action_kind, status, dry_run, result, job_id,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(dry_run)
    .bind(result)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update automod action status")?;

    if let Some(action) = action.as_ref() {
        if let Some(detection_id) = action.automod_detection_id {
            if let Some(detection) = sqlx::query_as::<_, AutomodDetectionRecord>(
                r#"
                select id, automod_rule_id, guild_id, channel_id, user_id, message_id,
                       detection, created_at, updated_at
                from automod_detections
                where id = $1
                "#,
            )
            .bind(detection_id)
            .fetch_optional(&mut *tx)
            .await
            .context("failed to load automod detection for action audit")?
            {
                audit_automod_action(&mut tx, &detection, action, "automod.action.execute").await?;
            }
        }
    }

    tx.commit()
        .await
        .context("failed to commit automod action status transaction")?;

    Ok(action)
}

pub async fn materialize_automod_moderation_action(
    pool: &PgPool,
    draft: AutomodModerationActionDraft<'_>,
) -> Result<AutomodModerationActionMaterialization> {
    ensure_guild(pool, draft.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod moderation materialization transaction")?;
    let Some((existing_case_id, existing_action_id)) =
        sqlx::query_as::<_, (Option<i64>, Option<Uuid>)>(
            r#"
            select moderation_case_id, moderation_action_id
            from automod_actions
            where id = $1
            for update
            "#,
        )
        .bind(draft.automod_action_id)
        .fetch_optional(&mut *tx)
        .await
        .context("failed to lock automod action for moderation materialization")?
    else {
        bail!(
            "automod action {} no longer exists",
            draft.automod_action_id
        );
    };

    if let (Some(moderation_case_id), Some(moderation_action_id)) =
        (existing_case_id, existing_action_id)
    {
        let moderation_action = sqlx::query_as::<_, ModerationActionRecord>(
            r#"
            select id, moderation_case_id, guild_id, action_kind, status, dry_run,
                   result, job_id, created_at, updated_at
            from moderation_actions
            where id = $1
            "#,
        )
        .bind(moderation_action_id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to load linked moderation action")?;
        tx.commit()
            .await
            .context("failed to commit reused automod moderation materialization")?;
        return Ok(AutomodModerationActionMaterialization {
            moderation_case_id,
            moderation_action_id,
            moderation_action_job_id: moderation_action.job_id,
            reused: true,
        });
    }

    if existing_case_id.is_some() || existing_action_id.is_some() {
        bail!(
            "automod action {} has a partial moderation materialization link",
            draft.automod_action_id
        );
    }

    let case = sqlx::query_as::<_, ModerationCaseRecord>(
        r#"
        insert into moderation_cases (
            guild_id,
            target_user_id,
            moderator_user_id,
            case_kind,
            reason,
            metadata
        )
        values ($1, $2, null, $3, $4, $5)
        returning id, guild_id, target_user_id, moderator_user_id, case_kind, status,
                  reason, metadata, created_at, updated_at
        "#,
    )
    .bind(draft.guild_id)
    .bind(draft.target_user_id)
    .bind(draft.moderation_case_kind)
    .bind(draft.reason)
    .bind(draft.case_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create automod moderation case")?;
    audit_moderation_case(&mut tx, &case, "moderation.case.create_from_automod").await?;

    let action = sqlx::query_as::<_, ModerationActionRecord>(
        r#"
        insert into moderation_actions (
            moderation_case_id,
            guild_id,
            action_kind,
            status,
            dry_run,
            result
        )
        values ($1, $2, $3, 'queued', false, $4)
        returning id, moderation_case_id, guild_id, action_kind, status, dry_run,
                  result, job_id, created_at, updated_at
        "#,
    )
    .bind(case.id)
    .bind(draft.guild_id)
    .bind(draft.moderation_action_kind)
    .bind(draft.action_result)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create automod moderation action")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 25, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(MODERATION_ACTION_JOB_KIND)
    .bind(json!({ "action_id": action.id.to_string() }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue automod-created moderation action job")?;

    let action = sqlx::query_as::<_, ModerationActionRecord>(
        r#"
        update moderation_actions
        set job_id = $2,
            updated_at = now()
        where id = $1
        returning id, moderation_case_id, guild_id, action_kind, status, dry_run,
                  result, job_id, created_at, updated_at
        "#,
    )
    .bind(action.id)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to link automod-created moderation action job")?;
    audit_moderation_action(
        &mut tx,
        &action,
        "moderation.action.record_from_automod",
        None,
    )
    .await?;

    sqlx::query(
        r#"
        update automod_actions
        set moderation_case_id = $2,
            moderation_action_id = $3,
            updated_at = now()
        where id = $1
        "#,
    )
    .bind(draft.automod_action_id)
    .bind(case.id)
    .bind(action.id)
    .execute(&mut *tx)
    .await
    .context("failed to link automod action to moderation records")?;

    tx.commit()
        .await
        .context("failed to commit automod moderation materialization")?;

    Ok(AutomodModerationActionMaterialization {
        moderation_case_id: case.id,
        moderation_action_id: action.id,
        moderation_action_job_id: action.job_id,
        reused: false,
    })
}

pub async fn materialize_automod_escalation(
    pool: &PgPool,
    draft: AutomodEscalationDraft<'_>,
) -> Result<AutomodEscalationMaterialization> {
    ensure_guild(pool, draft.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin automod escalation materialization transaction")?;
    let Some(existing_case_id) = sqlx::query_scalar::<_, Option<i64>>(
        r#"
        select moderation_case_id
        from automod_actions
        where id = $1
        for update
        "#,
    )
    .bind(draft.automod_action_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock automod action for escalation materialization")?
    else {
        bail!(
            "automod action {} no longer exists",
            draft.automod_action_id
        );
    };

    if let Some(moderation_case_id) = existing_case_id {
        let escalation_id = sqlx::query_scalar::<_, Uuid>(
            r#"
            select id
            from automod_escalations
            where automod_action_id = $1
            "#,
        )
        .bind(draft.automod_action_id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to load linked automod escalation")?;
        tx.commit()
            .await
            .context("failed to commit reused automod escalation materialization")?;
        return Ok(AutomodEscalationMaterialization {
            moderation_case_id,
            escalation_id,
            reused: true,
        });
    }

    let case = sqlx::query_as::<_, ModerationCaseRecord>(
        r#"
        insert into moderation_cases (
            guild_id,
            target_user_id,
            moderator_user_id,
            case_kind,
            reason,
            metadata
        )
        values ($1, $2, null, 'automod_escalation', $3, $4)
        returning id, guild_id, target_user_id, moderator_user_id, case_kind, status,
                  reason, metadata, created_at, updated_at
        "#,
    )
    .bind(draft.guild_id)
    .bind(draft.target_user_id)
    .bind(draft.reason)
    .bind(draft.case_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create automod escalation case")?;
    audit_moderation_case(&mut tx, &case, "moderation.case.create_from_automod").await?;

    let escalation_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into automod_escalations (
            guild_id,
            user_id,
            level,
            reason,
            automod_action_id,
            moderation_case_id
        )
        values ($1, $2, $3, $4, $5, $6)
        on conflict (automod_action_id) where automod_action_id is not null
        do update set level = excluded.level,
                      reason = excluded.reason,
                      moderation_case_id = excluded.moderation_case_id,
                      updated_at = now()
        returning id
        "#,
    )
    .bind(draft.guild_id)
    .bind(draft.target_user_id)
    .bind(draft.level)
    .bind(draft.reason)
    .bind(draft.automod_action_id)
    .bind(case.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record automod escalation")?;

    sqlx::query(
        r#"
        update automod_actions
        set moderation_case_id = $2,
            updated_at = now()
        where id = $1
        "#,
    )
    .bind(draft.automod_action_id)
    .bind(case.id)
    .execute(&mut *tx)
    .await
    .context("failed to link automod action to escalation case")?;

    audit_automod_escalation(
        &mut tx,
        draft.guild_id,
        draft.automod_action_id,
        escalation_id,
        case.id,
        draft.target_user_id,
        draft.level,
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit automod escalation materialization")?;

    Ok(AutomodEscalationMaterialization {
        moderation_case_id: case.id,
        escalation_id,
        reused: false,
    })
}

pub async fn list_moderation_cases(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<ModerationCaseRecord>> {
    let cases = sqlx::query_as::<_, ModerationCaseRecord>(
        r#"
        select id, guild_id, target_user_id, moderator_user_id, case_kind, status,
               reason, metadata, created_at, updated_at
        from moderation_cases
        where guild_id = $1
        order by id desc
        limit 100
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list moderation cases")?;

    Ok(cases)
}

pub async fn get_moderation_case(pool: &PgPool, id: i64) -> Result<Option<ModerationCaseRecord>> {
    get_moderation_case_scoped(pool, None, id).await
}

pub async fn get_moderation_case_scoped(
    pool: &PgPool,
    guild_id: Option<&str>,
    id: i64,
) -> Result<Option<ModerationCaseRecord>> {
    let case = sqlx::query_as::<_, ModerationCaseRecord>(
        r#"
        select id, guild_id, target_user_id, moderator_user_id, case_kind, status,
               reason, metadata, created_at, updated_at
        from moderation_cases
        where id = $1 and ($2::text is null or guild_id = $2)
        "#,
    )
    .bind(id)
    .bind(guild_id)
    .fetch_optional(pool)
    .await
    .context("failed to get moderation case")?;

    Ok(case)
}

pub async fn create_moderation_case(
    pool: &PgPool,
    guild_id: &str,
    target_user_id: &str,
    moderator_user_id: Option<&str>,
    case_kind: &str,
    reason: Option<&str>,
    metadata: Value,
) -> Result<ModerationCaseRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin moderation case transaction")?;
    let case = sqlx::query_as::<_, ModerationCaseRecord>(
        r#"
        insert into moderation_cases (
            guild_id,
            target_user_id,
            moderator_user_id,
            case_kind,
            reason,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, guild_id, target_user_id, moderator_user_id, case_kind, status,
                  reason, metadata, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(target_user_id)
    .bind(moderator_user_id)
    .bind(case_kind)
    .bind(reason)
    .bind(metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create moderation case")?;

    audit_moderation_case(&mut tx, &case, "moderation.case.create").await?;

    tx.commit()
        .await
        .context("failed to commit moderation case transaction")?;
    Ok(case)
}

pub async fn add_moderation_case_note(
    pool: &PgPool,
    moderation_case_id: i64,
    author_user_id: Option<&str>,
    note: &str,
) -> Result<ModerationCaseNoteRecord> {
    let note = sqlx::query_as::<_, ModerationCaseNoteRecord>(
        r#"
        insert into moderation_case_notes (moderation_case_id, author_user_id, note)
        values ($1, $2, $3)
        returning id, moderation_case_id, author_user_id, note, created_at, updated_at
        "#,
    )
    .bind(moderation_case_id)
    .bind(author_user_id)
    .bind(note)
    .fetch_one(pool)
    .await
    .context("failed to add moderation case note")?;

    Ok(note)
}

pub async fn list_moderation_case_notes(
    pool: &PgPool,
    moderation_case_id: i64,
) -> Result<Vec<ModerationCaseNoteRecord>> {
    let notes = sqlx::query_as::<_, ModerationCaseNoteRecord>(
        r#"
        select id, moderation_case_id, author_user_id, note, created_at, updated_at
        from moderation_case_notes
        where moderation_case_id = $1
        order by id asc
        "#,
    )
    .bind(moderation_case_id)
    .fetch_all(pool)
    .await
    .context("failed to list moderation case notes")?;

    Ok(notes)
}

pub async fn record_moderation_action(
    pool: &PgPool,
    draft: ModerationActionDraft<'_>,
) -> Result<ModerationActionRecord> {
    ensure_guild(pool, draft.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin moderation action transaction")?;
    let action = sqlx::query_as::<_, ModerationActionRecord>(
        r#"
        insert into moderation_actions (
            moderation_case_id,
            guild_id,
            action_kind,
            status,
            dry_run,
            result
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, moderation_case_id, guild_id, action_kind, status, dry_run,
                  result, job_id, created_at, updated_at
        "#,
    )
    .bind(draft.moderation_case_id)
    .bind(draft.guild_id)
    .bind(draft.action_kind)
    .bind(draft.status)
    .bind(draft.dry_run)
    .bind(draft.result)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record moderation action")?;

    let action = if !draft.dry_run && draft.status == "queued" {
        let job = sqlx::query_as::<_, JobRecord>(
            r#"
            insert into jobs (job_kind, payload, priority, run_at, max_attempts)
            values ($1, $2, 25, now(), 5)
            returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                      locked_by, locked_at, last_error, created_at, updated_at
            "#,
        )
        .bind(MODERATION_ACTION_JOB_KIND)
        .bind(json!({ "action_id": action.id.to_string() }))
        .fetch_one(&mut *tx)
        .await
        .context("failed to enqueue moderation action job")?;

        sqlx::query_as::<_, ModerationActionRecord>(
            r#"
            update moderation_actions
            set job_id = $2,
                updated_at = now()
            where id = $1
            returning id, moderation_case_id, guild_id, action_kind, status, dry_run,
                      result, job_id, created_at, updated_at
            "#,
        )
        .bind(action.id)
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to link moderation action job")?
    } else {
        action
    };

    audit_moderation_action(
        &mut tx,
        &action,
        "moderation.action.record",
        draft.actor_user_id,
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit moderation action transaction")?;

    Ok(action)
}

pub async fn get_moderation_action_execution(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ModerationActionExecutionRecord>> {
    let action = sqlx::query_as::<_, ModerationActionExecutionRecord>(
        r#"
        select action.id,
               action.moderation_case_id,
               action.guild_id,
               action.action_kind,
               action.status,
               action.dry_run,
               action.result,
               action.job_id,
               moderation_case.target_user_id,
               moderation_case.moderator_user_id,
               moderation_case.case_kind,
               moderation_case.reason,
               coalesce(moderation_case.metadata, '{}'::jsonb) as case_metadata
        from moderation_actions action
        left join moderation_cases moderation_case on moderation_case.id = action.moderation_case_id
        where action.id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to load moderation action execution")?;

    Ok(action)
}

pub async fn update_moderation_action_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    dry_run: bool,
    result: Value,
) -> Result<Option<ModerationActionRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin moderation action status transaction")?;
    let action = sqlx::query_as::<_, ModerationActionRecord>(
        r#"
        update moderation_actions
        set status = $2,
            dry_run = $3,
            result = $4,
            updated_at = now()
        where id = $1
        returning id, moderation_case_id, guild_id, action_kind, status, dry_run,
                  result, job_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(dry_run)
    .bind(result)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update moderation action status")?;

    if let Some(action) = action.as_ref() {
        audit_moderation_action(&mut tx, action, "moderation.action.execute", None).await?;
    }

    tx.commit()
        .await
        .context("failed to commit moderation action status transaction")?;

    Ok(action)
}

pub async fn record_warning_for_moderation_action(
    pool: &PgPool,
    action: &ModerationActionExecutionRecord,
    reason: Option<&str>,
) -> Result<Option<Uuid>> {
    let (Some(case_id), Some(guild_id), Some(target_user_id)) = (
        action.moderation_case_id,
        action.guild_id.as_deref(),
        action.target_user_id.as_deref(),
    ) else {
        return Ok(None);
    };
    ensure_guild(pool, guild_id).await?;
    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into warnings (moderation_case_id, moderation_action_id, guild_id, user_id, reason)
        values ($1, $2, $3, $4, $5)
        on conflict (moderation_action_id) where moderation_action_id is not null
        do update set reason = excluded.reason,
                      updated_at = now()
        returning id
        "#,
    )
    .bind(case_id)
    .bind(action.id)
    .bind(guild_id)
    .bind(target_user_id)
    .bind(reason)
    .fetch_one(pool)
    .await
    .context("failed to record moderation warning")?;

    Ok(Some(id))
}

pub async fn list_welcome_rules(pool: &PgPool, guild_id: &str) -> Result<Vec<WelcomeRuleRecord>> {
    let rules = sqlx::query_as::<_, WelcomeRuleRecord>(
        r#"
        select id, guild_id, channel_id, enabled, template, created_at, updated_at
        from welcome_rules
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list welcome rules")?;

    Ok(rules)
}

pub async fn get_welcome_rule(pool: &PgPool, id: Uuid) -> Result<Option<WelcomeRuleRecord>> {
    let rule = sqlx::query_as::<_, WelcomeRuleRecord>(
        r#"
        select id, guild_id, channel_id, enabled, template, created_at, updated_at
        from welcome_rules
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get welcome rule")?;

    Ok(rule)
}

pub async fn create_welcome_rule(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    template: Value,
    actor_user_id: Option<&str>,
) -> Result<WelcomeRuleRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin welcome rule transaction")?;
    let rule = sqlx::query_as::<_, WelcomeRuleRecord>(
        r#"
        insert into welcome_rules (guild_id, channel_id, template, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(template)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create welcome rule")?;

    audit_onboarding_rule(
        &mut tx,
        OnboardingRuleAudit {
            guild_id: &rule.guild_id,
            actor_user_id,
            action: "onboarding.welcome.create",
            target_type: "welcome_rule",
            rule_id: rule.id,
            channel_id: &rule.channel_id,
            enabled: rule.enabled,
        },
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit welcome rule transaction")?;
    Ok(rule)
}

pub async fn set_welcome_rule_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<WelcomeRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin welcome rule transaction")?;
    let rule = sqlx::query_as::<_, WelcomeRuleRecord>(
        r#"
        update welcome_rules
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update welcome rule")?;

    if let Some(rule) = &rule {
        audit_onboarding_rule(
            &mut tx,
            OnboardingRuleAudit {
                guild_id: &rule.guild_id,
                actor_user_id,
                action: if enabled {
                    "onboarding.welcome.enable"
                } else {
                    "onboarding.welcome.disable"
                },
                target_type: "welcome_rule",
                rule_id: rule.id,
                channel_id: &rule.channel_id,
                enabled: rule.enabled,
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit welcome rule transaction")?;
    Ok(rule)
}

pub async fn update_welcome_rule(
    pool: &PgPool,
    id: Uuid,
    channel_id: &str,
    template: Value,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<WelcomeRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin welcome rule update transaction")?;
    let rule = sqlx::query_as::<_, WelcomeRuleRecord>(
        r#"
        update welcome_rules
        set channel_id = $2,
            template = $3,
            enabled = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(channel_id)
    .bind(template)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update welcome rule")?;

    if let Some(rule) = &rule {
        audit_onboarding_rule(
            &mut tx,
            OnboardingRuleAudit {
                guild_id: &rule.guild_id,
                actor_user_id,
                action: "onboarding.welcome.update",
                target_type: "welcome_rule",
                rule_id: rule.id,
                channel_id: &rule.channel_id,
                enabled: rule.enabled,
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit welcome rule update transaction")?;
    Ok(rule)
}

pub async fn list_goodbye_rules(pool: &PgPool, guild_id: &str) -> Result<Vec<GoodbyeRuleRecord>> {
    let rules = sqlx::query_as::<_, GoodbyeRuleRecord>(
        r#"
        select id, guild_id, channel_id, enabled, template, created_at, updated_at
        from goodbye_rules
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list goodbye rules")?;

    Ok(rules)
}

pub async fn get_goodbye_rule(pool: &PgPool, id: Uuid) -> Result<Option<GoodbyeRuleRecord>> {
    let rule = sqlx::query_as::<_, GoodbyeRuleRecord>(
        r#"
        select id, guild_id, channel_id, enabled, template, created_at, updated_at
        from goodbye_rules
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get goodbye rule")?;

    Ok(rule)
}

pub async fn create_goodbye_rule(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    template: Value,
    actor_user_id: Option<&str>,
) -> Result<GoodbyeRuleRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin goodbye rule transaction")?;
    let rule = sqlx::query_as::<_, GoodbyeRuleRecord>(
        r#"
        insert into goodbye_rules (guild_id, channel_id, template, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(template)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create goodbye rule")?;

    audit_onboarding_rule(
        &mut tx,
        OnboardingRuleAudit {
            guild_id: &rule.guild_id,
            actor_user_id,
            action: "onboarding.goodbye.create",
            target_type: "goodbye_rule",
            rule_id: rule.id,
            channel_id: &rule.channel_id,
            enabled: rule.enabled,
        },
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit goodbye rule transaction")?;
    Ok(rule)
}

pub async fn set_goodbye_rule_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<GoodbyeRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin goodbye rule transaction")?;
    let rule = sqlx::query_as::<_, GoodbyeRuleRecord>(
        r#"
        update goodbye_rules
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update goodbye rule")?;

    if let Some(rule) = &rule {
        audit_onboarding_rule(
            &mut tx,
            OnboardingRuleAudit {
                guild_id: &rule.guild_id,
                actor_user_id,
                action: if enabled {
                    "onboarding.goodbye.enable"
                } else {
                    "onboarding.goodbye.disable"
                },
                target_type: "goodbye_rule",
                rule_id: rule.id,
                channel_id: &rule.channel_id,
                enabled: rule.enabled,
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit goodbye rule transaction")?;
    Ok(rule)
}

pub async fn update_goodbye_rule(
    pool: &PgPool,
    id: Uuid,
    channel_id: &str,
    template: Value,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<GoodbyeRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin goodbye rule update transaction")?;
    let rule = sqlx::query_as::<_, GoodbyeRuleRecord>(
        r#"
        update goodbye_rules
        set channel_id = $2,
            template = $3,
            enabled = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, enabled, template, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(channel_id)
    .bind(template)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update goodbye rule")?;

    if let Some(rule) = &rule {
        audit_onboarding_rule(
            &mut tx,
            OnboardingRuleAudit {
                guild_id: &rule.guild_id,
                actor_user_id,
                action: "onboarding.goodbye.update",
                target_type: "goodbye_rule",
                rule_id: rule.id,
                channel_id: &rule.channel_id,
                enabled: rule.enabled,
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit goodbye rule update transaction")?;
    Ok(rule)
}

pub async fn list_autorole_rules(pool: &PgPool, guild_id: &str) -> Result<Vec<AutoroleRuleRecord>> {
    let rules = sqlx::query_as::<_, AutoroleRuleRecord>(
        r#"
        select id, guild_id, role_id, enabled, config, created_at, updated_at
        from autorole_rules
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list autorole rules")?;

    Ok(rules)
}

pub async fn get_autorole_rule(pool: &PgPool, id: Uuid) -> Result<Option<AutoroleRuleRecord>> {
    let rule = sqlx::query_as::<_, AutoroleRuleRecord>(
        r#"
        select id, guild_id, role_id, enabled, config, created_at, updated_at
        from autorole_rules
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get autorole rule")?;

    Ok(rule)
}

pub async fn create_autorole_rule(
    pool: &PgPool,
    new_rule: NewAutoroleRule<'_>,
) -> Result<AutoroleRuleRecord> {
    ensure_guild(pool, new_rule.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin autorole rule transaction")?;
    let rule = sqlx::query_as::<_, AutoroleRuleRecord>(
        r#"
        insert into autorole_rules (guild_id, role_id, config, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, role_id, enabled, config, created_at, updated_at
        "#,
    )
    .bind(new_rule.guild_id)
    .bind(new_rule.role_id)
    .bind(new_rule.config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create autorole rule")?;

    audit_autorole_rule(
        &mut tx,
        &rule,
        new_rule.actor_user_id,
        "onboarding.autorole.create",
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit autorole rule transaction")?;
    Ok(rule)
}

pub async fn set_autorole_rule_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<AutoroleRuleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin autorole rule transaction")?;
    let rule = sqlx::query_as::<_, AutoroleRuleRecord>(
        r#"
        update autorole_rules
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, role_id, enabled, config, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update autorole rule")?;

    if let Some(rule) = &rule {
        audit_autorole_rule(
            &mut tx,
            rule,
            actor_user_id,
            if enabled {
                "onboarding.autorole.enable"
            } else {
                "onboarding.autorole.disable"
            },
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit autorole rule transaction")?;
    Ok(rule)
}

pub async fn list_autorole_assignments(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<AutoroleAssignmentRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let assignments = sqlx::query_as::<_, AutoroleAssignmentRecord>(
        r#"
        select id, autorole_rule_id, guild_id, user_id, role_id, status, dry_run, job_id, error,
               request_metadata, response_metadata, created_at, updated_at
        from autorole_assignments
        where ($1::text is null or guild_id = $1)
        order by created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list autorole assignments")?;

    Ok(assignments)
}

pub async fn get_autorole_assignment(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AutoroleAssignmentRecord>> {
    let assignment = sqlx::query_as::<_, AutoroleAssignmentRecord>(
        r#"
        select id, autorole_rule_id, guild_id, user_id, role_id, status, dry_run, job_id, error,
               request_metadata, response_metadata, created_at, updated_at
        from autorole_assignments
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get autorole assignment")?;

    Ok(assignment)
}

pub async fn queue_autorole_assignment(
    pool: &PgPool,
    new_assignment: NewAutoroleAssignment<'_>,
) -> Result<(AutoroleAssignmentRecord, JobRecord)> {
    ensure_guild(pool, new_assignment.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin autorole assignment transaction")?;
    let status = if new_assignment.dry_run {
        "dry_run_queued"
    } else {
        "queued"
    };
    let assignment_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into autorole_assignments (
            autorole_rule_id,
            guild_id,
            user_id,
            role_id,
            status,
            dry_run,
            request_metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id
        "#,
    )
    .bind(new_assignment.autorole_rule_id)
    .bind(new_assignment.guild_id)
    .bind(new_assignment.user_id)
    .bind(new_assignment.role_id)
    .bind(status)
    .bind(new_assignment.dry_run)
    .bind(new_assignment.request_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create autorole assignment")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 30, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(AUTOROLE_ASSIGNMENT_JOB_KIND)
    .bind(json!({
        "assignment_id": assignment_id.to_string(),
        "actor_user_id": new_assignment.actor_user_id,
    }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue autorole assignment job")?;

    let assignment = sqlx::query_as::<_, AutoroleAssignmentRecord>(
        r#"
        update autorole_assignments
        set job_id = $2,
            updated_at = now()
        where id = $1
        returning id, autorole_rule_id, guild_id, user_id, role_id, status, dry_run, job_id, error,
                  request_metadata, response_metadata, created_at, updated_at
        "#,
    )
    .bind(assignment_id)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to link autorole assignment job")?;

    audit_autorole_assignment(
        &mut tx,
        &assignment,
        new_assignment.actor_user_id,
        "onboarding.autorole.assignment.queue",
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit autorole assignment transaction")?;
    Ok((assignment, job))
}

pub async fn update_autorole_assignment_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    dry_run: bool,
    response_metadata: Value,
    error: Option<&str>,
) -> Result<Option<AutoroleAssignmentRecord>> {
    let assignment = sqlx::query_as::<_, AutoroleAssignmentRecord>(
        r#"
        update autorole_assignments
        set status = $2,
            dry_run = $3,
            response_metadata = $4,
            error = $5,
            updated_at = now()
        where id = $1
        returning id, autorole_rule_id, guild_id, user_id, role_id, status, dry_run, job_id, error,
                  request_metadata, response_metadata, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(dry_run)
    .bind(response_metadata)
    .bind(error)
    .fetch_optional(pool)
    .await
    .context("failed to update autorole assignment status")?;

    Ok(assignment)
}

pub async fn list_role_panels(pool: &PgPool, guild_id: &str) -> Result<Vec<RolePanelRecord>> {
    let panels = sqlx::query_as::<_, RolePanelRecord>(
        r#"
        select id, guild_id, channel_id, message_id, title, enabled, created_at, updated_at
        from role_panels
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list role panels")?;

    Ok(panels)
}

pub async fn get_role_panel(pool: &PgPool, id: Uuid) -> Result<Option<RolePanelRecord>> {
    let panel = sqlx::query_as::<_, RolePanelRecord>(
        r#"
        select id, guild_id, channel_id, message_id, title, enabled, created_at, updated_at
        from role_panels
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get role panel")?;

    Ok(panel)
}

pub async fn create_role_panel(
    pool: &PgPool,
    guild_id: &str,
    channel_id: Option<&str>,
    title: &str,
    actor_user_id: Option<&str>,
) -> Result<RolePanelRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin role panel transaction")?;
    let panel = sqlx::query_as::<_, RolePanelRecord>(
        r#"
        insert into role_panels (guild_id, channel_id, title, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, channel_id, message_id, title, enabled, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(title)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create role panel")?;

    audit_roles_entity(
        &mut tx,
        &panel.guild_id,
        actor_user_id,
        "roles.panel.create",
        "role_panel",
        panel.id.to_string(),
        json!({ "title": panel.title, "channel_id": panel.channel_id }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit role panel transaction")?;
    Ok(panel)
}

pub async fn set_role_panel_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<RolePanelRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin role panel transaction")?;
    let panel = sqlx::query_as::<_, RolePanelRecord>(
        r#"
        update role_panels
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, title, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update role panel")?;

    if let Some(panel) = &panel {
        audit_roles_entity(
            &mut tx,
            &panel.guild_id,
            actor_user_id,
            if enabled {
                "roles.panel.enable"
            } else {
                "roles.panel.disable"
            },
            "role_panel",
            panel.id.to_string(),
            json!({ "enabled": panel.enabled }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit role panel transaction")?;
    Ok(panel)
}

pub async fn update_role_panel(
    pool: &PgPool,
    id: Uuid,
    channel_id: Option<&str>,
    title: &str,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<RolePanelRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin role panel update transaction")?;
    let panel = sqlx::query_as::<_, RolePanelRecord>(
        r#"
        update role_panels
        set channel_id = $2,
            message_id = case when channel_id is not distinct from $2 then message_id end,
            title = $3,
            enabled = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, title, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(channel_id)
    .bind(title)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update role panel")?;

    if let Some(panel) = &panel {
        audit_roles_entity(
            &mut tx,
            &panel.guild_id,
            actor_user_id,
            "roles.panel.update",
            "role_panel",
            panel.id.to_string(),
            json!({
                "channel_id": panel.channel_id,
                "title": panel.title,
                "enabled": panel.enabled
            }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit role panel update transaction")?;
    Ok(panel)
}

pub async fn materialize_role_panel_webhook_delivery(
    pool: &PgPool,
    webhook_delivery_id: Uuid,
    status: &str,
    dry_run: bool,
    discord_message_id: Option<&str>,
) -> Result<u64> {
    if status != "sent" || dry_run || discord_message_id.is_none() {
        return Ok(0);
    }
    // A receipt can arrive after a pause or channel change. It can only
    // attach to the original destination, and must never unpause the panel.
    let result = sqlx::query(
        r#"
        update role_panels p
        set message_id = d.discord_message_id, updated_at = now()
        from webhook_deliveries d
        where d.id = $1 and d.module_key = 'roles'
          and d.status = 'sent' and not d.dry_run and d.discord_message_id = $2
          and p.id::text = d.request_metadata->>'role_panel_id'
          and p.guild_id = d.guild_id and p.channel_id = d.channel_id
          and nullif(trim(p.message_id), '') is not distinct from
              nullif(trim(d.request_metadata->>'target_discord_message_id'), '')
        "#,
    )
    .bind(webhook_delivery_id)
    .bind(discord_message_id)
    .execute(pool)
    .await
    .context("failed to materialize role panel webhook delivery")?;

    Ok(result.rows_affected())
}

pub struct RolePanelPublishAudit<'a> {
    pub panel: &'a RolePanelRecord,
    pub actor_user_id: Option<&'a str>,
    pub delivery_id: Uuid,
    pub delivery_job_id: Option<Uuid>,
    pub dry_run: bool,
    pub operation: &'a str,
    pub webhook_id: Option<Uuid>,
}

pub async fn audit_role_panel_publish(
    pool: &PgPool,
    audit: RolePanelPublishAudit<'_>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'roles', 'roles.panel.publish.queue', 'role_panel', $3, $4)
        "#,
    )
    .bind(&audit.panel.guild_id)
    .bind(audit.actor_user_id)
    .bind(audit.panel.id.to_string())
    .bind(json!({
        "webhook_delivery_id": audit.delivery_id,
        "webhook_delivery_job_id": audit.delivery_job_id,
        "dry_run": audit.dry_run,
        "operation": audit.operation,
        "channel_id": audit.panel.channel_id.clone(),
        "message_id": audit.panel.message_id.clone(),
        "webhook_id": audit.webhook_id,
    }))
    .execute(pool)
    .await
    .context("failed to audit role panel publish")?;

    Ok(())
}

pub async fn list_role_panel_options(
    pool: &PgPool,
    role_panel_id: Uuid,
) -> Result<Vec<RolePanelOptionRecord>> {
    let options = sqlx::query_as::<_, RolePanelOptionRecord>(
        r#"
        select id, role_panel_id, role_id, label, description, emoji, created_at, updated_at
        from role_panel_options
        where role_panel_id = $1
        order by created_at asc
        "#,
    )
    .bind(role_panel_id)
    .fetch_all(pool)
    .await
    .context("failed to list role panel options")?;

    Ok(options)
}

pub async fn add_role_panel_option(
    pool: &PgPool,
    role_panel_id: Uuid,
    role_id: &str,
    label: &str,
    description: Option<&str>,
    emoji: Option<&str>,
) -> Result<RolePanelOptionRecord> {
    let option = sqlx::query_as::<_, RolePanelOptionRecord>(
        r#"
        insert into role_panel_options (role_panel_id, role_id, label, description, emoji)
        values ($1, $2, $3, $4, $5)
        returning id, role_panel_id, role_id, label, description, emoji, created_at, updated_at
        "#,
    )
    .bind(role_panel_id)
    .bind(role_id)
    .bind(label)
    .bind(description)
    .bind(emoji)
    .fetch_one(pool)
    .await
    .context("failed to add role panel option")?;

    Ok(option)
}

pub async fn list_reaction_roles(pool: &PgPool, guild_id: &str) -> Result<Vec<ReactionRoleRecord>> {
    let roles = sqlx::query_as::<_, ReactionRoleRecord>(
        r#"
        select id, guild_id, channel_id, message_id, role_id, emoji, enabled, created_at, updated_at
        from reaction_roles
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list reaction roles")?;

    Ok(roles)
}

pub async fn matching_reaction_roles(
    pool: &PgPool,
    guild_id: &str,
    channel_id: &str,
    message_id: &str,
    emojis: &[String],
) -> Result<Vec<ReactionRoleRecord>> {
    if emojis.is_empty() {
        return Ok(Vec::new());
    }

    let roles = sqlx::query_as::<_, ReactionRoleRecord>(
        r#"
        select id, guild_id, channel_id, message_id, role_id, emoji, enabled, created_at, updated_at
        from reaction_roles
        where guild_id = $1
          and channel_id = $2
          and message_id = $3
          and emoji = any($4)
          and enabled = true
        order by created_at asc
        "#,
    )
    .bind(guild_id)
    .bind(channel_id)
    .bind(message_id)
    .bind(emojis.to_vec())
    .fetch_all(pool)
    .await
    .context("failed to match reaction roles")?;

    Ok(roles)
}

pub async fn create_reaction_role(
    pool: &PgPool,
    new_reaction_role: NewReactionRole<'_>,
) -> Result<ReactionRoleRecord> {
    ensure_guild(pool, new_reaction_role.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin reaction role transaction")?;
    let role = sqlx::query_as::<_, ReactionRoleRecord>(
        r#"
        insert into reaction_roles (guild_id, channel_id, message_id, role_id, emoji, enabled)
        values ($1, $2, $3, $4, $5, false)
        returning id, guild_id, channel_id, message_id, role_id, emoji, enabled, created_at, updated_at
        "#,
    )
    .bind(new_reaction_role.guild_id)
    .bind(new_reaction_role.channel_id)
    .bind(new_reaction_role.message_id)
    .bind(new_reaction_role.role_id)
    .bind(new_reaction_role.emoji)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create reaction role")?;

    audit_roles_entity(
        &mut tx,
        &role.guild_id,
        new_reaction_role.actor_user_id,
        "roles.reaction.create",
        "reaction_role",
        role.id.to_string(),
        json!({ "channel_id": role.channel_id, "message_id": role.message_id, "role_id": role.role_id, "emoji": role.emoji }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit reaction role transaction")?;
    Ok(role)
}

pub async fn set_reaction_role_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<ReactionRoleRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin reaction role transaction")?;
    let role = sqlx::query_as::<_, ReactionRoleRecord>(
        r#"
        update reaction_roles
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, role_id, emoji, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update reaction role")?;

    if let Some(role) = &role {
        audit_roles_entity(
            &mut tx,
            &role.guild_id,
            actor_user_id,
            if enabled {
                "roles.reaction.enable"
            } else {
                "roles.reaction.disable"
            },
            "reaction_role",
            role.id.to_string(),
            json!({
                "channel_id": role.channel_id,
                "message_id": role.message_id,
                "role_id": role.role_id,
                "emoji": role.emoji,
                "enabled": role.enabled
            }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit reaction role transaction")?;
    Ok(role)
}

pub async fn list_reaction_role_assignments(
    pool: &PgPool,
    guild_id: Option<&str>,
    limit: i64,
) -> Result<Vec<ReactionRoleAssignmentRecord>> {
    let bounded_limit = limit.clamp(1, 200);
    let assignments = sqlx::query_as::<_, ReactionRoleAssignmentRecord>(
        r#"
        select id, reaction_role_id, guild_id, channel_id, message_id, user_id, role_id, emoji,
               action, status, dry_run, job_id, error, request_metadata, response_metadata,
               created_at, updated_at
        from reaction_role_assignments
        where ($1::text is null or guild_id = $1)
        order by created_at desc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(bounded_limit)
    .fetch_all(pool)
    .await
    .context("failed to list reaction role assignments")?;

    Ok(assignments)
}

pub async fn get_reaction_role_assignment(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ReactionRoleAssignmentRecord>> {
    let assignment = sqlx::query_as::<_, ReactionRoleAssignmentRecord>(
        r#"
        select id, reaction_role_id, guild_id, channel_id, message_id, user_id, role_id, emoji,
               action, status, dry_run, job_id, error, request_metadata, response_metadata,
               created_at, updated_at
        from reaction_role_assignments
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get reaction role assignment")?;

    Ok(assignment)
}

pub async fn queue_reaction_role_assignment(
    pool: &PgPool,
    new_assignment: NewReactionRoleAssignment<'_>,
) -> Result<(ReactionRoleAssignmentRecord, JobRecord)> {
    ensure_guild(pool, new_assignment.guild_id).await?;
    if !matches!(new_assignment.action, "add" | "remove") {
        bail!("reaction role assignment action must be add or remove");
    }

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin reaction role assignment transaction")?;
    let status = if new_assignment.dry_run {
        "dry_run_queued"
    } else {
        "queued"
    };
    let assignment_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into reaction_role_assignments (
            reaction_role_id,
            guild_id,
            channel_id,
            message_id,
            user_id,
            role_id,
            emoji,
            action,
            status,
            dry_run,
            request_metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        returning id
        "#,
    )
    .bind(new_assignment.reaction_role_id)
    .bind(new_assignment.guild_id)
    .bind(new_assignment.channel_id)
    .bind(new_assignment.message_id)
    .bind(new_assignment.user_id)
    .bind(new_assignment.role_id)
    .bind(new_assignment.emoji)
    .bind(new_assignment.action)
    .bind(status)
    .bind(new_assignment.dry_run)
    .bind(new_assignment.request_metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create reaction role assignment")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 30, now(), 5)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(REACTION_ROLE_ASSIGNMENT_JOB_KIND)
    .bind(json!({
        "assignment_id": assignment_id.to_string(),
        "actor_user_id": new_assignment.actor_user_id,
    }))
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue reaction role assignment job")?;

    let assignment = sqlx::query_as::<_, ReactionRoleAssignmentRecord>(
        r#"
        update reaction_role_assignments
        set job_id = $2,
            updated_at = now()
        where id = $1
        returning id, reaction_role_id, guild_id, channel_id, message_id, user_id, role_id, emoji,
                  action, status, dry_run, job_id, error, request_metadata, response_metadata,
                  created_at, updated_at
        "#,
    )
    .bind(assignment_id)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to link reaction role assignment job")?;

    audit_reaction_role_assignment(
        &mut tx,
        &assignment,
        new_assignment.actor_user_id,
        "roles.reaction.assignment.queue",
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit reaction role assignment transaction")?;
    Ok((assignment, job))
}

pub async fn update_reaction_role_assignment_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    dry_run: bool,
    response_metadata: Value,
    error: Option<&str>,
) -> Result<Option<ReactionRoleAssignmentRecord>> {
    let assignment = sqlx::query_as::<_, ReactionRoleAssignmentRecord>(
        r#"
        update reaction_role_assignments
        set status = $2,
            dry_run = $3,
            response_metadata = $4,
            error = $5,
            updated_at = now()
        where id = $1
        returning id, reaction_role_id, guild_id, channel_id, message_id, user_id, role_id, emoji,
                  action, status, dry_run, job_id, error, request_metadata, response_metadata,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(dry_run)
    .bind(response_metadata)
    .bind(error)
    .fetch_optional(pool)
    .await
    .context("failed to update reaction role assignment status")?;

    Ok(assignment)
}

pub async fn list_custom_commands(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<CustomCommandRecord>> {
    let commands = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        select id, guild_id, name, enabled, current_version, config, created_at, updated_at
        from custom_commands
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list custom commands")?;

    Ok(commands)
}

pub async fn get_custom_command(pool: &PgPool, id: Uuid) -> Result<Option<CustomCommandRecord>> {
    let command = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        select id, guild_id, name, enabled, current_version, config, created_at, updated_at
        from custom_commands
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get custom command")?;

    Ok(command)
}

pub async fn get_custom_command_version(
    pool: &PgPool,
    custom_command_id: Uuid,
    version: i32,
) -> Result<Option<CustomCommandVersionRecord>> {
    let version = sqlx::query_as::<_, CustomCommandVersionRecord>(
        r#"
        select id, custom_command_id, version, template, created_at, updated_at
        from custom_command_versions
        where custom_command_id = $1 and version = $2
        "#,
    )
    .bind(custom_command_id)
    .bind(version)
    .fetch_optional(pool)
    .await
    .context("failed to get custom command version")?;

    Ok(version)
}

pub async fn create_custom_command(
    pool: &PgPool,
    new_command: NewCustomCommand<'_>,
) -> Result<(CustomCommandRecord, CustomCommandVersionRecord)> {
    ensure_guild(pool, new_command.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin custom command transaction")?;
    let command = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        insert into custom_commands (guild_id, name, enabled, current_version, config)
        values ($1, $2, false, 1, $3)
        returning id, guild_id, name, enabled, current_version, config, created_at, updated_at
        "#,
    )
    .bind(new_command.guild_id)
    .bind(new_command.name)
    .bind(new_command.config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create custom command")?;

    let version = sqlx::query_as::<_, CustomCommandVersionRecord>(
        r#"
        insert into custom_command_versions (custom_command_id, version, template)
        values ($1, 1, $2)
        returning id, custom_command_id, version, template, created_at, updated_at
        "#,
    )
    .bind(command.id)
    .bind(new_command.template)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create custom command version")?;

    audit_commands_entity(
        &mut tx,
        &command.guild_id,
        new_command.actor_user_id,
        "commands.custom.create",
        "custom_command",
        command.id.to_string(),
        json!({ "name": command.name, "version": version.version }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit custom command transaction")?;
    Ok((command, version))
}

pub async fn set_custom_command_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<CustomCommandRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin custom command transaction")?;
    let command = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        update custom_commands
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, enabled, current_version, config, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update custom command")?;

    if let Some(command) = &command {
        audit_commands_entity(
            &mut tx,
            &command.guild_id,
            actor_user_id,
            if enabled {
                "commands.custom.enable"
            } else {
                "commands.custom.disable"
            },
            "custom_command",
            command.id.to_string(),
            json!({ "enabled": command.enabled }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit custom command transaction")?;
    Ok(command)
}

pub async fn update_custom_command(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    config: Value,
    template: Value,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<(CustomCommandRecord, CustomCommandVersionRecord)>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin custom command update transaction")?;
    let Some(current) = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        select id, guild_id, name, enabled, current_version, config, created_at, updated_at
        from custom_commands
        where id = $1
        for update
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to lock custom command")?
    else {
        tx.commit()
            .await
            .context("failed to commit custom command update transaction")?;
        return Ok(None);
    };

    let next_version = current.current_version + 1;
    let command = sqlx::query_as::<_, CustomCommandRecord>(
        r#"
        update custom_commands
        set name = $2,
            enabled = $3,
            current_version = $4,
            config = $5,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, enabled, current_version, config, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(enabled)
    .bind(next_version)
    .bind(config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update custom command")?;

    let version = sqlx::query_as::<_, CustomCommandVersionRecord>(
        r#"
        insert into custom_command_versions (custom_command_id, version, template)
        values ($1, $2, $3)
        returning id, custom_command_id, version, template, created_at, updated_at
        "#,
    )
    .bind(command.id)
    .bind(next_version)
    .bind(template)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create custom command version")?;

    audit_commands_entity(
        &mut tx,
        &command.guild_id,
        actor_user_id,
        "commands.custom.update",
        "custom_command",
        command.id.to_string(),
        json!({
            "name": command.name,
            "enabled": command.enabled,
            "version": version.version,
            "previous_version": current.current_version
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit custom command update transaction")?;
    Ok(Some((command, version)))
}

pub async fn record_custom_command_usage(
    pool: &PgPool,
    custom_command_id: Option<Uuid>,
    guild_id: &str,
    user_id: Option<&str>,
    channel_id: Option<&str>,
    result: &str,
) -> Result<Uuid> {
    ensure_guild(pool, guild_id).await?;

    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into custom_command_usage (custom_command_id, guild_id, user_id, channel_id, result)
        values ($1, $2, $3, $4, $5)
        returning id
        "#,
    )
    .bind(custom_command_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(channel_id)
    .bind(result)
    .fetch_one(pool)
    .await
    .context("failed to record custom command usage")?;

    Ok(id)
}

pub async fn list_aliases(pool: &PgPool, guild_id: &str) -> Result<Vec<AliasRecord>> {
    let aliases = sqlx::query_as::<_, AliasRecord>(
        r#"
        select id, guild_id, alias, target, enabled, created_at, updated_at
        from aliases
        where guild_id = $1
        order by alias asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list aliases")?;

    Ok(aliases)
}

pub async fn get_alias(pool: &PgPool, id: Uuid) -> Result<Option<AliasRecord>> {
    let alias = sqlx::query_as::<_, AliasRecord>(
        r#"
        select id, guild_id, alias, target, enabled, created_at, updated_at
        from aliases
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get alias")?;

    Ok(alias)
}

pub async fn create_alias(
    pool: &PgPool,
    guild_id: &str,
    alias: &str,
    target: &str,
    actor_user_id: Option<&str>,
) -> Result<AliasRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin alias transaction")?;
    let alias = sqlx::query_as::<_, AliasRecord>(
        r#"
        insert into aliases (guild_id, alias, target, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, alias, target, enabled, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(alias)
    .bind(target)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create alias")?;

    audit_commands_entity(
        &mut tx,
        &alias.guild_id,
        actor_user_id,
        "commands.alias.create",
        "alias",
        alias.id.to_string(),
        json!({ "alias": alias.alias, "target": alias.target }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit alias transaction")?;
    Ok(alias)
}

pub async fn update_alias(
    pool: &PgPool,
    id: Uuid,
    alias: &str,
    target: &str,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<AliasRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin alias update transaction")?;
    let alias = sqlx::query_as::<_, AliasRecord>(
        r#"
        update aliases
        set alias = $2,
            target = $3,
            enabled = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, alias, target, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(alias)
    .bind(target)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update alias")?;

    if let Some(alias) = &alias {
        audit_commands_entity(
            &mut tx,
            &alias.guild_id,
            actor_user_id,
            "commands.alias.update",
            "alias",
            alias.id.to_string(),
            json!({
                "alias": alias.alias,
                "target": alias.target,
                "enabled": alias.enabled
            }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit alias update transaction")?;
    Ok(alias)
}

pub async fn list_ticket_categories(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<TicketCategoryRecord>> {
    let categories = sqlx::query_as::<_, TicketCategoryRecord>(
        r#"
        select id, guild_id, name, config, enabled, created_at, updated_at
        from ticket_categories
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list ticket categories")?;

    Ok(categories)
}

pub async fn get_ticket_category(pool: &PgPool, id: Uuid) -> Result<Option<TicketCategoryRecord>> {
    let category = sqlx::query_as::<_, TicketCategoryRecord>(
        r#"
        select id, guild_id, name, config, enabled, created_at, updated_at
        from ticket_categories
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get ticket category")?;

    Ok(category)
}

pub async fn create_ticket_category(
    pool: &PgPool,
    new_category: NewTicketCategory<'_>,
) -> Result<TicketCategoryRecord> {
    ensure_guild(pool, new_category.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin ticket category transaction")?;
    let category = sqlx::query_as::<_, TicketCategoryRecord>(
        r#"
        insert into ticket_categories (guild_id, name, config, enabled)
        values ($1, $2, $3, false)
        returning id, guild_id, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(new_category.guild_id)
    .bind(new_category.name)
    .bind(new_category.config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create ticket category")?;

    audit_tickets_entity(
        &mut tx,
        &category.guild_id,
        new_category.actor_user_id,
        "tickets.category.create",
        "ticket_category",
        category.id.to_string(),
        json!({ "name": category.name }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit ticket category transaction")?;
    Ok(category)
}

pub async fn set_ticket_category_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TicketCategoryRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin ticket category transaction")?;
    let category = sqlx::query_as::<_, TicketCategoryRecord>(
        r#"
        update ticket_categories
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update ticket category")?;

    if let Some(category) = &category {
        audit_tickets_entity(
            &mut tx,
            &category.guild_id,
            actor_user_id,
            if enabled {
                "tickets.category.enable"
            } else {
                "tickets.category.disable"
            },
            "ticket_category",
            category.id.to_string(),
            json!({ "enabled": category.enabled }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit ticket category transaction")?;
    Ok(category)
}

pub async fn update_ticket_category(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    config: Value,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<TicketCategoryRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin ticket category update transaction")?;
    let category = sqlx::query_as::<_, TicketCategoryRecord>(
        r#"
        update ticket_categories
        set name = $2,
            config = $3,
            enabled = $4,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, config, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(config)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update ticket category")?;

    if let Some(category) = &category {
        audit_tickets_entity(
            &mut tx,
            &category.guild_id,
            actor_user_id,
            "tickets.category.update",
            "ticket_category",
            category.id.to_string(),
            json!({
                "name": category.name,
                "enabled": category.enabled,
            }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit ticket category update transaction")?;
    Ok(category)
}

pub async fn list_tickets(pool: &PgPool, guild_id: &str) -> Result<Vec<TicketRecord>> {
    let tickets = sqlx::query_as::<_, TicketRecord>(
        r#"
        select id, ticket_category_id, guild_id, opener_user_id, channel_id, status, subject, created_at, updated_at
        from tickets
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list tickets")?;

    Ok(tickets)
}

pub async fn get_ticket(pool: &PgPool, id: Uuid) -> Result<Option<TicketRecord>> {
    let ticket = sqlx::query_as::<_, TicketRecord>(
        r#"
        select id, ticket_category_id, guild_id, opener_user_id, channel_id, status, subject, created_at, updated_at
        from tickets
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get ticket")?;

    Ok(ticket)
}

pub async fn create_ticket(pool: &PgPool, new_ticket: NewTicket<'_>) -> Result<TicketRecord> {
    ensure_guild(pool, new_ticket.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin ticket transaction")?;
    let ticket = sqlx::query_as::<_, TicketRecord>(
        r#"
        insert into tickets (ticket_category_id, guild_id, opener_user_id, channel_id, status, subject)
        values ($1, $2, $3, $4, $5, $6)
        returning id, ticket_category_id, guild_id, opener_user_id, channel_id, status, subject, created_at, updated_at
        "#,
    )
    .bind(new_ticket.ticket_category_id)
    .bind(new_ticket.guild_id)
    .bind(new_ticket.opener_user_id)
    .bind(new_ticket.channel_id)
    .bind(new_ticket.status)
    .bind(new_ticket.subject)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create ticket")?;

    audit_tickets_entity(
        &mut tx,
        &ticket.guild_id,
        new_ticket.actor_user_id,
        "tickets.ticket.create",
        "ticket",
        ticket.id.to_string(),
        json!({
            "ticket_category_id": ticket.ticket_category_id,
            "opener_user_id": ticket.opener_user_id,
            "status": ticket.status,
            "subject": ticket.subject,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit ticket transaction")?;
    Ok(ticket)
}

pub async fn add_ticket_message(
    pool: &PgPool,
    new_message: NewTicketMessage<'_>,
) -> Result<TicketMessageRecord> {
    let message = sqlx::query_as::<_, TicketMessageRecord>(
        r#"
        insert into ticket_messages (ticket_id, author_user_id, message_id, content_summary)
        values ($1, $2, $3, $4)
        returning id, ticket_id, author_user_id, message_id, content_summary, created_at, updated_at
        "#,
    )
    .bind(new_message.ticket_id)
    .bind(new_message.author_user_id)
    .bind(new_message.message_id)
    .bind(new_message.content_summary)
    .fetch_one(pool)
    .await
    .context("failed to add ticket message")?;

    Ok(message)
}

pub async fn list_forms(pool: &PgPool, guild_id: &str) -> Result<Vec<FormRecord>> {
    let forms = sqlx::query_as::<_, FormRecord>(
        r#"
        select id, guild_id, name, enabled, created_at, updated_at
        from forms
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list forms")?;

    Ok(forms)
}

pub async fn get_form(pool: &PgPool, id: Uuid) -> Result<Option<FormRecord>> {
    let form = sqlx::query_as::<_, FormRecord>(
        r#"
        select id, guild_id, name, enabled, created_at, updated_at
        from forms
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get form")?;

    Ok(form)
}

pub async fn create_form(pool: &PgPool, new_form: NewForm<'_>) -> Result<FormRecord> {
    ensure_guild(pool, new_form.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin form transaction")?;
    let form = sqlx::query_as::<_, FormRecord>(
        r#"
        insert into forms (guild_id, name, enabled)
        values ($1, $2, false)
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(new_form.guild_id)
    .bind(new_form.name)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create form")?;

    audit_tickets_entity(
        &mut tx,
        &form.guild_id,
        new_form.actor_user_id,
        "tickets.form.create",
        "form",
        form.id.to_string(),
        json!({ "name": form.name }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit form transaction")?;
    Ok(form)
}

pub async fn set_form_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<FormRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin form transaction")?;
    let form = sqlx::query_as::<_, FormRecord>(
        r#"
        update forms
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update form")?;

    if let Some(form) = &form {
        audit_tickets_entity(
            &mut tx,
            &form.guild_id,
            actor_user_id,
            if enabled {
                "tickets.form.enable"
            } else {
                "tickets.form.disable"
            },
            "form",
            form.id.to_string(),
            json!({ "enabled": form.enabled }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit form transaction")?;
    Ok(form)
}

pub async fn update_form(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<FormRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin form update transaction")?;
    let form = sqlx::query_as::<_, FormRecord>(
        r#"
        update forms
        set name = $2,
            enabled = $3,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update form")?;

    if let Some(form) = &form {
        audit_tickets_entity(
            &mut tx,
            &form.guild_id,
            actor_user_id,
            "tickets.form.update",
            "form",
            form.id.to_string(),
            json!({
                "name": form.name,
                "enabled": form.enabled,
            }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit form update transaction")?;
    Ok(form)
}

pub async fn list_form_fields(pool: &PgPool, form_id: Uuid) -> Result<Vec<FormFieldRecord>> {
    let fields = sqlx::query_as::<_, FormFieldRecord>(
        r#"
        select id, form_id, field_key, label, field_kind, required, position, created_at, updated_at
        from form_fields
        where form_id = $1
        order by position asc, created_at asc
        "#,
    )
    .bind(form_id)
    .fetch_all(pool)
    .await
    .context("failed to list form fields")?;

    Ok(fields)
}

pub async fn add_form_field(pool: &PgPool, new_field: NewFormField<'_>) -> Result<FormFieldRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin form field transaction")?;
    let guild_id = sqlx::query_scalar::<_, String>("select guild_id from forms where id = $1")
        .bind(new_field.form_id)
        .fetch_optional(&mut *tx)
        .await
        .context("failed to load form for field")?;
    let Some(guild_id) = guild_id else {
        anyhow::bail!("form not found");
    };

    let field = sqlx::query_as::<_, FormFieldRecord>(
        r#"
        insert into form_fields (form_id, field_key, label, field_kind, required, position)
        values ($1, $2, $3, $4, $5, $6)
        returning id, form_id, field_key, label, field_kind, required, position, created_at, updated_at
        "#,
    )
    .bind(new_field.form_id)
    .bind(new_field.field_key)
    .bind(new_field.label)
    .bind(new_field.field_kind)
    .bind(new_field.required)
    .bind(new_field.position)
    .fetch_one(&mut *tx)
    .await
    .context("failed to add form field")?;

    audit_tickets_entity(
        &mut tx,
        &guild_id,
        new_field.actor_user_id,
        "tickets.form_field.create",
        "form_field",
        field.id.to_string(),
        json!({
            "form_id": field.form_id,
            "field_key": field.field_key,
            "field_kind": field.field_kind,
            "required": field.required,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit form field transaction")?;
    Ok(field)
}

pub async fn create_form_submission(
    pool: &PgPool,
    new_submission: NewFormSubmission<'_>,
) -> Result<FormSubmissionRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin form submission transaction")?;
    let guild_id = sqlx::query_scalar::<_, String>("select guild_id from forms where id = $1")
        .bind(new_submission.form_id)
        .fetch_optional(&mut *tx)
        .await
        .context("failed to load form for submission")?;
    let Some(guild_id) = guild_id else {
        anyhow::bail!("form not found");
    };

    let submission = sqlx::query_as::<_, FormSubmissionRecord>(
        r#"
        insert into form_submissions (form_id, submitter_user_id, answers)
        values ($1, $2, $3)
        returning id, form_id, submitter_user_id, answers, created_at, updated_at
        "#,
    )
    .bind(new_submission.form_id)
    .bind(new_submission.submitter_user_id)
    .bind(new_submission.answers)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create form submission")?;

    audit_tickets_entity(
        &mut tx,
        &guild_id,
        new_submission.actor_user_id,
        "tickets.form.submit",
        "form_submission",
        submission.id.to_string(),
        json!({
            "form_id": submission.form_id,
            "submitter_user_id": submission.submitter_user_id,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit form submission transaction")?;
    Ok(submission)
}

pub async fn list_polls(pool: &PgPool, guild_id: &str) -> Result<Vec<PollRecord>> {
    let polls = sqlx::query_as::<_, PollRecord>(
        r#"
        select id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
        from polls
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list polls")?;

    Ok(polls)
}

pub async fn get_poll(pool: &PgPool, id: Uuid) -> Result<Option<PollRecord>> {
    let poll = sqlx::query_as::<_, PollRecord>(
        r#"
        select id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
        from polls
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get poll")?;

    Ok(poll)
}

pub async fn list_poll_options(pool: &PgPool, poll_id: Uuid) -> Result<Vec<PollOptionRecord>> {
    let options = sqlx::query_as::<_, PollOptionRecord>(
        r#"
        select id, poll_id, label, position, created_at, updated_at
        from poll_options
        where poll_id = $1
        order by position asc, created_at asc
        "#,
    )
    .bind(poll_id)
    .fetch_all(pool)
    .await
    .context("failed to list poll options")?;

    Ok(options)
}

pub async fn create_poll(
    pool: &PgPool,
    new_poll: NewPoll<'_>,
    options: &[NewPollOption<'_>],
) -> Result<(PollRecord, Vec<PollOptionRecord>, Option<JobRecord>)> {
    ensure_guild(pool, new_poll.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin poll transaction")?;
    let mut poll = sqlx::query_as::<_, PollRecord>(
        r#"
        insert into polls (guild_id, channel_id, question, multiple_choice, closes_at, status)
        values ($1, $2, $3, $4, $5, 'open')
        returning id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
        "#,
    )
    .bind(new_poll.guild_id)
    .bind(new_poll.channel_id)
    .bind(new_poll.question)
    .bind(new_poll.multiple_choice)
    .bind(new_poll.closes_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create poll")?;

    let mut option_records = Vec::with_capacity(options.len());
    for option in options {
        let option = sqlx::query_as::<_, PollOptionRecord>(
            r#"
            insert into poll_options (poll_id, label, position)
            values ($1, $2, $3)
            returning id, poll_id, label, position, created_at, updated_at
            "#,
        )
        .bind(poll.id)
        .bind(option.label)
        .bind(option.position)
        .fetch_one(&mut *tx)
        .await
        .context("failed to create poll option")?;
        option_records.push(option);
    }

    let close_job = if let Some(closes_at) = poll.closes_at {
        let job = sqlx::query_as::<_, JobRecord>(
            r#"
            insert into jobs (job_kind, payload, priority, run_at, max_attempts)
            values ($1, $2, 15, $3, 3)
            returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                      locked_by, locked_at, last_error, created_at, updated_at
            "#,
        )
        .bind(POLL_CLOSE_JOB_KIND)
        .bind(json!({
            "poll_id": poll.id,
            "actor_user_id": new_poll.actor_user_id,
        }))
        .bind(closes_at)
        .fetch_one(&mut *tx)
        .await
        .context("failed to enqueue poll close job")?;

        poll = sqlx::query_as::<_, PollRecord>(
            r#"
            update polls
            set close_job_id = $2,
                updated_at = now()
            where id = $1
            returning id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
            "#,
        )
        .bind(poll.id)
        .bind(job.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to link poll close job")?;

        Some(job)
    } else {
        None
    };

    audit_polls_entity(
        &mut tx,
        &poll.guild_id,
        new_poll.actor_user_id,
        "polls.poll.create",
        "poll",
        poll.id.to_string(),
        json!({
            "question": poll.question,
            "multiple_choice": poll.multiple_choice,
            "option_count": option_records.len(),
            "close_job_id": close_job.as_ref().map(|job| job.id.to_string()),
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit poll transaction")?;
    Ok((poll, option_records, close_job))
}

pub async fn record_poll_vote(
    pool: &PgPool,
    poll: &PollRecord,
    poll_option_id: Uuid,
    user_id: &str,
    actor_user_id: Option<&str>,
) -> Result<PollVoteRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin poll vote transaction")?;
    let option_poll_id =
        sqlx::query_scalar::<_, Uuid>("select poll_id from poll_options where id = $1")
            .bind(poll_option_id)
            .fetch_optional(&mut *tx)
            .await
            .context("failed to load poll option")?;
    let Some(option_poll_id) = option_poll_id else {
        anyhow::bail!("poll option not found");
    };
    if option_poll_id != poll.id {
        anyhow::bail!("poll option does not belong to poll");
    }

    if !poll.multiple_choice {
        sqlx::query(
            r#"
            delete from poll_votes
            where user_id = $1
              and poll_option_id in (select id from poll_options where poll_id = $2)
            "#,
        )
        .bind(user_id)
        .bind(poll.id)
        .execute(&mut *tx)
        .await
        .context("failed to clear previous single-choice vote")?;
    }

    let vote = sqlx::query_as::<_, PollVoteRecord>(
        r#"
        insert into poll_votes (poll_id, poll_option_id, user_id)
        values ($1, $2, $3)
        on conflict (poll_option_id, user_id)
        do update set updated_at = now()
        returning poll_id, poll_option_id, user_id, created_at, updated_at
        "#,
    )
    .bind(poll.id)
    .bind(poll_option_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record poll vote")?;

    audit_polls_entity(
        &mut tx,
        &poll.guild_id,
        actor_user_id,
        "polls.vote.cast",
        "poll_vote",
        format!("{}:{user_id}", vote.poll_option_id),
        json!({ "poll_id": poll.id, "poll_option_id": vote.poll_option_id, "user_id": vote.user_id }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit poll vote transaction")?;
    Ok(vote)
}

pub async fn poll_results(pool: &PgPool, poll_id: Uuid) -> Result<Vec<PollResultRecord>> {
    let results = sqlx::query_as::<_, PollResultRecord>(
        r#"
        select
          option.id as poll_option_id,
          option.label,
          option.position,
          count(vote.user_id)::bigint as vote_count
        from poll_options option
        left join poll_votes vote on vote.poll_option_id = option.id
        where option.poll_id = $1
        group by option.id, option.label, option.position
        order by option.position asc, option.created_at asc
        "#,
    )
    .bind(poll_id)
    .fetch_all(pool)
    .await
    .context("failed to load poll results")?;

    Ok(results)
}

pub async fn update_poll_message_id(
    pool: &PgPool,
    poll_id: Uuid,
    message_id: &str,
) -> Result<Option<PollRecord>> {
    let poll = sqlx::query_as::<_, PollRecord>(
        r#"
        update polls
        set message_id = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
        "#,
    )
    .bind(poll_id)
    .bind(message_id)
    .fetch_optional(pool)
    .await
    .context("failed to update poll Discord message id")?;

    Ok(poll)
}

pub async fn close_poll(
    pool: &PgPool,
    poll: &PollRecord,
    actor_user_id: Option<&str>,
) -> Result<PollRecord> {
    if poll.status != "open" {
        return Ok(poll.clone());
    }

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin poll close transaction")?;
    let closed = sqlx::query_as::<_, PollRecord>(
        r#"
        update polls
        set status = 'closed', updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, question, multiple_choice, closes_at, status, close_job_id, created_at, updated_at
        "#,
    )
    .bind(poll.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to close poll")?;

    audit_polls_entity(
        &mut tx,
        &closed.guild_id,
        actor_user_id,
        "polls.poll.close",
        "poll",
        closed.id.to_string(),
        json!({
            "question": closed.question,
            "closed_at": closed.updated_at,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit poll close transaction")?;
    Ok(closed)
}

pub async fn list_giveaways(pool: &PgPool, guild_id: &str) -> Result<Vec<GiveawayRecord>> {
    let giveaways = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        select id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        from giveaways
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list giveaways")?;

    Ok(giveaways)
}

pub async fn get_giveaway(pool: &PgPool, id: Uuid) -> Result<Option<GiveawayRecord>> {
    let giveaway = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        select id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        from giveaways
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get giveaway")?;

    Ok(giveaway)
}

pub async fn update_giveaway_message_id(
    pool: &PgPool,
    giveaway_id: Uuid,
    message_id: &str,
) -> Result<Option<GiveawayRecord>> {
    let giveaway = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        update giveaways
        set message_id = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        "#,
    )
    .bind(giveaway_id)
    .bind(message_id)
    .fetch_optional(pool)
    .await
    .context("failed to update giveaway Discord message id")?;

    Ok(giveaway)
}

pub async fn create_giveaway(
    pool: &PgPool,
    new_giveaway: NewGiveaway<'_>,
) -> Result<(GiveawayRecord, JobRecord)> {
    ensure_guild(pool, new_giveaway.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin giveaway transaction")?;
    let mut giveaway = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        insert into giveaways (guild_id, channel_id, prize, winner_count, closes_at, status)
        values ($1, $2, $3, $4, $5, 'open')
        returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        "#,
    )
    .bind(new_giveaway.guild_id)
    .bind(new_giveaway.channel_id)
    .bind(new_giveaway.prize)
    .bind(new_giveaway.winner_count)
    .bind(new_giveaway.closes_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create giveaway")?;

    let job = sqlx::query_as::<_, JobRecord>(
        r#"
        insert into jobs (job_kind, payload, priority, run_at, max_attempts)
        values ($1, $2, 15, $3, 3)
        returning id, job_kind, payload, status, priority, run_at, attempts, max_attempts,
                  locked_by, locked_at, last_error, created_at, updated_at
        "#,
    )
    .bind(GIVEAWAY_LIFECYCLE_JOB_KIND)
    .bind(json!({
        "giveaway_id": giveaway.id,
        "actor_user_id": new_giveaway.actor_user_id,
    }))
    .bind(giveaway.closes_at)
    .fetch_one(&mut *tx)
    .await
    .context("failed to enqueue giveaway lifecycle job")?;

    giveaway = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        update giveaways
        set lifecycle_job_id = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        "#,
    )
    .bind(giveaway.id)
    .bind(job.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to link giveaway lifecycle job")?;

    audit_polls_entity(
        &mut tx,
        &giveaway.guild_id,
        new_giveaway.actor_user_id,
        "polls.giveaway.create",
        "giveaway",
        giveaway.id.to_string(),
        json!({
            "prize": giveaway.prize,
            "winner_count": giveaway.winner_count,
            "closes_at": giveaway.closes_at,
            "lifecycle_job_id": job.id,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit giveaway transaction")?;
    Ok((giveaway, job))
}

pub async fn record_giveaway_entry(
    pool: &PgPool,
    giveaway: &GiveawayRecord,
    user_id: &str,
    actor_user_id: Option<&str>,
) -> Result<GiveawayEntryRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin giveaway entry transaction")?;
    let entry = sqlx::query_as::<_, GiveawayEntryRecord>(
        r#"
        insert into giveaway_entries (giveaway_id, user_id)
        values ($1, $2)
        on conflict (giveaway_id, user_id)
        do update set updated_at = now()
        returning giveaway_id, user_id, created_at, updated_at
        "#,
    )
    .bind(giveaway.id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record giveaway entry")?;

    audit_polls_entity(
        &mut tx,
        &giveaway.guild_id,
        actor_user_id,
        "polls.giveaway.enter",
        "giveaway_entry",
        format!("{}:{user_id}", giveaway.id),
        json!({ "giveaway_id": giveaway.id, "user_id": entry.user_id }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit giveaway entry transaction")?;
    Ok(entry)
}

pub async fn list_giveaway_entries(
    pool: &PgPool,
    giveaway_id: Uuid,
) -> Result<Vec<GiveawayEntryRecord>> {
    let entries = sqlx::query_as::<_, GiveawayEntryRecord>(
        r#"
        select giveaway_id, user_id, created_at, updated_at
        from giveaway_entries
        where giveaway_id = $1
        order by created_at asc
        "#,
    )
    .bind(giveaway_id)
    .fetch_all(pool)
    .await
    .context("failed to list giveaway entries")?;

    Ok(entries)
}

pub async fn list_giveaway_winners(
    pool: &PgPool,
    giveaway_id: Uuid,
) -> Result<Vec<GiveawayWinnerRecord>> {
    let winners = sqlx::query_as::<_, GiveawayWinnerRecord>(
        r#"
        select id, giveaway_id, user_id, selected_at, created_at, updated_at
        from giveaway_winners
        where giveaway_id = $1
        order by selected_at asc, created_at asc
        "#,
    )
    .bind(giveaway_id)
    .fetch_all(pool)
    .await
    .context("failed to list giveaway winners")?;

    Ok(winners)
}

pub async fn disqualify_giveaway_entry(
    pool: &PgPool,
    giveaway: &GiveawayRecord,
    user_id: &str,
    actor_user_id: Option<&str>,
) -> Result<(GiveawayRecord, Option<GiveawayEntryRecord>, i64)> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin giveaway disqualification transaction")?;

    let removed_entry = sqlx::query_as::<_, GiveawayEntryRecord>(
        r#"
        delete from giveaway_entries
        where giveaway_id = $1
          and user_id = $2
        returning giveaway_id, user_id, created_at, updated_at
        "#,
    )
    .bind(giveaway.id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to remove giveaway entry")?;

    let removed_winners = sqlx::query_scalar::<_, i64>(
        r#"
        with deleted as (
            delete from giveaway_winners
            where giveaway_id = $1
              and user_id = $2
            returning id
        )
        select count(*)::bigint from deleted
        "#,
    )
    .bind(giveaway.id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to remove giveaway winner")?;

    let updated = if removed_entry.is_some() || removed_winners > 0 {
        sqlx::query_as::<_, GiveawayRecord>(
            r#"
            update giveaways
            set status = case
                    when $2 > 0 and status = 'drawn' then 'closed'
                    else status
                end,
                updated_at = now()
            where id = $1
            returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
            "#,
        )
        .bind(giveaway.id)
        .bind(removed_winners)
        .fetch_one(&mut *tx)
        .await
        .context("failed to update giveaway after disqualification")?
    } else {
        sqlx::query_as::<_, GiveawayRecord>(
            r#"
            select id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
            from giveaways
            where id = $1
            "#,
        )
        .bind(giveaway.id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to reload giveaway after disqualification")?
    };

    audit_polls_entity(
        &mut tx,
        &updated.guild_id,
        actor_user_id,
        "polls.giveaway.entry_disqualify",
        "giveaway_entry",
        format!("{}:{user_id}", giveaway.id),
        json!({
            "giveaway_id": giveaway.id,
            "user_id": user_id,
            "entry_removed": removed_entry.is_some(),
            "winner_records_removed": removed_winners,
            "status_after": updated.status,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit giveaway disqualification transaction")?;
    Ok((updated, removed_entry, removed_winners))
}

pub async fn close_giveaway(
    pool: &PgPool,
    giveaway: &GiveawayRecord,
    actor_user_id: Option<&str>,
) -> Result<GiveawayRecord> {
    if giveaway.status != "open" {
        return Ok(giveaway.clone());
    }

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin giveaway close transaction")?;
    let closed = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        update giveaways
        set status = 'closed', updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        "#,
    )
    .bind(giveaway.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to close giveaway")?;

    audit_polls_entity(
        &mut tx,
        &closed.guild_id,
        actor_user_id,
        "polls.giveaway.close",
        "giveaway",
        closed.id.to_string(),
        json!({
            "prize": closed.prize,
            "closed_at": closed.updated_at,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit giveaway close transaction")?;
    Ok(closed)
}

pub async fn draw_giveaway_winners(
    pool: &PgPool,
    giveaway: &GiveawayRecord,
    actor_user_id: Option<&str>,
    reroll: bool,
) -> Result<(GiveawayRecord, Vec<GiveawayWinnerRecord>)> {
    if giveaway.status == "open" {
        bail!("giveaway must be closed before drawing winners");
    }

    let existing = list_giveaway_winners(pool, giveaway.id).await?;
    if !reroll && !existing.is_empty() {
        return Ok((giveaway.clone(), existing));
    }

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin giveaway draw transaction")?;
    let previous_winners = if reroll {
        existing
            .iter()
            .map(|winner| winner.user_id.clone())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    if reroll {
        sqlx::query("delete from giveaway_winners where giveaway_id = $1")
            .bind(giveaway.id)
            .execute(&mut *tx)
            .await
            .context("failed to clear previous giveaway winners")?;
    }

    let mut candidates = sqlx::query_scalar::<_, String>(
        r#"
        select user_id
        from giveaway_entries
        where giveaway_id = $1
          and (cardinality($2::text[]) = 0 or not (user_id = any($2::text[])))
        order by random()
        limit $3
        "#,
    )
    .bind(giveaway.id)
    .bind(&previous_winners)
    .bind(giveaway.winner_count as i64)
    .fetch_all(&mut *tx)
    .await
    .context("failed to select giveaway winners")?;

    if candidates.is_empty() && !previous_winners.is_empty() {
        candidates = sqlx::query_scalar::<_, String>(
            r#"
            select user_id
            from giveaway_entries
            where giveaway_id = $1
            order by random()
            limit $2
            "#,
        )
        .bind(giveaway.id)
        .bind(giveaway.winner_count as i64)
        .fetch_all(&mut *tx)
        .await
        .context("failed to select fallback giveaway winners")?;
    }

    if candidates.is_empty() {
        bail!("giveaway has no entries to draw from");
    }

    let mut winners = Vec::with_capacity(candidates.len());
    for user_id in candidates {
        let winner = sqlx::query_as::<_, GiveawayWinnerRecord>(
            r#"
            insert into giveaway_winners (giveaway_id, user_id)
            values ($1, $2)
            returning id, giveaway_id, user_id, selected_at, created_at, updated_at
            "#,
        )
        .bind(giveaway.id)
        .bind(&user_id)
        .fetch_one(&mut *tx)
        .await
        .context("failed to record giveaway winner")?;
        winners.push(winner);
    }

    let drawn = sqlx::query_as::<_, GiveawayRecord>(
        r#"
        update giveaways
        set status = 'drawn', updated_at = now()
        where id = $1
        returning id, guild_id, channel_id, message_id, prize, winner_count, closes_at, status, lifecycle_job_id, created_at, updated_at
        "#,
    )
    .bind(giveaway.id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to mark giveaway drawn")?;

    audit_polls_entity(
        &mut tx,
        &drawn.guild_id,
        actor_user_id,
        if reroll {
            "polls.giveaway.reroll"
        } else {
            "polls.giveaway.draw"
        },
        "giveaway",
        drawn.id.to_string(),
        json!({
            "prize": drawn.prize,
            "winner_count": winners.len(),
            "winners": winners.iter().map(|winner| winner.user_id.as_str()).collect::<Vec<_>>(),
            "previous_winners": previous_winners,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit giveaway draw transaction")?;
    Ok((drawn, winners))
}

pub async fn audit_polls_delivery(
    pool: &PgPool,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: &str,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'polls', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(pool)
    .await
    .context("failed to audit polls Discord delivery")?;

    Ok(())
}

pub async fn get_xp_settings(pool: &PgPool, guild_id: &str) -> Result<Option<XpSettingsRecord>> {
    let settings = sqlx::query_as::<_, XpSettingsRecord>(
        r#"
        select guild_id, settings, created_at, updated_at
        from xp_settings
        where guild_id = $1
        "#,
    )
    .bind(guild_id)
    .fetch_optional(pool)
    .await
    .context("failed to get xp settings")?;

    Ok(settings)
}

pub async fn upsert_xp_settings(
    pool: &PgPool,
    guild_id: &str,
    settings: Value,
    actor_user_id: Option<&str>,
) -> Result<XpSettingsRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin xp settings transaction")?;
    let settings = sqlx::query_as::<_, XpSettingsRecord>(
        r#"
        insert into xp_settings (guild_id, settings)
        values ($1, $2)
        on conflict (guild_id)
        do update set settings = excluded.settings,
                      updated_at = now()
        returning guild_id, settings, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(settings)
    .fetch_one(&mut *tx)
    .await
    .context("failed to upsert xp settings")?;

    audit_levels_entity(
        &mut tx,
        &settings.guild_id,
        actor_user_id,
        "levels.settings.upsert",
        "xp_settings",
        settings.guild_id.clone(),
        json!({ "settings": settings.settings }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit xp settings transaction")?;
    Ok(settings)
}

pub async fn get_member_xp(
    pool: &PgPool,
    guild_id: &str,
    user_id: &str,
) -> Result<Option<MemberXpRecord>> {
    let member = sqlx::query_as::<_, MemberXpRecord>(
        r#"
        select guild_id, user_id, xp, level, last_gain_at, created_at, updated_at
        from member_xp
        where guild_id = $1 and user_id = $2
        "#,
    )
    .bind(guild_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("failed to get member xp")?;

    Ok(member)
}

pub async fn record_xp_award(
    pool: &PgPool,
    award: NewXpAward<'_>,
) -> Result<(XpEventRecord, MemberXpRecord)> {
    ensure_guild(pool, award.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin xp award transaction")?;
    let event = sqlx::query_as::<_, XpEventRecord>(
        r#"
        insert into xp_events (guild_id, user_id, channel_id, amount, reason)
        values ($1, $2, $3, $4, $5)
        returning id, guild_id, user_id, channel_id, amount, reason, created_at, updated_at
        "#,
    )
    .bind(award.guild_id)
    .bind(award.user_id)
    .bind(award.channel_id)
    .bind(award.amount)
    .bind(award.reason)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record xp event")?;

    let member = sqlx::query_as::<_, MemberXpRecord>(
        r#"
        insert into member_xp (guild_id, user_id, xp, level, last_gain_at)
        values ($1, $2, $3, $4, now())
        on conflict (guild_id, user_id)
        do update set xp = excluded.xp,
                      level = excluded.level,
                      last_gain_at = now(),
                      updated_at = now()
        returning guild_id, user_id, xp, level, last_gain_at, created_at, updated_at
        "#,
    )
    .bind(award.guild_id)
    .bind(award.user_id)
    .bind(award.new_xp)
    .bind(award.new_level)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update member xp")?;

    audit_levels_entity(
        &mut tx,
        &event.guild_id,
        award.actor_user_id,
        "levels.xp.award",
        "xp_event",
        event.id.to_string(),
        json!({
            "user_id": event.user_id,
            "amount": event.amount,
            "new_xp": member.xp,
            "new_level": member.level,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit xp award transaction")?;
    Ok((event, member))
}

pub async fn leaderboard(pool: &PgPool, guild_id: &str, limit: i64) -> Result<Vec<MemberXpRecord>> {
    let members = sqlx::query_as::<_, MemberXpRecord>(
        r#"
        select guild_id, user_id, xp, level, last_gain_at, created_at, updated_at
        from member_xp
        where guild_id = $1
        order by xp desc, updated_at asc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .context("failed to read xp leaderboard")?;

    Ok(members)
}

pub async fn list_level_roles(pool: &PgPool, guild_id: &str) -> Result<Vec<LevelRoleRecord>> {
    let roles = sqlx::query_as::<_, LevelRoleRecord>(
        r#"
        select id, guild_id, level, role_id, created_at, updated_at
        from level_roles
        where guild_id = $1
        order by level asc, role_id asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list level roles")?;

    Ok(roles)
}

pub async fn create_level_role(
    pool: &PgPool,
    new_role: NewLevelRole<'_>,
) -> Result<LevelRoleRecord> {
    ensure_guild(pool, new_role.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin level role transaction")?;
    let role = sqlx::query_as::<_, LevelRoleRecord>(
        r#"
        insert into level_roles (guild_id, level, role_id)
        values ($1, $2, $3)
        on conflict (guild_id, level, role_id)
        do update set updated_at = now()
        returning id, guild_id, level, role_id, created_at, updated_at
        "#,
    )
    .bind(new_role.guild_id)
    .bind(new_role.level)
    .bind(new_role.role_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create level role")?;

    audit_levels_entity(
        &mut tx,
        &role.guild_id,
        new_role.actor_user_id,
        "levels.role.create",
        "level_role",
        role.id.to_string(),
        json!({ "level": role.level, "role_id": role.role_id }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit level role transaction")?;
    Ok(role)
}

pub async fn list_birthdays(pool: &PgPool, guild_id: &str) -> Result<Vec<BirthdayRecord>> {
    let birthdays = sqlx::query_as::<_, BirthdayRecord>(
        r#"
        select guild_id, user_id, month, day, timezone, privacy, created_at, updated_at
        from birthdays
        where guild_id = $1
        order by month asc, day asc, user_id asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list birthdays")?;

    Ok(birthdays)
}

pub async fn get_birthday(
    pool: &PgPool,
    guild_id: &str,
    user_id: &str,
) -> Result<Option<BirthdayRecord>> {
    let birthday = sqlx::query_as::<_, BirthdayRecord>(
        r#"
        select guild_id, user_id, month, day, timezone, privacy, created_at, updated_at
        from birthdays
        where guild_id = $1 and user_id = $2
        "#,
    )
    .bind(guild_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("failed to get birthday")?;

    Ok(birthday)
}

pub async fn upsert_birthday(pool: &PgPool, birthday: NewBirthday<'_>) -> Result<BirthdayRecord> {
    ensure_guild(pool, birthday.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin birthday transaction")?;
    let birthday_record = sqlx::query_as::<_, BirthdayRecord>(
        r#"
        insert into birthdays (guild_id, user_id, month, day, timezone, privacy)
        values ($1, $2, $3, $4, $5, $6)
        on conflict (guild_id, user_id)
        do update set month = excluded.month,
                      day = excluded.day,
                      timezone = excluded.timezone,
                      privacy = excluded.privacy,
                      updated_at = now()
        returning guild_id, user_id, month, day, timezone, privacy, created_at, updated_at
        "#,
    )
    .bind(birthday.guild_id)
    .bind(birthday.user_id)
    .bind(birthday.month)
    .bind(birthday.day)
    .bind(birthday.timezone)
    .bind(birthday.privacy)
    .fetch_one(&mut *tx)
    .await
    .context("failed to upsert birthday")?;

    audit_birthdays_entity(
        &mut tx,
        &birthday_record.guild_id,
        birthday.actor_user_id,
        "birthdays.profile.upsert",
        "birthday",
        birthday_record.user_id.clone(),
        json!({
            "user_id": birthday_record.user_id,
            "month": birthday_record.month,
            "day": birthday_record.day,
            "privacy": birthday_record.privacy,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit birthday transaction")?;
    Ok(birthday_record)
}

pub async fn record_birthday_announcement(
    pool: &PgPool,
    guild_id: &str,
    user_id: &str,
    channel_id: &str,
    announced_for: NaiveDate,
    webhook_delivery_id: Option<Uuid>,
    actor_user_id: Option<&str>,
) -> Result<BirthdayAnnouncementRecord> {
    ensure_guild(pool, guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin birthday announcement transaction")?;
    let announcement = sqlx::query_as::<_, BirthdayAnnouncementRecord>(
        r#"
        insert into birthday_announcements (guild_id, user_id, channel_id, announced_for, webhook_delivery_id)
        values ($1, $2, $3, $4, $5)
        returning id, guild_id, user_id, channel_id, announced_for, webhook_delivery_id, created_at, updated_at
        "#,
    )
    .bind(guild_id)
    .bind(user_id)
    .bind(channel_id)
    .bind(announced_for)
    .bind(webhook_delivery_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record birthday announcement")?;

    audit_birthdays_entity(
        &mut tx,
        &announcement.guild_id,
        actor_user_id,
        "birthdays.announcement.create",
        "birthday_announcement",
        announcement.id.to_string(),
        json!({
            "user_id": announcement.user_id,
            "channel_id": announcement.channel_id,
            "announced_for": announcement.announced_for,
            "webhook_delivery_id": announcement.webhook_delivery_id,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit birthday announcement transaction")?;
    Ok(announcement)
}

pub async fn get_member_reputation(
    pool: &PgPool,
    guild_id: &str,
    user_id: &str,
) -> Result<Option<MemberReputationRecord>> {
    let member = sqlx::query_as::<_, MemberReputationRecord>(
        r#"
        select guild_id, user_id, reputation, created_at, updated_at
        from member_reputation
        where guild_id = $1 and user_id = $2
        "#,
    )
    .bind(guild_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("failed to get member reputation")?;

    Ok(member)
}

pub async fn record_reputation_event(
    pool: &PgPool,
    event: NewReputationEvent<'_>,
) -> Result<(ReputationEventRecord, MemberReputationRecord)> {
    ensure_guild(pool, event.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin reputation transaction")?;
    let reputation_event = sqlx::query_as::<_, ReputationEventRecord>(
        r#"
        insert into reputation_events (guild_id, giver_user_id, target_user_id, amount, reason)
        values ($1, $2, $3, $4, $5)
        returning id, guild_id, giver_user_id, target_user_id, amount, reason, created_at, updated_at
        "#,
    )
    .bind(event.guild_id)
    .bind(event.giver_user_id)
    .bind(event.target_user_id)
    .bind(event.amount)
    .bind(event.reason)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record reputation event")?;

    let member = sqlx::query_as::<_, MemberReputationRecord>(
        r#"
        insert into member_reputation (guild_id, user_id, reputation)
        values ($1, $2, $3)
        on conflict (guild_id, user_id)
        do update set reputation = excluded.reputation,
                      updated_at = now()
        returning guild_id, user_id, reputation, created_at, updated_at
        "#,
    )
    .bind(event.guild_id)
    .bind(event.target_user_id)
    .bind(event.new_reputation)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update member reputation")?;

    audit_reputation_entity(
        &mut tx,
        &reputation_event.guild_id,
        event.actor_user_id,
        "reputation.event.create",
        "reputation_event",
        reputation_event.id.to_string(),
        json!({
            "target_user_id": reputation_event.target_user_id,
            "amount": reputation_event.amount,
            "new_reputation": member.reputation,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit reputation transaction")?;
    Ok((reputation_event, member))
}

pub async fn reputation_leaderboard(
    pool: &PgPool,
    guild_id: &str,
    limit: i64,
) -> Result<Vec<MemberReputationRecord>> {
    let members = sqlx::query_as::<_, MemberReputationRecord>(
        r#"
        select guild_id, user_id, reputation, created_at, updated_at
        from member_reputation
        where guild_id = $1
        order by reputation desc, updated_at asc
        limit $2
        "#,
    )
    .bind(guild_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    .context("failed to read reputation leaderboard")?;

    Ok(members)
}

pub async fn get_economy_account(
    pool: &PgPool,
    guild_id: &str,
    user_id: &str,
) -> Result<Option<EconomyAccountRecord>> {
    let account = sqlx::query_as::<_, EconomyAccountRecord>(
        r#"
        select guild_id, user_id, balance, created_at, updated_at
        from economy_accounts
        where guild_id = $1 and user_id = $2
        "#,
    )
    .bind(guild_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("failed to get economy account")?;

    Ok(account)
}

pub async fn record_economy_transaction(
    pool: &PgPool,
    transaction: NewEconomyTransaction<'_>,
) -> Result<(EconomyTransactionRecord, EconomyAccountRecord)> {
    ensure_guild(pool, transaction.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin economy transaction")?;
    let economy_transaction = sqlx::query_as::<_, EconomyTransactionRecord>(
        r#"
        insert into economy_transactions (guild_id, user_id, amount, reason, metadata)
        values ($1, $2, $3, $4, $5)
        returning id, guild_id, user_id, amount, reason, metadata, created_at, updated_at
        "#,
    )
    .bind(transaction.guild_id)
    .bind(transaction.user_id)
    .bind(transaction.amount)
    .bind(transaction.reason)
    .bind(transaction.metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to record economy transaction")?;

    let account = sqlx::query_as::<_, EconomyAccountRecord>(
        r#"
        insert into economy_accounts (guild_id, user_id, balance)
        values ($1, $2, $3)
        on conflict (guild_id, user_id)
        do update set balance = excluded.balance,
                      updated_at = now()
        returning guild_id, user_id, balance, created_at, updated_at
        "#,
    )
    .bind(transaction.guild_id)
    .bind(transaction.user_id)
    .bind(transaction.new_balance)
    .fetch_one(&mut *tx)
    .await
    .context("failed to update economy account")?;

    audit_reputation_entity(
        &mut tx,
        &economy_transaction.guild_id,
        transaction.actor_user_id,
        "reputation.economy.transaction",
        "economy_transaction",
        economy_transaction.id.to_string(),
        json!({
            "user_id": economy_transaction.user_id,
            "amount": economy_transaction.amount,
            "new_balance": account.balance,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit economy transaction")?;
    Ok((economy_transaction, account))
}

pub async fn list_economy_shop_items(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<EconomyShopItemRecord>> {
    let items = sqlx::query_as::<_, EconomyShopItemRecord>(
        r#"
        select id, guild_id, name, price, config, enabled, created_at, updated_at
        from economy_shop_items
        where guild_id = $1
        order by name asc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list economy shop items")?;

    Ok(items)
}

pub async fn create_economy_shop_item(
    pool: &PgPool,
    new_item: NewEconomyShopItem<'_>,
) -> Result<EconomyShopItemRecord> {
    ensure_guild(pool, new_item.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin economy shop transaction")?;
    let item = sqlx::query_as::<_, EconomyShopItemRecord>(
        r#"
        insert into economy_shop_items (guild_id, name, price, config, enabled)
        values ($1, $2, $3, $4, false)
        returning id, guild_id, name, price, config, enabled, created_at, updated_at
        "#,
    )
    .bind(new_item.guild_id)
    .bind(new_item.name)
    .bind(new_item.price)
    .bind(new_item.config)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create economy shop item")?;

    audit_reputation_entity(
        &mut tx,
        &item.guild_id,
        new_item.actor_user_id,
        "reputation.economy.shop.create",
        "economy_shop_item",
        item.id.to_string(),
        json!({ "name": item.name, "price": item.price }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit economy shop transaction")?;
    Ok(item)
}

pub async fn set_economy_shop_item_enabled(
    pool: &PgPool,
    id: Uuid,
    enabled: bool,
    actor_user_id: Option<&str>,
) -> Result<Option<EconomyShopItemRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin economy shop transaction")?;
    let item = sqlx::query_as::<_, EconomyShopItemRecord>(
        r#"
        update economy_shop_items
        set enabled = $2,
            updated_at = now()
        where id = $1
        returning id, guild_id, name, price, config, enabled, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(enabled)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update economy shop item")?;

    if let Some(item) = &item {
        audit_reputation_entity(
            &mut tx,
            &item.guild_id,
            actor_user_id,
            if enabled {
                "reputation.economy.shop.enable"
            } else {
                "reputation.economy.shop.disable"
            },
            "economy_shop_item",
            item.id.to_string(),
            json!({ "enabled": item.enabled }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit economy shop transaction")?;
    Ok(item)
}

pub async fn list_music_queues(pool: &PgPool, guild_id: &str) -> Result<Vec<MusicQueueRecord>> {
    let queues = sqlx::query_as::<_, MusicQueueRecord>(
        r#"
        select id, guild_id, voice_channel_id, text_channel_id, status, created_at, updated_at
        from music_queues
        where guild_id = $1
        order by created_at desc
        "#,
    )
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .context("failed to list music queues")?;

    Ok(queues)
}

pub async fn get_music_queue(pool: &PgPool, id: Uuid) -> Result<Option<MusicQueueRecord>> {
    let queue = sqlx::query_as::<_, MusicQueueRecord>(
        r#"
        select id, guild_id, voice_channel_id, text_channel_id, status, created_at, updated_at
        from music_queues
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("failed to get music queue")?;

    Ok(queue)
}

pub async fn create_music_queue(
    pool: &PgPool,
    new_queue: NewMusicQueue<'_>,
) -> Result<MusicQueueRecord> {
    ensure_guild(pool, new_queue.guild_id).await?;

    let mut tx = pool
        .begin()
        .await
        .context("failed to begin music queue transaction")?;
    let queue = sqlx::query_as::<_, MusicQueueRecord>(
        r#"
        insert into music_queues (guild_id, voice_channel_id, text_channel_id, status)
        values ($1, $2, $3, 'idle')
        returning id, guild_id, voice_channel_id, text_channel_id, status, created_at, updated_at
        "#,
    )
    .bind(new_queue.guild_id)
    .bind(new_queue.voice_channel_id)
    .bind(new_queue.text_channel_id)
    .fetch_one(&mut *tx)
    .await
    .context("failed to create music queue")?;

    audit_music_entity(
        &mut tx,
        &queue.guild_id,
        new_queue.actor_user_id,
        "music.queue.create",
        "music_queue",
        queue.id.to_string(),
        json!({
            "voice_channel_id": queue.voice_channel_id,
            "text_channel_id": queue.text_channel_id,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit music queue transaction")?;
    Ok(queue)
}

pub async fn list_music_tracks(pool: &PgPool, queue_id: Uuid) -> Result<Vec<MusicTrackRecord>> {
    let tracks = sqlx::query_as::<_, MusicTrackRecord>(
        r#"
        select id, queue_id, requester_user_id, source_url, title, duration_seconds, position, status, metadata, created_at, updated_at
        from music_tracks
        where queue_id = $1
        order by position asc, created_at asc
        "#,
    )
    .bind(queue_id)
    .fetch_all(pool)
    .await
    .context("failed to list music tracks")?;

    Ok(tracks)
}

pub async fn add_music_track(
    pool: &PgPool,
    new_track: NewMusicTrack<'_>,
) -> Result<MusicTrackRecord> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin music track transaction")?;
    let queue = sqlx::query_as::<_, MusicQueueRecord>(
        r#"
        select id, guild_id, voice_channel_id, text_channel_id, status, created_at, updated_at
        from music_queues
        where id = $1
        "#,
    )
    .bind(new_track.queue_id)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to load music queue")?;
    let Some(queue) = queue else {
        anyhow::bail!("music queue not found");
    };

    let track = sqlx::query_as::<_, MusicTrackRecord>(
        r#"
        insert into music_tracks (
            queue_id,
            requester_user_id,
            source_url,
            title,
            duration_seconds,
            position,
            status,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6, 'queued', $7)
        returning id, queue_id, requester_user_id, source_url, title, duration_seconds, position, status, metadata, created_at, updated_at
        "#,
    )
    .bind(new_track.queue_id)
    .bind(new_track.requester_user_id)
    .bind(new_track.source_url)
    .bind(new_track.title)
    .bind(new_track.duration_seconds)
    .bind(new_track.position)
    .bind(new_track.metadata)
    .fetch_one(&mut *tx)
    .await
    .context("failed to add music track")?;

    audit_music_entity(
        &mut tx,
        &queue.guild_id,
        new_track.actor_user_id,
        "music.track.add",
        "music_track",
        track.id.to_string(),
        json!({
            "queue_id": track.queue_id,
            "requester_user_id": track.requester_user_id,
            "source_url": track.source_url,
            "title": track.title,
        }),
    )
    .await?;

    tx.commit()
        .await
        .context("failed to commit music track transaction")?;
    Ok(track)
}

pub async fn set_music_track_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    actor_user_id: Option<&str>,
) -> Result<Option<MusicTrackRecord>> {
    let mut tx = pool
        .begin()
        .await
        .context("failed to begin music track transaction")?;
    let track = sqlx::query_as::<_, MusicTrackRecord>(
        r#"
        update music_tracks
        set status = $2,
            updated_at = now()
        where id = $1
        returning id, queue_id, requester_user_id, source_url, title, duration_seconds, position, status, metadata, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .fetch_optional(&mut *tx)
    .await
    .context("failed to update music track status")?;

    if let Some(track) = &track {
        let guild_id =
            sqlx::query_scalar::<_, String>("select guild_id from music_queues where id = $1")
                .bind(track.queue_id)
                .fetch_one(&mut *tx)
                .await
                .context("failed to load music queue guild")?;
        audit_music_entity(
            &mut tx,
            &guild_id,
            actor_user_id,
            "music.track.status",
            "music_track",
            track.id.to_string(),
            json!({ "status": track.status }),
        )
        .await?;
    }

    tx.commit()
        .await
        .context("failed to commit music track transaction")?;
    Ok(track)
}

async fn audit_moderation_case(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    case: &ModerationCaseRecord,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'moderation',
            $3,
            'moderation_case',
            $4,
            jsonb_build_object(
                'target_user_id', $5,
                'case_kind', $6,
                'status', $7
            )
        )
        "#,
    )
    .bind(&case.guild_id)
    .bind(&case.moderator_user_id)
    .bind(action)
    .bind(case.id.to_string())
    .bind(&case.target_user_id)
    .bind(&case.case_kind)
    .bind(&case.status)
    .execute(&mut **tx)
    .await
    .context("failed to audit moderation case")?;

    Ok(())
}

async fn audit_moderation_action(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    record: &ModerationActionRecord,
    audit_action: &str,
    actor_user_id: Option<&str>,
) -> Result<()> {
    let Some(guild_id) = record.guild_id.as_deref() else {
        return Ok(());
    };
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $9,
            'moderation',
            $2,
            'moderation_action',
            $3,
            jsonb_build_object(
                'moderation_case_id', $4,
                'action_kind', $5,
                'status', $6,
                'dry_run', $7,
                'job_id', $8
            )
        )
        "#,
    )
    .bind(guild_id)
    .bind(audit_action)
    .bind(record.id.to_string())
    .bind(record.moderation_case_id)
    .bind(&record.action_kind)
    .bind(&record.status)
    .bind(record.dry_run)
    .bind(record.job_id.map(|id| id.to_string()))
    .bind(actor_user_id)
    .execute(&mut **tx)
    .await
    .context("failed to audit moderation action")?;

    Ok(())
}

async fn audit_roles_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'roles', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit roles change")?;

    Ok(())
}

async fn audit_commands_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'commands', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit commands change")?;

    Ok(())
}

async fn audit_tickets_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'tickets', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit tickets change")?;

    Ok(())
}

async fn audit_polls_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'polls', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit polls change")?;

    Ok(())
}

async fn audit_levels_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'levels', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit levels change")?;

    Ok(())
}

async fn audit_birthdays_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'birthdays', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit birthdays change")?;

    Ok(())
}

async fn audit_reputation_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'reputation', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit reputation change")?;

    Ok(())
}

async fn audit_music_entity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    actor_user_id: Option<&str>,
    action: &str,
    target_type: &str,
    target_id: String,
    metadata: Value,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values ($1, $2, 'music', $3, $4, $5, $6)
        "#,
    )
    .bind(guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .context("failed to audit music change")?;

    Ok(())
}

struct OnboardingRuleAudit<'a> {
    guild_id: &'a str,
    actor_user_id: Option<&'a str>,
    action: &'a str,
    target_type: &'a str,
    rule_id: Uuid,
    channel_id: &'a str,
    enabled: bool,
}

async fn audit_onboarding_rule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    audit: OnboardingRuleAudit<'_>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'onboarding',
            $3,
            $4,
            $5,
            jsonb_build_object(
                'channel_id', $6,
                'enabled', $7
            )
        )
        "#,
    )
    .bind(audit.guild_id)
    .bind(audit.actor_user_id)
    .bind(audit.action)
    .bind(audit.target_type)
    .bind(audit.rule_id.to_string())
    .bind(audit.channel_id)
    .bind(audit.enabled)
    .execute(&mut **tx)
    .await
    .context("failed to audit onboarding rule change")?;

    Ok(())
}

async fn audit_autorole_rule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    rule: &AutoroleRuleRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'onboarding',
            $3,
            'autorole_rule',
            $4,
            jsonb_build_object(
                'role_id', $5,
                'enabled', $6
            )
        )
        "#,
    )
    .bind(&rule.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(rule.id.to_string())
    .bind(&rule.role_id)
    .bind(rule.enabled)
    .execute(&mut **tx)
    .await
    .context("failed to audit autorole rule change")?;

    Ok(())
}

async fn audit_autorole_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    assignment: &AutoroleAssignmentRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'onboarding',
            $3,
            'autorole_assignment',
            $4,
            jsonb_build_object(
                'autorole_rule_id', $5,
                'user_id', $6,
                'role_id', $7,
                'status', $8,
                'dry_run', $9,
                'job_id', $10
            )
        )
        "#,
    )
    .bind(&assignment.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(assignment.id.to_string())
    .bind(assignment.autorole_rule_id.map(|id| id.to_string()))
    .bind(&assignment.user_id)
    .bind(&assignment.role_id)
    .bind(&assignment.status)
    .bind(assignment.dry_run)
    .bind(assignment.job_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit autorole assignment")?;

    Ok(())
}

async fn audit_reaction_role_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    assignment: &ReactionRoleAssignmentRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'roles',
            $3,
            'reaction_role_assignment',
            $4,
            jsonb_build_object(
                'reaction_role_id', $5,
                'channel_id', $6,
                'message_id', $7,
                'user_id', $8,
                'role_id', $9,
                'emoji', $10,
                'assignment_action', $11,
                'status', $12,
                'dry_run', $13,
                'job_id', $14
            )
        )
        "#,
    )
    .bind(&assignment.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(assignment.id.to_string())
    .bind(assignment.reaction_role_id.map(|id| id.to_string()))
    .bind(&assignment.channel_id)
    .bind(&assignment.message_id)
    .bind(&assignment.user_id)
    .bind(&assignment.role_id)
    .bind(&assignment.emoji)
    .bind(&assignment.action)
    .bind(&assignment.status)
    .bind(assignment.dry_run)
    .bind(assignment.job_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit reaction role assignment")?;

    Ok(())
}

async fn audit_automod_rule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    rule: &AutomodRuleRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'automod',
            $3,
            'automod_rule',
            $4,
            jsonb_build_object(
                'name', $5,
                'rule_kind', $6,
                'mode', $7,
                'enabled', $8
            )
        )
        "#,
    )
    .bind(&rule.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(rule.id.to_string())
    .bind(&rule.name)
    .bind(&rule.rule_kind)
    .bind(&rule.mode)
    .bind(rule.enabled)
    .execute(&mut **tx)
    .await
    .context("failed to audit automod rule change")?;

    Ok(())
}

async fn audit_automod_action(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    detection: &AutomodDetectionRecord,
    action: &AutomodActionRecord,
    audit_action: &str,
) -> Result<()> {
    let Some(guild_id) = detection.guild_id.as_deref() else {
        return Ok(());
    };
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            null,
            'automod',
            $2,
            'automod_action',
            $3,
            jsonb_build_object(
                'detection_id', $4,
                'action_kind', $5,
                'status', $6,
                'dry_run', $7,
                'job_id', $8,
                'channel_id', $9,
                'message_id', $10,
                'user_id', $11
            )
        )
        "#,
    )
    .bind(guild_id)
    .bind(audit_action)
    .bind(action.id.to_string())
    .bind(detection.id.to_string())
    .bind(&action.action_kind)
    .bind(&action.status)
    .bind(action.dry_run)
    .bind(action.job_id.map(|id| id.to_string()))
    .bind(detection.channel_id.as_deref())
    .bind(detection.message_id.as_deref())
    .bind(detection.user_id.as_deref())
    .execute(&mut **tx)
    .await
    .context("failed to audit automod action")?;

    Ok(())
}

async fn audit_automod_escalation(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
    automod_action_id: Uuid,
    escalation_id: Uuid,
    moderation_case_id: i64,
    user_id: &str,
    level: i32,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            null,
            'automod',
            'automod.escalation.record',
            'automod_escalation',
            $2,
            jsonb_build_object(
                'automod_action_id', $3,
                'moderation_case_id', $4,
                'user_id', $5,
                'level', $6
            )
        )
        "#,
    )
    .bind(guild_id)
    .bind(escalation_id.to_string())
    .bind(automod_action_id.to_string())
    .bind(moderation_case_id)
    .bind(user_id)
    .bind(level)
    .execute(&mut **tx)
    .await
    .context("failed to audit automod escalation")?;

    Ok(())
}

async fn audit_event_source(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    source: &EventSourceRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'events',
            $3,
            'event_source',
            $4,
            jsonb_build_object(
                'source_kind', $5,
                'name', $6,
                'enabled', $7
            )
        )
        "#,
    )
    .bind(&source.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(source.id.to_string())
    .bind(&source.source_kind)
    .bind(&source.name)
    .bind(source.enabled)
    .execute(&mut **tx)
    .await
    .context("failed to audit event source change")?;

    Ok(())
}

async fn audit_event_source_job(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    source: &EventSourceRecord,
    actor_user_id: Option<&str>,
    action: &str,
    job_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'events',
            $3,
            'event_source',
            $4,
            jsonb_build_object(
                'source_kind', $5,
                'name', $6,
                'enabled', $7,
                'job_id', $8
            )
        )
        "#,
    )
    .bind(&source.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(source.id.to_string())
    .bind(&source.source_kind)
    .bind(&source.name)
    .bind(source.enabled)
    .bind(job_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit event source job")?;

    Ok(())
}

async fn audit_scheduled_announcement(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    announcement: &ScheduledAnnouncementRecord,
    actor_user_id: Option<&str>,
    action: &str,
    job_id: Option<Uuid>,
    delivery_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'scheduled_announcements',
            $3,
            'scheduled_announcement',
            $4,
            jsonb_build_object(
                'channel_id', $5,
                'scheduled_for', $6,
                'status', $7,
                'job_id', $8,
                'delivery_id', $9
            )
        )
        "#,
    )
    .bind(&announcement.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(announcement.id.to_string())
    .bind(&announcement.channel_id)
    .bind(announcement.scheduled_for)
    .bind(&announcement.status)
    .bind(job_id.map(|id| id.to_string()))
    .bind(delivery_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit scheduled announcement")?;

    Ok(())
}

async fn audit_event_series(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    series: &EventSeriesRecord,
    actor_user_id: Option<&str>,
    action: &str,
    job_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'events',
            $3,
            'event_series',
            $4,
            jsonb_build_object(
                'channel_id', $5,
                'name', $6,
                'cadence', $7,
                'timezone', $8,
                'send_weekday', $9,
                'send_time', $10,
                'enabled', $11,
                'materialized_until', $12,
                'job_id', $13
            )
        )
        "#,
    )
    .bind(&series.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(series.id.to_string())
    .bind(&series.channel_id)
    .bind(&series.name)
    .bind(&series.cadence)
    .bind(&series.timezone)
    .bind(series.send_weekday)
    .bind(&series.send_time)
    .bind(series.enabled)
    .bind(series.materialized_until)
    .bind(job_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit event series")?;

    Ok(())
}

async fn audit_event_reminder(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    reminder: &EventReminderRecord,
    actor_user_id: Option<&str>,
    action: &str,
    job_id: Option<Uuid>,
    delivery_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'events',
            $3,
            'event_reminder',
            $4,
            jsonb_build_object(
                'event_id', $5,
                'event_instance_id', $6,
                'channel_id', $7,
                'remind_at', $8,
                'status', $9,
                'job_id', $10,
                'delivery_id', $11
            )
        )
        "#,
    )
    .bind(&reminder.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(reminder.id.to_string())
    .bind(reminder.event_id.to_string())
    .bind(reminder.event_instance_id.to_string())
    .bind(reminder.channel_id.as_deref())
    .bind(reminder.remind_at)
    .bind(&reminder.status)
    .bind(job_id.map(|id| id.to_string()))
    .bind(delivery_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit event reminder")?;

    Ok(())
}

async fn audit_webhook(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    webhook: &WebhookRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'webhooks',
            $3,
            'webhook',
            $4,
            jsonb_build_object(
                'channel_id', $5,
                'name', $6,
                'discord_webhook_id', $7,
                'status', $8
            )
        )
        "#,
    )
    .bind(&webhook.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(webhook.id.to_string())
    .bind(&webhook.channel_id)
    .bind(&webhook.name)
    .bind(&webhook.discord_webhook_id)
    .bind(&webhook.status)
    .execute(&mut **tx)
    .await
    .context("failed to audit webhook change")?;

    Ok(())
}

async fn audit_webhook_delivery(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    delivery: &WebhookDeliveryRecord,
    actor_user_id: Option<&str>,
    action: &str,
    job_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'webhooks',
            $3,
            'webhook_delivery',
            $4,
            jsonb_build_object(
                'webhook_id', $5,
                'channel_id', $6,
                'delivery_module_key', $7,
                'status', $8,
                'dry_run', $9,
                'job_id', $10
            )
        )
        "#,
    )
    .bind(delivery.guild_id.as_deref())
    .bind(actor_user_id)
    .bind(action)
    .bind(delivery.id.to_string())
    .bind(delivery.webhook_id.map(|id| id.to_string()))
    .bind(&delivery.channel_id)
    .bind(&delivery.module_key)
    .bind(&delivery.status)
    .bind(delivery.dry_run)
    .bind(job_id.map(|id| id.to_string()))
    .execute(&mut **tx)
    .await
    .context("failed to audit webhook delivery change")?;

    Ok(())
}

async fn audit_translation_delivery_enqueue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    delivery: &TranslationDeliveryRecord,
    webhook_delivery: &WebhookDeliveryRecord,
    actor_user_id: Option<&str>,
    job_id: Uuid,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'translation',
            'translation_delivery.enqueue',
            'translation_delivery',
            $3,
            jsonb_build_object(
                'source_channel_id', $4,
                'source_message_id', $5,
                'target_channel_id', $6,
                'source_language', $7,
                'target_language', $8,
                'status', $9,
                'dry_run', $10,
                'webhook_delivery_id', $11,
                'webhook_status', $12,
                'job_id', $13
            )
        )
        "#,
    )
    .bind(delivery.guild_id.as_deref())
    .bind(actor_user_id)
    .bind(delivery.id.to_string())
    .bind(&delivery.source_channel_id)
    .bind(&delivery.source_message_id)
    .bind(&delivery.target_channel_id)
    .bind(&delivery.source_language)
    .bind(&delivery.target_language)
    .bind(&delivery.status)
    .bind(delivery.dry_run)
    .bind(webhook_delivery.id.to_string())
    .bind(&webhook_delivery.status)
    .bind(job_id.to_string())
    .execute(&mut **tx)
    .await
    .context("failed to audit translation delivery enqueue")?;

    Ok(())
}

async fn audit_translation_route(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    route: &TranslationRouteRecord,
    actor_user_id: Option<&str>,
    action: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'translation',
            $3,
            'translation_route',
            $4,
            jsonb_build_object(
                'source_channel_id', $5,
                'target_channel_id', $6,
                'source_language', $7,
                'target_language', $8,
                'enabled', $9
            )
        )
        "#,
    )
    .bind(&route.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(route.id.to_string())
    .bind(&route.source_channel_id)
    .bind(&route.target_channel_id)
    .bind(&route.source_language)
    .bind(&route.target_language)
    .bind(route.enabled)
    .execute(&mut **tx)
    .await
    .context("failed to audit translation route change")?;

    Ok(())
}

async fn audit_translation_group(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    group: &TranslationGroupRecord,
    actor_user_id: Option<&str>,
    action: &str,
    channel_count: usize,
) -> Result<()> {
    sqlx::query(
        r#"
        insert into audit_log (guild_id, actor_user_id, module_key, action, target_type, target_id, metadata)
        values (
            $1,
            $2,
            'translation',
            $3,
            'translation_group',
            $4,
            jsonb_build_object(
                'name', $5,
                'enabled', $6,
                'channel_count', $7
            )
        )
        "#,
    )
    .bind(&group.guild_id)
    .bind(actor_user_id)
    .bind(action)
    .bind(group.id.to_string())
    .bind(&group.name)
    .bind(group.enabled)
    .bind(channel_count as i64)
    .execute(&mut **tx)
    .await
    .context("failed to audit translation group change")?;

    Ok(())
}

async fn refresh_channel_translation_summary_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    guild_id: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        update channels_cache c
        set translation_language_code = summary.language,
            translation_enabled = summary.enabled_count > 0,
            translation_mesh_count = summary.mesh_count,
            single_route_count = summary.route_count,
            updated_at = now()
        from (
            select c2.guild_id,
                   c2.channel_id,
                   coalesce(mesh.language, route.language) as language,
                   coalesce(mesh.enabled_count, 0) + coalesce(route.enabled_count, 0) as enabled_count,
                   coalesce(mesh.mesh_count, 0)::integer as mesh_count,
                   coalesce(route.route_count, 0)::integer as route_count
            from channels_cache c2
            left join (
                select tgc.channel_id,
                       max(tgc.language) as language,
                       (count(*))::integer as mesh_count,
                       (count(*) filter (where tg.enabled))::integer as enabled_count
                from translation_group_channels tgc
                join translation_groups tg on tg.id = tgc.group_id
                where tg.guild_id = $1
                group by tgc.channel_id
            ) mesh on mesh.channel_id = c2.channel_id
            left join (
                select route_channels.channel_id,
                       max(route_channels.language) as language,
                       (count(*))::integer as route_count,
                       (count(*) filter (where route_channels.enabled))::integer as enabled_count
                from (
                    select source_channel_id as channel_id, source_language as language, enabled
                    from translation_routes
                    where guild_id = $1
                    union all
                    select target_channel_id as channel_id, target_language as language, enabled
                    from translation_routes
                    where guild_id = $1
                ) route_channels
                group by route_channels.channel_id
            ) route on route.channel_id = c2.channel_id
            where c2.guild_id = $1
        ) summary
        where c.guild_id = summary.guild_id
          and c.channel_id = summary.channel_id
        "#,
    )
    .bind(guild_id)
    .execute(&mut **tx)
    .await
    .context("failed to refresh channel translation summary")?;

    Ok(())
}

#[cfg(test)]
#[path = "../../../tests/support/postgres.rs"]
mod postgres;

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    #[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
    async fn manual_retry_can_claim_an_exhausted_job_once() -> Result<()> {
        let pool = postgres::fixture_pool().await?;
        let job = enqueue_job(
            &pool,
            NewJob {
                job_kind: EVENT_SOURCE_INGEST_JOB_KIND,
                payload: json!({}),
                priority: 1,
                run_at: Utc::now(),
                max_attempts: 1,
            },
        )
        .await?;
        assert!(retry_job(&pool, job.id).await?.is_none());
        let first = claim_next_job(&pool, "fixture").await?.unwrap();
        assert!(retry_job(&pool, job.id).await?.is_none());
        let dead = mark_job_failed(&pool, &first, "synthetic failure").await?;
        assert_eq!(dead.status, "dead");
        let retried = retry_job(&pool, job.id).await?.unwrap();
        assert_eq!((retried.attempts, retried.max_attempts), (1, 2));
        let next = claim_next_job(&pool, "fixture").await?.unwrap();
        assert_eq!((next.id, next.attempts), (job.id, 2));
        mark_job_succeeded(&pool, &next).await?;
        assert!(retry_job(&pool, job.id).await?.is_none());
        assert!(claim_next_job(&pool, "fixture").await?.is_none());
        postgres::close_fixture(pool).await
    }

    #[sqlx::test]
    #[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
    async fn webhook_enqueue_checks_target_and_reuses_only_active_jobs() -> Result<()> {
        let pool = postgres::fixture_pool().await?;
        ensure_guild(&pool, "101").await?;
        let webhook = sqlx::query_scalar::<_, Uuid>(
            "insert into webhooks (guild_id, channel_id, name, status)
             values ('101', '201', 'fixture', 'active') returning id",
        )
        .fetch_one(&pool)
        .await?;
        for (guild, channel, expected) in [
            ("101", "201", true),
            ("101", "202", false),
            ("102", "201", false),
        ] {
            let matched = get_matching_active_webhook(&pool, guild, channel, Some(webhook)).await?;
            assert_eq!(matched.is_some(), expected);
        }
        let delivery_id = sqlx::query_scalar::<_, Uuid>(
            "insert into webhook_deliveries (webhook_id, guild_id, channel_id, module_key, status)
             values ($1, '101', '202', 'events', 'queued') returning id",
        )
        .bind(webhook)
        .fetch_one(&pool)
        .await?;
        let receipt = get_webhook_delivery_private(&pool, delivery_id)
            .await?
            .unwrap();
        assert!(receipt.webhook_status.is_none());
        let job = enqueue_webhook_delivery_job(&pool, delivery_id, None)
            .await?
            .unwrap();
        let running = claim_next_job(&pool, "fixture").await?.unwrap();
        let same = enqueue_webhook_delivery_job(&pool, delivery_id, None)
            .await?
            .unwrap();
        assert_eq!(job.id, running.id);
        assert_eq!(same.id, job.id);
        mark_job_succeeded(&pool, &running).await?;
        sqlx::query("update webhook_deliveries set status = 'sent' where id = $1")
            .bind(delivery_id)
            .execute(&pool)
            .await?;
        assert!(enqueue_webhook_delivery_job(&pool, delivery_id, None)
            .await
            .is_err());
        assert!(claim_next_job(&pool, "fixture").await?.is_none());
        postgres::close_fixture(pool).await
    }
}
