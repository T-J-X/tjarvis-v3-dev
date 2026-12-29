use super::*;
use anyhow::ensure;
use reqwest::{Client, Response};
use serde_json::Value;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

mod events;
mod translation;

const GUILD: &str = "100000000000000001";
const OTHER: &str = "100000000000000002";
const USER: &str = "200000000000000001";
const ROLE: &str = "300000000000000001";

struct Service {
    base: String,
    state: AppState,
    client: Client,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Service {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Service {
    async fn start(pool: PgPool, mode: WriteMode) -> Result<Self> {
        Self::configured(pool, mode, |_| {}).await
    }

    async fn configured(
        pool: PgPool,
        mode: WriteMode,
        customize: impl FnOnce(&mut AppConfig),
    ) -> Result<Self> {
        let mut config = AppConfig::from_source(|key| match key {
            "TJARVIS_ENV" => Some("test".into()),
            "TJARVIS_ADMIN_DEV_LOGIN_ENABLED" => Some("true".into()),
            "TJARVIS_ADMIN_SESSION_SECRET" => Some(Uuid::new_v4().to_string()),
            "TJARVIS_ADMIN_DEV_LOGIN_USERNAME" => Some("fixture".into()),
            "TJARVIS_ADMIN_DEV_LOGIN_PASSWORD" => Some("synthetic form value".into()),
            "DISCORD_DEV_GUILD_ID" => Some(OTHER.into()),
            "DISCORD_APPLICATION_ID" => Some("400000000000000001".into()),
            _ => None,
        })?;
        // Exercise signed sessions without configuring a Discord token or gateway.
        config.admin_mode = "discord_rbac".into();
        config.write_mode = mode;
        config.backup_dir = std::env::temp_dir().join(format!("v3-test-{}", Uuid::new_v4()));
        customize(&mut config);
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
        config.bind_addr = listener.local_addr()?;
        let base = format!("http://{}", config.bind_addr);
        let state = AppState {
            config: Arc::new(config),
            pool,
            started_at: Utc::now(),
        };
        let app = router(state.clone());
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(10))
            .build()?;
        Ok(Self {
            base,
            state,
            client,
            task,
        })
    }

    fn get(&self, path: &str) -> reqwest::RequestBuilder {
        self.client.get(format!("{}{path}", self.base))
    }

    fn post(&self, path: &str) -> reqwest::RequestBuilder {
        self.client.post(format!("{}{path}", self.base))
    }

    fn signed_cookie(&self, expires: i64) -> Result<String> {
        let session = AdminSessionPayload {
            guild_id: GUILD.into(),
            user_id: USER.into(),
            username: "fixture member".into(),
            role_ids: vec![ROLE.into()],
            is_owner: false,
            exp: expires,
            dev_binding: None,
        };
        let value = encode_signed_payload(admin_session_secret(&self.state).unwrap(), &session)?;
        Ok(format!("{ADMIN_SESSION_COOKIE}={value}"))
    }

    async fn login(&self, password: &str) -> Result<Response> {
        self.login_for_guild(password, GUILD).await
    }

    async fn login_for_guild(&self, password: &str, guild: &str) -> Result<Response> {
        let body = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("username", "fixture")
            .append_pair("password", password)
            .append_pair("guild_id", guild)
            .append_pair("return_to", "/admin/events/studio?tab=schedule")
            .finish();
        Ok(self
            .post("/admin/auth/dev/login")
            .header("content-type", "application/x-www-form-urlencoded")
            .header("x-forwarded-proto", "https")
            .body(body)
            .send()
            .await?)
    }
}

fn disconnected_pool() -> PgPool {
    PgPoolOptions::new().connect_lazy_with(
        PgConnectOptions::new_without_pgpass()
            .socket("/nonexistent/v3-fixture")
            .database("tjarvis_fixture"),
    )
}

#[test]
fn return_paths_stay_in_the_admin_console() {
    for path in [
        "/admin",
        "/admin/events/studio?tab=schedule",
        "/admin?guild_id=12345",
    ] {
        assert_eq!(sanitize_return_to(Some(path)), path);
    }
    for path in [
        "/admin/login?error=dev",
        "/admin/auth/logout",
        "/admin/../elsewhere",
        "/administrator",
        "//elsewhere.invalid/admin",
    ] {
        assert_eq!(sanitize_return_to(Some(path)), "/admin");
    }
}

#[tokio::test]
async fn signed_session_and_developer_login_use_the_http_contract() -> Result<()> {
    let service = Service::configured(disconnected_pool(), WriteMode::DryRun, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
    })
    .await?;
    let path = "/admin/auth/dev/login";
    ensure!(service.get(path).send().await?.status() == 405);
    ensure!(service.login("incorrect").await?.status() == 401);
    let response = service.login("synthetic form value").await?;
    ensure!(response.status() == 303);
    ensure!(response.headers()["location"] == "/admin/events/studio?tab=schedule");
    let cookie = response.headers()["set-cookie"].to_str()?;
    ensure!(
        cookie.contains("HttpOnly") && cookie.contains("Secure") && cookie.contains("SameSite=Lax")
    );
    let cookie = cookie.split(';').next().unwrap();
    let session: Value = service
        .get("/api/admin/session")
        .header("cookie", cookie)
        .send()
        .await?
        .json()
        .await?;
    ensure!(session["authenticated"] == true && session["guild_id"] == GUILD);
    let logout = service
        .get("/admin/auth/logout")
        .header("cookie", cookie)
        .send()
        .await?;
    ensure!(
        logout.status() == 303
            && logout.headers()["set-cookie"]
                .to_str()?
                .contains("Max-Age=0")
    );
    let stale = service.signed_cookie(Utc::now().timestamp())?;
    let expired: Value = service
        .get("/api/admin/session")
        .header("cookie", stale)
        .send()
        .await?
        .json()
        .await?;
    ensure!(expired["authenticated"] == false);
    Ok(())
}

#[tokio::test]
async fn developer_owner_session_rejects_foreign_guild_and_stale_or_production_credentials(
) -> Result<()> {
    let service = Service::configured(disconnected_pool(), WriteMode::DryRun, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
    })
    .await?;
    ensure!(
        service
            .login_for_guild("synthetic form value", OTHER)
            .await?
            .status()
            == 403
    );
    let response = service.login("synthetic form value").await?;
    ensure!(response.status() == 303);
    let cookie = response.headers()["set-cookie"]
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(header::COOKIE, HeaderValue::from_str(cookie)?);
    let valid = read_admin_session(&service.state, &headers).unwrap();
    ensure!(valid.is_owner && valid.guild_id == GUILD);

    let secret = admin_session_secret(&service.state).unwrap();
    let signed_headers = |payload: &AdminSessionPayload| -> Result<HeaderMap> {
        let value = encode_signed_payload(secret, payload)?;
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_str(&format!("{ADMIN_SESSION_COOKIE}={value}"))?,
        );
        Ok(headers)
    };
    let mut foreign = valid.clone();
    foreign.guild_id = OTHER.into();
    ensure!(read_admin_session(&service.state, &signed_headers(&foreign)?).is_none());
    let mut legacy = valid.clone();
    legacy.dev_binding = None;
    ensure!(read_admin_session(&service.state, &signed_headers(&legacy)?).is_none());

    let mut production = service.state.clone();
    Arc::make_mut(&mut production.config).env = "production".into();
    ensure!(read_admin_session(&production, &headers).is_none());
    ensure!(matches!(
        access::current_session(&production, &headers).await,
        Ok(None)
    ));
    let mut rotated = service.state.clone();
    Arc::make_mut(&mut rotated.config)
        .admin_dev_login
        .as_mut()
        .unwrap()
        .password = secrecy::SecretString::from("rotated synthetic value");
    ensure!(read_admin_session(&rotated, &headers).is_none());
    let mut disabled = service.state.clone();
    Arc::make_mut(&mut disabled.config).admin_dev_login = None;
    ensure!(read_admin_session(&disabled, &headers).is_none());

    let prod_service = Service::configured(disconnected_pool(), WriteMode::DryRun, |config| {
        config.env = "production".into();
        config.discord.dev_guild_id = Some(GUILD.into());
    })
    .await?;
    ensure!(prod_service.login("synthetic form value").await?.status() == 403);
    Ok(())
}

#[tokio::test]
async fn shared_secret_mode_does_not_report_cookie_access_or_issue_sessions() -> Result<()> {
    let service = Service::configured(disconnected_pool(), WriteMode::DryRun, |config| {
        config.admin_mode = "tailscale_only".into();
    })
    .await?;
    ensure!(service.login("synthetic form value").await?.status() == 403);
    let cookie = service.signed_cookie(Utc::now().timestamp() + 60)?;
    let response: Value = service
        .get("/api/admin/session")
        .header("cookie", &cookie)
        .send()
        .await?
        .json()
        .await?;
    ensure!(response["authenticated"] == false);
    ensure!(
        service
            .post("/api/admin/write-mode")
            .header("cookie", &cookie)
            .json(&json!({}))
            .send()
            .await?
            .status()
            == 403
    );
    ensure!(
        service
            .get("/api/modules")
            .header("x-forwarded-host", "fixture.invalid")
            .send()
            .await?
            .status()
            == 403
    );
    Ok(())
}

#[tokio::test]
async fn rust_bridge_forwards_nested_studios_and_reserves_auth_routes() -> Result<()> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let origin = format!("http://{}", listener.local_addr()?);
    let frontend = Router::new().route(
        "/admin/events/studio",
        get(|uri: Uri| async move { uri.to_string() }),
    );
    let task = tokio::spawn(async move { axum::serve(listener, frontend).await.unwrap() });
    let service = Service::configured(disconnected_pool(), WriteMode::DryRun, |config| {
        config.admin_frontend_origin = Some(origin);
    })
    .await?;
    let target = "/admin/events/studio?tab=test";
    let response = service.get(target).send().await?;
    ensure!(response.status() == 200 && response.text().await? == target);
    ensure!(service.get("/admin/auth/dev/login").send().await?.status() == 405);
    ensure!(
        service
            .get("/api/tjarvis/tjarvis/admin/session")
            .send()
            .await?
            .status()
            == 400
    );
    task.abort();
    Ok(())
}

#[tokio::test]
async fn all_admin_read_families_require_a_session_before_data_access() -> Result<()> {
    let service = Service::start(disconnected_pool(), WriteMode::DryRun).await?;
    for path in [
        "modules",
        "moderation/cases",
        "events",
        "events/sources",
        "automod/rules",
        "translation/routes",
        "translation/groups",
        "translation/provider/health",
        "polls",
        "giveaways",
        "levels/leaderboard",
        "birthdays",
        "reputation/leaderboard",
        "economy/shop",
        "music/queues",
        "logs",
        "admin/overview",
        "discord/guilds",
        "webhooks",
        "tickets",
        "forms",
        "roles/panels",
        "onboarding/welcome-rules",
    ] {
        let status = service.get(&format!("/api/{path}")).send().await?.status();
        ensure!(status == 401, "unexpected status for {path}: {status}");
    }
    ensure!(service.post("/api/admin/write-mode").send().await?.status() == 401);
    ensure!(
        service
            .get("/api/tjarvis/admin/write-mode")
            .send()
            .await?
            .status()
            == 401
    );
    ensure!(service.get("/health").send().await?.status() == 200);
    Ok(())
}

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn guild_session_bounds_reads_writes_and_rechecks_policy() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_guild_access(pool.clone()).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_guild_access(pool: PgPool) -> Result<()> {
    let service = Service::start(pool.clone(), WriteMode::DryRun).await?;
    let cookie = service.signed_cookie(Utc::now().timestamp() + 600)?;
    let path = "/api/admin/write-mode";
    ensure!(
        service
            .get(path)
            .header("cookie", &cookie)
            .send()
            .await?
            .status()
            == 401
    );
    tjarvis_db::set_guild_setting(
        &pool,
        GUILD,
        ADMIN_RBAC_SETTING,
        json!({"role_ids": [GUILD, ROLE]}),
        None,
    )
    .await?;
    tjarvis_db::set_guild_setting(
        &pool,
        GUILD,
        RUNTIME_WRITE_MODE_SETTING,
        json!({"write_mode": "live"}),
        None,
    )
    .await?;
    let own = tjarvis_db::create_moderation_case(
        &pool,
        GUILD,
        "member",
        Some("another moderator"),
        "warn",
        None,
        json!({}),
    )
    .await?;
    let foreign =
        tjarvis_db::create_moderation_case(&pool, OTHER, "other", None, "warn", None, json!({}))
            .await?;
    let read = |path: &str| service.get(path).header("cookie", &cookie);
    let write = |path: &str| service.post(path).header("cookie", &cookie);
    let policy: Value = read("/api/admin/rbac").send().await?.json().await?;
    ensure!(policy["roleIds"] == json!([ROLE]));
    let summary: Value = read("/api/logs?summary=true&limit=1")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let events = summary["logs"].as_array().unwrap();
    ensure!(events.len() == 1 && events[0]["guild_id"] == GUILD);
    let row = events[0].as_object().unwrap();
    ensure!(
        row.len() == 5
            && ["id", "guild_id", "module_key", "action", "created_at"]
                .iter()
                .all(|key| row.contains_key(*key))
    );
    let full: Value = read("/api/logs?limit=1")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(full["logs"][0]["id"] == row["id"] && full["logs"][0].get("metadata").is_some());
    sqlx::query(
        "insert into webhook_deliveries (guild_id,module_key,status,created_at)
         values ($1,'tickets','sent',now()-interval '1 day'), ($2,'tickets','sent',now())",
    )
    .bind(GUILD)
    .bind(OTHER)
    .execute(&pool)
    .await?;
    sqlx::query(
        "insert into webhook_deliveries (guild_id,module_key,status)
         select $1,'roles','dry_run' from generate_series(1,11)",
    )
    .bind(GUILD)
    .execute(&pool)
    .await?;
    let receipts: Value = read("/api/webhook-deliveries?module_key=tickets&limit=10")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let rows = receipts["deliveries"].as_array().unwrap();
    ensure!(rows.len() == 1 && rows[0]["guild_id"] == GUILD && rows[0]["module_key"] == "tickets");
    let all: Value = read("/api/webhook-deliveries?limit=20")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(all["deliveries"].as_array().unwrap().len() == 12);
    for path in ["/api/backups", "/admin/backups"] {
        ensure!(
            read(path).send().await?.status() == 403,
            "backup role must be owner-only at {path}"
        );
    }
    let backup_dir = &service.state.config.backup_dir;
    fs::create_dir(backup_dir)?;
    let filename = "synthetic-owner-only.dump";
    let item = backup_dir.join(filename);
    fs::write(&item, b"fixture")?;
    let dashboard = read("/admin")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    fs::remove_file(item)?;
    fs::remove_dir(backup_dir)?;
    ensure!(dashboard.contains("Owner only") && !dashboard.contains(filename));
    let owner = service
        .login_for_guild("synthetic form value", OTHER)
        .await?;
    let owner_cookie = owner.headers()["set-cookie"]
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    ensure!(
        service
            .get("/api/backups")
            .header("cookie", owner_cookie)
            .send()
            .await?
            .status()
            == 200
    );
    let route =
        tjarvis_db::create_translation_route(&pool, GUILD, "301", "302", "en", "fr", None).await?;
    let other_route =
        tjarvis_db::create_translation_route(&pool, OTHER, "301", "302", "en", "fr", None).await?;
    for (id, status) in [(other_route.id, 404), (route.id, 200)] {
        let path = format!("{}/api/translation/routes/{id}", service.base);
        ensure!(
            service
                .client
                .delete(path)
                .header("cookie", &cookie)
                .send()
                .await?
                .status()
                == status
        );
    }
    let deleted_by: String = sqlx::query_scalar("select actor_user_id from audit_log where action = 'translation.route.delete' and guild_id = $1")
        .bind(GUILD).fetch_one(&pool).await?;
    ensure!(deleted_by == USER);
    let modules: Value = read("/api/modules").send().await?.json().await?;
    ensure!(modules["modules"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["module_key"] == "translation" && m["enabled"] == true));
    tjarvis_db::set_module_enabled(&pool, GUILD, "translation", false, None).await?;
    let modules: Value = read("/api/modules").send().await?.json().await?;
    ensure!(modules["modules"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["module_key"] == "translation" && m["enabled"] == false));
    let response = read(path).send().await?;
    ensure!(response.status() == 200);
    let value: Value = response.json().await?;
    ensure!(
        value["guildId"] == GUILD
            && value["writeMode"] == "dry_run"
            && value["liveReady"] == false
            && value["requestedWriteMode"] == "live"
    );
    let list: Value = read("/api/moderation/cases").send().await?.json().await?;
    ensure!(list["cases"].as_array().unwrap().len() == 1 && list["cases"][0]["id"] == own.id);
    for path in [
        format!("/api/logs?guild_id={OTHER}"),
        format!("/api/discord/guilds/{OTHER}/roles"),
        format!("/api/modules?guild_id={GUILD}&guild_id={OTHER}"),
    ] {
        ensure!(read(&path).send().await?.status() == 403);
    }
    ensure!(
        read(&format!("/api/moderation/cases/{}", foreign.id))
            .send()
            .await?
            .status()
            == 404
    );
    let action_body = json!({"action_kind":"warn","dry_run":false});
    let action_path = |id| format!("/api/moderation/cases/{id}/actions");
    ensure!(
        write(&action_path(foreign.id))
            .json(&action_body)
            .send()
            .await?
            .status()
            == 404
    );
    let action: Value = write(&action_path(own.id))
        .json(&action_body)
        .send()
        .await?
        .json()
        .await?;
    ensure!(action["action"]["dry_run"] == true && action["action"]["job_id"].is_null());
    let moderator: String = sqlx::query_scalar("select actor_user_id from audit_log where action = 'moderation.action.record' and guild_id = $1")
        .bind(GUILD).fetch_one(&pool).await?;
    ensure!(moderator == USER);
    let mode = |guild: &str, mode: &str| json!({"guild_id": guild, "write_mode": mode, "actor_user_id": "ignored"});
    ensure!(
        write(path)
            .json(&mode(OTHER, "live"))
            .send()
            .await?
            .status()
            == 403
    );
    ensure!(
        write(path)
            .json(&mode(GUILD, "dry_run"))
            .header("sec-fetch-site", "cross-site")
            .send()
            .await?
            .status()
            == 403
    );
    let saved: Value = write(path)
        .json(&mode(GUILD, "dry_run"))
        .send()
        .await?
        .json()
        .await?;
    ensure!(saved["requestedWriteMode"] == "dry_run" && saved["writeMode"] == "dry_run");
    ensure!(
        write(path)
            .json(&mode(GUILD, "live"))
            .send()
            .await?
            .status()
            == 409
    );
    ensure!(requested_write_mode(&pool, GUILD).await?.as_deref() == Some("dry_run"));
    ensure!(requested_write_mode(&pool, OTHER).await?.is_none());
    let mode_writes = || {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM audit_log WHERE guild_id = $1 AND actor_user_id = $2
             AND target_id = 'runtime.write_mode'",
        )
        .bind(GUILD)
        .bind(USER)
        .fetch_one(&pool)
    };
    let recorded = mode_writes().await?;
    ensure!(recorded == 1);
    let lockout = json!({"guild_id": GUILD, "owner_bypass": false, "role_ids": ["  "]});
    ensure!(
        write("/api/admin/rbac")
            .json(&lockout)
            .send()
            .await?
            .status()
            == 400
    );
    let valid = json!({"guild_id": GUILD, "owner_bypass": false, "role_ids": [ROLE]});
    sqlx::query("insert into roles_cache (guild_id,role_id,is_deleted) values ($1,$1,false),($1,$2,true),($3,$2,false)")
        .bind(GUILD).bind(ROLE).bind(OTHER).execute(&pool).await?;
    let everyone = json!({"guild_id": GUILD, "owner_bypass": false, "role_ids": [GUILD]});
    ensure!(
        write("/api/admin/rbac")
            .json(&everyone)
            .send()
            .await?
            .status()
            == 400
    );
    ensure!(write("/api/admin/rbac").json(&valid).send().await?.status() == 400);
    sqlx::query("update roles_cache set is_deleted=false where guild_id=$1 and role_id=$2")
        .bind(GUILD)
        .bind(ROLE)
        .execute(&pool)
        .await?;
    ensure!(write("/api/admin/rbac").json(&valid).send().await?.status() == 200);
    ensure!(read(path).send().await?.status() == 200);
    let dashboard = std::env::var("TJARVIS_TEST_DASHBOARD").as_deref() == Ok("1");
    if dashboard {
        exercise_browser_revocation(&pool).await?;
        // Only the browser's pre-revocation write should have reached the database.
        ensure!(mode_writes().await? == recorded + 1);
    } else {
        tjarvis_db::set_guild_setting(
            &pool,
            GUILD,
            ADMIN_RBAC_SETTING,
            json!({"role_ids": []}),
            None,
        )
        .await?;
    }
    ensure!(read(path).send().await?.status() == 401);
    ensure!(
        write(path)
            .json(&mode(GUILD, "dry_run"))
            .send()
            .await?
            .status()
            == 401
    );
    if dashboard {
        fs::File::create_new(std::env::temp_dir().join("role-browser.passed"))?;
    }
    Ok(())
}

// Run only under tests/isolated_runtime.py --dashboard. The browser gets one
// short-lived synthetic member cookie over stdin. The signing key stays in Rust.
async fn exercise_browser_revocation(pool: &PgPool) -> Result<()> {
    use std::process::{Command, Stdio};

    let service = Service::configured(pool.clone(), WriteMode::DryRun, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
        config.libretranslate_url = "http://127.0.0.1:0".into();
    })
    .await?;
    let cookie = service.signed_cookie(Utc::now().timestamp() + 300)?;
    let input =
        json!({"port": service.state.config.bind_addr.port(), "cookie": cookie, "role": ROLE});
    let status = tokio::task::spawn_blocking(move || -> Result<_> {
        let script =
            FsPath::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/support/role_access.py");
        let mut child = Command::new("python3")
            .arg("-B")
            .arg(script)
            .env_clear()
            .envs(
                std::env::vars_os()
                    .filter(|(name, _)| name == "PATH" || name == "PLAYWRIGHT_BROWSERS_PATH"),
            )
            .env("HOME", std::env::temp_dir())
            .env("TMPDIR", std::env::temp_dir())
            .stdin(Stdio::piped())
            .spawn()?;
        let sent =
            serde_json::to_writer(child.stdin.take().context("missing browser stdin")?, &input);
        let status = child.wait()?;
        sent?;
        Ok(status)
    })
    .await??;
    ensure!(status.success(), "browser role check failed: {status}");
    Ok(())
}
