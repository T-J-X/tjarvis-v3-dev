use chrono::{DateTime, Datelike, NaiveDate, Utc};
use leptos::prelude::*;
use serde_json::Value;
use tjarvis_core::Readiness;

pub const MODULE_KEY: &str = "ui";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminPage {
    Overview,
    Setup,
    Guide,
    Guilds,
    Channels,
    Modules,
    Translation,
    Events,
    Automod,
    Moderation,
    Onboarding,
    Commands,
    RolePanels,
    ReactionRoles,
    Tickets,
    Polls,
    Levels,
    Birthdays,
    Reputation,
    Webhooks,
    Logs,
    Doctor,
    Backups,
    Settings,
    Music,
}

impl AdminPage {
    pub const ALL: &'static [Self] = &[
        Self::Overview,
        Self::Setup,
        Self::Guide,
        Self::Guilds,
        Self::Channels,
        Self::Modules,
        Self::Translation,
        Self::Events,
        Self::Automod,
        Self::Moderation,
        Self::Onboarding,
        Self::Commands,
        Self::RolePanels,
        Self::ReactionRoles,
        Self::Tickets,
        Self::Polls,
        Self::Levels,
        Self::Birthdays,
        Self::Reputation,
        Self::Webhooks,
        Self::Logs,
        Self::Doctor,
        Self::Backups,
        Self::Settings,
        Self::Music,
    ];

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim_matches('/').to_ascii_lowercase().as_str() {
            "" | "overview" => Some(Self::Overview),
            "setup" => Some(Self::Setup),
            "guide" | "help" | "how-to" => Some(Self::Guide),
            "guilds" | "servers" => Some(Self::Guilds),
            "channels" | "discord-channels" => Some(Self::Channels),
            "modules" => Some(Self::Modules),
            "translation" => Some(Self::Translation),
            "events" => Some(Self::Events),
            "automod" => Some(Self::Automod),
            "moderation" => Some(Self::Moderation),
            "onboarding" => Some(Self::Onboarding),
            "commands" | "commands-aliases" => Some(Self::Commands),
            "role-panels" | "roles" => Some(Self::RolePanels),
            "reaction-roles" => Some(Self::ReactionRoles),
            "tickets" | "tickets-forms" => Some(Self::Tickets),
            "polls" | "polls-giveaways" => Some(Self::Polls),
            "levels" | "levels-xp" => Some(Self::Levels),
            "birthdays" => Some(Self::Birthdays),
            "reputation" | "economy" | "reputation-economy" => Some(Self::Reputation),
            "webhooks" => Some(Self::Webhooks),
            "logs" => Some(Self::Logs),
            "doctor" | "permissions-doctor" => Some(Self::Doctor),
            "backups" => Some(Self::Backups),
            "settings" => Some(Self::Settings),
            "music" => Some(Self::Music),
            _ => None,
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Setup => "setup",
            Self::Guide => "guide",
            Self::Guilds => "guilds",
            Self::Channels => "channels",
            Self::Modules => "modules",
            Self::Translation => "translation",
            Self::Events => "events",
            Self::Automod => "automod",
            Self::Moderation => "moderation",
            Self::Onboarding => "onboarding",
            Self::Commands => "commands",
            Self::RolePanels => "role-panels",
            Self::ReactionRoles => "reaction-roles",
            Self::Tickets => "tickets",
            Self::Polls => "polls",
            Self::Levels => "levels",
            Self::Birthdays => "birthdays",
            Self::Reputation => "reputation",
            Self::Webhooks => "webhooks",
            Self::Logs => "logs",
            Self::Doctor => "doctor",
            Self::Backups => "backups",
            Self::Settings => "settings",
            Self::Music => "music",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Overview => "Home",
            Self::Setup => "Access",
            Self::Guide => "Launch Guide",
            Self::Guilds => "Servers",
            Self::Channels => "Channels",
            Self::Modules => "Modules",
            Self::Translation => "Translation",
            Self::Events => "Events",
            Self::Automod => "AutoMod",
            Self::Moderation => "Cases",
            Self::Onboarding => "Onboarding",
            Self::Commands => "Commands",
            Self::RolePanels => "Role Panels",
            Self::ReactionRoles => "Reaction Roles",
            Self::Tickets => "Tickets",
            Self::Polls => "Polls + Giveaways",
            Self::Levels => "Levels",
            Self::Birthdays => "Birthdays",
            Self::Reputation => "Reputation",
            Self::Webhooks => "Webhooks",
            Self::Logs => "Activity",
            Self::Doctor => "Doctor",
            Self::Backups => "Backups",
            Self::Settings => "Settings",
            Self::Music => "Music",
        }
    }

    pub const fn module_key(self) -> Option<&'static str> {
        match self {
            Self::Guilds | Self::Channels => Some("discord"),
            Self::Guide => Some("ui"),
            Self::Translation => Some("translation"),
            Self::Events => Some("events"),
            Self::Automod => Some("automod"),
            Self::Moderation => Some("moderation"),
            Self::Onboarding => Some("onboarding"),
            Self::Commands => Some("commands"),
            Self::RolePanels | Self::ReactionRoles => Some("roles"),
            Self::Tickets => Some("tickets"),
            Self::Polls => Some("polls"),
            Self::Levels => Some("levels"),
            Self::Birthdays => Some("birthdays"),
            Self::Reputation => Some("reputation"),
            Self::Webhooks => Some("webhooks"),
            Self::Doctor => Some("doctor"),
            Self::Music => Some("music"),
            _ => None,
        }
    }

    pub const fn implemented(self) -> bool {
        matches!(
            self,
            Self::Overview
                | Self::Setup
                | Self::Guide
                | Self::Guilds
                | Self::Channels
                | Self::Modules
                | Self::Translation
                | Self::Events
                | Self::Automod
                | Self::Moderation
                | Self::Onboarding
                | Self::Commands
                | Self::RolePanels
                | Self::ReactionRoles
                | Self::Tickets
                | Self::Polls
                | Self::Levels
                | Self::Birthdays
                | Self::Reputation
                | Self::Webhooks
                | Self::Logs
                | Self::Doctor
                | Self::Backups
                | Self::Settings
                | Self::Music
        )
    }
}

#[derive(Debug, Clone)]
pub struct AdminUiModel {
    pub active_page: AdminPage,
    pub guild_id: String,
    pub selected_channel_id: Option<String>,
    pub status: AdminStatus,
    pub admin_rbac: AdminRbac,
    pub modules: Vec<AdminModule>,
    pub doctor: AdminDoctorReport,
    pub audit_events: Vec<AdminAuditEvent>,
    pub backups: AdminBackups,
    pub guilds: Vec<AdminDiscordGuild>,
    pub channels: Vec<AdminDiscordChannel>,
    pub roles: Vec<AdminDiscordRole>,
    pub webhook_count: usize,
    pub webhook_ready_count: usize,
    pub webhooks: Vec<AdminWebhook>,
    pub translation_route_count: usize,
    pub translation_group_count: usize,
    pub translation_mesh_issue_count: usize,
    pub translation_mesh_blocked_count: usize,
    pub translation_routes: Vec<AdminTranslationRoute>,
    pub translation_groups: Vec<AdminTranslationGroup>,
    pub event_sources: Vec<AdminEventSource>,
    pub event_series: Vec<AdminEventSeries>,
    pub events: Vec<AdminEventSummary>,
    pub scheduled_announcements: Vec<AdminScheduledAnnouncement>,
    pub event_reminders: Vec<AdminEventReminder>,
    pub welcome_rules: Vec<AdminOnboardingRule>,
    pub goodbye_rules: Vec<AdminOnboardingRule>,
    pub autorole_rules: Vec<AdminAutoroleRule>,
    pub autorole_assignments: Vec<AdminAutoroleAssignment>,
    pub role_panels: Vec<AdminRolePanel>,
    pub reaction_roles: Vec<AdminReactionRole>,
    pub reaction_role_assignments: Vec<AdminReactionRoleAssignment>,
}

#[derive(Debug, Clone)]
pub struct AdminLoginModel {
    pub instance_name: String,
    pub guild_id: String,
    pub login_url: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AdminRbac {
    pub role_ids: Vec<String>,
    pub owner_bypass: bool,
}

#[derive(Debug, Clone)]
pub struct AdminStatus {
    pub instance_name: String,
    pub environment: String,
    pub write_mode: String,
    pub bind_addr: String,
    pub admin_mode: String,
    pub database_ready: bool,
    pub discord_configured: bool,
    pub admin_private: bool,
    pub health_status: String,
    pub required_intents: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AdminModule {
    pub module_key: String,
    pub display_name: String,
    pub phase: String,
    pub enabled: bool,
    pub implemented: bool,
    pub readiness: Readiness,
    pub last_action_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AdminWebhook {
    pub id: String,
    pub guild_id: String,
    pub channel_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub discord_webhook_id: Option<String>,
    pub status: String,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AdminDoctorReport {
    pub overall: Readiness,
    pub checks: Vec<AdminDoctorCheck>,
}

#[derive(Debug, Clone)]
pub struct AdminDoctorCheck {
    pub key: String,
    pub status: Readiness,
    pub message: String,
    pub fix: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AdminAuditEvent {
    pub id: i64,
    pub guild_id: Option<String>,
    pub actor_user_id: Option<String>,
    pub module_key: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminDiscordGuild {
    pub guild_id: String,
    pub name: Option<String>,
    pub icon_hash: Option<String>,
    pub is_allowed: bool,
    pub channel_count: usize,
    pub ready_channel_count: usize,
    pub blocked_channel_count: usize,
    pub last_seen_at: DateTime<Utc>,
    pub last_synced_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct AdminDiscordChannel {
    pub guild_id: String,
    pub channel_id: String,
    pub parent_channel_id: Option<String>,
    pub name: Option<String>,
    pub kind: String,
    pub position: Option<i32>,
    pub nsfw: bool,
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
}

#[derive(Debug, Clone)]
pub struct AdminDiscordRole {
    pub role_id: String,
    pub name: Option<String>,
    pub position: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct AdminTranslationRoute {
    pub id: String,
    pub source_channel_id: String,
    pub target_channel_id: String,
    pub source_language: String,
    pub target_language: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminTranslationGroup {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub channels: Vec<AdminTranslationGroupChannel>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminTranslationGroupChannel {
    pub channel_id: String,
    pub language: String,
}

#[derive(Debug, Clone)]
pub struct AdminEventSource {
    pub id: String,
    pub source_kind: String,
    pub name: String,
    pub config: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminEventSummary {
    pub event_id: String,
    pub instance_id: String,
    pub event_source_id: Option<String>,
    pub title: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub instance_status: String,
}

#[derive(Debug, Clone)]
pub struct AdminEventSeries {
    pub id: String,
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
    pub job_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminScheduledAnnouncement {
    pub id: String,
    pub guild_id: String,
    pub channel_id: String,
    pub content: Value,
    pub scheduled_for: DateTime<Utc>,
    pub status: String,
    pub job_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminEventReminder {
    pub id: String,
    pub event_instance_id: String,
    pub event_id: String,
    pub guild_id: String,
    pub title: String,
    pub channel_id: Option<String>,
    pub content: Value,
    pub webhook_delivery_id: Option<String>,
    pub message_id: Option<String>,
    pub job_id: Option<String>,
    pub remind_at: DateTime<Utc>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminOnboardingRule {
    pub id: String,
    pub channel_id: String,
    pub enabled: bool,
    pub template: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminAutoroleRule {
    pub id: String,
    pub role_id: String,
    pub enabled: bool,
    pub config: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminAutoroleAssignment {
    pub id: String,
    pub autorole_rule_id: Option<String>,
    pub user_id: String,
    pub role_id: String,
    pub status: String,
    pub dry_run: bool,
    pub job_id: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminReactionRole {
    pub id: String,
    pub channel_id: String,
    pub message_id: String,
    pub role_id: String,
    pub emoji: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminRolePanel {
    pub id: String,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
    pub title: String,
    pub enabled: bool,
    pub option_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminReactionRoleAssignment {
    pub id: String,
    pub reaction_role_id: Option<String>,
    pub channel_id: String,
    pub message_id: String,
    pub user_id: String,
    pub role_id: String,
    pub emoji: String,
    pub action: String,
    pub status: String,
    pub dry_run: bool,
    pub job_id: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AdminBackups {
    pub backup_dir: String,
    pub retention_days: i64,
    pub latest: Option<AdminBackupItem>,
    pub items: Vec<AdminBackupItem>,
}

#[derive(Debug, Clone)]
pub struct AdminBackupItem {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_at: Option<DateTime<Utc>>,
    pub age_seconds: Option<i64>,
    pub verification_status: String,
}

pub fn render_admin_page(model: AdminUiModel) -> String {
    let page_title = format!("{} - TJARVIS V3", model.active_page.title());
    let nav = render_nav(model.active_page, &model.guild_id);
    let active_icon = nav_icon(model.active_page);
    let page_description = page_description(model.active_page);
    let status_cards = render_status_cards(&model);
    let module_banner = render_module_banner(&model);
    let body = render_page_body(&model);
    let footer = render_footer();
    let auth_action = if model.status.admin_mode == "discord_rbac" {
        format!(
            r#"<a class="session-action" href="/admin/auth/logout?guild_id={}" data-tj-logout>Sign out</a>"#,
            escape_html(&model.guild_id)
        )
    } else {
        String::new()
    };
    let admin_mode = model.status.admin_mode.clone();
    let write_mode = model.status.write_mode.clone();
    let guild_id = model.guild_id.clone();
    let overview_href = format!("/admin?guild_id={}", escape_html(&model.guild_id));
    let account_menu = render_account_menu(&model.guild_id, &auth_action);
    let mobile_appbar = render_mobile_appbar(&model, &account_menu);
    let mobile_drawer = render_mobile_drawer(&model, &nav);
    let mobile_bottom_nav = render_mobile_bottom_nav(model.active_page, &model.guild_id);

    let rendered = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" href="data:,"/>
                <title>{page_title.clone()}</title>
                <style>{ADMIN_CSS}</style>
                <script>{ADMIN_JS}</script>
            </head>
            <body data-tj-auth-mode=admin_mode data-tj-guild-id=guild_id data-tj-write-mode=write_mode>
                <div inner_html=mobile_appbar.clone()></div>
                <div inner_html=mobile_drawer.clone()></div>
                <div class="shell">
                    <aside class="sidebar">
                        <a class="brand" href=overview_href aria-label="TJARVIS overview">
                            <span class="brand-logo" aria-hidden="true">
                                <span class="brand-logo__core">
                                    <span class="brand-logo__orbit">
                                        <span class="brand-logo__comet">
                                            <span class="brand-logo__comet-tail"></span>
                                        </span>
                                    </span>
                                    <span class="brand-logo__orbit brand-logo__orbit--slow"></span>
                                    <span class="brand-logo__glyph">"TJ"</span>
                                </span>
                                <span class="brand-logo__word">"TJARVIS"</span>
                                <span class="brand-logo__version">"V3"</span>
                            </span>
                            <span class="brand-caption">"Owner command center"</span>
                        </a>
                        <div class="desktop-nav" data-tj-nav-scope="true">
                            <label class="nav-search">
                                <span>"Find module"</span>
                                <input data-tj-nav-filter type="search" placeholder="Search dashboard"/>
                            </label>
                            <nav inner_html=nav.clone()></nav>
                        </div>
                    </aside>
                    <main class="main">
                        <header class="topbar">
                            <div class="topbar-title">
                                <span class="topbar-icon" inner_html=active_icon.clone()></span>
                                <div>
                                    <p class="micro">"Server Console"</p>
                                    <h1>{model.active_page.title()}</h1>
                                    <p class="page-desc">{page_description}</p>
                                </div>
                            </div>
                            <div class="top-status">
                                <span class=status_class(model.status.database_ready)>"DB"</span>
                                <span class=status_class(model.status.discord_configured)>"Discord"</span>
                                <span class=write_mode_class(&model.status.write_mode)>{model.status.write_mode.clone()}</span>
                                <span inner_html=account_menu.clone()></span>
                            </div>
                        </header>
                        <section inner_html=status_cards.clone()></section>
                        <section inner_html=module_banner.clone()></section>
                        <section inner_html=body.clone()></section>
                        <section inner_html=footer.clone()></section>
                    </main>
                </div>
                <div inner_html=mobile_bottom_nav.clone()></div>
                <div id="tj-toast-stack" class="toast-stack" aria-live="polite" aria-atomic="true"></div>
            </body>
        </html>
    }
    .to_html();

    format!("<!doctype html>{rendered}")
}

pub fn render_admin_login_page(model: AdminLoginModel) -> String {
    let page_title = "Discord login - TJARVIS V3".to_owned();
    let message = model
        .message
        .as_deref()
        .map(|message| {
            let signed_out = message
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("signed out");
            let title = if signed_out {
                "Signed out"
            } else {
                "Login paused"
            };
            let class_name = if signed_out {
                "login-alert success"
            } else {
                "login-alert"
            };
            format!(
                r#"<div class="{class_name}"><strong>{title}</strong><span>{}</span></div>"#,
                escape_html(message)
            )
        })
        .unwrap_or_default();
    let guild = model.guild_id.clone();
    let login_url = model.login_url.clone();
    let instance = model.instance_name.clone();
    let footer = render_footer();

    let rendered = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" href="data:,"/>
                <title>{page_title.clone()}</title>
                <style>{ADMIN_CSS}</style>
            </head>
            <body data-tj-auth-mode="discord_rbac">
                <main class="login-shell">
                    <section class="login-panel">
                        <span class="brand-logo login-logo" aria-hidden="true">
                            <span class="brand-logo__core">
                                <span class="brand-logo__orbit">
                                    <span class="brand-logo__comet">
                                        <span class="brand-logo__comet-tail"></span>
                                    </span>
                                </span>
                                <span class="brand-logo__orbit brand-logo__orbit--slow"></span>
                                <span class="brand-logo__glyph">"TJ"</span>
                            </span>
                            <span class="brand-logo__word">"TJARVIS"</span>
                            <span class="brand-logo__version">"V3"</span>
                        </span>
                        <div class="login-copy">
                            <p class="micro">"Discord RBAC"</p>
                            <h1>"Owner console login"</h1>
                            <p>
                                "Use Discord to unlock the V3 admin panel. Access is granted to the configured owner or the active server roles selected in RBAC."
                            </p>
                        </div>
                        <div inner_html=message></div>
                        <dl class="login-meta">
                            <div><dt>"Instance"</dt><dd>{instance}</dd></div>
                            <div><dt>"Guild"</dt><dd>{guild}</dd></div>
                        </dl>
                        <a class="discord-login-button" href=login_url>
                            <span class="discord-mark" aria-hidden="true">
                                <svg viewBox="0 0 24 24" aria-hidden="true">
                                    <path d="M19.5 5.4A17.2 17.2 0 0 0 15.2 4l-.2.4c1.5.4 2.2 1 2.2 1a14 14 0 0 0-10.4 0s.7-.6 2.2-1L8.8 4a17.2 17.2 0 0 0-4.3 1.4C1.8 9.5 1.1 13.5 1.5 17.5A17.5 17.5 0 0 0 6.8 20s.6-.8 1.1-1.5c-2.1-.6-2.9-2-2.9-2s.2.1.5.3c0 0 0 0 .1.1.1 0 .2.1.3.2.6.3 1.2.5 1.8.7 1 .3 2.1.5 3.3.5 1.2 0 2.3-.2 3.3-.5.6-.2 1.2-.4 1.8-.7.1-.1.2-.1.3-.2.1 0 .1 0 .1-.1.3-.2.5-.3.5-.3s-.8 1.4-2.9 2c.5.7 1.1 1.5 1.1 1.5a17.5 17.5 0 0 0 5.3-2.5c.5-4.7-.8-8.7-3.1-12.1ZM8.4 15.1c-1 0-1.9-.9-1.9-2s.8-2 1.9-2c1 0 1.9.9 1.9 2s-.9 2-1.9 2Zm7.2 0c-1 0-1.9-.9-1.9-2s.8-2 1.9-2c1 0 1.9.9 1.9 2s-.8 2-1.9 2Z"></path>
                                </svg>
                            </span>
                            <span>"Continue with Discord"</span>
                        </a>
                    </section>
                    <div inner_html=footer></div>
                </main>
            </body>
        </html>
    }
    .to_html();

    format!("<!doctype html>{rendered}")
}

pub fn render_privacy_page() -> String {
    render_legal_page(
        "Privacy Policy",
        "Privacy",
        r#"
        <section class="legal-section">
          <h2>No tracking or resale</h2>
          <p>TJARVIS is built to run as a server-owner controlled Discord administration system. It does not use advertising trackers, behavioural analytics, resale datasets, third-party marketing pixels, or cross-site profiling.</p>
          <p>The public admin pages do not collect marketing data. Discord OAuth is used only to verify who is allowed into the private owner console.</p>
        </section>
        <section class="legal-section">
          <h2>Operational data only</h2>
          <p>TJARVIS stores only the operational records needed for enabled server features, such as Discord guild ids, channel ids, role ids, admin user ids, webhook records, module settings, audit events, scheduled jobs, and delivery metadata.</p>
          <p>Message content is processed only when a server owner enables a feature that needs it, such as translation, moderation tests, welcome messages, event posts, or command previews. No personal data is sold.</p>
        </section>
        <section class="legal-section">
          <h2>Retention and control</h2>
          <p>Data is retained only for operation, troubleshooting, auditability, and backups controlled by the server owner. The owner can remove the bot, disable modules, rotate credentials, delete webhooks, and purge operational records from the deployment database.</p>
          <p>Session cookies are private admin cookies used for login state only. They are not advertising cookies.</p>
        </section>
        "#,
    )
}

pub fn render_gdpr_page() -> String {
    render_legal_page(
        "GDPR and Data Rights",
        "GDPR",
        r#"
        <section class="legal-section">
          <h2>Controller and purpose</h2>
          <p>TJX provides TJARVIS as a self-hosted Discord server tool. The server owner controls which guild features are enabled and which Discord channels, roles, messages, and automation rules are processed.</p>
          <p>The lawful basis is the server owner&apos;s legitimate interest in operating, securing, moderating, and administering their Discord community. TJARVIS does not collect data for advertising, profiling, or resale.</p>
        </section>
        <section class="legal-section">
          <h2>Rights</h2>
          <p>People may request access, correction, deletion, restriction, or export of their operational data from the server owner. Requests should identify the Discord account and server involved so the owner can locate the relevant records.</p>
          <p>Where data must be retained for security, audit logs, backup integrity, or abuse prevention, deletion may be limited to what is technically and legally appropriate.</p>
        </section>
        <section class="legal-section">
          <h2>Processors</h2>
          <p>Discord provides the platform data used by the bot. Optional translation or infrastructure services are used only when configured by the server owner. TJARVIS does not add external advertising, profiling, analytics, or tracking processors.</p>
        </section>
        "#,
    )
}

fn render_legal_page(title: &str, eyebrow: &str, body: &str) -> String {
    let page_title = format!("{title} - TJARVIS");
    let footer = render_footer();
    let year = Utc::now().year();
    let rendered = format!(
        r#"
        <html lang="en">
          <head>
            <meta charset="utf-8"/>
            <meta name="viewport" content="width=device-width, initial-scale=1"/>
            <link rel="icon" href="data:,"/>
            <title>{page_title}</title>
            <style>{style}</style>
          </head>
          <body>
            <main class="legal-shell">
              <article class="legal-panel">
                <a class="brand legal-brand" href="/admin" aria-label="TJARVIS admin">
                  <span class="brand-logo" aria-hidden="true">
                    <span class="brand-logo__core">
                      <span class="brand-logo__orbit">
                        <span class="brand-logo__comet">
                          <span class="brand-logo__comet-tail"></span>
                        </span>
                      </span>
                      <span class="brand-logo__orbit brand-logo__orbit--slow"></span>
                      <span class="brand-logo__glyph">TJ</span>
                    </span>
                    <span class="brand-logo__word">TJARVIS</span>
                    <span class="brand-logo__version">V3</span>
                  </span>
                </a>
                <p class="micro">{eyebrow}</p>
                <h1>{title}</h1>
                <p class="legal-updated">Effective {year}</p>
                {body}
              </article>
              {footer}
            </main>
          </body>
        </html>
        "#,
        page_title = escape_html(&page_title),
        style = ADMIN_CSS,
        eyebrow = escape_html(eyebrow),
        title = escape_html(title),
        year = year,
        body = body,
        footer = footer,
    );

    format!("<!doctype html>{rendered}")
}

fn render_footer() -> String {
    let year = Utc::now().year();
    format!(
        r#"
        <footer class="app-footer">
          <span>Created by TJX © {year}</span>
          <nav aria-label="Legal">
            <a href="/legal/privacy">Privacy</a>
            <a href="/legal/gdpr">GDPR</a>
          </nav>
        </footer>
        "#,
        year = year
    )
}

fn page_description(page: AdminPage) -> &'static str {
    match page {
        AdminPage::Overview => {
            "Your next safe action, today’s work, health, and activity in one place."
        }
        AdminPage::Setup => {
            "Discord login, trusted roles, owner bypass, and write access controls."
        }
        AdminPage::Guide => "A practical launch path for taking TJARVIS from test mode to live.",
        AdminPage::Guilds => "Cached Discord server context and active server selection.",
        AdminPage::Channels => "Channel sync, webhook posture, and permission readiness.",
        AdminPage::Modules => {
            "Turn features on, inspect readiness, and jump into each control surface."
        }
        AdminPage::Translation => {
            "Translation Mesh routes, groups, provider checks, and delivery health."
        }
        AdminPage::Events => "Calendar workflows, recurring posts, previews, and reminders.",
        AdminPage::Automod => "Rule evaluation, test mode safety, and escalation planning.",
        AdminPage::Moderation => "Cases, actions, and audit-first moderation workflows.",
        AdminPage::Onboarding => {
            "Arrival, departure, and autorole workflows with Discord previews."
        }
        AdminPage::Commands => "Custom replies, aliases, tests, and permission gates.",
        AdminPage::RolePanels => "Self-serve role panels backed by synced Discord roles.",
        AdminPage::ReactionRoles => "Reaction role bindings and repairable role automation.",
        AdminPage::Tickets => "Ticket categories, forms, intake previews, and staff workflows.",
        AdminPage::Polls => {
            "Poll and giveaway lifecycle controls with live-gated Discord delivery."
        }
        AdminPage::Levels => "XP settings, rewards, leaderboards, and level role controls.",
        AdminPage::Birthdays => "Birthday profiles, privacy, previews, and announcement controls.",
        AdminPage::Reputation => "Reputation and economy records for community operations.",
        AdminPage::Webhooks => "Webhook registry, checks, test mode tests, and delivery logs.",
        AdminPage::Logs => "Audit timeline for admin and worker actions.",
        AdminPage::Doctor => "Permission and readiness checks before live Discord writes.",
        AdminPage::Backups => "Backup files, verification state, and restore posture.",
        AdminPage::Settings => "Runtime settings, OAuth callback, legal links, and operations.",
        AdminPage::Music => "Music queue records and scoped live playback status.",
    }
}

fn render_account_menu(guild_id: &str, auth_action: &str) -> String {
    let guild = escape_html(guild_id);
    let account_icon = ui_icon("user");
    let logout = if auth_action.is_empty() {
        String::new()
    } else {
        format!(r#"<li>{auth_action}</li>"#)
    };
    format!(
        r#"
        <details class="account-menu">
          <summary aria-label="Open account and actions menu"><span class="account-menu__icon">{account_icon}</span><span class="account-menu__label">Actions</span></summary>
          <ul>
            <li><a href="/admin/doctor?guild_id={guild}">Run Doctor</a></li>
            <li><a href="/admin/backups?guild_id={guild}">Backups</a></li>
            <li><a href="/legal/privacy">Privacy</a></li>
            <li><a href="/legal/gdpr">GDPR</a></li>
            {logout}
          </ul>
        </details>
        "#
    )
}

fn ui_icon(name: &str) -> String {
    let path = match name {
        "menu" => "M4 6h16M4 12h16M4 18h16",
        "x" => "M6 6l12 12M18 6 6 18",
        "user" => "M20 21a8 8 0 0 0-16 0M12 13a5 5 0 1 0 0-10 5 5 0 0 0 0 10Z",
        _ => "M12 5v14M5 12h14",
    };
    format!(
        r#"<svg class="ui-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="{path}"/></svg>"#,
        path = path
    )
}

fn render_mobile_appbar(model: &AdminUiModel, account_menu: &str) -> String {
    let guild_label = model
        .guilds
        .iter()
        .find(|guild| guild.guild_id == model.guild_id)
        .and_then(|guild| guild.name.as_deref())
        .unwrap_or("Test Guild");
    let readiness = if model.status.database_ready && model.status.discord_configured {
        "Ready"
    } else {
        "Needs attention"
    };
    let readiness_class = if readiness == "Ready" {
        "ready"
    } else {
        "attention"
    };
    let menu_icon = ui_icon("menu");
    format!(
        r#"
        <header class="mobile-appbar">
          <a class="mobile-brand" href="/admin?guild_id={guild}" aria-label="TJARVIS overview">
            <span class="mobile-brand-mark">TJ</span>
            <span>TJARVIS</span>
          </a>
          <span class="mobile-guild-chip {readiness_class}" aria-label="Guild readiness: {readiness}; {guild_label}"><strong>{readiness}</strong><span>{guild_label}</span></span>
          <button class="mobile-icon-button mobile-icon-button--square" type="button" data-tj-drawer-open aria-label="Open modules" title="Open modules">{menu_icon}<span class="sr-only">Open modules</span></button>
          {account_menu}
        </header>
        "#,
        guild = escape_html(&model.guild_id),
        readiness = escape_html(readiness),
        readiness_class = readiness_class,
        guild_label = escape_html(guild_label),
        menu_icon = menu_icon,
        account_menu = account_menu,
    )
}

fn render_mobile_drawer(_model: &AdminUiModel, nav: &str) -> String {
    let close_icon = ui_icon("x");
    format!(
        r#"
        <aside class="mobile-drawer" data-tj-mobile-drawer role="dialog" aria-modal="true" aria-label="Module drawer" aria-hidden="true">
          <button class="mobile-drawer__backdrop" type="button" data-tj-drawer-close aria-label="Close modules"></button>
          <section class="mobile-drawer__panel" data-tj-nav-scope tabindex="-1">
            <div class="mobile-drawer__head">
              <div>
                <strong>Modules</strong>
                <span>{module_count} surfaces, searchable</span>
              </div>
              <button class="mobile-icon-button mobile-icon-button--square" type="button" data-tj-drawer-close aria-label="Close modules" title="Close modules">{close_icon}<span class="sr-only">Close modules</span></button>
            </div>
            <label class="nav-search">
              <span>Search modules</span>
              <input data-tj-nav-filter type="search" placeholder="Translation, tickets, polls"/>
            </label>
            <nav>{nav}</nav>
          </section>
        </aside>
        "#,
        module_count = AdminPage::ALL.len(),
        close_icon = close_icon,
        nav = nav,
    )
}

fn render_mobile_bottom_nav(active: AdminPage, guild_id: &str) -> String {
    let guild = escape_html(guild_id);
    let items = [
        (AdminPage::Overview, "Home", "link"),
        (AdminPage::Modules, "Modules", "drawer"),
        (AdminPage::Translation, "Automate", "link"),
        (AdminPage::Logs, "Activity", "link"),
        (AdminPage::Settings, "Settings", "link"),
    ];
    let html = items
        .iter()
        .map(|(page, label, kind)| {
            let active_class = if *page == active
                || (*page == AdminPage::Translation
                    && matches!(
                        active,
                        AdminPage::Translation
                            | AdminPage::Events
                            | AdminPage::Onboarding
                            | AdminPage::Automod
                            | AdminPage::Moderation
                    ))
                || (*page == AdminPage::Logs
                    && matches!(active, AdminPage::Logs | AdminPage::Doctor | AdminPage::Backups))
            {
                " active"
            } else {
                ""
            };
            if *kind == "drawer" {
                format!(
                    r#"<button class="mobile-bottom-item{active_class}" type="button" data-tj-drawer-open aria-label="Open module drawer"><span class="mobile-bottom-icon">{icon}</span><strong>{label}</strong></button>"#,
                    active_class = active_class,
                    icon = nav_icon(*page),
                    label = escape_html(label),
                )
            } else {
                format!(
                    r#"<a class="mobile-bottom-item{active_class}" href="/admin/{slug}?guild_id={guild}"><span class="mobile-bottom-icon">{icon}</span><strong>{label}</strong></a>"#,
                    active_class = active_class,
                    slug = page.slug(),
                    guild = guild,
                    icon = nav_icon(*page),
                    label = escape_html(label),
                )
            }
        })
        .collect::<String>();
    format!(r#"<nav class="mobile-bottom-nav" aria-label="Primary mobile navigation">{html}</nav>"#)
}

fn render_nav(active: AdminPage, guild_id: &str) -> String {
    let groups = [
        (
            "Start Here",
            &[AdminPage::Overview, AdminPage::Guide, AdminPage::Setup][..],
        ),
        (
            "Daily Ops",
            &[
                AdminPage::Channels,
                AdminPage::Modules,
                AdminPage::Doctor,
                AdminPage::Logs,
            ][..],
        ),
        (
            "Automation",
            &[
                AdminPage::Translation,
                AdminPage::Events,
                AdminPage::Onboarding,
                AdminPage::Automod,
                AdminPage::Moderation,
            ][..],
        ),
        (
            "Community",
            &[
                AdminPage::RolePanels,
                AdminPage::ReactionRoles,
                AdminPage::Tickets,
                AdminPage::Polls,
                AdminPage::Levels,
                AdminPage::Birthdays,
                AdminPage::Reputation,
                AdminPage::Commands,
                AdminPage::Music,
            ][..],
        ),
        (
            "System",
            &[
                AdminPage::Guilds,
                AdminPage::Webhooks,
                AdminPage::Backups,
                AdminPage::Settings,
            ][..],
        ),
    ];

    groups
        .iter()
        .map(|(label, pages)| {
            let items = pages
                .iter()
                .map(|page| render_nav_item(*page, active, guild_id))
                .collect::<String>();
            format!(
                r#"<section class="nav-group"><h2>{label}</h2>{items}</section>"#,
                label = escape_html(label),
                items = items,
            )
        })
        .collect::<String>()
}

fn render_nav_item(page: AdminPage, active: AdminPage, guild_id: &str) -> String {
    let active_class = if page == active { " active" } else { "" };
    let locked = if page.implemented() { "" } else { " locked" };
    format!(
        r#"<a class="nav-item{active_class}{locked}" href="/admin/{slug}?guild_id={guild_id}" data-nav-label="{filter}"><span class="nav-icon">{icon}</span><span class="nav-label">{title}</span>{state}</a>"#,
        slug = page.slug(),
        guild_id = escape_html(guild_id),
        filter = escape_html(&format!("{} {}", page.title(), page.slug())),
        icon = nav_icon(page),
        title = escape_html(page.title()),
        state = if page.implemented() {
            String::new()
        } else {
            r#"<em>locked</em>"#.to_owned()
        }
    )
}

fn nav_icon(page: AdminPage) -> String {
    let path = match page {
        AdminPage::Overview => "M3 13h8V3H3v10Zm10 8h8V3h-8v18ZM3 21h8v-6H3v6Z",
        AdminPage::Setup => "M12 15.5A3.5 3.5 0 1 0 12 8a3.5 3.5 0 0 0 0 7.5Zm0 5.5 2-3 3.6.8.8-3.6 3-2-3-2 .8-3.6-3.6.8-2-3-2 3-3.6-.8-.8 3.6-3 2 3 2-.8 3.6 3.6-.8 2 3Z",
        AdminPage::Guide => "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 0-3 0V4Zm3 3h7M8 11h7M8 15h5",
        AdminPage::Guilds => "M4 7h16M4 12h16M4 17h16M7 4v16M17 4v16",
        AdminPage::Channels => "M4 9h16M4 15h16M8 5 6 19M18 5l-2 14",
        AdminPage::Modules => "M5 5h6v6H5V5Zm8 0h6v6h-6V5ZM5 13h6v6H5v-6Zm8 0h6v6h-6v-6Z",
        AdminPage::Translation => "M4 5h9M9 5c0 5-2 8-5 10M6 9c2 3 4 5 7 6M14 19l4-9 4 9M16 15h4",
        AdminPage::Events => "M7 3v4M17 3v4M4 8h16M6 5h12a2 2 0 0 1 2 2v12H4V7a2 2 0 0 1 2-2Zm3 7h3v3H9v-3Z",
        AdminPage::Automod => "M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6l-8-3Zm-3 9 2 2 4-5",
        AdminPage::Moderation => "M5 19h14M7 16l6-6M9 4l11 11M4 9l6-6",
        AdminPage::Onboarding => "M16 11a4 4 0 1 0-8 0M4 21a8 8 0 0 1 16 0M19 8v6M22 11h-6",
        AdminPage::Commands => "M4 7h16M4 12h10M4 17h16M17 10l3 2-3 2",
        AdminPage::RolePanels => "M5 7h14M5 12h14M5 17h14M8 4v16",
        AdminPage::ReactionRoles => "M7 8h.01M17 8h.01M8 15c2.5 2 5.5 2 8 0M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z",
        AdminPage::Tickets => "M4 7a2 2 0 0 1 2-2h12v4a2 2 0 0 0 0 4v4H6a2 2 0 0 1-2-2v-2a2 2 0 0 0 0-4V7Z",
        AdminPage::Polls => "M5 19V9M12 19V5M19 19v-8",
        AdminPage::Levels => "M4 17h16M6 17l3-8 3 5 3-9 3 12",
        AdminPage::Birthdays => "M4 21h16M6 21v-8h12v8M8 13V9M16 13V9M8 5h.01M16 5h.01M12 5h.01",
        AdminPage::Reputation => "M12 3l3 6 6 .8-4.5 4.3 1.1 6.1L12 17l-5.6 3.2 1.1-6.1L3 9.8 9 9l3-6Z",
        AdminPage::Webhooks => "M7 7a4 4 0 0 1 6 3M17 17a4 4 0 0 1-6-3M8 16l8-8M5 11a4 4 0 0 0 4 6M19 13a4 4 0 0 0-4-6",
        AdminPage::Logs => "M6 4h12v16H6V4Zm3 5h6M9 13h6M9 17h4",
        AdminPage::Doctor => "M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6l-8-3Zm0 5v4M12 16h.01",
        AdminPage::Backups => "M4 7h16v12H4V7Zm3-3h10l3 3H4l3-3Zm5 6v6M9 13l3 3 3-3",
        AdminPage::Settings => "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm0 6 2-3 3.5.7.8-3.4 2.7-2-2.7-2 .8-3.4-3.5.7-2-3-2 3-3.5-.7-.8 3.4-2.7 2 2.7 2-.8 3.4 3.5-.7 2 3Z",
        AdminPage::Music => "M9 18V5l10-2v13M9 18a3 3 0 1 1-2-2.8M19 16a3 3 0 1 1-2-2.8",
    };
    format!(
        r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="{path}"/></svg>"#,
        path = path
    )
}

fn render_status_cards(model: &AdminUiModel) -> String {
    let discord = if model.status.discord_configured {
        "configured"
    } else {
        "missing config"
    };
    let private = if model.status.admin_mode == "discord_rbac" {
        "Discord RBAC"
    } else if model.status.admin_private {
        "private bind"
    } else {
        "guarded"
    };
    let database = if model.status.database_ready {
        "ready"
    } else {
        "blocked"
    };
    format!(
        r#"
        <div class="status-grid">
          <article class="metric"><span>Instance</span><strong>{instance}</strong><small>{env}</small></article>
          <article class="metric"><span>Write Mode</span><strong>{write_mode}</strong><small>Discord writes gated</small></article>
          <article class="metric"><span>Database</span><strong>{database}</strong><small>{bind}</small></article>
          <article class="metric"><span>Discord</span><strong>{discord}</strong><small>{intents} intents</small></article>
          <article class="metric"><span>Admin</span><strong>{private}</strong><small>{health} · {admin_mode}</small></article>
        </div>
        "#,
        instance = escape_html(&model.status.instance_name),
        env = escape_html(&model.status.environment),
        write_mode = escape_html(&model.status.write_mode),
        database = database,
        bind = escape_html(&model.status.bind_addr),
        discord = discord,
        intents = model.status.required_intents.len(),
        private = private,
        health = escape_html(&model.status.health_status),
        admin_mode = escape_html(&model.status.admin_mode),
    )
}

fn render_module_banner(model: &AdminUiModel) -> String {
    let module = model
        .active_page
        .module_key()
        .and_then(|key| model.modules.iter().find(|module| module.module_key == key));

    if let Some(module) = module {
        format!(
            r#"
            <div class="module-band">
              <div><span class="micro">Module</span><strong>{name}</strong></div>
              <dl>
                <div><dt>Enabled</dt><dd>{enabled}</dd></div>
                <div><dt>Readiness</dt><dd class="{readiness_class}">{readiness}</dd></div>
                <div><dt>Last Action</dt><dd>{last_action}</dd></div>
                <div><dt>Last Error</dt><dd>{last_error}</dd></div>
                <div><dt>Permissions</dt><dd class="{doctor_class}">{doctor}</dd></div>
                <div><dt>Database</dt><dd>{database}</dd></div>
              </dl>
            </div>
            "#,
            name = escape_html(&module.display_name),
            enabled = if module.enabled {
                "enabled"
            } else {
                "disabled"
            },
            readiness_class = readiness_class(module.readiness),
            readiness = readiness_text(module.readiness),
            last_action = fmt_time(module.last_action_at),
            last_error = escape_html(module.last_error.as_deref().unwrap_or("none")),
            doctor_class = readiness_class(model.doctor.overall),
            doctor = readiness_text(model.doctor.overall),
            database = if model.status.database_ready {
                "ready"
            } else {
                "blocked"
            },
        )
    } else {
        format!(
            r#"
            <div class="module-band">
              <div><span class="micro">Scope</span><strong>Platform</strong></div>
              <dl>
                <div><dt>Guild</dt><dd>{guild}</dd></div>
                <div><dt>Readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
                <div><dt>Database</dt><dd>{database}</dd></div>
                <div><dt>Webhook Readiness</dt><dd>{ready}/{total} ready</dd></div>
              </dl>
            </div>
            "#,
            guild = escape_html(&model.guild_id),
            doctor_class = readiness_class(model.doctor.overall),
            doctor = readiness_text(model.doctor.overall),
            database = if model.status.database_ready {
                "ready"
            } else {
                "blocked"
            },
            ready = model.webhook_ready_count,
            total = model.webhook_count,
        )
    }
}

fn render_page_body(model: &AdminUiModel) -> String {
    match model.active_page {
        AdminPage::Overview => render_overview(model),
        AdminPage::Setup => render_setup(model),
        AdminPage::Guide => render_guide(model),
        AdminPage::Guilds => render_guilds(model),
        AdminPage::Channels => render_channels(model),
        AdminPage::Modules => render_modules(model),
        AdminPage::Doctor => render_doctor(model),
        AdminPage::Webhooks => render_webhooks(model),
        AdminPage::Translation => render_translation(model),
        AdminPage::Events => render_events(model),
        AdminPage::Onboarding => render_onboarding(model),
        AdminPage::Automod => render_automod(model),
        AdminPage::Moderation => render_moderation(model),
        AdminPage::Commands => render_commands(model),
        AdminPage::RolePanels => render_role_panels_page(model),
        AdminPage::ReactionRoles => render_reaction_roles_page(model),
        AdminPage::Tickets => render_tickets(model),
        AdminPage::Polls => render_polls(model),
        AdminPage::Levels => render_levels(model),
        AdminPage::Birthdays => render_birthdays(model),
        AdminPage::Reputation => render_reputation(model),
        AdminPage::Music => render_music(model),
        AdminPage::Logs => render_logs(model),
        AdminPage::Backups => render_backups(model),
        AdminPage::Settings => render_settings(model),
    }
}

fn render_guilds(model: &AdminUiModel) -> String {
    let visible_guilds = model
        .guilds
        .iter()
        .filter(|guild| is_discord_snowflake_like(&guild.guild_id))
        .collect::<Vec<_>>();
    let ready_channels = visible_guilds
        .iter()
        .map(|guild| guild.ready_channel_count)
        .sum::<usize>();
    let blocked_channels = visible_guilds
        .iter()
        .map(|guild| guild.blocked_channel_count)
        .sum::<usize>();
    let channel_count = visible_guilds
        .iter()
        .map(|guild| guild.channel_count)
        .sum::<usize>();

    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Cached Guilds</h2><span>{guild_count} guilds</span></div>
            <dl class="kv">
              <div><dt>Cached channels</dt><dd>{channel_count}</dd></div>
              <div><dt>Ready channels</dt><dd>{ready_channels}</dd></div>
              <div><dt>Blocked channels</dt><dd>{blocked_channels}</dd></div>
              <div><dt>Selected guild</dt><dd>{selected_guild}</dd></div>
            </dl>
            <p class="empty" id="tj-api-result">Ready.</p>
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Guild Browser</h2><span>{guild_count} rows</span></div>
            {table}
          </article>
        </div>
        "#,
        guild_count = visible_guilds.len(),
        channel_count = channel_count,
        ready_channels = ready_channels,
        blocked_channels = blocked_channels,
        selected_guild = escape_html(&model.guild_id),
        table = render_guild_table(model),
    )
}

fn render_channels(model: &AdminUiModel) -> String {
    let ready = model
        .channels
        .iter()
        .filter(|channel| matches!(channel_readiness(channel).0, Readiness::Ok))
        .count();
    let blocked = model
        .channels
        .iter()
        .filter(|channel| matches!(channel_readiness(channel).0, Readiness::Blocked))
        .count();
    let warnings = model.channels.len().saturating_sub(ready + blocked);
    let selected = model.selected_channel_id.as_deref().and_then(|id| {
        model
            .channels
            .iter()
            .find(|channel| channel.channel_id == id)
    });
    let detail = selected
        .map(render_channel_detail)
        .unwrap_or_else(|| render_channel_summary(model));
    let routing = render_channel_routing_panel(model);
    let filters = render_channel_filters(model);

    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Channel Readiness</h2><span>{total} cached</span></div>
            <dl class="kv">
              <div><dt>Guild</dt><dd>{guild}</dd></div>
              <div><dt>Ready</dt><dd>{ready}</dd></div>
              <div><dt>Warnings</dt><dd>{warnings}</dd></div>
              <div><dt>Blocked</dt><dd>{blocked}</dd></div>
            </dl>
            <div class="form-grid">
              <button class="table-action" type="button" data-tj-action="sync-channels" data-guild-id="{guild}">Sync Discord Channels</button>
            </div>
            <p class="empty" id="tj-api-result">Ready.</p>
          </article>
          {detail}
          {routing}
          <article class="panel">
            <div class="panel-head"><h2>Channel Browser</h2><span>{total} rows</span></div>
            {filters}
            {table}
          </article>
        </div>
        "#,
        total = model.channels.len(),
        guild = escape_html(&model.guild_id),
        ready = ready,
        warnings = warnings,
        blocked = blocked,
        detail = detail,
        routing = routing,
        filters = filters,
        table = render_channel_table(model),
    )
}

fn render_overview(model: &AdminUiModel) -> String {
    let quick_actions = [
        (
            AdminPage::Channels,
            "Sync Discord",
            "Refresh channels, roles, and permission signals.",
            format!("{} channels", model.channels.len()),
        ),
        (
            AdminPage::Doctor,
            "Run Doctor",
            "Find permission blockers before live writes.",
            readiness_text(model.doctor.overall).to_owned(),
        ),
        (
            AdminPage::Translation,
            "Translation",
            "Mesh groups, routes, provider checks, and logs.",
            format!("{} groups", model.translation_group_count),
        ),
        (
            AdminPage::Events,
            "Schedule Events",
            "Weekly, biweekly, triweekly posts and reminders.",
            format!("{} series", model.event_series.len()),
        ),
        (
            AdminPage::Onboarding,
            "Welcome Flow",
            "Welcome, departure, autorole rules, and aliases.",
            format!(
                "{} rules",
                model.welcome_rules.len() + model.goodbye_rules.len()
            ),
        ),
        (
            AdminPage::RolePanels,
            "Self-Serve Roles",
            "Publish role panels and repair role automation.",
            format!("{} panels", model.role_panels.len()),
        ),
        (
            AdminPage::Tickets,
            "Support Desk",
            "Ticket categories, forms, intake, and previews.",
            "forms".to_owned(),
        ),
        (
            AdminPage::Polls,
            "Community Drops",
            "Polls, giveaways, winners, and lifecycle jobs.",
            "engage".to_owned(),
        ),
    ]
    .iter()
    .map(|(page, title, copy, meta)| overview_action(*page, model, title, copy, meta))
    .collect::<String>();

    let (next_page, next_title, next_copy, next_meta, next_class) = overview_next_action(model);
    let next_action = format!(
        r#"
        <a class="next-action-card {next_class}" href="/admin/{slug}?guild_id={guild_id}">
          <span class="next-action-card__icon">{icon}</span>
          <span class="next-action-card__content">
            <span class="next-action-card__eyebrow">Next safe action</span>
            <strong>{title}</strong>
            <small>{copy}</small>
          </span>
          <em>{meta}</em>
        </a>
        "#,
        next_class = next_class,
        slug = next_page.slug(),
        guild_id = escape_html(&model.guild_id),
        icon = nav_icon(next_page),
        title = escape_html(next_title),
        copy = escape_html(&next_copy),
        meta = escape_html(&next_meta),
    );

    format!(
        r#"
        <div class="overview-shell">
          <article class="panel command-centre overview-command">
            <div class="overview-command__grid">
              <div class="command-centre__copy">
                <p class="micro">Owner Console</p>
                <h3>Today's server work, without the maze.</h3>
                <p>Start with the safe action, then jump to the exact module that needs attention. TJARVIS keeps test mode, Doctor, webhooks, translation, events, roles, tickets, and community workflows visible from one surface.</p>
              </div>
              {next_action}
            </div>
          </article>

          <section class="overview-lanes overview-lanes--primary">
            <article class="panel today-panel">
              <div class="panel-head"><h2>Today's Work</h2><span>{progress_done}/6 launch gates ready</span></div>
              {progress}
            </article>
            <article class="panel health-panel">
              <div class="panel-head"><h2>Module Health</h2><span class="{doctor_class}">{doctor}</span></div>
              {health}
            </article>
          </section>

          <article class="panel quick-launch-panel">
            <div class="panel-head"><h2>Quick Launch</h2><span>{module_count} tracked modules</span></div>
            <div class="command-grid command-grid--compact">{quick_actions}</div>
          </article>

          <section class="overview-lanes">
            <article class="panel">
              <div class="panel-head"><h2>Live Checks</h2><span class="{doctor_class}">{doctor}</span></div>
              {doctor_rows}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Recent Activity</h2><span>{log_count} events</span></div>
              {log_rows}
            </article>
          </section>

          <section class="overview-lanes overview-lanes--secondary">
            <article class="panel">
              <div class="panel-head"><h2>Module Registry</h2><span>{module_count} tracked</span></div>
              {modules}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Backup Posture</h2><span>{backup_count} files</span></div>
              {backup_summary}
            </article>
          </section>
        </div>
        "#,
        next_action = next_action,
        quick_actions = quick_actions,
        progress_done = overview_progress_done(model),
        progress = render_overview_progress(model),
        health = render_overview_health(model),
        module_count = model.modules.len(),
        modules = render_module_table(model, 8),
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        doctor_rows = render_doctor_list(model, 6),
        backup_count = model.backups.items.len(),
        backup_summary = render_backup_summary(model),
        log_count = model.audit_events.len(),
        log_rows = render_audit_list(model, 6),
    )
}

fn overview_next_action(
    model: &AdminUiModel,
) -> (AdminPage, &'static str, String, String, &'static str) {
    if model.admin_rbac.role_ids.is_empty() && !model.admin_rbac.owner_bypass {
        return (
            AdminPage::Setup,
            "Secure admin access",
            "Choose trusted Discord roles or confirm owner bypass before opening the console to a wider team."
                .to_owned(),
            format!("{} roles", model.admin_rbac.role_ids.len()),
            "warn",
        );
    }

    if model.channels.is_empty() {
        return (
            AdminPage::Channels,
            "Sync Discord channels",
            "Load channels, roles, categories, languages, and webhook readiness before configuring modules."
                .to_owned(),
            "cache empty".to_owned(),
            "warn",
        );
    }

    if matches!(model.doctor.overall, Readiness::Blocked) {
        return (
            AdminPage::Doctor,
            "Fix blocking permissions",
            "Doctor has found a blocker. Resolve it before arming live Discord writes.".to_owned(),
            readiness_text(model.doctor.overall).to_owned(),
            "blocked",
        );
    }

    if model.webhook_count > 0 && model.webhook_ready_count < model.webhook_count {
        return (
            AdminPage::Webhooks,
            "Repair webhook delivery",
            "Some module outputs need healthy webhooks before live posts can be trusted."
                .to_owned(),
            format!(
                "{}/{} ready",
                model.webhook_ready_count, model.webhook_count
            ),
            "warn",
        );
    }

    if model.translation_group_count == 0 && model.translation_route_count == 0 {
        return (
            AdminPage::Translation,
            "Build the Translation Mesh",
            "Create a mesh group or single route, then prove provider and reaction mirroring behavior."
                .to_owned(),
            "not configured".to_owned(),
            "warn",
        );
    }

    if model.event_series.is_empty()
        && model.welcome_rules.is_empty()
        && model.goodbye_rules.is_empty()
    {
        return (
            AdminPage::Events,
            "Save the first automation",
            "Add an event series or onboarding rule so the dashboard has a real live workflow to watch."
                .to_owned(),
            "no automation yet".to_owned(),
            "warn",
        );
    }

    (
        AdminPage::Logs,
        "Review recent activity",
        "The launch gates look usable. Check the activity stream before the next controlled live proof."
            .to_owned(),
        format!("{} events", model.audit_events.len()),
        "ok",
    )
}

fn overview_action(
    page: AdminPage,
    model: &AdminUiModel,
    title: &str,
    copy: &str,
    meta: &str,
) -> String {
    format!(
        r#"
        <a class="command-card" href="/admin/{slug}?guild_id={guild_id}">
          <span class="command-card__icon">{icon}</span>
          <span>
            <strong>{title}</strong>
            <small>{copy}</small>
          </span>
          <em>{meta}</em>
        </a>
        "#,
        slug = page.slug(),
        guild_id = escape_html(&model.guild_id),
        icon = nav_icon(page),
        title = escape_html(title),
        copy = escape_html(copy),
        meta = escape_html(meta),
    )
}

fn overview_progress_done(model: &AdminUiModel) -> usize {
    [
        !model.admin_rbac.role_ids.is_empty() || model.admin_rbac.owner_bypass,
        !model.channels.is_empty(),
        !matches!(model.doctor.overall, Readiness::Blocked),
        model.webhook_ready_count > 0 || model.webhook_count == 0,
        model.translation_group_count > 0 || model.translation_route_count > 0,
        !model.event_series.is_empty()
            || !model.welcome_rules.is_empty()
            || !model.goodbye_rules.is_empty(),
    ]
    .iter()
    .filter(|done| **done)
    .count()
}

fn render_overview_progress(model: &AdminUiModel) -> String {
    let rows = [
        overview_step(
            "RBAC configured",
            !model.admin_rbac.role_ids.is_empty() || model.admin_rbac.owner_bypass,
            &format!("{} selected roles", model.admin_rbac.role_ids.len()),
            AdminPage::Setup,
            model,
        ),
        overview_step(
            "Discord cache synced",
            !model.channels.is_empty(),
            &format!(
                "{} channels, {} roles",
                model.channels.len(),
                model.roles.len()
            ),
            AdminPage::Channels,
            model,
        ),
        overview_step(
            "Doctor not blocked",
            !matches!(model.doctor.overall, Readiness::Blocked),
            readiness_text(model.doctor.overall),
            AdminPage::Doctor,
            model,
        ),
        overview_step(
            "Webhook path ready",
            model.webhook_ready_count > 0 || model.webhook_count == 0,
            &format!(
                "{}/{} ready",
                model.webhook_ready_count, model.webhook_count
            ),
            AdminPage::Webhooks,
            model,
        ),
        overview_step(
            "Translation configured",
            model.translation_group_count > 0 || model.translation_route_count > 0,
            &format!(
                "{} groups, {} routes",
                model.translation_group_count, model.translation_route_count
            ),
            AdminPage::Translation,
            model,
        ),
        overview_step(
            "First automation saved",
            !model.event_series.is_empty()
                || !model.welcome_rules.is_empty()
                || !model.goodbye_rules.is_empty(),
            &format!(
                "{} event series, {} arrival/departure rules",
                model.event_series.len(),
                model.welcome_rules.len() + model.goodbye_rules.len()
            ),
            AdminPage::Events,
            model,
        ),
    ]
    .join("")
    .replace("__GUILD_ID__", &escape_html(&model.guild_id));

    format!(r#"<ol class="overview-steps">{rows}</ol>"#)
}

fn overview_step(
    label: &str,
    done: bool,
    detail: &str,
    page: AdminPage,
    model: &AdminUiModel,
) -> String {
    format!(
        r#"
        <li class="{class}">
          <span>{mark}</span>
          <a href="/admin/{slug}?guild_id={guild_id}">
            <strong>{label}</strong>
            <small>{detail}</small>
          </a>
        </li>
        "#,
        class = if done { "done" } else { "todo" },
        mark = if done { "OK" } else { "Next" },
        slug = page.slug(),
        guild_id = escape_html(&model.guild_id),
        label = escape_html(label),
        detail = escape_html(detail),
    )
}

fn render_overview_health(model: &AdminUiModel) -> String {
    let blocked_channels = model
        .channels
        .iter()
        .filter(|channel| matches!(channel_readiness(channel).0, Readiness::Blocked))
        .count();
    format!(
        r#"
        <div class="health-grid">
          <div><span>Doctor</span><strong class="{doctor_class}">{doctor}</strong><small>{checks} checks</small></div>
          <div><span>Blocked Channels</span><strong>{blocked_channels}</strong><small>{channels} cached</small></div>
          <div><span>Webhooks</span><strong>{webhook_ready}/{webhook_total}</strong><small>ready</small></div>
          <div><span>Mesh Issues</span><strong>{mesh_issues}</strong><small>{mesh_blocked} blocked</small></div>
          <div><span>Event Reminders</span><strong>{reminders}</strong><small>queued/history</small></div>
          <div><span>Audit Events</span><strong>{logs}</strong><small>recent</small></div>
        </div>
        "#,
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        checks = model.doctor.checks.len(),
        blocked_channels = blocked_channels,
        channels = model.channels.len(),
        webhook_ready = model.webhook_ready_count,
        webhook_total = model.webhook_count,
        mesh_issues = model.translation_mesh_issue_count,
        mesh_blocked = model.translation_mesh_blocked_count,
        reminders = model.event_reminders.len(),
        logs = model.audit_events.len(),
    )
}

fn render_setup(model: &AdminUiModel) -> String {
    let intents = if model.status.required_intents.is_empty() {
        "none".to_owned()
    } else {
        model
            .status
            .required_intents
            .iter()
            .map(|intent| format!(r#"<code>{}</code>"#, escape_html(intent)))
            .collect::<Vec<_>>()
            .join("")
    };

    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Runtime</h2><span>{health}</span></div>
              <dl class="kv">
                <div><dt>Instance</dt><dd>{instance}</dd></div>
                <div><dt>Environment</dt><dd>{env}</dd></div>
                <div><dt>Bind</dt><dd>{bind}</dd></div>
                <div><dt>Guild</dt><dd>{guild}</dd></div>
                <div><dt>Write mode</dt><dd>{write_mode}</dd></div>
              </dl>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Discord Plan</h2><span>{discord}</span></div>
              <div class="intent-list">{intents}</div>
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Frontend RBAC</h2><span>{rbac_count} roles</span></div>
              {rbac_form}
            </article>
          </div>
        </div>
        "#,
        health = escape_html(&model.status.health_status),
        instance = escape_html(&model.status.instance_name),
        env = escape_html(&model.status.environment),
        bind = escape_html(&model.status.bind_addr),
        guild = escape_html(&model.guild_id),
        write_mode = escape_html(&model.status.write_mode),
        discord = if model.status.discord_configured {
            "configured"
        } else {
            "missing config"
        },
        intents = intents,
        rbac_count = model.admin_rbac.role_ids.len(),
        rbac_form = render_admin_rbac_form(model),
    )
}

fn render_admin_rbac_form(model: &AdminUiModel) -> String {
    if model.roles.is_empty() {
        return r#"<p class="empty">Run Discord channel sync to load roles for frontend RBAC.</p>"#
            .to_owned();
    }

    let selectable_roles = model
        .roles
        .iter()
        .filter(|role| role.name.as_deref() != Some("@everyone"))
        .collect::<Vec<_>>();

    if selectable_roles.is_empty() {
        return format!(
            r#"
            <div class="rbac-empty">
              <p class="empty">Only @everyone is cached right now. Create a Discord role such as assistant admin, sync channels and roles, then select it here.</p>
              <button class="table-action" type="button" data-tj-action="sync-channels" data-guild-id="{guild_id}">Sync Discord roles</button>
            </div>
            "#,
            guild_id = escape_html(&model.guild_id),
        );
    }

    let selected_cached = selectable_roles
        .iter()
        .filter(|role| {
            model
                .admin_rbac
                .role_ids
                .iter()
                .any(|id| id == &role.role_id)
        })
        .count();
    let missing_selected = model
        .admin_rbac
        .role_ids
        .iter()
        .filter(|id| !selectable_roles.iter().any(|role| &role.role_id == *id))
        .count();

    let role_rows = selectable_roles
        .iter()
        .map(|role| {
            let checked = if model
                .admin_rbac
                .role_ids
                .iter()
                .any(|id| id == &role.role_id)
            {
                " checked"
            } else {
                ""
            };
            let role_name = role.name.as_deref().unwrap_or("Unnamed role");
            let search = format!("{} {}", role_name, role.role_id);
            let selected_text = if checked.is_empty() {
                "available"
            } else {
                "selected"
            };
            format!(
                r#"
                <label class="rbac-role-card" data-rbac-role-row data-rbac-role-search="{search}">
                  <input type="checkbox" name="role_id" value="{id}"{checked}/>
                  <span>
                    <strong>{name}</strong>
                    <small>{id}</small>
                  </span>
                  <em>{selected_text}</em>
                </label>
                "#,
                id = escape_html(&role.role_id),
                checked = checked,
                search = escape_html(&search),
                name = escape_html(role_name),
                selected_text = selected_text,
            )
        })
        .collect::<String>();
    let missing_rows = model
        .admin_rbac
        .role_ids
        .iter()
        .filter(|id| !selectable_roles.iter().any(|role| &role.role_id == *id))
        .map(|id| {
            format!(
                r#"
                <label class="rbac-role-card stale" data-rbac-role-row data-rbac-role-search="{id}">
                  <input type="checkbox" name="role_id" value="{id}" checked/>
                  <span>
                    <strong>Missing cached role</strong>
                    <small>{id}</small>
                  </span>
                  <em>stale</em>
                </label>
                "#,
                id = escape_html(id),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <form class="stack" data-tj-action="update-admin-rbac" data-guild-id="{guild_id}">
          <section class="rbac-summary">
            <div><span>Owner bypass</span><strong>{owner_state}</strong></div>
            <div><span>Selected roles</span><strong data-rbac-selected-count>{selected_count}</strong></div>
            <div><span>Cached roles</span><strong>{role_count}</strong></div>
          </section>
          <div class="rbac-toolbar">
            <label><span>Find role</span><input type="search" data-tj-rbac-filter placeholder="Search roles"/></label>
            <label class="check-row">
              <input type="checkbox" data-tj-rbac-selected-only/>
              <span>Selected only</span>
            </label>
          </div>
          <p class="empty" data-tj-rbac-filter-state>{role_count} roles visible.</p>
          <div class="rbac-role-list">{role_rows}{missing_rows}</div>
          <label class="check-row rbac-owner">
            <input type="checkbox" name="owner_bypass" value="true"{owner_checked}/>
            <span>Owner bypass keeps the configured Discord owner in control even before extra roles are selected.</span>
          </label>
          <div class="module-control-actions">
            <button class="table-action" type="submit">Save RBAC</button>
            <button class="table-action subtle" type="button" data-tj-action="sync-channels" data-guild-id="{guild_id}">Sync roles</button>
          </div>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        role_rows = role_rows,
        missing_rows = missing_rows,
        role_count = selectable_roles.len(),
        selected_count = selected_cached + missing_selected,
        owner_state = if model.admin_rbac.owner_bypass {
            "enabled"
        } else {
            "off"
        },
        owner_checked = if model.admin_rbac.owner_bypass {
            " checked"
        } else {
            ""
        },
    )
}

fn render_guide(model: &AdminUiModel) -> String {
    let module_cards = [
        guide_module(
            "Setup and RBAC",
            "setup",
            "access",
            &[
                "Sign in with Discord and confirm the active guild is the server you are configuring.",
                "Sync roles, then choose the Discord roles allowed into the admin panel.",
                "Keep owner bypass enabled until at least one trusted admin role has been tested.",
            ],
        ),
        guide_module(
            "Channels",
            "channels",
            "permissions",
            &[
                "Run Sync Discord Channels after adding the bot, changing roles, or creating channels.",
                "Use Doctor output to fix View Channel, Send Messages, Read History, Manage Webhooks, Reactions, Embeds, Files, and External Emoji.",
                "Create events, arrival, departure, translation, roles, tickets, polls, birthday, and music channels first so dropdown defaults land cleanly.",
            ],
        ),
        guide_module(
            "Translation",
            "translation",
            "mesh",
            &[
                "Test the provider first with Provider Test.",
                "Create a mesh group for linked language channels and assign language codes such as en, fr, and de.",
                "Use group or route tests before sending a live Discord message.",
                "Keep webhooks healthy so translated posts can use the right channel identity.",
            ],
        ),
        guide_module(
            "Events",
            "events",
            "calendar",
            &[
                "Use the calendar view to check weekly, biweekly, and triweekly scheduled posts.",
                "Choose the target channel, timezone, send day, send time, role mention, alias, heading, subheading, and activity list.",
                "Use reminders for 1 minute, 10 minutes, 30 minutes, or custom offsets.",
                "Check the Discord preview before saving recurring posts.",
            ],
        ),
        guide_module(
            "Arrivals and Departures",
            "onboarding",
            "members",
            &[
                "Choose arrivals and departures channels from synced Discord channels.",
                "Set an alias per rule when welcomes or goodbyes should look like a server-specific identity.",
                "Test mode welcome, goodbye, and autorole rules before relying on live member events.",
            ],
        ),
        guide_module(
            "Automod",
            "automod",
            "safety",
            &[
                "Create rules for invites, mention spam, caps, or custom regex.",
                "Start in shadow mode to record detections without acting on members.",
                "Use the test message form to confirm matching behavior before switching a rule to live.",
            ],
        ),
        guide_module(
            "Moderation",
            "moderation",
            "cases",
            &[
                "Create a case for a member with a clear reason and case kind.",
                "Record actions against the case so the audit trail stays complete.",
                "Use Logs to review who created or changed moderation records.",
            ],
        ),
        guide_module(
            "Commands and Aliases",
            "commands",
            "custom replies",
            &[
                "Create lowercase command names and write responses with placeholders such as {mention}, {username}, {args}, and {guild_id}.",
                "Create aliases for shorter names or familiar server terminology.",
                "Test a command with a channel, user id, username, and args before opening it to members.",
            ],
        ),
        guide_module(
            "Role Panels",
            "role-panels",
            "self-serve",
            &[
                "Create a role panel in the roles channel.",
                "Add options that bind Discord roles to clear labels, descriptions, and optional emoji.",
                "Use Reaction Roles for existing messages that should grant roles through reactions.",
            ],
        ),
        guide_module(
            "Tickets and Forms",
            "tickets",
            "support",
            &[
                "Create ticket categories for support lanes.",
                "Open a test mode ticket preview to confirm channel and message formatting.",
                "Create forms and add fields for intake before asking members to submit details.",
            ],
        ),
        guide_module(
            "Polls and Giveaways",
            "polls",
            "community",
            &[
                "Choose a channel, write the question, and add one option per line.",
                "Set a close time for giveaways and choose winner count.",
                "Use live-data cards to confirm created polls and giveaways are recorded.",
            ],
        ),
        guide_module(
            "Levels and XP",
            "levels",
            "engagement",
            &[
                "Use the structured XP controls for cooldowns, per-message values, ignored channels, ignored roles, and level-up posts.",
                "Use manual XP awards for testing, recovery, or moderator adjustments.",
                "Create level roles after syncing Discord roles so role ids are valid.",
            ],
        ),
        guide_module(
            "Birthdays",
            "birthdays",
            "celebrations",
            &[
                "Save member birthdays with timezone and privacy preference.",
                "Choose a birthday channel for announcements.",
                "Use announcement previews before enabling automated birthday posting.",
            ],
        ),
        guide_module(
            "Reputation and Economy",
            "reputation",
            "community score",
            &[
                "Record reputation events for helpful or harmful community actions.",
                "Use economy transactions for manual currency changes.",
                "Create shop items for rewards that cost server currency.",
            ],
        ),
        guide_module(
            "Music",
            "music",
            "queue",
            &[
                "Create a queue by choosing a voice channel and linked text channel.",
                "Add tracks with requester id, source URL, title, and duration.",
                "Use the live queue panel to confirm the queue and track records.",
            ],
        ),
        guide_module(
            "Health, Logs, Backups",
            "doctor",
            "operations",
            &[
                "Use Doctor first when Discord posts, translations, reminders, or roles fail.",
                "Use Logs to follow every audited admin action.",
                "Use Backups to confirm database backup freshness and verification state.",
            ],
        ),
    ]
    .join("")
    .replace("__GUILD_ID__", &escape_html(&model.guild_id));

    let access_ready = !model.admin_rbac.role_ids.is_empty() || model.admin_rbac.owner_bypass;
    let cache_ready = text_channel_count(model) > 0 && !model.roles.is_empty();
    let doctor_ready = matches!(model.doctor.overall, Readiness::Ok);
    let webhooks_ready = model.webhook_ready_count > 0;
    let live_confirmed = model.status.write_mode.eq_ignore_ascii_case("live");
    let preview_ready = model.translation_group_count > 0
        || model.translation_route_count > 0
        || !model.event_series.is_empty()
        || !model.welcome_rules.is_empty();
    let smoke_ready = model
        .audit_events
        .iter()
        .any(|event| event.action.contains("smoke") || event.action.contains("delivery"));
    let checklist_done = [
        model.status.discord_configured,
        cache_ready,
        access_ready,
        doctor_ready,
        webhooks_ready,
        live_confirmed,
        smoke_ready,
    ]
    .into_iter()
    .filter(|ready| *ready)
    .count();
    let (next_action, next_href, next_copy) = if !model.status.discord_configured {
        (
            "Configure Discord",
            "setup",
            "Finish OAuth, intents, and owner access before module work.",
        )
    } else if !cache_ready {
        (
            "Sync Server",
            "channels",
            "Refresh channels and roles so pickers and Doctor are meaningful.",
        )
    } else if !access_ready {
        (
            "Continue Setup",
            "setup",
            "Choose admin-panel roles and prove the login policy.",
        )
    } else if !doctor_ready {
        (
            "Run Doctor",
            "doctor",
            "Resolve permission warnings before relying on live writes.",
        )
    } else {
        (
            "Open Modules",
            "modules",
            "Choose the next module to preview, publish, or harden.",
        )
    };
    let fast_path = [
        guide_step(
            1,
            "Connect Discord",
            "OAuth, intents, and owner access are configured.",
            model.status.discord_configured,
            "setup",
            &model.guild_id,
        ),
        guide_step(
            2,
            "Sync server",
            "Channels and roles are cached for selectors and Doctor.",
            cache_ready,
            "channels",
            &model.guild_id,
        ),
        guide_step(
            3,
            "Configure RBAC",
            "Trusted Discord roles can access the owner console.",
            access_ready,
            "setup",
            &model.guild_id,
        ),
        guide_step(
            4,
            "Choose modules",
            "Enable the workflows this server will actually use.",
            model.modules.iter().any(|module| module.enabled),
            "modules",
            &model.guild_id,
        ),
        guide_step(
            5,
            "Preview output",
            "Test modes and Discord previews exist before live publishing.",
            preview_ready,
            "translation",
            &model.guild_id,
        ),
        guide_step(
            6,
            "Publish safely",
            "Live mode and test-guild proof are visible in audit records.",
            live_confirmed && smoke_ready,
            "logs",
            &model.guild_id,
        ),
    ]
    .join("");
    let launch_checklist = [
        guide_check(
            "Discord OAuth configured",
            model.status.discord_configured,
            "Admin login can use the Discord session flow.",
        ),
        guide_check(
            "Guild cache synced",
            cache_ready,
            "Channel and role selectors have live Discord data.",
        ),
        guide_check(
            "RBAC roles selected",
            access_ready,
            "Owner bypass or explicit admin roles protect the console.",
        ),
        guide_check(
            "Doctor clean",
            doctor_ready,
            readiness_text(model.doctor.overall),
        ),
        guide_check(
            "Webhooks configured",
            webhooks_ready,
            &format!(
                "{}/{} ready",
                model.webhook_ready_count, model.webhook_count
            ),
        ),
        guide_check(
            "Live mode confirmed",
            live_confirmed,
            &model.status.write_mode,
        ),
        guide_check(
            "Test guild smoke completed",
            smoke_ready,
            "Look for delivery/live-smoke records in Logs.",
        ),
    ]
    .join("");
    let mut attention_items = Vec::new();
    if !doctor_ready {
        attention_items.push(guide_attention(
            "Doctor warnings",
            "Fix blocked permissions before live Discord writes.",
            "doctor",
            &model.guild_id,
        ));
    }
    if model.translation_mesh_issue_count > 0 || model.translation_mesh_blocked_count > 0 {
        attention_items.push(guide_attention(
            "Translation Mesh",
            "Mesh Doctor has issues or blocked routes to review.",
            "translation",
            &model.guild_id,
        ));
    }
    if !webhooks_ready {
        attention_items.push(guide_attention(
            "Webhooks",
            "No ready webhook is available for module delivery.",
            "webhooks",
            &model.guild_id,
        ));
    }
    if !access_ready {
        attention_items.push(guide_attention(
            "Frontend RBAC",
            "Select admin-panel roles before sharing the console.",
            "setup",
            &model.guild_id,
        ));
    }
    if attention_items.is_empty() {
        attention_items.push(guide_attention(
            "Ready for module proof",
            "Core setup is healthy. Prove the next Discord workflow in the test guild.",
            "modules",
            &model.guild_id,
        ));
    }
    let attention = attention_items.join("");
    let mesh_channels = model
        .translation_groups
        .first()
        .map(|group| {
            group
                .channels
                .iter()
                .map(|channel| {
                    format!(
                        r#"<span>{channel} <em>{language}</em></span>"#,
                        channel = channel_label(model, &channel.channel_id),
                        language = escape_html(&channel.language),
                    )
                })
                .collect::<String>()
        })
        .unwrap_or_else(|| r#"<span>No mesh group channels yet <em>setup</em></span>"#.to_owned());
    let guild_name = model
        .guilds
        .iter()
        .find(|guild| guild.guild_id == model.guild_id)
        .and_then(|guild| guild.name.as_deref())
        .unwrap_or("Test Guild");

    format!(
        r#"
        <div class="grid guide-command-center">
          <article class="panel guide-hero">
            <div class="guide-hero__copy">
              <p class="micro">Launch TJARVIS</p>
              <h2>Server Console for {guild_name}</h2>
              <p>{next_copy}</p>
              <div class="module-control-actions">
                <a class="table-action" href="/admin/{next_href}?guild_id={guild_id}">{next_action}</a>
                <button class="table-action subtle" type="button" data-tj-drawer-open>Open Modules</button>
              </div>
            </div>
            <dl class="guide-hero__metrics">
              <div><dt>Readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
              <div><dt>Checklist</dt><dd>{checklist_done}/7</dd></div>
              <div><dt>Channels</dt><dd>{channels}</dd></div>
              <div><dt>Roles</dt><dd>{roles}</dd></div>
              <div><dt>Webhooks</dt><dd>{webhook_ready}/{webhook_total}</dd></div>
              <div><dt>Write mode</dt><dd>{write_mode}</dd></div>
            </dl>
          </article>
          <div class="guide-layout">
            <article class="panel guide-main-panel">
              <div class="panel-head"><h2>Fast Path</h2><span>launch sequence</span></div>
              <ol class="guide-stepper">{fast_path}</ol>
            </article>
            <aside class="panel guide-action-panel">
              <div class="panel-head"><h2>What Needs Attention</h2><span>{attention_count} items</span></div>
              <div class="attention-list">{attention}</div>
            </aside>
          </div>
          <div class="guide-layout">
            <article class="panel">
              <div class="panel-head"><h2>Launch Checklist</h2><span>{checklist_done}/7 ready</span></div>
              <ul class="launch-checklist">{launch_checklist}</ul>
            </article>
            <article class="panel translation-flagship">
              <div class="panel-head"><h2>Translation Mesh</h2><span>{mesh_state}</span></div>
              <p>Flagship cross-language workflow with provider tests, mesh groups, route checks, delivery receipts, message links, and reaction mirror proof.</p>
              <div class="mesh-channel-strip">{mesh_channels}</div>
              <dl class="kv">
                <div><dt>Groups</dt><dd>{translation_groups}</dd></div>
                <div><dt>Routes</dt><dd>{translation_routes}</dd></div>
                <div><dt>Issues</dt><dd>{mesh_issues}</dd></div>
              </dl>
              <a class="table-action" href="/admin/translation?guild_id={guild_id}">Open Translation Mesh</a>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Module Manual</h2><span>searchable</span></div>
            <div class="module-manual-toolbar">
              <label><span>Search module manual</span><input data-tj-guide-module-filter type="search" placeholder="tickets, polls, translation, logs"/></label>
            </div>
            <div class="guide-module-grid">{module_cards}</div>
          </article>
        </div>
        "#,
        guild_name = escape_html(guild_name),
        guild_id = escape_html(&model.guild_id),
        next_href = escape_html(next_href),
        next_action = escape_html(next_action),
        next_copy = escape_html(next_copy),
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        checklist_done = checklist_done,
        channels = text_channel_count(model),
        roles = model.roles.len(),
        webhook_ready = model.webhook_ready_count,
        webhook_total = model.webhook_count,
        write_mode = escape_html(&model.status.write_mode),
        translation_groups = model.translation_group_count,
        translation_routes = model.translation_route_count,
        mesh_issues = model.translation_mesh_issue_count + model.translation_mesh_blocked_count,
        mesh_state = if model.translation_mesh_blocked_count > 0 {
            "blocked"
        } else if model.translation_mesh_issue_count > 0 {
            "review"
        } else {
            "ready path"
        },
        fast_path = fast_path,
        launch_checklist = launch_checklist,
        attention_count = attention_items.len(),
        attention = attention,
        mesh_channels = mesh_channels,
        module_cards = module_cards,
    )
}

fn guide_module(title: &str, slug: &str, tag: &str, items: &[&str]) -> String {
    let items = items
        .iter()
        .map(|item| format!(r#"<li>{item}</li>"#, item = escape_html(item)))
        .collect::<String>();
    format!(
        r#"
        <section class="guide-module-card" data-guide-module-card data-guide-search="{search}">
          <div>
            <strong>{title}</strong>
            <span class="state warn">{tag}</span>
          </div>
          <ol>{items}</ol>
          <a class="table-action" href="/admin/{slug}?guild_id=__GUILD_ID__">Open</a>
        </section>
        "#,
        title = escape_html(title),
        slug = escape_html(slug),
        tag = escape_html(tag),
        items = items,
        search = escape_html(&format!("{title} {slug} {tag}")),
    )
}

fn guide_step(
    index: usize,
    title: &str,
    copy: &str,
    complete: bool,
    slug: &str,
    guild_id: &str,
) -> String {
    format!(
        r#"
        <li class="{class}">
          <span>{index}</span>
          <div>
            <strong>{title}</strong>
            <small>{copy}</small>
          </div>
          <a href="/admin/{slug}?guild_id={guild_id}">{label}</a>
        </li>
        "#,
        class = if complete { "complete" } else { "todo" },
        index = index,
        title = escape_html(title),
        copy = escape_html(copy),
        slug = escape_html(slug),
        guild_id = escape_html(guild_id),
        label = if complete { "Review" } else { "Open" },
    )
}

fn guide_check(label: &str, complete: bool, detail: &str) -> String {
    format!(
        r#"
        <li class="{class}">
          <span>{state}</span>
          <div>
            <strong>{label}</strong>
            <small>{detail}</small>
          </div>
        </li>
        "#,
        class = if complete { "complete" } else { "todo" },
        state = if complete { "Ready" } else { "Review" },
        label = escape_html(label),
        detail = escape_html(detail),
    )
}

fn guide_attention(title: &str, copy: &str, slug: &str, guild_id: &str) -> String {
    format!(
        r#"
        <a class="attention-item" href="/admin/{slug}?guild_id={guild_id}">
          <strong>{title}</strong>
          <span>{copy}</span>
        </a>
        "#,
        slug = escape_html(slug),
        guild_id = escape_html(guild_id),
        title = escape_html(title),
        copy = escape_html(copy),
    )
}

fn render_modules(model: &AdminUiModel) -> String {
    let enabled = model.modules.iter().filter(|module| module.enabled).count();
    let built = model
        .modules
        .iter()
        .filter(|module| module.implemented)
        .count();
    let warning = model
        .modules
        .iter()
        .filter(|module| matches!(module.readiness, Readiness::Warning))
        .count();
    let blocked = model
        .modules
        .iter()
        .filter(|module| matches!(module.readiness, Readiness::Blocked))
        .count();

    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Module Control Deck</h2><span>{enabled}/{count} enabled</span></div>
            <div class="module-overview-strip">
              <div><span>Built</span><strong>{built}</strong><small>dashboard modules</small></div>
              <div><span>Enabled</span><strong>{enabled}</strong><small>active for this guild</small></div>
              <div><span>Warnings</span><strong>{warning}</strong><small>needs attention</small></div>
              <div><span>Blocked</span><strong>{blocked}</strong><small>must fix first</small></div>
            </div>
          </article>
          {cards}
          <article class="panel">
            <div class="panel-head"><h2>Module Registry</h2><span>{count} modules</span></div>
            {table}
          </article>
        </div>
        "#,
        enabled = enabled,
        count = model.modules.len(),
        built = built,
        warning = warning,
        blocked = blocked,
        cards = render_module_control_grid(model),
        table = render_module_table(model, usize::MAX),
    )
}

fn render_module_control_grid(model: &AdminUiModel) -> String {
    let groups = [
        ("Foundation", &["discord", "doctor", "webhooks"][..]),
        (
            "Automation",
            &[
                "translation",
                "events",
                "onboarding",
                "automod",
                "moderation",
            ][..],
        ),
        (
            "Community",
            &[
                "roles",
                "commands",
                "tickets",
                "polls",
                "levels",
                "birthdays",
                "reputation",
                "music",
            ][..],
        ),
    ];

    groups
        .iter()
        .map(|(label, keys)| {
            let cards = keys
                .iter()
                .filter_map(|key| {
                    model
                        .modules
                        .iter()
                        .find(|module| module.module_key == *key)
                        .map(|module| render_module_control_card(model, module))
                })
                .collect::<String>();
            format!(
                r#"
                <article class="panel module-control-section">
                  <div class="panel-head"><h2>{label}</h2><span>{count} modules</span></div>
                  <div class="module-control-grid">{cards}</div>
                </article>
                "#,
                label = escape_html(label),
                count = keys.len(),
                cards = cards,
            )
        })
        .collect::<String>()
}

fn render_module_control_card(model: &AdminUiModel, module: &AdminModule) -> String {
    let page = module_page(&module.module_key);
    let page_href = page
        .map(|page| {
            format!(
                "/admin/{}?guild_id={}",
                page.slug(),
                escape_html(&model.guild_id)
            )
        })
        .unwrap_or_else(|| format!("/admin/modules?guild_id={}", escape_html(&model.guild_id)));
    let can_toggle = !matches!(module.module_key.as_str(), "discord" | "doctor");
    let toggle = if can_toggle {
        format!(
            r#"<button class="table-action module-toggle" type="button" data-tj-action="toggle-module" data-module="{key}" data-enabled="{next_enabled}">{label}</button>"#,
            key = escape_html(&module.module_key),
            next_enabled = if module.enabled { "false" } else { "true" },
            label = if module.enabled { "Disable" } else { "Enable" },
        )
    } else {
        r#"<span class="module-fixed">core</span>"#.to_owned()
    };
    let icon = page
        .map(nav_icon)
        .unwrap_or_else(|| nav_icon(AdminPage::Modules));

    format!(
        r#"
        <section class="module-control-card {state_class}">
          <div class="module-control-card__head">
            <span class="module-control-icon">{icon}</span>
            <div>
              <strong>{name}</strong>
              <small>{key}</small>
            </div>
            <span class="module-state">{state}</span>
          </div>
          <p>{copy}</p>
          <dl>
            <div><dt>Readiness</dt><dd class="{readiness_class}">{readiness}</dd></div>
            <div><dt>Built</dt><dd>{built}</dd></div>
            <div><dt>Activity</dt><dd>{last_action}</dd></div>
          </dl>
          <div class="module-control-actions">
            <a class="table-action" href="{page_href}">Open</a>
            {toggle}
          </div>
        </section>
        "#,
        state_class = if module.enabled {
            "enabled"
        } else {
            "disabled"
        },
        icon = icon,
        name = escape_html(&module.display_name),
        key = escape_html(&module.module_key),
        state = if module.enabled {
            "enabled"
        } else {
            "disabled"
        },
        copy = escape_html(module_control_copy(&module.module_key)),
        readiness_class = readiness_class(module.readiness),
        readiness = readiness_text(module.readiness),
        built = if module.implemented { "yes" } else { "roadmap" },
        last_action = fmt_time(module.last_action_at),
        page_href = page_href,
        toggle = toggle,
    )
}

fn module_page(module_key: &str) -> Option<AdminPage> {
    match module_key {
        "discord" => Some(AdminPage::Channels),
        "doctor" => Some(AdminPage::Doctor),
        "webhooks" => Some(AdminPage::Webhooks),
        "translation" => Some(AdminPage::Translation),
        "events" => Some(AdminPage::Events),
        "automod" => Some(AdminPage::Automod),
        "moderation" => Some(AdminPage::Moderation),
        "onboarding" => Some(AdminPage::Onboarding),
        "roles" => Some(AdminPage::RolePanels),
        "commands" => Some(AdminPage::Commands),
        "tickets" => Some(AdminPage::Tickets),
        "polls" => Some(AdminPage::Polls),
        "levels" => Some(AdminPage::Levels),
        "birthdays" => Some(AdminPage::Birthdays),
        "reputation" => Some(AdminPage::Reputation),
        "music" => Some(AdminPage::Music),
        _ => None,
    }
}

fn module_control_copy(module_key: &str) -> &'static str {
    match module_key {
        "discord" => "Guild, channel, role, and permission cache that powers every dropdown.",
        "doctor" => "Permission checks and live readiness before Discord automation is trusted.",
        "webhooks" => {
            "Reusable Discord posting identities for events, translation, and automation."
        }
        "translation" => "Provider tests, channel mesh groups, single routes, and delivery logs.",
        "events" => "Recurring calendars, one-shot announcements, reminders, and previews.",
        "automod" => "Safety rules, shadow testing, and moderation workflow foundations.",
        "moderation" => "Case records, action history, and audit-friendly staff workflows.",
        "onboarding" => "Arrivals, departures, aliases, autoroles, and test mode member tests.",
        "roles" => "Self-serve role panels and reaction roles backed by synced Discord roles.",
        "commands" => "Custom command responses, aliases, placeholders, and preview tests.",
        "tickets" => "Support categories, ticket previews, forms, and intake fields.",
        "polls" => "Polls and giveaways for lightweight community engagement.",
        "levels" => "XP settings, manual awards, leaderboards, and level role mapping.",
        "birthdays" => "Member birthday records, privacy settings, and announcement previews.",
        "reputation" => "Reputation events, economy balances, transactions, and reward shop.",
        "music" => "Music queue records and track management for Discord voice workflows.",
        _ => "Module status, controls, and diagnostics.",
    }
}

fn render_doctor(model: &AdminUiModel) -> String {
    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>Permission Readiness</h2><span class="{class}">{overall}</span></div>
          {checks}
        </article>
        "#,
        class = readiness_class(model.doctor.overall),
        overall = readiness_text(model.doctor.overall),
        checks = render_doctor_table(model),
    )
}

fn render_webhooks(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Webhook Registry</h2><span>{ready}/{total} ready</span></div>
            <dl class="kv">
              <div><dt>Registered webhooks</dt><dd>{total}</dd></div>
              <div><dt>Ready webhooks</dt><dd>{ready}</dd></div>
              <div><dt>Write mode</dt><dd>{write_mode}</dd></div>
              <div><dt>Permission readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
              <div><dt>Text channels</dt><dd>{channels}</dd></div>
              <div><dt>Manage Webhooks ready</dt><dd>{manage_ready}</dd></div>
            </dl>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Webhook Flow</h2><span>safe path</span></div>
              <div class="guide-grid">
                <div><strong>Sync</strong><p>Refresh channels first so Manage Webhooks readiness is current.</p></div>
                <div><strong>Create</strong><p>Choose a channel and create a TJARVIS-owned webhook identity.</p></div>
                <div><strong>Check</strong><p>Run health checks before relying on live event or translation delivery.</p></div>
                <div><strong>Send</strong><p>Use test mode/live gated sends for final Discord formatting checks.</p></div>
              </div>
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Webhook</h2><span>channel identity</span></div>
              {create_form}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Test mode Message Test</h2><span>no Discord post</span></div>
              {test_form}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Webhook Records</h2><span>{total} rows</span></div>
            {table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Recent Webhook Logs</h2><span>{log_count} events</span></div>
            {logs}
          </article>
        </div>
        "#,
        ready = model.webhook_ready_count,
        total = model.webhook_count,
        write_mode = escape_html(&model.status.write_mode),
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        channels = text_channel_count(model),
        manage_ready = model
            .channels
            .iter()
            .filter(|channel| is_post_channel(channel) && channel.bot_can_manage_webhooks)
            .count(),
        create_form = render_webhook_create_form(model),
        test_form = render_webhook_test_form(model),
        table = render_webhook_table(model),
        log_count = model.audit_events.len(),
        logs = render_audit_list_for_module(model, "webhooks", 8),
    )
}

fn render_webhook_create_form(model: &AdminUiModel) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before creating webhooks.</p>"#
            .to_owned();
    }

    format!(
        r#"
        <form class="stack" data-tj-action="create-webhook" data-guild-id="{guild_id}">
          <label><span>Channel</span><select name="channel_id">{channels}</select></label>
          <label><span>Name</span><input name="name" value="TJARVIS Relay" required maxlength="80"/></label>
          <button class="table-action" type="submit">Create webhook</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channels = render_channel_options(
            model,
            default_channel_id(model, &["webhooks", "events", "translation", "logs"])
        ),
    )
}

fn render_webhook_test_form(model: &AdminUiModel) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before testing webhook payloads.</p>"#
            .to_owned();
    }

    format!(
        r#"
        <form class="stack" data-tj-action="test-webhook" data-guild-id="{guild_id}">
          <label><span>Channel</span><select name="channel_id">{channels}</select></label>
          <label><span>Message</span><textarea name="content" rows="5" required>TJARVIS webhook test mode is ready.</textarea></label>
          <button class="table-action" type="submit">Test mode test</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channels = render_channel_options(
            model,
            default_channel_id(model, &["webhooks", "events", "translation", "logs"])
        ),
    )
}

fn render_webhook_table(model: &AdminUiModel) -> String {
    if model.webhooks.is_empty() {
        return r#"<p class="empty">No webhook records found. Create one from the form above after channel sync.</p>"#
            .to_owned();
    }

    let rows = model
        .webhooks
        .iter()
        .map(|webhook| {
            format!(
                r#"
                <tr data-webhook-row>
                  <td><strong>{name}</strong><small>{id}</small></td>
                  <td>{channel}</td>
                  <td><span class="{status_class}">{status}</span></td>
                  <td>{discord_id}</td>
                  <td>{last_checked}</td>
                  <td>{last_error}</td>
                  <td>
                    <div class="stack compact">
                      <textarea name="content" rows="3">TJARVIS webhook live-gated send test.</textarea>
                      <div class="actions">
                        <button class="table-action" type="button" data-tj-action="check-webhook" data-id="{id}">Check</button>
                        <button class="table-action" type="button" data-tj-action="send-webhook" data-id="{id}">Send</button>
                      </div>
                    </div>
                  </td>
                </tr>
                "#,
                name = escape_html(&webhook.name),
                id = escape_html(&webhook.id),
                channel = channel_label(model, &webhook.channel_id),
                status_class = webhook_status_class(&webhook.status),
                status = escape_html(&record_status_label(&webhook.status)),
                discord_id = webhook
                    .discord_webhook_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "test mode".to_owned()),
                last_checked = fmt_time(webhook.last_checked_at),
                last_error = escape_html(webhook.last_error.as_deref().unwrap_or("none")),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Webhook</th><th>Channel</th><th>Status</th><th>Discord ID</th><th>Checked</th><th>Error</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn webhook_status_class(status: &str) -> &'static str {
    match status {
        "active" => "state ok",
        "dry_run" => "state warn",
        "blocked" | "failed" | "error" => "state blocked",
        _ => "state warn",
    }
}

fn render_settings(model: &AdminUiModel) -> String {
    let callback_url = format!(
        "http://{}/admin/auth/discord/callback",
        model.status.bind_addr
    );
    let intents = if model.status.required_intents.is_empty() {
        "none".to_owned()
    } else {
        model
            .status
            .required_intents
            .iter()
            .map(|intent| format!(r#"<code>{}</code>"#, escape_html(intent)))
            .collect::<Vec<_>>()
            .join("")
    };

    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Runtime Settings</h2><span>{write_mode}</span></div>
            <dl class="kv">
              <div><dt>Instance</dt><dd>{instance}</dd></div>
              <div><dt>Environment</dt><dd>{environment}</dd></div>
              <div><dt>Bind address</dt><dd>{bind}</dd></div>
              <div><dt>Admin mode</dt><dd>{admin_mode}</dd></div>
              <div><dt>Health</dt><dd>{health}</dd></div>
              <div><dt>Database</dt><dd>{database}</dd></div>
              <div><dt>Discord configured</dt><dd>{discord}</dd></div>
              <div><dt>Required intents</dt><dd class="intent-list">{intents}</dd></div>
            </dl>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Discord OAuth</h2><span>callback</span></div>
              <dl class="kv">
                <div><dt>Redirect URL</dt><dd><code>{callback_url}</code></dd></div>
                <div><dt>Frontend access</dt><dd>{rbac_roles} RBAC roles, owner bypass {owner_bypass}</dd></div>
              </dl>
              <p class="empty">Secrets stay in server environment configuration and are never rendered back into the dashboard.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Current Guild</h2><span>{guild}</span></div>
              <dl class="kv">
                <div><dt>Channels</dt><dd>{channels}</dd></div>
                <div><dt>Roles</dt><dd>{roles}</dd></div>
                <div><dt>Modules</dt><dd>{enabled_modules}/{modules} enabled</dd></div>
                <div><dt>Webhooks</dt><dd>{webhook_ready}/{webhook_total} ready</dd></div>
                <div><dt>Translation</dt><dd>{translation_groups} groups, {translation_routes} routes</dd></div>
                <div><dt>Events</dt><dd>{event_series} recurring series</dd></div>
              </dl>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Operations</h2><span>quick links</span></div>
            <div class="settings-link-grid">
              {links}
            </div>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Privacy and Data</h2><span>TJX</span></div>
              <div class="guide-grid">
                <div><strong>No advertising trackers</strong><p>TJARVIS stores operational Discord ids, configuration, jobs, audit logs, and delivery metadata only for enabled server features.</p></div>
                <div><strong>Owner controlled</strong><p>The server owner controls enabled modules, channels, webhooks, backups, and retention in this self-hosted deployment.</p></div>
                <div><strong>Legal pages</strong><p>Privacy and GDPR pages are linked in the footer and describe the current data posture.</p></div>
                <div><strong>Backups</strong><p>Backup verification status is visible from the Backups page before relying on restore safety.</p></div>
              </div>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Recent Settings Logs</h2><span>{log_count} events</span></div>
              {logs}
            </article>
          </div>
        </div>
        "#,
        write_mode = escape_html(&model.status.write_mode),
        instance = escape_html(&model.status.instance_name),
        environment = escape_html(&model.status.environment),
        bind = escape_html(&model.status.bind_addr),
        admin_mode = escape_html(&model.status.admin_mode),
        health = escape_html(&model.status.health_status),
        database = if model.status.database_ready {
            "ready"
        } else {
            "blocked"
        },
        discord = if model.status.discord_configured {
            "yes"
        } else {
            "no"
        },
        intents = intents,
        callback_url = escape_html(&callback_url),
        rbac_roles = model.admin_rbac.role_ids.len(),
        owner_bypass = if model.admin_rbac.owner_bypass {
            "on"
        } else {
            "off"
        },
        guild = escape_html(&model.guild_id),
        channels = model.channels.len(),
        roles = model.roles.len(),
        enabled_modules = model.modules.iter().filter(|module| module.enabled).count(),
        modules = model.modules.len(),
        webhook_ready = model.webhook_ready_count,
        webhook_total = model.webhook_count,
        translation_groups = model.translation_group_count,
        translation_routes = model.translation_route_count,
        event_series = model.event_series.len(),
        links = render_settings_links(model),
        log_count = model.audit_events.len(),
        logs = render_audit_list(model, 8),
    )
}

fn render_settings_links(model: &AdminUiModel) -> String {
    [
        (
            AdminPage::Setup,
            "Access",
            "Discord OAuth, owner bypass, and admin roles.",
        ),
        (
            AdminPage::Channels,
            "Discord Sync",
            "Refresh channels, roles, and permission cache.",
        ),
        (
            AdminPage::Modules,
            "Modules",
            "Enable, disable, and inspect dashboard modules.",
        ),
        (
            AdminPage::Doctor,
            "Doctor",
            "Fix blocking Discord permission issues.",
        ),
        (
            AdminPage::Backups,
            "Backups",
            "Review backup freshness and verification.",
        ),
        (
            AdminPage::Guide,
            "Guide",
            "Read the complete operating manual.",
        ),
    ]
    .iter()
    .map(|(page, title, copy)| {
        format!(
            r#"
            <a class="settings-link-card" href="/admin/{slug}?guild_id={guild_id}">
              <span>{icon}</span>
              <strong>{title}</strong>
              <small>{copy}</small>
            </a>
            "#,
            slug = page.slug(),
            guild_id = escape_html(&model.guild_id),
            icon = nav_icon(*page),
            title = escape_html(title),
            copy = escape_html(copy),
        )
    })
    .collect::<String>()
}

fn render_translation(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Mesh Setup</h2><span>{channel_count} cached channels</span></div>
            <dl class="kv">
              <div><dt>Routes</dt><dd>{routes}</dd></div>
              <div><dt>Groups</dt><dd>{groups}</dd></div>
              <div><dt>Mesh issues</dt><dd>{mesh_issues}</dd></div>
              <div><dt>Blocked mesh issues</dt><dd>{mesh_blocked}</dd></div>
              <div><dt>Webhook readiness</dt><dd>{ready}/{total} ready</dd></div>
              <div><dt>Permission readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
            </dl>
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Live Translation Flow</h2><span>mesh ready path</span></div>
            <div class="guide-grid">
              <div><strong>Sync</strong><p>Pull the current Discord channels so each server can choose its own language rooms.</p></div>
              <div><strong>Provider</strong><p>Run the provider test before creating routes so translation errors are visible early.</p></div>
              <div><strong>Group</strong><p>Select two or more channels, give each one a language code, then save the mesh group.</p></div>
              <div><strong>Verify</strong><p>Use group tests and webhook readiness before asking members to rely on live translation.</p></div>
            </div>
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Mesh Builder</h2><span>suggested channels</span></div>
            {mesh_builder}
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Mesh Doctor</h2><span>{mesh_status}</span></div>
              <p class="empty">{mesh_copy}</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Provider Test</h2><span>Manual check</span></div>
              {provider_test}
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Mesh Group</h2><span>{channel_count} channels</span></div>
              {group_form}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Create Single Route</h2><span>{routes} routes</span></div>
              {route_form}
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Mesh Groups</h2><span>{groups} groups</span></div>
              {group_table}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Single Routes</h2><span>{routes} routes</span></div>
              {route_table}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Recent Translation Logs</h2><span>{log_count} events</span></div>
            {logs}
          </article>
        </div>
        "#,
        routes = model.translation_route_count,
        groups = model.translation_group_count,
        mesh_issues = model.translation_mesh_issue_count,
        mesh_blocked = model.translation_mesh_blocked_count,
        mesh_status = if model.translation_mesh_blocked_count > 0 {
            "blocked"
        } else if model.translation_mesh_issue_count > 0 {
            "warning"
        } else {
            "ok"
        },
        mesh_copy = if model.translation_mesh_issue_count == 0 {
            "No enabled mesh conflicts detected."
        } else {
            "Review the mesh Doctor API before live fanout."
        },
        channel_count = model.channels.len(),
        write_mode = escape_html(&model.status.write_mode),
        mesh_builder = render_translation_mesh_builder(model),
        provider_test = render_translation_provider_test_form(),
        group_form = render_translation_group_form(model),
        route_form = render_translation_route_form(model),
        group_table = render_translation_group_table(model),
        route_table = render_translation_route_table(model),
        ready = model.webhook_ready_count,
        total = model.webhook_count,
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        log_count = model.audit_events.len(),
        logs = render_audit_list_for_module(model, "translation", 8),
    )
}

fn render_events(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Events Control</h2><span>{event_count} events</span></div>
            <dl class="kv">
              <div><dt>Sources</dt><dd>{source_count}</dd></div>
              <div><dt>Enabled sources</dt><dd>{enabled_sources}</dd></div>
              <div><dt>Recurring series</dt><dd>{series_count}</dd></div>
              <div><dt>Scheduled posts</dt><dd>{scheduled_count}</dd></div>
              <div><dt>Event reminders</dt><dd>{reminder_count}</dd></div>
              <div><dt>Text channels</dt><dd>{channel_count}</dd></div>
              <div><dt>Write mode</dt><dd>{write_mode}</dd></div>
              <div><dt>Permission readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
            </dl>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Create Event Source</h2><span>JSON or ICS</span></div>
              {source_form}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Calendar</h2><span>upcoming week</span></div>
            {calendar}
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Recurring Calendar</h2><span>weekly / bi / tri</span></div>
              {series_form}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Discord Preview</h2><span>Live composer</span></div>
              {preview}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Recurring Event Series</h2><span>{series_count} series</span></div>
            {series_table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>One-shot Announcement</h2><span>{scheduled_count} queued/history</span></div>
            {announcement_form}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Event Sources</h2><span>{source_count} sources</span></div>
            {source_table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Event Browser</h2><span>{event_count} events</span></div>
            {event_table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Scheduled Announcements</h2><span>{scheduled_count} rows</span></div>
            {scheduled_table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Event Reminders</h2><span>{reminder_count} rows</span></div>
            {reminder_table}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Recent Event Logs</h2><span>{log_count} events</span></div>
            {logs}
          </article>
        </div>
        "#,
        event_count = model.events.len(),
        source_count = model.event_sources.len(),
        series_count = model.event_series.len(),
        enabled_sources = model
            .event_sources
            .iter()
            .filter(|source| source.enabled)
            .count(),
        scheduled_count = model.scheduled_announcements.len(),
        reminder_count = model.event_reminders.len(),
        channel_count = text_channel_count(model),
        write_mode = escape_html(&model.status.write_mode),
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        source_form = render_event_source_form(model),
        calendar = render_event_calendar(model),
        series_form = render_event_series_form(model),
        announcement_form = render_scheduled_announcement_form(model),
        preview = render_event_discord_preview(model),
        series_table = render_event_series_table(model),
        source_table = render_event_source_table(model),
        event_table = render_event_table(model),
        scheduled_table = render_scheduled_announcement_table(model),
        reminder_table = render_event_reminder_table(model),
        log_count = model.audit_events.len(),
        logs = render_audit_list_for_module(model, "events", 8),
    )
}

fn render_onboarding(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Arrivals and Departures</h2><span>{rule_count} rules</span></div>
            <dl class="kv">
              <div><dt>Welcome rules</dt><dd>{welcome_count}</dd></div>
              <div><dt>Departure rules</dt><dd>{goodbye_count}</dd></div>
              <div><dt>Auto roles</dt><dd>{autorole_count}</dd></div>
              <div><dt>Enabled rules</dt><dd>{enabled_count}</dd></div>
              <div><dt>Synced roles</dt><dd>{role_count}</dd></div>
              <div><dt>Text channels</dt><dd>{channel_count}</dd></div>
              <div><dt>Members intent</dt><dd>{member_intent}</dd></div>
              <div><dt>Write mode</dt><dd>{write_mode}</dd></div>
            </dl>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <div class="form-grid three">
                <label><span>Test user id</span><input id="tj-onboarding-test-user-id" value="123456789012345678" inputmode="numeric"/></label>
                <label><span>Test username</span><input id="tj-onboarding-test-username" value="Terry"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Message Identity</h2><span>Webhook aliases</span></div>
              <p class="empty">Aliases are stored with each rule and sent as webhook username overrides when the live executor is armed.</p>
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Welcome Rule</h2><span>Arrivals</span></div>
              {welcome_form}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Create Departure Rule</h2><span>Departures</span></div>
              {goodbye_form}
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Discord Preview</h2><span>arrival</span></div>
              {welcome_preview}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Discord Preview</h2><span>departure</span></div>
              {goodbye_preview}
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Auto Role</h2><span>Arrivals</span></div>
              {autorole_form}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Auto Role Rules</h2><span>{autorole_count} rules</span></div>
              {autorole_table}
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Welcome Rules</h2><span>{welcome_count} rules</span></div>
              {welcome_table}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Departure Rules</h2><span>{goodbye_count} rules</span></div>
              {goodbye_table}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Auto Role Assignments</h2><span>{assignment_count} recent</span></div>
            {autorole_assignments}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Recent Onboarding Logs</h2><span>{log_count} events</span></div>
            {logs}
          </article>
        </div>
        "#,
        rule_count = model.welcome_rules.len() + model.goodbye_rules.len(),
        welcome_count = model.welcome_rules.len(),
        goodbye_count = model.goodbye_rules.len(),
        autorole_count = model.autorole_rules.len(),
        assignment_count = model.autorole_assignments.len(),
        role_count = model.roles.len(),
        enabled_count = model
            .welcome_rules
            .iter()
            .chain(model.goodbye_rules.iter())
            .filter(|rule| rule.enabled)
            .count()
            + model
                .autorole_rules
                .iter()
                .filter(|rule| rule.enabled)
                .count(),
        channel_count = text_channel_count(model),
        member_intent = if model
            .status
            .required_intents
            .iter()
            .any(|intent| intent == "GUILD_MEMBERS")
        {
            "required"
        } else {
            "not requested"
        },
        write_mode = escape_html(&model.status.write_mode),
        welcome_form = render_onboarding_rule_form(
            model,
            "create-welcome-rule",
            "Arrivals channel",
            "Welcome messages default to arrival, welcome, or join channels when they exist.",
            "TJARVIS Arrivals",
            "Welcome {mention}!",
            &[
                "arrivals",
                "arrival",
                "welcome",
                "welcomes",
                "new-members",
                "joins",
                "join",
            ],
        ),
        welcome_preview = render_module_discord_preview(
            "tj-welcome-preview",
            "TJARVIS Arrivals",
            "Welcome to the server",
            "Arrival message",
            "Posting to the selected channel.",
            "Welcome @Terry!",
            "No role mention",
        ),
        goodbye_form = render_onboarding_rule_form(
            model,
            "create-goodbye-rule",
            "Departures channel",
            "Departure messages default to goodbye, leavers, or farewell channels when they exist.",
            "TJARVIS Departures",
            "{username} left the server.",
            &[
                "departures",
                "departure",
                "goodbye",
                "goodbyes",
                "leavers",
                "leaver",
                "farewell",
                "farewells",
            ],
        ),
        goodbye_preview = render_module_discord_preview(
            "tj-goodbye-preview",
            "TJARVIS Departures",
            "Member departed",
            "Departure message",
            "Posting to the selected channel.",
            "Terry left the server.",
            "No role mention",
        ),
        autorole_form = render_autorole_rule_form(model),
        autorole_table = render_autorole_rule_table(model),
        autorole_assignments = render_autorole_assignment_table(model),
        welcome_table = render_onboarding_rule_table(model, "welcome", &model.welcome_rules),
        goodbye_table = render_onboarding_rule_table(model, "goodbye", &model.goodbye_rules),
        log_count = model.audit_events.len(),
        logs = render_audit_list_for_module(model, "onboarding", 8),
    )
}

fn render_translation_provider_test_form() -> String {
    r#"
        <form class="stack" data-tj-action="test-translation-provider">
          <div class="form-grid two">
            <label><span>From</span><input name="source_language" value="en" required maxlength="16"/></label>
            <label><span>To</span><input name="target_language" value="fr" required maxlength="16"/></label>
          </div>
          <label><span>Sample text</span><textarea name="text" rows="4" required>TJARVIS translation mesh is online.</textarea></label>
          <button class="table-action" type="submit">Test translation</button>
          <pre class="translation-test-output" id="tj-translation-test-output">Translated text will appear here.</pre>
        </form>
        "#
    .to_owned()
}

fn render_translation_mesh_builder(model: &AdminUiModel) -> String {
    let suggestions = [
        (
            "English",
            "en",
            &["english", "en", "general", "translation", "translate"][..],
        ),
        (
            "French",
            "fr",
            &["french", "fr", "francais", "translation"][..],
        ),
        (
            "German",
            "de",
            &["german", "de", "deutsch", "translation"][..],
        ),
        (
            "Spanish",
            "es",
            &["spanish", "es", "espanol", "translation"][..],
        ),
        (
            "Portuguese",
            "pt",
            &["portuguese", "pt", "brasil", "brazil", "translation"][..],
        ),
        (
            "Polish",
            "pl",
            &["polish", "pl", "polski", "translation"][..],
        ),
    ];

    let mut selected_pairs = Vec::<(String, String)>::new();
    let cards = suggestions
        .iter()
        .map(|(label, language, names)| {
            let channel = default_channel_id(model, names).and_then(|channel_id| {
                model
                    .channels
                    .iter()
                    .find(|channel| channel.channel_id == channel_id)
            });
            let (channel_name, channel_id, state, state_class) = channel
                .map(|channel| {
                    if !selected_pairs
                        .iter()
                        .any(|(existing_id, _)| existing_id == &channel.channel_id)
                    {
                        selected_pairs.push((channel.channel_id.clone(), (*language).to_owned()));
                    }
                    let (readiness, _) = channel_readiness(channel);
                    (
                        channel
                            .name
                            .as_deref()
                            .unwrap_or("unknown channel")
                            .to_owned(),
                        channel.channel_id.clone(),
                        readiness_text(readiness).to_owned(),
                        readiness_class(readiness).to_owned(),
                    )
                })
                .unwrap_or_else(|| {
                    (
                        "No close match".to_owned(),
                        "create or rename a channel".to_owned(),
                        "Missing".to_owned(),
                        "state warn".to_owned(),
                    )
                });
            format!(
                r#"
                <section class="mesh-builder-card">
                  <div><strong>{label}</strong><span>{language}</span></div>
                  <p>{channel_name}</p>
                  <small>{channel_id}</small>
                  <span class="{state_class}">{state}</span>
                </section>
                "#,
                label = escape_html(label),
                language = escape_html(language),
                channel_name = escape_html(&channel_name),
                channel_id = escape_html(&channel_id),
                state_class = state_class,
                state = escape_html(&state),
            )
        })
        .collect::<String>();

    let channel_payload = selected_pairs
        .iter()
        .map(|(channel_id, language)| format!("{channel_id}:{language}"))
        .collect::<Vec<_>>()
        .join(",");
    let action = if selected_pairs.len() >= 2 {
        format!(
            r#"<button class="table-action" type="button" data-tj-action="apply-translation-suggestion" data-name="Live Translation Mesh" data-channels="{channels}">Use suggested mesh</button>"#,
            channels = escape_html(&channel_payload)
        )
    } else {
        r#"<span class="module-fixed">need two matches</span>"#.to_owned()
    };

    format!(
        r#"
        <div class="mesh-builder">
          <p class="empty">Suggested picks come from synced channel names. Use the suggestion to fill the mesh form, then review languages and save.</p>
          <div class="mesh-builder-grid">{cards}</div>
          <div class="module-control-actions">
            {action}
            <a class="table-action subtle" href="/admin/channels?guild_id={guild_id}">Open channels</a>
          </div>
        </div>
        "#,
        cards = cards,
        action = action,
        guild_id = escape_html(&model.guild_id),
    )
}

fn render_translation_group_form(model: &AdminUiModel) -> String {
    if model.channels.is_empty() {
        return r#"<p class="empty">Run Discord channel sync before creating a mesh group.</p>"#
            .to_owned();
    }

    let channel_count = model
        .channels
        .iter()
        .filter(|channel| {
            matches!(
                channel.kind.as_str(),
                "text" | "announcement" | "forum" | "media"
            )
        })
        .count();
    let rows = model
        .channels
        .iter()
        .filter(|channel| {
            matches!(
                channel.kind.as_str(),
                "text" | "announcement" | "forum" | "media"
            )
        })
        .map(|channel| {
            let name = channel.name.as_deref().unwrap_or("unknown");
            let search = format!("{} {}", name, channel.channel_id);
            format!(
                r#"
                <label class="mesh-channel" data-mesh-channel-row data-channel-id="{channel_id}" data-mesh-channel-search="{search}">
                  <input type="checkbox" name="channel_id" value="{channel_id}"/>
                  <span>{name}<small>{channel_id}</small></span>
                  <input name="language_{channel_id}" placeholder="en" maxlength="16"/>
                </label>
                "#,
                channel_id = escape_html(&channel.channel_id),
                search = escape_html(&search),
                name = escape_html(name),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <form class="stack" data-tj-action="create-group" data-guild-id="{guild_id}">
          <label><span>Name</span><input name="name" required maxlength="80"/></label>
          <label><span>Find channel</span><input type="search" data-tj-mesh-filter placeholder="Search synced channels"/></label>
          <p class="empty" data-tj-mesh-filter-state>{channel_count} channels visible.</p>
          <div class="mesh-list">{rows}</div>
          <button class="table-action" type="submit">Create group</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channel_count = channel_count,
        rows = rows,
    )
}

fn render_translation_route_form(model: &AdminUiModel) -> String {
    if model.channels.len() < 2 {
        return r#"<p class="empty">At least two cached channels are required.</p>"#.to_owned();
    }

    let source_preferred = &["english", "en", "general", "translation", "translate"][..];
    let target_preferred = &["french", "fr", "francais", "translation"][..];
    let source_default = default_channel_id(model, source_preferred);
    let mut target_default = default_channel_id(model, target_preferred);
    if source_default == target_default {
        target_default = model
            .channels
            .iter()
            .filter(|channel| is_post_channel(channel))
            .map(|channel| channel.channel_id.as_str())
            .find(|channel_id| Some(*channel_id) != source_default);
    }
    format!(
        r#"
        <form class="stack" data-tj-action="create-route" data-guild-id="{guild_id}">
          <div class="form-grid two">
            {source_picker}
            {target_picker}
          </div>
          <label><span>Source channel</span><select name="source_channel_id">{source_options}</select></label>
          <label><span>Source language</span><input name="source_language" value="en" required maxlength="16"/></label>
          <label><span>Target channel</span><select name="target_channel_id">{target_options}</select></label>
          <label><span>Target language</span><input name="target_language" value="fr" required maxlength="16"/></label>
          <button class="table-action" type="submit">Create route</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        source_picker = render_channel_picker_summary(
            model,
            "Source language channel",
            "Suggested source defaults to English, general, or translation rooms.",
            source_preferred,
        ),
        target_picker = render_channel_picker_summary(
            model,
            "Target language channel",
            "Suggested target defaults to French or nearby translation rooms.",
            target_preferred,
        ),
        source_options = render_channel_options(model, source_default),
        target_options = render_channel_options(model, target_default),
    )
}

fn render_translation_group_table(model: &AdminUiModel) -> String {
    let rows = model
        .translation_groups
        .iter()
        .map(|group| {
            let channels = group
                .channels
                .iter()
                .map(|channel| {
                    format!(
                        "{}:{}",
                        channel_label(model, &channel.channel_id),
                        escape_html(&channel.language)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                r#"
                <tr>
                  <td><strong>{name}</strong><small>{id}</small></td>
                  <td>{enabled}</td>
                  <td>{channels}</td>
                  <td>{updated}</td>
                  <td class="actions">
                    <button class="table-action" type="button" data-tj-action="patch-group" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                    <button class="table-action" type="button" data-tj-action="test-group" data-id="{id}">Test</button>
                    <button class="table-action danger" type="button" data-tj-action="delete-group" data-id="{id}">Delete</button>
                  </td>
                </tr>
                "#,
                name = escape_html(&group.name),
                id = escape_html(&group.id),
                enabled = if group.enabled { "enabled" } else { "disabled" },
                channels = channels,
                updated = fmt_time(Some(group.updated_at)),
                next_enabled = if group.enabled { "false" } else { "true" },
                toggle = if group.enabled { "Disable" } else { "Enable" },
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No mesh groups found.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table>
                <thead><tr><th>Group</th><th>State</th><th>Channels</th><th>Updated</th><th>Actions</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn render_translation_route_table(model: &AdminUiModel) -> String {
    let rows = model
        .translation_routes
        .iter()
        .map(|route| {
            format!(
                r#"
                <tr>
                  <td><strong>{source}</strong><small>{source_id} / {source_language}</small></td>
                  <td><strong>{target}</strong><small>{target_id} / {target_language}</small></td>
                  <td>{enabled}</td>
                  <td>{updated}</td>
                  <td class="actions">
                    <button class="table-action" type="button" data-tj-action="patch-route" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                    <button class="table-action" type="button" data-tj-action="test-route" data-id="{id}">Test</button>
                    <button class="table-action danger" type="button" data-tj-action="delete-route" data-id="{id}">Delete</button>
                  </td>
                </tr>
                "#,
                source = channel_label(model, &route.source_channel_id),
                source_id = escape_html(&route.source_channel_id),
                source_language = escape_html(&route.source_language),
                target = channel_label(model, &route.target_channel_id),
                target_id = escape_html(&route.target_channel_id),
                target_language = escape_html(&route.target_language),
                enabled = if route.enabled { "enabled" } else { "disabled" },
                updated = fmt_time(Some(route.updated_at)),
                id = escape_html(&route.id),
                next_enabled = if route.enabled { "false" } else { "true" },
                toggle = if route.enabled { "Disable" } else { "Enable" },
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No single routes found.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table>
                <thead><tr><th>Source</th><th>Target</th><th>State</th><th>Updated</th><th>Actions</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn render_event_source_form(model: &AdminUiModel) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before creating event automation.</p>"#
            .to_owned();
    }

    let preferred_channel_names = &["events", "event", "calendar", "schedule"][..];
    format!(
        r#"
        <form class="stack" data-tj-action="create-event-source" data-guild-id="{guild_id}">
          <label><span>Name</span><input name="name" required maxlength="100" placeholder="Community calendar"/></label>
          <label><span>Kind</span><select name="source_kind"><option value="json">JSON</option><option value="ics">ICS</option></select></label>
          <label><span>Feed URL</span><input name="feed_url" placeholder="https://example.com/events.ics"/></label>
          <label><span>Inline feed payload</span><textarea name="feed_payload" rows="5" placeholder="{{&quot;events&quot;:[...]}}"></textarea></label>
          {channel_picker}
          <label><span>Default announcement channel</span><select name="announcement_channel_id">{channels}</select></label>
          <label><span>Alias</span><input name="alias" value="TJARVIS Events" maxlength="80"/></label>
          <label><span>Avatar URL</span><input name="avatar_url" placeholder="https://..."/></label>
          <button class="table-action" type="submit">Create source</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channel_picker = render_channel_picker_summary(
            model,
            "Event source channel",
            "Fuzzy default for event imports. Saving will prepare the selected channel for webhook delivery.",
            preferred_channel_names,
        ),
        channels = render_channel_options(model, default_channel_id(model, preferred_channel_names)),
    )
}

fn render_event_calendar(model: &AdminUiModel) -> String {
    let now = Utc::now();
    let today = now.date_naive();
    let week_start = today - chrono::Duration::days(today.weekday().num_days_from_monday() as i64);
    let week_end = week_start + chrono::Duration::days(6);

    let cells = (0..7)
        .map(|offset| {
            let date = week_start + chrono::Duration::days(offset);
            let day_number = date.weekday().number_from_monday() as i32;
            let day_class = if date == today {
                "calendar-day today"
            } else {
                "calendar-day"
            };
            let mut items = Vec::new();
            let mut events = model
                .events
                .iter()
                .filter(|event| event.starts_at.date_naive() == date)
                .collect::<Vec<_>>();
            events.sort_by_key(|event| event.starts_at);
            for event in events.iter().take(5) {
                items.push(format!(
                    r#"<li><span class="calendar-entry-type event">Event</span><strong>{title}</strong><small>{time}{location}</small></li>"#,
                    title = escape_html(&event.title),
                    time = escape_html(&event.starts_at.format("%H:%M UTC").to_string()),
                    location = event
                        .location
                        .as_deref()
                        .map(|location| format!(" · {}", escape_html(location)))
                        .unwrap_or_default(),
                ));
            }

            let mut announcements = model
                .scheduled_announcements
                .iter()
                .filter(|announcement| announcement.scheduled_for.date_naive() == date)
                .collect::<Vec<_>>();
            announcements.sort_by_key(|announcement| announcement.scheduled_for);
            for announcement in announcements.iter().take(3) {
                items.push(format!(
                    r#"<li><span class="calendar-entry-type post">Post</span><strong>Scheduled announcement</strong><small>{time} - {channel}</small></li>"#,
                    time = escape_html(&announcement.scheduled_for.format("%H:%M UTC").to_string()),
                    channel = channel_option_label(model, &announcement.channel_id),
                ));
            }

            let mut reminders = model
                .event_reminders
                .iter()
                .filter(|reminder| reminder.remind_at.date_naive() == date)
                .collect::<Vec<_>>();
            reminders.sort_by_key(|reminder| reminder.remind_at);
            for reminder in reminders.iter().take(3) {
                let channel = reminder
                    .channel_id
                    .as_deref()
                    .map(|channel_id| channel_option_label(model, channel_id))
                    .unwrap_or_else(|| "no channel".to_owned());
                items.push(format!(
                    r#"<li><span class="calendar-entry-type reminder">Reminder</span><strong>{title}</strong><small>{time} - {channel}</small></li>"#,
                    title = escape_html(&reminder.title),
                    time = escape_html(&reminder.remind_at.format("%H:%M UTC").to_string()),
                    channel = channel,
                ));
            }

            let series = model
                .event_series
                .iter()
                .filter(|series| series.enabled && series.send_weekday == day_number)
                .take(3)
                .map(|series| {
                    format!(
                        r#"<li><span class="calendar-entry-type series">Series</span><strong>{name}</strong><small>{time} {timezone} - {cadence} - {channel}</small></li>"#,
                        name = escape_html(&series.name),
                        time = escape_html(&series.send_time),
                        timezone = escape_html(&series.timezone),
                        cadence = escape_html(&series.cadence),
                        channel = channel_option_label(model, &series.channel_id),
                    )
                })
                .collect::<Vec<_>>();
            items.extend(series);

            let items = if items.is_empty() {
                r#"<p class="calendar-empty">No activity</p>"#.to_owned()
            } else {
                format!(r#"<ul>{}</ul>"#, items.join(""))
            };
            format!(
                r#"
                <section class="{day_class}">
                  <div class="calendar-day__head">
                    <h3>{day}</h3>
                    <span>{date}</span>
                  </div>
                  {items}
                </section>
                "#,
                day_class = day_class,
                day = escape_html(&date.format("%a").to_string()),
                date = escape_html(&date.format("%b %-d").to_string()),
                items = items,
            )
        })
        .collect::<String>();

    let empty_hint = if model.events.is_empty()
        && model.event_series.is_empty()
        && model.scheduled_announcements.is_empty()
        && model.event_reminders.is_empty()
    {
        r#"<p class="calendar-hint">Nothing is scheduled yet. Create a recurring series below, or add an event source and ingest it.</p>"#
            .to_owned()
    } else {
        String::new()
    };

    format!(
        r#"
        <div class="calendar-toolbar">
          <div>
            <strong>Current Week</strong>
            <span>{start} - {end} UTC</span>
          </div>
          <div class="calendar-legend">
            <span>Events {events}</span>
            <span>Series {series}</span>
            <span>Posts {posts}</span>
            <span>Reminders {reminders}</span>
          </div>
        </div>
        {empty_hint}
        <div class="calendar-grid">{cells}</div>
        "#,
        start = escape_html(&week_start.format("%b %-d").to_string()),
        end = escape_html(&week_end.format("%b %-d, %Y").to_string()),
        events = model.events.len(),
        series = model.event_series.len(),
        posts = model.scheduled_announcements.len(),
        reminders = model.event_reminders.len(),
        empty_hint = empty_hint,
        cells = cells,
    )
}

fn render_event_series_form(model: &AdminUiModel) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before creating recurring calendars.</p>"#
            .to_owned();
    }
    let today = Utc::now().date_naive().to_string();
    let preferred_channel_names = &["events", "event", "calendar", "schedule"][..];

    format!(
        r#"
        <form class="stack" data-tj-action="create-event-series" data-guild-id="{guild_id}">
          {channel_picker}
          <div class="form-grid three">
            <label><span>Series name</span><input name="name" required maxlength="100" value="Week Ahead"/></label>
            <label><span>Channel</span><select name="channel_id">{channels}</select></label>
            <label><span>Cadence</span><select name="cadence"><option value="daily">Daily</option><option value="weekly">Weekly</option><option value="biweekly">Biweekly</option><option value="triweekly">Triweekly</option></select></label>
            <label><span>Timezone</span><input name="timezone" value="UTC" placeholder="Europe/London"/></label>
            <label><span>Send day</span><select name="send_weekday">{weekdays}</select></label>
            <label><span>Send time</span><input name="send_time" type="time" value="00:00"/></label>
            <label><span>Start date</span><input name="start_date" type="date" value="{today}" required/></label>
            <label><span>End date</span><input name="end_date" type="date"/></label>
            <label><span>Role mention</span><select name="mention_role_id"><option value="">None</option>{roles}</select></label>
          </div>
          <div class="form-grid three">
            <label><span>Alias</span><input name="alias" value="TJARVIS Events" maxlength="80"/></label>
            <label><span>Avatar URL</span><input name="avatar_url" placeholder="https://..."/></label>
            <label><span>One-line message</span><input name="line" value="Here is what is coming up."/></label>
          </div>
          <div class="form-grid two">
            <label><span>Heading</span><input name="heading" value="This Week" maxlength="120"/></label>
            <label><span>Subheading</span><input name="subheading" value="Week ahead activities" maxlength="180"/></label>
          </div>
          <div class="calendar-days">
            {days}
          </div>
          <div class="reminder-options">
            <label><input type="checkbox" name="reminder_offset" value="1"/> 1 min</label>
            <label><input type="checkbox" name="reminder_offset" value="10" checked/> 10 min</label>
            <label><input type="checkbox" name="reminder_offset" value="30"/> 30 min</label>
            <label><input type="checkbox" name="reminder_offset" value="60"/> 1 hour</label>
            <label><span>Custom mins</span><input name="custom_reminders" placeholder="5, 120"/></label>
          </div>
          <button class="table-action" type="submit">Create recurring series</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channel_picker = render_channel_picker_summary(
            model,
            "Recurring events channel",
            "Weekly, biweekly, and triweekly posts default to the closest event or calendar channel.",
            preferred_channel_names,
        ),
        channels = render_channel_options(model, default_channel_id(model, preferred_channel_names)),
        weekdays = render_weekday_options(1),
        roles = render_role_options(model, None),
        days = render_event_day_inputs(),
        today = today,
    )
}

fn render_scheduled_announcement_form(model: &AdminUiModel) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before scheduling announcements.</p>"#
            .to_owned();
    }

    let preferred_channel_names = &["events", "event", "calendar", "schedule"][..];
    format!(
        r#"
        <form class="stack" data-tj-action="create-scheduled-announcement" data-guild-id="{guild_id}">
          {channel_picker}
          <label><span>Channel</span><select name="channel_id">{channels}</select></label>
          <label><span>Scheduled for</span><input name="scheduled_for" type="datetime-local" required/></label>
          <label><span>Role mention</span><select name="mention_role_id"><option value="">None</option>{roles}</select></label>
          <label><span>Alias</span><input name="alias" value="TJARVIS Events" maxlength="80"/></label>
          <label><span>Avatar URL</span><input name="avatar_url" placeholder="https://..."/></label>
          <label><span>Heading</span><input name="heading" value="This Week" maxlength="120"/></label>
          <label><span>Subheading</span><input name="subheading" value="Week ahead activities" maxlength="180"/></label>
          <label><span>One-line message</span><input name="line" placeholder="Doors open 15 minutes early."/></label>
          <label><span>Activity list</span><textarea name="content" rows="5" required placeholder="Monday 20:00 - Community night&#10;Wednesday 19:30 - Clips review"></textarea></label>
          <button class="table-action" type="submit">Schedule post</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        channel_picker = render_channel_picker_summary(
            model,
            "Scheduled post channel",
            "One-shot announcements use the same synced channel picker and webhook readiness path.",
            preferred_channel_names,
        ),
        channels =
            render_channel_options(model, default_channel_id(model, preferred_channel_names)),
        roles = render_role_options(model, None),
    )
}

fn render_event_day_inputs() -> String {
    [
        ("monday", "Monday"),
        ("tuesday", "Tuesday"),
        ("wednesday", "Wednesday"),
        ("thursday", "Thursday"),
        ("friday", "Friday"),
        ("saturday", "Saturday"),
        ("sunday", "Sunday"),
    ]
    .into_iter()
    .map(|(key, label)| {
        format!(
            r#"
            <label class="day-card">
              <span>{label}</span>
              <textarea name="activity_{key}" rows="3" placeholder="20:00 - Community event"></textarea>
            </label>
            "#,
            key = key,
            label = label,
        )
    })
    .collect::<String>()
}

fn render_weekday_options(selected: i32) -> String {
    [
        (1, "Monday"),
        (2, "Tuesday"),
        (3, "Wednesday"),
        (4, "Thursday"),
        (5, "Friday"),
        (6, "Saturday"),
        (7, "Sunday"),
    ]
    .into_iter()
    .map(|(value, label)| {
        format!(
            r#"<option value="{value}" {selected_attr}>{label}</option>"#,
            value = value,
            label = label,
            selected_attr = if value == selected { "selected" } else { "" },
        )
    })
    .collect::<String>()
}

fn weekday_label(day: i32) -> &'static str {
    match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "Unknown",
    }
}

fn render_event_discord_preview(model: &AdminUiModel) -> String {
    let role_hint = model
        .roles
        .iter()
        .find(|role| role.name.as_deref() != Some("@everyone"))
        .map(|role| format!("@{}", role.name.as_deref().unwrap_or("role")))
        .unwrap_or_else(|| "@role".to_owned());
    format!(
        r#"
        <div class="discord-preview" id="tj-event-preview">
          <div class="discord-preview-sidebar"></div>
          <div class="discord-preview-body">
            <div class="discord-preview-head">
              <span class="discord-avatar">TJ</span>
              <div>
                <strong data-preview-alias>TJARVIS Events</strong>
                <small>Today at 00:00 UTC</small>
              </div>
            </div>
            <div class="discord-mention" data-preview-role>{role}</div>
            <h3 data-preview-heading>This Week</h3>
            <p class="discord-subheading" data-preview-subheading>Week ahead activities</p>
            <p data-preview-line>Doors open 15 minutes early.</p>
            <pre data-preview-content>Monday 20:00 - Community night
Wednesday 19:30 - Clips review</pre>
          </div>
        </div>
        "#,
        role = escape_html(&role_hint),
    )
}

fn render_module_discord_preview(
    id: &str,
    alias: &str,
    heading: &str,
    subheading: &str,
    line: &str,
    content: &str,
    role: &str,
) -> String {
    format!(
        r#"
        <div class="discord-preview module-preview" id="{id}">
          <div class="discord-preview-sidebar"></div>
          <div class="discord-preview-body">
            <div class="discord-preview-head">
              <span class="discord-avatar">TJ</span>
              <div>
                <strong data-module-preview-alias>{alias}</strong>
                <small>Preview in Discord</small>
              </div>
            </div>
            <div class="discord-mention" data-module-preview-role>{role}</div>
            <h3 data-module-preview-heading>{heading}</h3>
            <p class="discord-subheading" data-module-preview-subheading>{subheading}</p>
            <p data-module-preview-line>{line}</p>
            <pre data-module-preview-content>{content}</pre>
          </div>
        </div>
        "#,
        id = escape_html(id),
        alias = escape_html(alias),
        heading = escape_html(heading),
        subheading = escape_html(subheading),
        line = escape_html(line),
        content = escape_html(content),
        role = escape_html(role),
    )
}

fn render_event_series_table(model: &AdminUiModel) -> String {
    if model.event_series.is_empty() {
        return r#"<p class="empty">No recurring event series yet.</p>"#.to_owned();
    }

    let rows = model
        .event_series
        .iter()
        .map(|series| {
            let reminders = if series.reminder_offsets_minutes.is_empty() {
                "none".to_owned()
            } else {
                series
                    .reminder_offsets_minutes
                    .iter()
                    .map(|offset| format!("{offset}m"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let next_enabled = (!series.enabled).to_string();
            let toggle = if series.enabled { "Disable" } else { "Enable" };
            let cadence_detail = if series.cadence == "daily" {
                format!("Every day at {} {}", series.send_time, series.timezone)
            } else {
                format!(
                    "{} at {} {}",
                    weekday_label(series.send_weekday),
                    series.send_time,
                    series.timezone
                )
            };
            format!(
                r#"
                <tr>
                  <td><strong>{name}</strong><small>{id}</small></td>
                  <td>{channel}</td>
                  <td>{cadence}<small>{cadence_detail}</small></td>
                  <td>{reminders}</td>
                  <td>{materialized}</td>
                  <td>{state}</td>
                  <td class="actions">
                    <button class="table-action" type="button" data-tj-action="patch-event-series" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                  </td>
                </tr>
                "#,
                id = escape_html(&series.id),
                name = escape_html(&series.name),
                channel = channel_label(model, &series.channel_id),
                cadence = escape_html(&series.cadence),
                cadence_detail = escape_html(&cadence_detail),
                reminders = escape_html(&reminders),
                materialized = fmt_time(series.materialized_until),
                state = if series.enabled { "enabled" } else { "disabled" },
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Series</th><th>Channel</th><th>Cadence</th><th>Reminders</th><th>Materialized</th><th>State</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_event_source_table(model: &AdminUiModel) -> String {
    if model.event_sources.is_empty() {
        return r#"<p class="empty">No event sources yet.</p>"#.to_owned();
    }

    let rows = model
        .event_sources
        .iter()
        .map(|source| {
            let next_enabled = (!source.enabled).to_string();
            let toggle = if source.enabled { "Disable" } else { "Enable" };
            let channel_id = json_string(&source.config, &["announcement_channel_id", "channel_id"]);
            let channel = channel_id
                .as_deref()
                .map(|id| channel_label(model, id))
                .unwrap_or_else(|| "none".to_owned());
            format!(
                r#"
                <tr>
                  <td>{name}<small>{id}</small></td>
                  <td>{kind}</td>
                  <td>{channel}</td>
                  <td>{alias}</td>
                  <td>{state}</td>
                  <td>{updated}</td>
                  <td>
                    <div class="actions">
                      <button class="table-action" type="button" data-tj-action="patch-event-source" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                      <button class="table-action" type="button" data-tj-action="ingest-event-source" data-id="{id}">Ingest</button>
                    </div>
                  </td>
                </tr>
                "#,
                id = escape_html(&source.id),
                name = escape_html(&source.name),
                kind = escape_html(&source.source_kind),
                channel = channel,
                alias = escape_html(
                    json_string(&source.config, &["alias", "username"])
                        .as_deref()
                        .unwrap_or("none")
                ),
                state = if source.enabled { "enabled" } else { "disabled" },
                updated = fmt_time(Some(source.updated_at)),
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Name</th><th>Kind</th><th>Channel</th><th>Alias</th><th>State</th><th>Updated</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_event_table(model: &AdminUiModel) -> String {
    if model.events.is_empty() {
        return r#"<p class="empty">No ingested events yet.</p>"#.to_owned();
    }

    let rows = model
        .events
        .iter()
        .map(|event| {
            let source = event.event_source_id.as_deref().and_then(|source_id| {
                model
                    .event_sources
                    .iter()
                    .find(|source| source.id == source_id)
            });
            let channel_id = source
                .and_then(|source| {
                    json_string(&source.config, &["announcement_channel_id", "channel_id"])
                });
            let alias = source
                .and_then(|source| json_string(&source.config, &["alias", "username"]))
                .unwrap_or_else(|| "TJARVIS Events".to_owned());
            let avatar_url = source
                .and_then(|source| json_string(&source.config, &["avatar_url"]))
                .unwrap_or_default();
            format!(
                r#"
                <tr data-event-row data-id="{id}">
                  <td>{title}<small>{id}</small></td>
                  <td>{starts}<small>{ends}</small></td>
                  <td>{location}</td>
                  <td>{status}</td>
                  <td>
                    <div class="stack compact">
                      <select name="channel_id">{channels}</select>
                      <input name="alias" value="{alias}" maxlength="80"/>
                      <input name="avatar_url" value="{avatar_url}" placeholder="avatar URL"/>
                      <input name="remind_at" type="datetime-local"/>
                    </div>
                  </td>
                  <td>
                    <div class="actions">
                      <button class="table-action" type="button" data-tj-action="announce-event" data-id="{id}">Announce</button>
                      <button class="table-action" type="button" data-tj-action="create-event-reminder" data-id="{id}">Remind</button>
                    </div>
                  </td>
                </tr>
                "#,
                id = escape_html(&event.event_id),
                title = escape_html(&event.title),
                starts = fmt_time(Some(event.starts_at)),
                ends = event
                    .ends_at
                    .map(|value| format!("ends {}", fmt_time(Some(value))))
                    .unwrap_or_else(|| "no end time".to_owned()),
                location = escape_html(event.location.as_deref().unwrap_or("none")),
                status = escape_html(&event.instance_status),
                channels = render_channel_options(
                    model,
                    channel_id
                        .as_deref()
                        .or_else(|| {
                            default_channel_id(model, &["events", "event", "calendar", "schedule"])
                        }),
                ),
                alias = escape_html(&alias),
                avatar_url = escape_html(&avatar_url),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Event</th><th>When</th><th>Location</th><th>Status</th><th>Post As</th><th>Action</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_scheduled_announcement_table(model: &AdminUiModel) -> String {
    if model.scheduled_announcements.is_empty() {
        return r#"<p class="empty">No scheduled announcements yet.</p>"#.to_owned();
    }

    let rows = model
        .scheduled_announcements
        .iter()
        .map(|announcement| {
            format!(
                r#"
                <tr>
                  <td>{id}<small>job {job}</small></td>
                  <td>{channel}</td>
                  <td>{scheduled}</td>
                  <td>{alias}</td>
                  <td>{status}</td>
                  <td><code>{content}</code></td>
                </tr>
                "#,
                id = escape_html(&announcement.id),
                job = announcement
                    .job_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
                channel = channel_label(model, &announcement.channel_id),
                scheduled = fmt_time(Some(announcement.scheduled_for)),
                alias = escape_html(
                    scheduled_alias(&announcement.content)
                        .as_deref()
                        .unwrap_or("none")
                ),
                status = escape_html(&announcement.status),
                content = escape_html(&scheduled_content_summary(&announcement.content)),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Channel</th><th>Scheduled</th><th>Alias</th><th>Status</th><th>Content</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_event_reminder_table(model: &AdminUiModel) -> String {
    if model.event_reminders.is_empty() {
        return r#"<p class="empty">No event reminders yet.</p>"#.to_owned();
    }

    let rows = model
        .event_reminders
        .iter()
        .map(|reminder| {
            let channel = reminder
                .channel_id
                .as_deref()
                .map(|channel_id| channel_label(model, channel_id))
                .unwrap_or_else(|| "none".to_owned());
            format!(
                r#"
                <tr>
                  <td>{title}<small>{event_id}</small></td>
                  <td>{channel}</td>
                  <td>{remind_at}<small>job {job}</small></td>
                  <td>{alias}</td>
                  <td>{status}</td>
                  <td><code>{content}</code><small>delivery {delivery}</small><small>message {message}</small></td>
                </tr>
                "#,
                title = escape_html(&reminder.title),
                event_id = escape_html(&reminder.event_id),
                channel = channel,
                remind_at = fmt_time(Some(reminder.remind_at)),
                job = reminder
                    .job_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
                alias = escape_html(
                    scheduled_alias(&reminder.content)
                        .as_deref()
                        .unwrap_or("none")
                ),
                status = escape_html(&reminder.status),
                content = escape_html(&scheduled_content_summary(&reminder.content)),
                delivery = reminder
                    .webhook_delivery_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
                message = reminder
                    .message_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Event</th><th>Channel</th><th>Remind At</th><th>Alias</th><th>Status</th><th>Delivery</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_onboarding_rule_form(
    model: &AdminUiModel,
    action: &str,
    picker_title: &str,
    picker_copy: &str,
    default_alias: &str,
    default_content: &str,
    preferred_channel_names: &[&str],
) -> String {
    if text_channel_count(model) == 0 {
        return r#"<p class="empty">Run Discord channel sync before creating onboarding rules.</p>"#
            .to_owned();
    }

    format!(
        r#"
        <form class="stack" data-tj-action="{action}" data-guild-id="{guild_id}">
          {channel_picker}
          <label><span>Channel</span><select name="channel_id">{channels}</select></label>
          <label><span>Alias</span><input name="alias" value="{alias}" maxlength="80"/></label>
          <label><span>Avatar URL</span><input name="avatar_url" placeholder="https://..."/></label>
          <label><span>Message</span><textarea name="content" rows="5" required>{content}</textarea></label>
          <button class="table-action" type="submit">Create rule</button>
        </form>
        "#,
        action = escape_html(action),
        guild_id = escape_html(&model.guild_id),
        channel_picker = render_channel_picker_summary(
            model,
            picker_title,
            picker_copy,
            preferred_channel_names
        ),
        channels =
            render_channel_options(model, default_channel_id(model, preferred_channel_names)),
        alias = escape_html(default_alias),
        content = escape_html(default_content),
    )
}

fn render_onboarding_rule_table(
    model: &AdminUiModel,
    kind: &str,
    rules: &[AdminOnboardingRule],
) -> String {
    if rules.is_empty() {
        return r#"<p class="empty">No rules yet.</p>"#.to_owned();
    }

    let rows = rules
        .iter()
        .map(|rule| {
            let next_enabled = (!rule.enabled).to_string();
            let toggle = if rule.enabled { "Disable" } else { "Enable" };
            format!(
                r#"
                <tr>
                  <td>{id}</td>
                  <td>{channel}</td>
                  <td>{alias}</td>
                  <td>{state}</td>
                  <td><code>{content}</code></td>
                  <td>
                    <div class="actions">
                      <button class="table-action" type="button" data-tj-action="patch-{kind}-rule" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                      <button class="table-action" type="button" data-tj-action="test-{kind}-rule" data-id="{id}">Test</button>
                    </div>
                  </td>
                </tr>
                "#,
                id = escape_html(&rule.id),
                channel = channel_label(model, &rule.channel_id),
                alias = escape_html(
                    json_string(&rule.template, &["alias", "username"])
                        .as_deref()
                        .unwrap_or("none")
                ),
                state = if rule.enabled { "enabled" } else { "disabled" },
                content = escape_html(&rule_content(&rule.template)),
                kind = escape_html(kind),
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Channel</th><th>Alias</th><th>State</th><th>Message</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_autorole_rule_form(model: &AdminUiModel) -> String {
    if model.roles.is_empty() {
        return r#"<p class="empty">Run Discord channel sync before creating auto role rules.</p>"#
            .to_owned();
    }

    format!(
        r#"
        <form class="stack" data-tj-action="create-autorole-rule" data-guild-id="{guild_id}">
          <label><span>Role</span><select name="role_id">{roles}</select></label>
          <button class="table-action" type="submit">Create auto role</button>
        </form>
        "#,
        guild_id = escape_html(&model.guild_id),
        roles = render_role_options(model, None),
    )
}

fn render_autorole_rule_table(model: &AdminUiModel) -> String {
    if model.autorole_rules.is_empty() {
        return r#"<p class="empty">No auto role rules yet.</p>"#.to_owned();
    }

    let rows = model
        .autorole_rules
        .iter()
        .map(|rule| {
            let next_enabled = (!rule.enabled).to_string();
            let toggle = if rule.enabled { "Disable" } else { "Enable" };
            format!(
                r#"
                <tr>
                  <td>{id}</td>
                  <td>{role}</td>
                  <td>{state}</td>
                  <td>{updated}</td>
                  <td>
                    <div class="actions">
                      <button class="table-action" type="button" data-tj-action="patch-autorole-rule" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                      <button class="table-action" type="button" data-tj-action="test-autorole-rule" data-id="{id}">Test</button>
                    </div>
                  </td>
                </tr>
                "#,
                id = escape_html(&rule.id),
                role = role_label(model, &rule.role_id),
                state = if rule.enabled { "enabled" } else { "disabled" },
                updated = fmt_time(Some(rule.updated_at)),
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Role</th><th>State</th><th>Updated</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_autorole_assignment_table(model: &AdminUiModel) -> String {
    if model.autorole_assignments.is_empty() {
        return r#"<p class="empty">No auto role assignments yet.</p>"#.to_owned();
    }

    let rows = model
        .autorole_assignments
        .iter()
        .map(|assignment| {
            format!(
                r#"
                <tr>
                  <td>{id}<small>job {job}</small></td>
                  <td>{user}</td>
                  <td>{role}</td>
                  <td>{status}<small>{mode}</small></td>
                  <td>{created}</td>
                  <td><code>{error}</code></td>
                </tr>
                "#,
                id = escape_html(&assignment.id),
                job = assignment
                    .job_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
                user = escape_html(&assignment.user_id),
                role = role_label(model, &assignment.role_id),
                status = escape_html(&record_status_label(&assignment.status)),
                mode = if assignment.dry_run {
                    "test mode"
                } else {
                    "live"
                },
                created = fmt_time(Some(assignment.created_at)),
                error = escape_html(assignment.error.as_deref().unwrap_or("none")),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>User</th><th>Role</th><th>Status</th><th>Created</th><th>Error</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn text_channel_count(model: &AdminUiModel) -> usize {
    model
        .channels
        .iter()
        .filter(|channel| is_post_channel(channel))
        .count()
}

fn render_channel_options(model: &AdminUiModel, selected: Option<&str>) -> String {
    model
        .channels
        .iter()
        .filter(|channel| is_post_channel(channel))
        .map(|channel| {
            let is_selected = if Some(channel.channel_id.as_str()) == selected {
                " selected"
            } else {
                ""
            };
            format!(
                r#"<option value="{id}"{is_selected}>{name}</option>"#,
                id = escape_html(&channel.channel_id),
                is_selected = is_selected,
                name = channel_option_label(model, &channel.channel_id),
            )
        })
        .collect::<String>()
}

fn render_channel_picker_summary(
    model: &AdminUiModel,
    title: &str,
    copy: &str,
    preferred_names: &[&str],
) -> String {
    let channel = default_channel_id(model, preferred_names).and_then(|channel_id| {
        model
            .channels
            .iter()
            .find(|channel| channel.channel_id == channel_id)
    });
    let total = text_channel_count(model);
    let (channel_name, channel_id, readiness, readiness_class, fix, webhook_state) = channel
        .map(|channel| {
            let (readiness, fix) = channel_readiness(channel);
            let webhook_state = if channel.webhook_healthy {
                "active webhook"
            } else if channel.webhook_exists {
                "webhook record"
            } else if channel.bot_can_manage_webhooks {
                "created on save"
            } else {
                "needs Manage Webhooks"
            };
            (
                channel
                    .name
                    .as_deref()
                    .map(|name| format!("#{name}"))
                    .unwrap_or_else(|| "unknown channel".to_owned()),
                channel.channel_id.clone(),
                readiness_text(readiness).to_owned(),
                readiness_class(readiness).to_owned(),
                fix.to_owned(),
                webhook_state.to_owned(),
            )
        })
        .unwrap_or_else(|| {
            (
                "No close match".to_owned(),
                "sync or create a matching channel".to_owned(),
                "Missing".to_owned(),
                "state warn".to_owned(),
                "The dropdown still lists every synced text channel.".to_owned(),
                "created after selection".to_owned(),
            )
        });

    format!(
        r#"
        <section class="channel-picker-summary">
          <div class="channel-picker-summary__head">
            <strong>{title}</strong>
            <span class="{readiness_class}">{readiness}</span>
          </div>
          <p>{copy}</p>
          <dl>
            <div><dt>Suggested</dt><dd>{channel_name}</dd></div>
            <div><dt>Webhook</dt><dd>{webhook_state}</dd></div>
            <div><dt>Choices</dt><dd>{total} channels</dd></div>
          </dl>
          <small>{channel_id}</small>
          <small>{fix}</small>
        </section>
        "#,
        title = escape_html(title),
        copy = escape_html(copy),
        readiness_class = readiness_class,
        readiness = escape_html(&readiness),
        channel_name = escape_html(&channel_name),
        webhook_state = escape_html(&webhook_state),
        total = total,
        channel_id = escape_html(&channel_id),
        fix = escape_html(&fix),
    )
}

fn is_post_channel(channel: &AdminDiscordChannel) -> bool {
    matches!(channel.kind.as_str(), "text" | "announcement")
}

fn default_channel_id<'a>(model: &'a AdminUiModel, preferred_names: &[&str]) -> Option<&'a str> {
    model
        .channels
        .iter()
        .filter(|channel| is_post_channel(channel))
        .filter_map(|channel| {
            let score = channel
                .name
                .as_deref()
                .map(|name| channel_preference_score(name, preferred_names))
                .unwrap_or_default();
            (score > 0).then_some((score, channel))
        })
        .max_by_key(|(score, channel)| {
            (
                *score,
                channel.position.unwrap_or(i32::MAX).saturating_neg(),
            )
        })
        .map(|(_, channel)| channel.channel_id.as_str())
}

fn channel_preference_score(name: &str, preferred_names: &[&str]) -> i32 {
    let normalized_name = normalize_channel_name(name);
    let name_tokens = normalized_name.split(' ').collect::<Vec<_>>();

    preferred_names
        .iter()
        .map(|preferred| {
            let normalized_preferred = normalize_channel_name(preferred);
            if normalized_preferred.is_empty() {
                return 0;
            }
            if normalized_name == normalized_preferred {
                return 1000;
            }
            if name.eq_ignore_ascii_case(preferred) {
                return 950;
            }
            if name_tokens
                .iter()
                .any(|token| *token == normalized_preferred)
            {
                return 900;
            }
            if normalized_name.starts_with(&format!("{normalized_preferred} ")) {
                return 850;
            }
            if normalized_name.ends_with(&format!(" {normalized_preferred}")) {
                return 825;
            }
            if normalized_preferred.len() <= 2 {
                return 0;
            }
            if normalized_name.contains(&normalized_preferred) {
                return 700
                    - normalized_name
                        .len()
                        .saturating_sub(normalized_preferred.len()) as i32;
            }
            0
        })
        .max()
        .unwrap_or_default()
}

fn normalize_channel_name(name: &str) -> String {
    let mut normalized = String::with_capacity(name.len());
    let mut last_was_space = true;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            normalized.push(ch.to_ascii_lowercase());
            last_was_space = false;
        } else if !last_was_space {
            normalized.push(' ');
            last_was_space = true;
        }
    }
    normalized.trim().to_owned()
}

fn render_role_options(model: &AdminUiModel, selected: Option<&str>) -> String {
    model
        .roles
        .iter()
        .filter(|role| role.name.as_deref() != Some("@everyone"))
        .map(|role| {
            let is_selected = if Some(role.role_id.as_str()) == selected {
                " selected"
            } else {
                ""
            };
            format!(
                r#"<option value="{id}"{is_selected}>{name}</option>"#,
                id = escape_html(&role.role_id),
                is_selected = is_selected,
                name = role_label(model, &role.role_id),
            )
        })
        .collect::<String>()
}

fn channel_label(model: &AdminUiModel, channel_id: &str) -> String {
    model
        .channels
        .iter()
        .find(|channel| channel.channel_id == channel_id)
        .and_then(|channel| channel.name.as_deref())
        .map(escape_html)
        .unwrap_or_else(|| escape_html(channel_id))
}

fn channel_option_label(model: &AdminUiModel, channel_id: &str) -> String {
    model
        .channels
        .iter()
        .find(|channel| channel.channel_id == channel_id)
        .and_then(|channel| channel.name.as_deref())
        .map(|name| format!("#{}", escape_html(name)))
        .unwrap_or_else(|| escape_html(channel_id))
}

fn role_label(model: &AdminUiModel, role_id: &str) -> String {
    model
        .roles
        .iter()
        .find(|role| role.role_id == role_id)
        .and_then(|role| role.name.as_deref())
        .map(|name| format!("{} ({})", escape_html(name), escape_html(role_id)))
        .unwrap_or_else(|| escape_html(role_id))
}

fn json_string(value: &Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        value
            .get(*name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

fn nested_json_string(value: &Value, object_name: &str, names: &[&str]) -> Option<String> {
    value
        .get(object_name)
        .and_then(|payload| json_string(payload, names))
}

fn scheduled_alias(content: &Value) -> Option<String> {
    nested_json_string(content, "payload", &["username", "alias"])
        .or_else(|| json_string(content, &["alias", "username"]))
}

fn scheduled_content_summary(content: &Value) -> String {
    nested_json_string(content, "payload", &["content"])
        .or_else(|| json_string(content, &["content"]))
        .unwrap_or_else(|| compact_json(content))
}

fn rule_content(template: &Value) -> String {
    json_string(template, &["content"]).unwrap_or_else(|| compact_json(template))
}

fn render_logs(model: &AdminUiModel) -> String {
    let module_count = model
        .audit_events
        .iter()
        .filter_map(|event| event.module_key.as_deref())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let actor_count = model
        .audit_events
        .iter()
        .filter_map(|event| event.actor_user_id.as_deref())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let latest = model
        .audit_events
        .iter()
        .map(|event| event.created_at)
        .max();
    let module_options = render_audit_filter_options(
        model
            .audit_events
            .iter()
            .map(|event| event.module_key.as_deref().unwrap_or("system")),
        "All modules",
    );
    let action_options = render_audit_filter_options(
        model.audit_events.iter().map(|event| event.action.as_str()),
        "All actions",
    );

    format!(
        r#"
        <div class="grid">
          <article class="panel log-command">
            <div class="panel-head"><h2>Operations Log</h2><span>{count} recent</span></div>
            <div class="health-grid">
              <div><span>Records</span><strong>{count}</strong><small>latest window</small></div>
              <div><span>Modules</span><strong>{module_count}</strong><small>with activity</small></div>
              <div><span>Actors</span><strong>{actor_count}</strong><small>seen in audit</small></div>
              <div><span>Latest</span><strong>{latest}</strong><small>UTC</small></div>
            </div>
            <div class="log-filter-grid">
              <label><span>Search</span><input data-tj-log-filter type="search" placeholder="Action, module, actor, target, metadata"/></label>
              <label><span>Module</span><select data-tj-log-module-filter>{module_options}</select></label>
              <label><span>Action</span><select data-tj-log-action-filter>{action_options}</select></label>
              <button class="table-action subtle" type="button" data-tj-action="reset-log-filters">Reset filters</button>
            </div>
            <p class="empty" data-tj-log-filter-state>{count}/{count} records visible.</p>
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Recent Timeline</h2><span>last 12</span></div>
            {timeline}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Audit Records</h2><span>{count} rows</span></div>
            {table}
          </article>
        </div>
        "#,
        count = model.audit_events.len(),
        module_count = module_count,
        actor_count = actor_count,
        latest = fmt_time(latest),
        module_options = module_options,
        action_options = action_options,
        timeline = render_audit_timeline(model, 12),
        table = render_audit_table(model),
    )
}

fn render_audit_filter_options<'a>(
    values: impl Iterator<Item = &'a str>,
    all_label: &str,
) -> String {
    let options = values
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|value| {
            format!(
                r#"<option value="{value}">{value}</option>"#,
                value = escape_html(value)
            )
        })
        .collect::<String>();
    format!(
        r#"<option value="">{all_label}</option>{options}"#,
        all_label = escape_html(all_label),
        options = options
    )
}

fn render_audit_timeline(model: &AdminUiModel, limit: usize) -> String {
    let rows = model
        .audit_events
        .iter()
        .take(limit)
        .map(|event| {
            let module = event.module_key.as_deref().unwrap_or("system");
            let actor = event.actor_user_id.as_deref().unwrap_or("system");
            let target = event.target_id.as_deref().unwrap_or("none");
            format!(
                r#"
                <li>
                  <span>{module}</span>
                  <strong>{action}</strong>
                  <small>{time} / actor {actor} / target {target}</small>
                </li>
                "#,
                module = escape_html(module),
                action = escape_html(&event.action),
                time = fmt_time(Some(event.created_at)),
                actor = escape_html(actor),
                target = escape_html(target),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No audit events recorded.</p>"#.to_owned()
    } else {
        format!(r#"<ol class="audit-timeline">{rows}</ol>"#)
    }
}

fn render_backups(model: &AdminUiModel) -> String {
    let latest_file = model
        .backups
        .latest
        .as_ref()
        .map(|item| item.filename.as_str());
    let latest_action = latest_file
        .map(|file| {
            format!(
                r#"<button class="table-action" type="button" data-tj-action="verify-backup" data-file="{file}">Verify latest</button>"#,
                file = escape_html(file),
            )
        })
        .unwrap_or_else(|| r#"<span class="module-fixed">no backup</span>"#.to_owned());

    format!(
        r#"
        <div class="grid">
          <article class="panel">
            <div class="panel-head"><h2>Backup State</h2><span>{count} files</span></div>
            <dl class="kv">
              <div><dt>Directory</dt><dd>{dir}</dd></div>
              <div><dt>Retention</dt><dd>{retention} days</dd></div>
              <div><dt>Latest</dt><dd>{latest}</dd></div>
              <div><dt>Verification</dt><dd>{verification}</dd></div>
            </dl>
          </article>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Backup Actions</h2><span>operations</span></div>
              <div class="backup-actions">
                <button class="table-action" type="button" data-tj-action="request-backup">Request backup</button>
                {latest_action}
              </div>
              <p class="empty">Backup creation is queued as a server job. Verification uses the configured PostgreSQL restore tooling against the selected backup file.</p>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
              <div class="form-grid">
                <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
                <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
              </div>
              <p class="empty" id="tj-api-result">Ready.</p>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Backup Files</h2><span>{count} listed</span></div>
            {table}
          </article>
        </div>
        "#,
        count = model.backups.items.len(),
        dir = escape_html(&model.backups.backup_dir),
        retention = model.backups.retention_days,
        latest = model
            .backups
            .latest
            .as_ref()
            .map(|item| escape_html(&item.filename))
            .unwrap_or_else(|| "none".to_owned()),
        verification = model
            .backups
            .latest
            .as_ref()
            .map(|item| escape_html(&item.verification_status))
            .unwrap_or_else(|| "not available".to_owned()),
        latest_action = latest_action,
        write_mode = escape_html(&model.status.write_mode),
        table = render_backup_table(model),
    )
}

fn render_module_status_panel(page: AdminPage, model: &AdminUiModel) -> String {
    let module_state = page
        .module_key()
        .and_then(|key| model.modules.iter().find(|module| module.module_key == key))
        .map(|module| {
            format!(
                r#"<div><dt>Module enabled</dt><dd>{enabled}</dd></div><div><dt>Last action</dt><dd>{last_action}</dd></div><div><dt>Last error</dt><dd>{last_error}</dd></div>"#,
                enabled = if module.enabled { "enabled" } else { "disabled" },
                last_action = fmt_time(module.last_action_at),
                last_error = escape_html(module.last_error.as_deref().unwrap_or("none")),
            )
        })
        .unwrap_or_else(|| {
            r#"<div><dt>Module enabled</dt><dd>not tracked</dd></div><div><dt>Last action</dt><dd>none</dd></div><div><dt>Last error</dt><dd>none</dd></div>"#.to_owned()
        });

    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>{title}</h2><span>{write_mode}</span></div>
          <dl class="kv">
            {module_state}
            <div><dt>Permission readiness</dt><dd class="{doctor_class}">{doctor}</dd></div>
            <div><dt>Text channels</dt><dd>{channels}</dd></div>
            <div><dt>Synced roles</dt><dd>{roles}</dd></div>
          </dl>
        </article>
        "#,
        title = escape_html(page.title()),
        write_mode = escape_html(&model.status.write_mode),
        module_state = module_state,
        doctor_class = readiness_class(model.doctor.overall),
        doctor = readiness_text(model.doctor.overall),
        channels = text_channel_count(model),
        roles = model.roles.len(),
    )
}

fn render_write_access_panel(model: &AdminUiModel) -> String {
    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>Write Access</h2><span>{write_mode}</span></div>
          <div class="form-grid">
            <label><span>Admin secret</span><input id="tj-admin-secret" type="password" autocomplete="current-password"/></label>
            <button class="table-action" type="button" data-tj-action="remember-secret">Use</button>
          </div>
          <p class="empty" id="tj-api-result">Ready.</p>
        </article>
        "#,
        write_mode = escape_html(&model.status.write_mode),
    )
}

fn render_module_live_panel(
    model: &AdminUiModel,
    title: &str,
    endpoints: &[(&str, &str)],
) -> String {
    let endpoints = endpoints
        .iter()
        .map(|(label, path)| {
            serde_json::json!({
                "label": label,
                "path": guild_scoped_api_path(path, &model.guild_id),
            })
        })
        .collect::<Vec<_>>();
    let data = serde_json::to_string(&endpoints).unwrap_or_else(|_| "[]".to_owned());

    format!(
        r#"
        <article class="panel module-live" data-tj-live-endpoints="{data}">
          <div class="panel-head"><h2>{title}</h2><button class="table-action subtle" type="button" data-tj-action="refresh-live-data">Refresh</button></div>
          <div class="module-live-grid"><p class="empty">Loading module data...</p></div>
        </article>
        "#,
        title = escape_html(title),
        data = escape_html(&data),
    )
}

fn guild_scoped_api_path(path: &str, guild_id: &str) -> String {
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{path}{separator}guild_id={guild_id}")
}

fn render_automod(model: &AdminUiModel) -> String {
    let channel_options = render_channel_options(model, default_channel_id(model, &["general"]));
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Rule</h2><span>shadow or live</span></div>
              <form class="stack" data-tj-action="create-automod-rule" data-guild-id="{guild_id}">
                <label><span>Name</span><input name="name" value="Invite Guard" required maxlength="80"/></label>
                <div class="form-grid two">
                  <label><span>Rule kind</span><select name="rule_kind"><option value="invite_link">Invite links</option><option value="mention_spam">Mention spam</option><option value="caps">Caps spam</option><option value="regex">Regex</option></select></label>
                  <label><span>Mode</span><select name="mode"><option value="shadow">Shadow</option><option value="live">Live</option></select></label>
                </div>
                <div class="form-grid three">
                  <label><span>Action</span><select name="action_kind"><option value="log">Log</option><option value="delete">Delete</option><option value="warn">Warn</option><option value="timeout">Timeout</option><option value="escalate">Escalate</option></select></label>
                  <label><span>Max mentions</span><input name="max_mentions" type="number" min="1" value="5"/></label>
                  <label><span>Caps ratio</span><input name="caps_ratio" type="number" min="0" max="1" step="0.05" value="0.75"/></label>
                </div>
                <div class="form-grid two">
                  <label><span>Minimum caps letters</span><input name="min_caps_letters" type="number" min="1" value="12"/></label>
                  <label><span>Regex pattern</span><input name="pattern" placeholder="blocked phrase|pattern"/></label>
                </div>
                <div class="form-grid two">
                  <label><span>Timeout seconds</span><input name="timeout_seconds" type="number" min="1" max="2419200" placeholder="required for timeout"/></label>
                  <label><span>Escalation level</span><input name="escalation_level" type="number" min="1" max="10" value="1"/></label>
                </div>
                <button class="table-action" type="submit">Create rule</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Test Message</h2><span>test mode</span></div>
              <form class="stack" data-tj-action="test-automod" data-guild-id="{guild_id}">
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <div class="form-grid two">
                  <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                  <label><span>Message id</span><input name="message_id" placeholder="optional"/></label>
                </div>
                <label><span>Message content</span><textarea name="content" rows="4">Join discord.gg/example right now</textarea></label>
                <button class="table-action" type="submit">Run automod test</button>
              </form>
            </article>
          </div>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Automod, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        live = render_module_live_panel(model, "Automod Rules", &[("Rules", "/api/automod/rules")]),
    )
}

fn render_moderation(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Case</h2><span>audit trail</span></div>
              <form class="stack" data-tj-action="create-moderation-case" data-guild-id="{guild_id}">
                <div class="form-grid two">
                  <label><span>Target user id</span><input name="target_user_id" required inputmode="numeric"/></label>
                  <label><span>Moderator user id</span><input name="moderator_user_id" placeholder="optional" inputmode="numeric"/></label>
                </div>
                <label><span>Case kind</span><select name="case_kind"><option value="note">Note</option><option value="warn">Warn</option><option value="mute">Mute</option><option value="kick">Kick</option><option value="ban">Ban</option></select></label>
                <label><span>Reason</span><textarea name="reason" rows="4" placeholder="What happened?"></textarea></label>
                <button class="table-action" type="submit">Create case</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Case Action</h2><span>record action</span></div>
              <form class="stack" data-tj-action="record-moderation-action">
                <label><span>Case id</span><input name="case_id" required inputmode="numeric"/></label>
                <label><span>Action</span><select name="action_kind"><option value="warn">Warn</option><option value="timeout">Timeout</option><option value="kick">Kick</option><option value="ban">Ban</option><option value="unban">Unban</option></select></label>
                <label><span>Reason</span><textarea name="reason" rows="4" placeholder="Action detail"></textarea></label>
                <button class="table-action" type="submit">Record action</button>
              </form>
            </article>
          </div>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Moderation, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        live = render_module_live_panel(
            model,
            "Moderation Cases",
            &[("Cases", "/api/moderation/cases")]
        ),
    )
}

fn render_commands(model: &AdminUiModel) -> String {
    let channel_options = render_channel_options(model, default_channel_id(model, &["general"]));
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Command</h2><span>custom reply</span></div>
              <form class="stack" data-tj-action="create-custom-command" data-guild-id="{guild_id}">
                <label><span>Name</span><input name="name" value="hello" required maxlength="32"/></label>
                <label><span>Response</span><textarea name="content" rows="5">Hi {{mention}}, welcome to {{guild_id}}.</textarea></label>
                <button class="table-action" type="submit">Create command</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Aliases and Test</h2><span>preview delivery</span></div>
              <form class="stack" data-tj-action="create-alias" data-guild-id="{guild_id}">
                <div class="form-grid two">
                  <label><span>Alias</span><input name="alias" value="hi" required maxlength="32"/></label>
                  <label><span>Target command</span><input name="target" value="hello" required maxlength="32"/></label>
                </div>
                <button class="table-action" type="submit">Create alias</button>
              </form>
              <form class="stack compact-spaced" data-tj-action="test-custom-command">
                <label><span>Command id</span><input name="command_id" required placeholder="paste command uuid"/></label>
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <div class="form-grid two">
                  <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                  <label><span>Username</span><input name="username" value="Terry"/></label>
                </div>
                <label><span>Args</span><input name="args" placeholder="optional args"/></label>
                <button class="table-action" type="submit">Test command</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Discord Preview</h2><span>command response</span></div>
            {preview}
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Commands, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        preview = render_module_discord_preview(
            "tj-command-preview",
            "TJARVIS Commands",
            "/hello",
            "Custom command response",
            "Triggered by Terry",
            "Hi @Terry, welcome to this server.",
            "No role mention",
        ),
        live = render_module_live_panel(
            model,
            "Commands and Aliases",
            &[
                ("Commands", "/api/commands/custom"),
                ("Aliases", "/api/commands/aliases")
            ],
        ),
    )
}

fn render_role_panels_page(model: &AdminUiModel) -> String {
    let channel_options =
        render_channel_options(model, default_channel_id(model, &["roles", "role"]));
    let role_options = render_role_options(model, None);
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Role Panel</h2><span>self-serve roles</span></div>
              <form class="stack" data-tj-action="create-role-panel" data-guild-id="{guild_id}">
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <label><span>Panel title</span><input name="title" value="Choose your roles" required maxlength="120"/></label>
                <button class="table-action" type="submit">Create panel</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Add Option</h2><span>panel role</span></div>
              <form class="stack" data-tj-action="add-role-panel-option">
                <label><span>Panel id</span><input name="panel_id" required placeholder="paste panel uuid"/></label>
                <label><span>Role</span><select name="role_id">{role_options}</select></label>
                <div class="form-grid two">
                  <label><span>Label</span><input name="label" value="Member" required maxlength="80"/></label>
                  <label><span>Emoji</span><input name="emoji" placeholder="optional"/></label>
                </div>
                <label><span>Description</span><input name="description" placeholder="What this role unlocks"/></label>
                <button class="table-action" type="submit">Add option</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Discord Preview</h2><span>role panel</span></div>
            {preview}
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Panels</h2><span>{panel_count} configured</span></div>
            {panels}
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::RolePanels, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        role_options = role_options,
        preview = render_module_discord_preview(
            "tj-role-panel-preview",
            "TJARVIS Roles",
            "Choose your roles",
            "Self-serve Discord roles",
            "Members can opt into roles from this panel.",
            "Member - What this role unlocks",
            "No role mention",
        ),
        panel_count = model.role_panels.len(),
        panels = render_role_panel_table(model),
        live = render_module_live_panel(
            model,
            "Role Panels",
            &[
                ("Panels", "/api/roles/panels"),
                ("Webhook deliveries", "/api/webhook-deliveries"),
            ],
        ),
    )
}

fn render_role_panel_table(model: &AdminUiModel) -> String {
    if model.role_panels.is_empty() {
        return r#"<p class="empty">No role panels configured yet.</p>"#.to_owned();
    }

    let rows = model
        .role_panels
        .iter()
        .map(|panel| {
            let next_enabled = (!panel.enabled).to_string();
            let toggle = if panel.enabled { "Disable" } else { "Enable" };
            let channel = panel
                .channel_id
                .as_deref()
                .map(|channel_id| channel_label(model, channel_id))
                .unwrap_or_else(|| "none".to_owned());
            let message = panel
                .message_id
                .as_deref()
                .map(escape_html)
                .unwrap_or_else(|| "not published".to_owned());
            format!(
                r#"
                <tr>
                  <td>{id}<small>{title}</small></td>
                  <td>{channel}<small>{message}</small></td>
                  <td>{options}</td>
                  <td>{state}</td>
                  <td>{updated}<small>created {created}</small></td>
                  <td>
                    <button class="table-action" type="button" data-tj-action="publish-role-panel" data-id="{id}">Publish</button>
                    <button class="table-action" type="button" data-tj-action="patch-role-panel" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button>
                  </td>
                </tr>
                "#,
                id = escape_html(&panel.id),
                title = escape_html(&panel.title),
                channel = channel,
                message = message,
                options = panel.option_count,
                state = if panel.enabled { "enabled" } else { "disabled" },
                updated = fmt_time(Some(panel.updated_at)),
                created = fmt_time(Some(panel.created_at)),
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Channel</th><th>Options</th><th>State</th><th>Updated</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_reaction_roles_page(model: &AdminUiModel) -> String {
    let channel_options =
        render_channel_options(model, default_channel_id(model, &["roles", "role"]));
    let role_options = render_role_options(model, None);
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Reaction Role</h2><span>message binding</span></div>
              <form class="stack" data-tj-action="create-reaction-role" data-guild-id="{guild_id}">
                <div class="form-grid two">
                  <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                  <label><span>Message id</span><input name="message_id" required inputmode="numeric"/></label>
                </div>
                <div class="form-grid two">
                  <label><span>Role</span><select name="role_id">{role_options}</select></label>
                  <label><span>Emoji</span><input name="emoji" value="ok" required/></label>
                </div>
                <button class="table-action" type="submit">Create reaction role</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Bindings</h2><span>{binding_count} rules</span></div>
              {bindings}
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Assignment Receipts</h2><span>{assignment_count} recent</span></div>
            {assignments}
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::ReactionRoles, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        role_options = role_options,
        binding_count = model.reaction_roles.len(),
        bindings = render_reaction_role_table(model),
        assignment_count = model.reaction_role_assignments.len(),
        assignments = render_reaction_role_assignment_table(model),
        live = render_module_live_panel(
            model,
            "Reaction Roles",
            &[
                ("Reaction roles", "/api/roles/reaction-roles"),
                (
                    "Assignment receipts",
                    "/api/roles/reaction-role-assignments",
                ),
            ],
        ),
    )
}

fn render_reaction_role_table(model: &AdminUiModel) -> String {
    if model.reaction_roles.is_empty() {
        return r#"<p class="empty">No reaction role bindings yet.</p>"#.to_owned();
    }

    let rows = model
        .reaction_roles
        .iter()
        .map(|role| {
            let next_enabled = (!role.enabled).to_string();
            let toggle = if role.enabled { "Disable" } else { "Enable" };
            format!(
                r#"
                <tr>
                  <td>{id}</td>
                  <td>{channel}<small>{message}</small></td>
                  <td>{emoji}</td>
                  <td>{role_label}</td>
                  <td>{state}</td>
                  <td>{updated}</td>
                  <td><button class="table-action" type="button" data-tj-action="patch-reaction-role" data-id="{id}" data-enabled="{next_enabled}">{toggle}</button></td>
                </tr>
                "#,
                id = escape_html(&role.id),
                channel = channel_label(model, &role.channel_id),
                message = escape_html(&role.message_id),
                emoji = escape_html(&role.emoji),
                role_label = role_label(model, &role.role_id),
                state = if role.enabled { "enabled" } else { "disabled" },
                updated = fmt_time(Some(role.updated_at)),
                next_enabled = next_enabled,
                toggle = toggle,
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Message</th><th>Emoji</th><th>Role</th><th>State</th><th>Updated</th><th>Actions</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_reaction_role_assignment_table(model: &AdminUiModel) -> String {
    if model.reaction_role_assignments.is_empty() {
        return r#"<p class="empty">No reaction role assignments yet.</p>"#.to_owned();
    }

    let rows = model
        .reaction_role_assignments
        .iter()
        .map(|assignment| {
            format!(
                r#"
                <tr>
                  <td>{id}<small>job {job}</small></td>
                  <td>{action}<small>{emoji}</small></td>
                  <td>{user}</td>
                  <td>{role}</td>
                  <td>{channel}<small>{message}</small></td>
                  <td>{status}<small>{mode}</small></td>
                  <td>{created}</td>
                  <td><code>{error}</code></td>
                </tr>
                "#,
                id = escape_html(&assignment.id),
                job = assignment
                    .job_id
                    .as_deref()
                    .map(escape_html)
                    .unwrap_or_else(|| "none".to_owned()),
                action = escape_html(&assignment.action),
                emoji = escape_html(&assignment.emoji),
                user = escape_html(&assignment.user_id),
                role = role_label(model, &assignment.role_id),
                channel = channel_label(model, &assignment.channel_id),
                message = escape_html(&assignment.message_id),
                status = escape_html(&record_status_label(&assignment.status)),
                mode = if assignment.dry_run {
                    "test mode"
                } else {
                    "live"
                },
                created = fmt_time(Some(assignment.created_at)),
                error = escape_html(assignment.error.as_deref().unwrap_or("none")),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>ID</th><th>Action</th><th>User</th><th>Role</th><th>Message</th><th>Status</th><th>Created</th><th>Error</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_tickets(model: &AdminUiModel) -> String {
    let channel_options =
        render_channel_options(model, default_channel_id(model, &["tickets", "support"]));
    let staff_role_options = render_role_options(model, None);
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Ticket Category</h2><span>support lanes</span></div>
              <form class="stack" data-tj-action="create-ticket-category" data-guild-id="{guild_id}" data-tj-ticket-category-form>
                <label><span>Name</span><input name="name" value="Support" required maxlength="80"/></label>
                <div class="levels-settings-grid">
                  <label class="check-row"><input type="checkbox" name="transcripts_enabled" checked/><span>Save transcripts</span></label>
                  <label class="check-row"><input type="checkbox" name="priority_enabled" checked/><span>Allow priority flag</span></label>
                  <label class="check-row"><input type="checkbox" name="anonymous_allowed"/><span>Allow anonymous intake</span></label>
                  <label class="check-row"><input type="checkbox" name="auto_close_enabled"/><span>Auto-close idle tickets</span></label>
                  <label><span>Staff role</span><select name="staff_role_id"><option value="">None</option>{staff_roles}</select></label>
                  <label><span>Auto-close hours</span><input name="auto_close_hours" type="number" min="1" max="720" value="72"/></label>
                </div>
                <label><span>Opening prompt</span><textarea name="opening_prompt" rows="4" maxlength="800">Tell us what happened, who is affected, and what you need from staff.</textarea></label>
                <pre class="settings-preview" data-tj-ticket-config-preview>{ticket_config_preview}</pre>
                <button class="table-action" type="submit">Create category</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Open Ticket</h2><span>test mode preview</span></div>
              <form class="stack" data-tj-action="open-ticket-category">
                <label><span>Category id</span><input name="category_id" required placeholder="paste category uuid"/></label>
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <label><span>Opener user id</span><input name="opener_user_id" value="123456789012345678" inputmode="numeric"/></label>
                <label><span>Subject</span><input name="subject" value="Need help"/></label>
                <label><span>Summary</span><textarea name="summary" rows="4" placeholder="Short support summary"></textarea></label>
                <button class="table-action" type="submit">Open ticket preview</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Forms</h2><span>intake</span></div>
            <div class="grid two">
              <form class="stack" data-tj-action="create-form" data-guild-id="{guild_id}">
                <label><span>Form name</span><input name="name" value="Support intake" required maxlength="80"/></label>
                <button class="table-action" type="submit">Create form</button>
              </form>
              <form class="stack" data-tj-action="add-form-field">
                  <label><span>Form id</span><input name="form_id" required placeholder="paste form uuid"/></label>
                <div class="form-grid two">
                  <label><span>Field key</span><input name="field_key" value="issue" required/></label>
                  <label><span>Kind</span><select name="field_kind"><option value="text">Text</option><option value="paragraph">Paragraph</option><option value="number">Number</option><option value="boolean">Yes / no</option></select></label>
                </div>
                <label><span>Label</span><input name="label" value="What do you need help with?" required/></label>
                <label class="check-row"><input type="checkbox" name="required" checked/> Required</label>
                <button class="table-action" type="submit">Add field</button>
              </form>
            </div>
          </article>
          <article class="panel">
            <div class="panel-head"><h2>Discord Preview</h2><span>ticket post</span></div>
            {preview}
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Tickets, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        staff_roles = staff_role_options,
        ticket_config_preview = escape_html(
            "{\n  \"transcripts_enabled\": true,\n  \"priority_enabled\": true,\n  \"opening_prompt\": \"Tell us what happened...\"\n}"
        ),
        preview = render_module_discord_preview(
            "tj-ticket-preview",
            "TJARVIS Support",
            "Need help",
            "Ticket opened",
            "Opened by member 123456789012345678",
            "Short support summary",
            "No role mention",
        ),
        live = render_module_live_panel(
            model,
            "Tickets and Forms",
            &[
                ("Tickets", "/api/tickets"),
                ("Categories", "/api/tickets/categories"),
                ("Forms", "/api/forms"),
            ],
        ),
    )
}

fn render_polls(model: &AdminUiModel) -> String {
    let channel_options = render_channel_options(
        model,
        default_channel_id(model, &["polls", "poll", "giveaways"]),
    );
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Poll</h2><span>community vote</span></div>
              <form class="stack" data-tj-action="create-poll" data-guild-id="{guild_id}">
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <label><span>Question</span><input name="question" value="What should we run this weekend?" required maxlength="240"/></label>
                <label><span>Options, one per line</span><textarea name="options" rows="5">Community night&#10;Tournament&#10;Movie watch</textarea></label>
                <label class="check-row"><input type="checkbox" name="multiple_choice"/> Multiple choice</label>
                <label><span>Closes at</span><input name="closes_at" type="datetime-local"/></label>
                <button class="table-action" type="submit">Create poll</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Create Giveaway</h2><span>reward drop</span></div>
              <form class="stack" data-tj-action="create-giveaway" data-guild-id="{guild_id}">
                <label><span>Channel</span><select name="channel_id">{channel_options2}</select></label>
                <label><span>Prize</span><input name="prize" value="VIP role for one week" required maxlength="120"/></label>
                <div class="form-grid two">
                  <label><span>Winners</span><input name="winner_count" type="number" min="1" max="100" value="1"/></label>
                  <label><span>Closes at</span><input name="closes_at" type="datetime-local" required/></label>
                </div>
                <button class="table-action" type="submit">Create giveaway</button>
              </form>
            </article>
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Discord Preview</h2><span>poll</span></div>
              {poll_preview}
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Discord Preview</h2><span>giveaway</span></div>
              {giveaway_preview}
            </article>
          </div>
          <article class="panel lifecycle-panel">
            <div class="panel-head"><h2>Lifecycle Operations</h2><span>scheduled + audited</span></div>
            <p class="empty">Polls can auto-close at their end time, and giveaways can auto-close/draw through durable jobs. Manual close, draw, reroll, and disqualify actions update TJARVIS state and audit logs; Discord delivery is queued live when webhook readiness passes, otherwise it remains audited test mode.</p>
            <div class="lifecycle-grid">
              <form class="stack" data-tj-action="poll-results">
                <label><span>Poll id</span><input name="poll_id" placeholder="Poll UUID" required/></label>
                <button class="table-action subtle" type="submit">Load results</button>
              </form>
              <form class="stack" data-tj-action="close-poll">
                <label><span>Poll id</span><input name="poll_id" placeholder="Poll UUID" required/></label>
                <button class="table-action" type="submit">Close poll</button>
              </form>
              <form class="stack" data-tj-action="close-giveaway">
                <label><span>Giveaway id</span><input name="giveaway_id" placeholder="Giveaway UUID" required/></label>
                <button class="table-action" type="submit">Close giveaway</button>
              </form>
              <form class="stack" data-tj-action="draw-giveaway">
                <label><span>Giveaway id</span><input name="giveaway_id" placeholder="Giveaway UUID" required/></label>
                <button class="table-action" type="submit">Draw winners</button>
              </form>
              <form class="stack" data-tj-action="reroll-giveaway">
                <label><span>Giveaway id</span><input name="giveaway_id" placeholder="Giveaway UUID" required/></label>
                <button class="table-action danger" type="submit">Reroll winners</button>
              </form>
              <form class="stack" data-tj-action="disqualify-giveaway-entry">
                <label><span>Giveaway id</span><input name="giveaway_id" placeholder="Giveaway UUID" required/></label>
                <label><span>User id</span><input name="user_id" placeholder="Discord user ID" required/></label>
                <button class="table-action danger" type="submit">Disqualify entry</button>
              </form>
            </div>
            <output id="tj-polls-lifecycle-output" class="lifecycle-output" aria-live="polite">
              <span>Select a lifecycle action to see results or winners here.</span>
            </output>
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Polls, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        channel_options2 =
            render_channel_options(model, default_channel_id(model, &["giveaways", "polls"])),
        poll_preview = render_module_discord_preview(
            "tj-poll-preview",
            "TJARVIS Polls",
            "What should we run this weekend?",
            "Single choice poll",
            "Open until closed",
            "1. Community night\n2. Tournament\n3. Movie watch",
            "No role mention",
        ),
        giveaway_preview = render_module_discord_preview(
            "tj-giveaway-preview",
            "TJARVIS Giveaways",
            "VIP role for one week",
            "1 winner",
            "Entries close at the scheduled time.",
            "React or enter to join this giveaway.",
            "No role mention",
        ),
        live = render_module_live_panel(
            model,
            "Polls and Giveaways",
            &[("Polls", "/api/polls"), ("Giveaways", "/api/giveaways")],
        ),
    )
}

fn render_levels(model: &AdminUiModel) -> String {
    let channel_options = render_channel_options(model, default_channel_id(model, &["general"]));
    let level_announcement_options = render_channel_options(
        model,
        default_channel_id(model, &["levels", "level", "general"]),
    );
    let role_options = render_role_options(model, None);
    let ignored_channels = render_levels_channel_checks(model);
    let ignored_roles = render_levels_role_checks(model);
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>XP Settings</h2><span>owner controls</span></div>
              <form class="stack" data-tj-action="set-levels-settings" data-guild-id="{guild_id}" data-tj-levels-settings-form>
                <section class="levels-settings-grid">
                  <label class="check-row"><input type="checkbox" name="enabled" checked/><span>Enable XP tracking</span></label>
                  <label class="check-row"><input type="checkbox" name="level_up_message_enabled" checked/><span>Announce level-ups</span></label>
                  <label><span>Cooldown seconds</span><input name="cooldown_seconds" type="number" min="0" max="86400" value="60"/></label>
                  <label><span>Minimum XP</span><input name="min_xp" type="number" min="1" max="100000" value="10"/></label>
                  <label><span>Maximum XP</span><input name="max_xp" type="number" min="1" max="100000" value="20"/></label>
                  <label><span>Fallback XP</span><input name="xp_per_message" type="number" min="1" max="100000" value="15"/></label>
                </section>
                <label><span>Level-up channel</span><select name="level_up_channel_id">{level_announcement_options}</select></label>
                <label><span>Level-up message</span><input name="level_up_message" value="GG {{mention}}, you reached level {{level}}!" maxlength="300"/></label>
                <div class="grid two">
                  <section class="levels-option-box">
                    <div class="panel-head compact-head"><h2>Ignored Channels</h2><span>{channel_count} channels</span></div>
                    <div class="levels-option-list">{ignored_channels}</div>
                  </section>
                  <section class="levels-option-box">
                    <div class="panel-head compact-head"><h2>Ignored Roles</h2><span>{role_count} roles</span></div>
                    <div class="levels-option-list">{ignored_roles}</div>
                  </section>
                </div>
                <pre class="settings-preview" data-tj-levels-settings-preview>{settings_preview}</pre>
                <button class="table-action" type="submit">Save settings</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Award XP</h2><span>manual adjustment</span></div>
              <form class="stack" data-tj-action="award-xp" data-guild-id="{guild_id}">
                <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <div class="form-grid two">
                  <label><span>Amount</span><input name="amount" type="number" value="100"/></label>
                  <label><span>Reason</span><input name="reason" value="Manual admin award"/></label>
                </div>
                <button class="table-action" type="submit">Award XP</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Level Roles</h2><span>role unlocks</span></div>
            <form class="form-grid three" data-tj-action="create-level-role" data-guild-id="{guild_id}">
              <label><span>Level</span><input name="level" type="number" min="1" max="500" value="5"/></label>
              <label><span>Role</span><select name="role_id">{role_options}</select></label>
              <button class="table-action" type="submit">Create level role</button>
            </form>
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Levels, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        level_announcement_options = level_announcement_options,
        role_options = role_options,
        ignored_channels = ignored_channels,
        ignored_roles = ignored_roles,
        channel_count = text_channel_count(model),
        role_count = model
            .roles
            .iter()
            .filter(|role| role.name.as_deref() != Some("@everyone"))
            .count(),
        settings_preview = escape_html(
            "{\n  \"enabled\": true,\n  \"cooldown_seconds\": 60,\n  \"min_xp\": 10,\n  \"max_xp\": 20\n}"
        ),
        live = render_module_live_panel(
            model,
            "Levels Data",
            &[
                ("Settings", "/api/levels/settings"),
                ("Leaderboard", "/api/levels/leaderboard?limit=10"),
                ("Level roles", "/api/levels/roles"),
            ],
        ),
    )
}

fn render_levels_channel_checks(model: &AdminUiModel) -> String {
    let rows = model
        .channels
        .iter()
        .filter(|channel| is_post_channel(channel))
        .map(|channel| {
            format!(
                r#"
                <label class="check-row compact-check">
                  <input type="checkbox" name="ignored_channel_id" value="{id}"/>
                  <span>{name}<small>{id}</small></span>
                </label>
                "#,
                id = escape_html(&channel.channel_id),
                name = channel_option_label(model, &channel.channel_id),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">Sync channels to choose ignored rooms.</p>"#.to_owned()
    } else {
        rows
    }
}

fn render_levels_role_checks(model: &AdminUiModel) -> String {
    let rows = model
        .roles
        .iter()
        .filter(|role| role.name.as_deref() != Some("@everyone"))
        .map(|role| {
            let name = role.name.as_deref().unwrap_or("Unnamed role");
            format!(
                r#"
                <label class="check-row compact-check">
                  <input type="checkbox" name="ignored_role_id" value="{id}"/>
                  <span>{name}<small>{id}</small></span>
                </label>
                "#,
                id = escape_html(&role.role_id),
                name = escape_html(name),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">Sync roles to choose ignored member roles.</p>"#.to_owned()
    } else {
        rows
    }
}

fn render_birthdays(model: &AdminUiModel) -> String {
    let channel_options =
        render_channel_options(model, default_channel_id(model, &["birthdays", "general"]));
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Birthday Profile</h2><span>member date</span></div>
              <form class="stack" data-tj-action="upsert-birthday" data-guild-id="{guild_id}">
                <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                <div class="form-grid three">
                  <label><span>Month</span><input name="month" type="number" min="1" max="12" value="7"/></label>
                  <label><span>Day</span><input name="day" type="number" min="1" max="31" value="1"/></label>
                  <label><span>Timezone</span><input name="timezone" value="Europe/London"/></label>
                </div>
                <label><span>Privacy</span><select name="privacy"><option value="month_day_only">Month and day only</option><option value="public">Public</option><option value="hidden">Hidden</option></select></label>
                <button class="table-action" type="submit">Save birthday</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Announcement</h2><span>Discord preview</span></div>
              <form class="stack" data-tj-action="announce-birthday" data-guild-id="{guild_id}">
                <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                <label><span>Channel</span><select name="channel_id">{channel_options}</select></label>
                <label><span>Announced for</span><input name="announced_for" type="date"/></label>
                <button class="table-action" type="submit">Create announcement</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Discord Preview</h2><span>birthday post</span></div>
            {preview}
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Birthdays, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        channel_options = channel_options,
        preview = render_module_discord_preview(
            "tj-birthday-preview",
            "TJARVIS Birthdays",
            "Happy birthday",
            "Birthday announcement",
            "Today in Europe/London",
            "Happy birthday, <@123456789012345678>!",
            "No role mention",
        ),
        live = render_module_live_panel(model, "Birthdays", &[("Birthdays", "/api/birthdays")]),
    )
}

fn render_reputation(model: &AdminUiModel) -> String {
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Reputation</h2><span>karma event</span></div>
              <form class="stack" data-tj-action="record-reputation-event" data-guild-id="{guild_id}">
                <div class="form-grid two">
                  <label><span>Target user id</span><input name="target_user_id" value="123456789012345678" inputmode="numeric"/></label>
                  <label><span>Giver user id</span><input name="giver_user_id" placeholder="optional" inputmode="numeric"/></label>
                </div>
                <div class="form-grid two">
                  <label><span>Amount</span><input name="amount" type="number" min="-100" max="100" value="1"/></label>
                  <label><span>Reason</span><input name="reason" value="Helpful community action"/></label>
                </div>
                <button class="table-action" type="submit">Record reputation</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Economy</h2><span>balance event</span></div>
              <form class="stack" data-tj-action="record-economy-transaction" data-guild-id="{guild_id}">
                <label><span>User id</span><input name="user_id" value="123456789012345678" inputmode="numeric"/></label>
                <div class="form-grid two">
                  <label><span>Amount</span><input name="amount" type="number" value="100"/></label>
                  <label><span>Reason</span><input name="reason" value="Manual coin award"/></label>
                </div>
                <button class="table-action" type="submit">Record economy event</button>
              </form>
            </article>
          </div>
          <article class="panel">
            <div class="panel-head"><h2>Economy Shop</h2><span>reward store</span></div>
            <form class="form-grid three" data-tj-action="create-economy-shop-item" data-guild-id="{guild_id}">
              <label><span>Name</span><input name="name" value="VIP badge" required maxlength="80"/></label>
              <label><span>Price</span><input name="price" type="number" min="0" value="500"/></label>
              <button class="table-action" type="submit">Create shop item</button>
            </form>
          </article>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Reputation, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        live = render_module_live_panel(
            model,
            "Reputation and Economy",
            &[
                (
                    "Reputation leaderboard",
                    "/api/reputation/leaderboard?limit=10"
                ),
                ("Shop", "/api/economy/shop"),
            ],
        ),
    )
}

fn render_music(model: &AdminUiModel) -> String {
    let text_options =
        render_channel_options(model, default_channel_id(model, &["music", "general"]));
    let voice_options = model
        .channels
        .iter()
        .filter(|channel| channel.kind == "voice")
        .map(|channel| {
            format!(
                r#"<option value="{id}">{name}</option>"#,
                id = escape_html(&channel.channel_id),
                name = channel_option_label(model, &channel.channel_id),
            )
        })
        .collect::<String>();
    format!(
        r#"
        <div class="grid">
          <div class="grid two">
            {status}
            {write}
          </div>
          <div class="grid two">
            <article class="panel">
              <div class="panel-head"><h2>Create Queue</h2><span>music room</span></div>
              <form class="stack" data-tj-action="create-music-queue" data-guild-id="{guild_id}">
                <label><span>Voice channel</span><select name="voice_channel_id">{voice_options}</select></label>
                <label><span>Text channel</span><select name="text_channel_id">{text_options}</select></label>
                <button class="table-action" type="submit">Create queue</button>
              </form>
            </article>
            <article class="panel">
              <div class="panel-head"><h2>Add Track</h2><span>queue item</span></div>
              <form class="stack" data-tj-action="add-music-track">
                <label><span>Queue id</span><input name="queue_id" required placeholder="paste queue uuid"/></label>
                <label><span>Requester user id</span><input name="requester_user_id" value="123456789012345678" inputmode="numeric"/></label>
                <label><span>Source URL</span><input name="source_url" value="https://example.com/track" required/></label>
                <div class="form-grid two">
                  <label><span>Title</span><input name="title" value="Community track"/></label>
                  <label><span>Duration seconds</span><input name="duration_seconds" type="number" min="1" value="180"/></label>
                </div>
                <button class="table-action" type="submit">Add track</button>
              </form>
            </article>
          </div>
          {live}
        </div>
        "#,
        status = render_module_status_panel(AdminPage::Music, model),
        write = render_write_access_panel(model),
        guild_id = escape_html(&model.guild_id),
        voice_options = voice_options,
        text_options = text_options,
        live = render_module_live_panel(model, "Music Queues", &[("Queues", "/api/music/queues")]),
    )
}

fn render_guild_table(model: &AdminUiModel) -> String {
    let rows = model
        .guilds
        .iter()
        .filter(|guild| is_discord_snowflake_like(&guild.guild_id))
        .map(|guild| {
            let name = guild
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("Discord server");
            let selected = if guild.guild_id == model.guild_id {
                "selected"
            } else {
                "view"
            };
            format!(
                r#"
                <tr>
                  <td><strong>{name}</strong><small>{guild_id}</small></td>
                  <td>{allowed}</td>
                  <td>{channels}</td>
                  <td><span class="state ok">{ready}</span></td>
                  <td><span class="{blocked_class}">{blocked}</span></td>
                  <td>{last_sync}</td>
                  <td>{last_seen}</td>
                  <td><a class="table-action" href="/admin/channels?guild_id={guild_id}">{selected}</a><button class="table-action" type="button" data-tj-action="sync-channels" data-guild-id="{guild_id}">sync</button></td>
                </tr>
                "#,
                name = escape_html(name),
                guild_id = escape_html(&guild.guild_id),
                allowed = if guild.is_allowed { "allowed" } else { "blocked" },
                channels = guild.channel_count,
                ready = guild.ready_channel_count,
                blocked_class = if guild.blocked_channel_count == 0 {
                    "state ok"
                } else {
                    "state blocked"
                },
                blocked = guild.blocked_channel_count,
                last_sync = fmt_time(guild.last_synced_at),
                last_seen = fmt_time(Some(guild.last_seen_at)),
                selected = selected,
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No cached Discord guilds found.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table>
                <thead><tr><th>Guild</th><th>Allowed</th><th>Channels</th><th>Ready</th><th>Blocked</th><th>Last Sync</th><th>Last Seen</th><th>Open</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn is_discord_snowflake_like(value: &str) -> bool {
    (5..=25).contains(&value.len()) && value.chars().all(|character| character.is_ascii_digit())
}

fn render_channel_summary(model: &AdminUiModel) -> String {
    let webhook_ready = model
        .channels
        .iter()
        .filter(|channel| channel.webhook_healthy)
        .count();
    let mesh_enabled = model
        .channels
        .iter()
        .filter(|channel| channel.translation_enabled)
        .count();
    let latest_sync = model
        .channels
        .iter()
        .filter_map(|channel| channel.last_synced_at)
        .max();

    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>Selected Channel</h2><span>summary</span></div>
          <dl class="kv">
            <div><dt>Webhook healthy</dt><dd>{webhook_ready}/{total}</dd></div>
            <div><dt>Translation enabled</dt><dd>{mesh_enabled}/{total}</dd></div>
            <div><dt>Last channel sync</dt><dd>{latest_sync}</dd></div>
            <div><dt>Selected channel</dt><dd>none</dd></div>
          </dl>
        </article>
        "#,
        webhook_ready = webhook_ready,
        total = model.channels.len(),
        mesh_enabled = mesh_enabled,
        latest_sync = fmt_time(latest_sync),
    )
}

fn render_channel_routing_panel(model: &AdminUiModel) -> String {
    let cards = [
        (
            "Events",
            "weekly posts",
            "Events, reminders, and calendar announcements.",
            &["events", "event", "calendar", "schedule"][..],
            AdminPage::Events,
        ),
        (
            "Arrivals",
            "welcome",
            "Welcome messages and join flow.",
            &["arrivals", "arrival", "welcome", "welcomes"][..],
            AdminPage::Onboarding,
        ),
        (
            "Departures",
            "goodbye",
            "Departure messages and goodbye flow.",
            &["departures", "departure", "goodbye", "goodbyes", "leavers"][..],
            AdminPage::Onboarding,
        ),
        (
            "Translation",
            "mesh",
            "Language channels and translation routes.",
            &[
                "translation",
                "translate",
                "english",
                "fr",
                "de",
                "language",
            ][..],
            AdminPage::Translation,
        ),
        (
            "Tickets",
            "support",
            "Support desk categories and intake forms.",
            &["tickets", "ticket", "support", "help"][..],
            AdminPage::Tickets,
        ),
        (
            "Roles",
            "self-serve",
            "Role panels and reaction-role posts.",
            &["roles", "role", "self roles", "choose roles"][..],
            AdminPage::RolePanels,
        ),
        (
            "Polls",
            "community",
            "Polls, giveaways, and voting posts.",
            &["polls", "poll", "giveaways", "giveaway", "community"][..],
            AdminPage::Polls,
        ),
        (
            "Music",
            "queue",
            "Music queue text channel.",
            &["music", "queue", "songs", "general"][..],
            AdminPage::Music,
        ),
    ]
    .iter()
    .map(|(title, tag, copy, names, page)| {
        render_channel_route_card(model, title, tag, copy, names, *page)
    })
    .collect::<String>();

    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>Routing Shortcuts</h2><span>fuzzy defaults</span></div>
          <div class="channel-routing-grid">{cards}</div>
        </article>
        "#,
        cards = cards,
    )
}

fn render_channel_route_card(
    model: &AdminUiModel,
    title: &str,
    tag: &str,
    copy: &str,
    preferred_names: &[&str],
    page: AdminPage,
) -> String {
    let channel = default_channel_id(model, preferred_names).and_then(|channel_id| {
        model
            .channels
            .iter()
            .find(|channel| channel.channel_id == channel_id)
    });
    let (channel_name, channel_id, state, state_class, inspect) = channel
        .map(|channel| {
            let (readiness, _) = channel_readiness(channel);
            (
                channel.name.as_deref().unwrap_or("unknown channel").to_owned(),
                channel.channel_id.clone(),
                readiness_text(readiness).to_owned(),
                readiness_class(readiness).to_owned(),
                format!(
                    r#"<a class="table-action subtle" href="/admin/channels?guild_id={guild_id}&amp;channel_id={channel_id}">Inspect</a>"#,
                    guild_id = escape_html(&model.guild_id),
                    channel_id = escape_html(&channel.channel_id),
                ),
            )
        })
        .unwrap_or_else(|| {
            (
                "No close match".to_owned(),
                "create or sync a channel".to_owned(),
                "Missing".to_owned(),
                "state warn".to_owned(),
                String::new(),
            )
        });
    format!(
        r#"
        <section class="channel-route-card">
          <div class="channel-route-card__head">
            <strong>{title}</strong>
            <span>{tag}</span>
          </div>
          <p>{copy}</p>
          <dl>
            <div><dt>Default</dt><dd>{channel_name}</dd></div>
            <div><dt>Channel id</dt><dd>{channel_id}</dd></div>
            <div><dt>Status</dt><dd><span class="{state_class}">{state}</span></dd></div>
          </dl>
          <div class="module-control-actions">
            <a class="table-action" href="/admin/{slug}?guild_id={guild_id}">Configure</a>
            {inspect}
          </div>
        </section>
        "#,
        title = escape_html(title),
        tag = escape_html(tag),
        copy = escape_html(copy),
        channel_name = escape_html(&channel_name),
        channel_id = escape_html(&channel_id),
        state_class = state_class,
        state = escape_html(&state),
        slug = page.slug(),
        guild_id = escape_html(&model.guild_id),
        inspect = inspect,
    )
}

fn render_channel_filters(model: &AdminUiModel) -> String {
    let kind_options = model
        .channels
        .iter()
        .map(|channel| channel.kind.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|kind| {
            format!(
                r#"<option value="{kind}">{kind}</option>"#,
                kind = escape_html(kind)
            )
        })
        .collect::<String>();
    format!(
        r#"
        <div class="channel-filter-grid">
          <label><span>Search</span><input data-tj-channel-filter type="search" placeholder="Channel, id, category, language"/></label>
          <label><span>Readiness</span><select data-tj-channel-status-filter><option value="">All states</option><option value="ok">Ready</option><option value="warning">Warning</option><option value="blocked">Blocked</option></select></label>
          <label><span>Type</span><select data-tj-channel-kind-filter><option value="">All types</option>{kind_options}</select></label>
          <button class="table-action subtle" type="button" data-tj-action="reset-channel-filters">Reset filters</button>
        </div>
        <p class="empty" data-tj-channel-filter-state>{count}/{count} channels visible.</p>
        "#,
        kind_options = kind_options,
        count = model.channels.len(),
    )
}

fn render_channel_detail(channel: &AdminDiscordChannel) -> String {
    let (readiness, fix) = channel_readiness(channel);
    format!(
        r#"
        <article class="panel">
          <div class="panel-head"><h2>{name}</h2><span class="{class}">{status}</span></div>
          <dl class="kv">
            <div><dt>Channel id</dt><dd>{channel_id}</dd></div>
            <div><dt>Type</dt><dd>{kind}</dd></div>
            <div><dt>Category</dt><dd>{parent}</dd></div>
            <div><dt>Position</dt><dd>{position}</dd></div>
            <div><dt>Webhook</dt><dd>{webhook}</dd></div>
            <div><dt>Language</dt><dd>{language}</dd></div>
            <div><dt>Mesh</dt><dd>{mesh}</dd></div>
            <div><dt>Single routes</dt><dd>{routes}</dd></div>
            <div><dt>NSFW</dt><dd>{nsfw}</dd></div>
            <div><dt>Last sync</dt><dd>{last_sync}</dd></div>
            <div><dt>Last error</dt><dd>{last_error}</dd></div>
            <div><dt>Fix</dt><dd>{fix}</dd></div>
          </dl>
        </article>
        "#,
        name = escape_html(channel.name.as_deref().unwrap_or("unknown channel")),
        class = readiness_class(readiness),
        status = readiness_text(readiness),
        channel_id = escape_html(&channel.channel_id),
        kind = escape_html(&channel.kind),
        parent = escape_html(
            channel
                .parent_channel_id
                .as_deref()
                .unwrap_or("uncategorized")
        ),
        position = channel
            .position
            .map(|position| position.to_string())
            .unwrap_or_else(|| "none".to_owned()),
        webhook = if channel.webhook_healthy {
            "healthy"
        } else if channel.webhook_exists {
            "registered"
        } else {
            "none"
        },
        language = escape_html(
            channel
                .translation_language_code
                .as_deref()
                .unwrap_or("none")
        ),
        mesh = if channel.translation_enabled {
            channel.translation_mesh_count.to_string()
        } else {
            "disabled".to_owned()
        },
        routes = channel.single_route_count,
        nsfw = bool_text(channel.nsfw),
        last_sync = fmt_time(channel.last_synced_at),
        last_error = escape_html(channel.last_error.as_deref().unwrap_or("none")),
        fix = escape_html(fix),
    )
}

fn render_channel_table(model: &AdminUiModel) -> String {
    let rows = model
        .channels
        .iter()
        .map(|channel| {
            let (readiness, fix) = channel_readiness(channel);
            let selected = model.selected_channel_id.as_deref() == Some(channel.channel_id.as_str());
            let name = channel.name.as_deref().unwrap_or("unknown");
            let parent = channel.parent_channel_id.as_deref().unwrap_or("uncategorized");
            let language = channel.translation_language_code.as_deref().unwrap_or("none");
            let search = format!(
                "{} {} {} {} {} {}",
                channel.channel_id,
                name,
                channel.kind,
                parent,
                language,
                fix
            );
            format!(
                r#"
                <tr id="channel-{channel_id}" data-tj-channel-row data-channel-kind="{kind}" data-channel-status="{status_value}" data-channel-search="{search}">
                  <td><strong>{name}</strong><small>{channel_id}</small></td>
                  <td>{kind}<small>{parent}</small></td>
                  <td><span class="{class}">{status}</span><small>{fix}</small></td>
                  <td>{view}</td>
                  <td>{send}</td>
                  <td>{history}</td>
                  <td>{webhooks}</td>
                  <td>{reactions}</td>
                  <td>{embeds}</td>
                  <td>{attachments}</td>
                  <td>{emoji}</td>
                  <td>{webhook}</td>
                  <td>{language}</td>
                  <td>{last_sync}</td>
                  <td><a class="table-action" href="/admin/channels?guild_id={guild_id}&amp;channel_id={channel_id}">{action}</a></td>
                </tr>
                "#,
                channel_id = escape_html(&channel.channel_id),
                guild_id = escape_html(&channel.guild_id),
                name = escape_html(name),
                kind = escape_html(&channel.kind),
                parent = escape_html(parent),
                class = readiness_class(readiness),
                status = readiness_text(readiness),
                status_value = readiness_filter_value(readiness),
                fix = escape_html(fix),
                view = bool_text(channel.bot_can_view),
                send = bool_text(channel.bot_can_send_messages),
                history = bool_text(channel.bot_can_read_message_history),
                webhooks = bool_text(channel.bot_can_manage_webhooks),
                reactions = bool_text(channel.bot_can_add_reactions),
                embeds = bool_text(channel.bot_can_embed_links),
                attachments = bool_text(channel.bot_can_attach_files),
                emoji = bool_text(channel.bot_can_use_external_emojis),
                webhook = if channel.webhook_healthy {
                    "healthy"
                } else if channel.webhook_exists {
                    "registered"
                } else {
                    "none"
                },
                language = escape_html(language),
                last_sync = fmt_time(channel.last_synced_at),
                action = if selected { "selected" } else { "details" },
                search = escape_html(&search),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No cached Discord channels found for this guild.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table class="channel-table">
                <thead><tr><th>Channel</th><th>Type</th><th>Readiness</th><th>View</th><th>Send</th><th>History</th><th>Manage Webhooks</th><th>Reactions</th><th>Embeds</th><th>Files</th><th>Emoji</th><th>Webhook</th><th>Language</th><th>Last Sync</th><th>Open</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn render_module_table(model: &AdminUiModel, limit: usize) -> String {
    let rows = model
        .modules
        .iter()
        .take(limit)
        .map(|module| {
            format!(
                r#"
                <tr>
                  <td><strong>{name}</strong><small>{key}</small></td>
                  <td>{phase}</td>
                  <td>{enabled}</td>
                  <td><span class="{readiness_class}">{readiness}</span></td>
                  <td>{implemented}</td>
                  <td>{last_action}</td>
                  <td>{last_error}</td>
                </tr>
                "#,
                name = escape_html(&module.display_name),
                key = escape_html(&module.module_key),
                phase = escape_html(&module.phase),
                enabled = if module.enabled {
                    "enabled"
                } else {
                    "disabled"
                },
                readiness_class = readiness_class(module.readiness),
                readiness = readiness_text(module.readiness),
                implemented = if module.implemented { "yes" } else { "roadmap" },
                last_action = fmt_time(module.last_action_at),
                last_error = escape_html(module.last_error.as_deref().unwrap_or("none")),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Module</th><th>Phase</th><th>State</th><th>Readiness</th><th>Built</th><th>Last Action</th><th>Last Error</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_doctor_list(model: &AdminUiModel, limit: usize) -> String {
    let rows = model
        .doctor
        .checks
        .iter()
        .take(limit)
        .map(|check| {
            format!(
                r#"<li><span class="{class}">{status}</span><strong>{key}</strong><small>{message}</small></li>"#,
                class = readiness_class(check.status),
                status = readiness_text(check.status),
                key = escape_html(&check.key),
                message = escape_html(&check.message),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No Doctor checks recorded.</p>"#.to_owned()
    } else {
        format!(r#"<ul class="check-list">{rows}</ul>"#)
    }
}

fn render_doctor_table(model: &AdminUiModel) -> String {
    let rows = model
        .doctor
        .checks
        .iter()
        .map(|check| {
            format!(
                r#"
                <tr>
                  <td><code>{key}</code></td>
                  <td><span class="{class}">{status}</span></td>
                  <td>{message}</td>
                  <td>{fix}</td>
                </tr>
                "#,
                key = escape_html(&check.key),
                class = readiness_class(check.status),
                status = readiness_text(check.status),
                message = escape_html(&check.message),
                fix = escape_html(check.fix.as_deref().unwrap_or("none")),
            )
        })
        .collect::<String>();

    format!(
        r#"
        <div class="table-wrap">
          <table>
            <thead><tr><th>Check</th><th>Status</th><th>Message</th><th>Fix</th></tr></thead>
            <tbody>{rows}</tbody>
          </table>
        </div>
        "#
    )
}

fn render_backup_summary(model: &AdminUiModel) -> String {
    if let Some(latest) = &model.backups.latest {
        format!(
            r#"
            <dl class="kv">
              <div><dt>Latest</dt><dd>{filename}</dd></div>
              <div><dt>Size</dt><dd>{size}</dd></div>
              <div><dt>Age</dt><dd>{age}</dd></div>
              <div><dt>Verification</dt><dd>{verification}</dd></div>
            </dl>
            "#,
            filename = escape_html(&latest.filename),
            size = format_bytes(latest.size_bytes),
            age = format_age(latest.age_seconds),
            verification = escape_html(&latest.verification_status),
        )
    } else {
        r#"<p class="empty">No backups found.</p>"#.to_owned()
    }
}

fn render_backup_table(model: &AdminUiModel) -> String {
    let rows = model
        .backups
        .items
        .iter()
        .map(|backup| {
            format!(
                r#"
                <tr>
                  <td><strong>{filename}</strong><small>{path}</small></td>
                  <td>{size}</td>
                  <td>{modified}</td>
                  <td>{age}</td>
                  <td>{verification}</td>
                  <td><button class="table-action" type="button" data-tj-action="verify-backup" data-file="{filename}">Verify</button></td>
                </tr>
                "#,
                filename = escape_html(&backup.filename),
                path = escape_html(&backup.path),
                size = format_bytes(backup.size_bytes),
                modified = fmt_time(backup.modified_at),
                age = format_age(backup.age_seconds),
                verification = escape_html(&backup.verification_status),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No backups found.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table>
                <thead><tr><th>File</th><th>Size</th><th>Modified</th><th>Age</th><th>Verification</th><th>Actions</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn render_audit_list(model: &AdminUiModel, limit: usize) -> String {
    render_audit_items(model.audit_events.iter().take(limit))
}

fn render_audit_list_for_module(model: &AdminUiModel, module_key: &str, limit: usize) -> String {
    render_audit_items(
        model
            .audit_events
            .iter()
            .filter(|event| event.module_key.as_deref() == Some(module_key))
            .take(limit),
    )
}

fn render_audit_items<'a>(events: impl Iterator<Item = &'a AdminAuditEvent>) -> String {
    let rows = events
        .map(|event| {
            format!(
                r#"<li><strong>{action}</strong><small>{module} / {target} / {time}</small></li>"#,
                action = escape_html(&event.action),
                module = escape_html(event.module_key.as_deref().unwrap_or("system")),
                target = escape_html(event.target_id.as_deref().unwrap_or("none")),
                time = fmt_time(Some(event.created_at)),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No audit events recorded.</p>"#.to_owned()
    } else {
        format!(r#"<ul class="audit-list">{rows}</ul>"#)
    }
}

fn render_audit_table(model: &AdminUiModel) -> String {
    let rows = model
        .audit_events
        .iter()
        .map(|event| {
            let guild = event.guild_id.as_deref().unwrap_or("system");
            let module = event.module_key.as_deref().unwrap_or("system");
            let actor = event.actor_user_id.as_deref().unwrap_or("system");
            let target = event.target_id.as_deref().unwrap_or("none");
            let metadata = compact_json(&event.metadata);
            let search = format!(
                "{} {} {} {} {} {} {}",
                event.id, guild, module, event.action, actor, target, metadata
            );
            format!(
                r#"
                <tr data-tj-log-row data-log-module="{module}" data-log-action="{action}" data-log-search="{search}">
                  <td>{id}</td>
                  <td>{time}</td>
                  <td>{guild}</td>
                  <td>{module}</td>
                  <td><strong>{action}</strong></td>
                  <td>{actor}</td>
                  <td>{target}</td>
                  <td><code>{metadata}</code></td>
                </tr>
                "#,
                id = event.id,
                time = fmt_time(Some(event.created_at)),
                guild = escape_html(guild),
                module = escape_html(module),
                action = escape_html(&event.action),
                actor = escape_html(actor),
                target = escape_html(target),
                metadata = escape_html(&metadata),
                search = escape_html(&search),
            )
        })
        .collect::<String>();

    if rows.is_empty() {
        r#"<p class="empty">No audit events recorded.</p>"#.to_owned()
    } else {
        format!(
            r#"
            <div class="table-wrap">
              <table>
                <thead><tr><th>ID</th><th>Time</th><th>Guild</th><th>Module</th><th>Action</th><th>Actor</th><th>Target</th><th>Metadata</th></tr></thead>
                <tbody>{rows}</tbody>
              </table>
            </div>
            "#
        )
    }
}

fn channel_readiness(channel: &AdminDiscordChannel) -> (Readiness, &'static str) {
    if !channel.bot_can_view {
        return (
            Readiness::Blocked,
            "Grant View Channel to the TJARVIS role and sync again.",
        );
    }
    if matches!(
        channel.kind.as_str(),
        "text" | "announcement" | "forum" | "media"
    ) {
        if !channel.bot_can_send_messages {
            return (
                Readiness::Blocked,
                "Grant Send Messages to the TJARVIS role.",
            );
        }
        if !channel.bot_can_read_message_history {
            return (
                Readiness::Blocked,
                "Grant Read Message History to the TJARVIS role.",
            );
        }
        if !channel.bot_can_manage_webhooks {
            return (
                Readiness::Blocked,
                "Grant Manage Webhooks to the TJARVIS role.",
            );
        }
        if !channel.bot_can_add_reactions {
            return (Readiness::Warning, "Grant Add Reactions for reaction sync.");
        }
        if !channel.bot_can_embed_links {
            return (
                Readiness::Warning,
                "Grant Embed Links for translated output.",
            );
        }
        if !channel.bot_can_attach_files {
            return (
                Readiness::Warning,
                "Grant Attach Files for attachment passthrough.",
            );
        }
        if !channel.bot_can_use_external_emojis {
            return (
                Readiness::Warning,
                "Grant Use External Emojis for emoji passthrough.",
            );
        }
    }
    (Readiness::Ok, "No fix needed.")
}

fn readiness_text(readiness: Readiness) -> &'static str {
    match readiness {
        Readiness::Ok => "OK",
        Readiness::Warning => "Warning",
        Readiness::Blocked => "Blocked",
    }
}

fn readiness_filter_value(readiness: Readiness) -> &'static str {
    match readiness {
        Readiness::Ok => "ok",
        Readiness::Warning => "warning",
        Readiness::Blocked => "blocked",
    }
}

fn readiness_class(readiness: Readiness) -> &'static str {
    match readiness {
        Readiness::Ok => "state ok",
        Readiness::Warning => "state warn",
        Readiness::Blocked => "state blocked",
    }
}

fn status_class(ok: bool) -> &'static str {
    if ok {
        "pill ok"
    } else {
        "pill blocked"
    }
}

fn write_mode_class(write_mode: &str) -> &'static str {
    if write_mode == "live" {
        "pill warn"
    } else {
        "pill ok"
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

fn fmt_time(time: Option<DateTime<Utc>>) -> String {
    time.map(|value| value.format("%Y-%m-%d %H:%M:%SZ").to_string())
        .unwrap_or_else(|| "none".to_owned())
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    if bytes as f64 >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB)
    } else if bytes as f64 >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn format_age(age_seconds: Option<i64>) -> String {
    let Some(seconds) = age_seconds else {
        return "unknown".to_owned();
    };
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h", seconds / 3600)
    } else {
        format!("{}d", seconds / 86_400)
    }
}

fn compact_json(value: &Value) -> String {
    let mut rendered = value.to_string();
    if rendered.len() > 160 {
        rendered.truncate(rendered.floor_char_boundary(157));
        rendered.push_str("...");
    }
    rendered
}

#[test]
fn compact_audit_metadata_ends_on_a_character_boundary() {
    let value = Value::String(format!("{}🧭é🧭", "x".repeat(155)));
    let summary = compact_json(&value);
    assert!(summary.ends_with("...") && summary.len() <= 160);
    assert!(value
        .to_string()
        .starts_with(summary.trim_end_matches("...")));
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn record_status_label(status: &str) -> String {
    match status {
        "dry_run" => "Test mode".to_owned(),
        "dry_run_queued" => "Test queued".to_owned(),
        value => value
            .split('_')
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

const ADMIN_JS: &str = r#"
document.addEventListener("DOMContentLoaded", () => {
  const result = document.getElementById("tj-api-result");
  const secretInput = document.getElementById("tj-admin-secret");
  // Preserve the mode the operator saw, even if another tab later selects Live.
  // The API still verifies all publishing restrictions for each request.
  const dryRun = document.body.dataset.tjWriteMode !== "live";

  function setResult(message, variant = "info") {
    if (result) {
      result.textContent = message;
    }
    if (message && message !== "Ready.") {
      toast(message, variant);
    }
  }

  function recordStatusLabel(status) {
    if (!status) {
      return "Recorded";
    }
    const normalized = String(status).toLowerCase().replaceAll("-", "_");
    if (normalized === "dry_run") {
      return "Test mode";
    }
    if (normalized === "dry_run_queued") {
      return "Test queued";
    }
    return normalized
      .split("_")
      .filter(Boolean)
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join(" ");
  }

  function displayPayload(value) {
    if (Array.isArray(value)) {
      return value.map(displayPayload);
    }
    if (value && typeof value === "object") {
      return Object.fromEntries(Object.entries(value).map(([key, entry]) => {
        const displayKey = key === "dry_run" ? "test_mode" : key;
        return [displayKey, displayPayload(entry)];
      }));
    }
    if (typeof value === "string") {
      const normalized = value.toLowerCase().replaceAll("-", "_");
      if (normalized === "dry_run" || normalized === "dry_run_queued") {
        return recordStatusLabel(value);
      }
    }
    return value;
  }

  function toast(message, variant = "info") {
    const stack = document.getElementById("tj-toast-stack");
    if (!stack || !message) {
      return;
    }
    const item = document.createElement("div");
    item.className = `toast ${variant}`;
    item.textContent = message;
    stack.appendChild(item);
    window.setTimeout(() => item.classList.add("show"), 20);
    window.setTimeout(() => {
      item.classList.remove("show");
      window.setTimeout(() => item.remove(), 180);
    }, 4200);
  }

  if (secretInput) {
    secretInput.value = sessionStorage.getItem("tj_admin_secret") || "";
  }

  async function api(path, options = {}) {
    const secret = secretInput ? secretInput.value.trim() : "";
    const headers = Object.assign({}, options.headers || {});
    if (secret) {
      sessionStorage.setItem("tj_admin_secret", secret);
      headers["x-tjarvis-admin-secret"] = secret;
    }
    let body = options.body;
    if (body && typeof body !== "string") {
      headers["content-type"] = "application/json";
      body = JSON.stringify(body);
    }
    const response = await fetch(path, {
      method: options.method || "GET",
      headers,
      body
    });
    const text = await response.text();
    let payload = {};
    if (text) {
      try {
        payload = JSON.parse(text);
      } catch (_) {
        payload = { error: text };
      }
    }
    if (!response.ok) {
      throw new Error(payload.error || `HTTP ${response.status}`);
    }
    return payload;
  }

  api("/api/admin/session")
    .then((session) => {
      if (!session.authenticated) {
        return;
      }
      const key = `tj_seen_session_${session.guild_id || "system"}_${session.user_id || "user"}`;
      if (sessionStorage.getItem(key)) {
        return;
      }
      sessionStorage.setItem(key, "1");
      toast(`Welcome back${session.username ? `, ${session.username}` : ""}.`, "success");
    })
    .catch(() => {});

  document.addEventListener("click", (event) => {
    const logout = event.target.closest("a[data-tj-logout]");
    if (!logout) {
      return;
    }
    event.preventDefault();
    toast("Signing out of TJARVIS.", "info");
    window.setTimeout(() => {
      window.location.href = logout.href;
    }, 320);
  });

  function optionalValue(value) {
    const trimmed = (value || "").trim();
    return trimmed ? trimmed : null;
  }

  for (const scope of document.querySelectorAll("[data-tj-nav-scope]")) {
    const navFilter = scope.querySelector("[data-tj-nav-filter]");
    if (!navFilter) {
      continue;
    }
    navFilter.addEventListener("input", () => {
      const query = navFilter.value.trim().toLowerCase();
      for (const item of scope.querySelectorAll(".nav-item")) {
        const label = (item.dataset.navLabel || item.textContent || "").toLowerCase();
        item.hidden = Boolean(query) && !label.includes(query);
      }
      for (const group of scope.querySelectorAll(".nav-group")) {
        const items = Array.from(group.querySelectorAll(".nav-item"));
        group.hidden = Boolean(query) && items.length > 0 && items.every((item) => item.hidden);
      }
    });
  }

  const mobileDrawer = document.querySelector("[data-tj-mobile-drawer]");
  let lastDrawerTrigger = null;
  function setMobileDrawer(open) {
    if (!mobileDrawer) {
      return;
    }
    document.body.classList.toggle("mobile-drawer-open", open);
    mobileDrawer.setAttribute("aria-hidden", open ? "false" : "true");
    document.body.style.overflow = open ? "hidden" : "";
    if (open) {
      const focusTarget = mobileDrawer.querySelector("[data-tj-nav-filter]") || mobileDrawer.querySelector(".mobile-drawer__panel");
      window.requestAnimationFrame(() => focusTarget?.focus({ preventScroll: true }));
    } else if (lastDrawerTrigger) {
      lastDrawerTrigger.focus({ preventScroll: true });
      lastDrawerTrigger = null;
    }
  }
  document.addEventListener("click", (event) => {
    const drawerTrigger = event.target.closest("[data-tj-drawer-open]");
    if (drawerTrigger) {
      event.preventDefault();
      lastDrawerTrigger = drawerTrigger;
      setMobileDrawer(true);
      return;
    }
    if (event.target.closest("[data-tj-drawer-close]")) {
      event.preventDefault();
      setMobileDrawer(false);
      return;
    }
    if (event.target.closest(".mobile-drawer .nav-item")) {
      setMobileDrawer(false);
    }
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      setMobileDrawer(false);
    }
  });

  const guideModuleFilter = document.querySelector("[data-tj-guide-module-filter]");
  if (guideModuleFilter) {
    guideModuleFilter.addEventListener("input", () => {
      const query = guideModuleFilter.value.trim().toLowerCase();
      for (const card of document.querySelectorAll("[data-guide-module-card]")) {
        const label = (card.dataset.guideSearch || card.textContent || "").toLowerCase();
        card.hidden = Boolean(query) && !label.includes(query);
      }
    });
  }

  const logSearch = document.querySelector("[data-tj-log-filter]");
  const logModule = document.querySelector("[data-tj-log-module-filter]");
  const logAction = document.querySelector("[data-tj-log-action-filter]");
  const logState = document.querySelector("[data-tj-log-filter-state]");

  function applyLogFilters() {
    const rows = Array.from(document.querySelectorAll("[data-tj-log-row]"));
    if (!rows.length) {
      return;
    }
    const query = (logSearch?.value || "").trim().toLowerCase();
    const moduleValue = (logModule?.value || "").trim().toLowerCase();
    const actionValue = (logAction?.value || "").trim().toLowerCase();
    let visible = 0;
    for (const row of rows) {
      const search = (row.dataset.logSearch || row.textContent || "").toLowerCase();
      const moduleName = (row.dataset.logModule || "").toLowerCase();
      const actionName = (row.dataset.logAction || "").toLowerCase();
      const matches = (!query || search.includes(query)) &&
        (!moduleValue || moduleName === moduleValue) &&
        (!actionValue || actionName === actionValue);
      row.hidden = !matches;
      if (matches) {
        visible += 1;
      }
    }
    if (logState) {
      logState.textContent = `${visible}/${rows.length} records visible.`;
    }
  }

  for (const control of [logSearch, logModule, logAction]) {
    if (!control) {
      continue;
    }
    control.addEventListener(control.tagName === "SELECT" ? "change" : "input", applyLogFilters);
  }
  applyLogFilters();

  const channelSearch = document.querySelector("[data-tj-channel-filter]");
  const channelStatus = document.querySelector("[data-tj-channel-status-filter]");
  const channelKind = document.querySelector("[data-tj-channel-kind-filter]");
  const channelState = document.querySelector("[data-tj-channel-filter-state]");

  function applyChannelFilters() {
    const rows = Array.from(document.querySelectorAll("[data-tj-channel-row]"));
    if (!rows.length) {
      return;
    }
    const query = (channelSearch?.value || "").trim().toLowerCase();
    const statusValue = (channelStatus?.value || "").trim().toLowerCase();
    const kindValue = (channelKind?.value || "").trim().toLowerCase();
    let visible = 0;
    for (const row of rows) {
      const search = (row.dataset.channelSearch || row.textContent || "").toLowerCase();
      const status = (row.dataset.channelStatus || "").toLowerCase();
      const kind = (row.dataset.channelKind || "").toLowerCase();
      const matches = (!query || search.includes(query)) &&
        (!statusValue || status === statusValue) &&
        (!kindValue || kind === kindValue);
      row.hidden = !matches;
      if (matches) {
        visible += 1;
      }
    }
    if (channelState) {
      channelState.textContent = `${visible}/${rows.length} channels visible.`;
    }
  }

  for (const control of [channelSearch, channelStatus, channelKind]) {
    if (!control) {
      continue;
    }
    control.addEventListener(control.tagName === "SELECT" ? "change" : "input", applyChannelFilters);
  }
  applyChannelFilters();

  const meshSearch = document.querySelector("[data-tj-mesh-filter]");
  const meshState = document.querySelector("[data-tj-mesh-filter-state]");

  function applyMeshFilter() {
    const rows = Array.from(document.querySelectorAll("[data-mesh-channel-row]"));
    if (!rows.length) {
      return;
    }
    const query = (meshSearch?.value || "").trim().toLowerCase();
    let visible = 0;
    for (const row of rows) {
      const search = (row.dataset.meshChannelSearch || row.textContent || "").toLowerCase();
      const matches = !query || search.includes(query);
      row.hidden = !matches;
      if (matches) {
        visible += 1;
      }
    }
    if (meshState) {
      meshState.textContent = `${visible}/${rows.length} channels visible.`;
    }
  }

  if (meshSearch) {
    meshSearch.addEventListener("input", applyMeshFilter);
  }
  applyMeshFilter();

  const rbacSearch = document.querySelector("[data-tj-rbac-filter]");
  const rbacSelectedOnly = document.querySelector("[data-tj-rbac-selected-only]");
  const rbacState = document.querySelector("[data-tj-rbac-filter-state]");
  const rbacSelectedCount = document.querySelector("[data-rbac-selected-count]");

  function applyRbacFilter() {
    const rows = Array.from(document.querySelectorAll("[data-rbac-role-row]"));
    if (!rows.length) {
      return;
    }
    const query = (rbacSearch?.value || "").trim().toLowerCase();
    const selectedOnly = Boolean(rbacSelectedOnly?.checked);
    let visible = 0;
    let selected = 0;
    for (const row of rows) {
      const checkbox = row.querySelector('input[name="role_id"]');
      const checked = Boolean(checkbox?.checked);
      if (checked) {
        selected += 1;
      }
      const search = (row.dataset.rbacRoleSearch || row.textContent || "").toLowerCase();
      const matches = (!query || search.includes(query)) && (!selectedOnly || checked);
      row.hidden = !matches;
      if (matches) {
        visible += 1;
      }
      const badge = row.querySelector("em");
      if (badge) {
        badge.textContent = checked ? (row.classList.contains("stale") ? "stale" : "selected") : "available";
      }
    }
    if (rbacState) {
      rbacState.textContent = `${visible}/${rows.length} roles visible.`;
    }
    if (rbacSelectedCount) {
      rbacSelectedCount.textContent = String(selected);
    }
  }

  if (rbacSearch) {
    rbacSearch.addEventListener("input", applyRbacFilter);
  }
  if (rbacSelectedOnly) {
    rbacSelectedOnly.addEventListener("change", applyRbacFilter);
  }
  document.addEventListener("change", (event) => {
    if (event.target.closest("[data-rbac-role-row]")) {
      applyRbacFilter();
    }
  });
  applyRbacFilter();

  function requiredValue(form, name, label) {
    const value = optionalValue(form.elements[name]?.value);
    if (!value) {
      throw new Error(`${label} required.`);
    }
    return value;
  }

  function numberValue(form, name, label) {
    const raw = requiredValue(form, name, label);
    const value = Number.parseInt(raw, 10);
    if (!Number.isFinite(value)) {
      throw new Error(`${label} must be a number.`);
    }
    return value;
  }

  function optionalNumberValue(form, name) {
    const raw = optionalValue(form.elements[name]?.value);
    if (!raw) {
      return null;
    }
    const value = Number.parseInt(raw, 10);
    if (!Number.isFinite(value)) {
      throw new Error(`${name} must be a number.`);
    }
    return value;
  }

  function floatValue(form, name, label) {
    const raw = requiredValue(form, name, label);
    const value = Number.parseFloat(raw);
    if (!Number.isFinite(value)) {
      throw new Error(`${label} must be a number.`);
    }
    return value;
  }

  function jsonValue(value, fallback = {}) {
    const raw = optionalValue(value);
    if (!raw) {
      return fallback;
    }
    try {
      return JSON.parse(raw);
    } catch (_) {
      throw new Error("JSON field is invalid.");
    }
  }

  function lineOptions(value) {
    return (value || "")
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean)
      .map((label, index) => ({ label, position: index }));
  }

  function firstArray(payload) {
    if (Array.isArray(payload)) {
      return payload;
    }
    for (const value of Object.values(payload || {})) {
      if (Array.isArray(value)) {
        return value;
      }
    }
    return [];
  }

  function compactValue(value) {
    if (value === null || value === undefined || value === "") {
      return "none";
    }
    if (typeof value === "boolean") {
      return value ? "yes" : "no";
    }
    if (typeof value === "object") {
      return JSON.stringify(value);
    }
    return String(value);
  }

  function liveColumns(rows) {
    const preferred = [
      "name", "title", "question", "prize", "user_id", "target_user_id",
      "status", "close_job_id", "lifecycle_job_id", "enabled", "level", "role_id", "channel_id", "amount",
      "winner_count", "created_at", "updated_at", "id"
    ];
    const present = new Set();
    for (const row of rows) {
      if (row && typeof row === "object") {
        for (const key of Object.keys(row)) {
          present.add(key);
        }
      }
    }
    const columns = preferred.filter((key) => present.has(key));
    for (const key of present) {
      if (columns.length >= 6) {
        break;
      }
      if (!columns.includes(key)) {
        columns.push(key);
      }
    }
    return columns.slice(0, 6);
  }

  function titleCase(value) {
    return value
      .replace(/_/g, " ")
      .replace(/\b\w/g, (char) => char.toUpperCase());
  }

  function renderLivePayload(target, label, payload) {
    const card = document.createElement("section");
    card.className = "module-live-card";
    const head = document.createElement("div");
    head.className = "module-live-head";
    const title = document.createElement("strong");
    title.textContent = label;
    const count = document.createElement("span");
    const rows = firstArray(payload);
    count.textContent = rows.length ? `${rows.length} rows` : "summary";
    head.append(title, count);
    card.appendChild(head);

    if (rows.length) {
      const columns = liveColumns(rows);
      const wrap = document.createElement("div");
      wrap.className = "mini-table-wrap";
      const table = document.createElement("table");
      table.className = "mini-table";
      const thead = document.createElement("thead");
      const headRow = document.createElement("tr");
      for (const column of columns) {
        const th = document.createElement("th");
        th.textContent = titleCase(column);
        headRow.appendChild(th);
      }
      thead.appendChild(headRow);
      table.appendChild(thead);
      const tbody = document.createElement("tbody");
      for (const item of rows.slice(0, 8)) {
        const tr = document.createElement("tr");
        for (const column of columns) {
          const td = document.createElement("td");
          td.textContent = compactValue(item?.[column]);
          tr.appendChild(td);
        }
        tbody.appendChild(tr);
      }
      table.appendChild(tbody);
      wrap.appendChild(table);
      card.appendChild(wrap);
    } else {
      const keys = Object.keys(payload || {});
      const hasOnlyEmptyArrays = keys.length && keys.every((key) => Array.isArray(payload[key]) && payload[key].length === 0);
      if (hasOnlyEmptyArrays) {
        const empty = document.createElement("p");
        empty.className = "empty";
        empty.textContent = "No records yet.";
        card.appendChild(empty);
      } else {
        const pre = document.createElement("pre");
        pre.textContent = JSON.stringify(displayPayload(payload), null, 2);
        card.appendChild(pre);
      }
    }
    target.appendChild(card);
  }

  function renderLifecycleOutput(payload) {
    const output = document.getElementById("tj-polls-lifecycle-output");
    if (!output) {
      return;
    }
    output.replaceChildren();
    const title = document.createElement("strong");
    title.textContent = payload.poll
      ? `${payload.poll.question} - ${payload.poll.status}`
      : `${payload.giveaway?.prize || "Giveaway"} - ${payload.giveaway?.status || "updated"}`;
    output.appendChild(title);

    const meta = document.createElement("small");
    if (payload.delivery_id) {
      const mode = payload.dry_run ? "Test mode Discord" : "Discord";
      const operation = payload.delivery_operation === "edit" ? "update" : "publish";
      const job = payload.delivery_job_id ? ` · worker job ${payload.delivery_job_id}` : "";
      meta.textContent = `${mode} ${operation} delivery ${payload.delivery_id}${job}`;
    } else {
      meta.textContent = "Recorded in TJARVIS. No Discord delivery was queued.";
    }
    output.appendChild(meta);

    const jobId = payload.poll?.close_job_id || payload.giveaway?.lifecycle_job_id;
    if (jobId) {
      const job = document.createElement("small");
      job.textContent = `Scheduled lifecycle job ${jobId}`;
      output.appendChild(job);
    }

    if (Object.prototype.hasOwnProperty.call(payload, "removed_entry")) {
      const removed = document.createElement("small");
      const removedWinnerCount = Number(payload.removed_winner_count || 0);
      removed.textContent = payload.removed_entry
        ? `Entry disqualified${removedWinnerCount ? `; ${removedWinnerCount} winner record removed` : ""}.`
        : "No matching entry was found to disqualify.";
      output.appendChild(removed);
    }

    if (Array.isArray(payload.results)) {
      const list = document.createElement("ol");
      list.className = "lifecycle-list";
      for (const result of payload.results) {
        const item = document.createElement("li");
        const label = document.createElement("span");
        label.textContent = result.label;
        const value = document.createElement("strong");
        value.textContent = `${result.vote_count} vote${Number(result.vote_count) === 1 ? "" : "s"}`;
        item.append(label, value);
        list.appendChild(item);
      }
      output.appendChild(list);
    }

    if (Array.isArray(payload.winners)) {
      const list = document.createElement("ol");
      list.className = "lifecycle-list";
      if (!payload.winners.length) {
        const empty = document.createElement("p");
        empty.className = "empty";
        empty.textContent = "No winners recorded yet.";
        output.appendChild(empty);
      }
      for (const winner of payload.winners) {
        const item = document.createElement("li");
        const label = document.createElement("span");
        label.textContent = winner.user_id;
        const value = document.createElement("strong");
        value.textContent = winner.selected_at || "selected";
        item.append(label, value);
        list.appendChild(item);
      }
      if (list.children.length) {
        output.appendChild(list);
      }
    }
  }

  async function loadModuleLivePanels() {
    const panels = Array.from(document.querySelectorAll("[data-tj-live-endpoints]"));
    for (const panel of panels) {
      const target = panel.querySelector(".module-live-grid");
      if (!target) {
        continue;
      }
      let endpoints = [];
      try {
        endpoints = JSON.parse(panel.dataset.tjLiveEndpoints || "[]");
      } catch (_) {
        target.textContent = "Could not read live endpoints.";
        continue;
      }
      target.replaceChildren();
      for (const endpoint of endpoints) {
        try {
          const payload = await api(endpoint.path);
          renderLivePayload(target, endpoint.label, payload);
        } catch (error) {
          const card = document.createElement("section");
          card.className = "module-live-card error";
          const strong = document.createElement("strong");
          strong.textContent = endpoint.label;
          const small = document.createElement("small");
          small.textContent = error.message;
          card.append(strong, small);
          target.appendChild(card);
        }
      }
      if (!target.children.length) {
        const empty = document.createElement("p");
        empty.className = "empty";
        empty.textContent = "No live data endpoints configured.";
        target.appendChild(empty);
      }
    }
  }

  function checkboxValues(form, name) {
    return Array.from(form.querySelectorAll(`input[name="${name}"]:checked`))
      .map((input) => input.value)
      .filter(Boolean);
  }

  function setCheckboxValues(form, name, values) {
    const selected = new Set(Array.isArray(values) ? values.map(String) : []);
    for (const input of form.querySelectorAll(`input[name="${name}"]`)) {
      input.checked = selected.has(input.value);
    }
  }

  function levelsSettingsForm() {
    return document.querySelector("[data-tj-levels-settings-form]");
  }

  function levelsSettingsPayload(form) {
    const minXp = numberValue(form, "min_xp", "Minimum XP");
    const maxXp = numberValue(form, "max_xp", "Maximum XP");
    if (maxXp < minXp) {
      throw new Error("Maximum XP must be greater than or equal to minimum XP.");
    }
    const settings = {
      enabled: Boolean(form.querySelector('input[name="enabled"]:checked')),
      cooldown_seconds: numberValue(form, "cooldown_seconds", "Cooldown seconds"),
      min_xp: minXp,
      max_xp: maxXp,
      xp_per_message: numberValue(form, "xp_per_message", "Fallback XP"),
      level_up_message_enabled: Boolean(form.querySelector('input[name="level_up_message_enabled"]:checked')),
      ignored_channel_ids: checkboxValues(form, "ignored_channel_id"),
      ignored_role_ids: checkboxValues(form, "ignored_role_id")
    };
    const levelUpChannel = optionalValue(form.elements.level_up_channel_id?.value);
    const levelUpMessage = optionalValue(form.elements.level_up_message?.value);
    if (levelUpChannel) {
      settings.level_up_channel_id = levelUpChannel;
    }
    if (levelUpMessage) {
      settings.level_up_message = levelUpMessage;
    }
    return settings;
  }

  function updateLevelsSettingsPreview() {
    const form = levelsSettingsForm();
    const preview = document.querySelector("[data-tj-levels-settings-preview]");
    if (!form || !preview) {
      return;
    }
    try {
      preview.textContent = JSON.stringify(levelsSettingsPayload(form), null, 2);
      preview.classList.remove("error");
    } catch (error) {
      preview.textContent = error.message;
      preview.classList.add("error");
    }
  }

  function applyLevelsSettings(form, settings) {
    if (!form || !settings || typeof settings !== "object") {
      return;
    }
    for (const [name, fallback] of [
      ["cooldown_seconds", 60],
      ["min_xp", 10],
      ["max_xp", 20],
      ["xp_per_message", 15]
    ]) {
      if (form.elements[name]) {
        form.elements[name].value = settings[name] ?? fallback;
      }
    }
    if (form.elements.level_up_channel_id && settings.level_up_channel_id) {
      const option = Array.from(form.elements.level_up_channel_id.options)
        .find((item) => item.value === String(settings.level_up_channel_id));
      if (option) {
        form.elements.level_up_channel_id.value = option.value;
      }
    }
    if (form.elements.level_up_message) {
      form.elements.level_up_message.value = settings.level_up_message ||
        "GG {mention}, you reached level {level}!";
    }
    const enabled = form.querySelector('input[name="enabled"]');
    if (enabled) {
      enabled.checked = settings.enabled !== false;
    }
    const levelUpEnabled = form.querySelector('input[name="level_up_message_enabled"]');
    if (levelUpEnabled) {
      levelUpEnabled.checked = settings.level_up_message_enabled !== false;
    }
    setCheckboxValues(form, "ignored_channel_id", settings.ignored_channel_ids);
    setCheckboxValues(form, "ignored_role_id", settings.ignored_role_ids);
  }

  async function loadLevelsSettingsForm() {
    const form = levelsSettingsForm();
    if (!form) {
      return;
    }
    updateLevelsSettingsPreview();
    try {
      const payload = await api(`/api/levels/settings?guild_id=${encodeURIComponent(form.dataset.guildId || "")}`);
      applyLevelsSettings(form, payload.settings || {});
    } catch (_) {
      // The form remains usable with local defaults if settings cannot be fetched.
    }
    updateLevelsSettingsPreview();
  }

  function ticketCategoryForm() {
    return document.querySelector("[data-tj-ticket-category-form]");
  }

  function ticketCategoryConfigPayload(form) {
    const config = {
      transcripts_enabled: Boolean(form.querySelector('input[name="transcripts_enabled"]:checked')),
      priority_enabled: Boolean(form.querySelector('input[name="priority_enabled"]:checked')),
      anonymous_allowed: Boolean(form.querySelector('input[name="anonymous_allowed"]:checked')),
      auto_close_enabled: Boolean(form.querySelector('input[name="auto_close_enabled"]:checked')),
      opening_prompt: optionalValue(form.elements.opening_prompt?.value) ||
        "Tell us what happened, who is affected, and what you need from staff."
    };
    const staffRole = optionalValue(form.elements.staff_role_id?.value);
    if (staffRole) {
      config.staff_role_id = staffRole;
    }
    if (config.auto_close_enabled) {
      config.auto_close_hours = numberValue(form, "auto_close_hours", "Auto-close hours");
    }
    return config;
  }

  function updateTicketCategoryPreview() {
    const form = ticketCategoryForm();
    const preview = document.querySelector("[data-tj-ticket-config-preview]");
    if (!form || !preview) {
      return;
    }
    try {
      preview.textContent = JSON.stringify(ticketCategoryConfigPayload(form), null, 2);
      preview.classList.remove("error");
    } catch (error) {
      preview.textContent = error.message;
      preview.classList.add("error");
    }
  }

  function activityContent(form) {
    const days = [
      ["monday", "Monday"],
      ["tuesday", "Tuesday"],
      ["wednesday", "Wednesday"],
      ["thursday", "Thursday"],
      ["friday", "Friday"],
      ["saturday", "Saturday"],
      ["sunday", "Sunday"]
    ];
    const lines = [];
    for (const [key, label] of days) {
      const value = optionalValue(form.elements[`activity_${key}`]?.value);
      if (value) {
        lines.push(`**${label}**\n${value}`);
      }
    }
    return lines.join("\n\n");
  }

  function reminderOffsets(form) {
    const offsets = Array.from(form.querySelectorAll('input[name="reminder_offset"]:checked'))
      .map((input) => Number.parseInt(input.value, 10))
      .filter((value) => Number.isFinite(value) && value > 0);
    const custom = optionalValue(form.elements.custom_reminders?.value);
    if (custom) {
      for (const part of custom.split(",")) {
        const value = Number.parseInt(part.trim(), 10);
        if (Number.isFinite(value) && value > 0) {
          offsets.push(value);
        }
      }
    }
    return Array.from(new Set(offsets)).sort((a, b) => a - b);
  }

  function identityPayload(form) {
    let content = optionalValue(form.elements.content && form.elements.content.value) || activityContent(form);
    if (!content) {
      throw new Error("Message content required.");
    }
    const heading = optionalValue(form.elements.heading && form.elements.heading.value);
    const subheading = optionalValue(form.elements.subheading && form.elements.subheading.value);
    const line = optionalValue(form.elements.line && form.elements.line.value);
    const roleId = optionalValue(form.elements.mention_role_id && form.elements.mention_role_id.value);
    const sections = [];
    if (roleId) {
      sections.push(`<@&${roleId}>`);
    }
    if (heading) {
      sections.push(`**${heading}**`);
    }
    if (subheading) {
      sections.push(`_${subheading}_`);
    }
    if (line) {
      sections.push(line);
    }
    sections.push(content);
    content = sections.join("\n");
    const payload = {
      content,
      allowed_mentions: { parse: [], users: [], roles: [], replied_user: false }
    };
    if (roleId) {
      payload.allowed_mentions.roles = [roleId];
    }
    const alias = optionalValue(form.elements.alias && form.elements.alias.value);
    const avatar = optionalValue(form.elements.avatar_url && form.elements.avatar_url.value);
    if (alias) {
      payload.username = alias;
    }
    if (avatar) {
      payload.avatar_url = avatar;
    }
    return payload;
  }

  function identityTemplate(form) {
    const payload = identityPayload(form);
    const template = { content: payload.content };
    if (payload.username) {
      template.alias = payload.username;
    }
    if (payload.avatar_url) {
      template.avatar_url = payload.avatar_url;
    }
    return template;
  }

  function localDateTimeToIso(value) {
    const trimmed = optionalValue(value);
    if (!trimmed) {
      throw new Error("Scheduled time required.");
    }
    const date = new Date(trimmed);
    if (Number.isNaN(date.getTime())) {
      throw new Error("Scheduled time is invalid.");
    }
    return date.toISOString();
  }

  function optionalDateTimeToIso(value) {
    const trimmed = optionalValue(value);
    if (!trimmed) {
      return null;
    }
    return localDateTimeToIso(trimmed);
  }

  function onboardingTestBody() {
    const userId = optionalValue(document.getElementById("tj-onboarding-test-user-id")?.value);
    if (!userId) {
      throw new Error("Test user id required.");
    }
    return {
      user_id: userId,
      username: optionalValue(document.getElementById("tj-onboarding-test-username")?.value)
    };
  }

  function selectedOptionText(select) {
    if (!select || select.selectedIndex < 0) {
      return "";
    }
    return select.options[select.selectedIndex].textContent || "";
  }

  let activeEventPreviewForm = null;

  function eventPreviewForm() {
    if (activeEventPreviewForm && document.body.contains(activeEventPreviewForm)) {
      return activeEventPreviewForm;
    }
    return document.querySelector('form[data-tj-action="create-event-series"]') ||
      document.querySelector('form[data-tj-action="create-scheduled-announcement"]');
  }

  function updateEventPreview() {
    const form = eventPreviewForm();
    const preview = document.getElementById("tj-event-preview");
    if (!form || !preview) {
      return;
    }
    const alias = optionalValue(form.elements.alias?.value) || "TJARVIS Events";
    const heading = optionalValue(form.elements.heading?.value) || "This Week";
    const subheading = optionalValue(form.elements.subheading?.value) || "Week ahead activities";
    const line = optionalValue(form.elements.line?.value) || "Doors open 15 minutes early.";
    const content = optionalValue(form.elements.content?.value) || activityContent(form) || "Monday 20:00 - Community night\nWednesday 19:30 - Clips review";
    const roleId = optionalValue(form.elements.mention_role_id?.value);
    const roleText = roleId ? `@${selectedOptionText(form.elements.mention_role_id).split(" (")[0]}` : "No role mention";
    preview.querySelector("[data-preview-alias]").textContent = alias;
    preview.querySelector("[data-preview-heading]").textContent = heading;
    preview.querySelector("[data-preview-subheading]").textContent = subheading;
    preview.querySelector("[data-preview-line]").textContent = line;
    preview.querySelector("[data-preview-content]").textContent = content;
    preview.querySelector("[data-preview-role]").textContent = roleText;
  }

  function fieldValue(form, name) {
    return form?.elements?.[name]?.value || "";
  }

  function shortOptionText(select, fallback = "") {
    const text = selectedOptionText(select);
    if (!text) {
      return fallback;
    }
    return text.replace(/^#/, "").split(" (")[0].trim() || fallback;
  }

  function formatPreviewTime(value, fallback) {
    const trimmed = optionalValue(value);
    if (!trimmed) {
      return fallback;
    }
    const date = new Date(trimmed);
    if (Number.isNaN(date.getTime())) {
      return trimmed;
    }
    return date.toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
  }

  function setModulePreview(id, values) {
    const preview = document.getElementById(id);
    if (!preview) {
      return;
    }
    const pairs = [
      ["[data-module-preview-alias]", values.alias],
      ["[data-module-preview-role]", values.role],
      ["[data-module-preview-heading]", values.heading],
      ["[data-module-preview-subheading]", values.subheading],
      ["[data-module-preview-line]", values.line],
      ["[data-module-preview-content]", values.content]
    ];
    for (const [selector, value] of pairs) {
      const target = preview.querySelector(selector);
      if (target) {
        target.textContent = value || "";
      }
    }
  }

  function substituteCommandTemplate(content, form) {
    const username = optionalValue(fieldValue(form, "username")) || "Terry";
    const userId = optionalValue(fieldValue(form, "user_id")) || "123456789012345678";
    const args = optionalValue(fieldValue(form, "args")) || "preview args";
    const guildId = document.body.dataset.tjGuildId || document.body.dataset.guildId || new URLSearchParams(window.location.search).get("guild_id") || "guild";
    return (content || "Hi {mention}, welcome to {guild_id}.")
      .replaceAll("{mention}", `@${username}`)
      .replaceAll("{username}", username)
      .replaceAll("{user_id}", userId)
      .replaceAll("{guild_id}", guildId)
      .replaceAll("{args}", args);
  }

  function substituteMemberTemplate(content, username, userId) {
    return (content || "")
      .replaceAll("{mention}", `@${username}`)
      .replaceAll("{username}", username)
      .replaceAll("{user_id}", userId);
  }

  function updateModulePreviews() {
    const commandForm = document.querySelector('form[data-tj-action="create-custom-command"]');
    const commandTestForm = document.querySelector('form[data-tj-action="test-custom-command"]');
    const commandName = optionalValue(fieldValue(commandForm, "name")) || "hello";
    const commandUser = optionalValue(fieldValue(commandTestForm, "username")) || "Terry";
    setModulePreview("tj-command-preview", {
      alias: "TJARVIS Commands",
      role: "No role mention",
      heading: `/${commandName}`,
      subheading: "Custom command response",
      line: `Triggered by ${commandUser}`,
      content: substituteCommandTemplate(fieldValue(commandForm, "content"), commandTestForm)
    });

    const rolePanelForm = document.querySelector('form[data-tj-action="create-role-panel"]');
    const roleOptionForm = document.querySelector('form[data-tj-action="add-role-panel-option"]');
    const roleTitle = optionalValue(fieldValue(rolePanelForm, "title")) || "Choose your roles";
    const roleLabel = optionalValue(fieldValue(roleOptionForm, "label")) ||
      shortOptionText(roleOptionForm?.elements?.role_id, "Member");
    const roleEmoji = optionalValue(fieldValue(roleOptionForm, "emoji")) || "•";
    const roleDescription = optionalValue(fieldValue(roleOptionForm, "description")) ||
      "Tap the matching reaction or menu option to claim this role.";
    setModulePreview("tj-role-panel-preview", {
      alias: "TJARVIS Roles",
      role: "No role mention",
      heading: roleTitle,
      subheading: "Self-serve Discord roles",
      line: "Members can opt into roles from this panel.",
      content: `${roleEmoji} ${roleLabel}\n${roleDescription}`
    });

    const ticketCategoryForm = document.querySelector('form[data-tj-action="create-ticket-category"]');
    const ticketOpenForm = document.querySelector('form[data-tj-action="open-ticket-category"]');
    const ticketSubject = optionalValue(fieldValue(ticketOpenForm, "subject")) ||
      optionalValue(fieldValue(ticketCategoryForm, "name")) ||
      "Support ticket";
    const ticketUser = optionalValue(fieldValue(ticketOpenForm, "opener_user_id")) || "123456789012345678";
    const ticketSummary = optionalValue(fieldValue(ticketOpenForm, "summary")) ||
      optionalValue(fieldValue(ticketCategoryForm, "opening_prompt")) ||
      "A member opened a support request from the dashboard flow.";
    const ticketRole = optionalValue(fieldValue(ticketCategoryForm, "staff_role_id"))
      ? `@${shortOptionText(ticketCategoryForm?.elements?.staff_role_id, "staff")}`
      : "No role mention";
    setModulePreview("tj-ticket-preview", {
      alias: "TJARVIS Support",
      role: ticketRole,
      heading: ticketSubject,
      subheading: "Ticket opened",
      line: `Opened by member ${ticketUser}`,
      content: ticketSummary
    });

    const welcomeForm = document.querySelector('form[data-tj-action="create-welcome-rule"]');
    const goodbyeForm = document.querySelector('form[data-tj-action="create-goodbye-rule"]');
    const onboardingUser = optionalValue(document.getElementById("tj-onboarding-test-username")?.value) || "Terry";
    const onboardingUserId = optionalValue(document.getElementById("tj-onboarding-test-user-id")?.value) || "123456789012345678";
    const welcomeChannel = shortOptionText(welcomeForm?.elements?.channel_id, "selected channel");
    const goodbyeChannel = shortOptionText(goodbyeForm?.elements?.channel_id, "selected channel");
    setModulePreview("tj-welcome-preview", {
      alias: optionalValue(fieldValue(welcomeForm, "alias")) || "TJARVIS Arrivals",
      role: "No role mention",
      heading: "Welcome to the server",
      subheading: "Arrival message",
      line: `Posting to #${welcomeChannel} for ${onboardingUser}`,
      content: substituteMemberTemplate(fieldValue(welcomeForm, "content") || "Welcome {mention}!", onboardingUser, onboardingUserId)
    });
    setModulePreview("tj-goodbye-preview", {
      alias: optionalValue(fieldValue(goodbyeForm, "alias")) || "TJARVIS Departures",
      role: "No role mention",
      heading: "Member departed",
      subheading: "Departure message",
      line: `Posting to #${goodbyeChannel} for ${onboardingUser}`,
      content: substituteMemberTemplate(fieldValue(goodbyeForm, "content") || "{username} left the server.", onboardingUser, onboardingUserId)
    });

    const pollForm = document.querySelector('form[data-tj-action="create-poll"]');
    const pollOptions = lineOptions(fieldValue(pollForm, "options"))
      .map((option, index) => `${index + 1}. ${option.label}`)
      .join("\n") || "1. Community night\n2. Tournament";
    setModulePreview("tj-poll-preview", {
      alias: "TJARVIS Polls",
      role: "No role mention",
      heading: optionalValue(fieldValue(pollForm, "question")) || "What should we run this weekend?",
      subheading: pollForm?.querySelector('input[name="multiple_choice"]:checked') ? "Multiple choice poll" : "Single choice poll",
      line: formatPreviewTime(fieldValue(pollForm, "closes_at"), "Open until closed"),
      content: pollOptions
    });

    const giveawayForm = document.querySelector('form[data-tj-action="create-giveaway"]');
    const winnerCount = optionalValue(fieldValue(giveawayForm, "winner_count")) || "1";
    setModulePreview("tj-giveaway-preview", {
      alias: "TJARVIS Giveaways",
      role: "No role mention",
      heading: optionalValue(fieldValue(giveawayForm, "prize")) || "VIP role for one week",
      subheading: `${winnerCount} winner${winnerCount === "1" ? "" : "s"}`,
      line: formatPreviewTime(fieldValue(giveawayForm, "closes_at"), "Entries close at the scheduled time."),
      content: "React or enter to join this giveaway."
    });

    const birthdayForm = document.querySelector('form[data-tj-action="upsert-birthday"]');
    const birthdayAnnounceForm = document.querySelector('form[data-tj-action="announce-birthday"]');
    const birthdayUser = optionalValue(fieldValue(birthdayAnnounceForm, "user_id")) ||
      optionalValue(fieldValue(birthdayForm, "user_id")) ||
      "123456789012345678";
    const birthdayDate = optionalValue(fieldValue(birthdayAnnounceForm, "announced_for")) ||
      `${optionalValue(fieldValue(birthdayForm, "month")) || "7"}/${optionalValue(fieldValue(birthdayForm, "day")) || "1"}`;
    setModulePreview("tj-birthday-preview", {
      alias: "TJARVIS Birthdays",
      role: "No role mention",
      heading: "Happy birthday",
      subheading: "Birthday announcement",
      line: `For ${birthdayDate} in ${optionalValue(fieldValue(birthdayForm, "timezone")) || "Europe/London"}`,
      content: `Happy birthday, <@${birthdayUser}>!`
    });
  }

  document.addEventListener("input", (event) => {
    const form = event.target.closest('form[data-tj-action="create-event-series"], form[data-tj-action="create-scheduled-announcement"]');
    if (form) {
      activeEventPreviewForm = form;
      updateEventPreview();
    }
    if (event.target.closest("[data-tj-levels-settings-form]")) {
      updateLevelsSettingsPreview();
    }
    if (event.target.closest("[data-tj-ticket-category-form]")) {
      updateTicketCategoryPreview();
    }
    if (event.target.closest("form[data-tj-action]")) {
      updateModulePreviews();
    }
  });

  document.addEventListener("change", (event) => {
    const form = event.target.closest('form[data-tj-action="create-event-series"], form[data-tj-action="create-scheduled-announcement"]');
    if (form) {
      activeEventPreviewForm = form;
      updateEventPreview();
    }
    if (event.target.closest("[data-tj-levels-settings-form]")) {
      updateLevelsSettingsPreview();
    }
    if (event.target.closest("[data-tj-ticket-category-form]")) {
      updateTicketCategoryPreview();
    }
    if (event.target.closest("form[data-tj-action]")) {
      updateModulePreviews();
    }
  });

  document.addEventListener("focusin", (event) => {
    const form = event.target.closest('form[data-tj-action="create-event-series"], form[data-tj-action="create-scheduled-announcement"]');
    if (form) {
      activeEventPreviewForm = form;
      updateEventPreview();
    }
    if (event.target.closest("form[data-tj-action]")) {
      updateModulePreviews();
    }
  });

  updateEventPreview();
  updateModulePreviews();
  for (const id of ["tj-onboarding-test-user-id", "tj-onboarding-test-username"]) {
    document.getElementById(id)?.addEventListener("input", updateModulePreviews);
  }
  updateTicketCategoryPreview();
  loadModuleLivePanels();
  loadLevelsSettingsForm();

  document.addEventListener("submit", async (event) => {
    const form = event.target.closest("form[data-tj-action]");
    if (!form) {
      return;
    }
    event.preventDefault();
    const action = form.dataset.tjAction;
    try {
      if (action === "update-admin-rbac") {
        const selected = Array.from(form.querySelectorAll('input[name="role_id"]:checked'));
        await api("/api/admin/rbac", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            role_ids: selected.map((input) => input.value),
            owner_bypass: Boolean(form.querySelector('input[name="owner_bypass"]:checked'))
          }
        });
        window.location.reload();
      }
      if (action === "create-webhook") {
        const payload = await api("/api/webhooks", {
          method: "POST",
          body: {
            dry_run: dryRun,
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            name: requiredValue(form, "name", "Webhook name")
          }
        });
        setResult(`Webhook ${recordStatusLabel(payload.status)}: ${payload.webhook.name}.`, payload.dry_run ? "warning" : "success");
        window.setTimeout(() => window.location.reload(), 450);
        return;
      }
      if (action === "test-webhook") {
        const payload = await api("/api/webhooks/test", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            content: requiredValue(form, "content", "Message")
          }
        });
        setResult(`Webhook test mode recorded: ${payload.delivery_id}.`, payload.broad_ping_detected ? "warning" : "success");
        return;
      }
      if (action === "create-group") {
        const selected = Array.from(form.querySelectorAll('input[name="channel_id"]:checked'));
        const channels = selected.map((input) => {
          const language = form.elements[`language_${input.value}`].value.trim();
          return { channel_id: input.value, language };
        }).filter((channel) => channel.language);
        if (channels.length < 2) {
          throw new Error("Select at least two channels with languages.");
        }
        await api("/api/translation/groups", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: form.elements.name.value.trim(),
            channels
          }
        });
        window.location.reload();
      }
      if (action === "create-route") {
        const source = form.elements.source_channel_id.value;
        const target = form.elements.target_channel_id.value;
        if (source === target) {
          throw new Error("Source and target channels must differ.");
        }
        await api("/api/translation/routes", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            source_channel_id: source,
            target_channel_id: target,
            source_language: form.elements.source_language.value.trim(),
            target_language: form.elements.target_language.value.trim()
          }
        });
        window.location.reload();
      }
      if (action === "test-translation-provider") {
        const sourceLanguage = form.elements.source_language.value.trim();
        const targetLanguage = form.elements.target_language.value.trim();
        const text = form.elements.text.value.trim();
        if (!sourceLanguage || !targetLanguage || !text) {
          throw new Error("Source language, target language, and sample text are required.");
        }
        const payload = await api("/api/translation/test", {
          method: "POST",
          body: {
            source_language: sourceLanguage,
            target_language: targetLanguage,
            text
          }
        });
        const output = document.getElementById("tj-translation-test-output");
        if (output) {
          output.textContent = payload.translated_text || "";
        }
        setResult(`Translation test complete: ${payload.input_chars} to ${payload.output_chars} characters.`, "success");
      }
      if (action === "create-automod-rule") {
        await api("/api/automod/rules", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: requiredValue(form, "name", "Rule name"),
            rule_kind: form.elements.rule_kind.value,
            mode: form.elements.mode.value,
            config: {
              action_kind: form.elements.action_kind.value,
              max_mentions: numberValue(form, "max_mentions", "Max mentions"),
              caps_ratio: floatValue(form, "caps_ratio", "Caps ratio"),
              min_caps_letters: numberValue(form, "min_caps_letters", "Minimum caps letters"),
              pattern: optionalValue(form.elements.pattern.value),
              timeout_seconds: optionalNumberValue(form, "timeout_seconds"),
              escalation_level: optionalNumberValue(form, "escalation_level")
            }
          }
        });
        await loadModuleLivePanels();
        setResult("Automod rule created.", "success");
      }
      if (action === "test-automod") {
        const payload = await api("/api/automod/test", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            user_id: requiredValue(form, "user_id", "User id"),
            message_id: optionalValue(form.elements.message_id.value),
            content: requiredValue(form, "content", "Message content")
          }
        });
        await loadModuleLivePanels();
        setResult(`Automod test matched ${payload.matches.length} rules.`, payload.matches.length ? "warning" : "success");
      }
      if (action === "create-moderation-case") {
        const payload = await api("/api/moderation/cases", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            target_user_id: requiredValue(form, "target_user_id", "Target user id"),
            moderator_user_id: optionalValue(form.elements.moderator_user_id.value),
            case_kind: form.elements.case_kind.value,
            reason: optionalValue(form.elements.reason.value)
          }
        });
        await loadModuleLivePanels();
        setResult(`Moderation case created: ${payload.id || payload.case?.id}.`, "success");
      }
      if (action === "record-moderation-action") {
        const caseId = requiredValue(form, "case_id", "Case id");
        await api(`/api/moderation/cases/${caseId}/actions`, {
          method: "POST",
          body: {
            action_kind: form.elements.action_kind.value,
            reason: optionalValue(form.elements.reason.value)
          }
        });
        await loadModuleLivePanels();
        setResult("Moderation action recorded.", "success");
      }
      if (action === "create-custom-command") {
        await api("/api/commands/custom", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: requiredValue(form, "name", "Command name"),
            template: { content: requiredValue(form, "content", "Response") },
            config: {}
          }
        });
        await loadModuleLivePanels();
        setResult("Custom command created.", "success");
      }
      if (action === "create-alias") {
        await api("/api/commands/aliases", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            alias: requiredValue(form, "alias", "Alias"),
            target: requiredValue(form, "target", "Target command")
          }
        });
        await loadModuleLivePanels();
        setResult("Command alias created.", "success");
      }
      if (action === "test-custom-command") {
        const commandId = requiredValue(form, "command_id", "Command id");
        const payload = await api(`/api/commands/custom/${commandId}/test`, {
          method: "POST",
          body: {
            user_id: requiredValue(form, "user_id", "User id"),
            username: optionalValue(form.elements.username.value),
            channel_id: form.elements.channel_id.value,
            args: optionalValue(form.elements.args.value)
          }
        });
        setResult(`Command preview queued: ${payload.delivery_id}.`, "success");
      }
      if (action === "create-role-panel") {
        await api("/api/roles/panels", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: optionalValue(form.elements.channel_id.value),
            title: requiredValue(form, "title", "Panel title")
          }
        });
        await loadModuleLivePanels();
        setResult("Role panel created.", "success");
        window.setTimeout(() => window.location.reload(), 500);
      }
      if (action === "add-role-panel-option") {
        const panelId = requiredValue(form, "panel_id", "Panel id");
        await api(`/api/roles/panels/${panelId}/options`, {
          method: "POST",
          body: {
            role_id: form.elements.role_id.value,
            label: requiredValue(form, "label", "Label"),
            description: optionalValue(form.elements.description.value),
            emoji: optionalValue(form.elements.emoji.value)
          }
        });
        await loadModuleLivePanels();
        setResult("Role panel option added.", "success");
        window.setTimeout(() => window.location.reload(), 500);
      }
      if (action === "create-reaction-role") {
        await api("/api/roles/reaction-roles", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            message_id: requiredValue(form, "message_id", "Message id"),
            role_id: form.elements.role_id.value,
            emoji: requiredValue(form, "emoji", "Emoji")
          }
        });
        await loadModuleLivePanels();
        setResult("Reaction role created.", "success");
        window.location.reload();
      }
      if (action === "create-ticket-category") {
        await api("/api/tickets/categories", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: requiredValue(form, "name", "Category name"),
            config: ticketCategoryConfigPayload(form)
          }
        });
        await loadModuleLivePanels();
        setResult("Ticket category created.", "success");
      }
      if (action === "open-ticket-category") {
        const categoryId = requiredValue(form, "category_id", "Category id");
        const payload = await api(`/api/tickets/categories/${categoryId}/open`, {
          method: "POST",
          body: {
            opener_user_id: requiredValue(form, "opener_user_id", "Opener user id"),
            channel_id: form.elements.channel_id.value,
            subject: optionalValue(form.elements.subject.value),
            summary: optionalValue(form.elements.summary.value)
          }
        });
        await loadModuleLivePanels();
        setResult(`Ticket preview queued: ${payload.delivery_id}.`, "success");
      }
      if (action === "create-form") {
        await api("/api/forms", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: requiredValue(form, "name", "Form name")
          }
        });
        await loadModuleLivePanels();
        setResult("Form created.", "success");
      }
      if (action === "add-form-field") {
        const formId = requiredValue(form, "form_id", "Form id");
        await api(`/api/forms/${formId}/fields`, {
          method: "POST",
          body: {
            field_key: requiredValue(form, "field_key", "Field key"),
            label: requiredValue(form, "label", "Label"),
            field_kind: form.elements.field_kind.value,
            required: Boolean(form.querySelector('input[name="required"]:checked'))
          }
        });
        await loadModuleLivePanels();
        setResult("Form field added.", "success");
      }
      if (action === "create-poll") {
        const options = lineOptions(form.elements.options.value);
        if (options.length < 2) {
          throw new Error("Polls require at least two options.");
        }
        const payload = await api("/api/polls", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: optionalValue(form.elements.channel_id.value),
            question: requiredValue(form, "question", "Question"),
            multiple_choice: Boolean(form.querySelector('input[name="multiple_choice"]:checked')),
            closes_at: optionalDateTimeToIso(form.elements.closes_at.value),
            options
          }
        });
        await loadModuleLivePanels();
        setResult(
          payload.poll?.close_job_id
            ? `Poll created. Scheduled close job ${payload.poll.close_job_id}.`
            : "Poll created.",
          "success"
        );
      }
      if (action === "poll-results") {
        const pollId = requiredValue(form, "poll_id", "Poll id");
        const payload = await api(`/api/polls/${pollId}/results`);
        renderLifecycleOutput(payload);
        setResult("Poll results loaded.", "success");
      }
      if (action === "close-poll") {
        const pollId = requiredValue(form, "poll_id", "Poll id");
        const payload = await api(`/api/polls/${pollId}/close`, {
          method: "POST",
          body: {}
        });
        renderLifecycleOutput(payload);
        await loadModuleLivePanels();
        setResult("Poll closed.", "success");
      }
      if (action === "create-giveaway") {
        const payload = await api("/api/giveaways", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: optionalValue(form.elements.channel_id.value),
            prize: requiredValue(form, "prize", "Prize"),
            winner_count: numberValue(form, "winner_count", "Winner count"),
            closes_at: localDateTimeToIso(form.elements.closes_at.value)
          }
        });
        await loadModuleLivePanels();
        setResult(
          payload.giveaway?.lifecycle_job_id
            ? `Giveaway created. Scheduled lifecycle job ${payload.giveaway.lifecycle_job_id}.`
            : `Giveaway created: ${payload.giveaway.id}.`,
          "success"
        );
      }
      if (action === "close-giveaway") {
        const giveawayId = requiredValue(form, "giveaway_id", "Giveaway id");
        const payload = await api(`/api/giveaways/${giveawayId}/close`, {
          method: "POST",
          body: {}
        });
        renderLifecycleOutput(payload);
        await loadModuleLivePanels();
        setResult("Giveaway closed.", "success");
      }
      if (action === "draw-giveaway") {
        const giveawayId = requiredValue(form, "giveaway_id", "Giveaway id");
        const payload = await api(`/api/giveaways/${giveawayId}/draw`, {
          method: "POST",
          body: {}
        });
        renderLifecycleOutput(payload);
        await loadModuleLivePanels();
        setResult("Giveaway winners drawn.", "success");
      }
      if (action === "reroll-giveaway") {
        const giveawayId = requiredValue(form, "giveaway_id", "Giveaway id");
        const payload = await api(`/api/giveaways/${giveawayId}/reroll`, {
          method: "POST",
          body: {}
        });
        renderLifecycleOutput(payload);
        await loadModuleLivePanels();
        setResult("Giveaway winners rerolled.", "success");
      }
      if (action === "disqualify-giveaway-entry") {
        const giveawayId = requiredValue(form, "giveaway_id", "Giveaway id");
        const payload = await api(`/api/giveaways/${giveawayId}/entries/disqualify`, {
          method: "POST",
          body: {
            user_id: requiredValue(form, "user_id", "User id")
          }
        });
        renderLifecycleOutput(payload);
        await loadModuleLivePanels();
        setResult(
          payload.removed_entry ? "Giveaway entry disqualified." : "No matching giveaway entry found.",
          payload.removed_entry ? "success" : "warning"
        );
      }
      if (action === "set-levels-settings") {
        await api("/api/levels/settings", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            settings: levelsSettingsPayload(form)
          }
        });
        await loadModuleLivePanels();
        setResult("Level settings saved.", "success");
      }
      if (action === "award-xp") {
        const payload = await api("/api/levels/award", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            user_id: requiredValue(form, "user_id", "User id"),
            channel_id: optionalValue(form.elements.channel_id.value),
            amount: numberValue(form, "amount", "XP amount"),
            reason: optionalValue(form.elements.reason.value)
          }
        });
        await loadModuleLivePanels();
        setResult(`XP now ${payload.member.xp}.`, "success");
      }
      if (action === "create-level-role") {
        await api("/api/levels/roles", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            level: numberValue(form, "level", "Level"),
            role_id: form.elements.role_id.value
          }
        });
        await loadModuleLivePanels();
        setResult("Level role created.", "success");
      }
      if (action === "upsert-birthday") {
        await api("/api/birthdays", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            user_id: requiredValue(form, "user_id", "User id"),
            month: numberValue(form, "month", "Month"),
            day: numberValue(form, "day", "Day"),
            timezone: requiredValue(form, "timezone", "Timezone"),
            privacy: form.elements.privacy.value
          }
        });
        await loadModuleLivePanels();
        setResult("Birthday saved.", "success");
      }
      if (action === "announce-birthday") {
        const userId = requiredValue(form, "user_id", "User id");
        const body = {
          guild_id: form.dataset.guildId,
          channel_id: form.elements.channel_id.value,
          announced_for: optionalValue(form.elements.announced_for.value)
        };
        const payload = await api(`/api/birthdays/${userId}/announce`, {
          method: "POST",
          body
        });
        await loadModuleLivePanels();
        setResult(`Birthday announcement queued: ${payload.delivery_id}.`, "success");
      }
      if (action === "record-reputation-event") {
        const payload = await api("/api/reputation/events", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            giver_user_id: optionalValue(form.elements.giver_user_id.value),
            target_user_id: requiredValue(form, "target_user_id", "Target user id"),
            amount: numberValue(form, "amount", "Reputation amount"),
            reason: optionalValue(form.elements.reason.value)
          }
        });
        await loadModuleLivePanels();
        setResult(`Reputation now ${payload.member.reputation}.`, "success");
      }
      if (action === "record-economy-transaction") {
        const payload = await api("/api/economy/transactions", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            user_id: requiredValue(form, "user_id", "User id"),
            amount: numberValue(form, "amount", "Economy amount"),
            reason: requiredValue(form, "reason", "Reason"),
            metadata: {}
          }
        });
        await loadModuleLivePanels();
        setResult(`Balance now ${payload.account.balance}.`, "success");
      }
      if (action === "create-economy-shop-item") {
        await api("/api/economy/shop", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            name: requiredValue(form, "name", "Shop item name"),
            price: numberValue(form, "price", "Price"),
            config: {}
          }
        });
        await loadModuleLivePanels();
        setResult("Shop item created.", "success");
      }
      if (action === "create-music-queue") {
        await api("/api/music/queues", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            voice_channel_id: requiredValue(form, "voice_channel_id", "Voice channel"),
            text_channel_id: requiredValue(form, "text_channel_id", "Text channel")
          }
        });
        await loadModuleLivePanels();
        setResult("Music queue created.", "success");
      }
      if (action === "add-music-track") {
        const queueId = requiredValue(form, "queue_id", "Queue id");
        const body = {
          requester_user_id: requiredValue(form, "requester_user_id", "Requester user id"),
          source_url: requiredValue(form, "source_url", "Source URL"),
          title: optionalValue(form.elements.title.value),
          duration_seconds: optionalNumberValue(form, "duration_seconds")
        };
        await api(`/api/music/queues/${queueId}/tracks`, {
          method: "POST",
          body
        });
        await loadModuleLivePanels();
        setResult("Track added.", "success");
      }
      if (action === "create-event-source") {
        const config = {};
        const feedUrl = optionalValue(form.elements.feed_url.value);
        const feedPayload = optionalValue(form.elements.feed_payload.value);
        if (feedUrl && feedPayload) {
          throw new Error("Use a feed URL or inline payload, not both.");
        }
        if (feedUrl) {
          config.feed_url = feedUrl;
        }
        if (feedPayload) {
          config.feed_payload = feedPayload;
        }
        if (!feedUrl && !feedPayload) {
          throw new Error("Feed URL or inline payload required.");
        }
        config.announcement_channel_id = form.elements.announcement_channel_id.value;
        const alias = optionalValue(form.elements.alias.value);
        const avatar = optionalValue(form.elements.avatar_url.value);
        if (alias) {
          config.alias = alias;
        }
        if (avatar) {
          config.avatar_url = avatar;
        }
        await api("/api/events/sources", {
          method: "POST",
          body: {
            dry_run: dryRun,
            guild_id: form.dataset.guildId,
            source_kind: form.elements.source_kind.value,
            name: form.elements.name.value.trim(),
            config
          }
        });
        window.location.reload();
      }
      if (action === "create-event-series") {
        await api("/api/events/series", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            name: form.elements.name.value.trim(),
            cadence: form.elements.cadence.value,
            timezone: form.elements.timezone.value.trim() || "UTC",
            send_weekday: Number.parseInt(form.elements.send_weekday.value, 10),
            send_time: form.elements.send_time.value || "00:00",
            start_date: form.elements.start_date.value,
            end_date: optionalValue(form.elements.end_date.value),
            content: { payload: identityPayload(form) },
            reminder_offsets_minutes: reminderOffsets(form)
          }
        });
        window.location.reload();
      }
      if (action === "create-scheduled-announcement") {
        await api("/api/scheduled-announcements", {
          method: "POST",
          body: {
            dry_run: dryRun,
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            scheduled_for: localDateTimeToIso(form.elements.scheduled_for.value),
            content: { payload: identityPayload(form) }
          }
        });
        window.location.reload();
      }
      if (action === "create-welcome-rule") {
        await api("/api/onboarding/welcome-rules", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            template: identityTemplate(form)
          }
        });
        window.location.reload();
      }
      if (action === "create-goodbye-rule") {
        await api("/api/onboarding/goodbye-rules", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            channel_id: form.elements.channel_id.value,
            template: identityTemplate(form)
          }
        });
        window.location.reload();
      }
      if (action === "create-autorole-rule") {
        await api("/api/onboarding/autorole-rules", {
          method: "POST",
          body: {
            guild_id: form.dataset.guildId,
            role_id: form.elements.role_id.value,
            config: {}
          }
        });
        window.location.reload();
      }
    } catch (error) {
      setResult(error.message, "error");
    }
  });

  document.addEventListener("click", async (event) => {
    const button = event.target.closest("button[data-tj-action]");
    if (!button) {
      return;
    }
    const action = button.dataset.tjAction;
    try {
      if (action === "remember-secret") {
        if (!secretInput || !secretInput.value.trim()) {
          throw new Error("Admin secret required.");
        }
        sessionStorage.setItem("tj_admin_secret", secretInput.value.trim());
        setResult("Ready.");
        return;
      }
      if (action === "sync-channels") {
        setResult("Syncing Discord channels...");
        const payload = await api(`/api/discord/guilds/${button.dataset.guildId}/channels/sync`, {
          method: "POST",
          body: {}
        });
        setResult(`Synced ${payload.channels.length} channels and ${payload.roles.length} roles.`);
        window.location.reload();
      }
      if (action === "refresh-live-data") {
        setResult("Refreshing module data...");
        await loadModuleLivePanels();
        setResult("Module data refreshed.", "success");
        return;
      }
      if (action === "reset-log-filters") {
        if (logSearch) {
          logSearch.value = "";
        }
        if (logModule) {
          logModule.value = "";
        }
        if (logAction) {
          logAction.value = "";
        }
        applyLogFilters();
        toast("Log filters reset.", "success");
        return;
      }
      if (action === "reset-channel-filters") {
        if (channelSearch) {
          channelSearch.value = "";
        }
        if (channelStatus) {
          channelStatus.value = "";
        }
        if (channelKind) {
          channelKind.value = "";
        }
        applyChannelFilters();
        toast("Channel filters reset.", "success");
        return;
      }
      if (action === "apply-translation-suggestion") {
        const form = document.querySelector('form[data-tj-action="create-group"]');
        if (!form) {
          throw new Error("Create Mesh Group form is not available.");
        }
        for (const input of form.querySelectorAll('input[name="channel_id"]')) {
          input.checked = false;
          const languageInput = form.elements[`language_${input.value}`];
          if (languageInput) {
            languageInput.value = "";
          }
        }
        const pairs = (button.dataset.channels || "")
          .split(",")
          .map((pair) => pair.split(":"))
          .filter(([channelId, language]) => channelId && language);
        let applied = 0;
        for (const [channelId, language] of pairs) {
          const checkbox = Array.from(form.querySelectorAll('input[name="channel_id"]'))
            .find((input) => input.value === channelId);
          const languageInput = form.elements[`language_${channelId}`];
          if (!checkbox || !languageInput) {
            continue;
          }
          checkbox.checked = true;
          languageInput.value = language;
          applied += 1;
        }
        if (form.elements.name) {
          form.elements.name.value = button.dataset.name || "Live Translation Mesh";
        }
        form.scrollIntoView({ behavior: "smooth", block: "center" });
        setResult(`Suggested mesh applied to ${applied} channels. Review and save.`, applied >= 2 ? "success" : "warning");
        return;
      }
      if (action === "request-backup") {
        button.disabled = true;
        setResult("Queueing backup job...");
        const payload = await api("/api/backups", {
          method: "POST",
          body: {}
        });
        setResult(`Backup job queued: ${payload.job.id}.`, "success");
        window.setTimeout(() => window.location.reload(), 700);
        return;
      }
      if (action === "verify-backup") {
        const file = button.dataset.file;
        if (!file) {
          throw new Error("Backup file required.");
        }
        button.disabled = true;
        setResult(`Verifying ${file}...`);
        const payload = await api("/api/backups/verify", {
          method: "POST",
          body: { file }
        });
        setResult(`Backup ${payload.verified ? "verified" : "not verified"}: ${payload.status}.`, payload.verified ? "success" : "warning");
        window.setTimeout(() => window.location.reload(), 700);
        return;
      }
      if (action === "toggle-module") {
        const moduleKey = button.dataset.module;
        const enabled = button.dataset.enabled === "true";
        const guildId = document.body.dataset.tjGuildId || new URLSearchParams(window.location.search).get("guild_id");
        if (!moduleKey || !guildId) {
          throw new Error("Module and guild are required.");
        }
        button.disabled = true;
        setResult(`${enabled ? "Enabling" : "Disabling"} ${moduleKey}...`);
        await api(`/api/modules/${moduleKey}/${enabled ? "enable" : "disable"}`, {
          method: "POST",
          body: { guild_id: guildId }
        });
        setResult(`${moduleKey} ${enabled ? "enabled" : "disabled"}.`, "success");
        window.location.reload();
        return;
      }
      if (action === "check-webhook") {
        const payload = await api(`/api/webhooks/${button.dataset.id}/check`, {
          method: "POST",
          body: { dry_run: dryRun }
        });
        const latency = payload.latency_ms === null || payload.latency_ms === undefined ? "" : ` in ${payload.latency_ms}ms`;
        setResult(`Webhook check ${recordStatusLabel(payload.status)}${latency}.`, payload.dry_run ? "warning" : "success");
        window.setTimeout(() => window.location.reload(), 600);
        return;
      }
      if (action === "send-webhook") {
        const row = button.closest("[data-webhook-row]");
        const content = optionalValue(row?.querySelector('[name="content"]')?.value);
        if (!content) {
          throw new Error("Message content required.");
        }
        const payload = await api(`/api/webhooks/${button.dataset.id}/send`, {
          method: "POST",
          body: { content, dry_run: dryRun }
        });
        setResult(`Webhook send ${recordStatusLabel(payload.status)}: ${payload.delivery_id}.`, payload.dry_run || payload.broad_ping_detected ? "warning" : "success");
        return;
      }
      if (action === "patch-group") {
        await api(`/api/translation/groups/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "delete-group") {
        await api(`/api/translation/groups/${button.dataset.id}`, { method: "DELETE" });
        window.location.reload();
      }
      if (action === "test-group") {
        const payload = await api(`/api/translation/groups/${button.dataset.id}/test`, {
          method: "POST",
          body: {}
        });
        setResult(`Test mode group test: ${payload.delivery_ids.length} delivery receipts.`);
      }
      if (action === "patch-route") {
        await api(`/api/translation/routes/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "delete-route") {
        await api(`/api/translation/routes/${button.dataset.id}`, { method: "DELETE" });
        window.location.reload();
      }
      if (action === "test-route") {
        const payload = await api(`/api/translation/routes/${button.dataset.id}/test`, {
          method: "POST"
        });
        setResult(`Test mode route test: ${payload.delivery_id}.`);
      }
      if (action === "patch-event-source") {
        await api(`/api/events/sources/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "ingest-event-source") {
        const payload = await api(`/api/events/sources/${button.dataset.id}/enqueue-ingest`, {
          method: "POST",
          body: {}
        });
        setResult(`Event ingest queued: ${payload.job.id}.`);
      }
      if (action === "patch-event-series") {
        await api(`/api/events/series/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "announce-event") {
        const row = button.closest("[data-event-row]");
        const alias = optionalValue(row.querySelector('[name="alias"]').value);
        const avatar = optionalValue(row.querySelector('[name="avatar_url"]').value);
        const body = {
          dry_run: dryRun,
          channel_id: row.querySelector('[name="channel_id"]').value
        };
        if (alias) {
          body.alias = alias;
        }
        if (avatar) {
          body.avatar_url = avatar;
        }
        const payload = await api(`/api/events/${button.dataset.id}/announce`, {
          method: "POST",
          body
        });
        setResult(`Event announcement queued: ${payload.delivery_id}.`);
      }
      if (action === "create-event-reminder") {
        const row = button.closest("[data-event-row]");
        const alias = optionalValue(row.querySelector('[name="alias"]').value);
        const avatar = optionalValue(row.querySelector('[name="avatar_url"]').value);
        const body = {
          dry_run: dryRun,
          channel_id: row.querySelector('[name="channel_id"]').value,
          remind_at: localDateTimeToIso(row.querySelector('[name="remind_at"]').value)
        };
        if (alias) {
          body.alias = alias;
        }
        if (avatar) {
          body.avatar_url = avatar;
        }
        const payload = await api(`/api/events/${button.dataset.id}/reminders`, {
          method: "POST",
          body
        });
        setResult(`Event reminder queued: ${payload.reminder.id}.`);
      }
      if (action === "patch-welcome-rule") {
        await api(`/api/onboarding/welcome-rules/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "patch-goodbye-rule") {
        await api(`/api/onboarding/goodbye-rules/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "test-welcome-rule") {
        const payload = await api(`/api/onboarding/welcome-rules/${button.dataset.id}/test`, {
          method: "POST",
          body: onboardingTestBody()
        });
        setResult(`Test mode welcome preview: ${payload.delivery_id}.`);
      }
      if (action === "test-goodbye-rule") {
        const payload = await api(`/api/onboarding/goodbye-rules/${button.dataset.id}/test`, {
          method: "POST",
          body: onboardingTestBody()
        });
        setResult(`Test mode departure preview: ${payload.delivery_id}.`);
      }
      if (action === "patch-autorole-rule") {
        await api(`/api/onboarding/autorole-rules/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "publish-role-panel") {
        button.disabled = true;
        setResult("Queueing role panel publish...");
        const payload = await api(`/api/roles/panels/${button.dataset.id}/publish`, {
          method: "POST",
          body: { dry_run: dryRun }
        });
        await loadModuleLivePanels();
        setResult(`Role panel publish queued: ${payload.delivery_id}.`, payload.dry_run ? "warning" : "success");
        return;
      }
      if (action === "patch-role-panel") {
        await api(`/api/roles/panels/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "patch-reaction-role") {
        await api(`/api/roles/reaction-roles/${button.dataset.id}`, {
          method: "PATCH",
          body: { enabled: button.dataset.enabled === "true" }
        });
        window.location.reload();
      }
      if (action === "test-autorole-rule") {
        const payload = await api(`/api/onboarding/autorole-rules/${button.dataset.id}/test`, {
          method: "POST",
          body: onboardingTestBody()
        });
        setResult(`Test mode auto role assignment: ${payload.assignment.id}.`);
      }
    } catch (error) {
      setResult(error.message, "error");
    }
  });
});
"#;

const ADMIN_CSS: &str = r#"
:root {
  color-scheme: dark;
  --bg: #060911;
  --canvas: #0a101b;
  --panel: #0f1724;
  --panel-2: #141f2e;
  --surface-0: #070b13;
  --surface-1: rgba(10, 16, 27, 0.88);
  --surface-2: rgba(16, 25, 38, 0.94);
  --surface-hover: rgba(255, 255, 255, 0.06);
  --line: rgba(142, 178, 203, 0.17);
  --line-2: rgba(76, 224, 214, 0.36);
  --divider-soft: rgba(142, 178, 203, 0.11);
  --text: #f6f8fb;
  --muted: #9ba8b7;
  --disabled: #637083;
  --cyan: #4ce0d6;
  --blue: #58a6ff;
  --violet: #9b8cff;
  --magenta: #ef72c8;
  --pink: #ef72c8;
  --green: #58e39f;
  --amber: #f7c45b;
  --red: #ff6f7d;
  --metal: #c1c9d4;
  --soft: rgba(255, 255, 255, 0.055);
  --glass: rgba(10, 16, 27, 0.86);
  --shadow: 0 18px 46px rgba(0, 0, 0, 0.26);
  --shadow-floating: 0 22px 58px rgba(0, 0, 0, 0.44);
  --focus-ring: rgba(76, 224, 214, 0.82);
  --page-pad-desktop: 24px;
  --page-pad-tablet: 18px;
  --page-pad-mobile: 14px;
  --card-pad: 14px;
  --gap: 10px;
  --gap-lg: 18px;
  --radius-sm: 7px;
  --radius-md: 8px;
  --radius-lg: 8px;
  --radius-pill: 999px;
  --motion-fast: 150ms ease;
  --motion-panel: 190ms ease;
  --font-ui: "Inter Tight", "Inter", "Geist", "Aptos", "SF Pro Text", -apple-system, BlinkMacSystemFont, "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
  --font-display: "Inter Tight", "Geist", "Aptos Display", "SF Pro Display", -apple-system, BlinkMacSystemFont, "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif;
  --font-mono: "Geist Mono", "JetBrains Mono", "SF Mono", "Cascadia Code", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

* { box-sizing: border-box; }
html, body {
  min-height: 100%;
  max-width: 100%;
}
body {
  margin: 0;
  background:
    linear-gradient(90deg, rgba(76, 224, 214, 0.04) 1px, transparent 1px),
    linear-gradient(180deg, rgba(76, 224, 214, 0.035) 1px, transparent 1px),
    linear-gradient(120deg, rgba(76, 224, 214, 0.06), transparent 34%, rgba(247, 196, 91, 0.025) 62%, rgba(239, 114, 200, 0.035) 92%),
    linear-gradient(180deg, rgba(15, 23, 36, 0.72), rgba(6, 9, 17, 1) 390px),
    var(--bg);
  background-size: 48px 48px, 48px 48px, auto, auto, auto;
  color: var(--text);
  font-family: var(--font-ui);
  font-optical-sizing: auto;
  font-size: 14px;
  letter-spacing: 0;
  text-rendering: geometricPrecision;
  -webkit-font-smoothing: antialiased;
  overflow-x: hidden;
}

::selection {
  background: rgba(76, 224, 214, 0.28);
  color: #ffffff;
}

a { color: inherit; text-decoration: none; }

:where(a, button, summary, input, select, textarea):focus-visible {
  outline: 2px solid var(--focus-ring);
  outline-offset: 3px;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

.ui-icon {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.9;
  stroke-linecap: round;
  stroke-linejoin: round;
}

code {
  color: var(--cyan);
  font: 12px var(--font-mono);
  overflow-wrap: anywhere;
}

.login-shell {
  min-height: 100vh;
  display: grid;
  place-items: center;
  padding: 24px;
}

.legal-shell {
  width: min(940px, 100%);
  min-height: 100vh;
  margin: 0 auto;
  display: grid;
  align-content: start;
  gap: 18px;
  padding: 24px;
}

.login-panel {
  width: min(520px, 100%);
  display: grid;
  gap: 20px;
  padding: 28px;
  border: 1px solid rgba(125, 174, 214, 0.22);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.052), rgba(255, 255, 255, 0.018)),
    rgba(10, 16, 29, 0.9);
  box-shadow: var(--shadow), inset 0 1px 0 rgba(255, 255, 255, 0.06);
}

.login-logo {
  width: fit-content;
}

.legal-panel {
  display: grid;
  gap: 18px;
  padding: 28px;
  border: 1px solid rgba(125, 174, 214, 0.22);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.052), rgba(255, 255, 255, 0.018)),
    rgba(10, 16, 29, 0.9);
  box-shadow: var(--shadow), inset 0 1px 0 rgba(255, 255, 255, 0.06);
}

.legal-brand {
  width: fit-content;
  min-width: min(100%, 260px);
  margin-bottom: 4px;
}

.login-copy h1 {
  margin: 8px 0 8px;
  font-family: var(--font-display);
  font-size: clamp(30px, 7vw, 46px);
  line-height: 1;
}

.legal-panel h1 {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(32px, 6vw, 54px);
  line-height: 1;
}

.legal-updated {
  margin: -6px 0 0;
  color: var(--muted);
}

.legal-section {
  display: grid;
  gap: 8px;
  padding-top: 14px;
  border-top: 1px solid rgba(125, 174, 214, 0.16);
}

.legal-section h2 {
  margin: 0;
  font-family: var(--font-display);
  font-size: 18px;
}

.legal-section p {
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 1.65;
}

.login-copy p {
  max-width: 44rem;
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 1.65;
}

.login-alert {
  display: grid;
  gap: 4px;
  padding: 12px 13px;
  border: 1px solid rgba(255, 202, 102, 0.28);
  border-radius: 8px;
  background: rgba(255, 202, 102, 0.075);
  color: var(--amber);
}

.login-alert.success {
  border-color: rgba(90, 242, 165, 0.36);
  background: rgba(90, 242, 165, 0.08);
  color: #bfffe0;
}

.login-alert span {
  color: var(--text);
  line-height: 1.45;
}

.login-meta {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
  margin: 0;
}

.login-meta div {
  min-width: 0;
  padding: 11px;
  border: 1px solid rgba(125, 174, 214, 0.15);
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.035);
}

.login-meta dt {
  color: var(--muted);
  font-size: 11px;
  text-transform: uppercase;
}

.login-meta dd {
  margin: 4px 0 0;
  overflow-wrap: anywhere;
  font-weight: 800;
}

.discord-login-button,
.session-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 9px;
  min-height: 42px;
  border: 1px solid rgba(98, 230, 243, 0.3);
  border-radius: 8px;
  background:
    linear-gradient(135deg, rgba(88, 101, 242, 0.92), rgba(98, 230, 243, 0.28)),
    rgba(255, 255, 255, 0.08);
  color: #fff;
  font-weight: 850;
  box-shadow: 0 14px 28px rgba(0, 0, 0, 0.2);
  transition: transform 150ms ease, border-color 150ms ease, box-shadow 150ms ease;
}

.discord-login-button:hover,
.session-action:hover {
  transform: translateY(-1px);
  border-color: rgba(98, 230, 243, 0.62);
  box-shadow: 0 18px 34px rgba(0, 0, 0, 0.24);
}

.discord-mark svg {
  width: 21px;
  height: 21px;
  fill: currentColor;
}

.session-action {
  min-height: 28px;
  padding: 5px 10px;
  background: rgba(255, 255, 255, 0.05);
  color: var(--text);
  font-size: 12px;
}

.app-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 14px 2px 0;
  color: var(--muted);
  font-size: 12px;
}

.app-footer nav {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.app-footer a {
  color: var(--text);
  font-weight: 750;
}

.app-footer a:hover {
  color: var(--cyan);
}

.toast-stack {
  position: fixed;
  z-index: 50;
  right: 18px;
  bottom: 18px;
  display: grid;
  gap: 10px;
  width: min(360px, calc(100vw - 28px));
  pointer-events: none;
}

.toast {
  transform: translateY(12px);
  opacity: 0;
  padding: 12px 14px;
  border: 1px solid rgba(98, 230, 243, 0.24);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.025)),
    rgba(10, 16, 29, 0.96);
  color: var(--text);
  box-shadow: 0 16px 34px rgba(0, 0, 0, 0.34);
  transition: opacity 160ms ease, transform 160ms ease, border-color 160ms ease;
}

.toast.show {
  transform: translateY(0);
  opacity: 1;
}

.toast.success {
  border-color: rgba(90, 242, 165, 0.5);
}

.toast.error {
  border-color: rgba(255, 107, 107, 0.55);
}

.shell {
  display: grid;
  grid-template-columns: 286px minmax(0, 1fr);
  min-height: 100vh;
}

.sidebar {
  border-right: 1px solid var(--line);
  background:
    linear-gradient(180deg, rgba(12, 18, 29, 0.98), rgba(6, 9, 16, 0.99)),
    rgba(6, 9, 16, 0.98);
  padding: 16px 12px;
  position: sticky;
  top: 0;
  height: 100vh;
  overflow: auto;
  box-shadow: inset -1px 0 0 rgba(76, 224, 214, 0.06);
}

.brand {
  display: grid;
  gap: 9px;
  padding: 11px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 8px;
  background:
    linear-gradient(135deg, rgba(76, 224, 214, 0.1), rgba(88, 227, 159, 0.045) 58%, rgba(247, 196, 91, 0.035)),
    rgba(255, 255, 255, 0.025);
  margin-bottom: 12px;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.1),
    0 12px 30px rgba(0, 0, 0, 0.18);
}

.brand:focus-visible,
.nav-item:focus-visible,
.table-action:focus-visible {
  outline: 2px solid rgba(98, 230, 243, 0.82);
  outline-offset: 3px;
}

.nav-search {
  display: grid;
  gap: 6px;
  margin: 0 0 12px;
  padding: 0 2px;
}

.nav-search span {
  color: var(--muted);
  font-size: 11px;
  font-weight: 800;
  text-transform: uppercase;
}

.nav-search input {
  min-height: 44px;
  background: rgba(2, 6, 12, 0.56);
  border-radius: 8px;
}

.brand-logo {
  position: relative;
  display: inline-grid;
  grid-template-columns: auto minmax(0, max-content) auto;
  align-items: center;
  gap: 8px;
  max-width: 100%;
  isolation: isolate;
  white-space: nowrap;
}

.brand-logo__core {
  position: relative;
  display: grid;
  width: 40px;
  height: 40px;
  flex: 0 0 auto;
  place-items: center;
  overflow: visible;
}

.brand-logo__orbit,
.brand-logo__orbit--slow {
  position: absolute;
  border-radius: 50%;
}

.brand-logo__orbit {
  width: 82%;
  height: 82%;
  border: 1px dashed rgba(76, 224, 214, 0.56);
  animation: rotate-orbit 12s linear infinite;
}

.brand-logo__orbit--slow {
  width: 100%;
  height: 100%;
  border: 1px solid rgba(88, 227, 159, 0.22);
  animation: rotate-orbit 18s linear infinite reverse;
}

.brand-logo__comet {
  position: absolute;
  top: -4px;
  left: 50%;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--cyan);
  box-shadow:
    0 0 12px rgba(76, 224, 214, 0.9),
    0 0 22px rgba(88, 227, 159, 0.38);
  transform: translateX(-50%);
}

.brand-logo__comet-tail {
  position: absolute;
  top: 3px;
  left: 50%;
  width: 22px;
  height: 2px;
  background: linear-gradient(90deg, rgba(98, 230, 243, 0.9), transparent);
  filter: blur(1px);
  transform: rotate(180deg) translateX(4px);
  transform-origin: left center;
}

.brand-logo__glyph {
  position: relative;
  z-index: 2;
  display: grid;
  width: 22px;
  height: 22px;
  place-items: center;
  border: 1px solid rgba(76, 224, 214, 0.32);
  border-radius: 50%;
  background:
    linear-gradient(135deg, rgba(76, 224, 214, 0.24), rgba(88, 227, 159, 0.16)),
    rgba(7, 12, 22, 0.96);
  color: #ffffff;
  font: 900 10px var(--font-mono);
  box-shadow:
    0 0 22px rgba(76, 224, 214, 0.2),
    inset 0 1px 0 rgba(255, 255, 255, 0.16);
}

.brand-logo__word {
  min-width: max-content;
  color: #f8fbff;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
  line-height: 1;
  text-shadow:
    0 0 18px rgba(76, 224, 214, 0.18),
    0 0 30px rgba(88, 227, 159, 0.1);
}

@supports ((-webkit-background-clip: text) or (background-clip: text)) {
  .brand-logo__word {
    background: linear-gradient(92deg, #f8fbff 0%, var(--cyan) 42%, var(--green) 78%, #ffffff 100%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
}

.brand-logo__version {
  position: relative;
  display: inline-grid;
  min-width: 34px;
  min-height: 19px;
  place-items: center;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.32);
  border-radius: 8px;
  background: linear-gradient(135deg, #4ce0d6 0%, #58e39f 48%, #f7c45b 100%);
  background-size: 180% 180%;
  color: #ffffff;
  font: 800 11px var(--font-mono);
  letter-spacing: 0;
  box-shadow:
    0 0 18px rgba(76, 224, 214, 0.22),
    inset 0 1px 0 rgba(255, 255, 255, 0.24);
  animation: holo-shift 4s linear infinite;
}

.brand-logo__version::after {
  content: "";
  position: absolute;
  top: 0;
  left: -80%;
  width: 48%;
  height: 100%;
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.68), transparent);
  transform: skewX(-20deg);
  animation: shimmer-badge 3s infinite;
}

.brand-caption {
  color: var(--muted);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0;
  line-height: 1;
  text-transform: uppercase;
}

.sidebar nav {
  display: grid;
  gap: 11px;
}

.nav-group {
  display: grid;
  gap: 5px;
  padding-top: 8px;
  border-top: 1px solid rgba(142, 178, 203, 0.1);
}

.nav-group h2 {
  margin: 0 7px 2px;
  color: #c8d1db;
  font-size: 10px;
  font-weight: 850;
  letter-spacing: 0;
  text-transform: uppercase;
}

.nav-item {
  position: relative;
  display: grid;
  grid-template-columns: 32px minmax(0, 1fr) auto;
  align-items: center;
  gap: 9px;
  min-height: 42px;
  overflow: hidden;
  padding: 5px 8px 5px 5px;
  border: 1px solid transparent;
  border-radius: 8px;
  color: #b6c0cd;
  transition:
    background 160ms ease,
    border-color 160ms ease,
    color 160ms ease,
    transform 160ms ease,
    box-shadow 160ms ease;
}

.nav-item:hover,
.nav-item:focus-visible {
  border-color: rgba(76, 224, 214, 0.22);
  background: rgba(255, 255, 255, 0.05);
  color: var(--text);
  transform: translateX(2px);
}

.nav-item.active {
  border-color: rgba(76, 224, 214, 0.36);
  background:
    linear-gradient(135deg, rgba(76, 224, 214, 0.16), rgba(88, 227, 159, 0.07)),
    rgba(255, 255, 255, 0.05);
  color: var(--text);
  box-shadow:
    0 0 24px rgba(76, 224, 214, 0.08),
    inset 0 1px 0 rgba(255, 255, 255, 0.1);
}

.nav-item.active::before {
  content: "";
  position: absolute;
  inset: 8px auto 8px 0;
  width: 3px;
  border-radius: 0 8px 8px 0;
  background: linear-gradient(180deg, var(--cyan), var(--green));
  box-shadow: 0 0 14px rgba(76, 224, 214, 0.38);
}

.nav-item.locked {
  color: #6d7d8f;
}

.nav-item em {
  color: #7c8ca0;
  font-size: 11px;
  font-style: normal;
  font-weight: 700;
  letter-spacing: 0;
  text-transform: uppercase;
}

.nav-icon,
.topbar-icon {
  display: grid;
  place-items: center;
  color: currentColor;
}

.nav-icon {
  width: 31px;
  height: 31px;
  border: 1px solid rgba(76, 224, 214, 0.16);
  border-radius: 8px;
  background:
    linear-gradient(135deg, rgba(76, 224, 214, 0.12), rgba(88, 227, 159, 0.055)),
    rgba(0, 0, 0, 0.18);
}

.nav-icon svg,
.topbar-icon svg {
  width: 17px;
  height: 17px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.nav-item.active .nav-icon {
  border-color: rgba(76, 224, 214, 0.42);
  background:
    linear-gradient(135deg, rgba(76, 224, 214, 0.24), rgba(88, 227, 159, 0.14)),
    rgba(255, 255, 255, 0.06);
  box-shadow: 0 0 20px rgba(76, 224, 214, 0.14);
}

.nav-label {
  min-width: 0;
  overflow: hidden;
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.command-centre {
  overflow: hidden;
}

.command-centre__copy {
  display: grid;
  gap: 8px;
  max-width: 820px;
  margin-bottom: 14px;
}

.command-centre__copy h3 {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(24px, 3vw, 38px);
  line-height: 1.04;
}

.command-centre__copy p {
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 1.6;
}

.command-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
  gap: 10px;
}

.command-card {
  min-width: 0;
  display: grid;
  grid-template-columns: 38px minmax(0, 1fr);
  gap: 10px;
  align-items: start;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.052), rgba(255, 255, 255, 0.018)),
    rgba(5, 10, 18, 0.34);
  transition: transform 150ms ease, border-color 150ms ease, background 150ms ease;
}

.command-card:hover,
.command-card:focus-visible {
  transform: translateY(-1px);
  border-color: rgba(98, 230, 243, 0.36);
  background:
    linear-gradient(145deg, rgba(98, 230, 243, 0.105), rgba(242, 120, 214, 0.045)),
    rgba(5, 10, 18, 0.5);
}

.command-card__icon {
  display: grid;
  width: 38px;
  height: 38px;
  place-items: center;
  border: 1px solid rgba(98, 230, 243, 0.2);
  border-radius: 8px;
  color: var(--cyan);
  background: rgba(0, 0, 0, 0.2);
}

.command-card__icon svg {
  width: 19px;
  height: 19px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.command-card strong,
.command-card small,
.command-card em {
  overflow-wrap: anywhere;
}

.command-card strong {
  display: block;
  font-family: var(--font-display);
  font-size: 15px;
}

.command-card small {
  display: block;
  margin-top: 4px;
  color: var(--muted);
  line-height: 1.45;
}

.command-card em {
  grid-column: 2;
  width: fit-content;
  color: var(--green);
  font-size: 11px;
  font-style: normal;
  font-weight: 850;
  text-transform: uppercase;
}

.module-overview-strip {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 9px;
}

.module-overview-strip div {
  min-width: 0;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.13);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.module-overview-strip span,
.module-overview-strip small {
  display: block;
  color: var(--muted);
  font-size: 12px;
}

.module-overview-strip strong {
  display: block;
  margin: 5px 0 3px;
  font-family: var(--font-display);
  font-size: 26px;
}

.module-control-section {
  overflow: hidden;
}

.module-control-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 10px;
}

.module-control-card {
  min-width: 0;
  display: grid;
  gap: 12px;
  align-content: start;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.13);
  border-radius: 8px;
  background:
    linear-gradient(150deg, rgba(255, 255, 255, 0.046), rgba(255, 255, 255, 0.014)),
    rgba(4, 8, 15, 0.28);
}

.module-control-card.enabled {
  border-color: rgba(90, 242, 165, 0.22);
}

.module-control-card.disabled {
  border-color: rgba(125, 174, 214, 0.12);
}

.module-control-card__head {
  display: grid;
  grid-template-columns: 38px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
}

.module-control-icon {
  display: grid;
  width: 38px;
  height: 38px;
  place-items: center;
  border: 1px solid rgba(98, 230, 243, 0.2);
  border-radius: 8px;
  color: var(--cyan);
  background: rgba(0, 0, 0, 0.2);
}

.module-control-icon svg {
  width: 19px;
  height: 19px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.module-control-card strong,
.module-control-card small,
.module-control-card p,
.module-control-card dd {
  overflow-wrap: anywhere;
}

.module-control-card strong {
  display: block;
  font-family: var(--font-display);
  font-size: 15px;
}

.module-control-card small,
.module-control-card p {
  color: var(--muted);
}

.module-control-card p {
  margin: 0;
  line-height: 1.45;
}

.module-state,
.module-fixed {
  justify-self: end;
  width: fit-content;
  padding: 5px 7px;
  border: 1px solid rgba(98, 230, 243, 0.15);
  border-radius: 8px;
  color: var(--metal);
  background: rgba(4, 8, 15, 0.42);
  font-size: 11px;
  font-weight: 850;
  text-transform: uppercase;
}

.module-control-card dl {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 7px;
  margin: 0;
}

.module-control-card dl div {
  min-width: 0;
  padding: 8px;
  border: 1px solid rgba(125, 174, 214, 0.11);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.16);
}

.module-control-card dt {
  font-size: 11px;
}

.module-control-card dd {
  margin-top: 4px;
  font-size: 13px;
}

.module-control-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
}

.module-toggle:disabled {
  cursor: wait;
  opacity: 0.58;
}

.backup-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  margin-bottom: 10px;
}

.intent-list {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.settings-link-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 10px;
}

.settings-link-card {
  min-width: 0;
  display: grid;
  grid-template-columns: 36px minmax(0, 1fr);
  gap: 8px 10px;
  align-items: center;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.13);
  border-radius: 8px;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0.014)),
    rgba(0, 0, 0, 0.18);
  color: var(--text);
  text-decoration: none;
  transition: transform 150ms ease, border-color 150ms ease, background 150ms ease;
}

.settings-link-card:hover,
.settings-link-card:focus-visible {
  transform: translateY(-1px);
  border-color: rgba(98, 230, 243, 0.34);
  background:
    linear-gradient(145deg, rgba(98, 230, 243, 0.09), rgba(242, 120, 214, 0.04)),
    rgba(0, 0, 0, 0.24);
}

.settings-link-card > span {
  display: grid;
  width: 36px;
  height: 36px;
  grid-row: span 2;
  place-items: center;
  border: 1px solid rgba(98, 230, 243, 0.18);
  border-radius: 8px;
  color: var(--cyan);
  background: rgba(4, 8, 15, 0.42);
}

.settings-link-card svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.settings-link-card strong,
.settings-link-card small {
  display: block;
  overflow-wrap: anywhere;
}

.settings-link-card strong {
  font-family: var(--font-display);
}

.settings-link-card small {
  color: var(--muted);
  line-height: 1.4;
}

.overview-steps {
  display: grid;
  gap: 9px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.overview-steps li {
  display: grid;
  grid-template-columns: 48px minmax(0, 1fr);
  gap: 10px;
  align-items: center;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.overview-steps li > span {
  display: grid;
  min-height: 28px;
  place-items: center;
  border: 1px solid rgba(125, 174, 214, 0.2);
  border-radius: 8px;
  color: var(--muted);
  font-size: 11px;
  font-weight: 850;
}

.overview-steps li.done > span {
  border-color: rgba(90, 242, 165, 0.32);
  color: var(--green);
}

.overview-steps strong,
.overview-steps small {
  display: block;
  overflow-wrap: anywhere;
}

.overview-steps small {
  margin-top: 3px;
  color: var(--muted);
}

.health-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 9px;
}

.health-grid div {
  min-width: 0;
  display: grid;
  gap: 4px;
  padding: 11px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.health-grid span,
.health-grid small {
  color: var(--muted);
  font-size: 12px;
}

.health-grid strong {
  font-family: var(--font-display);
  font-size: 21px;
  overflow-wrap: anywhere;
}

.log-command {
  gap: 14px;
}

.log-filter-grid {
  display: grid;
  grid-template-columns: minmax(220px, 2fr) minmax(160px, 1fr) minmax(160px, 1fr) auto;
  gap: 10px;
  align-items: end;
}

.log-filter-grid label {
  min-width: 0;
}

.audit-timeline {
  position: relative;
  display: grid;
  gap: 10px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.audit-timeline li {
  min-width: 0;
  display: grid;
  gap: 4px;
  padding: 11px 12px 11px 38px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.audit-timeline li::before {
  content: "";
  position: absolute;
  width: 10px;
  height: 10px;
  margin-left: -24px;
  margin-top: 5px;
  border-radius: 999px;
  background: var(--cyan);
  box-shadow: 0 0 16px rgba(98, 230, 243, 0.48);
}

.audit-timeline span {
  width: fit-content;
  padding: 3px 6px;
  border: 1px solid rgba(98, 230, 243, 0.18);
  border-radius: 7px;
  color: var(--cyan);
  font-size: 10px;
  font-weight: 900;
  text-transform: uppercase;
}

.audit-timeline strong,
.audit-timeline small {
  overflow-wrap: anywhere;
}

.audit-timeline strong {
  font-family: var(--font-display);
}

.audit-timeline small {
  color: var(--muted);
}

.main {
  min-width: 0;
  padding: 24px;
  max-width: 1540px;
  width: 100%;
  margin: 0 auto;
}

.topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 18px;
  min-height: 72px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background:
    linear-gradient(90deg, rgba(98, 230, 243, 0.055), transparent 48%, rgba(242, 120, 214, 0.055)),
    var(--glass);
  box-shadow: var(--shadow), inset 0 1px 0 rgba(255, 255, 255, 0.09);
  margin-bottom: 18px;
}

.topbar-title {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 12px;
}

.topbar-icon {
  width: 40px;
  height: 40px;
  flex: 0 0 auto;
  border: 1px solid rgba(98, 230, 243, 0.24);
  border-radius: 8px;
  background:
    linear-gradient(135deg, rgba(98, 230, 243, 0.18), rgba(169, 144, 255, 0.1)),
    rgba(255, 255, 255, 0.045);
  color: var(--cyan);
  box-shadow: 0 0 24px rgba(98, 230, 243, 0.09);
}

.topbar h1 {
  margin: 3px 0 0;
  font-family: var(--font-display);
  font-size: 29px;
  line-height: 1.1;
  font-weight: 700;
}

.micro {
  color: var(--cyan);
  text-transform: uppercase;
  font-size: 11px;
  line-height: 1;
  margin: 0;
}

.top-status {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
}

@keyframes rotate-orbit {
  to { transform: rotate(360deg); }
}

@keyframes holo-shift {
  0% { background-position: 0% 50%; }
  50% { background-position: 100% 50%; }
  100% { background-position: 0% 50%; }
}

@keyframes shimmer-badge {
  0% { left: -80%; }
  100% { left: 140%; }
}

.pill,
.state {
  display: inline-flex;
  align-items: center;
  min-height: 24px;
  padding: 4px 8px;
  border: 1px solid currentColor;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.035);
  font-size: 12px;
  font-weight: 700;
}

.ok { color: var(--green); }
.warn { color: var(--amber); }
.blocked { color: var(--red); }

.status-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(168px, 1fr));
  gap: 10px;
  margin-bottom: 10px;
}

.metric,
.panel,
.module-band {
  border: 1px solid var(--line);
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.038), rgba(255, 255, 255, 0.014)),
    rgba(13, 20, 34, 0.78);
  border-radius: 8px;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.06),
    0 10px 22px rgba(0, 0, 0, 0.11);
}

.metric {
  padding: 13px;
  min-height: 92px;
}

.metric span,
.metric small,
dt {
  color: var(--muted);
  font-size: 12px;
}

.metric strong {
  display: block;
  margin: 9px 0 5px;
  font-size: 18px;
  overflow-wrap: anywhere;
}

.module-band {
  display: grid;
  grid-template-columns: minmax(180px, 260px) 1fr;
  gap: 14px;
  align-items: stretch;
  padding: 14px;
  margin-bottom: 10px;
}

.module-band strong {
  display: block;
  margin-top: 8px;
  font-size: 18px;
}

.module-band dl,
.kv {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 8px;
  margin: 0;
}

.module-band dl div,
.kv div {
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.32);
  padding: 10px;
}

dd {
  margin: 5px 0 0;
  font-weight: 700;
  overflow-wrap: anywhere;
}

.grid {
  display: grid;
  gap: 10px;
}

.grid.two {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.panel {
  padding: 14px;
  min-width: 0;
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}

.panel h2 {
  margin: 0;
  font-size: 17px;
  line-height: 1.2;
}

.panel-head span {
  color: var(--muted);
  font-size: 12px;
}

.table-wrap {
  overflow: auto;
  border: 1px solid rgba(98, 230, 243, 0.12);
}

table {
  width: 100%;
  border-collapse: collapse;
  min-width: 760px;
}

.channel-table {
  min-width: 1320px;
}

.channel-routing-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 10px;
}

.channel-route-card {
  min-width: 0;
  display: grid;
  gap: 10px;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0.014)),
    rgba(0, 0, 0, 0.18);
}

.channel-route-card__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.channel-route-card strong {
  font-family: var(--font-display);
}

.channel-route-card__head span {
  color: var(--muted);
  font-size: 12px;
}

.channel-route-card p {
  margin: 0;
  color: var(--muted);
  line-height: 1.45;
}

.channel-route-card dl {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 7px;
  margin: 0;
}

.channel-route-card dl div {
  min-width: 0;
  padding: 8px;
  border: 1px solid rgba(125, 174, 214, 0.11);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.16);
}

.channel-route-card dd,
.channel-route-card p,
.channel-route-card strong {
  overflow-wrap: anywhere;
}

.channel-filter-grid {
  display: grid;
  grid-template-columns: minmax(220px, 2fr) minmax(150px, 1fr) minmax(150px, 1fr) auto;
  gap: 10px;
  align-items: end;
  margin-bottom: 8px;
}

.channel-picker-summary {
  min-width: 0;
  display: grid;
  gap: 9px;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(98, 230, 243, 0.065), rgba(255, 255, 255, 0.016)),
    rgba(4, 8, 15, 0.34);
}

.channel-picker-summary__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.channel-picker-summary__head strong {
  font-family: var(--font-display);
  overflow-wrap: anywhere;
}

.channel-picker-summary p {
  margin: 0;
  color: var(--muted);
  line-height: 1.45;
}

.channel-picker-summary dl {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 7px;
  margin: 0;
}

.channel-picker-summary dl div {
  min-width: 0;
  padding: 8px;
  border: 1px solid rgba(125, 174, 214, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.16);
}

.channel-picker-summary dt {
  color: var(--muted);
  font-size: 10px;
  font-weight: 900;
  text-transform: uppercase;
}

.channel-picker-summary dd {
  margin: 3px 0 0;
  font-weight: 800;
  overflow-wrap: anywhere;
}

.channel-picker-summary small {
  color: var(--muted);
  overflow-wrap: anywhere;
}

th,
td {
  padding: 10px;
  border-bottom: 1px solid rgba(98, 230, 243, 0.11);
  text-align: left;
  vertical-align: top;
}

th {
  color: var(--muted);
  font-size: 11px;
  text-transform: uppercase;
}

td small {
  display: block;
  color: var(--muted);
  margin-top: 4px;
  overflow-wrap: anywhere;
}

.table-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 44px;
  padding: 7px 12px;
  border: 1px solid rgba(98, 230, 243, 0.24);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.075), rgba(255, 255, 255, 0.025)),
    rgba(7, 12, 22, 0.54);
  color: var(--cyan);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  transition:
    background 150ms ease,
    border-color 150ms ease,
    color 150ms ease,
    transform 150ms ease,
    box-shadow 150ms ease;
}

.table-action:hover,
.table-action:focus-visible {
  border-color: rgba(98, 230, 243, 0.44);
  background:
    linear-gradient(180deg, rgba(98, 230, 243, 0.13), rgba(255, 255, 255, 0.035)),
    rgba(9, 15, 27, 0.68);
  color: #f6fbff;
  box-shadow: 0 0 18px rgba(98, 230, 243, 0.12);
  transform: translateY(-1px);
}

.table-action.danger {
  color: var(--red);
  border-color: rgba(255, 107, 107, 0.34);
}

.table-action.danger:hover,
.table-action.danger:focus-visible {
  border-color: rgba(255, 107, 107, 0.5);
  box-shadow: 0 0 18px rgba(255, 107, 107, 0.1);
}

.table-action.subtle {
  min-height: 44px;
  color: var(--metal);
  border-color: rgba(125, 174, 214, 0.18);
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.stack {
  display: grid;
  gap: 10px;
}

.compact-spaced {
  margin-top: 14px;
  padding-top: 14px;
  border-top: 1px solid rgba(125, 174, 214, 0.14);
}

.form-grid {
  display: grid;
  grid-template-columns: minmax(180px, 1fr) auto;
  gap: 8px;
  align-items: end;
  margin-bottom: 10px;
}

.form-grid.three {
  grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
}

.form-grid.two {
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
}

label span {
  display: block;
  color: var(--muted);
  font-size: 12px;
  margin-bottom: 5px;
}

.check-row {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  width: fit-content;
  color: var(--text);
  font-weight: 750;
}

.check-row input {
  width: auto;
  min-height: auto;
}

input,
select,
textarea {
  width: 100%;
  min-height: 44px;
  border: 1px solid rgba(125, 174, 214, 0.22);
  background: rgba(4, 8, 15, 0.48);
  color: var(--text);
  padding: 7px 9px;
  border-radius: 8px;
  font-family: inherit;
  outline: none;
  transition:
    background 150ms ease,
    border-color 150ms ease,
    box-shadow 150ms ease;
}

input:focus,
select:focus,
textarea:focus {
  border-color: rgba(98, 230, 243, 0.5);
  background: rgba(7, 12, 22, 0.72);
  box-shadow: 0 0 0 3px rgba(98, 230, 243, 0.08);
}

textarea {
  min-height: 92px;
  resize: vertical;
  font: inherit;
}

.stack.compact {
  gap: 6px;
  min-width: 220px;
}

.calendar-days {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
  gap: 8px;
}

.day-card {
  display: grid;
  gap: 5px;
  min-width: 0;
  padding: 10px;
  border: 1px solid rgba(125, 174, 214, 0.16);
  background: rgba(255, 255, 255, 0.035);
}

.day-card textarea {
  min-height: 82px;
}

.reminder-options {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: end;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  background: rgba(4, 8, 15, 0.36);
}

.reminder-options label {
  display: flex;
  align-items: center;
  gap: 7px;
  min-height: 36px;
  color: var(--muted);
}

.reminder-options input[type="checkbox"] {
  width: 16px;
  min-height: 16px;
}

.reminder-options label:has(input[name="custom_reminders"]) {
  flex: 1 1 180px;
  display: block;
}

.discord-preview {
  display: grid;
  grid-template-columns: 4px minmax(0, 1fr);
  gap: 14px;
  border: 1px solid rgba(98, 230, 243, 0.18);
  background: #111518;
  padding: 14px;
}

.discord-preview-sidebar {
  background: linear-gradient(180deg, var(--cyan), var(--green));
  min-height: 100%;
}

.discord-preview-body {
  min-width: 0;
  color: #dbdee1;
}

.discord-preview-head {
  display: flex;
  gap: 10px;
  align-items: center;
  margin-bottom: 10px;
}

.discord-preview-head strong {
  display: block;
  color: #f2f3f5;
}

.discord-preview-head small {
  color: #949ba4;
  font-size: 12px;
}

.discord-avatar {
  width: 34px;
  height: 34px;
  display: inline-grid;
  place-items: center;
  border-radius: 50%;
  background: #5865f2;
  color: white;
  font-weight: 800;
  font-size: 12px;
}

.discord-mention {
  display: inline-block;
  color: #c9cdfb;
  background: rgba(88, 101, 242, 0.24);
  padding: 2px 5px;
  margin-bottom: 8px;
  font-weight: 700;
}

.discord-preview h3 {
  margin: 0 0 4px;
  color: #f2f3f5;
  font-size: 18px;
}

.discord-subheading {
  color: #b5bac1;
  font-style: italic;
  margin: 0 0 8px;
}

.discord-preview p {
  margin: 0 0 8px;
}

.discord-preview pre {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  margin: 0;
  color: #dbdee1;
  font: inherit;
  line-height: 1.5;
}

.guide-hero p {
  max-width: 74rem;
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 1.65;
}

.guide-list {
  display: grid;
  gap: 9px;
  margin: 0;
  padding-left: 20px;
  color: var(--muted);
  line-height: 1.55;
}

.guide-list li::marker {
  color: var(--cyan);
  font-weight: 900;
}

.guide-fast-path {
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
  padding-left: 0;
  list-style: none;
}

.guide-fast-path li {
  min-width: 0;
  display: grid;
  gap: 6px;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.13);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.guide-fast-path span {
  color: var(--muted);
}

.route-list {
  display: grid;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.route-list li {
  min-width: 0;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.guide-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.guide-grid div {
  min-width: 0;
  display: grid;
  gap: 7px;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.guide-grid strong {
  font-family: var(--font-display);
}

.guide-grid p {
  margin: 0;
  color: var(--muted);
  line-height: 1.5;
}

.guide-module-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
  gap: 10px;
}

.guide-module-card {
  min-width: 0;
  display: grid;
  align-content: start;
  gap: 10px;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.04), rgba(255, 255, 255, 0.014)),
    rgba(0, 0, 0, 0.17);
}

.guide-module-card > div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.guide-module-card strong {
  font-family: var(--font-display);
}

.guide-module-card span {
  color: var(--muted);
  font-size: 12px;
}

.guide-module-card ol {
  display: grid;
  gap: 6px;
  margin: 0;
  padding-left: 18px;
  color: var(--muted);
  line-height: 1.45;
}

.calendar-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.calendar-toolbar strong,
.calendar-toolbar span {
  display: block;
}

.calendar-toolbar strong {
  font-family: var(--font-display);
}

.calendar-toolbar span {
  color: var(--muted);
  font-size: 12px;
}

.calendar-legend {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 7px;
}

.calendar-legend span {
  padding: 5px 7px;
  border: 1px solid rgba(125, 174, 214, 0.16);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.42);
  color: var(--metal);
  font-weight: 800;
}

.calendar-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 10px;
}

.calendar-day {
  min-width: 0;
  min-height: 206px;
  display: grid;
  align-content: start;
  gap: 9px;
  padding: 11px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0.016)),
    rgba(0, 0, 0, 0.16);
}

.calendar-day.today {
  border-color: rgba(90, 242, 165, 0.38);
  box-shadow: inset 0 0 0 1px rgba(90, 242, 165, 0.08);
}

.calendar-day__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  padding-bottom: 8px;
  border-bottom: 1px solid rgba(125, 174, 214, 0.13);
}

.calendar-day h3,
.calendar-day__head span {
  margin: 0;
}

.calendar-day h3 {
  font-family: var(--font-display);
  font-size: 15px;
}

.calendar-day__head span {
  color: var(--muted);
  font-size: 12px;
  font-weight: 800;
}

.calendar-day ul {
  display: grid;
  gap: 7px;
  list-style: none;
  margin: 0;
  padding: 0;
}

.calendar-day li {
  display: grid;
  gap: 2px;
  padding: 8px;
  border: 1px solid rgba(125, 174, 214, 0.12);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.35);
}

.calendar-day strong,
.calendar-day small {
  overflow-wrap: anywhere;
}

.calendar-entry-type {
  width: fit-content;
  padding: 2px 5px;
  border: 1px solid rgba(98, 230, 243, 0.18);
  border-radius: 7px;
  color: var(--cyan);
  font-size: 10px;
  font-weight: 900;
  text-transform: uppercase;
}

.calendar-entry-type.series {
  border-color: rgba(242, 120, 214, 0.26);
  color: var(--pink);
}

.calendar-entry-type.post {
  border-color: rgba(255, 199, 95, 0.3);
  color: var(--amber);
}

.calendar-entry-type.reminder {
  border-color: rgba(90, 242, 165, 0.26);
  color: var(--green);
}

.calendar-day small {
  color: var(--muted);
}

.calendar-empty,
.calendar-hint {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.45;
}

.calendar-empty {
  padding: 8px;
  border: 1px dashed rgba(125, 174, 214, 0.14);
  border-radius: 8px;
}

.calendar-hint {
  margin: 0 0 12px;
  padding: 10px 12px;
  border: 1px solid rgba(255, 199, 95, 0.18);
  border-radius: 8px;
  background: rgba(255, 199, 95, 0.05);
}

.mesh-list {
  display: grid;
  gap: 6px;
  max-height: 360px;
  overflow: auto;
  border: 1px solid rgba(98, 230, 243, 0.12);
  padding: 8px;
}

.mesh-builder {
  display: grid;
  gap: 12px;
}

.mesh-builder-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
  gap: 10px;
}

.mesh-builder-card {
  min-width: 0;
  display: grid;
  gap: 7px;
  padding: 11px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0.014)),
    rgba(0, 0, 0, 0.18);
}

.mesh-builder-card div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
}

.mesh-builder-card strong {
  font-family: var(--font-display);
}

.mesh-builder-card p,
.mesh-builder-card small,
.mesh-builder-card strong {
  overflow-wrap: anywhere;
}

.mesh-builder-card p {
  margin: 0;
}

.mesh-builder-card small,
.mesh-builder-card div span {
  color: var(--muted);
}

.mesh-channel {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr) 86px;
  gap: 8px;
  align-items: center;
  border: 1px solid rgba(98, 230, 243, 0.12);
  padding: 8px;
  background: rgba(0, 0, 0, 0.18);
}

.mesh-channel input[type="checkbox"] {
  min-height: auto;
}

.mesh-channel small {
  display: block;
  color: var(--muted);
  overflow-wrap: anywhere;
}

.translation-test-output {
  min-height: 74px;
  margin: 0;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.52);
  color: var(--text);
  font: 13px/1.55 var(--font-mono);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.module-live-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 10px;
}

.module-live-card {
  display: grid;
  gap: 10px;
  min-width: 0;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.045), rgba(255, 255, 255, 0.015)),
    rgba(4, 8, 15, 0.38);
}

.module-live-card.error {
  border-color: rgba(255, 107, 107, 0.32);
}

.module-live-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.module-live-head span,
.module-live-card small {
  color: var(--muted);
  font-size: 12px;
}

.module-live-card ul {
  display: grid;
  gap: 7px;
  list-style: none;
  padding: 0;
  margin: 0;
}

.module-live-card li {
  display: grid;
  gap: 3px;
  min-width: 0;
}

.module-live-card strong,
.module-live-card small {
  overflow-wrap: anywhere;
}

.module-live-card pre {
  max-height: 220px;
  margin: 0;
  overflow: auto;
  color: var(--text);
  font: 12px/1.55 var(--font-mono);
  white-space: pre-wrap;
}

.mini-table-wrap {
  max-width: 100%;
  overflow: auto;
  border: 1px solid rgba(98, 230, 243, 0.1);
  border-radius: 8px;
}

.mini-table {
  min-width: 520px;
  font-size: 12px;
}

.mini-table th,
.mini-table td {
  padding: 7px 8px;
}

.mini-table td {
  max-width: 260px;
  color: var(--metal);
  overflow-wrap: anywhere;
}

.check-list,
.audit-list {
  list-style: none;
  padding: 0;
  margin: 0;
  display: grid;
  gap: 8px;
}

.check-list li,
.audit-list li {
  border: 1px solid rgba(98, 230, 243, 0.12);
  background: rgba(0, 0, 0, 0.18);
  padding: 10px;
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 6px 10px;
  align-items: center;
}

.check-row {
  border: 1px solid rgba(98, 230, 243, 0.12);
  background: rgba(0, 0, 0, 0.18);
  padding: 8px;
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  gap: 8px;
  align-items: center;
}

.check-row input[type="checkbox"] {
  width: auto;
  min-height: auto;
}

.check-row span {
  margin: 0;
  overflow-wrap: anywhere;
}

.rbac-summary {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

.rbac-summary div {
  min-width: 0;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.34);
}

.rbac-summary span {
  color: var(--muted);
  font-size: 11px;
  font-weight: 900;
  text-transform: uppercase;
}

.rbac-summary strong {
  display: block;
  margin-top: 4px;
  overflow-wrap: anywhere;
}

.rbac-toolbar {
  display: grid;
  grid-template-columns: minmax(190px, 1fr) auto;
  gap: 8px;
  align-items: end;
}

.rbac-role-list {
  display: grid;
  gap: 8px;
  max-height: 300px;
  overflow: auto;
  padding: 8px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.12);
}

.rbac-role-card {
  min-width: 0;
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr) auto;
  gap: 8px;
  align-items: center;
  padding: 9px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.04), rgba(255, 255, 255, 0.012)),
    rgba(4, 8, 15, 0.36);
}

.rbac-role-card:has(input:checked) {
  border-color: rgba(90, 242, 165, 0.34);
  box-shadow: inset 0 0 0 1px rgba(90, 242, 165, 0.06);
}

.rbac-role-card.stale {
  border-color: rgba(255, 199, 95, 0.34);
}

.rbac-role-card input[type="checkbox"] {
  width: auto;
  min-height: auto;
}

.rbac-role-card span,
.rbac-role-card strong,
.rbac-role-card small {
  min-width: 0;
  overflow-wrap: anywhere;
}

.rbac-role-card strong {
  display: block;
}

.rbac-role-card small {
  display: block;
  margin-top: 3px;
  color: var(--muted);
}

.rbac-role-card em {
  padding: 3px 6px;
  border: 1px solid rgba(125, 174, 214, 0.18);
  border-radius: 999px;
  color: var(--metal);
  font-size: 11px;
  font-style: normal;
  font-weight: 900;
}

.rbac-role-card:has(input:checked) em {
  color: var(--green);
  border-color: rgba(90, 242, 165, 0.34);
}

.rbac-empty {
  display: grid;
  gap: 10px;
}

.rbac-owner {
  align-items: start;
}

.levels-settings-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.levels-option-box {
  min-width: 0;
  display: grid;
  gap: 8px;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.13);
}

.compact-head {
  margin-bottom: 0;
}

.compact-head h2 {
  font-size: 13px;
}

.levels-option-list {
  display: grid;
  gap: 6px;
  max-height: 210px;
  overflow: auto;
}

.compact-check {
  padding: 7px;
}

.compact-check span {
  min-width: 0;
}

.compact-check small {
  display: block;
  margin-top: 2px;
  color: var(--muted);
  overflow-wrap: anywhere;
}

.settings-preview {
  min-height: 120px;
  margin: 0;
  padding: 10px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.52);
  color: var(--text);
  font: 12px/1.5 var(--font-mono);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.settings-preview.error {
  border-color: rgba(255, 107, 107, 0.36);
  color: var(--red);
}

.check-list small,
.audit-list small {
  grid-column: 2;
  color: var(--muted);
}

.empty {
  color: var(--muted);
  margin: 0;
}

.intent-list {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.intent-list code {
  border: 1px solid rgba(98, 230, 243, 0.2);
  padding: 6px 8px;
  background: rgba(0, 0, 0, 0.24);
}

.locked-panel {
  max-width: 860px;
}

.mobile-appbar,
.mobile-drawer,
.mobile-bottom-nav {
  display: none;
}

.desktop-nav {
  display: grid;
  gap: 10px;
}

.account-menu {
  position: relative;
}

.account-menu summary {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  min-height: 44px;
  padding: 7px 12px;
  border: 1px solid rgba(125, 174, 214, 0.2);
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.045);
  color: var(--text);
  font-size: 12px;
  font-weight: 850;
  cursor: pointer;
  list-style: none;
}

.account-menu summary::-webkit-details-marker {
  display: none;
}

.account-menu__icon {
  display: inline-grid;
  place-items: center;
  width: 16px;
  height: 16px;
  color: currentColor;
}

.account-menu__icon .ui-icon {
  width: 16px;
  height: 16px;
}

.account-menu[open] summary,
.account-menu summary:hover,
.account-menu summary:focus-visible {
  border-color: rgba(98, 230, 243, 0.42);
  outline: none;
}

.account-menu ul {
  position: absolute;
  z-index: 30;
  right: 0;
  top: calc(100% + 8px);
  display: grid;
  gap: 4px;
  min-width: 180px;
  margin: 0;
  padding: 8px;
  list-style: none;
  border: 1px solid rgba(125, 174, 214, 0.2);
  border-radius: 8px;
  background: rgba(9, 15, 27, 0.98);
  box-shadow: 0 18px 40px rgba(0, 0, 0, 0.36);
}

.account-menu a {
  display: flex;
  min-height: 44px;
  align-items: center;
  padding: 7px 9px;
  border-radius: 7px;
  color: var(--metal);
  font-weight: 750;
}

.account-menu a:hover,
.account-menu a:focus-visible {
  background: rgba(98, 230, 243, 0.1);
  color: var(--text);
  outline: none;
}

.page-desc {
  max-width: 62rem;
  margin: 5px 0 0;
  color: var(--muted);
  line-height: 1.45;
}

.guide-command-center {
  gap: 12px;
}

.guide-hero {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(320px, 0.9fr);
  gap: 18px;
  align-items: stretch;
  padding: 18px;
  background:
    linear-gradient(135deg, rgba(98, 230, 243, 0.1), transparent 34%),
    linear-gradient(180deg, rgba(255, 255, 255, 0.052), rgba(255, 255, 255, 0.014)),
    rgba(12, 19, 33, 0.86);
}

.guide-hero__copy {
  display: grid;
  align-content: center;
  gap: 12px;
  min-width: 0;
}

.guide-hero__copy h2 {
  margin: 0;
  max-width: 760px;
  font-family: var(--font-display);
  font-size: clamp(30px, 4vw, 54px);
  line-height: 1.02;
}

.guide-hero__copy p:not(.micro) {
  max-width: 680px;
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 1.65;
}

.guide-hero__metrics {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
  margin: 0;
}

.guide-hero__metrics div {
  min-width: 0;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.13);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.2);
}

.guide-layout {
  display: grid;
  grid-template-columns: minmax(0, 1.45fr) minmax(300px, 0.72fr);
  gap: 10px;
}

.guide-stepper,
.launch-checklist {
  display: grid;
  gap: 9px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.guide-stepper li,
.launch-checklist li {
  min-width: 0;
  display: grid;
  grid-template-columns: 38px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  padding: 11px;
  border: 1px solid rgba(125, 174, 214, 0.14);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.17);
}

.launch-checklist li {
  grid-template-columns: 76px minmax(0, 1fr);
}

.guide-stepper li.complete,
.launch-checklist li.complete {
  border-color: rgba(90, 242, 165, 0.24);
}

.guide-stepper li > span,
.launch-checklist li > span {
  display: grid;
  min-height: 30px;
  place-items: center;
  border: 1px solid rgba(125, 174, 214, 0.18);
  border-radius: 8px;
  color: var(--muted);
  font-size: 11px;
  font-weight: 900;
  text-transform: uppercase;
}

.guide-stepper li.complete > span,
.launch-checklist li.complete > span {
  color: var(--green);
  border-color: rgba(90, 242, 165, 0.34);
}

.guide-stepper strong,
.guide-stepper small,
.launch-checklist strong,
.launch-checklist small {
  display: block;
  overflow-wrap: anywhere;
}

.guide-stepper small,
.launch-checklist small {
  margin-top: 3px;
  color: var(--muted);
  line-height: 1.4;
}

.guide-stepper a {
  color: var(--cyan);
  font-size: 12px;
  font-weight: 850;
}

.attention-list {
  display: grid;
  gap: 8px;
}

.attention-item {
  display: grid;
  gap: 5px;
  padding: 11px;
  border: 1px solid rgba(255, 202, 102, 0.2);
  border-radius: 8px;
  background: rgba(255, 202, 102, 0.055);
}

.attention-item span {
  color: var(--muted);
  line-height: 1.45;
}

.translation-flagship {
  display: grid;
  gap: 12px;
}

.translation-flagship p {
  margin: 0;
  color: var(--muted);
  line-height: 1.55;
}

.mesh-channel-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}

.mesh-channel-strip span {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  min-height: 30px;
  padding: 5px 8px;
  border: 1px solid rgba(98, 230, 243, 0.16);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.2);
  color: var(--metal);
}

.mesh-channel-strip em {
  color: var(--cyan);
  font-style: normal;
  font-weight: 850;
}

.module-manual-toolbar {
  margin-bottom: 10px;
}

.lifecycle-panel {
  display: grid;
  gap: 12px;
}

.lifecycle-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 10px;
}

.lifecycle-grid form {
  min-width: 0;
  padding: 10px;
  border: 1px solid rgba(125, 174, 214, 0.14);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.15);
}

.lifecycle-output {
  display: grid;
  gap: 8px;
  min-height: 78px;
  padding: 12px;
  border: 1px solid rgba(98, 230, 243, 0.14);
  border-radius: 8px;
  background: rgba(4, 8, 15, 0.42);
}

.lifecycle-output small {
  color: var(--muted);
}

.lifecycle-list {
  display: grid;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.lifecycle-list li {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 8px;
  border: 1px solid rgba(125, 174, 214, 0.12);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.16);
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation: none !important;
    scroll-behavior: auto !important;
    transition-duration: 1ms !important;
  }

  .nav-item:hover,
  .nav-item:focus-visible,
  .table-action:hover,
  .table-action:focus-visible {
    transform: none;
  }
}

@media (max-width: 980px) {
  body {
    padding-bottom: calc(82px + env(safe-area-inset-bottom));
  }

  .shell {
    grid-template-columns: 1fr;
  }

  .mobile-appbar {
    position: sticky;
    z-index: 35;
    top: 0;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    gap: 8px;
    align-items: center;
    min-height: 56px;
    padding: max(6px, env(safe-area-inset-top)) 12px 6px;
    border-bottom: 1px solid rgba(125, 174, 214, 0.18);
    background: rgba(7, 11, 20, 0.96);
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.28);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
  }

  .mobile-brand {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 44px;
    min-width: 44px;
    font-family: var(--font-display);
    font-weight: 900;
  }

  .mobile-brand-mark {
    display: grid;
    width: 28px;
    height: 28px;
    place-items: center;
    border: 1px solid rgba(98, 230, 243, 0.3);
    border-radius: 8px;
    color: #fff;
    background: linear-gradient(135deg, rgba(98, 230, 243, 0.28), rgba(242, 120, 214, 0.18));
    font: 900 10px var(--font-mono);
  }

  .mobile-guild-chip {
    min-width: 0;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 6px;
    align-items: center;
    overflow: hidden;
    padding: 6px 8px;
    border: 1px solid rgba(90, 242, 165, 0.2);
    border-radius: 8px;
    color: var(--metal);
    background: rgba(90, 242, 165, 0.06);
    font-size: 12px;
    font-weight: 800;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mobile-guild-chip strong {
    color: var(--green);
    font-size: 10px;
    text-transform: uppercase;
  }

  .mobile-guild-chip span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mobile-guild-chip.attention {
    border-color: rgba(255, 202, 102, 0.28);
    background: rgba(255, 202, 102, 0.07);
  }

  .mobile-guild-chip.attention strong {
    color: var(--amber);
  }

  .mobile-icon-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 44px;
    padding: 7px 9px;
    border: 1px solid rgba(125, 174, 214, 0.2);
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.045);
    color: var(--text);
    font: 800 12px var(--font-ui);
  }

  .mobile-icon-button--square {
    width: 44px;
    padding: 0;
  }

  .mobile-icon-button .ui-icon {
    width: 18px;
    height: 18px;
  }

  .mobile-appbar .account-menu summary {
    width: 44px;
    min-height: 44px;
    padding: 0;
  }

  .mobile-appbar .account-menu__label {
    display: none;
  }

  .mobile-appbar .account-menu ul {
    right: 0;
    top: calc(100% + 9px);
  }

  .mobile-drawer {
    position: fixed;
    z-index: 45;
    inset: 0;
    display: block;
    overflow: hidden;
    contain: layout paint;
    pointer-events: none;
    visibility: hidden;
  }

  .mobile-drawer__backdrop {
    position: absolute;
    inset: 0;
    border: 0;
    background: rgba(0, 0, 0, 0.56);
    opacity: 0;
    transition: opacity 170ms ease;
  }

  .mobile-drawer__panel {
    position: absolute;
    inset: 0 0 0 auto;
    width: min(390px, calc(100vw - 30px));
    max-height: 100dvh;
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    gap: 10px;
    padding: max(14px, env(safe-area-inset-top)) 14px max(14px, env(safe-area-inset-bottom));
    border-left: 1px solid rgba(125, 174, 214, 0.18);
    background: rgba(9, 15, 27, 0.98);
    box-shadow: var(--shadow-floating);
    opacity: 0;
    visibility: hidden;
    transform: translateX(16px);
    transition: opacity 170ms ease, transform 190ms ease;
  }

  .mobile-drawer-open .mobile-drawer {
    pointer-events: auto;
    visibility: visible;
  }

  .mobile-drawer-open .mobile-drawer__backdrop {
    opacity: 1;
  }

  .mobile-drawer-open .mobile-drawer__panel {
    opacity: 1;
    visibility: visible;
    transform: translateX(0);
  }

  .mobile-drawer__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 44px;
  }

  .mobile-drawer__head strong,
  .mobile-drawer__head span {
    display: block;
  }

  .mobile-drawer__head span {
    color: var(--muted);
    font-size: 12px;
  }

  .mobile-drawer nav {
    display: grid;
    gap: 12px;
    min-height: 0;
    overflow: auto;
    padding-right: 2px;
    overscroll-behavior: contain;
    -webkit-overflow-scrolling: touch;
  }

  .mobile-drawer .nav-search {
    margin: 0;
  }

  .mobile-drawer .nav-search input {
    min-height: 44px;
  }

  .mobile-drawer .nav-group {
    display: grid;
    gap: 5px;
  }

  .mobile-drawer .nav-group h2 {
    display: block;
  }

  .mobile-drawer .nav-item {
    min-height: 44px;
  }

  .mobile-bottom-nav {
    position: fixed;
    z-index: 34;
    right: 10px;
    bottom: max(10px, env(safe-area-inset-bottom));
    left: 10px;
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 4px;
    padding: 6px;
    border: 1px solid rgba(125, 174, 214, 0.2);
    border-radius: 8px;
    background: rgba(9, 15, 27, 0.96);
    box-shadow: var(--shadow-floating);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
  }

  .mobile-bottom-item {
    min-width: 0;
    min-height: 52px;
    display: grid;
    place-items: center;
    gap: 3px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font: 800 11px var(--font-ui);
  }

  .mobile-bottom-item.active {
    border-color: rgba(98, 230, 243, 0.28);
    background: rgba(98, 230, 243, 0.1);
    color: var(--text);
  }

  .mobile-bottom-item span,
  .mobile-bottom-item svg {
    width: 18px;
    height: 18px;
  }

  .mobile-bottom-item svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .mobile-bottom-item:focus-visible,
  .mobile-icon-button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .sidebar {
    display: none;
    position: sticky;
    z-index: 10;
    top: 0;
    height: auto;
    max-height: none;
    border-right: 0;
    border-bottom: 1px solid var(--line);
    padding: 12px 12px 10px;
    overflow: hidden;
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    box-shadow:
      0 18px 36px rgba(0, 0, 0, 0.28),
      inset 0 -1px 0 rgba(98, 230, 243, 0.08);
  }

  .brand {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 8px;
    padding: 9px 10px;
  }

  .brand-caption {
    text-align: right;
  }

  .nav-search {
    margin-bottom: 8px;
  }

  .nav-search input {
    min-height: 40px;
  }

  .sidebar nav {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(150px, 42vw);
    grid-template-rows: repeat(2, minmax(42px, auto));
    gap: 8px;
    overflow-x: auto;
    overflow-y: hidden;
    padding: 2px 2px 10px;
    scroll-padding-inline: 2px;
    scroll-snap-type: x proximity;
    scrollbar-color: rgba(98, 230, 243, 0.34) transparent;
    scrollbar-width: thin;
  }

  .nav-group {
    display: contents;
  }

  .nav-group h2 {
    display: none;
  }

  .nav-item {
    width: 100%;
    min-height: 42px;
    scroll-snap-align: start;
    grid-template-columns: 30px minmax(0, 1fr) auto;
    gap: 8px;
    padding: 5px 8px 5px 5px;
    background: rgba(255, 255, 255, 0.028);
  }

  .nav-item:hover,
  .nav-item:focus-visible {
    transform: translateY(-1px);
  }

  .nav-label {
    display: -webkit-box;
    overflow: hidden;
    font-size: 12px;
    line-height: 1.16;
    text-overflow: clip;
    white-space: normal;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
  }

  .nav-item em {
    max-width: 28px;
    overflow: hidden;
    color: var(--amber);
    font-size: 0;
  }

  .nav-item em::before {
    content: "lock";
    font-size: 10px;
  }

  .topbar {
    align-items: flex-start;
    flex-direction: column;
    gap: 10px;
    min-height: auto;
    margin-bottom: 10px;
    padding: 11px 12px;
  }

  .top-status {
    justify-content: flex-start;
  }

  .topbar .account-menu {
    display: none;
  }

  .grid.two,
  .guide-hero,
  .guide-layout,
  .module-band,
  .guide-grid,
  .log-filter-grid,
  .channel-filter-grid,
  .form-grid,
  .channel-picker-summary dl,
  .rbac-summary,
  .rbac-toolbar,
  .levels-settings-grid {
    grid-template-columns: 1fr;
  }

  .status-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .metric {
    min-height: 78px;
    padding: 11px;
  }

  .metric strong {
    font-size: 17px;
  }

  .calendar-toolbar {
    align-items: flex-start;
    flex-direction: column;
  }

  .calendar-legend {
    justify-content: flex-start;
  }

  .calendar-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .main {
    padding: var(--page-pad-mobile);
  }

  .table-wrap,
  .mini-table-wrap {
    max-width: 100%;
    overflow-x: auto;
    -webkit-overflow-scrolling: touch;
    border-radius: 8px;
  }

  .table-action,
  .table-action.subtle,
  .session-action,
  input,
  select,
  textarea {
    min-height: 44px;
  }

  .mobile-appbar .account-menu a,
  .guide-stepper a,
  .app-footer a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }

  .module-control-actions,
  .actions,
  .backup-actions {
    gap: 8px;
  }

  .table-action {
    padding-inline: 12px;
  }

  .app-footer {
    flex-direction: column;
    align-items: flex-start;
    padding-bottom: 8px;
  }

  .toast-stack {
    right: 14px;
    bottom: calc(88px + env(safe-area-inset-bottom));
  }
}

@media (max-width: 460px) {
  .login-shell,
  .legal-shell {
    padding: 14px;
  }

  .mobile-appbar {
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    gap: 6px;
    padding-inline: 8px;
  }

  .mobile-brand span:last-child {
    display: none;
  }

  .mobile-icon-button,
  .mobile-appbar .account-menu summary {
    min-height: 44px;
    padding-inline: 8px;
    font-size: 11px;
  }

  .mobile-icon-button--square,
  .mobile-appbar .account-menu summary {
    width: 44px;
    padding: 0;
  }

  .mobile-guild-chip {
    padding-inline: 7px;
    font-size: 11px;
  }

  .mobile-drawer__panel {
    width: min(360px, calc(100vw - 18px));
    padding: 12px;
  }

  .mobile-bottom-nav {
    right: 6px;
    bottom: max(6px, env(safe-area-inset-bottom));
    left: 6px;
    gap: 3px;
    padding: 5px;
  }

  .mobile-bottom-item {
    min-height: 48px;
    font-size: 10px;
  }

  .login-panel,
  .legal-panel {
    padding: 18px;
  }

  .login-meta {
    grid-template-columns: 1fr;
  }

  .brand {
    align-items: flex-start;
    flex-direction: column;
    gap: 7px;
  }

  .brand-caption {
    display: none;
  }

  .brand-logo__core {
    width: 34px;
    height: 34px;
  }

  .brand-logo__word {
    font-size: 16px;
  }

  .brand-logo__version {
    min-width: 31px;
    min-height: 18px;
    font-size: 10px;
  }

  .sidebar {
    padding: 10px 10px 8px;
  }

  .sidebar nav {
    grid-auto-columns: minmax(136px, 48vw);
    grid-template-rows: repeat(2, minmax(40px, auto));
    gap: 7px;
  }

  .nav-search span {
    font-size: 10px;
  }

  .nav-search input {
    min-height: 38px;
  }

  .nav-item {
    min-height: 40px;
  }

  .nav-icon {
    width: 29px;
    height: 29px;
  }

  .topbar h1 {
    font-size: 25px;
  }

  .topbar {
    min-height: auto;
    padding: 12px;
  }

  .topbar-icon {
    width: 36px;
    height: 36px;
  }

  .status-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .calendar-grid {
    grid-template-columns: 1fr;
    overflow: visible;
  }

  .module-control-card__head,
  .module-control-card dl {
    grid-template-columns: 1fr;
  }

  .module-state,
  .module-fixed {
    justify-self: start;
  }

  .calendar-day {
    min-width: 0;
    min-height: auto;
  }

  .calendar-legend {
    width: 100%;
  }
}

@media (max-width: 360px) {
  .status-grid {
    grid-template-columns: 1fr;
  }
}
"#;
