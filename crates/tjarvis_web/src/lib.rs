mod access;

use anyhow::{Context, Result};
use axum::{
    body::{Body, Bytes},
    extract::Path,
    extract::Query,
    http::{header, HeaderMap, HeaderValue, Method, Uri},
};
use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    routing::get,
    Extension, Form, Json, Router,
};
use axum::{routing::any, routing::patch, routing::post};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{DateTime, Duration as ChronoDuration, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
};
use tjarvis_config::AppConfig;
use tjarvis_core::Readiness;
use tjarvis_core::WriteMode;
use tower_http::trace::TraceLayer;
use uuid::Uuid;

const RUNTIME_WRITE_MODE_SETTING: &str = "runtime.write_mode";
const ADMIN_RBAC_SETTING: &str = "admin.rbac";
const ADMIN_SESSION_COOKIE: &str = "tj_admin_session";
const ADMIN_OAUTH_STATE_COOKIE: &str = "tj_admin_oauth_state";
const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const DISCORD_OAUTH_AUTHORIZE_URL: &str = "https://discord.com/oauth2/authorize";

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub pool: PgPool,
    pub started_at: DateTime<Utc>,
}

impl AppState {
    /// A stale browser tab can request a stricter mode. Never allow it to
    /// elevate the daemon or another concurrent request, even for provisioning.
    fn restrict_writes(mut self, dry_run: bool) -> Self {
        if dry_run && self.config.write_mode.allows_live_writes() {
            Arc::make_mut(&mut self.config).write_mode = WriteMode::DryRun;
        }
        self
    }
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    started_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct ReadyResponse {
    status: &'static str,
    database_ready: bool,
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct StatusResponse {
    instance_name: String,
    environment: String,
    write_mode: String,
    bind_addr: String,
    database_ready: bool,
    discord_configured: bool,
    discord_required_intents: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminOverviewResponse {
    guild_id: String,
    guild_name: String,
    write_mode: String,
    api_mode: &'static str,
    next_action: AdminOverviewNextAction,
    safety_signals: Vec<AdminOverviewSignal>,
    launch_gates: Vec<AdminOverviewLaunchGate>,
    workflows: Vec<AdminOverviewWorkflow>,
    module_signals: Vec<AdminOverviewModuleSignal>,
    activity: Vec<AdminOverviewActivity>,
    backup: AdminOverviewBackup,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminOverviewNextAction {
    label: &'static str,
    reason: String,
    href: &'static str,
    state: &'static str,
    route_code: &'static str,
}

#[derive(Debug, Serialize)]
struct AdminOverviewSignal {
    label: &'static str,
    value: String,
    detail: String,
    state: &'static str,
}

#[derive(Debug, Serialize)]
struct AdminOverviewLaunchGate {
    id: &'static str,
    label: &'static str,
    detail: String,
    state: &'static str,
    href: &'static str,
}

#[derive(Debug, Serialize)]
struct AdminOverviewWorkflow {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    href: &'static str,
    code: &'static str,
    state: &'static str,
    metric: String,
}

#[derive(Debug, Serialize)]
struct AdminOverviewModuleSignal {
    name: &'static str,
    value: u8,
    state: &'static str,
}

#[derive(Debug, Serialize)]
struct AdminOverviewActivity {
    id: String,
    time: String,
    route: String,
    actor: String,
    summary: String,
    state: &'static str,
}

#[derive(Debug, Serialize)]
struct AdminOverviewBackup {
    label: &'static str,
    detail: String,
    state: &'static str,
}

#[derive(Debug, Serialize)]
struct ModuleCatalogItem {
    module_key: &'static str,
    display_name: &'static str,
    phase: &'static str,
    enabled: bool,
    implemented: bool,
    readiness: Readiness,
    last_error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ModuleToggleRequest {
    guild_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdminRbacRequest {
    guild_id: String,
    role_ids: Vec<String>,
    owner_bypass: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdminWriteModeRequest {
    guild_id: String,
    write_mode: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminRbacResponse {
    guild_id: String,
    role_ids: Vec<String>,
    owner_bypass: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminWriteModeResponse {
    guild_id: String,
    write_mode: String,
    requested_write_mode: Option<String>,
    default_write_mode: String,
    live_ready: bool,
}

#[derive(Debug, Deserialize)]
struct ModuleQuery {
    guild_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdminQuery {
    guild_id: Option<String>,
    channel_id: Option<String>,
    signed_out: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdminAuthStartQuery {
    guild_id: Option<String>,
    return_to: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdminAuthCallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}
#[derive(Deserialize)]
struct AdminDevLoginForm {
    #[serde(alias = "dev_username")]
    username: Option<String>,
    #[serde(alias = "dev_password")]
    password: Option<String>,
    guild_id: Option<String>,
    return_to: Option<String>,
}

#[derive(Debug, Serialize)]
struct AdminSessionResponse {
    authenticated: bool,
    guild_id: Option<String>,
    user_id: Option<String>,
    username: Option<String>,
    is_owner: bool,
    role_ids: Vec<String>,
    expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AdminOAuthStatePayload {
    guild_id: String,
    return_to: String,
    exp: i64,
    nonce: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AdminSessionPayload {
    guild_id: String,
    user_id: String,
    username: String,
    role_ids: Vec<String>,
    is_owner: bool,
    exp: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dev_binding: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordOAuthTokenResponse {
    access_token: String,
    token_type: String,
}

#[derive(Debug, Deserialize)]
struct DiscordOAuthUserResponse {
    id: String,
    username: String,
    global_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LogsQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
    #[serde(default)]
    summary: bool,
}

#[derive(Debug, Serialize)]
struct DiscordChannelDoctorResponse {
    channel: tjarvis_db::DiscordChannelCacheRecord,
    status: &'static str,
    fix: &'static str,
}

#[derive(Debug, Clone, Serialize)]
struct BackupFileInfo {
    filename: String,
    path: String,
    size_bytes: u64,
    modified_at: Option<DateTime<Utc>>,
    age_seconds: Option<i64>,
    verification_status: String,
}

#[derive(Debug, Serialize)]
struct BackupListResponse {
    backup_dir: String,
    retention_days: i64,
    latest: Option<BackupFileInfo>,
    backups: Vec<BackupFileInfo>,
}

#[derive(Debug, Deserialize)]
struct BackupCreateRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct BackupCreateResponse {
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct BackupVerifyRequest {
    file: String,
}

#[derive(Debug, Serialize)]
struct BackupVerifyResponse {
    file: String,
    verified: bool,
    status: String,
}

#[derive(Debug, Serialize)]
struct ModuleToggleResponse {
    guild_id: String,
    module_key: String,
    enabled: bool,
    write_mode: String,
}

#[derive(Debug, Deserialize)]
struct WebhookTestRequest {
    guild_id: String,
    channel_id: String,
    content: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct WebhookTestResponse {
    delivery_id: String,
    dry_run: bool,
    status: String,
    broad_ping_detected: bool,
}

#[derive(Debug, Deserialize)]
struct WebhookCreateRequest {
    #[serde(default)]
    dry_run: bool,
    guild_id: String,
    channel_id: String,
    name: String,
    avatar_url: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct WebhookCreateResponse {
    webhook: tjarvis_db::WebhookRecord,
    dry_run: bool,
    status: String,
    blockers: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct WebhookPatchRequest {
    name: Option<String>,
    avatar_url: Option<String>,
    clear_avatar_url: Option<bool>,
    status: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct WebhookPatchResponse {
    webhook: tjarvis_db::WebhookRecord,
    status: String,
}

#[derive(Debug, Clone)]
struct AutomationChannelReady {
    webhook_id: Option<Uuid>,
    live_allowed: bool,
    requested_write_mode: Option<String>,
}

struct DiscordCacheSyncResult {
    channels: Vec<tjarvis_db::DiscordChannelCacheRecord>,
    roles: Vec<tjarvis_db::DiscordRoleCacheRecord>,
}

#[derive(Debug, Deserialize)]
struct WebhookSendRequest {
    #[serde(default)]
    dry_run: bool,
    content: String,
    alias: Option<String>,
    avatar_url: Option<String>,
    actor_user_id: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Debug, Serialize)]
struct WebhookCheckResponse {
    webhook_id: String,
    dry_run: bool,
    status: String,
    latency_ms: Option<i32>,
    blockers: Vec<String>,
}

#[derive(Debug, Serialize)]
struct WebhookSendResponse {
    delivery_id: String,
    dry_run: bool,
    status: String,
    discord_message_id: Option<String>,
    broad_ping_detected: bool,
    blockers: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct WebhookDeliveryQuery {
    guild_id: Option<String>,
    module_key: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct TranslationDeliveryQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct TranslationDeliveryEnqueueRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct TranslationDeliveryEnqueueResponse {
    translation_delivery: tjarvis_db::TranslationDeliveryRecord,
    webhook_delivery: tjarvis_db::WebhookDeliveryRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct MessageLinkQuery {
    guild_id: Option<String>,
    original_message_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct TranslationReactionMirrorQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct WebhookDeliveryEnqueueRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct WebhookDeliveryEnqueueResponse {
    delivery: tjarvis_db::WebhookDeliveryRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct EventSourceCreateRequest {
    #[serde(default)]
    dry_run: bool,
    guild_id: String,
    source_kind: String,
    name: String,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EventSourcePatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EventFeedPayloadRequest {
    payload: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EventFeedPreviewResponse {
    source_id: String,
    count: usize,
    events: Vec<tjarvis_events::NormalizedEvent>,
    previews: Vec<tjarvis_events::EventAnnouncementPreview>,
}

#[derive(Debug, Serialize)]
struct EventFeedIngestResponse {
    source_id: String,
    run_id: String,
    count: usize,
    events: Vec<tjarvis_db::EventRecord>,
}

#[derive(Debug, Deserialize)]
struct EventSourceIngestJobRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EventSourceIngestJobResponse {
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct ScheduledAnnouncementQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct ScheduledAnnouncementCreateRequest {
    #[serde(default)]
    dry_run: bool,
    guild_id: String,
    channel_id: String,
    content: serde_json::Value,
    scheduled_for: DateTime<Utc>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct ScheduledAnnouncementCreateResponse {
    announcement: tjarvis_db::ScheduledAnnouncementRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct EventSeriesQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct EventSeriesCreateRequest {
    guild_id: String,
    channel_id: String,
    name: String,
    cadence: String,
    timezone: String,
    send_weekday: i32,
    send_time: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    content: serde_json::Value,
    reminder_offsets_minutes: Option<Vec<i32>>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EventSeriesPatchRequest {
    enabled: bool,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EventSeriesCreateResponse {
    series: tjarvis_db::EventSeriesRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Serialize)]
struct EventSeriesPatchResponse {
    series: tjarvis_db::EventSeriesRecord,
    job: Option<tjarvis_db::JobRecord>,
}

#[derive(Debug, Deserialize)]
struct EventReminderQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct EventReminderCreateRequest {
    #[serde(default)]
    dry_run: bool,
    channel_id: String,
    remind_at: DateTime<Utc>,
    alias: Option<String>,
    avatar_url: Option<String>,
    content: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EventReminderCreateResponse {
    reminder: tjarvis_db::EventReminderRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct EventAnnounceRequest {
    #[serde(default)]
    dry_run: bool,
    channel_id: String,
    alias: Option<String>,
    avatar_url: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EventAnnounceResponse {
    event_id: String,
    event_post_id: String,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_events::EventAnnouncementPreview,
    job_id: String,
}

#[derive(Debug, Deserialize)]
struct AutomodRuleCreateRequest {
    guild_id: String,
    name: String,
    rule_kind: String,
    mode: Option<String>,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AutomodRulePatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AutomodTestRequest {
    guild_id: String,
    channel_id: String,
    user_id: String,
    message_id: Option<String>,
    content: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct AutomodTestMatch {
    rule_id: String,
    detection_id: String,
    action_id: String,
    plan: tjarvis_automod::DetectionPlan,
}

#[derive(Debug, Serialize)]
struct AutomodTestResponse {
    dry_run: bool,
    matches: Vec<AutomodTestMatch>,
}

#[derive(Debug, Deserialize)]
struct ModerationCaseCreateRequest {
    guild_id: String,
    target_user_id: String,
    moderator_user_id: Option<String>,
    case_kind: String,
    reason: Option<String>,
    metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct ModerationCaseNoteRequest {
    author_user_id: Option<String>,
    note: String,
}

#[derive(Debug, Deserialize)]
struct ModerationActionRequest {
    actor_user_id: Option<String>,
    action_kind: String,
    reason: Option<String>,
    metadata: Option<serde_json::Value>,
    dry_run: Option<bool>,
}

#[derive(Debug, Serialize)]
struct ModerationCaseView {
    case: tjarvis_db::ModerationCaseRecord,
    notes: Vec<tjarvis_db::ModerationCaseNoteRecord>,
}

#[derive(Debug, Serialize)]
struct ModerationActionResponse {
    case_id: i64,
    action: tjarvis_db::ModerationActionRecord,
    plan: tjarvis_moderation::ModerationActionPlan,
}

#[derive(Debug, Deserialize)]
struct OnboardingRuleCreateRequest {
    guild_id: String,
    channel_id: String,
    template: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OnboardingRulePatchRequest {
    channel_id: Option<String>,
    template: Option<serde_json::Value>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OnboardingPreviewRequest {
    user_id: String,
    username: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct OnboardingPreviewResponse {
    rule_id: String,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_onboarding::OnboardingPreview,
}

#[derive(Debug, Deserialize)]
struct AutoroleRuleCreateRequest {
    guild_id: String,
    role_id: String,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AutoroleRulePatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AutoroleAssignmentsQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Serialize)]
struct AutoroleAssignmentResponse {
    assignment: tjarvis_db::AutoroleAssignmentRecord,
    job: tjarvis_db::JobRecord,
}

#[derive(Debug, Deserialize)]
struct RolePanelCreateRequest {
    guild_id: String,
    channel_id: Option<String>,
    title: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RolePanelPatchRequest {
    channel_id: Option<String>,
    title: Option<String>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RolePanelOptionCreateRequest {
    role_id: String,
    label: String,
    description: Option<String>,
    emoji: Option<String>,
}

#[derive(Debug, Serialize)]
struct RolePanelView {
    panel: tjarvis_db::RolePanelRecord,
    options: Vec<tjarvis_db::RolePanelOptionRecord>,
}

#[derive(Debug, Serialize)]
struct RolePanelPreviewResponse {
    panel_id: String,
    preview: tjarvis_roles::RolePanelPreview,
}

#[derive(Debug, Deserialize)]
struct RolePanelPublishRequest {
    #[serde(default)]
    dry_run: bool,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct RolePanelPublishResponse {
    panel: tjarvis_db::RolePanelRecord,
    preview: tjarvis_roles::RolePanelPreview,
    delivery_id: String,
    delivery_job_id: Option<String>,
    dry_run: bool,
    operation: String,
    webhook_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReactionRoleCreateRequest {
    guild_id: String,
    channel_id: String,
    message_id: String,
    role_id: String,
    emoji: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReactionRolePatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReactionRoleAssignmentsQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct CustomCommandCreateRequest {
    guild_id: String,
    name: String,
    template: serde_json::Value,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CustomCommandPatchRequest {
    name: Option<String>,
    template: Option<serde_json::Value>,
    config: Option<serde_json::Value>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CustomCommandTestRequest {
    user_id: String,
    username: Option<String>,
    channel_id: String,
    args: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct CustomCommandCreateResponse {
    command: tjarvis_db::CustomCommandRecord,
    version: tjarvis_db::CustomCommandVersionRecord,
}

#[derive(Debug, Serialize)]
struct CustomCommandListItem {
    command: tjarvis_db::CustomCommandRecord,
    version: Option<tjarvis_db::CustomCommandVersionRecord>,
}

#[derive(Debug, Serialize)]
struct CustomCommandPatchResponse {
    command: tjarvis_db::CustomCommandRecord,
    version: Option<tjarvis_db::CustomCommandVersionRecord>,
}

#[derive(Debug, Serialize)]
struct CustomCommandTestResponse {
    command_id: String,
    usage_id: String,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_commands::CommandPreview,
}

#[derive(Debug, Deserialize)]
struct AliasCreateRequest {
    guild_id: String,
    alias: String,
    target: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AliasPatchRequest {
    alias: Option<String>,
    target: Option<String>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct AliasPatchResponse {
    alias: tjarvis_db::AliasRecord,
}

#[derive(Debug, Deserialize)]
struct TicketCategoryCreateRequest {
    guild_id: String,
    name: String,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TicketCategoryPatchRequest {
    name: Option<String>,
    config: Option<serde_json::Value>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TicketOpenRequest {
    opener_user_id: String,
    channel_id: String,
    subject: Option<String>,
    summary: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct TicketOpenResponse {
    ticket: tjarvis_db::TicketRecord,
    message: tjarvis_db::TicketMessageRecord,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_tickets::TicketOpenPreview,
}

#[derive(Debug, Deserialize)]
struct FormCreateRequest {
    guild_id: String,
    name: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FormPatchRequest {
    name: Option<String>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FormFieldCreateRequest {
    field_key: String,
    label: String,
    field_kind: String,
    required: Option<bool>,
    position: Option<i32>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FormSubmitRequest {
    submitter_user_id: Option<String>,
    answers: serde_json::Value,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct FormView {
    form: tjarvis_db::FormRecord,
    fields: Vec<tjarvis_db::FormFieldRecord>,
}

#[derive(Debug, Serialize)]
struct FormSubmitResponse {
    submission: tjarvis_db::FormSubmissionRecord,
    dry_run: bool,
}

#[derive(Debug, Deserialize)]
struct PollCreateRequest {
    guild_id: String,
    channel_id: Option<String>,
    question: String,
    multiple_choice: Option<bool>,
    closes_at: Option<DateTime<Utc>>,
    options: Vec<PollOptionCreateRequest>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PollOptionCreateRequest {
    label: String,
    position: Option<i32>,
}

#[derive(Debug, Deserialize)]
struct PollVoteRequest {
    poll_option_id: Uuid,
    user_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PollLifecycleRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct PollView {
    poll: tjarvis_db::PollRecord,
    options: Vec<tjarvis_db::PollOptionRecord>,
    results: Vec<tjarvis_db::PollResultRecord>,
}

#[derive(Debug, Serialize)]
struct PollCreateResponse {
    poll: tjarvis_db::PollRecord,
    options: Vec<tjarvis_db::PollOptionRecord>,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
    preview: tjarvis_polls::PollPreview,
}

#[derive(Debug, Serialize)]
struct PollVoteResponse {
    vote: tjarvis_db::PollVoteRecord,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
}

#[derive(Debug, Serialize)]
struct PollLifecycleResponse {
    poll: tjarvis_db::PollRecord,
    options: Vec<tjarvis_db::PollOptionRecord>,
    results: Vec<tjarvis_db::PollResultRecord>,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
}

#[derive(Debug, Deserialize)]
struct GiveawayCreateRequest {
    guild_id: String,
    channel_id: Option<String>,
    prize: String,
    winner_count: Option<i32>,
    closes_at: DateTime<Utc>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GiveawayEntryRequest {
    user_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GiveawayLifecycleRequest {
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GiveawayDisqualifyRequest {
    user_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct GiveawayView {
    giveaway: tjarvis_db::GiveawayRecord,
    entries: Vec<tjarvis_db::GiveawayEntryRecord>,
    winners: Vec<tjarvis_db::GiveawayWinnerRecord>,
}

#[derive(Debug, Serialize)]
struct GiveawayCreateResponse {
    giveaway: tjarvis_db::GiveawayRecord,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
    preview: tjarvis_polls::GiveawayPreview,
}

#[derive(Debug, Serialize)]
struct GiveawayEntryResponse {
    entry: tjarvis_db::GiveawayEntryRecord,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
}

#[derive(Debug, Serialize)]
struct GiveawayLifecycleResponse {
    giveaway: tjarvis_db::GiveawayRecord,
    entries: Vec<tjarvis_db::GiveawayEntryRecord>,
    winners: Vec<tjarvis_db::GiveawayWinnerRecord>,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
}

#[derive(Debug, Serialize)]
struct GiveawayDisqualifyResponse {
    giveaway: tjarvis_db::GiveawayRecord,
    removed_entry: Option<tjarvis_db::GiveawayEntryRecord>,
    removed_winner_count: i64,
    entries: Vec<tjarvis_db::GiveawayEntryRecord>,
    winners: Vec<tjarvis_db::GiveawayWinnerRecord>,
    delivery_id: Option<String>,
    delivery_job_id: Option<String>,
    delivery_operation: Option<String>,
    dry_run: bool,
}

struct PollsDiscordDelivery {
    delivery_id: Uuid,
    delivery_job_id: Option<Uuid>,
    dry_run: bool,
    operation: &'static str,
}

#[derive(Debug, Deserialize)]
struct LevelsSettingsRequest {
    guild_id: String,
    settings: serde_json::Value,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct XpAwardRequest {
    guild_id: String,
    user_id: String,
    channel_id: Option<String>,
    amount: i32,
    reason: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct XpAwardResponse {
    event: tjarvis_db::XpEventRecord,
    member: tjarvis_db::MemberXpRecord,
}

#[derive(Debug, Deserialize)]
struct LeaderboardQuery {
    guild_id: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct LevelRoleCreateRequest {
    guild_id: String,
    level: i32,
    role_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BirthdayUpsertRequest {
    guild_id: String,
    user_id: String,
    month: i32,
    day: i32,
    timezone: Option<String>,
    privacy: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BirthdayAnnounceRequest {
    guild_id: String,
    channel_id: String,
    announced_for: Option<NaiveDate>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct BirthdayAnnounceResponse {
    announcement: tjarvis_db::BirthdayAnnouncementRecord,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_birthdays::BirthdayAnnouncementPreview,
}

#[derive(Debug, Deserialize)]
struct ReputationEventRequest {
    guild_id: String,
    giver_user_id: Option<String>,
    target_user_id: String,
    amount: i32,
    reason: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct ReputationEventResponse {
    event: tjarvis_db::ReputationEventRecord,
    member: tjarvis_db::MemberReputationRecord,
}

#[derive(Debug, Deserialize)]
struct EconomyTransactionRequest {
    guild_id: String,
    user_id: String,
    amount: i64,
    reason: String,
    metadata: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct EconomyTransactionResponse {
    transaction: tjarvis_db::EconomyTransactionRecord,
    account: tjarvis_db::EconomyAccountRecord,
}

#[derive(Debug, Deserialize)]
struct EconomyShopItemCreateRequest {
    guild_id: String,
    name: String,
    price: i64,
    config: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EconomyShopItemPatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MusicQueueCreateRequest {
    guild_id: String,
    voice_channel_id: String,
    text_channel_id: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MusicTrackCreateRequest {
    requester_user_id: String,
    source_url: String,
    title: Option<String>,
    duration_seconds: Option<i32>,
    position: Option<i32>,
    metadata: Option<serde_json::Value>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MusicTrackPatchRequest {
    status: Option<String>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct MusicQueueView {
    queue: tjarvis_db::MusicQueueRecord,
    tracks: Vec<tjarvis_db::MusicTrackRecord>,
}

#[derive(Debug, Serialize)]
struct MusicTrackCreateResponse {
    track: tjarvis_db::MusicTrackRecord,
    delivery_id: String,
    dry_run: bool,
    preview: tjarvis_music::TrackPreview,
}

#[derive(Debug, Deserialize)]
struct TranslationRouteCreateRequest {
    guild_id: String,
    source_channel_id: String,
    target_channel_id: String,
    source_language: String,
    target_language: String,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TranslationRoutePatchRequest {
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct TranslationRouteTestResponse {
    delivery_id: String,
    dry_run: bool,
    plan: tjarvis_translation::TranslationDeliveryPlan,
}

#[derive(Debug, Deserialize)]
struct ManualTranslationTestRequest {
    source_language: String,
    target_language: String,
    text: String,
}

#[derive(Debug, Serialize)]
struct ManualTranslationTestResponse {
    source_language: String,
    target_language: String,
    input_chars: usize,
    output_chars: usize,
    translated_text: String,
}

#[derive(Debug, Deserialize)]
struct TranslationGroupCreateRequest {
    guild_id: String,
    name: String,
    channels: Vec<tjarvis_db::NewTranslationGroupChannel>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TranslationGroupPatchRequest {
    name: Option<String>,
    channels: Option<Vec<tjarvis_db::NewTranslationGroupChannel>>,
    enabled: Option<bool>,
    actor_user_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TranslationGroupTestRequest {
    source_channel_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct TranslationGroupView {
    group: tjarvis_db::TranslationGroupRecord,
    channels: Vec<tjarvis_db::TranslationGroupChannelRecord>,
}

#[derive(Debug, Serialize)]
struct TranslationGroupTestResponse {
    delivery_ids: Vec<String>,
    dry_run: bool,
    plans: Vec<tjarvis_translation::TranslationDeliveryPlan>,
}

#[derive(Debug, Clone, Serialize)]
struct TranslationMeshDoctorIssue {
    channel_id: String,
    status: &'static str,
    issue: &'static str,
    fix: &'static str,
    enabled_mesh_count: usize,
    enabled_route_count: usize,
    languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct TranslationMeshDoctorResponse {
    guild_id: String,
    status: &'static str,
    issues: Vec<TranslationMeshDoctorIssue>,
}

const MODULE_CATALOG: &[(&str, &str, &str, bool)] = &[
    ("discord", "Discord Foundation", "foundation", true),
    ("doctor", "Permissions Doctor", "foundation", true),
    ("webhooks", "Webhooks", "phase_6", true),
    ("translation", "Translation", "phase_7", true),
    ("events", "Events", "phase_8", true),
    ("automod", "Automod", "phase_9", true),
    ("moderation", "Moderation", "phase_10", true),
    ("onboarding", "Onboarding", "phase_11", true),
    ("roles", "Roles", "phase_11", true),
    ("commands", "Commands and Aliases", "phase_12", true),
    ("tickets", "Tickets and Forms", "phase_13", true),
    ("polls", "Polls and Giveaways", "phase_14", true),
    ("levels", "Levels and XP", "phase_15", true),
    ("birthdays", "Birthdays", "phase_16", true),
    ("reputation", "Reputation and Economy", "phase_16", true),
    ("music", "Music", "phase_17", true),
];

pub fn router(state: AppState) -> Router {
    let public_routes = Router::new()
        .route("/", get(admin_root))
        .route("/_next/{*path}", any(next_frontend_asset))
        .route("/legal/privacy", get(privacy_page))
        .route("/legal/gdpr", get(gdpr_page))
        .route("/admin", any(admin_overview))
        .route("/admin/{page}", any(admin_named_page))
        .route("/admin/{page}/{*rest}", any(next_frontend_asset))
        .route("/admin/auth/discord/start", get(admin_discord_auth_start))
        .route(
            "/admin/auth/discord/callback",
            get(admin_discord_auth_callback),
        )
        .route("/admin/auth/dev/login", post(admin_dev_login))
        .route("/admin/auth/logout", get(admin_logout))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/api/tjarvis/{*path}", any(tjarvis_api_bridge))
        .route("/api/admin/session", get(admin_session));

    Router::new()
        .route("/api/status", get(status))
        .route("/api/admin/overview", get(admin_api_overview))
        .route("/api/doctor", get(doctor))
        .route("/api/logs", get(logs))
        .route(
            "/api/admin/rbac",
            get(admin_rbac_status).post(update_admin_rbac),
        )
        .route(
            "/api/admin/write-mode",
            get(admin_write_mode_status).post(update_admin_write_mode),
        )
        .route("/api/discord/guilds", get(discord_guilds))
        .route(
            "/api/discord/guilds/{guild_id}/channels",
            get(discord_channels),
        )
        .route("/api/discord/guilds/{guild_id}/roles", get(discord_roles))
        .route(
            "/api/discord/guilds/{guild_id}/channels/sync",
            post(sync_discord_channels),
        )
        .route(
            "/api/discord/guilds/{guild_id}/channels/{channel_id}",
            get(discord_channel),
        )
        .route(
            "/api/discord/guilds/{guild_id}/channels/{channel_id}/doctor",
            get(discord_channel_doctor),
        )
        .route("/api/backups", get(backups).post(request_backup))
        .route("/api/backups/verify", post(verify_backup))
        .route("/api/modules", get(modules))
        .route("/api/modules/{module}/enable", post(enable_module))
        .route("/api/modules/{module}/disable", post(disable_module))
        .route("/api/webhooks", get(webhooks).post(create_webhook))
        .route(
            "/api/webhooks/{id}",
            patch(patch_webhook).delete(delete_webhook),
        )
        .route("/api/webhooks/{id}/check", post(check_webhook))
        .route("/api/webhooks/{id}/send", post(send_webhook))
        .route("/api/webhooks/test", post(test_webhook))
        .route("/api/webhook-deliveries", get(webhook_deliveries))
        .route("/api/webhook-deliveries/{id}", get(webhook_delivery))
        .route(
            "/api/webhook-deliveries/{id}/enqueue",
            post(enqueue_webhook_delivery),
        )
        .route(
            "/api/scheduled-announcements",
            get(scheduled_announcements).post(create_scheduled_announcement),
        )
        .route(
            "/api/scheduled-announcements/{id}",
            get(scheduled_announcement),
        )
        .route(
            "/api/translation/routes",
            get(translation_routes).post(create_translation_route),
        )
        .route(
            "/api/translation/routes/{id}",
            patch(patch_translation_route).delete(delete_translation_route),
        )
        .route(
            "/api/translation/routes/{id}/test",
            post(test_translation_route),
        )
        .route(
            "/api/translation/provider/health",
            get(translation_provider_health),
        )
        .route("/api/translation/deliveries", get(translation_deliveries))
        .route(
            "/api/translation/deliveries/{id}/enqueue",
            post(enqueue_translation_delivery),
        )
        .route("/api/translation/message-links", get(message_links))
        .route(
            "/api/translation/reaction-mirrors",
            get(translation_reaction_mirrors),
        )
        .route("/api/translation/test", post(manual_translation_test))
        .route("/api/translation/mesh/doctor", get(translation_mesh_doctor))
        .route(
            "/api/translation/groups",
            get(translation_groups).post(create_translation_group),
        )
        .route(
            "/api/translation/groups/{id}",
            patch(patch_translation_group).delete(delete_translation_group),
        )
        .route(
            "/api/translation/groups/{id}/test",
            post(test_translation_group),
        )
        .route("/api/translation/mesh", post(create_translation_group))
        .route("/api/events", get(events))
        .route(
            "/api/events/sources",
            get(event_sources).post(create_event_source),
        )
        .route(
            "/api/events/sources/{id}",
            patch(patch_event_source).delete(delete_event_source),
        )
        .route(
            "/api/events/sources/{id}/preview",
            post(preview_event_source),
        )
        .route("/api/events/sources/{id}/ingest", post(ingest_event_source))
        .route(
            "/api/events/sources/{id}/enqueue-ingest",
            post(enqueue_event_source_ingest),
        )
        .route(
            "/api/events/series",
            get(event_series).post(create_event_series),
        )
        .route("/api/events/series/{id}", patch(patch_event_series))
        .route("/api/events/reminders", get(event_reminders))
        .route("/api/events/reminders/{id}", get(event_reminder))
        .route("/api/events/{id}/reminders", post(create_event_reminder))
        .route("/api/events/{id}/announce", post(announce_event))
        .route("/api/events/schedule", post(create_scheduled_announcement))
        .route(
            "/api/automod/rules",
            get(automod_rules).post(create_automod_rule),
        )
        .route(
            "/api/automod/rules/{id}",
            patch(patch_automod_rule).delete(delete_automod_rule),
        )
        .route("/api/automod/test", post(test_automod))
        .route(
            "/api/moderation/cases",
            get(moderation_cases).post(create_moderation_case),
        )
        .route("/api/moderation/cases/{id}", get(moderation_case))
        .route(
            "/api/moderation/cases/{id}/notes",
            post(add_moderation_case_note),
        )
        .route(
            "/api/moderation/cases/{id}/actions",
            post(record_moderation_action),
        )
        .route(
            "/api/onboarding/welcome-rules",
            get(welcome_rules).post(create_welcome_rule),
        )
        .route(
            "/api/onboarding/welcome-rules/{id}",
            patch(patch_welcome_rule),
        )
        .route(
            "/api/onboarding/welcome-rules/{id}/test",
            post(test_welcome_rule),
        )
        .route(
            "/api/onboarding/goodbye-rules",
            get(goodbye_rules).post(create_goodbye_rule),
        )
        .route(
            "/api/onboarding/goodbye-rules/{id}",
            patch(patch_goodbye_rule),
        )
        .route(
            "/api/onboarding/goodbye-rules/{id}/test",
            post(test_goodbye_rule),
        )
        .route(
            "/api/onboarding/autorole-rules",
            get(autorole_rules).post(create_autorole_rule),
        )
        .route(
            "/api/onboarding/autorole-rules/{id}",
            patch(patch_autorole_rule),
        )
        .route(
            "/api/onboarding/autorole-rules/{id}/test",
            post(test_autorole_rule),
        )
        .route(
            "/api/onboarding/autorole-assignments",
            get(autorole_assignments),
        )
        .route(
            "/api/roles/panels",
            get(role_panels).post(create_role_panel),
        )
        .route("/api/roles/panels/{id}", patch(patch_role_panel))
        .route(
            "/api/roles/panels/{id}/options",
            post(add_role_panel_option),
        )
        .route("/api/roles/panels/{id}/publish", post(publish_role_panel))
        .route("/api/roles/panels/{id}/preview", get(preview_role_panel))
        .route(
            "/api/roles/reaction-roles",
            get(reaction_roles).post(create_reaction_role),
        )
        .route("/api/roles/reaction-roles/{id}", patch(patch_reaction_role))
        .route(
            "/api/roles/reaction-role-assignments",
            get(reaction_role_assignments),
        )
        .route(
            "/api/commands/custom",
            get(custom_commands).post(create_custom_command),
        )
        .route("/api/commands/custom/{id}", patch(patch_custom_command))
        .route("/api/commands/custom/{id}/test", post(test_custom_command))
        .route("/api/commands/aliases", get(aliases).post(create_alias))
        .route(
            "/api/commands/aliases/{id}",
            patch(patch_alias).delete(delete_alias),
        )
        .route("/api/tickets", get(tickets))
        .route("/api/tickets/{id}", get(ticket))
        .route(
            "/api/tickets/categories",
            get(ticket_categories).post(create_ticket_category),
        )
        .route("/api/tickets/categories/{id}", patch(patch_ticket_category))
        .route(
            "/api/tickets/categories/{id}/open",
            post(open_ticket_category),
        )
        .route("/api/forms", get(forms).post(create_form))
        .route("/api/forms/{id}", patch(patch_form))
        .route("/api/forms/{id}/fields", post(add_form_field))
        .route("/api/forms/{id}/submit", post(submit_form))
        .route("/api/polls", get(polls).post(create_poll))
        .route("/api/polls/{id}", get(poll))
        .route("/api/polls/{id}/results", get(poll_results))
        .route("/api/polls/{id}/close", post(close_poll))
        .route("/api/polls/{id}/vote", post(vote_poll))
        .route("/api/giveaways", get(giveaways).post(create_giveaway))
        .route("/api/giveaways/{id}", get(giveaway))
        .route("/api/giveaways/{id}/close", post(close_giveaway))
        .route("/api/giveaways/{id}/draw", post(draw_giveaway))
        .route("/api/giveaways/{id}/reroll", post(reroll_giveaway))
        .route(
            "/api/giveaways/{id}/entries/disqualify",
            post(disqualify_giveaway_entry),
        )
        .route("/api/giveaways/{id}/enter", post(enter_giveaway))
        .route(
            "/api/levels/settings",
            get(levels_settings).post(set_levels_settings),
        )
        .route("/api/levels/award", post(award_xp))
        .route("/api/levels/leaderboard", get(levels_leaderboard))
        .route(
            "/api/levels/roles",
            get(level_roles).post(create_level_role),
        )
        .route("/api/birthdays", get(birthdays).post(upsert_birthday))
        .route("/api/birthdays/{user_id}", get(birthday))
        .route("/api/birthdays/{user_id}/announce", post(announce_birthday))
        .route("/api/reputation/events", post(record_reputation_event))
        .route("/api/reputation/leaderboard", get(reputation_leaderboard))
        .route("/api/reputation/members/{user_id}", get(member_reputation))
        .route("/api/economy/accounts/{user_id}", get(economy_account))
        .route(
            "/api/economy/transactions",
            post(record_economy_transaction),
        )
        .route(
            "/api/economy/shop",
            get(economy_shop_items).post(create_economy_shop_item),
        )
        .route("/api/economy/shop/{id}", patch(patch_economy_shop_item))
        .route(
            "/api/music/queues",
            get(music_queues).post(create_music_queue),
        )
        .route("/api/music/queues/{id}", get(music_queue))
        .route(
            "/api/music/queues/{id}/tracks",
            get(music_tracks).post(add_music_track),
        )
        .route("/api/music/tracks/{id}", patch(patch_music_track))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), access::guard))
        .merge(public_routes)
        .layer(TraceLayer::new_for_http().make_span_with(|request: &axum::http::Request<Body>| {
            // OAuth callback state and authorization codes must never enter traces.
            tracing::debug_span!("request", method = %request.method(), path = %request.uri().path())
        }))
        .with_state(state)
}

pub async fn serve(config: AppConfig, pool: PgPool) -> Result<()> {
    let bind_addr = config.bind_addr;
    let state = AppState {
        config: Arc::new(config),
        pool,
        started_at: Utc::now(),
    };
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("failed to bind admin HTTP server to {bind_addr}"))?;

    tracing::info!(%bind_addr, "tjarvisd admin HTTP server listening");
    axum::serve(listener, app)
        .await
        .context("admin HTTP server failed")
}

async fn admin_root() -> Redirect {
    Redirect::to("/admin")
}

async fn privacy_page() -> Html<String> {
    Html(tjarvis_ui::render_privacy_page())
}

async fn gdpr_page() -> Html<String> {
    Html(tjarvis_ui::render_gdpr_page())
}

async fn next_frontend_asset(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
    body: Bytes,
) -> axum::response::Response {
    let Some(origin) = state.config.admin_frontend_origin.as_deref() else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "admin frontend origin is not configured" })),
        )
            .into_response();
    };

    proxy_http_request(origin, &uri, None, method, headers, body).await
}

async fn admin_overview(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
    Query(query): Query<AdminQuery>,
    body: Bytes,
) -> axum::response::Response {
    if let Some(origin) = state.config.admin_frontend_origin.as_deref() {
        return proxy_http_request(origin, &uri, None, method, headers, body).await;
    }

    render_admin(state, headers, query, tjarvis_ui::AdminPage::Overview).await
}

async fn admin_named_page(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
    Query(query): Query<AdminQuery>,
    Path(page): Path<String>,
    body: Bytes,
) -> axum::response::Response {
    if let Some(origin) = state.config.admin_frontend_origin.as_deref() {
        return proxy_http_request(origin, &uri, None, method, headers, body).await;
    }

    let Some(page) = tjarvis_ui::AdminPage::from_slug(&page) else {
        return (
            StatusCode::NOT_FOUND,
            Html(render_admin_error("Unknown admin page")),
        )
            .into_response();
    };

    render_admin(state, headers, query, page).await
}

async fn tjarvis_api_bridge(
    State(state): State<AppState>,
    Path(path): Path<String>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
    body: Bytes,
) -> axum::response::Response {
    if path.split('/').next() == Some("tjarvis")
        || path
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', '?', '#']))
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if let Some(origin) = state.config.admin_frontend_origin.as_deref() {
        return proxy_http_request(origin, &uri, None, method, headers, body).await;
    }

    let origin = local_http_origin(&state);
    let rewritten_path = uri.path().replacen("/api/tjarvis/", "/api/", 1);
    proxy_http_request(&origin, &uri, Some(&rewritten_path), method, headers, body).await
}

fn local_http_origin(state: &AppState) -> String {
    let addr = state.config.bind_addr;
    let ip = addr.ip();
    let host = if ip.is_unspecified() {
        "127.0.0.1".to_owned()
    } else if ip.is_ipv6() {
        format!("[{ip}]")
    } else {
        ip.to_string()
    };
    format!("http://{host}:{}", addr.port())
}

async fn proxy_http_request(
    origin: &str,
    uri: &Uri,
    rewritten_path: Option<&str>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> axum::response::Response {
    let target = target_url(origin, uri, rewritten_path);
    let reqwest_method =
        reqwest::Method::from_bytes(method.as_str().as_bytes()).unwrap_or(reqwest::Method::GET);
    let client = match reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(35))
        .build()
    {
        Ok(client) => client,
        Err(error) => return bridge_error_response("HTTP bridge client failed", error),
    };

    let mut request = client.request(reqwest_method, &target);
    for (name, value) in headers.iter() {
        if !is_bridge_hop_header(name.as_str()) {
            request = request.header(name.as_str(), value.as_bytes());
        }
    }
    if method != Method::GET && method != Method::HEAD {
        request = request.body(body);
    }

    let response = match request.send().await {
        Ok(response) => response,
        Err(error) => return bridge_error_response("HTTP bridge request failed", error),
    };
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut builder = axum::response::Response::builder().status(status);
    for (name, value) in response.headers().iter() {
        if !is_bridge_hop_header(name.as_str()) {
            builder = builder.header(name.as_str(), value.as_bytes());
        }
    }
    let bytes = match response.bytes().await {
        Ok(bytes) => bytes,
        Err(error) => return bridge_error_response("HTTP bridge response failed", error),
    };

    builder
        .body(Body::from(bytes))
        .unwrap_or_else(|error| bridge_error_response("HTTP bridge body failed", error))
}

fn target_url(origin: &str, uri: &Uri, rewritten_path: Option<&str>) -> String {
    let origin = origin.trim_end_matches('/');
    let path = rewritten_path.unwrap_or_else(|| uri.path());
    let query = uri
        .query()
        .map(|query| format!("?{query}"))
        .unwrap_or_default();
    format!("{origin}{}{query}", ensure_leading_slash(path))
}

fn ensure_leading_slash(path: &str) -> String {
    if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}

fn is_bridge_hop_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "connection"
            | "content-length"
            | "host"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailer"
            | "transfer-encoding"
            | "upgrade"
    )
}

fn bridge_error_response(
    context: &'static str,
    _error: impl std::fmt::Display,
) -> axum::response::Response {
    (StatusCode::BAD_GATEWAY, Json(json!({ "error": context }))).into_response()
}

async fn render_admin(
    state: AppState,
    headers: HeaderMap,
    mut query: AdminQuery,
    page: tjarvis_ui::AdminPage,
) -> axum::response::Response {
    let mut show_backup_details = true;
    if admin_rbac_mode_enabled(&state) {
        match access::current_session(&state, &headers).await {
            Ok(Some(session)) => {
                show_backup_details = session.is_owner;
                if page == tjarvis_ui::AdminPage::Backups && !session.is_owner {
                    return StatusCode::FORBIDDEN.into_response();
                }
                if query
                    .guild_id
                    .as_ref()
                    .is_some_and(|guild| guild != &session.guild_id)
                {
                    return StatusCode::FORBIDDEN.into_response();
                }
                query.guild_id = Some(session.guild_id);
            }
            Err(response) => return response,
            Ok(None) => {
                let guild_id = query
                    .guild_id
                    .clone()
                    .or_else(|| state.config.discord.dev_guild_id.clone())
                    .unwrap_or_else(|| "system".to_owned());
                let login_url = admin_login_url(&guild_id, &admin_return_to(&query, page));
                let message = signed_out_query(&query).then(|| {
                    "Signed out. Your admin session has been cleared on this device.".to_owned()
                });
                return Html(tjarvis_ui::render_admin_login_page(
                    tjarvis_ui::AdminLoginModel {
                        instance_name: state.config.instance_name.clone(),
                        guild_id,
                        login_url,
                        message,
                    },
                ))
                .into_response();
            }
        }
    }

    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match build_admin_model(&state, query.guild_id, query.channel_id, page).await {
        Ok(mut model) => {
            if !show_backup_details {
                // Keep the aggregate posture on Overview without leaking server paths.
                model.backups.backup_dir.clear();
                for item in model
                    .backups
                    .items
                    .iter_mut()
                    .chain(model.backups.latest.iter_mut())
                {
                    item.filename = "Owner only".into();
                    item.path.clear();
                }
            }
            Html(tjarvis_ui::render_admin_page(model)).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Html(render_admin_error(&error.to_string())),
        )
            .into_response(),
    }
}

async fn admin_discord_auth_start(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminAuthStartQuery>,
) -> axum::response::Response {
    if !admin_rbac_mode_enabled(&state) {
        return Redirect::to("/admin").into_response();
    }

    let Some(client_id) = state.config.discord.application_id.as_deref() else {
        return admin_login_error(&state, None, "DISCORD_APPLICATION_ID is not configured");
    };
    let Some(secret) = admin_session_secret(&state).map(str::to_owned) else {
        return admin_login_error(
            &state,
            query.guild_id.clone(),
            "TJARVIS_ADMIN_SESSION_SECRET is not configured",
        );
    };

    let guild_id = query
        .guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_default();
    if !is_discord_snowflake(&guild_id) {
        return admin_login_error(
            &state,
            Some(guild_id),
            "Select a Discord guild before login",
        );
    }

    let return_to = sanitize_return_to(query.return_to.as_deref());
    let payload = AdminOAuthStatePayload {
        guild_id: guild_id.clone(),
        return_to,
        exp: (Utc::now() + ChronoDuration::minutes(10)).timestamp(),
        nonce: Uuid::new_v4().to_string(),
    };
    let state_token = match encode_signed_payload(&secret, &payload) {
        Ok(value) => value,
        Err(error) => return admin_login_error(&state, Some(guild_id), &error.to_string()),
    };

    let redirect_uri = discord_redirect_uri(&state.config, &headers);
    let mut params = url::form_urlencoded::Serializer::new(String::new());
    params.append_pair("response_type", "code");
    params.append_pair("client_id", client_id);
    params.append_pair("scope", "identify");
    params.append_pair("state", &state_token);
    params.append_pair("redirect_uri", &redirect_uri);
    let auth_url = format!("{DISCORD_OAUTH_AUTHORIZE_URL}?{}", params.finish());

    let mut response = Redirect::to(&auth_url).into_response();
    append_set_cookie(
        &mut response,
        &build_cookie(
            &state.config,
            &headers,
            ADMIN_OAUTH_STATE_COOKIE,
            &state_token,
            10 * 60,
            true,
        ),
    );
    response
}

async fn admin_discord_auth_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminAuthCallbackQuery>,
) -> axum::response::Response {
    if let Some(error) = query.error {
        let description = query.error_description.unwrap_or(error);
        return admin_login_error(
            &state,
            None,
            &format!("Discord denied login: {description}"),
        );
    }

    let Some(secret) = admin_session_secret(&state).map(str::to_owned) else {
        return admin_login_error(
            &state,
            None,
            "TJARVIS_ADMIN_SESSION_SECRET is not configured",
        );
    };
    let Some(state_token) = query.state.as_deref() else {
        return admin_login_error(&state, None, "Discord login state is missing");
    };
    let Some(cookie_state) = cookie_value(&headers, ADMIN_OAUTH_STATE_COOKIE) else {
        return admin_login_error(&state, None, "Discord login state cookie is missing");
    };
    if !constant_time_eq(state_token.as_bytes(), cookie_state.as_bytes()) {
        return admin_login_error(&state, None, "Discord login state did not match");
    }

    let Some(oauth_state) = decode_signed_payload::<AdminOAuthStatePayload>(&secret, state_token)
    else {
        return admin_login_error(&state, None, "Discord login state is invalid");
    };
    if oauth_state.exp <= Utc::now().timestamp() {
        return admin_login_error(&state, Some(oauth_state.guild_id), "Discord login expired");
    }

    let Some(code) = query.code.as_deref() else {
        return admin_login_error(
            &state,
            Some(oauth_state.guild_id),
            "Discord login code is missing",
        );
    };

    let token = match exchange_discord_oauth_code(&state, &headers, code).await {
        Ok(token) => token,
        Err(error) => {
            return admin_login_error(
                &state,
                Some(oauth_state.guild_id),
                &format!("Discord token exchange failed: {error}"),
            )
        }
    };
    if !token.token_type.eq_ignore_ascii_case("Bearer") {
        return admin_login_error(
            &state,
            Some(oauth_state.guild_id),
            "Discord returned an unsupported token type",
        );
    }

    let user = match fetch_discord_oauth_user(&token.access_token).await {
        Ok(user) => user,
        Err(error) => {
            return admin_login_error(
                &state,
                Some(oauth_state.guild_id),
                &format!("Discord user lookup failed: {error}"),
            )
        }
    };
    let member_roles =
        match fetch_discord_member_roles(&state, &oauth_state.guild_id, &user.id).await {
            Ok(roles) => roles,
            Err(error) => {
                return admin_login_error(
                    &state,
                    Some(oauth_state.guild_id),
                    &format!("Discord guild membership check failed: {error}"),
                )
            }
        };

    let rbac = match admin_rbac(&state.pool, &oauth_state.guild_id).await {
        Ok(rbac) => rbac,
        Err(error) => {
            return admin_login_error(
                &state,
                Some(oauth_state.guild_id),
                &format!("RBAC policy lookup failed: {error}"),
            )
        }
    };
    let is_owner = state.config.discord.owner_user_id.as_deref() == Some(user.id.as_str());
    let role_allowed = member_roles
        .iter()
        .any(|role_id| rbac.role_ids.iter().any(|allowed| allowed == role_id));
    let owner_allowed = rbac.owner_bypass && is_owner;
    if !owner_allowed && !role_allowed {
        return admin_login_error(
            &state,
            Some(oauth_state.guild_id),
            "Your Discord account does not have an admin-panel role for this server",
        );
    }

    let username = user.global_name.unwrap_or(user.username);
    let session = AdminSessionPayload {
        guild_id: oauth_state.guild_id.clone(),
        user_id: user.id,
        username,
        role_ids: member_roles,
        is_owner,
        exp: (Utc::now() + ChronoDuration::seconds(state.config.admin_session_ttl_seconds as i64))
            .timestamp(),
        dev_binding: None,
    };
    let session_token = match encode_signed_payload(&secret, &session) {
        Ok(value) => value,
        Err(error) => {
            return admin_login_error(
                &state,
                Some(oauth_state.guild_id),
                &format!("Admin session creation failed: {error}"),
            )
        }
    };

    let mut response = Redirect::to(&oauth_state.return_to).into_response();
    append_set_cookie(
        &mut response,
        &build_cookie(
            &state.config,
            &headers,
            ADMIN_SESSION_COOKIE,
            &session_token,
            state.config.admin_session_ttl_seconds,
            true,
        ),
    );
    append_set_cookie(
        &mut response,
        &clear_cookie(&state.config, &headers, ADMIN_OAUTH_STATE_COOKIE),
    );
    response
}

async fn admin_dev_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AdminDevLoginForm>,
) -> axum::response::Response {
    if !admin_rbac_mode_enabled(&state) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if headers
        .get("sec-fetch-site")
        .is_some_and(|site| site == "cross-site")
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let guild_id = form
        .guild_id
        .clone()
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_default();
    let Some(login) = state.config.development_login_for(&guild_id) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let username = form.username.as_deref().unwrap_or_default().trim();
    let password = form.password.as_deref().unwrap_or_default().trim();
    let username_matches = constant_time_eq(
        username.as_bytes(),
        login.username.expose_secret().as_bytes(),
    );
    let password_matches = constant_time_eq(
        password.as_bytes(),
        login.password.expose_secret().as_bytes(),
    );
    if !username_matches || !password_matches {
        return admin_login_error(&state, None, "Developer credentials are invalid");
    }

    let Some(secret) = admin_session_secret(&state).map(str::to_owned) else {
        return admin_login_error(
            &state,
            None,
            "TJARVIS_ADMIN_SESSION_SECRET is not configured",
        );
    };

    let dev_binding = developer_session_binding(&secret, &guild_id, login);
    let return_to = sanitize_return_to(form.return_to.as_deref());
    let session = AdminSessionPayload {
        guild_id,
        user_id: format!("dev:{username}"),
        username: username.to_owned(),
        role_ids: vec![],
        is_owner: true,
        exp: (Utc::now() + ChronoDuration::seconds(state.config.admin_session_ttl_seconds as i64))
            .timestamp(),
        dev_binding: Some(dev_binding),
    };

    let session_token = match encode_signed_payload(&secret, &session) {
        Ok(value) => value,
        Err(error) => {
            return admin_login_error(
                &state,
                None,
                &format!("Admin session creation failed: {error}"),
            )
        }
    };

    let mut response = Redirect::to(&return_to).into_response();
    append_set_cookie(
        &mut response,
        &build_cookie(
            &state.config,
            &headers,
            ADMIN_SESSION_COOKIE,
            &session_token,
            state.config.admin_session_ttl_seconds,
            true,
        ),
    );
    response
}

async fn admin_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminQuery>,
) -> axum::response::Response {
    let guild_id = query
        .guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone());
    let mut params = url::form_urlencoded::Serializer::new(String::new());
    params.append_pair("signed_out", "1");
    if let Some(guild_id) = guild_id.as_deref().filter(|value| !value.is_empty()) {
        params.append_pair("guild_id", guild_id);
    }
    let redirect_to = format!("/admin?{}", params.finish());
    let mut response = Redirect::to(&redirect_to).into_response();
    append_set_cookie(
        &mut response,
        &clear_cookie(&state.config, &headers, ADMIN_SESSION_COOKIE),
    );
    response
}

async fn admin_session(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let session = match access::current_session(&state, &headers).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    let expires_at = session
        .as_ref()
        .and_then(|session| DateTime::<Utc>::from_timestamp(session.exp, 0));
    (
        [(header::CACHE_CONTROL, "private, no-store")],
        Json(AdminSessionResponse {
            authenticated: session.is_some(),
            guild_id: session.as_ref().map(|session| session.guild_id.clone()),
            user_id: session.as_ref().map(|session| session.user_id.clone()),
            username: session.as_ref().map(|session| session.username.clone()),
            is_owner: session
                .as_ref()
                .map(|session| session.is_owner)
                .unwrap_or(false),
            role_ids: session
                .as_ref()
                .map(|session| session.role_ids.clone())
                .unwrap_or_default(),
            expires_at,
        }),
    )
        .into_response()
}

async fn admin_api_overview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match build_admin_model(
        &state,
        query.guild_id,
        query.channel_id,
        tjarvis_ui::AdminPage::Overview,
    )
    .await
    {
        Ok(model) => (StatusCode::OK, Json(admin_overview_response(&model))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn admin_rbac_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query
        .guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_else(|| "system".to_owned());

    match admin_rbac(&state.pool, &guild_id).await {
        Ok(rbac) => (
            StatusCode::OK,
            Json(AdminRbacResponse {
                guild_id,
                role_ids: rbac.role_ids,
                owner_bypass: rbac.owner_bypass,
            }),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn update_admin_rbac(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AdminRbacRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let guild_id = request.guild_id.trim();
    if guild_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "guild_id cannot be empty" })),
        )
            .into_response();
    }

    let mut role_ids = Vec::new();
    for role_id in request.role_ids {
        let role_id = role_id.trim().to_owned();
        if role_id.is_empty() || role_id == guild_id {
            continue;
        }
        if let Err(error) = tjarvis_roles::validate_role_id(&role_id) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
        if !role_ids.iter().any(|existing| existing == &role_id) {
            role_ids.push(role_id);
        }
    }

    let owner_bypass = request.owner_bypass.unwrap_or(true);
    if !owner_bypass {
        let cached = match tjarvis_db::list_discord_roles_cache(&state.pool, guild_id).await {
            Ok(roles) => roles,
            Err(error) => return automation_error_response(error),
        };
        if !cached.iter().any(|role| role_ids.contains(&role.role_id)) {
            return (
                StatusCode::BAD_REQUEST,
                Json(
                    json!({"error": "Allow owner bypass or select at least one synced admin role"}),
                ),
            )
                .into_response();
        }
    }

    let value = json!({
        "role_ids": role_ids,
        "owner_bypass": owner_bypass,
        "source": "admin_ui",
    });

    match tjarvis_db::set_guild_setting(
        &state.pool,
        guild_id,
        ADMIN_RBAC_SETTING,
        value,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(setting) => (StatusCode::OK, Json(json!({ "setting": setting }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn admin_write_mode_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query
        .guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_else(|| "system".to_owned());
    let requested = match requested_write_mode(&state.pool, &guild_id).await {
        Ok(value) => value,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response()
        }
    };
    Json(write_mode_response(
        &state.config,
        guild_id,
        requested.as_deref(),
    ))
    .into_response()
}

fn write_mode_response(
    config: &AppConfig,
    guild_id: String,
    requested: Option<&str>,
) -> AdminWriteModeResponse {
    let mode = config.write_mode.for_guild(requested);
    AdminWriteModeResponse {
        guild_id,
        write_mode: mode.as_str().to_owned(),
        requested_write_mode: requested
            .and_then(|value| value.parse::<WriteMode>().ok())
            .map(|mode| mode.as_str().to_owned()),
        default_write_mode: config.write_mode.as_str().to_owned(),
        live_ready: mode.allows_live_writes(),
    }
}

async fn update_admin_write_mode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AdminWriteModeRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let guild_id = request.guild_id.trim();
    if guild_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "guild_id cannot be empty" })),
        )
            .into_response();
    }
    let write_mode = match request.write_mode.parse::<WriteMode>() {
        Ok(mode) => mode,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response()
        }
    };
    if write_mode.allows_live_writes() && !state.config.write_mode.allows_live_writes() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "Global Test mode blocks Live Discord. No change was saved." })),
        )
            .into_response();
    }
    let value = json!({
        "write_mode": write_mode.as_str(),
        "source": "admin_ui",
    });

    match tjarvis_db::set_guild_setting(
        &state.pool,
        guild_id,
        RUNTIME_WRITE_MODE_SETTING,
        value,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(_) => Json(write_mode_response(
            &state.config,
            guild_id.to_owned(),
            Some(write_mode.as_str()),
        ))
        .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn build_admin_model(
    state: &AppState,
    guild_id: Option<String>,
    selected_channel_id: Option<String>,
    page: tjarvis_ui::AdminPage,
) -> Result<tjarvis_ui::AdminUiModel> {
    let guild_id = guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_else(|| "system".to_owned());
    let database_ready = tjarvis_db::check(&state.pool).await.is_ok();
    let discord_plan = tjarvis_discord::plan(&state.config);
    let doctor = tjarvis_doctor::run_for_guild(&state.config, &state.pool, &guild_id).await;
    let runtime_write_mode = requested_write_mode(&state.pool, &guild_id).await?;
    let effective_runtime_write_mode = state
        .config
        .write_mode
        .for_guild(runtime_write_mode.as_deref());
    let modules = admin_modules(&state.pool, &guild_id).await?;
    let audit_events = tjarvis_db::list_recent_audit_log(&state.pool, Some(&guild_id), 80)
        .await?
        .into_iter()
        .map(admin_audit_event)
        .collect::<Vec<_>>();
    let backups = admin_backups(&state.config)?;
    let admin_rbac = admin_rbac(&state.pool, &guild_id).await?;
    maybe_seed_discord_cache(state, &guild_id, page).await;

    let webhooks = tjarvis_db::list_webhooks(&state.pool, &guild_id)
        .await
        .unwrap_or_default();
    let webhook_ready_count = webhooks
        .iter()
        .filter(|webhook| webhook.status == "active")
        .count();
    let admin_webhooks = webhooks
        .iter()
        .cloned()
        .map(admin_webhook)
        .collect::<Vec<_>>();
    let translation_routes = tjarvis_db::list_translation_routes(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_translation_route)
        .collect::<Vec<_>>();
    let translation_groups = admin_translation_groups(&state.pool, &guild_id).await?;
    let translation_route_count = translation_routes.len();
    let translation_group_count = translation_groups.len();
    let translation_mesh_doctor = build_translation_mesh_doctor(&state.pool, &guild_id).await?;
    let translation_mesh_blocked_count = translation_mesh_doctor
        .issues
        .iter()
        .filter(|issue| issue.status == "blocked")
        .count();
    let translation_mesh_issue_count = translation_mesh_doctor.issues.len();
    let (guilds, channels, roles) =
        admin_discord_cache(&state.pool, &guild_id, admin_rbac_mode_enabled(state)).await?;
    let event_sources = tjarvis_db::list_event_sources(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_event_source)
        .collect::<Vec<_>>();
    let event_series = tjarvis_db::list_event_series(&state.pool, Some(&guild_id), 50)
        .await?
        .into_iter()
        .map(admin_event_series)
        .collect::<Vec<_>>();
    let events = tjarvis_db::list_event_summaries(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_event_summary)
        .collect::<Vec<_>>();
    let scheduled_announcements =
        tjarvis_db::list_scheduled_announcements(&state.pool, Some(&guild_id), 50)
            .await?
            .into_iter()
            .map(admin_scheduled_announcement)
            .collect::<Vec<_>>();
    let event_reminders = tjarvis_db::list_event_reminders(&state.pool, Some(&guild_id), 50)
        .await?
        .into_iter()
        .map(admin_event_reminder)
        .collect::<Vec<_>>();
    let welcome_rules = tjarvis_db::list_welcome_rules(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_welcome_rule)
        .collect::<Vec<_>>();
    let goodbye_rules = tjarvis_db::list_goodbye_rules(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_goodbye_rule)
        .collect::<Vec<_>>();
    let autorole_rules = tjarvis_db::list_autorole_rules(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_autorole_rule)
        .collect::<Vec<_>>();
    let autorole_assignments =
        tjarvis_db::list_autorole_assignments(&state.pool, Some(&guild_id), 50)
            .await?
            .into_iter()
            .map(admin_autorole_assignment)
            .collect::<Vec<_>>();
    let role_panel_records = tjarvis_db::list_role_panels(&state.pool, &guild_id).await?;
    let mut role_panels = Vec::with_capacity(role_panel_records.len());
    for panel in role_panel_records {
        let option_count = tjarvis_db::list_role_panel_options(&state.pool, panel.id)
            .await?
            .len();
        role_panels.push(admin_role_panel(panel, option_count));
    }
    let reaction_roles = tjarvis_db::list_reaction_roles(&state.pool, &guild_id)
        .await?
        .into_iter()
        .map(admin_reaction_role)
        .collect::<Vec<_>>();
    let reaction_role_assignments =
        tjarvis_db::list_reaction_role_assignments(&state.pool, Some(&guild_id), 50)
            .await?
            .into_iter()
            .map(admin_reaction_role_assignment)
            .collect::<Vec<_>>();

    Ok(tjarvis_ui::AdminUiModel {
        active_page: page,
        guild_id,
        selected_channel_id,
        status: tjarvis_ui::AdminStatus {
            instance_name: state.config.instance_name.clone(),
            environment: state.config.env.clone(),
            write_mode: effective_runtime_write_mode.to_string(),
            bind_addr: state.config.bind_addr.to_string(),
            admin_mode: state.config.admin_mode.clone(),
            database_ready,
            discord_configured: discord_plan.configured,
            admin_private: state.config.bind_addr.ip().is_loopback(),
            health_status: if database_ready { "ready" } else { "blocked" }.to_owned(),
            required_intents: discord_plan
                .required_intents
                .into_iter()
                .map(str::to_owned)
                .collect(),
        },
        admin_rbac,
        modules,
        doctor: tjarvis_ui::AdminDoctorReport {
            overall: doctor.overall,
            checks: doctor
                .checks
                .into_iter()
                .map(|check| tjarvis_ui::AdminDoctorCheck {
                    key: check.key,
                    status: check.status,
                    message: check.message,
                    fix: check.fix,
                })
                .collect(),
        },
        audit_events,
        backups,
        guilds,
        channels,
        roles,
        webhook_count: webhooks.len(),
        webhook_ready_count,
        webhooks: admin_webhooks,
        translation_route_count,
        translation_group_count,
        translation_mesh_issue_count,
        translation_mesh_blocked_count,
        translation_routes,
        translation_groups,
        event_sources,
        event_series,
        events,
        scheduled_announcements,
        event_reminders,
        welcome_rules,
        goodbye_rules,
        autorole_rules,
        autorole_assignments,
        role_panels,
        reaction_roles,
        reaction_role_assignments,
    })
}

fn admin_overview_response(model: &tjarvis_ui::AdminUiModel) -> AdminOverviewResponse {
    AdminOverviewResponse {
        guild_id: model.guild_id.clone(),
        guild_name: admin_overview_guild_name(model),
        write_mode: admin_overview_write_mode(model),
        api_mode: "rust",
        next_action: admin_overview_next_action(model),
        safety_signals: admin_overview_safety_signals(model),
        launch_gates: admin_overview_launch_gates(model),
        workflows: admin_overview_workflows(model),
        module_signals: admin_overview_module_signals(model),
        activity: admin_overview_activity(model),
        backup: admin_overview_backup(model),
    }
}

fn admin_overview_write_mode(model: &tjarvis_ui::AdminUiModel) -> String {
    if model.status.write_mode == WriteMode::Live.as_str() {
        WriteMode::Live.as_str().to_owned()
    } else {
        WriteMode::DryRun.as_str().to_owned()
    }
}

fn admin_overview_guild_name(model: &tjarvis_ui::AdminUiModel) -> String {
    model
        .guilds
        .iter()
        .find(|guild| guild.guild_id == model.guild_id)
        .and_then(|guild| guild.name.as_ref())
        .filter(|name| !name.trim().is_empty() && !name.eq_ignore_ascii_case("unknown"))
        .cloned()
        .unwrap_or_else(|| "Selected Discord server".to_owned())
}

fn overview_state(readiness: Readiness) -> &'static str {
    match readiness {
        Readiness::Ok => "ok",
        Readiness::Warning => "warn",
        Readiness::Blocked => "blocked",
    }
}

fn overview_score(readiness: Readiness) -> u8 {
    match readiness {
        Readiness::Ok => 92,
        Readiness::Warning => 68,
        Readiness::Blocked => 28,
    }
}

fn admin_overview_access_ready(model: &tjarvis_ui::AdminUiModel) -> bool {
    model.admin_rbac.owner_bypass || !model.admin_rbac.role_ids.is_empty()
}

fn admin_overview_sync_ready(model: &tjarvis_ui::AdminUiModel) -> bool {
    !model.guilds.is_empty() && (!model.channels.is_empty() || !model.roles.is_empty())
}

fn admin_overview_ready_channels(model: &tjarvis_ui::AdminUiModel) -> usize {
    model
        .channels
        .iter()
        .filter(|channel| channel.bot_can_view && channel.bot_can_send_messages)
        .count()
}

fn admin_overview_blocked_channels(model: &tjarvis_ui::AdminUiModel) -> usize {
    model
        .channels
        .iter()
        .filter(|channel| !channel.bot_can_view || !channel.bot_can_send_messages)
        .count()
}

fn admin_overview_webhook_state(model: &tjarvis_ui::AdminUiModel) -> &'static str {
    if model.webhook_count == 0 {
        "warn"
    } else if model.webhook_ready_count == 0 {
        "blocked"
    } else if model.webhook_ready_count < model.webhook_count {
        "warn"
    } else {
        "ok"
    }
}

fn admin_overview_next_action(model: &tjarvis_ui::AdminUiModel) -> AdminOverviewNextAction {
    if !admin_overview_sync_ready(model) {
        return AdminOverviewNextAction {
            label: "Sync Discord first",
            reason: "Server roles and channels are not fully cached yet, so setup controls should stay guided."
                .to_owned(),
            href: "/admin/channels",
            state: "warn",
            route_code: "SYNC",
        };
    }

    if !admin_overview_access_ready(model) {
        return AdminOverviewNextAction {
            label: "Protect owner access",
            reason:
                "Select the Discord roles that can use the admin panel before broad workflow setup."
                    .to_owned(),
            href: "/admin/setup",
            state: "warn",
            route_code: "RBAC",
        };
    }

    if model.doctor.overall != Readiness::Ok {
        return AdminOverviewNextAction {
            label: "Run Doctor before live proof",
            reason: "Doctor still has warnings or blockers. Clear those before arming a controlled Discord output."
                .to_owned(),
            href: "/admin/doctor",
            state: overview_state(model.doctor.overall),
            route_code: "DOC",
        };
    }

    if model.webhook_ready_count == 0 {
        return AdminOverviewNextAction {
            label: "Prepare posting identity",
            reason: "No active module webhook is ready yet, so Discord-facing output should remain preview-only."
                .to_owned(),
            href: "/admin/webhooks",
            state: "warn",
            route_code: "HOOK",
        };
    }

    AdminOverviewNextAction {
        label: "Prove the next live route",
        reason: "Core setup is visible. Keep writes gated, then intentionally prove one narrow Discord output."
            .to_owned(),
        href: "/admin/translation",
        state: if model.status.write_mode == WriteMode::Live.as_str() {
            "warn"
        } else {
            "ok"
        },
        route_code: "SAFE",
    }
}

fn admin_overview_safety_signals(model: &tjarvis_ui::AdminUiModel) -> Vec<AdminOverviewSignal> {
    let blocked_channels = admin_overview_blocked_channels(model);
    let ready_channels = admin_overview_ready_channels(model);
    vec![
        AdminOverviewSignal {
            label: "Posting mode",
            value: if model.status.write_mode == WriteMode::Live.as_str() {
                "Live armed".to_owned()
            } else {
                "Test mode only".to_owned()
            },
            detail: if model.status.write_mode == WriteMode::Live.as_str() {
                "Live writes are armed globally; module gates and Doctor checks still apply."
                    .to_owned()
            } else {
                "Discord writes stay gated until a deliberate live smoke.".to_owned()
            },
            state: if model.status.write_mode == WriteMode::Live.as_str() {
                "warn"
            } else {
                "ok"
            },
        },
        AdminOverviewSignal {
            label: "Permission check",
            value: match model.doctor.overall {
                Readiness::Ok => "Clear",
                Readiness::Warning => "Warning",
                Readiness::Blocked => "Blocked",
            }
            .to_owned(),
            detail: "Doctor is the gate before live writes and broad executor proof.".to_owned(),
            state: overview_state(model.doctor.overall),
        },
        AdminOverviewSignal {
            label: "Posting identities",
            value: format!(
                "{}/{} ready",
                model.webhook_ready_count, model.webhook_count
            ),
            detail: "Module output should route through active, checked webhooks.".to_owned(),
            state: admin_overview_webhook_state(model),
        },
        AdminOverviewSignal {
            label: "Channel cache",
            value: format!("{blocked_channels} blocked"),
            detail: format!(
                "{ready_channels} channels are visible and send-capable for setup flows."
            ),
            state: if blocked_channels == 0 { "ok" } else { "warn" },
        },
    ]
}

fn admin_overview_launch_gates(model: &tjarvis_ui::AdminUiModel) -> Vec<AdminOverviewLaunchGate> {
    let enabled_modules = model.modules.iter().filter(|module| module.enabled).count();
    vec![
        AdminOverviewLaunchGate {
            id: "access",
            label: "Protect access",
            detail: if admin_overview_access_ready(model) {
                "Discord RBAC or owner bypass is configured.".to_owned()
            } else {
                "Select owner/admin roles before production use.".to_owned()
            },
            state: if admin_overview_access_ready(model) {
                "ok"
            } else {
                "warn"
            },
            href: "/admin/setup",
        },
        AdminOverviewLaunchGate {
            id: "sync",
            label: "Sync Discord",
            detail: format!(
                "{} cached channels and {} cached roles are available.",
                model.channels.len(),
                model.roles.len()
            ),
            state: if admin_overview_sync_ready(model) {
                "ok"
            } else {
                "warn"
            },
            href: "/admin/channels",
        },
        AdminOverviewLaunchGate {
            id: "doctor",
            label: "Check permissions",
            detail: "Doctor must be clean or understood before live proof.".to_owned(),
            state: overview_state(model.doctor.overall),
            href: "/admin/doctor",
        },
        AdminOverviewLaunchGate {
            id: "identity",
            label: "Set posting identity",
            detail: format!(
                "{}/{} active webhooks ready.",
                model.webhook_ready_count, model.webhook_count
            ),
            state: admin_overview_webhook_state(model),
            href: "/admin/webhooks",
        },
        AdminOverviewLaunchGate {
            id: "workflow",
            label: "Create first workflow",
            detail: format!("{enabled_modules} modules are enabled in the owner console."),
            state: if enabled_modules > 0 { "ok" } else { "warn" },
            href: "/admin/modules",
        },
        AdminOverviewLaunchGate {
            id: "proof",
            label: "Prove output",
            detail: "Controlled live Discord proof remains the next product gate.".to_owned(),
            state: "warn",
            href: "/admin/logs",
        },
    ]
}

fn admin_overview_workflows(model: &tjarvis_ui::AdminUiModel) -> Vec<AdminOverviewWorkflow> {
    let onboarding_count =
        model.welcome_rules.len() + model.goodbye_rules.len() + model.autorole_rules.len();
    let role_count = model.role_panels.len() + model.reaction_roles.len();
    let events_count =
        model.events.len() + model.event_series.len() + model.scheduled_announcements.len();
    vec![
        AdminOverviewWorkflow {
            id: "translate",
            label: "Translate conversations",
            description: "Mesh channels, preserve replies, and mirror reactions.",
            href: "/admin/translation",
            code: "TRN",
            state: if model.translation_mesh_blocked_count > 0 {
                "blocked"
            } else if model.translation_mesh_issue_count > 0
                || model.translation_group_count + model.translation_route_count == 0
            {
                "warn"
            } else {
                "ok"
            },
            metric: format!(
                "{} meshes / {} routes",
                model.translation_group_count, model.translation_route_count
            ),
        },
        AdminOverviewWorkflow {
            id: "events",
            label: "Announce events",
            description: "Schedule recurring events, posts, and reminders.",
            href: "/admin/events",
            code: "EVT",
            state: if events_count > 0 { "ok" } else { "warn" },
            metric: format!("{} scheduled items", events_count),
        },
        AdminOverviewWorkflow {
            id: "welcome",
            label: "Welcome members",
            description: "Arrival, departure, and autorole routes.",
            href: "/admin/onboarding",
            code: "ARR",
            state: if onboarding_count > 0 { "ok" } else { "warn" },
            metric: format!("{} rules", onboarding_count),
        },
        AdminOverviewWorkflow {
            id: "roles",
            label: "Let members pick roles",
            description: "Role panels and reaction-role bindings.",
            href: "/admin/role-panels",
            code: "ROL",
            state: if role_count > 0 { "warn" } else { "blocked" },
            metric: format!("{} role surfaces", role_count),
        },
        AdminOverviewWorkflow {
            id: "tickets",
            label: "Run support tickets",
            description: "Forms, intake, and staff support routes.",
            href: "/admin/tickets",
            code: "SUP",
            state: admin_overview_module_state(model, "tickets"),
            metric: "API route ready".to_owned(),
        },
        AdminOverviewWorkflow {
            id: "polls",
            label: "Start a poll or giveaway",
            description: "Lifecycle jobs exist; live Discord publish proof remains.",
            href: "/admin/polls",
            code: "POP",
            state: if model.status.write_mode == WriteMode::Live.as_str() {
                "warn"
            } else {
                "blocked"
            },
            metric: "lifecycle wired".to_owned(),
        },
    ]
}

fn admin_overview_module_state(model: &tjarvis_ui::AdminUiModel, module_key: &str) -> &'static str {
    model
        .modules
        .iter()
        .find(|module| module.module_key == module_key)
        .map(|module| overview_state(module.readiness))
        .unwrap_or("warn")
}

fn admin_overview_module_score(model: &tjarvis_ui::AdminUiModel, module_key: &str) -> u8 {
    model
        .modules
        .iter()
        .find(|module| module.module_key == module_key)
        .map(|module| overview_score(module.readiness))
        .unwrap_or(52)
}

fn admin_overview_module_signals(
    model: &tjarvis_ui::AdminUiModel,
) -> Vec<AdminOverviewModuleSignal> {
    let access_ready = admin_overview_access_ready(model);
    let translation_state = if model.translation_mesh_blocked_count > 0 {
        "blocked"
    } else if model.translation_mesh_issue_count > 0 {
        "warn"
    } else {
        "ok"
    };
    let translation_score = match translation_state {
        "ok" => 88,
        "warn" => 72,
        _ => 35,
    };
    let events_score = if model.events.is_empty() && model.event_series.is_empty() {
        55
    } else {
        90
    };
    let roles_score = if model.role_panels.is_empty() && model.reaction_roles.is_empty() {
        45
    } else {
        74
    };

    vec![
        AdminOverviewModuleSignal {
            name: "Access",
            value: if access_ready { 92 } else { 42 },
            state: if access_ready { "ok" } else { "warn" },
        },
        AdminOverviewModuleSignal {
            name: "Doctor",
            value: overview_score(model.doctor.overall),
            state: overview_state(model.doctor.overall),
        },
        AdminOverviewModuleSignal {
            name: "Translation",
            value: translation_score,
            state: translation_state,
        },
        AdminOverviewModuleSignal {
            name: "Events",
            value: events_score,
            state: if events_score >= 80 { "ok" } else { "warn" },
        },
        AdminOverviewModuleSignal {
            name: "Roles",
            value: roles_score,
            state: if roles_score >= 80 { "ok" } else { "warn" },
        },
        AdminOverviewModuleSignal {
            name: "Tickets",
            value: admin_overview_module_score(model, "tickets"),
            state: admin_overview_module_state(model, "tickets"),
        },
    ]
}

fn admin_overview_activity(model: &tjarvis_ui::AdminUiModel) -> Vec<AdminOverviewActivity> {
    let mut activity = model
        .audit_events
        .iter()
        .take(4)
        .map(|event| AdminOverviewActivity {
            id: event.id.to_string(),
            time: event.created_at.format("%Y-%m-%d %H:%M").to_string(),
            route: admin_overview_route_code(event.module_key.as_deref()),
            actor: if event.actor_user_id.is_some() {
                "operator".to_owned()
            } else {
                "system".to_owned()
            },
            summary: admin_overview_activity_summary(event),
            state: admin_overview_activity_state(event),
        })
        .collect::<Vec<_>>();

    if activity.is_empty() {
        activity.push(AdminOverviewActivity {
            id: "empty".to_owned(),
            time: Utc::now().format("%Y-%m-%d %H:%M").to_string(),
            route: "SYS".to_owned(),
            actor: "system".to_owned(),
            summary: "No recent audit activity for this guild yet.".to_owned(),
            state: "warn",
        });
    }

    activity
}

fn admin_overview_route_code(module_key: Option<&str>) -> String {
    let value = module_key.unwrap_or("system");
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphabetic())
        .take(3)
        .collect::<String>()
        .to_ascii_uppercase()
}

fn admin_overview_activity_summary(event: &tjarvis_ui::AdminAuditEvent) -> String {
    let action = event.action.replace(['_', '-'], " ");
    match event.module_key.as_deref() {
        Some(module) if !module.trim().is_empty() => format!("{module}: {action}"),
        _ => action,
    }
}

fn admin_overview_activity_state(event: &tjarvis_ui::AdminAuditEvent) -> &'static str {
    let action = event.action.to_ascii_lowercase();
    if action.contains("blocked") || action.contains("fail") || action.contains("error") {
        "blocked"
    } else if action.contains("dry") || action.contains("warn") || action.contains("gate") {
        "warn"
    } else {
        "ok"
    }
}

fn admin_overview_backup(model: &tjarvis_ui::AdminUiModel) -> AdminOverviewBackup {
    match model.backups.latest.as_ref() {
        Some(latest) => {
            let status = latest.verification_status.to_ascii_lowercase();
            AdminOverviewBackup {
                label: "Backup safety net",
                detail: format!("Latest backup is {}.", latest.verification_status),
                state: if matches!(status.as_str(), "verified" | "ok") {
                    "ok"
                } else if status.contains("failed") || status.contains("error") {
                    "blocked"
                } else {
                    "warn"
                },
            }
        }
        None => AdminOverviewBackup {
            label: "Backup safety net",
            detail: "No backup artifact has been recorded yet.".to_owned(),
            state: "warn",
        },
    }
}

async fn admin_rbac(pool: &PgPool, guild_id: &str) -> Result<tjarvis_ui::AdminRbac> {
    let Some(setting) = tjarvis_db::get_guild_setting(pool, guild_id, ADMIN_RBAC_SETTING).await?
    else {
        return Ok(tjarvis_ui::AdminRbac {
            role_ids: Vec::new(),
            owner_bypass: true,
        });
    };

    let role_ids = setting
        .value
        .get("role_ids")
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::trim)
                // Older policies could include the guild's implicit @everyone role.
                // Apply the same exclusion as the write endpoint on every read.
                .filter(|value| !value.is_empty() && *value != guild_id)
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let owner_bypass = setting
        .value
        .get("owner_bypass")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);

    Ok(tjarvis_ui::AdminRbac {
        role_ids,
        owner_bypass,
    })
}

async fn admin_modules(pool: &PgPool, guild_id: &str) -> Result<Vec<tjarvis_ui::AdminModule>> {
    let persisted = tjarvis_db::list_modules(pool, guild_id).await?;
    let guild_allowed = tjarvis_db::guild_is_allowed(pool, guild_id).await?;
    Ok(MODULE_CATALOG
        .iter()
        .map(|(module_key, display_name, phase, implemented)| {
            let record = persisted
                .iter()
                .find(|record| record.module_key == *module_key);
            tjarvis_ui::AdminModule {
                module_key: (*module_key).to_owned(),
                display_name: (*display_name).to_owned(),
                phase: (*phase).to_owned(),
                enabled: guild_allowed && record.is_none_or(|record| record.enabled),
                implemented: *implemented,
                readiness: if *implemented {
                    Readiness::Ok
                } else {
                    Readiness::Warning
                },
                last_action_at: record.and_then(|record| record.last_action_at),
                last_error: record.and_then(|record| record.last_error.clone()),
            }
        })
        .collect())
}

async fn admin_discord_cache(
    pool: &PgPool,
    selected_guild_id: &str,
    scoped: bool,
) -> Result<(
    Vec<tjarvis_ui::AdminDiscordGuild>,
    Vec<tjarvis_ui::AdminDiscordChannel>,
    Vec<tjarvis_ui::AdminDiscordRole>,
)> {
    let guild_records = tjarvis_db::list_discord_guilds_cache(pool).await?;
    let mut guilds = Vec::with_capacity(guild_records.len());
    let mut selected_channels = Vec::new();
    let mut selected_roles = Vec::new();

    for guild in guild_records {
        if scoped && guild.guild_id != selected_guild_id {
            continue;
        }
        let channel_records =
            tjarvis_db::list_discord_channels_cache(pool, &guild.guild_id).await?;
        if guild.guild_id == selected_guild_id {
            selected_channels = channel_records
                .iter()
                .cloned()
                .map(admin_discord_channel)
                .collect();
            selected_roles = tjarvis_db::list_discord_roles_cache(pool, &guild.guild_id)
                .await?
                .into_iter()
                .map(admin_discord_role)
                .collect();
        }
        guilds.push(admin_discord_guild(guild, &channel_records));
    }

    if selected_channels.is_empty() && selected_guild_id != "system" {
        selected_channels = tjarvis_db::list_discord_channels_cache(pool, selected_guild_id)
            .await?
            .into_iter()
            .map(admin_discord_channel)
            .collect();
    }
    if selected_roles.is_empty() && selected_guild_id != "system" {
        selected_roles = tjarvis_db::list_discord_roles_cache(pool, selected_guild_id)
            .await?
            .into_iter()
            .map(admin_discord_role)
            .collect();
    }

    Ok((guilds, selected_channels, selected_roles))
}

async fn maybe_seed_discord_cache(state: &AppState, guild_id: &str, page: tjarvis_ui::AdminPage) {
    if guild_id == "system"
        || !matches!(
            page,
            tjarvis_ui::AdminPage::Setup
                | tjarvis_ui::AdminPage::Guilds
                | tjarvis_ui::AdminPage::Channels
                | tjarvis_ui::AdminPage::Events
                | tjarvis_ui::AdminPage::Onboarding
        )
    {
        return;
    }

    let channel_count = tjarvis_db::list_discord_channels_cache(&state.pool, guild_id)
        .await
        .map(|channels| channels.len())
        .unwrap_or_default();
    let role_count = tjarvis_db::list_discord_roles_cache(&state.pool, guild_id)
        .await
        .map(|roles| roles.len())
        .unwrap_or_default();
    if channel_count > 0 && role_count > 0 {
        return;
    }

    if let Err(error) = sync_discord_cache_for_guild(state, guild_id, None).await {
        tracing::warn!(%guild_id, error = %error, "failed to seed Discord guild cache");
    }
}

fn admin_discord_guild(
    record: tjarvis_db::DiscordGuildCacheRecord,
    channels: &[tjarvis_db::DiscordChannelCacheRecord],
) -> tjarvis_ui::AdminDiscordGuild {
    let ready_channel_count = channels
        .iter()
        .filter(|channel| matches!(admin_channel_readiness(channel), Readiness::Ok))
        .count();
    let blocked_channel_count = channels
        .iter()
        .filter(|channel| matches!(admin_channel_readiness(channel), Readiness::Blocked))
        .count();
    let last_synced_at = channels
        .iter()
        .filter_map(|channel| channel.last_synced_at)
        .max();

    tjarvis_ui::AdminDiscordGuild {
        guild_id: record.guild_id,
        name: record.name,
        icon_hash: record.icon_hash,
        is_allowed: record.is_allowed,
        channel_count: channels.len(),
        ready_channel_count,
        blocked_channel_count,
        last_seen_at: record.last_seen_at,
        last_synced_at,
    }
}

fn admin_discord_channel(
    record: tjarvis_db::DiscordChannelCacheRecord,
) -> tjarvis_ui::AdminDiscordChannel {
    tjarvis_ui::AdminDiscordChannel {
        guild_id: record.guild_id,
        channel_id: record.channel_id,
        parent_channel_id: record.parent_channel_id,
        name: record.name,
        kind: record.kind,
        position: record.position,
        nsfw: record.nsfw,
        bot_can_view: record.bot_can_view,
        bot_can_send_messages: record.bot_can_send_messages,
        bot_can_manage_messages: record.bot_can_manage_messages,
        bot_can_read_message_history: record.bot_can_read_message_history,
        bot_can_manage_webhooks: record.bot_can_manage_webhooks,
        bot_can_add_reactions: record.bot_can_add_reactions,
        bot_can_embed_links: record.bot_can_embed_links,
        bot_can_attach_files: record.bot_can_attach_files,
        bot_can_use_external_emojis: record.bot_can_use_external_emojis,
        webhook_exists: record.webhook_exists,
        webhook_healthy: record.webhook_healthy,
        translation_language_code: record.translation_language_code,
        translation_enabled: record.translation_enabled,
        translation_mesh_count: record.translation_mesh_count,
        single_route_count: record.single_route_count,
        last_synced_at: record.last_synced_at,
        last_error: record.last_error,
    }
}

fn admin_discord_role(record: tjarvis_db::DiscordRoleCacheRecord) -> tjarvis_ui::AdminDiscordRole {
    tjarvis_ui::AdminDiscordRole {
        role_id: record.role_id,
        name: record.name,
        position: record.position,
    }
}

fn admin_translation_route(
    record: tjarvis_db::TranslationRouteRecord,
) -> tjarvis_ui::AdminTranslationRoute {
    tjarvis_ui::AdminTranslationRoute {
        id: record.id.to_string(),
        source_channel_id: record.source_channel_id,
        target_channel_id: record.target_channel_id,
        source_language: record.source_language,
        target_language: record.target_language,
        enabled: record.enabled,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_webhook(record: tjarvis_db::WebhookRecord) -> tjarvis_ui::AdminWebhook {
    tjarvis_ui::AdminWebhook {
        id: record.id.to_string(),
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

async fn admin_translation_groups(
    pool: &PgPool,
    guild_id: &str,
) -> Result<Vec<tjarvis_ui::AdminTranslationGroup>> {
    let groups = tjarvis_db::list_translation_groups(pool, guild_id).await?;
    let mut rendered = Vec::with_capacity(groups.len());
    for group in groups {
        let channels = tjarvis_db::list_translation_group_channels(pool, group.id)
            .await?
            .into_iter()
            .map(|channel| tjarvis_ui::AdminTranslationGroupChannel {
                channel_id: channel.channel_id,
                language: channel.language,
            })
            .collect::<Vec<_>>();
        rendered.push(tjarvis_ui::AdminTranslationGroup {
            id: group.id.to_string(),
            name: group.name,
            enabled: group.enabled,
            channels,
            created_at: group.created_at,
            updated_at: group.updated_at,
        });
    }
    Ok(rendered)
}

fn admin_event_source(record: tjarvis_db::EventSourceRecord) -> tjarvis_ui::AdminEventSource {
    tjarvis_ui::AdminEventSource {
        id: record.id.to_string(),
        source_kind: record.source_kind,
        name: record.name,
        config: record.config,
        enabled: record.enabled,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_event_series(record: tjarvis_db::EventSeriesRecord) -> tjarvis_ui::AdminEventSeries {
    tjarvis_ui::AdminEventSeries {
        id: record.id.to_string(),
        guild_id: record.guild_id,
        channel_id: record.channel_id,
        name: record.name,
        cadence: record.cadence,
        timezone: record.timezone,
        send_weekday: record.send_weekday,
        send_time: record.send_time,
        start_date: record.start_date,
        end_date: record.end_date,
        enabled: record.enabled,
        content: record.content,
        reminder_offsets_minutes: record.reminder_offsets_minutes,
        materialized_until: record.materialized_until,
        job_id: record.job_id.map(|id| id.to_string()),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_event_summary(record: tjarvis_db::EventSummaryRecord) -> tjarvis_ui::AdminEventSummary {
    tjarvis_ui::AdminEventSummary {
        event_id: record.event_id.to_string(),
        instance_id: record.instance_id.to_string(),
        event_source_id: record.event_source_id.map(|id| id.to_string()),
        title: record.title,
        starts_at: record.starts_at,
        ends_at: record.ends_at,
        location: record.location,
        instance_status: record.instance_status,
    }
}

fn admin_scheduled_announcement(
    record: tjarvis_db::ScheduledAnnouncementRecord,
) -> tjarvis_ui::AdminScheduledAnnouncement {
    tjarvis_ui::AdminScheduledAnnouncement {
        id: record.id.to_string(),
        guild_id: record.guild_id,
        channel_id: record.channel_id,
        content: record.content,
        scheduled_for: record.scheduled_for,
        status: record.status,
        job_id: record.job_id.map(|id| id.to_string()),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_event_reminder(record: tjarvis_db::EventReminderRecord) -> tjarvis_ui::AdminEventReminder {
    tjarvis_ui::AdminEventReminder {
        id: record.id.to_string(),
        event_instance_id: record.event_instance_id.to_string(),
        event_id: record.event_id.to_string(),
        guild_id: record.guild_id,
        title: record.title,
        channel_id: record.channel_id,
        content: record.content,
        webhook_delivery_id: record.webhook_delivery_id.map(|id| id.to_string()),
        message_id: record.message_id,
        job_id: record.job_id.map(|id| id.to_string()),
        remind_at: record.remind_at,
        status: record.status,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_welcome_rule(record: tjarvis_db::WelcomeRuleRecord) -> tjarvis_ui::AdminOnboardingRule {
    tjarvis_ui::AdminOnboardingRule {
        id: record.id.to_string(),
        channel_id: record.channel_id,
        enabled: record.enabled,
        template: record.template,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_goodbye_rule(record: tjarvis_db::GoodbyeRuleRecord) -> tjarvis_ui::AdminOnboardingRule {
    tjarvis_ui::AdminOnboardingRule {
        id: record.id.to_string(),
        channel_id: record.channel_id,
        enabled: record.enabled,
        template: record.template,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_autorole_rule(record: tjarvis_db::AutoroleRuleRecord) -> tjarvis_ui::AdminAutoroleRule {
    tjarvis_ui::AdminAutoroleRule {
        id: record.id.to_string(),
        role_id: record.role_id,
        enabled: record.enabled,
        config: record.config,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_autorole_assignment(
    record: tjarvis_db::AutoroleAssignmentRecord,
) -> tjarvis_ui::AdminAutoroleAssignment {
    tjarvis_ui::AdminAutoroleAssignment {
        id: record.id.to_string(),
        autorole_rule_id: record.autorole_rule_id.map(|id| id.to_string()),
        user_id: record.user_id,
        role_id: record.role_id,
        status: record.status,
        dry_run: record.dry_run,
        job_id: record.job_id.map(|id| id.to_string()),
        error: record.error,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_role_panel(
    record: tjarvis_db::RolePanelRecord,
    option_count: usize,
) -> tjarvis_ui::AdminRolePanel {
    tjarvis_ui::AdminRolePanel {
        id: record.id.to_string(),
        channel_id: record.channel_id,
        message_id: record.message_id,
        title: record.title,
        enabled: record.enabled,
        option_count,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_reaction_role(record: tjarvis_db::ReactionRoleRecord) -> tjarvis_ui::AdminReactionRole {
    tjarvis_ui::AdminReactionRole {
        id: record.id.to_string(),
        channel_id: record.channel_id,
        message_id: record.message_id,
        role_id: record.role_id,
        emoji: record.emoji,
        enabled: record.enabled,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_reaction_role_assignment(
    record: tjarvis_db::ReactionRoleAssignmentRecord,
) -> tjarvis_ui::AdminReactionRoleAssignment {
    tjarvis_ui::AdminReactionRoleAssignment {
        id: record.id.to_string(),
        reaction_role_id: record.reaction_role_id.map(|id| id.to_string()),
        channel_id: record.channel_id,
        message_id: record.message_id,
        user_id: record.user_id,
        role_id: record.role_id,
        emoji: record.emoji,
        action: record.action,
        status: record.status,
        dry_run: record.dry_run,
        job_id: record.job_id.map(|id| id.to_string()),
        error: record.error,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn admin_channel_readiness(channel: &tjarvis_db::DiscordChannelCacheRecord) -> Readiness {
    if !channel.bot_can_view {
        return Readiness::Blocked;
    }
    if matches!(
        channel.kind.as_str(),
        "text" | "announcement" | "forum" | "media"
    ) {
        if !channel.bot_can_send_messages
            || !channel.bot_can_read_message_history
            || !channel.bot_can_manage_webhooks
        {
            return Readiness::Blocked;
        }
        if !channel.bot_can_add_reactions
            || !channel.bot_can_embed_links
            || !channel.bot_can_attach_files
            || !channel.bot_can_use_external_emojis
        {
            return Readiness::Warning;
        }
    }
    Readiness::Ok
}

fn admin_audit_event(record: tjarvis_db::AuditLogRecord) -> tjarvis_ui::AdminAuditEvent {
    tjarvis_ui::AdminAuditEvent {
        id: record.id,
        guild_id: record.guild_id,
        actor_user_id: record.actor_user_id,
        module_key: record.module_key,
        action: record.action,
        target_type: record.target_type,
        target_id: record.target_id,
        metadata: record.metadata,
        created_at: record.created_at,
    }
}

fn admin_backups(config: &AppConfig) -> Result<tjarvis_ui::AdminBackups> {
    let backups = list_backup_files(config)?;
    let latest = backups.first().map(|backup| tjarvis_ui::AdminBackupItem {
        filename: backup.filename.clone(),
        path: backup.path.clone(),
        size_bytes: backup.size_bytes,
        modified_at: backup.modified_at,
        age_seconds: backup.age_seconds,
        verification_status: backup.verification_status.clone(),
    });

    Ok(tjarvis_ui::AdminBackups {
        backup_dir: config.backup_dir.display().to_string(),
        retention_days: i64::from(config.backup_retention_days),
        latest,
        items: backups
            .into_iter()
            .map(|backup| tjarvis_ui::AdminBackupItem {
                filename: backup.filename,
                path: backup.path,
                size_bytes: backup.size_bytes,
                modified_at: backup.modified_at,
                age_seconds: backup.age_seconds,
                verification_status: backup.verification_status,
            })
            .collect(),
    })
}

fn render_admin_error(message: &str) -> String {
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"/><title>TJARVIS Admin</title></head><body style="margin:0;background:#020405;color:#edf7f8;font:14px system-ui;padding:24px"><h1>Admin unavailable</h1><p>{}</p></body></html>"#,
        html_escape(message)
    )
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "tjarvisd",
        started_at: state.started_at,
    })
}

async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    match tjarvis_db::check(&state.pool).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ReadyResponse {
                status: "ready",
                database_ready: true,
                error: None,
            }),
        ),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ReadyResponse {
                status: "blocked",
                database_ready: false,
                error: Some(error.to_string()),
            }),
        ),
    }
}

async fn status(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let database_ready = tjarvis_db::check(&state.pool).await.is_ok();

    Json(StatusResponse {
        instance_name: state.config.instance_name.clone(),
        environment: state.config.env.clone(),
        write_mode: state.config.write_mode.to_string(),
        bind_addr: state.config.bind_addr.to_string(),
        database_ready,
        discord_configured: tjarvis_discord::plan(&state.config).configured,
        discord_required_intents: tjarvis_discord::required_intent_names(
            &state.config.feature_gates,
        ),
    })
    .into_response()
}

async fn doctor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let report = match query.guild_id {
        Some(guild_id) => {
            tjarvis_doctor::run_for_guild(&state.config, &state.pool, &guild_id).await
        }
        None => tjarvis_doctor::run_initial(&state.config, &state.pool).await,
    };
    Json(report).into_response()
}

async fn logs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LogsQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild = query.guild_id.as_deref();
    let limit = query.limit.unwrap_or(50);
    let result = if query.summary {
        tjarvis_db::list_recent_audit_summary(&state.pool, guild, limit)
            .await
            .map(|logs| json!({ "logs": logs }))
    } else {
        tjarvis_db::list_recent_audit_log(&state.pool, guild, limit)
            .await
            .map(|logs| json!({ "logs": logs }))
    };
    match result {
        Ok(payload) => Json(payload).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn discord_guilds(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_discord_guilds_cache(&state.pool).await {
        Ok(mut guilds) => {
            if admin_rbac_mode_enabled(&state) {
                let Some(session) = read_admin_session(&state, &headers) else {
                    return StatusCode::UNAUTHORIZED.into_response();
                };
                guilds.retain(|guild| guild.guild_id == session.guild_id);
            }
            (StatusCode::OK, Json(json!({ "guilds": guilds }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn sync_discord_channels(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let session = read_admin_session(&state, &headers);
    let actor = session.as_ref().map(|s| s.user_id.as_str());
    match sync_discord_cache_for_guild(&state, &guild_id, actor).await {
        Ok(result) => (
            StatusCode::OK,
            Json(json!({
                "guild_id": guild_id,
                "channels": result.channels,
                "roles": result.roles,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn sync_discord_cache_for_guild(
    state: &AppState,
    guild_id: &str,
    actor_user_id: Option<&str>,
) -> Result<DiscordCacheSyncResult> {
    let client = tjarvis_discord::DiscordRestClient::from_config(&state.config)?;
    let guilds = client.guilds().await?;
    let guild_summary = guilds
        .iter()
        .find(|candidate| candidate.guild_id == guild_id)
        .cloned()
        .unwrap_or(tjarvis_discord::DiscordGuildSummary {
            guild_id: guild_id.to_owned(),
            name: None,
            icon_hash: None,
        });
    let channels = client.guild_channels(guild_id).await?;
    let roles = client.guild_roles(guild_id).await?;
    let channel_upserts = channels
        .iter()
        .map(discord_channel_cache_upsert)
        .collect::<Vec<_>>();
    let role_upserts = roles
        .iter()
        .map(discord_role_cache_upsert)
        .collect::<Vec<_>>();

    let channels = tjarvis_db::sync_discord_channels_cache(
        &state.pool,
        tjarvis_db::DiscordGuildCacheUpsert {
            guild_id: &guild_summary.guild_id,
            name: guild_summary.name.as_deref(),
            icon_hash: guild_summary.icon_hash.as_deref(),
        },
        &channel_upserts,
        actor_user_id,
    )
    .await?;
    let roles = tjarvis_db::sync_discord_roles_cache(
        &state.pool,
        tjarvis_db::DiscordGuildCacheUpsert {
            guild_id: &guild_summary.guild_id,
            name: guild_summary.name.as_deref(),
            icon_hash: guild_summary.icon_hash.as_deref(),
        },
        &role_upserts,
        actor_user_id,
    )
    .await?;

    Ok(DiscordCacheSyncResult { channels, roles })
}

async fn discord_channels(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_discord_channels_cache(&state.pool, &guild_id).await {
        Ok(channels) => (StatusCode::OK, Json(json!({ "channels": channels }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn discord_roles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_discord_roles_cache(&state.pool, &guild_id).await {
        Ok(roles) => (StatusCode::OK, Json(json!({ "roles": roles }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn discord_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((guild_id, channel_id)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_discord_channel_cache(&state.pool, &guild_id, &channel_id).await {
        Ok(Some(channel)) => (StatusCode::OK, Json(json!({ "channel": channel }))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Discord channel cache row not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn discord_channel_doctor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((guild_id, channel_id)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_discord_channel_cache(&state.pool, &guild_id, &channel_id).await {
        Ok(Some(channel)) => {
            let (status, fix) = discord_channel_readiness(&channel);
            (
                StatusCode::OK,
                Json(json!(DiscordChannelDoctorResponse {
                    channel,
                    status,
                    fix,
                })),
            )
                .into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Discord channel cache row not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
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

fn discord_channel_readiness(
    channel: &tjarvis_db::DiscordChannelCacheRecord,
) -> (&'static str, &'static str) {
    if !channel.bot_can_view {
        return (
            "blocked",
            "Grant View Channel to the TJARVIS role and sync channels again.",
        );
    }
    if matches!(
        channel.kind.as_str(),
        "text" | "announcement" | "forum" | "media"
    ) {
        if !channel.bot_can_send_messages {
            return ("blocked", "Grant Send Messages to the TJARVIS role.");
        }
        if !channel.bot_can_read_message_history {
            return ("blocked", "Grant Read Message History to the TJARVIS role.");
        }
        if !channel.bot_can_manage_webhooks {
            return ("blocked", "Grant Manage Webhooks to the TJARVIS role.");
        }
        if !channel.bot_can_add_reactions {
            return ("warning", "Grant Add Reactions for reaction sync.");
        }
        if !channel.bot_can_embed_links {
            return ("warning", "Grant Embed Links for richer translated output.");
        }
    }
    ("ok", "No fix needed.")
}

async fn backups(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match backup_list_response(&state.config) {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn request_backup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<BackupCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let job = tjarvis_db::NewJob {
        job_kind: "backup.create",
        payload: json!({
            "actor_user_id": request.actor_user_id,
            "backup_dir": state.config.backup_dir.display().to_string(),
            "retention_days": state.config.backup_retention_days,
        }),
        priority: 50,
        run_at: Utc::now(),
        max_attempts: 3,
    };

    match tjarvis_db::enqueue_job(&state.pool, job).await {
        Ok(job) => (StatusCode::ACCEPTED, Json(BackupCreateResponse { job })).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn verify_backup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<BackupVerifyRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let path = match resolve_backup_path(&state.config.backup_dir, &request.file) {
        Ok(path) => path,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let archive = path.clone();
    let verified = tokio::task::spawn_blocking(move || tjarvis_db::backups::verify(&archive))
        .await
        .context("backup verification task failed")
        .and_then(|result| result);
    match verified {
        Ok(()) => (
            StatusCode::OK,
            Json(BackupVerifyResponse {
                file: path.display().to_string(),
                verified: true,
                status: "verified".to_owned(),
            }),
        )
            .into_response(),
        Err(error) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(BackupVerifyResponse {
                file: path.display().to_string(),
                verified: false,
                status: error.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn webhooks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_webhooks(&state.pool, &guild_id).await {
        Ok(webhooks) => (StatusCode::OK, Json(json!({ "webhooks": webhooks }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn modules(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let guild_allowed = match tjarvis_db::guild_is_allowed(&state.pool, &guild_id).await {
        Ok(allowed) => allowed,
        Err(error) => return automation_error_response(error),
    };
    let persisted = match tjarvis_db::list_modules(&state.pool, &guild_id).await {
        Ok(records) => records,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "error": error.to_string(),
                })),
            )
                .into_response();
        }
    };

    let items = MODULE_CATALOG
        .iter()
        .map(|(module_key, display_name, phase, implemented)| {
            let record = persisted
                .iter()
                .find(|record| record.module_key == *module_key);
            ModuleCatalogItem {
                module_key,
                display_name,
                phase,
                enabled: guild_allowed && record.is_none_or(|record| record.enabled),
                implemented: *implemented,
                readiness: if *implemented {
                    Readiness::Ok
                } else {
                    Readiness::Warning
                },
                last_error: record.and_then(|record| record.last_error.clone()),
            }
        })
        .collect::<Vec<_>>();

    (StatusCode::OK, Json(json!({ "modules": items }))).into_response()
}

async fn enable_module(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(module): Path<String>,
    Json(request): Json<ModuleToggleRequest>,
) -> impl IntoResponse {
    set_module(state, headers, module, request, true).await
}

async fn disable_module(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(module): Path<String>,
    Json(request): Json<ModuleToggleRequest>,
) -> impl IntoResponse {
    set_module(state, headers, module, request, false).await
}

async fn set_module(
    state: AppState,
    headers: HeaderMap,
    module: String,
    request: ModuleToggleRequest,
    enabled: bool,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if !MODULE_CATALOG
        .iter()
        .any(|(module_key, _, _, _)| *module_key == module)
    {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "unknown module" })),
        )
            .into_response();
    }

    match tjarvis_db::set_module_enabled(
        &state.pool,
        &request.guild_id,
        &module,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(record) => (
            StatusCode::OK,
            Json(json!(ModuleToggleResponse {
                guild_id: record.guild_id,
                module_key: record.module_key,
                enabled: record.enabled,
                write_mode: record.write_mode,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<WebhookTestRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let payload = tjarvis_webhooks::WebhookPayload::dry_run_test(request.content);
    let broad_ping_detected = payload.contains_broad_ping();
    let metadata = json!({
        "payload": payload,
        "actor_user_id": request.actor_user_id.as_deref(),
        "note": "test mode only; no Discord webhook request was sent"
    });

    match tjarvis_db::record_webhook_delivery(
        &state.pool,
        &request.guild_id,
        &request.channel_id,
        tjarvis_webhooks::MODULE_KEY,
        true,
        "dry_run",
        metadata,
    )
    .await
    {
        Ok(delivery_id) => (
            StatusCode::OK,
            Json(json!(WebhookTestResponse {
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                status: "dry_run".to_owned(),
                broad_ping_detected,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<WebhookCreateRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if let Err(error) = tjarvis_webhooks::validate_name(&request.name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    let avatar_url = match optional_http_url(request.avatar_url.as_deref()) {
        Ok(avatar_url) => avatar_url,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let blockers =
        match webhook_blockers(&state, &request.guild_id, &request.channel_id, true).await {
            Ok(blockers) => blockers,
            Err(error) => return automation_error_response(error),
        };
    if !blockers.is_empty() {
        return create_webhook_record(
            &state,
            &request,
            avatar_url.as_deref(),
            WebhookProvision::DryRun(blockers),
        )
        .await;
    }

    let client = match live_webhook_client(&state) {
        Ok(client) => client,
        Err(error) => {
            return (
                StatusCode::PRECONDITION_FAILED,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let cipher = match webhook_token_cipher(&state) {
        Ok(cipher) => cipher,
        Err(error) => {
            return (
                StatusCode::PRECONDITION_FAILED,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match client
        .create_webhook(&request.channel_id, request.name.trim())
        .await
    {
        Ok(created) => {
            let token = secrecy::SecretString::from(created.token);
            let sealed_token = match cipher.seal(&token) {
                Ok(sealed_token) => sealed_token,
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            };
            create_webhook_record(
                &state,
                &request,
                avatar_url.as_deref(),
                WebhookProvision::Active {
                    discord_id: &created.id,
                    sealed_token: &sealed_token,
                },
            )
            .await
        }
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<WebhookPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let existing = match tjarvis_db::get_webhook_private(&state.pool, id).await {
        Ok(Some(webhook)) => webhook,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "webhook not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let name = match request.name.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => {
            if let Err(error) = tjarvis_webhooks::validate_name(name) {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
            name.to_owned()
        }
        Some(_) => existing.name.clone(),
        None => existing.name.clone(),
    };
    let avatar_url = if request.clear_avatar_url.unwrap_or(false) {
        None
    } else if request.avatar_url.is_some() {
        match optional_http_url(request.avatar_url.as_deref()) {
            Ok(avatar_url) => avatar_url,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        }
    } else {
        existing.avatar_url.clone()
    };
    let status = match optional_webhook_status(request.status.as_deref()) {
        Ok(Some(status)) => status,
        Ok(None) => existing.status.clone(),
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if status == "active"
        && (existing.discord_webhook_id.is_none() || existing.token_ciphertext.is_none())
    {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "only a webhook with stored Discord material can be reactivated" })),
        )
            .into_response();
    }

    match tjarvis_db::update_webhook_identity(
        &state.pool,
        id,
        &name,
        avatar_url.as_deref(),
        &status,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(webhook)) => (
            StatusCode::OK,
            Json(json!(WebhookPatchResponse {
                status: webhook.status.clone(),
                webhook,
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "webhook not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let existing = match tjarvis_db::get_webhook_private(&state.pool, id).await {
        Ok(Some(webhook)) => webhook,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "webhook not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match tjarvis_db::update_webhook_identity(
        &state.pool,
        id,
        &existing.name,
        existing.avatar_url.as_deref(),
        "disabled",
        actor.as_deref(),
    )
    .await
    {
        Ok(Some(webhook)) => (
            StatusCode::OK,
            Json(json!(WebhookPatchResponse {
                status: webhook.status.clone(),
                webhook,
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "webhook not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn check_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    // Existing CLI clients post no body. A present mode must be a boolean.
    #[derive(Deserialize)]
    struct Options {
        #[serde(default)]
        dry_run: bool,
    }
    let state = if body.is_empty() {
        state
    } else {
        match serde_json::from_slice::<Options>(&body) {
            Ok(options) => state.restrict_writes(options.dry_run),
            Err(_) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({"error":"Invalid check options"})),
                )
                    .into_response()
            }
        }
    };

    let webhook = match tjarvis_db::get_webhook_private(&state.pool, id).await {
        Ok(Some(webhook)) => webhook,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "webhook not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    if webhook.status == "disabled" {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "posting identity is disabled" })),
        )
            .into_response();
    }

    let blockers =
        match webhook_blockers(&state, &webhook.guild_id, &webhook.channel_id, false).await {
            Ok(blockers) => blockers,
            Err(error) => return automation_error_response(error),
        };
    if !blockers.is_empty() {
        let _ = tjarvis_db::record_webhook_health_check(
            &state.pool,
            webhook.id,
            "dry_run",
            None,
            Some("live webhook check skipped by write gates"),
        )
        .await;
        return (
            StatusCode::OK,
            Json(json!(WebhookCheckResponse {
                webhook_id: webhook.id.to_string(),
                dry_run: true,
                status: "dry_run".to_owned(),
                latency_ms: None,
                blockers,
            })),
        )
            .into_response();
    }

    let (discord_webhook_id, webhook_token) = match webhook_secret_material(&state, &webhook) {
        Ok(material) => material,
        Err(error) => {
            let _ = tjarvis_db::record_webhook_health_check(
                &state.pool,
                webhook.id,
                "blocked",
                None,
                Some(&error.to_string()),
            )
            .await;
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let client = match live_webhook_client(&state) {
        Ok(client) => client,
        Err(error) => {
            return (
                StatusCode::PRECONDITION_FAILED,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match client
        .check_webhook(&discord_webhook_id, &webhook_token)
        .await
    {
        Ok(result) => {
            let _ = tjarvis_db::record_webhook_health_check(
                &state.pool,
                webhook.id,
                "active",
                Some(result.latency_ms),
                None,
            )
            .await;
            (
                StatusCode::OK,
                Json(json!(WebhookCheckResponse {
                    webhook_id: webhook.id.to_string(),
                    dry_run: false,
                    status: "active".to_owned(),
                    latency_ms: Some(result.latency_ms),
                    blockers: Vec::new(),
                })),
            )
                .into_response()
        }
        Err(error) => {
            let _ = tjarvis_db::record_webhook_health_check(
                &state.pool,
                webhook.id,
                "failed",
                None,
                Some(&error.to_string()),
            )
            .await;
            (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response()
        }
    }
}

async fn send_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<WebhookSendRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if let Err(error) = tjarvis_webhooks::validate_content(&request.content) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    let webhook = match tjarvis_db::get_webhook_private(&state.pool, id).await {
        Ok(Some(webhook)) => webhook,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "webhook not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let alias = request
        .alias
        .as_deref()
        .map(str::trim)
        .filter(|alias| !alias.is_empty())
        .or(Some(webhook.name.as_str()));
    let override_avatar_url = match optional_http_url(request.avatar_url.as_deref()) {
        Ok(avatar_url) => avatar_url,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let avatar_url = override_avatar_url
        .as_deref()
        .or(webhook.avatar_url.as_deref());

    let dry_payload = tjarvis_webhooks::WebhookPayload::dry_run_test(&request.content)
        .with_identity(alias, avatar_url);
    let broad_ping_detected = dry_payload.contains_broad_ping();
    if webhook.status == "disabled" {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "posting identity is disabled" })),
        )
            .into_response();
    }

    let mut blockers =
        match webhook_blockers(&state, &webhook.guild_id, &webhook.channel_id, false).await {
            Ok(blockers) => blockers,
            Err(error) => return automation_error_response(error),
        };
    if webhook.status != "active" {
        blockers.push(format!("posting identity status is {}", webhook.status));
    }
    if !blockers.is_empty() {
        return record_webhook_send(
            &state,
            &webhook,
            &request,
            WebhookSendRecord {
                dry_run: true,
                status: "dry_run",
                discord_message_id: None,
                request_metadata: json!({ "payload": dry_payload, "blockers": blockers }),
                response_metadata: json!({}),
                error: None,
                blockers,
                broad_ping_detected,
            },
        )
        .await;
    }

    let live_payload = match tjarvis_webhooks::WebhookPayload::live_message(&request.content)
        .map(|payload| payload.with_identity(alias, avatar_url))
    {
        Ok(payload) => payload,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let (discord_webhook_id, webhook_token) = match webhook_secret_material(&state, &webhook) {
        Ok(material) => material,
        Err(error) => {
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let client = match live_webhook_client(&state) {
        Ok(client) => client,
        Err(error) => {
            return (
                StatusCode::PRECONDITION_FAILED,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match client
        .send_webhook(&discord_webhook_id, &webhook_token, &live_payload)
        .await
    {
        Ok(message) => {
            let message_id = Some(message.message_id);
            let response_metadata = json!({ "discord_message_id": message_id.as_deref() });
            record_webhook_send(
                &state,
                &webhook,
                &request,
                WebhookSendRecord {
                    dry_run: false,
                    status: "sent",
                    discord_message_id: message_id.as_deref(),
                    request_metadata: json!({ "payload": live_payload }),
                    response_metadata,
                    error: None,
                    blockers: Vec::new(),
                    broad_ping_detected,
                },
            )
            .await
        }
        Err(error) => {
            let error_string = error.to_string();
            record_webhook_send(
                &state,
                &webhook,
                &request,
                WebhookSendRecord {
                    dry_run: false,
                    status: "failed",
                    discord_message_id: None,
                    request_metadata: json!({ "payload": live_payload }),
                    response_metadata: json!({}),
                    error: Some(error_string.as_str()),
                    blockers: Vec::new(),
                    broad_ping_detected,
                },
            )
            .await
        }
    }
}

async fn webhook_deliveries(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<WebhookDeliveryQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_module_webhook_deliveries(
        &state.pool,
        query.guild_id.as_deref(),
        query.module_key.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(deliveries) => {
            (StatusCode::OK, Json(json!({ "deliveries": deliveries }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn webhook_delivery(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_webhook_delivery(&state.pool, id).await {
        Ok(Some(delivery)) => {
            (StatusCode::OK, Json(json!({ "delivery": delivery }))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "webhook delivery not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn translation_deliveries(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TranslationDeliveryQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_translation_deliveries(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(deliveries) => {
            (StatusCode::OK, Json(json!({ "deliveries": deliveries }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn enqueue_translation_delivery(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TranslationDeliveryEnqueueRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::enqueue_translation_delivery_job(
        &state.pool,
        id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(result)) => (
            StatusCode::ACCEPTED,
            Json(json!(TranslationDeliveryEnqueueResponse {
                translation_delivery: result.translation_delivery,
                webhook_delivery: result.webhook_delivery,
                job: result.job,
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "translation delivery not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn message_links(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<MessageLinkQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_message_links(
        &state.pool,
        query.guild_id.as_deref(),
        query.original_message_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(links) => (StatusCode::OK, Json(json!({ "links": links }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn translation_reaction_mirrors(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TranslationReactionMirrorQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_translation_reaction_mirrors(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(mirrors) => (StatusCode::OK, Json(json!({ "mirrors": mirrors }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn enqueue_webhook_delivery(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<WebhookDeliveryEnqueueRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let job = match tjarvis_db::enqueue_webhook_delivery_job(
        &state.pool,
        id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(job)) => job,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "webhook delivery not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match tjarvis_db::get_webhook_delivery(&state.pool, id).await {
        Ok(Some(delivery)) => (
            StatusCode::ACCEPTED,
            Json(json!(WebhookDeliveryEnqueueResponse { delivery, job })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::ACCEPTED,
            Json(json!({ "job": job, "warning": "delivery disappeared after enqueue" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::ACCEPTED,
            Json(json!({ "job": job, "warning": error.to_string() })),
        )
            .into_response(),
    }
}

async fn scheduled_announcements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ScheduledAnnouncementQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_scheduled_announcements(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(announcements) => (
            StatusCode::OK,
            Json(json!({ "announcements": announcements })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn scheduled_announcement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_scheduled_announcement(&state.pool, id).await {
        Ok(Some(announcement)) => (
            StatusCode::OK,
            Json(json!({ "announcement": announcement })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "scheduled announcement not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_scheduled_announcement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ScheduledAnnouncementCreateRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if request.guild_id.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "guild_id cannot be empty" })),
        )
            .into_response();
    }
    if request.channel_id.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "channel_id cannot be empty" })),
        )
            .into_response();
    }
    if let Err(error) = validate_scheduled_announcement_content(&request.content) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let channel = match ensure_automation_channel_ready(
        &state,
        request.guild_id.trim(),
        request.channel_id.trim(),
        tjarvis_events::MODULE_KEY,
        "TJARVIS Events",
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(channel) => channel,
        Err(error) => return automation_error_response(error),
    };

    match tjarvis_db::create_scheduled_announcement(
        &state.pool,
        tjarvis_db::NewScheduledAnnouncement {
            guild_id: request.guild_id.trim(),
            channel_id: request.channel_id.trim(),
            content: request.content,
            scheduled_for: request.scheduled_for,
            dry_run: !channel.live_allowed,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((announcement, job)) => (
            StatusCode::CREATED,
            Json(json!(ScheduledAnnouncementCreateResponse {
                announcement,
                job,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

fn validate_scheduled_announcement_content(content: &serde_json::Value) -> Result<()> {
    if let Some(webhook_id) = content
        .get("webhook_id")
        .and_then(serde_json::Value::as_str)
    {
        webhook_id
            .parse::<Uuid>()
            .context("webhook_id must be a UUID")?;
    }

    if let Some(payload) = content.get("payload") {
        let payload = serde_json::from_value::<tjarvis_webhooks::WebhookPayload>(payload.clone())
            .context("scheduled announcement payload is not a valid webhook payload")?;
        tjarvis_webhooks::validate_content(&payload.content)?;
        return Ok(());
    }

    let message = content
        .get("content")
        .and_then(serde_json::Value::as_str)
        .or_else(|| content.as_str())
        .context("scheduled announcement content requires content string or payload object")?;
    tjarvis_webhooks::validate_content(message)
}

fn validate_event_reminder_content(content: &serde_json::Value) -> Result<()> {
    validate_scheduled_announcement_content(content).context("event reminder content is invalid")
}

async fn event_series(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<EventSeriesQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_event_series(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(series) => (StatusCode::OK, Json(json!({ "series": series }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_event_series(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<EventSeriesCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let guild_id = request.guild_id.trim();
    let channel_id = request.channel_id.trim();
    let name = request.name.trim();
    let cadence = request.cadence.trim().to_ascii_lowercase();
    let timezone = request.timezone.trim();
    let send_time = request.send_time.trim();
    if guild_id.is_empty() || channel_id.is_empty() || name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "guild_id, channel_id, and name are required" })),
        )
            .into_response();
    }
    if !matches!(
        cadence.as_str(),
        "daily" | "weekly" | "biweekly" | "triweekly"
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "cadence must be daily, weekly, biweekly, or triweekly" })),
        )
            .into_response();
    }
    if !(1..=7).contains(&request.send_weekday) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "send_weekday must be 1-7, Monday-Sunday" })),
        )
            .into_response();
    }
    if timezone.parse::<Tz>().is_err() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "timezone must be a valid IANA timezone, for example Europe/London" })),
        )
            .into_response();
    }
    if NaiveTime::parse_from_str(send_time, "%H:%M").is_err() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "send_time must use HH:MM, for example 00:00" })),
        )
            .into_response();
    }
    if request
        .end_date
        .map(|end_date| end_date < request.start_date)
        .unwrap_or(false)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "end_date cannot be before start_date" })),
        )
            .into_response();
    }
    if let Err(error) = validate_scheduled_announcement_content(&request.content) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let reminders = match normalize_event_series_reminders(request.reminder_offsets_minutes) {
        Ok(reminders) => reminders,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if let Err(error) = ensure_automation_channel_ready(
        &state,
        guild_id,
        channel_id,
        tjarvis_events::MODULE_KEY,
        "TJARVIS Events",
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return automation_error_response(error);
    }

    match tjarvis_db::create_event_series(
        &state.pool,
        tjarvis_db::NewEventSeries {
            guild_id,
            channel_id,
            name,
            cadence: &cadence,
            timezone,
            send_weekday: request.send_weekday,
            send_time,
            start_date: request.start_date,
            end_date: request.end_date,
            content: request.content,
            reminder_offsets_minutes: reminders,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((series, job)) => (
            StatusCode::CREATED,
            Json(json!(EventSeriesCreateResponse { series, job })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_event_series(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventSeriesPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::set_event_series_enabled(
        &state.pool,
        id,
        request.enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some((series, job))) => (
            StatusCode::OK,
            Json(json!(EventSeriesPatchResponse { series, job })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "event series not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

fn normalize_event_series_reminders(reminders: Option<Vec<i32>>) -> Result<Vec<i32>> {
    let mut reminders = reminders.unwrap_or_default();
    for offset in &reminders {
        if !(1..=43_200).contains(offset) {
            anyhow::bail!("reminder offsets must be between 1 minute and 30 days");
        }
    }
    reminders.sort_unstable();
    reminders.dedup();
    Ok(reminders)
}

async fn event_reminders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<EventReminderQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_event_reminders(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(reminders) => (StatusCode::OK, Json(json!({ "reminders": reminders }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn event_reminder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_event_reminder(&state.pool, id).await {
        Ok(Some(reminder)) => {
            (StatusCode::OK, Json(json!({ "reminder": reminder }))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "event reminder not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_event_reminder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventReminderCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let EventReminderCreateRequest {
        dry_run,
        channel_id,
        remind_at,
        alias,
        avatar_url,
        content,
        actor_user_id,
    } = request;

    let state = state.restrict_writes(dry_run);
    let channel_id = channel_id.trim().to_owned();
    if channel_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "channel_id cannot be empty" })),
        )
            .into_response();
    }

    let event = match tjarvis_db::get_event_summary(&state.pool, id).await {
        Ok(Some(event)) => event,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "event not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let content = match content {
        Some(content) => {
            if let Err(error) = validate_event_reminder_content(&content) {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
            content
        }
        None => {
            let preview =
                tjarvis_events::announcement_preview(&event_summary_to_normalized(&event));
            let payload = tjarvis_webhooks::WebhookPayload::dry_run_test(format!(
                "Reminder\n{}",
                preview.content
            ))
            .with_identity(alias, avatar_url);
            json!({ "payload": payload })
        }
    };
    let channel = match ensure_automation_channel_ready(
        &state,
        &event.guild_id,
        &channel_id,
        tjarvis_events::MODULE_KEY,
        "TJARVIS Events",
        actor_user_id.as_deref(),
    )
    .await
    {
        Ok(channel) => channel,
        Err(error) => return automation_error_response(error),
    };

    match tjarvis_db::create_event_reminder(
        &state.pool,
        tjarvis_db::NewEventReminder {
            event_instance_id: event.instance_id,
            guild_id: &event.guild_id,
            channel_id: &channel_id,
            content,
            remind_at,
            dry_run: !channel.live_allowed,
            actor_user_id: actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((reminder, job)) => (
            StatusCode::CREATED,
            Json(json!(EventReminderCreateResponse { reminder, job })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn event_sources(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_event_sources(&state.pool, &guild_id).await {
        Ok(sources) => (StatusCode::OK, Json(json!({ "sources": sources }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_event_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<EventSourceCreateRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let kind = match tjarvis_events::EventSourceKind::parse(&request.source_kind) {
        Ok(kind) => kind,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if request.name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "event source name cannot be empty" })),
        )
            .into_response();
    }
    let config = request.config.unwrap_or_else(|| json!({}));
    if let Some(channel_id) = config
        .get("announcement_channel_id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|channel_id| !channel_id.is_empty())
    {
        if let Err(error) = ensure_automation_channel_ready(
            &state,
            request.guild_id.trim(),
            channel_id,
            tjarvis_events::MODULE_KEY,
            "TJARVIS Events",
            request.actor_user_id.as_deref(),
        )
        .await
        {
            return automation_error_response(error);
        }
    }

    match tjarvis_db::create_event_source(
        &state.pool,
        request.guild_id.trim(),
        kind.as_str(),
        request.name.trim(),
        config,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(source) => (StatusCode::CREATED, Json(json!(source))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_event_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventSourcePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_event_source_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(source)) => (StatusCode::OK, Json(json!(source))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "event source not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_event_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::delete_event_source(&state.pool, id, actor.as_deref()).await {
        Ok(Some(source)) => (StatusCode::OK, Json(json!(source))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "event source not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn preview_event_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventFeedPayloadRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let source = match tjarvis_db::get_event_source(&state.pool, id).await {
        Ok(Some(source)) => source,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "event source not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let kind = match tjarvis_events::EventSourceKind::parse(&source.source_kind) {
        Ok(kind) => kind,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    match tjarvis_events::parse_events(kind, &request.payload) {
        Ok(events) => {
            let previews = events
                .iter()
                .map(tjarvis_events::announcement_preview)
                .collect::<Vec<_>>();
            (
                StatusCode::OK,
                Json(json!(EventFeedPreviewResponse {
                    source_id: source.id.to_string(),
                    count: events.len(),
                    events,
                    previews,
                })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn ingest_event_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventFeedPayloadRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let source = match tjarvis_db::get_event_source(&state.pool, id).await {
        Ok(Some(source)) => source,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "event source not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if !source.enabled {
        return (
            StatusCode::CONFLICT,
            Json(json!({"error": "Enable the event source before importing events"})),
        )
            .into_response();
    }
    let kind = match tjarvis_events::EventSourceKind::parse(&source.source_kind) {
        Ok(kind) => kind,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let events = match tjarvis_events::parse_events(kind, &request.payload) {
        Ok(events) => events,
        Err(error) => {
            let _ = tjarvis_db::record_event_source_run(
                &state.pool,
                source.id,
                "failed",
                Some(&error.to_string()),
            )
            .await;
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let drafts = events.into_iter().map(event_draft).collect::<Vec<_>>();

    match tjarvis_db::insert_events_from_source(
        &state.pool,
        &source,
        &drafts,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok((run_id, records)) => (
            StatusCode::OK,
            Json(json!(EventFeedIngestResponse {
                source_id: source.id.to_string(),
                run_id: run_id.to_string(),
                count: records.len(),
                events: records,
            })),
        )
            .into_response(),
        Err(error) => {
            let _ = tjarvis_db::record_event_source_run(
                &state.pool,
                source.id,
                "failed",
                Some(&error.to_string()),
            )
            .await;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response()
        }
    }
}

async fn enqueue_event_source_ingest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventSourceIngestJobRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::enqueue_event_source_ingest_job(
        &state.pool,
        id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(job)) => (
            StatusCode::ACCEPTED,
            Json(json!(EventSourceIngestJobResponse { job })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "event source not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn events(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_event_summaries(&state.pool, &guild_id).await {
        Ok(events) => (StatusCode::OK, Json(json!({ "events": events }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn announce_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EventAnnounceRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let event = match tjarvis_db::get_event_summary(&state.pool, id).await {
        Ok(Some(event)) => event,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "event not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let preview = tjarvis_events::announcement_preview(&event_summary_to_normalized(&event));
    let payload = tjarvis_webhooks::WebhookPayload::dry_run_test(preview.content.clone())
        .with_identity(request.alias.clone(), request.avatar_url.clone());
    let channel_ready = match ensure_automation_channel_ready(
        &state,
        &event.guild_id,
        request.channel_id.trim(),
        tjarvis_events::MODULE_KEY,
        "TJARVIS Events",
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(channel_ready) => channel_ready,
        Err(error) => return automation_error_response(error),
    };
    let webhook_id = channel_ready.webhook_id;
    let dry_run = event_announcement_dry_run(channel_ready.live_allowed, webhook_id);
    let idempotency_key = format!(
        "event-announcement:{}:{}:{}",
        event.instance_id,
        request.channel_id.trim(),
        Utc::now().timestamp_millis()
    );
    let delivery_metadata = json!({
        "actor_user_id": request.actor_user_id.as_deref(),
        "event_id": event.event_id,
        "instance_id": event.instance_id,
        "payload": payload,
        "preview": preview.clone(),
        "event_announcement": {
            "channel_id": &request.channel_id,
            "resolved_webhook_id": webhook_id,
            "live_allowed": channel_ready.live_allowed,
            "guild_requested_write_mode": channel_ready.requested_write_mode,
        },
        "note": if dry_run {
            "event announcement queued as test mode"
        } else {
            "event announcement queued for live webhook delivery"
        }
    });

    let (event_post_id, delivery_id, job) = match tjarvis_db::queue_event_announcement(
        &state.pool,
        event.instance_id,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id,
            guild_id: &event.guild_id,
            channel_id: request.channel_id.trim(),
            module_key: tjarvis_events::MODULE_KEY,
            idempotency_key: Some(&idempotency_key),
            status: "queued",
            dry_run,
            discord_message_id: None,
            request_metadata: delivery_metadata,
            response_metadata: serde_json::Value::Object(Default::default()),
            error: None,
        },
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(receipt) => receipt,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(EventAnnounceResponse {
            event_id: event.event_id.to_string(),
            event_post_id: event_post_id.to_string(),
            delivery_id: delivery_id.to_string(),
            dry_run,
            preview,
            job_id: job.id.to_string(),
        })),
    )
        .into_response()
}

async fn automod_rules(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_automod_rules(&state.pool, &guild_id).await {
        Ok(rules) => (StatusCode::OK, Json(json!({ "rules": rules }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_automod_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AutomodRuleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if request.name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "automod rule name cannot be empty" })),
        )
            .into_response();
    }

    let rule_kind = match tjarvis_automod::RuleKind::parse(&request.rule_kind) {
        Ok(rule_kind) => rule_kind,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let mode = match request.mode.as_deref() {
        Some(mode) => match tjarvis_automod::RuleMode::parse(mode) {
            Ok(mode) => mode,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        },
        None => tjarvis_automod::RuleMode::Shadow,
    };
    let config = request.config.unwrap_or_else(|| json!({}));
    if let Err(error) = tjarvis_automod::RuleConfig::from_json(config.clone()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_automod_rule(
        &state.pool,
        &request.guild_id,
        request.name.trim(),
        rule_kind.as_str(),
        mode.as_str(),
        config,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(rule) => (StatusCode::CREATED, Json(json!(rule))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_automod_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AutomodRulePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_automod_rule_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(rule)) => (StatusCode::OK, Json(json!(rule))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "automod rule not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_automod_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::delete_automod_rule(&state.pool, id, actor.as_deref()).await {
        Ok(Some(rule)) => (StatusCode::OK, Json(json!(rule))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "automod rule not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_automod(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AutomodTestRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let rules = match tjarvis_db::list_automod_rules(&state.pool, &request.guild_id).await {
        Ok(rules) => rules,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let message = tjarvis_automod::MessageContext {
        guild_id: request.guild_id.clone(),
        channel_id: request.channel_id.clone(),
        user_id: request.user_id.clone(),
        message_id: request.message_id.clone().unwrap_or_else(|| {
            format!(
                "test_mode-automod-{}",
                chrono::Utc::now().timestamp_millis()
            )
        }),
        content: request.content.clone(),
    };

    let mut matches = Vec::new();
    for rule in rules {
        let automod_rule = match automod_rule_from_record(&rule) {
            Ok(rule) => rule,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let plan = match tjarvis_automod::evaluate_rule(&automod_rule, &message) {
            Ok(Some(plan)) => plan,
            Ok(None) => continue,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };

        let status = if plan.dry_run { "planned" } else { "blocked" };
        let result = json!({
            "reason": plan.reason.as_str(),
            "score": plan.score,
            "metadata": plan.action_metadata.clone(),
            "actor_user_id": request.actor_user_id.as_deref(),
            "note": if plan.dry_run {
                "shadow-mode test mode only; no Discord action was sent"
            } else {
                "API simulator remains test mode; live automod actions execute from Discord Gateway events"
            }
        });
        let (detection, action) = match tjarvis_db::record_automod_detection_with_action(
            &state.pool,
            tjarvis_db::AutomodDetectionDraft {
                rule_id: Some(rule.id),
                guild_id: &request.guild_id,
                channel_id: &request.channel_id,
                user_id: &request.user_id,
                message_id: &message.message_id,
                detection: plan.detection.clone(),
                action_kind: &plan.action_kind,
                status,
                dry_run: true,
                result,
            },
        )
        .await
        {
            Ok(records) => records,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        matches.push(AutomodTestMatch {
            rule_id: rule.id.to_string(),
            detection_id: detection.id.to_string(),
            action_id: action.id.to_string(),
            plan,
        });
    }

    (
        StatusCode::OK,
        Json(json!(AutomodTestResponse {
            dry_run: true,
            matches,
        })),
    )
        .into_response()
}

async fn moderation_cases(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_moderation_cases(&state.pool, &guild_id).await {
        Ok(cases) => (StatusCode::OK, Json(json!({ "cases": cases }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_moderation_case(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ModerationCaseCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let case_kind = match tjarvis_moderation::normalize_case_kind(&request.case_kind) {
        Ok(case_kind) => case_kind,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if request.target_user_id.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "target_user_id cannot be empty" })),
        )
            .into_response();
    }

    match tjarvis_db::create_moderation_case(
        &state.pool,
        &request.guild_id,
        request.target_user_id.trim(),
        request.moderator_user_id.as_deref(),
        &case_kind,
        request.reason.as_deref(),
        request.metadata.unwrap_or_else(|| json!({})),
    )
    .await
    {
        Ok(case) => (StatusCode::CREATED, Json(json!(case))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn moderation_case(State(state): State<AppState>, Path(id): Path<i64>) -> impl IntoResponse {
    let case = match tjarvis_db::get_moderation_case(&state.pool, id).await {
        Ok(Some(case)) => case,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "moderation case not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let notes = match tjarvis_db::list_moderation_case_notes(&state.pool, id).await {
        Ok(notes) => notes,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(ModerationCaseView { case, notes })),
    )
        .into_response()
}

async fn add_moderation_case_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(request): Json<ModerationCaseNoteRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if request.note.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "note cannot be empty" })),
        )
            .into_response();
    }

    match tjarvis_db::add_moderation_case_note(
        &state.pool,
        id,
        request.author_user_id.as_deref(),
        request.note.trim(),
    )
    .await
    {
        Ok(note) => (StatusCode::CREATED, Json(json!(note))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn record_moderation_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(request): Json<ModerationActionRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let case = match tjarvis_db::get_moderation_case(&state.pool, id).await {
        Ok(Some(case)) => case,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "moderation case not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let action_kind = match tjarvis_moderation::ActionKind::parse(&request.action_kind) {
        Ok(action_kind) => action_kind,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    // Apply the gates at receipt creation as well as execution. A request
    // made in Test mode must never turn live while waiting in the job queue.
    let dry_run = if request.dry_run.unwrap_or(true) {
        true
    } else {
        match module_can_write(&state, &case.guild_id, tjarvis_moderation::MODULE_KEY).await {
            Ok(allowed) => !allowed,
            Err(error) => return automation_error_response(error),
        }
    };
    let plan = tjarvis_moderation::plan_action(
        action_kind,
        request.reason.clone(),
        request.metadata.unwrap_or_else(|| json!({})),
        dry_run,
    );
    let action = match tjarvis_db::record_moderation_action(
        &state.pool,
        tjarvis_db::ModerationActionDraft {
            moderation_case_id: Some(case.id),
            guild_id: &case.guild_id,
            actor_user_id: request.actor_user_id.as_deref(),
            action_kind: plan.action_kind.as_str(),
            status: &plan.status,
            dry_run: plan.dry_run,
            result: plan.result.clone(),
        },
    )
    .await
    {
        Ok(action) => action,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(ModerationActionResponse {
            case_id: case.id,
            action,
            plan,
        })),
    )
        .into_response()
}

async fn welcome_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_welcome_rules(&state.pool, &guild_id).await {
        Ok(rules) => (StatusCode::OK, Json(json!({ "rules": rules }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_welcome_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<OnboardingRuleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let template = request.template.unwrap_or_else(|| json!({}));
    if let Err(error) = tjarvis_onboarding::OnboardingTemplate::from_json(
        template.clone(),
        tjarvis_onboarding::default_welcome_content(),
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if let Err(error) = ensure_automation_channel_ready(
        &state,
        request.guild_id.trim(),
        request.channel_id.trim(),
        tjarvis_onboarding::MODULE_KEY,
        "TJARVIS Arrivals",
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return automation_error_response(error);
    }

    match tjarvis_db::create_welcome_rule(
        &state.pool,
        request.guild_id.trim(),
        request.channel_id.trim(),
        template,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(rule) => (StatusCode::CREATED, Json(json!(rule))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_welcome_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<OnboardingRulePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let existing = match tjarvis_db::get_welcome_rule(&state.pool, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "welcome rule not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let channel_id = request
        .channel_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(&existing.channel_id)
        .to_owned();
    let template = request
        .template
        .clone()
        .unwrap_or_else(|| existing.template.clone());
    if let Err(error) = tjarvis_onboarding::OnboardingTemplate::from_json(
        template.clone(),
        tjarvis_onboarding::default_welcome_content(),
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if channel_id != existing.channel_id {
        if let Err(error) = ensure_automation_channel_ready(
            &state,
            &existing.guild_id,
            &channel_id,
            tjarvis_onboarding::MODULE_KEY,
            "TJARVIS Arrivals",
            request.actor_user_id.as_deref(),
        )
        .await
        {
            return automation_error_response(error);
        }
    };
    let enabled = request.enabled.unwrap_or(existing.enabled);

    match tjarvis_db::update_welcome_rule(
        &state.pool,
        id,
        &channel_id,
        template,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(rule)) => (StatusCode::OK, Json(json!(rule))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "welcome rule not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_welcome_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<OnboardingPreviewRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let rule = match tjarvis_db::get_welcome_rule(&state.pool, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "welcome rule not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    test_onboarding_rule(
        &state,
        id,
        &rule.guild_id,
        &rule.channel_id,
        &rule.template,
        tjarvis_onboarding::default_welcome_content(),
        request,
    )
    .await
}

async fn goodbye_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_goodbye_rules(&state.pool, &guild_id).await {
        Ok(rules) => (StatusCode::OK, Json(json!({ "rules": rules }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_goodbye_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<OnboardingRuleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let template = request.template.unwrap_or_else(|| json!({}));
    if let Err(error) = tjarvis_onboarding::OnboardingTemplate::from_json(
        template.clone(),
        tjarvis_onboarding::default_goodbye_content(),
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if let Err(error) = ensure_automation_channel_ready(
        &state,
        request.guild_id.trim(),
        request.channel_id.trim(),
        tjarvis_onboarding::MODULE_KEY,
        "TJARVIS Departures",
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return automation_error_response(error);
    }

    match tjarvis_db::create_goodbye_rule(
        &state.pool,
        request.guild_id.trim(),
        request.channel_id.trim(),
        template,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(rule) => (StatusCode::CREATED, Json(json!(rule))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_goodbye_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<OnboardingRulePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let existing = match tjarvis_db::get_goodbye_rule(&state.pool, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "goodbye rule not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let channel_id = request
        .channel_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(&existing.channel_id)
        .to_owned();
    let template = request
        .template
        .clone()
        .unwrap_or_else(|| existing.template.clone());
    if let Err(error) = tjarvis_onboarding::OnboardingTemplate::from_json(
        template.clone(),
        tjarvis_onboarding::default_goodbye_content(),
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if channel_id != existing.channel_id {
        if let Err(error) = ensure_automation_channel_ready(
            &state,
            &existing.guild_id,
            &channel_id,
            tjarvis_onboarding::MODULE_KEY,
            "TJARVIS Departures",
            request.actor_user_id.as_deref(),
        )
        .await
        {
            return automation_error_response(error);
        }
    };
    let enabled = request.enabled.unwrap_or(existing.enabled);

    match tjarvis_db::update_goodbye_rule(
        &state.pool,
        id,
        &channel_id,
        template,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(rule)) => (StatusCode::OK, Json(json!(rule))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "goodbye rule not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_goodbye_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<OnboardingPreviewRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let rule = match tjarvis_db::get_goodbye_rule(&state.pool, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "goodbye rule not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    test_onboarding_rule(
        &state,
        id,
        &rule.guild_id,
        &rule.channel_id,
        &rule.template,
        tjarvis_onboarding::default_goodbye_content(),
        request,
    )
    .await
}

async fn autorole_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_autorole_rules(&state.pool, &guild_id).await {
        Ok(rules) => (StatusCode::OK, Json(json!({ "rules": rules }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_autorole_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AutoroleRuleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let role_id = request.role_id.trim().to_owned();
    if let Err(error) = tjarvis_roles::validate_role_id(&role_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let config = request.config.unwrap_or_else(|| json!({}));
    if !config.is_object() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "autorole config must be a JSON object" })),
        )
            .into_response();
    }

    match tjarvis_db::create_autorole_rule(
        &state.pool,
        tjarvis_db::NewAutoroleRule {
            guild_id: request.guild_id.trim(),
            role_id: &role_id,
            config,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(rule) => (StatusCode::CREATED, Json(json!(rule))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_autorole_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AutoroleRulePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_autorole_rule_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(rule)) => (StatusCode::OK, Json(json!(rule))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "autorole rule not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_autorole_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<OnboardingPreviewRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let rule = match tjarvis_db::get_autorole_rule(&state.pool, id).await {
        Ok(Some(rule)) => rule,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "autorole rule not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match tjarvis_db::queue_autorole_assignment(
        &state.pool,
        tjarvis_db::NewAutoroleAssignment {
            autorole_rule_id: Some(rule.id),
            guild_id: &rule.guild_id,
            user_id: request.user_id.trim(),
            role_id: &rule.role_id,
            dry_run: true,
            request_metadata: json!({
                "event_kind": "manual_test",
                "rule_id": rule.id,
                "user_id": request.user_id.trim(),
                "username": request.username,
                "role_id": &rule.role_id,
                "note": "manual autorole test queued as test mode"
            }),
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((assignment, job)) => (
            StatusCode::CREATED,
            Json(json!(AutoroleAssignmentResponse { assignment, job })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn autorole_assignments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AutoroleAssignmentsQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_autorole_assignments(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(assignments) => {
            (StatusCode::OK, Json(json!({ "assignments": assignments }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn role_panels(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let panels = match tjarvis_db::list_role_panels(&state.pool, &guild_id).await {
        Ok(panels) => panels,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let mut views = Vec::with_capacity(panels.len());
    for panel in panels {
        let options = match tjarvis_db::list_role_panel_options(&state.pool, panel.id).await {
            Ok(options) => options,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        views.push(RolePanelView { panel, options });
    }

    (StatusCode::OK, Json(json!({ "panels": views }))).into_response()
}

async fn create_role_panel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RolePanelCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_roles::validate_title(&request.title) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_role_panel(
        &state.pool,
        &request.guild_id,
        request.channel_id.as_deref(),
        request.title.trim(),
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(panel) => (StatusCode::CREATED, Json(json!(panel))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_role_panel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<RolePanelPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let metadata_patch = request.title.is_some() || request.channel_id.is_some();
    if metadata_patch {
        let panel = match tjarvis_db::get_role_panel(&state.pool, id).await {
            Ok(Some(panel)) => panel,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "role panel not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let title = request
            .title
            .as_deref()
            .unwrap_or(panel.title.as_str())
            .trim()
            .to_owned();
        if let Err(error) = tjarvis_roles::validate_title(&title) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
        let channel_id = if request.channel_id.is_some() {
            request
                .channel_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        } else {
            panel.channel_id.as_deref()
        };
        let enabled = request.enabled.unwrap_or(panel.enabled);

        return match tjarvis_db::update_role_panel(
            &state.pool,
            id,
            channel_id,
            &title,
            enabled,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(Some(panel)) => (StatusCode::OK, Json(json!(panel))).into_response(),
            Ok(None) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "role panel not found" })),
            )
                .into_response(),
            Err(error) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response(),
        };
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_role_panel_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(panel)) => (StatusCode::OK, Json(json!(panel))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "role panel not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn add_role_panel_option(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<RolePanelOptionCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_roles::validate_role_id(&request.role_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if request.label.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "role panel option label cannot be empty" })),
        )
            .into_response();
    }

    match tjarvis_db::add_role_panel_option(
        &state.pool,
        id,
        &request.role_id,
        request.label.trim(),
        request.description.as_deref(),
        request.emoji.as_deref(),
    )
    .await
    {
        Ok(option) => (StatusCode::CREATED, Json(json!(option))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn publish_role_panel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<RolePanelPublishRequest>,
) -> impl IntoResponse {
    let state = state.restrict_writes(request.dry_run);
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let panel = match tjarvis_db::get_role_panel(&state.pool, id).await {
        Ok(Some(panel)) => panel,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "role panel not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let Some(channel_id) = panel
        .channel_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "role panel channel_id is required before publishing" })),
        )
            .into_response();
    };

    let option_records = match tjarvis_db::list_role_panel_options(&state.pool, id).await {
        Ok(options) => options,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let options = option_records
        .iter()
        .map(|option| tjarvis_roles::RolePanelOption {
            role_id: option.role_id.clone(),
            label: option.label.clone(),
            description: option.description.clone(),
            emoji: option.emoji.clone(),
        })
        .collect::<Vec<_>>();
    let preview = match tjarvis_roles::build_panel_preview(&panel.title, &options) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let payload = match tjarvis_webhooks::WebhookPayload::live_message(preview.content.clone()) {
        Ok(payload) => payload,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let active_webhook =
        match tjarvis_db::get_active_webhook_for_channel(&state.pool, &panel.guild_id, channel_id)
            .await
        {
            Ok(webhook) => webhook,
            Err(error) => {
                return (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
    let requested_write_mode = match requested_write_mode(&state.pool, &panel.guild_id).await {
        Ok(write_mode) => write_mode,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let mut blockers = match webhook_blockers(&state, &panel.guild_id, channel_id, false).await {
        Ok(blockers) => blockers,
        Err(error) => return automation_error_response(error),
    };
    if !panel.enabled {
        blockers.push("role panel is paused".to_owned());
    }
    match tjarvis_db::guild_allows_module(&state.pool, &panel.guild_id, tjarvis_roles::MODULE_KEY)
        .await
    {
        Ok(true) => {}
        Ok(false) => blockers.push("Server or roles module is disabled".to_owned()),
        Err(error) => return automation_error_response(error),
    }
    if active_webhook.is_none() {
        blockers.push("no active webhook configured for channel".to_owned());
    }

    let dry_run = !blockers.is_empty();
    let configured_webhook_id = active_webhook.as_ref().map(|webhook| webhook.id);
    let webhook_id = if dry_run { None } else { configured_webhook_id };
    let operation = if panel
        .message_id
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        "edit"
    } else {
        "send"
    };
    let request_metadata = json!({
        "role_panel_id": panel.id,
        "operation": operation,
        "payload": payload,
        "preview": preview.clone(),
        "target_discord_message_id": panel.message_id.clone(),
        "actor_user_id": request.actor_user_id.clone(),
        "configured_webhook_id": configured_webhook_id.as_ref().map(|id| id.to_string()),
        "resolved_webhook_id": webhook_id.as_ref().map(|id| id.to_string()),
        "requested_write_mode": requested_write_mode,
        "blockers": blockers,
        "note": if dry_run {
            "role panel publish queued as test mode"
        } else if operation == "edit" {
            "role panel Discord message update queued"
        } else {
            "role panel Discord message publish queued"
        },
    });
    let idempotency_key = format!(
        "roles:panel:{}:{}:{}",
        panel.id,
        operation,
        Utc::now().timestamp_millis()
    );
    let delivery_id = match tjarvis_db::record_webhook_delivery_event(
        &state.pool,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id,
            guild_id: &panel.guild_id,
            channel_id,
            module_key: tjarvis_roles::MODULE_KEY,
            idempotency_key: Some(&idempotency_key),
            status: "queued",
            dry_run,
            discord_message_id: panel.message_id.as_deref(),
            request_metadata,
            response_metadata: serde_json::Value::Object(Default::default()),
            error: None,
        },
    )
    .await
    {
        Ok(delivery_id) => delivery_id,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery_job = match tjarvis_db::enqueue_webhook_delivery_job(
        &state.pool,
        delivery_id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(job) => job,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery_job_id = delivery_job.as_ref().map(|job| job.id);
    if let Err(error) = tjarvis_db::audit_role_panel_publish(
        &state.pool,
        tjarvis_db::RolePanelPublishAudit {
            panel: &panel,
            actor_user_id: request.actor_user_id.as_deref(),
            delivery_id,
            delivery_job_id,
            dry_run,
            operation,
            webhook_id,
        },
    )
    .await
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    (
        StatusCode::ACCEPTED,
        Json(RolePanelPublishResponse {
            panel,
            preview,
            delivery_id: delivery_id.to_string(),
            delivery_job_id: delivery_job_id.map(|job_id| job_id.to_string()),
            dry_run,
            operation: operation.to_owned(),
            webhook_id: webhook_id.map(|id| id.to_string()),
        }),
    )
        .into_response()
}

async fn preview_role_panel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let panel = match tjarvis_db::get_role_panel(&state.pool, id).await {
        Ok(Some(panel)) => panel,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "role panel not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let options = match tjarvis_db::list_role_panel_options(&state.pool, id).await {
        Ok(options) => options,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let options = options
        .into_iter()
        .map(|option| tjarvis_roles::RolePanelOption {
            role_id: option.role_id,
            label: option.label,
            description: option.description,
            emoji: option.emoji,
        })
        .collect::<Vec<_>>();

    match tjarvis_roles::build_panel_preview(&panel.title, &options) {
        Ok(preview) => (
            StatusCode::OK,
            Json(json!(RolePanelPreviewResponse {
                panel_id: panel.id.to_string(),
                preview,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn reaction_roles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_reaction_roles(&state.pool, &guild_id).await {
        Ok(roles) => (StatusCode::OK, Json(json!({ "reaction_roles": roles }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_reaction_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReactionRoleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_roles::validate_role_id(&request.role_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if request.emoji.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "emoji cannot be empty" })),
        )
            .into_response();
    }

    match tjarvis_db::create_reaction_role(
        &state.pool,
        tjarvis_db::NewReactionRole {
            guild_id: &request.guild_id,
            channel_id: &request.channel_id,
            message_id: &request.message_id,
            role_id: &request.role_id,
            emoji: request.emoji.trim(),
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(role) => (StatusCode::CREATED, Json(json!(role))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_reaction_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ReactionRolePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let enabled = request.enabled.unwrap_or(false);
    match tjarvis_db::set_reaction_role_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(role)) => (StatusCode::OK, Json(json!(role))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "reaction role not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn reaction_role_assignments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReactionRoleAssignmentsQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::list_reaction_role_assignments(
        &state.pool,
        query.guild_id.as_deref(),
        query.limit.unwrap_or(50),
    )
    .await
    {
        Ok(assignments) => {
            (StatusCode::OK, Json(json!({ "assignments": assignments }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn custom_commands(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_custom_commands(&state.pool, &guild_id).await {
        Ok(commands) => {
            let mut items = Vec::with_capacity(commands.len());
            for command in &commands {
                let version = match tjarvis_db::get_custom_command_version(
                    &state.pool,
                    command.id,
                    command.current_version,
                )
                .await
                {
                    Ok(version) => version,
                    Err(error) => {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({ "error": error.to_string() })),
                        )
                            .into_response();
                    }
                };
                items.push(CustomCommandListItem {
                    command: command.clone(),
                    version,
                });
            }
            (
                StatusCode::OK,
                Json(json!({ "commands": commands, "items": items })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_custom_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomCommandCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let name = request.name.trim();
    if let Err(error) = tjarvis_commands::validate_command_name(name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let template = match tjarvis_commands::CommandTemplate::from_json(request.template) {
        Ok(template) => template,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let template = json!(template);
    let config = request.config.unwrap_or_else(|| json!({}));

    match tjarvis_db::create_custom_command(
        &state.pool,
        tjarvis_db::NewCustomCommand {
            guild_id: &request.guild_id,
            name,
            config,
            template,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((command, version)) => (
            StatusCode::CREATED,
            Json(json!(CustomCommandCreateResponse { command, version })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_custom_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomCommandPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let definition_patch =
        request.name.is_some() || request.template.is_some() || request.config.is_some();

    if definition_patch {
        let command = match tjarvis_db::get_custom_command(&state.pool, id).await {
            Ok(Some(command)) => command,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "custom command not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let version =
            match tjarvis_db::get_custom_command_version(&state.pool, id, command.current_version)
                .await
            {
                Ok(Some(version)) => version,
                Ok(None) => {
                    return (
                        StatusCode::CONFLICT,
                        Json(json!({ "error": "custom command version not found" })),
                    )
                        .into_response();
                }
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            };
        let name = request
            .name
            .as_deref()
            .unwrap_or(command.name.as_str())
            .trim()
            .to_owned();
        if let Err(error) = tjarvis_commands::validate_command_name(&name) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
        let template_value = request.template.unwrap_or(version.template);
        let template = match tjarvis_commands::CommandTemplate::from_json(template_value) {
            Ok(template) => template,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let config = request.config.unwrap_or(command.config);
        let enabled = request.enabled.unwrap_or(command.enabled);

        return match tjarvis_db::update_custom_command(
            &state.pool,
            id,
            &name,
            config,
            json!(template),
            enabled,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(Some((command, version))) => (
                StatusCode::OK,
                Json(json!(CustomCommandPatchResponse {
                    command,
                    version: Some(version),
                })),
            )
                .into_response(),
            Ok(None) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "custom command not found" })),
            )
                .into_response(),
            Err(error) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response(),
        };
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_custom_command_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(command)) => (
            StatusCode::OK,
            Json(json!(CustomCommandPatchResponse {
                command,
                version: None,
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "custom command not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_custom_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomCommandTestRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let command = match tjarvis_db::get_custom_command(&state.pool, id).await {
        Ok(Some(command)) => command,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "custom command not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    test_custom_command_render(&state, &command, request).await
}

async fn aliases(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_aliases(&state.pool, &guild_id).await {
        Ok(aliases) => (StatusCode::OK, Json(json!({ "aliases": aliases }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_alias(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AliasCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let alias = request.alias.trim();
    if let Err(error) = tjarvis_commands::validate_command_name(alias) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let target = request.target.trim();
    if target.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "alias target cannot be empty" })),
        )
            .into_response();
    }

    match tjarvis_db::create_alias(
        &state.pool,
        &request.guild_id,
        alias,
        target,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(alias) => (StatusCode::CREATED, Json(json!(alias))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_alias(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AliasPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if request.alias.is_none() && request.target.is_none() && request.enabled.is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    }

    let existing = match tjarvis_db::get_alias(&state.pool, id).await {
        Ok(Some(alias)) => alias,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "alias not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let alias = request
        .alias
        .as_deref()
        .unwrap_or(existing.alias.as_str())
        .trim()
        .to_owned();
    if let Err(error) = tjarvis_commands::validate_command_name(&alias) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let target = request
        .target
        .as_deref()
        .unwrap_or(existing.target.as_str())
        .trim()
        .to_owned();
    if target.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "alias target cannot be empty" })),
        )
            .into_response();
    }
    let enabled = request.enabled.unwrap_or(existing.enabled);

    match tjarvis_db::update_alias(
        &state.pool,
        id,
        &alias,
        &target,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(alias)) => {
            (StatusCode::OK, Json(json!(AliasPatchResponse { alias }))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "alias not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_alias(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let existing = match tjarvis_db::get_alias(&state.pool, id).await {
        Ok(Some(alias)) => alias,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "alias not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match tjarvis_db::update_alias(
        &state.pool,
        id,
        &existing.alias,
        &existing.target,
        false,
        actor.as_deref(),
    )
    .await
    {
        Ok(Some(alias)) => {
            (StatusCode::OK, Json(json!(AliasPatchResponse { alias }))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "alias not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn tickets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_tickets(&state.pool, &guild_id).await {
        Ok(tickets) => (StatusCode::OK, Json(json!({ "tickets": tickets }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_ticket(&state.pool, id).await {
        Ok(Some(ticket)) => (StatusCode::OK, Json(json!(ticket))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "ticket not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn ticket_categories(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_ticket_categories(&state.pool, &guild_id).await {
        Ok(categories) => {
            (StatusCode::OK, Json(json!({ "categories": categories }))).into_response()
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_ticket_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TicketCategoryCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let name = request.name.trim();
    if let Err(error) = tjarvis_tickets::validate_name("ticket category", name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_ticket_category(
        &state.pool,
        tjarvis_db::NewTicketCategory {
            guild_id: &request.guild_id,
            name,
            config: request.config.unwrap_or_else(|| json!({})),
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(category) => (StatusCode::CREATED, Json(json!(category))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_ticket_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TicketCategoryPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let definition_patch = request.name.is_some() || request.config.is_some();
    if definition_patch {
        let category = match tjarvis_db::get_ticket_category(&state.pool, id).await {
            Ok(Some(category)) => category,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "ticket category not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let name = request
            .name
            .as_deref()
            .unwrap_or(category.name.as_str())
            .trim()
            .to_owned();
        if let Err(error) = tjarvis_tickets::validate_name("ticket category", &name) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
        let config = request.config.unwrap_or(category.config);
        let enabled = request.enabled.unwrap_or(category.enabled);
        return match tjarvis_db::update_ticket_category(
            &state.pool,
            id,
            &name,
            config,
            enabled,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(Some(category)) => (StatusCode::OK, Json(json!(category))).into_response(),
            Ok(None) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "ticket category not found" })),
            )
                .into_response(),
            Err(error) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response(),
        };
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_ticket_category_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(category)) => (StatusCode::OK, Json(json!(category))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "ticket category not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn open_ticket_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<TicketOpenRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let category = match tjarvis_db::get_ticket_category(&state.pool, id).await {
        Ok(Some(category)) => category,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "ticket category not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    open_ticket_dry_run(&state, &category, request).await
}

async fn forms(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let forms = match tjarvis_db::list_forms(&state.pool, &guild_id).await {
        Ok(forms) => forms,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let mut views = Vec::with_capacity(forms.len());
    for form in forms {
        let fields = match tjarvis_db::list_form_fields(&state.pool, form.id).await {
            Ok(fields) => fields,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        views.push(FormView { form, fields });
    }

    (StatusCode::OK, Json(json!({ "forms": views }))).into_response()
}

async fn create_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FormCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let name = request.name.trim();
    if let Err(error) = tjarvis_tickets::validate_name("form", name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_form(
        &state.pool,
        tjarvis_db::NewForm {
            guild_id: &request.guild_id,
            name,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(form) => (StatusCode::CREATED, Json(json!(form))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<FormPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if request.name.is_some() {
        let form = match tjarvis_db::get_form(&state.pool, id).await {
            Ok(Some(form)) => form,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "form not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let name = request
            .name
            .as_deref()
            .unwrap_or(form.name.as_str())
            .trim()
            .to_owned();
        if let Err(error) = tjarvis_tickets::validate_name("form", &name) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
        let enabled = request.enabled.unwrap_or(form.enabled);
        return match tjarvis_db::update_form(
            &state.pool,
            id,
            &name,
            enabled,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(Some(form)) => (StatusCode::OK, Json(json!(form))).into_response(),
            Ok(None) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "form not found" })),
            )
                .into_response(),
            Err(error) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response(),
        };
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_form_enabled(&state.pool, id, enabled, request.actor_user_id.as_deref())
        .await
    {
        Ok(Some(form)) => (StatusCode::OK, Json(json!(form))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "form not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn add_form_field(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<FormFieldCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = validate_form_field_request(&request) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::get_form(&state.pool, id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "form not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    }

    match tjarvis_db::add_form_field(
        &state.pool,
        tjarvis_db::NewFormField {
            form_id: id,
            field_key: request.field_key.trim(),
            label: request.label.trim(),
            field_kind: request.field_kind.trim(),
            required: request.required.unwrap_or(false),
            position: request.position.unwrap_or(0),
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(field) => (StatusCode::CREATED, Json(json!(field))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn submit_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<FormSubmitRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    match tjarvis_db::get_form(&state.pool, id).await {
        Ok(Some(_form)) => {}
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "form not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    }
    let fields = match tjarvis_db::list_form_fields(&state.pool, id).await {
        Ok(fields) => fields,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if let Err(error) =
        tjarvis_tickets::validate_submission(&form_fields_for_validation(&fields), &request.answers)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_form_submission(
        &state.pool,
        tjarvis_db::NewFormSubmission {
            form_id: id,
            submitter_user_id: request.submitter_user_id.as_deref(),
            answers: request.answers,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(submission) => (
            StatusCode::CREATED,
            Json(json!(FormSubmitResponse {
                submission,
                dry_run: true,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn polls(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let polls = match tjarvis_db::list_polls(&state.pool, &guild_id).await {
        Ok(polls) => polls,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let mut views = Vec::with_capacity(polls.len());
    for poll in polls {
        let options = match tjarvis_db::list_poll_options(&state.pool, poll.id).await {
            Ok(options) => options,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let results = match tjarvis_db::poll_results(&state.pool, poll.id).await {
            Ok(results) => results,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        views.push(PollView {
            poll,
            options,
            results,
        });
    }

    (StatusCode::OK, Json(json!({ "polls": views }))).into_response()
}

async fn poll(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let poll = match tjarvis_db::get_poll(&state.pool, id).await {
        Ok(Some(poll)) => poll,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "poll not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let options = match tjarvis_db::list_poll_options(&state.pool, poll.id).await {
        Ok(options) => options,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let results = match tjarvis_db::poll_results(&state.pool, poll.id).await {
        Ok(results) => results,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(PollView {
            poll,
            options,
            results,
        })),
    )
        .into_response()
}

async fn poll_results(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let poll = match tjarvis_db::get_poll(&state.pool, id).await {
        Ok(Some(poll)) => poll,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "poll not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let options = match tjarvis_db::list_poll_options(&state.pool, poll.id).await {
        Ok(options) => options,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let results = match tjarvis_db::poll_results(&state.pool, poll.id).await {
        Ok(results) => results,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(PollLifecycleResponse {
            poll,
            options,
            results,
            delivery_id: None,
            delivery_job_id: None,
            delivery_operation: None,
            dry_run: true,
        })),
    )
        .into_response()
}

async fn close_poll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<PollLifecycleRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let poll = match tjarvis_db::get_poll(&state.pool, id).await {
        Ok(Some(poll)) => poll,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "poll not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let poll =
        match tjarvis_db::close_poll(&state.pool, &poll, request.actor_user_id.as_deref()).await {
            Ok(poll) => poll,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
    let options = match tjarvis_db::list_poll_options(&state.pool, poll.id).await {
        Ok(options) => options,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let results = match tjarvis_db::poll_results(&state.pool, poll.id).await {
        Ok(results) => results,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery = match poll.channel_id.as_deref() {
        Some(channel_id) => match queue_poll_update_delivery(
            &state,
            &poll,
            channel_id,
            "close",
            poll_results_payload(&poll, &results, "Poll closed"),
            json!({ "results": &results }),
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(delivery) => Some(delivery),
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        },
        None => None,
    };

    (
        StatusCode::OK,
        Json(json!(PollLifecycleResponse {
            poll,
            options,
            results,
            delivery_id: delivery_id_string(&delivery),
            delivery_job_id: delivery_job_id_string(&delivery),
            delivery_operation: delivery_operation_string(&delivery),
            dry_run: delivery_dry_run(&delivery),
        })),
    )
        .into_response()
}

async fn create_poll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<PollCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let option_drafts = poll_option_drafts(&request.options);
    let multiple_choice = request.multiple_choice.unwrap_or(false);
    let preview = match tjarvis_polls::build_poll_preview(
        &request.question,
        multiple_choice,
        option_drafts.clone(),
    ) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let new_options = option_drafts
        .iter()
        .map(|option| tjarvis_db::NewPollOption {
            label: option.label.trim(),
            position: option.position,
        })
        .collect::<Vec<_>>();

    let (poll, options, _close_job) = match tjarvis_db::create_poll(
        &state.pool,
        tjarvis_db::NewPoll {
            guild_id: &request.guild_id,
            channel_id: request.channel_id.as_deref(),
            question: preview.question.as_str(),
            multiple_choice,
            closes_at: request.closes_at,
            actor_user_id: request.actor_user_id.as_deref(),
        },
        &new_options,
    )
    .await
    {
        Ok(record) => record,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let delivery = match poll.channel_id.as_deref() {
        Some(channel_id) => {
            match queue_poll_publish_delivery(
                &state,
                &poll,
                channel_id,
                &preview,
                request.actor_user_id.as_deref(),
            )
            .await
            {
                Ok(delivery) => Some(delivery),
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            }
        }
        None => None,
    };

    (
        StatusCode::CREATED,
        Json(json!(PollCreateResponse {
            poll,
            options,
            delivery_id: delivery_id_string(&delivery),
            delivery_job_id: delivery_job_id_string(&delivery),
            delivery_operation: delivery_operation_string(&delivery),
            dry_run: delivery_dry_run(&delivery),
            preview,
        })),
    )
        .into_response()
}

async fn vote_poll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<PollVoteRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let poll = match tjarvis_db::get_poll(&state.pool, id).await {
        Ok(Some(poll)) => poll,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "poll not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if poll.status != "open" {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "poll is not open" })),
        )
            .into_response();
    }

    match tjarvis_db::record_poll_vote(
        &state.pool,
        &poll,
        request.poll_option_id,
        &request.user_id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(vote) => {
            let delivery = match poll.channel_id.as_deref() {
                Some(channel_id) => {
                    let results = match tjarvis_db::poll_results(&state.pool, poll.id).await {
                        Ok(results) => results,
                        Err(error) => {
                            return (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(json!({ "error": error.to_string() })),
                            )
                                .into_response();
                        }
                    };
                    match queue_poll_update_delivery(
                        &state,
                        &poll,
                        channel_id,
                        "vote_update",
                        poll_results_payload(&poll, &results, "Poll updated"),
                        json!({
                            "vote": &vote,
                            "results": &results,
                        }),
                        request.actor_user_id.as_deref(),
                    )
                    .await
                    {
                        Ok(delivery) => Some(delivery),
                        Err(error) => {
                            return (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(json!({ "error": error.to_string() })),
                            )
                                .into_response();
                        }
                    }
                }
                None => None,
            };
            (
                StatusCode::CREATED,
                Json(json!(PollVoteResponse {
                    vote,
                    delivery_id: delivery_id_string(&delivery),
                    delivery_job_id: delivery_job_id_string(&delivery),
                    delivery_operation: delivery_operation_string(&delivery),
                    dry_run: delivery_dry_run(&delivery),
                })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn giveaways(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_giveaways(&state.pool, &guild_id).await {
        Ok(giveaways) => (StatusCode::OK, Json(json!({ "giveaways": giveaways }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn giveaway(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let giveaway = match tjarvis_db::get_giveaway(&state.pool, id).await {
        Ok(Some(giveaway)) => giveaway,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "giveaway not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let entries = match tjarvis_db::list_giveaway_entries(&state.pool, giveaway.id).await {
        Ok(entries) => entries,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let winners = match tjarvis_db::list_giveaway_winners(&state.pool, giveaway.id).await {
        Ok(winners) => winners,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    (
        StatusCode::OK,
        Json(json!(GiveawayView {
            giveaway,
            entries,
            winners,
        })),
    )
        .into_response()
}

async fn create_giveaway(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<GiveawayCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let winner_count = request.winner_count.unwrap_or(1);
    let preview = match tjarvis_polls::build_giveaway_preview(&request.prize, winner_count) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let (giveaway, _lifecycle_job) = match tjarvis_db::create_giveaway(
        &state.pool,
        tjarvis_db::NewGiveaway {
            guild_id: &request.guild_id,
            channel_id: request.channel_id.as_deref(),
            prize: preview.prize.as_str(),
            winner_count,
            closes_at: request.closes_at,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(giveaway) => giveaway,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery = match giveaway.channel_id.as_deref() {
        Some(channel_id) => {
            match queue_giveaway_publish_delivery(
                &state,
                &giveaway,
                channel_id,
                &preview,
                request.actor_user_id.as_deref(),
            )
            .await
            {
                Ok(delivery) => Some(delivery),
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            }
        }
        None => None,
    };

    (
        StatusCode::CREATED,
        Json(json!(GiveawayCreateResponse {
            giveaway,
            delivery_id: delivery_id_string(&delivery),
            delivery_job_id: delivery_job_id_string(&delivery),
            delivery_operation: delivery_operation_string(&delivery),
            dry_run: delivery_dry_run(&delivery),
            preview,
        })),
    )
        .into_response()
}

async fn close_giveaway(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<GiveawayLifecycleRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let giveaway = match tjarvis_db::get_giveaway(&state.pool, id).await {
        Ok(Some(giveaway)) => giveaway,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "giveaway not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let giveaway =
        match tjarvis_db::close_giveaway(&state.pool, &giveaway, request.actor_user_id.as_deref())
            .await
        {
            Ok(giveaway) => giveaway,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
    giveaway_lifecycle_response(&state, giveaway, "close", request.actor_user_id.as_deref()).await
}

async fn draw_giveaway(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<GiveawayLifecycleRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    resolve_giveaway_draw(&state, id, request.actor_user_id.as_deref(), false).await
}

async fn reroll_giveaway(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<GiveawayLifecycleRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    resolve_giveaway_draw(&state, id, request.actor_user_id.as_deref(), true).await
}

async fn disqualify_giveaway_entry(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<GiveawayDisqualifyRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let user_id = request.user_id.trim();
    if user_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "user_id is required" })),
        )
            .into_response();
    }

    let giveaway = match tjarvis_db::get_giveaway(&state.pool, id).await {
        Ok(Some(giveaway)) => giveaway,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "giveaway not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let (giveaway, removed_entry, removed_winner_count) =
        match tjarvis_db::disqualify_giveaway_entry(
            &state.pool,
            &giveaway,
            user_id,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(result) => result,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };

    let entries = match tjarvis_db::list_giveaway_entries(&state.pool, giveaway.id).await {
        Ok(entries) => entries,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let winners = match tjarvis_db::list_giveaway_winners(&state.pool, giveaway.id).await {
        Ok(winners) => winners,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery = match giveaway.channel_id.as_deref() {
        Some(channel_id) => {
            match queue_giveaway_update_delivery(
                &state,
                &giveaway,
                channel_id,
                "entry_disqualify",
                giveaway_lifecycle_payload(
                    &giveaway,
                    entries.len(),
                    &winners,
                    "Giveaway entry disqualified",
                ),
                json!({
                    "user_id": user_id,
                    "entry_removed": removed_entry.is_some(),
                    "removed_winner_count": removed_winner_count,
                    "entry_count": entries.len(),
                    "winners": &winners,
                }),
                request.actor_user_id.as_deref(),
            )
            .await
            {
                Ok(delivery) => Some(delivery),
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            }
        }
        None => None,
    };

    (
        StatusCode::OK,
        Json(json!(GiveawayDisqualifyResponse {
            giveaway,
            removed_entry,
            removed_winner_count,
            entries,
            winners,
            delivery_id: delivery_id_string(&delivery),
            delivery_job_id: delivery_job_id_string(&delivery),
            delivery_operation: delivery_operation_string(&delivery),
            dry_run: delivery_dry_run(&delivery),
        })),
    )
        .into_response()
}

async fn resolve_giveaway_draw(
    state: &AppState,
    id: Uuid,
    actor_user_id: Option<&str>,
    reroll: bool,
) -> axum::response::Response {
    let giveaway = match tjarvis_db::get_giveaway(&state.pool, id).await {
        Ok(Some(giveaway)) => giveaway,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "giveaway not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let (giveaway, _winners) = match tjarvis_db::draw_giveaway_winners(
        &state.pool,
        &giveaway,
        actor_user_id,
        reroll,
    )
    .await
    {
        Ok(result) => result,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    giveaway_lifecycle_response(
        state,
        giveaway,
        if reroll { "reroll" } else { "draw" },
        actor_user_id,
    )
    .await
}

async fn enter_giveaway(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<GiveawayEntryRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let giveaway = match tjarvis_db::get_giveaway(&state.pool, id).await {
        Ok(Some(giveaway)) => giveaway,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "giveaway not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    if giveaway.status != "open" {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "giveaway is not open" })),
        )
            .into_response();
    }

    match tjarvis_db::record_giveaway_entry(
        &state.pool,
        &giveaway,
        &request.user_id,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(entry) => {
            let delivery = match giveaway.channel_id.as_deref() {
                Some(channel_id) => {
                    let entries =
                        match tjarvis_db::list_giveaway_entries(&state.pool, giveaway.id).await {
                            Ok(entries) => entries,
                            Err(error) => {
                                return (
                                    StatusCode::INTERNAL_SERVER_ERROR,
                                    Json(json!({ "error": error.to_string() })),
                                )
                                    .into_response();
                            }
                        };
                    let winners =
                        match tjarvis_db::list_giveaway_winners(&state.pool, giveaway.id).await {
                            Ok(winners) => winners,
                            Err(error) => {
                                return (
                                    StatusCode::INTERNAL_SERVER_ERROR,
                                    Json(json!({ "error": error.to_string() })),
                                )
                                    .into_response();
                            }
                        };
                    match queue_giveaway_update_delivery(
                        &state,
                        &giveaway,
                        channel_id,
                        "entry_update",
                        giveaway_lifecycle_payload(
                            &giveaway,
                            entries.len(),
                            &winners,
                            "Giveaway updated",
                        ),
                        json!({ "entry": &entry, "entry_count": entries.len() }),
                        request.actor_user_id.as_deref(),
                    )
                    .await
                    {
                        Ok(delivery) => Some(delivery),
                        Err(error) => {
                            return (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(json!({ "error": error.to_string() })),
                            )
                                .into_response();
                        }
                    }
                }
                None => None,
            };
            (
                StatusCode::CREATED,
                Json(json!(GiveawayEntryResponse {
                    entry,
                    delivery_id: delivery_id_string(&delivery),
                    delivery_job_id: delivery_job_id_string(&delivery),
                    delivery_operation: delivery_operation_string(&delivery),
                    dry_run: delivery_dry_run(&delivery),
                })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn giveaway_lifecycle_response(
    state: &AppState,
    giveaway: tjarvis_db::GiveawayRecord,
    action: &str,
    actor_user_id: Option<&str>,
) -> axum::response::Response {
    let entries = match tjarvis_db::list_giveaway_entries(&state.pool, giveaway.id).await {
        Ok(entries) => entries,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let winners = match tjarvis_db::list_giveaway_winners(&state.pool, giveaway.id).await {
        Ok(winners) => winners,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery = match giveaway.channel_id.as_deref() {
        Some(channel_id) => {
            match queue_giveaway_update_delivery(
                state,
                &giveaway,
                channel_id,
                action,
                giveaway_lifecycle_payload(&giveaway, entries.len(), &winners, "Giveaway updated"),
                json!({
                    "entry_count": entries.len(),
                    "winners": &winners,
                }),
                actor_user_id,
            )
            .await
            {
                Ok(delivery) => Some(delivery),
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            }
        }
        None => None,
    };
    let winners = match tjarvis_db::list_giveaway_winners(&state.pool, giveaway.id).await {
        Ok(winners) => winners,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(GiveawayLifecycleResponse {
            giveaway,
            entries,
            winners,
            delivery_id: delivery_id_string(&delivery),
            delivery_job_id: delivery_job_id_string(&delivery),
            delivery_operation: delivery_operation_string(&delivery),
            dry_run: delivery_dry_run(&delivery),
        })),
    )
        .into_response()
}

async fn levels_settings(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::get_xp_settings(&state.pool, &guild_id).await {
        Ok(Some(settings)) => (StatusCode::OK, Json(json!(settings))).into_response(),
        Ok(None) => (
            StatusCode::OK,
            Json(json!({
                "guild_id": guild_id,
                "settings": {},
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn set_levels_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LevelsSettingsRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_levels::validate_settings(&request.settings) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::upsert_xp_settings(
        &state.pool,
        &request.guild_id,
        request.settings,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(settings) => (StatusCode::OK, Json(json!(settings))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn award_xp(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<XpAwardRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_levels::validate_xp_amount(request.amount) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let current_xp =
        match tjarvis_db::get_member_xp(&state.pool, &request.guild_id, &request.user_id).await {
            Ok(Some(member)) => member.xp,
            Ok(None) => 0,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
    let new_xp = tjarvis_levels::apply_xp(current_xp, request.amount);
    let new_level = tjarvis_levels::level_for_xp(new_xp);

    match tjarvis_db::record_xp_award(
        &state.pool,
        tjarvis_db::NewXpAward {
            guild_id: &request.guild_id,
            user_id: &request.user_id,
            channel_id: request.channel_id.as_deref(),
            amount: request.amount,
            reason: request.reason.as_deref(),
            new_xp,
            new_level,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((event, member)) => (
            StatusCode::CREATED,
            Json(json!(XpAwardResponse { event, member })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn levels_leaderboard(
    State(state): State<AppState>,
    Query(query): Query<LeaderboardQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let limit = query.limit.unwrap_or(10).clamp(1, 100);
    match tjarvis_db::leaderboard(&state.pool, &guild_id, limit).await {
        Ok(leaderboard) => {
            (StatusCode::OK, Json(json!({ "leaderboard": leaderboard }))).into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn level_roles(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_level_roles(&state.pool, &guild_id).await {
        Ok(roles) => (StatusCode::OK, Json(json!({ "roles": roles }))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_level_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LevelRoleCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_levels::validate_level(request.level) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if let Err(error) = tjarvis_roles::validate_role_id(&request.role_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_level_role(
        &state.pool,
        tjarvis_db::NewLevelRole {
            guild_id: &request.guild_id,
            level: request.level,
            role_id: &request.role_id,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(role) => (StatusCode::CREATED, Json(json!(role))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn birthdays(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_birthdays(&state.pool, &guild_id).await {
        Ok(birthdays) => (StatusCode::OK, Json(json!({ "birthdays": birthdays }))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn birthday(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::get_birthday(&state.pool, &guild_id, &user_id).await {
        Ok(Some(birthday)) => (StatusCode::OK, Json(json!(birthday))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "birthday not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn upsert_birthday(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<BirthdayUpsertRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let timezone = request.timezone.as_deref().unwrap_or("UTC").trim();
    let privacy = request
        .privacy
        .as_deref()
        .unwrap_or("month_day_only")
        .trim();
    if let Err(error) = validate_birthday_request(request.month, request.day, timezone, privacy) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::upsert_birthday(
        &state.pool,
        tjarvis_db::NewBirthday {
            guild_id: &request.guild_id,
            user_id: &request.user_id,
            month: request.month,
            day: request.day,
            timezone,
            privacy,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(birthday) => (StatusCode::OK, Json(json!(birthday))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn announce_birthday(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
    Json(request): Json<BirthdayAnnounceRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let birthday = match tjarvis_db::get_birthday(&state.pool, &request.guild_id, &user_id).await {
        Ok(Some(birthday)) => birthday,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "birthday not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let announced_for = request
        .announced_for
        .unwrap_or_else(|| Utc::now().date_naive());
    let preview = tjarvis_birthdays::announcement_preview(&birthday.user_id);
    let delivery_id = match tjarvis_db::record_webhook_delivery(
        &state.pool,
        &birthday.guild_id,
        &request.channel_id,
        tjarvis_birthdays::MODULE_KEY,
        true,
        "dry_run",
        json!({
            "actor_user_id": request.actor_user_id.as_deref(),
            "user_id": birthday.user_id,
            "announced_for": announced_for,
            "preview": preview.clone(),
            "note": "test mode only; no birthday announcement was sent"
        }),
    )
    .await
    {
        Ok(delivery_id) => delivery_id,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    match tjarvis_db::record_birthday_announcement(
        &state.pool,
        &birthday.guild_id,
        &birthday.user_id,
        &request.channel_id,
        announced_for,
        Some(delivery_id),
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(announcement) => (
            StatusCode::CREATED,
            Json(json!(BirthdayAnnounceResponse {
                announcement,
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                preview,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn member_reputation(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::get_member_reputation(&state.pool, &guild_id, &user_id).await {
        Ok(Some(member)) => (StatusCode::OK, Json(json!(member))).into_response(),
        Ok(None) => (
            StatusCode::OK,
            Json(json!({
                "guild_id": guild_id,
                "user_id": user_id,
                "reputation": 0,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn reputation_leaderboard(
    State(state): State<AppState>,
    Query(query): Query<LeaderboardQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let limit = query.limit.unwrap_or(10).clamp(1, 100);
    match tjarvis_db::reputation_leaderboard(&state.pool, &guild_id, limit).await {
        Ok(leaderboard) => {
            (StatusCode::OK, Json(json!({ "leaderboard": leaderboard }))).into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn record_reputation_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReputationEventRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_reputation::validate_reputation_amount(request.amount) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let current = match tjarvis_db::get_member_reputation(
        &state.pool,
        &request.guild_id,
        &request.target_user_id,
    )
    .await
    {
        Ok(Some(member)) => member.reputation,
        Ok(None) => 0,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let new_reputation = tjarvis_reputation::apply_reputation(current, request.amount);

    match tjarvis_db::record_reputation_event(
        &state.pool,
        tjarvis_db::NewReputationEvent {
            guild_id: &request.guild_id,
            giver_user_id: request.giver_user_id.as_deref(),
            target_user_id: &request.target_user_id,
            amount: request.amount,
            reason: request.reason.as_deref(),
            new_reputation,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((event, member)) => (
            StatusCode::CREATED,
            Json(json!(ReputationEventResponse { event, member })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn economy_account(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::get_economy_account(&state.pool, &guild_id, &user_id).await {
        Ok(Some(account)) => (StatusCode::OK, Json(json!(account))).into_response(),
        Ok(None) => (
            StatusCode::OK,
            Json(json!({
                "guild_id": guild_id,
                "user_id": user_id,
                "balance": 0,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn record_economy_transaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<EconomyTransactionRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = tjarvis_reputation::validate_currency_amount(request.amount) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if request.reason.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "economy transaction reason cannot be empty" })),
        )
            .into_response();
    }
    let current =
        match tjarvis_db::get_economy_account(&state.pool, &request.guild_id, &request.user_id)
            .await
        {
            Ok(Some(account)) => account.balance,
            Ok(None) => 0,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
    let new_balance = tjarvis_reputation::apply_balance(current, request.amount);

    match tjarvis_db::record_economy_transaction(
        &state.pool,
        tjarvis_db::NewEconomyTransaction {
            guild_id: &request.guild_id,
            user_id: &request.user_id,
            amount: request.amount,
            reason: request.reason.trim(),
            metadata: request.metadata.unwrap_or_else(|| json!({})),
            new_balance,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok((transaction, account)) => (
            StatusCode::CREATED,
            Json(json!(EconomyTransactionResponse {
                transaction,
                account,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn economy_shop_items(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_economy_shop_items(&state.pool, &guild_id).await {
        Ok(items) => (StatusCode::OK, Json(json!({ "items": items }))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_economy_shop_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<EconomyShopItemCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let config = request.config.unwrap_or_else(|| json!({}));
    if let Err(error) =
        tjarvis_reputation::validate_shop_item(&request.name, request.price, &config)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_economy_shop_item(
        &state.pool,
        tjarvis_db::NewEconomyShopItem {
            guild_id: &request.guild_id,
            name: request.name.trim(),
            price: request.price,
            config,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(item) => (StatusCode::CREATED, Json(json!(item))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_economy_shop_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<EconomyShopItemPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_economy_shop_item_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(item)) => (StatusCode::OK, Json(json!(item))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "economy shop item not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn music_queues(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let queues = match tjarvis_db::list_music_queues(&state.pool, &guild_id).await {
        Ok(queues) => queues,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let mut views = Vec::with_capacity(queues.len());
    for queue in queues {
        let tracks = match tjarvis_db::list_music_tracks(&state.pool, queue.id).await {
            Ok(tracks) => tracks,
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        views.push(MusicQueueView { queue, tracks });
    }

    (StatusCode::OK, Json(json!({ "queues": views }))).into_response()
}

async fn music_queue(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let queue = match tjarvis_db::get_music_queue(&state.pool, id).await {
        Ok(Some(queue)) => queue,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "music queue not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let tracks = match tjarvis_db::list_music_tracks(&state.pool, queue.id).await {
        Ok(tracks) => tracks,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!(MusicQueueView { queue, tracks })),
    )
        .into_response()
}

async fn create_music_queue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<MusicQueueCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    if let Err(error) = validate_music_queue_request(&request) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_music_queue(
        &state.pool,
        tjarvis_db::NewMusicQueue {
            guild_id: &request.guild_id,
            voice_channel_id: request.voice_channel_id.trim(),
            text_channel_id: request.text_channel_id.trim(),
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(queue) => (StatusCode::CREATED, Json(json!(queue))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn music_tracks(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    match tjarvis_db::list_music_tracks(&state.pool, id).await {
        Ok(tracks) => (StatusCode::OK, Json(json!({ "tracks": tracks }))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn add_music_track(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<MusicTrackCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let queue = match tjarvis_db::get_music_queue(&state.pool, id).await {
        Ok(Some(queue)) => queue,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "music queue not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let metadata = request.metadata.clone().unwrap_or_else(|| json!({}));
    let preview = match validate_music_track_request(&request, &metadata) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let track = match tjarvis_db::add_music_track(
        &state.pool,
        tjarvis_db::NewMusicTrack {
            queue_id: queue.id,
            requester_user_id: &request.requester_user_id,
            source_url: preview.source_url.as_str(),
            title: request.title.as_deref().map(str::trim),
            duration_seconds: request.duration_seconds,
            position: request.position.unwrap_or(0),
            metadata,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(track) => track,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let delivery_id = match tjarvis_db::record_webhook_delivery(
        &state.pool,
        &queue.guild_id,
        &queue.text_channel_id,
        tjarvis_music::MODULE_KEY,
        true,
        "dry_run",
        json!({
            "actor_user_id": request.actor_user_id.as_deref(),
            "queue_id": queue.id,
            "track_id": track.id,
            "preview": preview.clone(),
            "note": "test mode only; no voice playback was started"
        }),
    )
    .await
    {
        Ok(delivery_id) => delivery_id,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    (
        StatusCode::CREATED,
        Json(json!(MusicTrackCreateResponse {
            track,
            delivery_id: delivery_id.to_string(),
            dry_run: true,
            preview,
        })),
    )
        .into_response()
}

async fn patch_music_track(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<MusicTrackPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }
    let Some(status) = request.status.as_deref().map(str::trim) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };
    if let Err(error) = tjarvis_music::validate_track_status(status) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::set_music_track_status(
        &state.pool,
        id,
        status,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(track)) => (StatusCode::OK, Json(json!(track))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "music track not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Default)]
struct TranslationMeshChannelState {
    enabled_mesh_count: usize,
    enabled_route_count: usize,
    languages: BTreeSet<String>,
}

async fn translation_mesh_doctor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    if let Some(response) = authorize_admin_read(&state, &headers) {
        return response;
    }

    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match build_translation_mesh_doctor(&state.pool, &guild_id).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn build_translation_mesh_doctor(
    pool: &PgPool,
    guild_id: &str,
) -> Result<TranslationMeshDoctorResponse> {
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
                enabled_mesh_count: state.enabled_mesh_count,
                enabled_route_count: state.enabled_route_count,
                languages: languages.clone(),
            });
        }
        if state.enabled_mesh_count > 0 && state.enabled_route_count > 0 {
            issues.push(TranslationMeshDoctorIssue {
                channel_id: channel_id.clone(),
                status: "blocked",
                issue: "mesh_and_single_route_overlap",
                fix: "Disable either the mesh membership or the overlapping single route.",
                enabled_mesh_count: state.enabled_mesh_count,
                enabled_route_count: state.enabled_route_count,
                languages: languages.clone(),
            });
        }
        if languages.len() > 1 {
            issues.push(TranslationMeshDoctorIssue {
                channel_id,
                status: "warning",
                issue: "multiple_language_assignments",
                fix: "Use one language per channel before live mesh fanout.",
                enabled_mesh_count: state.enabled_mesh_count,
                enabled_route_count: state.enabled_route_count,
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

    Ok(TranslationMeshDoctorResponse {
        guild_id: guild_id.to_owned(),
        status,
        issues,
    })
}

async fn translation_routes(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    match tjarvis_db::list_translation_routes(&state.pool, &guild_id).await {
        Ok(routes) => (StatusCode::OK, Json(json!({ "routes": routes }))).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn create_translation_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TranslationRouteCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    if let Err(error) = validate_translation_channel_selection(
        &state,
        &request.guild_id,
        &request.source_channel_id,
        false,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    if let Err(error) = validate_translation_channel_selection(
        &state,
        &request.guild_id,
        &request.target_channel_id,
        true,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_translation_route(
        &state.pool,
        &request.guild_id,
        &request.source_channel_id,
        &request.target_channel_id,
        &request.source_language,
        &request.target_language,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(route) => (StatusCode::CREATED, Json(json!(route))).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_translation_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(request): Json<TranslationRoutePatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid route id" })),
        )
            .into_response();
    };

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_translation_route_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(route)) => (StatusCode::OK, Json(json!(route))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "translation route not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_translation_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid route id" })),
        )
            .into_response();
    };

    match tjarvis_db::delete_translation_route(&state.pool, id, actor.as_deref()).await {
        Ok(Some(route)) => (StatusCode::OK, Json(json!(route))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "translation route not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_translation_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid route id" })),
        )
            .into_response();
    };

    let route = match tjarvis_db::get_translation_route(&state.pool, id).await {
        Ok(Some(route)) => route,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "translation route not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let plan_route = tjarvis_translation::TranslationRoute {
        source_channel_id: route.source_channel_id.clone(),
        target_channel_id: route.target_channel_id.clone(),
        source_language: route.source_language.clone(),
        target_language: route.target_language.clone(),
        enabled: true,
    };
    let Some(plan) = tjarvis_translation::plan_route_delivery(
        &plan_route,
        &route.source_channel_id,
        &tjarvis_translation::MessageContext::user_message(),
        true,
    ) else {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "translation route could not be planned" })),
        )
            .into_response();
    };

    match tjarvis_db::record_translation_route_test_delivery(
        &state.pool,
        &route,
        "dry_run",
        true,
        None,
    )
    .await
    {
        Ok(delivery_id) => (
            StatusCode::OK,
            Json(json!(TranslationRouteTestResponse {
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                plan,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn translation_provider_health(State(state): State<AppState>) -> impl IntoResponse {
    let client = match translation_client(&state) {
        Ok(client) => client,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let health = client.health().await;
    let languages = serde_json::to_value(&health.supported_languages).unwrap_or_else(|_| json!([]));
    let latency_ms = health.latency_ms.min(i32::MAX as u128) as i32;
    let _ = tjarvis_db::record_translation_provider_health(
        &state.pool,
        &health.provider,
        &health.status,
        latency_ms,
        languages,
        health.error.as_deref(),
    )
    .await;

    let status = if health.status == "ok" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(json!(health))).into_response()
}

async fn manual_translation_test(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ManualTranslationTestRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let client = match translation_client(&state) {
        Ok(client) => client,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    match client
        .translate(
            &request.source_language,
            &request.target_language,
            &request.text,
        )
        .await
    {
        Ok(result) => (
            StatusCode::OK,
            Json(json!(ManualTranslationTestResponse {
                source_language: request.source_language,
                target_language: request.target_language,
                input_chars: request.text.chars().count(),
                output_chars: result.translated_text.chars().count(),
                translated_text: result.translated_text,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn translation_groups(
    State(state): State<AppState>,
    Query(query): Query<ModuleQuery>,
) -> impl IntoResponse {
    let guild_id = query.guild_id.unwrap_or_else(|| "system".to_owned());
    let groups = match tjarvis_db::list_translation_groups(&state.pool, &guild_id).await {
        Ok(groups) => groups,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let mut views = Vec::with_capacity(groups.len());
    for group in groups {
        let channels =
            match tjarvis_db::list_translation_group_channels(&state.pool, group.id).await {
                Ok(channels) => channels,
                Err(error) => {
                    return (
                        StatusCode::SERVICE_UNAVAILABLE,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            };
        views.push(TranslationGroupView { group, channels });
    }

    (StatusCode::OK, Json(json!({ "groups": views }))).into_response()
}

fn normalize_translation_group_channels(
    channels: &[tjarvis_db::NewTranslationGroupChannel],
) -> Vec<tjarvis_db::NewTranslationGroupChannel> {
    channels
        .iter()
        .map(|channel| tjarvis_db::NewTranslationGroupChannel {
            channel_id: channel.channel_id.trim().to_owned(),
            language: channel.language.trim().to_lowercase(),
        })
        .collect()
}

async fn validate_translation_group_channels(
    state: &AppState,
    guild_id: &str,
    channels: &[tjarvis_db::NewTranslationGroupChannel],
    actor_user_id: Option<&str>,
) -> Result<()> {
    if channels.len() < 2 {
        anyhow::bail!("translation groups require at least two channels");
    }

    let mut selected_channels = BTreeSet::new();
    for channel in channels {
        if channel.channel_id.is_empty() {
            anyhow::bail!("translation group channel ids cannot be empty");
        }
        if channel.language.is_empty() {
            anyhow::bail!("translation group languages cannot be empty");
        }
        if !selected_channels.insert(channel.channel_id.clone()) {
            anyhow::bail!("translation groups cannot include the same channel twice");
        }
        validate_translation_channel_selection(
            state,
            guild_id,
            &channel.channel_id,
            true,
            actor_user_id,
        )
        .await?;
    }

    Ok(())
}

async fn create_translation_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<TranslationGroupCreateRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let name = request.name.trim();
    if name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "translation group name is required" })),
        )
            .into_response();
    }
    let channels = normalize_translation_group_channels(&request.channels);

    if let Err(error) = validate_translation_group_channels(
        &state,
        &request.guild_id,
        &channels,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }

    match tjarvis_db::create_translation_group(
        &state.pool,
        &request.guild_id,
        name,
        &channels,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(group) => {
            let channels = tjarvis_db::list_translation_group_channels(&state.pool, group.id)
                .await
                .unwrap_or_default();
            (
                StatusCode::CREATED,
                Json(json!(TranslationGroupView { group, channels })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn patch_translation_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(request): Json<TranslationGroupPatchRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid group id" })),
        )
            .into_response();
    };

    let structural_patch = request.name.is_some() || request.channels.is_some();
    if structural_patch {
        let current_group = match tjarvis_db::get_translation_group(&state.pool, id).await {
            Ok(Some(group)) => group,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "translation group not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let name = if let Some(name) = request.name.as_deref() {
            let name = name.trim();
            if name.is_empty() {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "translation group name is required" })),
                )
                    .into_response();
            }
            name.to_owned()
        } else {
            current_group.name.clone()
        };
        let channels = if let Some(channels) = request.channels.as_ref() {
            normalize_translation_group_channels(channels)
        } else {
            match tjarvis_db::list_translation_group_channels(&state.pool, id).await {
                Ok(channels) => channels
                    .into_iter()
                    .map(|channel| tjarvis_db::NewTranslationGroupChannel {
                        channel_id: channel.channel_id,
                        language: channel.language,
                    })
                    .collect(),
                Err(error) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": error.to_string() })),
                    )
                        .into_response();
                }
            }
        };

        if let Err(error) = validate_translation_group_channels(
            &state,
            &current_group.guild_id,
            &channels,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }

        let mut group = match tjarvis_db::update_translation_group(
            &state.pool,
            id,
            &name,
            &channels,
            request.actor_user_id.as_deref(),
        )
        .await
        {
            Ok(Some(group)) => group,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "translation group not found" })),
                )
                    .into_response();
            }
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };

        if let Some(enabled) = request.enabled {
            if enabled != group.enabled {
                match tjarvis_db::set_translation_group_enabled(
                    &state.pool,
                    id,
                    enabled,
                    request.actor_user_id.as_deref(),
                )
                .await
                {
                    Ok(Some(updated_group)) => group = updated_group,
                    Ok(None) => {
                        return (
                            StatusCode::NOT_FOUND,
                            Json(json!({ "error": "translation group not found" })),
                        )
                            .into_response();
                    }
                    Err(error) => {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({ "error": error.to_string() })),
                        )
                            .into_response();
                    }
                }
            }
        }

        let channels = tjarvis_db::list_translation_group_channels(&state.pool, id)
            .await
            .unwrap_or_default();
        return (
            StatusCode::OK,
            Json(json!(TranslationGroupView { group, channels })),
        )
            .into_response();
    }

    let Some(enabled) = request.enabled else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "no supported patch fields supplied" })),
        )
            .into_response();
    };

    match tjarvis_db::set_translation_group_enabled(
        &state.pool,
        id,
        enabled,
        request.actor_user_id.as_deref(),
    )
    .await
    {
        Ok(Some(group)) => (StatusCode::OK, Json(json!(group))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "translation group not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_translation_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(access::Actor(actor)): Extension<access::Actor>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid group id" })),
        )
            .into_response();
    };

    match tjarvis_db::delete_translation_group(&state.pool, id, actor.as_deref()).await {
        Ok(Some(group)) => (StatusCode::OK, Json(json!(group))).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "translation group not found" })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn test_translation_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(request): Json<TranslationGroupTestRequest>,
) -> impl IntoResponse {
    if let Some(response) = authorize_write(&state, &headers) {
        return response;
    }

    let Ok(id) = Uuid::parse_str(&id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid group id" })),
        )
            .into_response();
    };

    let group = match tjarvis_db::get_translation_group(&state.pool, id).await {
        Ok(Some(group)) => group,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "translation group not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let channels = match tjarvis_db::list_translation_group_channels(&state.pool, group.id).await {
        Ok(channels) => channels,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let fanout_channels = channels
        .iter()
        .map(|channel| tjarvis_translation::TranslationGroupChannel {
            channel_id: channel.channel_id.clone(),
            language: channel.language.clone(),
        })
        .collect::<Vec<_>>();
    let source_channel_id = request.source_channel_id.or_else(|| {
        fanout_channels
            .first()
            .map(|channel| channel.channel_id.clone())
    });
    let Some(source_channel_id) = source_channel_id else {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "translation group has no channels" })),
        )
            .into_response();
    };

    let plans = tjarvis_translation::plan_group_fanout(
        &fanout_channels,
        &source_channel_id,
        &tjarvis_translation::MessageContext::user_message(),
        true,
    );
    if plans.is_empty() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "translation group fanout could not be planned" })),
        )
            .into_response();
    }

    let mut delivery_ids = Vec::with_capacity(plans.len());
    for plan in &plans {
        let draft = tjarvis_db::TranslationGroupDeliveryDraft {
            source_channel_id: plan.source_channel_id.clone(),
            target_channel_id: plan.target_channel_id.clone(),
            source_language: plan.source_language.clone(),
            target_language: plan.target_language.clone(),
            status: "dry_run".to_owned(),
            dry_run: true,
        };
        match tjarvis_db::record_translation_group_test_delivery(&state.pool, &group, &draft).await
        {
            Ok(id) => delivery_ids.push(id.to_string()),
            Err(error) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        }
    }

    (
        StatusCode::OK,
        Json(json!(TranslationGroupTestResponse {
            delivery_ids,
            dry_run: true,
            plans,
        })),
    )
        .into_response()
}

async fn test_custom_command_render(
    state: &AppState,
    command: &tjarvis_db::CustomCommandRecord,
    request: CustomCommandTestRequest,
) -> axum::response::Response {
    let version = match tjarvis_db::get_custom_command_version(
        &state.pool,
        command.id,
        command.current_version,
    )
    .await
    {
        Ok(Some(version)) => version,
        Ok(None) => {
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": "custom command version not found" })),
            )
                .into_response();
        }
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let template = match tjarvis_commands::CommandTemplate::from_json(version.template) {
        Ok(template) => template,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let args = request.args.unwrap_or_default();
    let preview = match tjarvis_commands::render_template(
        &template,
        &tjarvis_commands::CommandContext {
            guild_id: command.guild_id.clone(),
            user_id: request.user_id.clone(),
            username: request.username.clone(),
            args,
        },
    ) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let usage_id = match tjarvis_db::record_custom_command_usage(
        &state.pool,
        Some(command.id),
        &command.guild_id,
        Some(&request.user_id),
        Some(&request.channel_id),
        "dry_run",
    )
    .await
    {
        Ok(usage_id) => usage_id,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let metadata = json!({
        "actor_user_id": request.actor_user_id.as_deref(),
        "command_id": command.id,
        "usage_id": usage_id,
        "preview": preview.clone(),
        "note": "test mode only; no custom command Discord message was sent"
    });

    match tjarvis_db::record_webhook_delivery(
        &state.pool,
        &command.guild_id,
        &request.channel_id,
        tjarvis_commands::MODULE_KEY,
        true,
        "dry_run",
        metadata,
    )
    .await
    {
        Ok(delivery_id) => (
            StatusCode::OK,
            Json(json!(CustomCommandTestResponse {
                command_id: command.id.to_string(),
                usage_id: usage_id.to_string(),
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                preview,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn open_ticket_dry_run(
    state: &AppState,
    category: &tjarvis_db::TicketCategoryRecord,
    request: TicketOpenRequest,
) -> axum::response::Response {
    if let Err(error) = tjarvis_tickets::validate_subject(request.subject.as_deref()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response();
    }
    let preview = match tjarvis_tickets::build_ticket_open_preview(
        &category.name,
        &request.opener_user_id,
        request.subject.as_deref(),
    ) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let subject = request.subject.as_deref().map(str::trim);
    let subject = subject.filter(|value| !value.is_empty());
    let ticket = match tjarvis_db::create_ticket(
        &state.pool,
        tjarvis_db::NewTicket {
            ticket_category_id: Some(category.id),
            guild_id: &category.guild_id,
            opener_user_id: &request.opener_user_id,
            channel_id: None,
            status: "open",
            subject,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(ticket) => ticket,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let content_summary = request
        .summary
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(&preview.content);
    let message = match tjarvis_db::add_ticket_message(
        &state.pool,
        tjarvis_db::NewTicketMessage {
            ticket_id: ticket.id,
            author_user_id: Some(&request.opener_user_id),
            message_id: None,
            content_summary: Some(content_summary),
        },
    )
    .await
    {
        Ok(message) => message,
        Err(error) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };

    let metadata = json!({
        "actor_user_id": request.actor_user_id.as_deref(),
        "category_id": category.id,
        "ticket_id": ticket.id,
        "preview": preview.clone(),
        "note": "test mode only; no Discord ticket channel was created"
    });
    match tjarvis_db::record_webhook_delivery(
        &state.pool,
        &category.guild_id,
        &request.channel_id,
        tjarvis_tickets::MODULE_KEY,
        true,
        "dry_run",
        metadata,
    )
    .await
    {
        Ok(delivery_id) => (
            StatusCode::CREATED,
            Json(json!(TicketOpenResponse {
                ticket,
                message,
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                preview,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

fn validate_form_field_request(request: &FormFieldCreateRequest) -> anyhow::Result<()> {
    tjarvis_tickets::validate_field_key(&request.field_key)?;
    tjarvis_tickets::validate_name("form field label", &request.label)?;
    tjarvis_tickets::validate_field_kind(&request.field_kind)?;
    Ok(())
}

fn form_fields_for_validation(
    fields: &[tjarvis_db::FormFieldRecord],
) -> Vec<tjarvis_tickets::FormField> {
    fields
        .iter()
        .map(|field| tjarvis_tickets::FormField {
            field_key: field.field_key.clone(),
            label: field.label.clone(),
            field_kind: field.field_kind.clone(),
            required: field.required,
            position: field.position,
        })
        .collect()
}

fn poll_option_drafts(options: &[PollOptionCreateRequest]) -> Vec<tjarvis_polls::PollOptionDraft> {
    options
        .iter()
        .enumerate()
        .map(|(index, option)| tjarvis_polls::PollOptionDraft {
            label: option.label.trim().to_owned(),
            position: option.position.unwrap_or(index as i32),
        })
        .collect()
}

async fn queue_poll_publish_delivery(
    state: &AppState,
    poll: &tjarvis_db::PollRecord,
    channel_id: &str,
    preview: &tjarvis_polls::PollPreview,
    actor_user_id: Option<&str>,
) -> anyhow::Result<PollsDiscordDelivery> {
    queue_polls_discord_delivery(
        state,
        PollsDeliveryDraft {
            guild_id: &poll.guild_id,
            channel_id,
            entity_key: "poll_id",
            entity_id: poll.id,
            target_type: "poll",
            action: "publish",
            status: &poll.status,
            payload: poll_publish_payload(poll, preview)?,
            target_message_id: None,
            detail: json!({ "preview": preview }),
            actor_user_id,
        },
    )
    .await
}

async fn queue_poll_update_delivery(
    state: &AppState,
    poll: &tjarvis_db::PollRecord,
    channel_id: &str,
    action: &str,
    payload: anyhow::Result<tjarvis_webhooks::WebhookPayload>,
    detail: serde_json::Value,
    actor_user_id: Option<&str>,
) -> anyhow::Result<PollsDiscordDelivery> {
    queue_polls_discord_delivery(
        state,
        PollsDeliveryDraft {
            guild_id: &poll.guild_id,
            channel_id,
            entity_key: "poll_id",
            entity_id: poll.id,
            target_type: "poll",
            action,
            status: &poll.status,
            payload: payload?,
            target_message_id: poll.message_id.as_deref(),
            detail,
            actor_user_id,
        },
    )
    .await
}

async fn queue_giveaway_publish_delivery(
    state: &AppState,
    giveaway: &tjarvis_db::GiveawayRecord,
    channel_id: &str,
    preview: &tjarvis_polls::GiveawayPreview,
    actor_user_id: Option<&str>,
) -> anyhow::Result<PollsDiscordDelivery> {
    queue_polls_discord_delivery(
        state,
        PollsDeliveryDraft {
            guild_id: &giveaway.guild_id,
            channel_id,
            entity_key: "giveaway_id",
            entity_id: giveaway.id,
            target_type: "giveaway",
            action: "publish",
            status: &giveaway.status,
            payload: giveaway_publish_payload(giveaway, preview)?,
            target_message_id: None,
            detail: json!({ "preview": preview }),
            actor_user_id,
        },
    )
    .await
}

async fn queue_giveaway_update_delivery(
    state: &AppState,
    giveaway: &tjarvis_db::GiveawayRecord,
    channel_id: &str,
    action: &str,
    payload: anyhow::Result<tjarvis_webhooks::WebhookPayload>,
    detail: serde_json::Value,
    actor_user_id: Option<&str>,
) -> anyhow::Result<PollsDiscordDelivery> {
    queue_polls_discord_delivery(
        state,
        PollsDeliveryDraft {
            guild_id: &giveaway.guild_id,
            channel_id,
            entity_key: "giveaway_id",
            entity_id: giveaway.id,
            target_type: "giveaway",
            action,
            status: &giveaway.status,
            payload: payload?,
            target_message_id: giveaway.message_id.as_deref(),
            detail,
            actor_user_id,
        },
    )
    .await
}

struct PollsDeliveryDraft<'a> {
    guild_id: &'a str,
    channel_id: &'a str,
    entity_key: &'a str,
    entity_id: Uuid,
    target_type: &'a str,
    action: &'a str,
    status: &'a str,
    payload: tjarvis_webhooks::WebhookPayload,
    target_message_id: Option<&'a str>,
    detail: serde_json::Value,
    actor_user_id: Option<&'a str>,
}

async fn queue_polls_discord_delivery(
    state: &AppState,
    draft: PollsDeliveryDraft<'_>,
) -> anyhow::Result<PollsDiscordDelivery> {
    let channel_ready = ensure_automation_channel_ready(
        state,
        draft.guild_id,
        draft.channel_id,
        tjarvis_polls::MODULE_KEY,
        "TJARVIS Polls",
        draft.actor_user_id,
    )
    .await?;
    let live_blockers =
        tjarvis_doctor::guild_webhook_blockers(&state.config, channel_ready.live_allowed);
    let dry_run = channel_ready.webhook_id.is_none() || !live_blockers.is_empty();
    let operation = if draft.target_message_id.is_some() {
        "edit"
    } else {
        "send"
    };
    let mut blockers = live_blockers;
    if channel_ready.webhook_id.is_none() {
        blockers.push("no active webhook configured for channel".to_owned());
    }
    let idempotency_key = format!(
        "polls:{}:{}:{}:{}",
        draft.entity_key,
        draft.entity_id,
        draft.action,
        Utc::now().timestamp_millis()
    );
    let mut request_metadata = json!({
        "action": draft.action,
        "status": draft.status,
        "operation": operation,
        "target_discord_message_id": draft.target_message_id,
        "actor_user_id": draft.actor_user_id,
        "payload": draft.payload,
        "detail": draft.detail,
        "resolved_webhook_id": channel_ready.webhook_id,
        "requested_write_mode": channel_ready.requested_write_mode,
        "blockers": blockers,
        "note": if dry_run {
            "poll/giveaway Discord delivery queued as test mode"
        } else if operation == "edit" {
            "poll/giveaway Discord message update queued"
        } else {
            "poll/giveaway Discord message publish queued"
        },
    });
    if let serde_json::Value::Object(ref mut object) = request_metadata {
        object.insert(draft.entity_key.to_owned(), json!(draft.entity_id));
    }

    let delivery_id = tjarvis_db::record_webhook_delivery_event(
        &state.pool,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id: channel_ready.webhook_id,
            guild_id: draft.guild_id,
            channel_id: draft.channel_id,
            module_key: tjarvis_polls::MODULE_KEY,
            idempotency_key: Some(&idempotency_key),
            status: "queued",
            dry_run,
            discord_message_id: draft.target_message_id,
            request_metadata,
            response_metadata: serde_json::Value::Object(Default::default()),
            error: None,
        },
    )
    .await?;
    let delivery_job =
        tjarvis_db::enqueue_webhook_delivery_job(&state.pool, delivery_id, draft.actor_user_id)
            .await?;
    let target_id = draft.entity_id.to_string();
    tjarvis_db::audit_polls_delivery(
        &state.pool,
        draft.guild_id,
        draft.actor_user_id,
        "polls.discord.delivery_queued",
        draft.target_type,
        &target_id,
        json!({
            "webhook_delivery_id": delivery_id,
            "webhook_delivery_job_id": delivery_job.as_ref().map(|job| job.id),
            "dry_run": dry_run,
            "operation": operation,
            "action": draft.action,
        }),
    )
    .await?;

    Ok(PollsDiscordDelivery {
        delivery_id,
        delivery_job_id: delivery_job.map(|job| job.id),
        dry_run,
        operation,
    })
}

fn poll_publish_payload(
    poll: &tjarvis_db::PollRecord,
    preview: &tjarvis_polls::PollPreview,
) -> anyhow::Result<tjarvis_webhooks::WebhookPayload> {
    let options = preview
        .options
        .iter()
        .map(|option| format!("{}. {}", option.position + 1, option.label))
        .collect::<Vec<_>>()
        .join("\n");
    let closes = poll
        .closes_at
        .map(|time| format!("\nCloses: {}", time.to_rfc3339()))
        .unwrap_or_default();
    polls_webhook_payload(format!(
        "**TJARVIS Poll**\n{}\n\n{}\n\nMode: {}{}",
        poll.question,
        options,
        if poll.multiple_choice {
            "multiple choice"
        } else {
            "single choice"
        },
        closes,
    ))
}

fn poll_results_payload(
    poll: &tjarvis_db::PollRecord,
    results: &[tjarvis_db::PollResultRecord],
    heading: &str,
) -> anyhow::Result<tjarvis_webhooks::WebhookPayload> {
    let total_votes = results.iter().map(|result| result.vote_count).sum::<i64>();
    let result_lines = if results.is_empty() {
        "No options are recorded yet.".to_owned()
    } else {
        results
            .iter()
            .map(|result| {
                format!(
                    "{}. {} - {} {}",
                    result.position + 1,
                    result.label,
                    result.vote_count,
                    plural(result.vote_count, "vote", "votes")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let closes = poll
        .closes_at
        .map(|time| format!("\nCloses: {}", time.to_rfc3339()))
        .unwrap_or_default();
    polls_webhook_payload(format!(
        "**{heading}**\n{}\n\n{}\n\nStatus: {} | Total: {} {}{}",
        poll.question,
        result_lines,
        poll.status,
        total_votes,
        plural(total_votes, "vote", "votes"),
        closes,
    ))
}

fn giveaway_publish_payload(
    giveaway: &tjarvis_db::GiveawayRecord,
    preview: &tjarvis_polls::GiveawayPreview,
) -> anyhow::Result<tjarvis_webhooks::WebhookPayload> {
    polls_webhook_payload(format!(
        "**TJARVIS Giveaway**\nPrize: {}\nWinners: {}\nCloses: {}\n\nReact or enter in TJARVIS to join.",
        preview.prize,
        preview.winner_count,
        giveaway.closes_at.to_rfc3339(),
    ))
}

fn giveaway_lifecycle_payload(
    giveaway: &tjarvis_db::GiveawayRecord,
    entry_count: usize,
    winners: &[tjarvis_db::GiveawayWinnerRecord],
    heading: &str,
) -> anyhow::Result<tjarvis_webhooks::WebhookPayload> {
    let winner_lines = if winners.is_empty() {
        "No winners selected yet.".to_owned()
    } else {
        winners
            .iter()
            .map(|winner| format!("- <@{}>", winner.user_id))
            .collect::<Vec<_>>()
            .join("\n")
    };
    polls_webhook_payload(format!(
        "**{heading}**\nPrize: {}\nStatus: {}\nEntries: {}\nWinners requested: {}\nCloses: {}\n\n{}",
        giveaway.prize,
        giveaway.status,
        entry_count,
        giveaway.winner_count,
        giveaway.closes_at.to_rfc3339(),
        winner_lines,
    ))
}

fn polls_webhook_payload(content: String) -> anyhow::Result<tjarvis_webhooks::WebhookPayload> {
    let content = clamp_discord_content(content);
    tjarvis_webhooks::validate_content(&content)?;
    let mut payload = tjarvis_webhooks::WebhookPayload::dry_run_test(content);
    payload.username = Some("TJARVIS V3".to_owned());
    Ok(payload)
}

fn clamp_discord_content(content: String) -> String {
    if content.chars().count() <= 1900 {
        return content;
    }

    let mut truncated = content.chars().take(1875).collect::<String>();
    truncated.push_str("\n\n... truncated by TJARVIS V3");
    truncated
}

fn delivery_id_string(delivery: &Option<PollsDiscordDelivery>) -> Option<String> {
    delivery
        .as_ref()
        .map(|delivery| delivery.delivery_id.to_string())
}

fn delivery_job_id_string(delivery: &Option<PollsDiscordDelivery>) -> Option<String> {
    delivery
        .as_ref()
        .and_then(|delivery| delivery.delivery_job_id)
        .map(|id| id.to_string())
}

fn delivery_operation_string(delivery: &Option<PollsDiscordDelivery>) -> Option<String> {
    delivery
        .as_ref()
        .map(|delivery| delivery.operation.to_owned())
}

fn delivery_dry_run(delivery: &Option<PollsDiscordDelivery>) -> bool {
    delivery
        .as_ref()
        .map(|delivery| delivery.dry_run)
        .unwrap_or(true)
}

fn plural<'a>(count: i64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 {
        singular
    } else {
        plural
    }
}

fn validate_birthday_request(
    month: i32,
    day: i32,
    timezone: &str,
    privacy: &str,
) -> anyhow::Result<()> {
    tjarvis_birthdays::validate_birthday(month, day)?;
    tjarvis_birthdays::validate_timezone(timezone)?;
    tjarvis_birthdays::validate_privacy(privacy)?;
    Ok(())
}

fn validate_music_queue_request(request: &MusicQueueCreateRequest) -> anyhow::Result<()> {
    tjarvis_music::validate_channel_id("voice", &request.voice_channel_id)?;
    tjarvis_music::validate_channel_id("text", &request.text_channel_id)?;
    Ok(())
}

fn validate_music_track_request(
    request: &MusicTrackCreateRequest,
    metadata: &serde_json::Value,
) -> anyhow::Result<tjarvis_music::TrackPreview> {
    tjarvis_music::validate_duration(request.duration_seconds)?;
    tjarvis_music::validate_metadata(metadata)?;
    tjarvis_music::build_track_preview(request.title.as_deref(), &request.source_url)
}

fn event_draft(event: tjarvis_events::NormalizedEvent) -> tjarvis_db::EventDraft {
    tjarvis_db::EventDraft {
        external_id: event.external_id,
        title: event.title,
        description: event.description,
        starts_at: event.starts_at,
        ends_at: event.ends_at,
        location: event.location,
        metadata: event.metadata,
    }
}

fn event_summary_to_normalized(
    event: &tjarvis_db::EventSummaryRecord,
) -> tjarvis_events::NormalizedEvent {
    tjarvis_events::NormalizedEvent {
        external_id: event.external_id.clone(),
        title: event.title.clone(),
        description: event.description.clone(),
        starts_at: event.starts_at,
        ends_at: event.ends_at,
        location: event.location.clone(),
        url: event
            .metadata
            .get("url")
            .and_then(serde_json::Value::as_str)
            .map(ToOwned::to_owned),
        metadata: event.metadata.clone(),
    }
}

async fn module_can_write(state: &AppState, guild_id: &str, module_key: &str) -> Result<bool> {
    let requested = requested_write_mode(&state.pool, guild_id).await?;
    Ok(state
        .config
        .write_mode
        .for_guild(requested.as_deref())
        .allows_live_writes()
        && tjarvis_db::guild_allows_module(&state.pool, guild_id, module_key).await?)
}

async fn webhook_blockers(
    state: &AppState,
    guild_id: &str,
    channel_id: &str,
    creating: bool,
) -> Result<Vec<String>> {
    let requested = requested_write_mode(&state.pool, guild_id).await?;
    let live_allowed = state
        .config
        .write_mode
        .for_guild(requested.as_deref())
        .allows_live_writes();
    let mut blockers = tjarvis_doctor::guild_webhook_blockers(&state.config, live_allowed);
    if !tjarvis_db::guild_allows_module(&state.pool, guild_id, tjarvis_webhooks::MODULE_KEY).await?
    {
        blockers.push("Server or webhooks module is disabled".to_owned());
    }
    if blockers.is_empty() {
        match tjarvis_db::get_discord_channel_cache(&state.pool, guild_id, channel_id).await? {
            Some(channel) => {
                if let Err(error) = validate_automation_channel(&channel, creating) {
                    blockers.push(error.to_string());
                }
            }
            None => {
                blockers.push("Sync this server's channels before using this target.".to_owned())
            }
        }
    }
    Ok(blockers)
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

fn event_announcement_dry_run(live_allowed: bool, webhook_id: Option<Uuid>) -> bool {
    !live_allowed || webhook_id.is_none()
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

fn automod_rule_from_record(
    rule: &tjarvis_db::AutomodRuleRecord,
) -> anyhow::Result<tjarvis_automod::AutomodRule> {
    Ok(tjarvis_automod::AutomodRule {
        id: Some(rule.id.to_string()),
        rule_kind: tjarvis_automod::RuleKind::parse(&rule.rule_kind)?,
        mode: tjarvis_automod::RuleMode::parse(&rule.mode)?,
        enabled: rule.enabled,
        config: tjarvis_automod::RuleConfig::from_json(rule.config.clone())?,
    })
}

async fn test_onboarding_rule(
    state: &AppState,
    rule_id: Uuid,
    guild_id: &str,
    channel_id: &str,
    template: &serde_json::Value,
    default_content: &str,
    request: OnboardingPreviewRequest,
) -> axum::response::Response {
    let parsed_template = match tjarvis_onboarding::OnboardingTemplate::from_json(
        template.clone(),
        default_content,
    ) {
        Ok(template) => template,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let actor_user_id = request.actor_user_id;
    let preview = match tjarvis_onboarding::render_template(
        &parsed_template,
        &tjarvis_onboarding::MemberContext {
            guild_id: guild_id.to_owned(),
            user_id: request.user_id,
            username: request.username,
        },
    ) {
        Ok(preview) => preview,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": error.to_string() })),
            )
                .into_response();
        }
    };
    let payload = tjarvis_webhooks::WebhookPayload::dry_run_test(preview.content.clone())
        .with_identity(
            json_string_field(template, &["alias", "username"]),
            json_string_field(template, &["avatar_url"]),
        );
    let metadata = json!({
        "actor_user_id": actor_user_id.as_deref(),
        "rule_id": rule_id,
        "payload": payload,
        "preview": preview.clone(),
        "note": "test mode only; no onboarding Discord message was sent"
    });

    match tjarvis_db::record_webhook_delivery(
        &state.pool,
        guild_id,
        channel_id,
        tjarvis_onboarding::MODULE_KEY,
        true,
        "dry_run",
        metadata,
    )
    .await
    {
        Ok(delivery_id) => (
            StatusCode::OK,
            Json(json!(OnboardingPreviewResponse {
                rule_id: rule_id.to_string(),
                delivery_id: delivery_id.to_string(),
                dry_run: true,
                preview,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

fn translation_client(
    state: &AppState,
) -> anyhow::Result<tjarvis_translation::LibreTranslateClient> {
    tjarvis_translation::LibreTranslateClient::new(
        state.config.libretranslate_url.clone(),
        state
            .config
            .libretranslate_api_key
            .as_ref()
            .map(|secret| secret.expose_secret().to_owned()),
    )
}

fn optional_http_url(value: Option<&str>) -> Result<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let lower = value.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        anyhow::bail!("avatar_url must be an http or https URL");
    }
    if value.chars().any(char::is_whitespace) {
        anyhow::bail!("avatar_url cannot contain whitespace");
    }
    if value.len() > 2048 {
        anyhow::bail!("avatar_url is too long");
    }

    Ok(Some(value.to_owned()))
}

fn optional_webhook_status(value: Option<&str>) -> Result<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    match value {
        "active" | "dry_run" | "disabled" | "failed" | "blocked" => Ok(Some(value.to_owned())),
        _ => {
            anyhow::bail!("webhook status must be active, dry_run, disabled, failed, or blocked")
        }
    }
}

enum WebhookProvision<'a> {
    DryRun(Vec<String>),
    Active {
        discord_id: &'a str,
        sealed_token: &'a str,
    },
}

async fn create_webhook_record(
    state: &AppState,
    request: &WebhookCreateRequest,
    avatar_url: Option<&str>,
    provision: WebhookProvision<'_>,
) -> axum::response::Response {
    let (discord_webhook_id, token_ciphertext, status, dry_run, blockers) = match provision {
        WebhookProvision::DryRun(reasons) => (None, None, "dry_run", true, reasons),
        WebhookProvision::Active {
            discord_id,
            sealed_token,
        } => (
            Some(discord_id),
            Some(sealed_token),
            "active",
            false,
            Vec::new(),
        ),
    };
    match tjarvis_db::create_webhook(
        &state.pool,
        tjarvis_db::NewWebhookRecord {
            guild_id: &request.guild_id,
            channel_id: &request.channel_id,
            name: request.name.trim(),
            avatar_url,
            discord_webhook_id,
            token_ciphertext,
            status,
            actor_user_id: request.actor_user_id.as_deref(),
        },
    )
    .await
    {
        Ok(webhook) => (
            StatusCode::CREATED,
            Json(json!(WebhookCreateResponse {
                webhook,
                dry_run,
                status: status.to_owned(),
                blockers,
            })),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

async fn ensure_automation_channel_ready(
    state: &AppState,
    guild_id: &str,
    channel_id: &str,
    module_key: &str,
    webhook_name: &str,
    actor_user_id: Option<&str>,
) -> Result<AutomationChannelReady> {
    let guild_id = guild_id.trim();
    let channel_id = channel_id.trim();
    if guild_id.is_empty() {
        anyhow::bail!("guild_id cannot be empty");
    }
    if channel_id.is_empty() {
        anyhow::bail!("channel_id cannot be empty");
    }
    tjarvis_webhooks::validate_name(webhook_name)?;

    let active_webhook =
        tjarvis_db::get_active_webhook_for_channel(&state.pool, guild_id, channel_id).await?;
    let requested_write_mode = requested_write_mode(&state.pool, guild_id).await?;
    let live_allowed = state
        .config
        .write_mode
        .for_guild(requested_write_mode.as_deref())
        .allows_live_writes();
    let live_allowed =
        tjarvis_doctor::guild_webhook_blockers(&state.config, live_allowed).is_empty();
    let create_live_webhook = active_webhook.is_none() && live_allowed;

    let channel = match tjarvis_db::get_discord_channel_cache(&state.pool, guild_id, channel_id)
        .await?
    {
        Some(channel) => channel,
        None => {
            let _ = sync_discord_cache_for_guild(state, guild_id, actor_user_id).await;
            tjarvis_db::get_discord_channel_cache(&state.pool, guild_id, channel_id)
                .await?
                .with_context(|| {
                    format!(
                        "channel {channel_id} is not in the synced Discord cache; sync channels and try again"
                    )
                })?
        }
    };
    validate_automation_channel(&channel, create_live_webhook)?;
    tjarvis_db::ensure_automation_modules(
        &state.pool,
        guild_id,
        &[module_key, tjarvis_webhooks::MODULE_KEY],
        actor_user_id,
    )
    .await?;

    if let Some(webhook) = active_webhook {
        return Ok(AutomationChannelReady {
            webhook_id: Some(webhook.id),
            live_allowed,
            requested_write_mode,
        });
    }

    if !create_live_webhook {
        ensure_dry_run_webhook_record(state, guild_id, channel_id, webhook_name, actor_user_id)
            .await?;
        return Ok(AutomationChannelReady {
            webhook_id: None,
            live_allowed: false,
            requested_write_mode,
        });
    }

    let client = live_webhook_client(state)?;
    let cipher = webhook_token_cipher(state)?;
    let created = client
        .create_webhook(channel_id, webhook_name)
        .await
        .with_context(|| format!("failed to create Discord webhook for channel {channel_id}"))?;
    let discord_webhook_id = created.id.clone();
    let token = secrecy::SecretString::from(created.token);
    let sealed_token = cipher.seal(&token)?;
    let webhook = tjarvis_db::create_webhook(
        &state.pool,
        tjarvis_db::NewWebhookRecord {
            guild_id,
            channel_id,
            name: webhook_name,
            avatar_url: None,
            discord_webhook_id: Some(&discord_webhook_id),
            token_ciphertext: Some(&sealed_token),
            status: "active",
            actor_user_id,
        },
    )
    .await?;

    match client.check_webhook(&discord_webhook_id, &token).await {
        Ok(checked) => {
            tjarvis_db::record_webhook_health_check(
                &state.pool,
                webhook.id,
                "active",
                Some(checked.latency_ms),
                None,
            )
            .await?;
        }
        Err(error) => {
            let message = error.to_string();
            let _ = tjarvis_db::record_webhook_health_check(
                &state.pool,
                webhook.id,
                "failed",
                None,
                Some(&message),
            )
            .await;
            anyhow::bail!("created Discord webhook but health check failed: {message}");
        }
    }

    Ok(AutomationChannelReady {
        webhook_id: Some(webhook.id),
        live_allowed: true,
        requested_write_mode,
    })
}

fn automation_error_response(error: anyhow::Error) -> axum::response::Response {
    (
        StatusCode::CONFLICT,
        Json(json!({ "error": error.to_string() })),
    )
        .into_response()
}

async fn validate_translation_channel_selection(
    state: &AppState,
    guild_id: &str,
    channel_id: &str,
    require_delivery_webhook: bool,
    actor_user_id: Option<&str>,
) -> Result<()> {
    let channel = match tjarvis_db::get_discord_channel_cache(&state.pool, guild_id, channel_id)
        .await?
    {
        Some(channel) => channel,
        None => {
            let _ = sync_discord_cache_for_guild(state, guild_id, actor_user_id).await;
            tjarvis_db::get_discord_channel_cache(&state.pool, guild_id, channel_id)
                .await?
                .with_context(|| {
                    format!(
                        "channel {channel_id} is not in the synced Discord cache; sync channels and try again"
                    )
                })?
        }
    };
    validate_translation_channel(&channel, require_delivery_webhook)
}

fn validate_translation_channel(
    channel: &tjarvis_db::DiscordChannelCacheRecord,
    require_delivery_webhook: bool,
) -> Result<()> {
    let mut blockers = Vec::new();
    if !matches!(channel.kind.as_str(), "text" | "announcement") {
        blockers.push(format!("channel kind is {}", channel.kind));
    }
    if !channel.bot_can_view {
        blockers.push("grant View Channel to the TJARVIS role".to_owned());
    }
    if !channel.bot_can_send_messages {
        blockers.push("grant Send Messages to the TJARVIS role".to_owned());
    }
    if require_delivery_webhook && !channel.webhook_exists && !channel.bot_can_manage_webhooks {
        blockers.push(
            "create an active webhook or grant Manage Webhooks to the TJARVIS role".to_owned(),
        );
    }
    if !blockers.is_empty() {
        let channel_name = channel.name.as_deref().unwrap_or(&channel.channel_id);
        anyhow::bail!(
            "selected translation channel #{channel_name} is not ready: {}",
            blockers.join("; ")
        );
    }

    Ok(())
}

fn validate_automation_channel(
    channel: &tjarvis_db::DiscordChannelCacheRecord,
    require_manage_webhooks: bool,
) -> Result<()> {
    let mut blockers = Vec::new();
    if !matches!(channel.kind.as_str(), "text" | "announcement") {
        blockers.push("select a text or announcement channel");
    }
    if !channel.bot_can_view {
        blockers.push("grant View Channel to the TJARVIS role");
    }
    if !channel.bot_can_send_messages {
        blockers.push("grant Send Messages to the TJARVIS role");
    }
    if require_manage_webhooks && !channel.bot_can_manage_webhooks {
        blockers.push("grant Manage Webhooks to the TJARVIS role");
    }
    if !blockers.is_empty() {
        let channel_name = channel.name.as_deref().unwrap_or(&channel.channel_id);
        anyhow::bail!(
            "selected channel #{channel_name} is not ready for automation: {}",
            blockers.join("; ")
        );
    }

    Ok(())
}

async fn ensure_dry_run_webhook_record(
    state: &AppState,
    guild_id: &str,
    channel_id: &str,
    webhook_name: &str,
    actor_user_id: Option<&str>,
) -> Result<()> {
    if tjarvis_db::get_latest_webhook_for_channel(&state.pool, guild_id, channel_id)
        .await?
        .is_some()
    {
        return Ok(());
    }

    tjarvis_db::create_webhook(
        &state.pool,
        tjarvis_db::NewWebhookRecord {
            guild_id,
            channel_id,
            name: webhook_name,
            avatar_url: None,
            discord_webhook_id: None,
            token_ciphertext: None,
            status: "dry_run",
            actor_user_id,
        },
    )
    .await?;

    Ok(())
}

struct WebhookSendRecord<'a> {
    dry_run: bool,
    status: &'a str,
    discord_message_id: Option<&'a str>,
    request_metadata: serde_json::Value,
    response_metadata: serde_json::Value,
    error: Option<&'a str>,
    blockers: Vec<String>,
    broad_ping_detected: bool,
}

async fn record_webhook_send(
    state: &AppState,
    webhook: &tjarvis_db::WebhookPrivateRecord,
    request: &WebhookSendRequest,
    record: WebhookSendRecord<'_>,
) -> axum::response::Response {
    match tjarvis_db::record_webhook_delivery_event(
        &state.pool,
        tjarvis_db::WebhookDeliveryDraft {
            webhook_id: Some(webhook.id),
            guild_id: &webhook.guild_id,
            channel_id: &webhook.channel_id,
            module_key: tjarvis_webhooks::MODULE_KEY,
            idempotency_key: request.idempotency_key.as_deref(),
            status: record.status,
            dry_run: record.dry_run,
            discord_message_id: record.discord_message_id,
            request_metadata: json!({
                "actor_user_id": request.actor_user_id.as_deref(),
                "request": record.request_metadata,
            }),
            response_metadata: record.response_metadata,
            error: record.error,
        },
    )
    .await
    {
        Ok(delivery_id) => {
            let status_code = if record.status == "failed" {
                StatusCode::BAD_GATEWAY
            } else {
                StatusCode::OK
            };
            (
                status_code,
                Json(json!(WebhookSendResponse {
                    delivery_id: delivery_id.to_string(),
                    dry_run: record.dry_run,
                    status: record.status.to_owned(),
                    discord_message_id: record.discord_message_id.map(ToOwned::to_owned),
                    broad_ping_detected: record.broad_ping_detected,
                    blockers: record.blockers,
                })),
            )
                .into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": error.to_string() })),
        )
            .into_response(),
    }
}

fn live_webhook_client(state: &AppState) -> anyhow::Result<tjarvis_webhooks::DiscordWebhookClient> {
    let token = state
        .config
        .discord
        .token
        .clone()
        .context("DISCORD_TOKEN is not configured")?;
    tjarvis_webhooks::DiscordWebhookClient::new(token)
}

fn webhook_token_cipher(state: &AppState) -> anyhow::Result<tjarvis_webhooks::WebhookTokenCipher> {
    let key = state
        .config
        .webhook_token_key
        .as_ref()
        .context("TJARVIS_WEBHOOK_TOKEN_KEY is not configured")?;
    tjarvis_webhooks::WebhookTokenCipher::new(key)
}

fn webhook_secret_material(
    state: &AppState,
    webhook: &tjarvis_db::WebhookPrivateRecord,
) -> anyhow::Result<(String, secrecy::SecretString)> {
    let discord_webhook_id = webhook
        .discord_webhook_id
        .clone()
        .context("webhook has no Discord webhook id")?;
    let token_ciphertext = webhook
        .token_ciphertext
        .as_ref()
        .context("webhook has no stored Discord token")?;
    let token = webhook_token_cipher(state)?.open(token_ciphertext)?;
    Ok((discord_webhook_id, token))
}

fn backup_list_response(config: &AppConfig) -> Result<BackupListResponse> {
    let backups = list_backup_files(config)?;
    Ok(BackupListResponse {
        backup_dir: config.backup_dir.display().to_string(),
        retention_days: i64::from(config.backup_retention_days),
        latest: backups.first().cloned(),
        backups,
    })
}

fn list_backup_files(config: &AppConfig) -> Result<Vec<BackupFileInfo>> {
    if !config.backup_dir.exists() {
        return Ok(Vec::new());
    }

    let mut backups = fs::read_dir(&config.backup_dir)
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
            if !metadata.is_file() || path.extension().is_none_or(|ext| ext != "dump") {
                return None;
            }
            let modified_at = metadata.modified().ok().map(DateTime::<Utc>::from);
            let age_seconds = modified_at.map(|modified| {
                Utc::now()
                    .signed_duration_since(modified)
                    .num_seconds()
                    .max(0)
            });
            Some(BackupFileInfo {
                filename: path.file_name()?.to_string_lossy().into_owned(),
                path: path.display().to_string(),
                size_bytes: metadata.len(),
                modified_at,
                age_seconds,
                verification_status: "not_checked".to_owned(),
            })
        })
        .collect::<Vec<_>>();

    backups.sort_by_key(|backup| std::cmp::Reverse(backup.modified_at));
    Ok(backups)
}

fn resolve_backup_path(backup_dir: &FsPath, requested: &str) -> Result<PathBuf> {
    let requested_path = PathBuf::from(requested);
    let candidate = if requested_path.is_absolute() {
        requested_path
    } else {
        backup_dir.join(requested_path)
    };

    let backup_dir = backup_dir
        .canonicalize()
        .with_context(|| format!("backup directory does not exist: {}", backup_dir.display()))?;
    let candidate = candidate
        .canonicalize()
        .with_context(|| format!("backup file does not exist: {}", candidate.display()))?;

    if candidate.parent() != Some(backup_dir.as_path())
        || candidate.extension().is_none_or(|ext| ext != "dump")
        || !candidate.is_file()
    {
        anyhow::bail!("select a .dump file in the configured backup directory");
    }

    Ok(candidate)
}

fn admin_rbac_mode_enabled(state: &AppState) -> bool {
    state.config.admin_mode == "discord_rbac"
}

fn admin_session_secret(state: &AppState) -> Option<&str> {
    state
        .config
        .admin_session_secret
        .as_ref()
        .map(|secret| secret.expose_secret())
}

fn read_admin_session(state: &AppState, headers: &HeaderMap) -> Option<AdminSessionPayload> {
    if !admin_rbac_mode_enabled(state) {
        return None;
    }
    let secret = admin_session_secret(state)?;
    let token = cookie_value(headers, ADMIN_SESSION_COOKIE)?;
    let session = decode_signed_payload::<AdminSessionPayload>(secret, &token)?;
    if session.exp <= Utc::now().timestamp() || !is_discord_snowflake(&session.guild_id) {
        return None;
    }
    if let Some(username) = session.user_id.strip_prefix("dev:") {
        let login = state.config.development_login_for(&session.guild_id)?;
        let expected = developer_session_binding(secret, &session.guild_id, login);
        if !session.is_owner
            || !session.role_ids.is_empty()
            || !constant_time_eq(
                username.as_bytes(),
                login.username.expose_secret().as_bytes(),
            )
            || !session
                .dev_binding
                .as_deref()
                .is_some_and(|binding| constant_time_eq(binding.as_bytes(), expected.as_bytes()))
        {
            return None;
        }
    } else if session.dev_binding.is_some() {
        return None;
    }
    Some(session)
}

/// Bind developer sessions to the current credential pair, secret and exact guild.
/// Old cookies lacking the binding or issued before a credential rotation fail closed.
fn developer_session_binding(
    secret: &str,
    guild_id: &str,
    login: &tjarvis_config::DevLogin,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"tjarvis/v3/developer-session/v1");
    for value in [
        secret,
        guild_id,
        login.username.expose_secret(),
        login.password.expose_secret(),
    ] {
        hasher.update((value.len() as u64).to_be_bytes());
        hasher.update(value.as_bytes());
    }
    hex_lower(&hasher.finalize())
}

fn admin_return_to(query: &AdminQuery, page: tjarvis_ui::AdminPage) -> String {
    let path = if page == tjarvis_ui::AdminPage::Overview {
        "/admin".to_owned()
    } else {
        format!("/admin/{}", page.slug())
    };

    let mut params = url::form_urlencoded::Serializer::new(String::new());
    if let Some(guild_id) = query.guild_id.as_deref().filter(|value| !value.is_empty()) {
        params.append_pair("guild_id", guild_id);
    }
    if let Some(channel_id) = query
        .channel_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        params.append_pair("channel_id", channel_id);
    }
    let query = params.finish();
    if query.is_empty() {
        path
    } else {
        format!("{path}?{query}")
    }
}

fn signed_out_query(query: &AdminQuery) -> bool {
    query
        .signed_out
        .as_deref()
        .map(|value| {
            let value = value.trim();
            !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
        })
        .unwrap_or(false)
}

fn admin_login_url(guild_id: &str, return_to: &str) -> String {
    let mut params = url::form_urlencoded::Serializer::new(String::new());
    params.append_pair("guild_id", guild_id);
    params.append_pair("return_to", return_to);
    format!("/admin/auth/discord/start?{}", params.finish())
}

fn admin_login_error(
    state: &AppState,
    guild_id: Option<String>,
    message: &str,
) -> axum::response::Response {
    let guild_id = guild_id
        .or_else(|| state.config.discord.dev_guild_id.clone())
        .unwrap_or_else(|| "system".to_owned());
    let login_url = admin_login_url(&guild_id, "/admin");
    (
        StatusCode::UNAUTHORIZED,
        Html(tjarvis_ui::render_admin_login_page(
            tjarvis_ui::AdminLoginModel {
                instance_name: state.config.instance_name.clone(),
                guild_id,
                login_url,
                message: Some(message.to_owned()),
            },
        )),
    )
        .into_response()
}

fn sanitize_return_to(value: Option<&str>) -> String {
    let fallback = "/admin".to_owned();
    let Some(value) = value.map(str::trim).filter(|s| s.starts_with("/admin")) else {
        return fallback;
    };
    if value.contains('\\') {
        return fallback;
    }
    let Ok(url) = url::Url::parse(&format!("https://admin.invalid{value}")) else {
        return fallback;
    };
    let path = url.path();
    if (path != "/admin" && !path.starts_with("/admin/"))
        || matches!(path, "/admin/login" | "/admin/auth")
        || path.starts_with("/admin/login/")
        || path.starts_with("/admin/auth/")
    {
        return fallback;
    }
    url[url::Position::BeforePath..].to_owned()
}

fn discord_redirect_uri(config: &AppConfig, headers: &HeaderMap) -> String {
    format!(
        "{}/admin/auth/discord/callback",
        public_request_base_url(config, headers)
    )
}

async fn exchange_discord_oauth_code(
    state: &AppState,
    headers: &HeaderMap,
    code: &str,
) -> Result<DiscordOAuthTokenResponse> {
    let client_id = state
        .config
        .discord
        .application_id
        .as_deref()
        .context("DISCORD_APPLICATION_ID is not configured")?
        .to_owned();
    let client_secret = state
        .config
        .discord
        .client_secret
        .as_ref()
        .context("DISCORD_CLIENT_SECRET is not configured")?
        .expose_secret()
        .to_owned();
    let redirect_uri = discord_redirect_uri(&state.config, headers);
    let body = {
        let mut body = url::form_urlencoded::Serializer::new(String::new());
        body.append_pair("grant_type", "authorization_code");
        body.append_pair("code", code);
        body.append_pair("redirect_uri", &redirect_uri);
        body.finish()
    };

    let response = reqwest::Client::builder()
        .user_agent("tjarvis-v3-admin-oauth/0.1")
        .build()
        .context("failed to build Discord OAuth client")?
        .post(format!("{DISCORD_API_BASE}/oauth2/token"))
        .basic_auth(client_id, Some(client_secret))
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(body)
        .send()
        .await
        .context("failed to call Discord OAuth token endpoint")?;
    decode_discord_response(response, "Discord OAuth token endpoint").await
}

async fn fetch_discord_oauth_user(access_token: &str) -> Result<DiscordOAuthUserResponse> {
    let response = reqwest::Client::builder()
        .user_agent("tjarvis-v3-admin-oauth/0.1")
        .build()
        .context("failed to build Discord OAuth client")?
        .get(format!("{DISCORD_API_BASE}/users/@me"))
        .bearer_auth(access_token)
        .send()
        .await
        .context("failed to call Discord current user endpoint")?;
    decode_discord_response(response, "Discord current user endpoint").await
}

async fn fetch_discord_member_roles(
    state: &AppState,
    guild_id: &str,
    user_id: &str,
) -> Result<Vec<String>> {
    let client = tjarvis_discord::DiscordRestClient::from_config(&state.config)?;
    client.guild_member_roles(guild_id, user_id).await
}

async fn decode_discord_response<T>(response: reqwest::Response, label: &str) -> Result<T>
where
    T: serde::de::DeserializeOwned,
{
    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("{label} returned HTTP {status}");
    }
    response
        .json::<T>()
        .await
        .with_context(|| format!("failed to decode {label}"))
}

fn encode_signed_payload<T>(secret: &str, payload: &T) -> Result<String>
where
    T: Serialize,
{
    let payload_json =
        serde_json::to_vec(payload).context("failed to encode admin auth payload")?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);
    let signature = signed_payload_signature(secret, &payload_b64);
    Ok(format!("{payload_b64}.{signature}"))
}

fn decode_signed_payload<T>(secret: &str, value: &str) -> Option<T>
where
    T: serde::de::DeserializeOwned,
{
    let (payload_b64, signature) = value.split_once('.')?;
    let expected = signed_payload_signature(secret, payload_b64);
    if !constant_time_eq(expected.as_bytes(), signature.as_bytes()) {
        return None;
    }
    let payload = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    serde_json::from_slice(&payload).ok()
}

fn signed_payload_signature(secret: &str, payload_b64: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(b".");
    hasher.update(payload_b64.as_bytes());
    hex_lower(&hasher.finalize())
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in left.iter().zip(right.iter()) {
        diff |= left ^ right;
    }
    diff == 0
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    for cookie in cookies.split(';') {
        let (cookie_name, value) = cookie.trim().split_once('=')?;
        if cookie_name == name {
            return Some(value.to_owned());
        }
    }
    None
}

fn request_first_header_value<'a>(headers: &'a HeaderMap, names: &[&str]) -> Option<&'a str> {
    for name in names {
        if let Some(value) = headers.get(*name).and_then(|value| value.to_str().ok()) {
            let first = value
                .split(',')
                .next()
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())?;
            return Some(first);
        }
    }
    None
}

fn request_is_https(headers: &HeaderMap) -> bool {
    if let Some(proto) = request_first_header_value(
        headers,
        ["x-forwarded-proto", "x-forwarded-scheme"].as_ref(),
    ) {
        return proto.eq_ignore_ascii_case("https");
    }
    if let Some(ssl) = request_first_header_value(headers, ["front-end-https"].as_ref()) {
        return ssl.eq_ignore_ascii_case("on");
    }
    if let Some(secure) = request_first_header_value(headers, ["x-forwarded-ssl"].as_ref()) {
        return secure.eq_ignore_ascii_case("on");
    }
    false
}

fn public_request_base_url(config: &AppConfig, headers: &HeaderMap) -> String {
    if let Some(host) = request_first_header_value(headers, ["x-forwarded-host", "host"].as_ref()) {
        let scheme = if request_is_https(headers) {
            "https"
        } else {
            "http"
        };
        return format!("{scheme}://{host}");
    }
    config.public_base_url.trim_end_matches('/').to_owned()
}
fn build_cookie(
    config: &AppConfig,
    headers: &HeaderMap,
    name: &str,
    value: &str,
    max_age_seconds: u64,
    http_only: bool,
) -> String {
    let mut cookie = format!("{name}={value}; Path=/; SameSite=Lax; Max-Age={max_age_seconds}");
    if http_only {
        cookie.push_str("; HttpOnly");
    }
    if request_is_https(headers) || config.public_base_url.starts_with("https://") {
        cookie.push_str("; Secure");
    }
    cookie
}

fn clear_cookie(config: &AppConfig, headers: &HeaderMap, name: &str) -> String {
    let mut cookie = format!("{name}=; Path=/; SameSite=Lax; Max-Age=0");
    if request_is_https(headers) || config.public_base_url.starts_with("https://") {
        cookie.push_str("; Secure");
    }
    cookie
}

fn append_set_cookie(response: &mut axum::response::Response, cookie: &str) {
    if let Ok(value) = HeaderValue::from_str(cookie) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
}

fn is_discord_snowflake(value: &str) -> bool {
    let len = value.len();
    (5..=25).contains(&len) && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn authorize_admin_read(state: &AppState, headers: &HeaderMap) -> Option<axum::response::Response> {
    if admin_rbac_mode_enabled(state) {
        if read_admin_session(state, headers).is_some() {
            return None;
        }
        return Some(
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": "Discord admin session required",
                })),
            )
                .into_response(),
        );
    }

    if state.config.bind_addr.ip().is_loopback() && !headers.contains_key("x-forwarded-host") {
        None
    } else {
        authorize_write(state, headers)
    }
}

fn authorize_write(state: &AppState, headers: &HeaderMap) -> Option<axum::response::Response> {
    if admin_rbac_mode_enabled(state) {
        if read_admin_session(state, headers).is_some() {
            return None;
        }
        return Some(
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": "Discord admin session required",
                })),
            )
                .into_response(),
        );
    }

    let expected = state.config.admin_shared_secret.expose_secret();
    if expected.is_empty() || expected.starts_with("change_me") {
        return Some(
            (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error": "admin shared secret is not configured",
                })),
            )
                .into_response(),
        );
    }

    let provided = headers
        .get("x-tjarvis-admin-secret")
        .and_then(|value| value.to_str().ok());

    if provided.is_some_and(|value| constant_time_eq(value.as_bytes(), expected.as_bytes())) {
        None
    } else {
        Some(
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": "missing or invalid admin secret",
                })),
            )
                .into_response(),
        )
    }
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
#[path = "../../../tests/support/postgres.rs"]
mod postgres;
#[cfg(test)]
mod tests;
