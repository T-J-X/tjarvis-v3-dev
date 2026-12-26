use super::*;

const CHANNEL: &str = "500000000000000001";

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn one_off_test_intent_survives_mode_changes_until_delivery() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_one_offs(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_one_offs(pool: &PgPool) -> Result<()> {
    let service = Service::configured(pool.clone(), WriteMode::Live, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
        config.discord.token = Some(secrecy::SecretString::from("fixture"));
        config.webhook_token_key = Some(secrecy::SecretString::from("fixture"));
    })
    .await?;
    let login = service.login("synthetic form value").await?;
    ensure!(
        login.status() == 303,
        "fixture login failed: {}",
        login.status()
    );
    let cookie = login
        .headers()
        .get("set-cookie")
        .ok_or_else(|| anyhow::anyhow!("fixture login returned no cookie"))?
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    tjarvis_db::ensure_guild(pool, GUILD).await?;
    sqlx::query(
        "insert into channels_cache (guild_id,channel_id,kind,bot_can_view,bot_can_send_messages)
                 values ($1,$2,'text',true,true)",
    )
    .bind(GUILD)
    .bind(CHANNEL)
    .execute(pool)
    .await?;
    let event: Uuid = sqlx::query_scalar(
        "with e as (insert into events (guild_id,title,starts_at) values ($1,'Synthetic',now()) returning id,starts_at)
         insert into event_instances (event_id,starts_at) select id,starts_at from e returning event_id"
    ).bind(GUILD).fetch_one(pool).await?;
    // There is no sendable webhook token. Check the queued receipts before
    // running delivery, so even a regression cannot attempt an external send.
    tjarvis_db::create_webhook(
        pool,
        tjarvis_db::NewWebhookRecord {
            guild_id: GUILD,
            channel_id: CHANNEL,
            name: "Fixture",
            avatar_url: None,
            discord_webhook_id: Some("fixture-only"),
            token_ciphertext: None,
            status: "active",
            actor_user_id: None,
        },
    )
    .await?;
    let due = Utc::now() - chrono::Duration::minutes(1);
    for explicit_test in [false, true] {
        if explicit_test {
            tjarvis_db::set_guild_setting(
                pool,
                GUILD,
                RUNTIME_WRITE_MODE_SETTING,
                json!({"write_mode":"live"}),
                None,
            )
            .await?;
            ensure!(webhook_blockers(&service.state, GUILD, CHANNEL, false)
                .await?
                .is_empty());
        }
        // First queue in Test mode. Then simulate a stale Test tab while
        // another administrator has explicitly selected Live.
        for (path, body) in [
            (
                "/api/events/schedule".to_owned(),
                json!({"guild_id":GUILD,"channel_id":CHANNEL,
                "scheduled_for":due,"content":"One-off announcement","dry_run":explicit_test}),
            ),
            (
                format!("/api/events/{event}/reminders"),
                json!({"channel_id":CHANNEL,
                "remind_at":due,"dry_run":explicit_test}),
            ),
        ] {
            service
                .post(&path)
                .header("cookie", cookie)
                .json(&body)
                .send()
                .await?
                .error_for_status()?;
        }
    }
    let run = || tjarvis_jobs::run_once(&service.state.config, pool, "fixture");
    // A superseded dispatch must not use its own flags to process a job
    // belonging to a different schedule, even when every other field matches.
    let copies = sqlx::query(
        "insert into jobs (job_kind,payload,priority,run_at,max_attempts)
         select job_kind,payload - 'dry_run',priority+1,run_at,max_attempts
         from jobs where status='queued'",
    )
    .execute(pool)
    .await?;
    ensure!(copies.rows_affected() == 4);
    for _ in 0..4 {
        ensure!(run().await?);
    }
    ensure!(
        tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10)
            .await?
            .is_empty(),
        "a stale dispatch job replaced the owning job's intent"
    );
    for _ in 0..4 {
        ensure!(run().await?);
    }
    let receipts = tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10).await?;
    ensure!(
        receipts.len() == 4 && receipts.iter().all(|item| item.dry_run),
        "one-off Test intent was lost before dispatch"
    );
    for _ in 0..4 {
        ensure!(run().await?);
    }
    let completed = tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10).await?;
    ensure!(
        completed.len() == 4
            && completed
                .iter()
                .all(|item| item.status == "dry_run" && item.discord_message_id.is_none())
    );
    // A genuinely live request may queue a live receipt. Disarm before the
    // next worker tick and check that the final delivery honors that change.
    let body = json!({"guild_id":GUILD,"channel_id":CHANNEL,"scheduled_for":due,
                      "content":"Live-capable fixture only"});
    let response: Value = service
        .post("/api/scheduled-announcements")
        .header("cookie", cookie)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(response["job"]["payload"]["dry_run"] == false);
    ensure!(run().await?);
    let pending = tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10).await?;
    ensure!(
        pending.len() == 5
            && pending
                .iter()
                .filter(|d| !d.dry_run && d.status == "queued")
                .count()
                == 1
    );
    tjarvis_db::set_guild_setting(
        pool,
        GUILD,
        RUNTIME_WRITE_MODE_SETTING,
        json!({"write_mode":"dry_run"}),
        None,
    )
    .await?;
    ensure!(run().await?);
    let receipts = tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10).await?;
    ensure!(
        receipts.len() == 5
            && receipts
                .iter()
                .all(|item| item.status == "dry_run" && item.discord_message_id.is_none())
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn automation_setup_never_overwrites_operator_decisions() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = async {
        tjarvis_db::ensure_guild(&pool, GUILD).await?;
        let setup = || tjarvis_db::ensure_automation_modules(&pool, GUILD, &["events", "webhooks"], Some(USER));
        let disable = || tjarvis_db::set_module_enabled(&pool, GUILD, "webhooks", false, Some(USER));
        disable().await?;
        ensure!(setup().await.is_err());
        ensure!(tjarvis_db::list_modules(&pool, GUILD).await?.len() == 1);
        ensure!(tjarvis_db::list_recent_audit_summary(&pool, Some(GUILD), 10).await?.len() == 1);
        sqlx::query("delete from modules where guild_id = $1").bind(GUILD).execute(&pool).await?;
        let (disabled, _) = tokio::join!(disable(), setup());
        disabled?;
        ensure!(!tjarvis_db::guild_allows_module(&pool, GUILD, "webhooks").await?);
        tjarvis_db::set_module_enabled(&pool, GUILD, "webhooks", true, Some(USER)).await?;
        setup().await?;
        setup().await?;
        let count: i64 = sqlx::query_scalar(
            "select count(*) from audit_log where module_key = 'events' and action = 'module.enable'",
        ).fetch_one(&pool).await?;
        ensure!(count == 1, "setup should only audit newly registered modules");
        Ok(())
    }.await;
    postgres::close_fixture(pool).await?;
    result
}

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn stale_test_actions_cannot_be_promoted_by_another_browser() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_test_intent(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_test_intent(pool: &PgPool) -> Result<()> {
    let service = Service::configured(pool.clone(), WriteMode::Live, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
        // Presence markers for Doctor. No gateway or worker runs in this process.
        config.discord.token = Some(secrecy::SecretString::from("fixture"));
        config.webhook_token_key = Some(secrecy::SecretString::from("fixture"));
    })
    .await?;
    let login = service.login("synthetic form value").await?;
    ensure!(
        login.status() == 303,
        "fixture login failed: {}",
        login.status()
    );
    let cookie = login
        .headers()
        .get("set-cookie")
        .ok_or_else(|| anyhow::anyhow!("fixture login returned no cookie"))?
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    let post = |path: &str| service.post(path).header("cookie", cookie);
    let mode = || {
        service
            .get("/api/admin/write-mode")
            .header("cookie", cookie)
    };
    tjarvis_db::ensure_guild(pool, GUILD).await?;
    sqlx::query(
        "insert into channels_cache (guild_id,channel_id,kind,bot_can_view,bot_can_send_messages)
         values ($1,$2,'text',true,true)",
    )
    .bind(GUILD)
    .bind(CHANNEL)
    .execute(pool)
    .await?;
    let initial: Value = mode().send().await?.error_for_status()?.json().await?;
    ensure!(initial["writeMode"] == "dry_run");
    let staged: Value=post("/api/webhooks")
        .json(&json!({"guild_id":GUILD,"channel_id":CHANNEL,"name":"Synthetic staged","dry_run":false}))
        .send().await?.error_for_status()?.json().await?;
    ensure!(staged["dry_run"] == true);
    let staged_id = staged["webhook"]["id"]
        .as_str()
        .context("no staged receipt")?;
    ensure!(
        post(&format!("/api/webhooks/{staged_id}/check"))
            .send()
            .await?
            .status()
            == 200
    );
    let event: Uuid = sqlx::query_scalar(
        "with e as (insert into events (guild_id,title,starts_at) values ($1,'Synthetic',now()) returning id,starts_at)
         insert into event_instances (event_id,starts_at) select id,starts_at from e returning event_id"
    ).bind(GUILD).fetch_one(pool).await?;
    let panel =
        tjarvis_db::create_role_panel(pool, GUILD, Some(CHANNEL), "Synthetic panel", None).await?;
    tjarvis_db::add_role_panel_option(pool, panel.id, ROLE, "Fixture member", None, None).await?;
    // The fixture has no stored webhook token. Even an unexpected live branch
    // cannot send to a Discord endpoint.
    let webhook = tjarvis_db::create_webhook(
        pool,
        tjarvis_db::NewWebhookRecord {
            guild_id: GUILD,
            channel_id: CHANNEL,
            name: "Synthetic active",
            avatar_url: None,
            discord_webhook_id: Some("fixture-only"),
            token_ciphertext: None,
            status: "active",
            actor_user_id: None,
        },
    )
    .await?;
    tjarvis_db::set_guild_setting(
        pool,
        GUILD,
        RUNTIME_WRITE_MODE_SETTING,
        json!({"write_mode":"live"}),
        None,
    )
    .await?;
    ensure!(webhook_blockers(&service.state, GUILD, CHANNEL, false)
        .await?
        .is_empty());
    let panel_path = format!("/api/roles/panels/{}/publish", panel.id);
    let paused: Value = post(&panel_path)
        .json(&json!({"dry_run":false}))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(
        paused["dry_run"] == true && paused["webhook_id"].is_null(),
        "stale live request published a paused role panel"
    );
    tjarvis_db::set_role_panel_enabled(pool, panel.id, true, None).await?;
    for (path, body) in [
        (
            format!("/api/events/{event}/announce"),
            json!({"channel_id":CHANNEL,"dry_run":true}),
        ),
        (
            format!("/api/roles/panels/{}/publish", panel.id),
            json!({"dry_run":true}),
        ),
        (
            format!("/api/webhooks/{}/check", webhook.id),
            json!({"dry_run":true}),
        ),
        (
            format!("/api/webhooks/{}/send", webhook.id),
            json!({"content":"Synthetic test","dry_run":true}),
        ),
    ] {
        let response: Value = post(&path)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ensure!(
            response["dry_run"] == true,
            "test request escalated at {path}"
        );
    }
    let current: Value = mode().send().await?.error_for_status()?.json().await?;
    ensure!(
        current["writeMode"] == "live",
        "test action modified other clients' mode"
    );
    let deliveries = tjarvis_db::list_webhook_deliveries(pool, Some(GUILD), 10).await?;
    ensure!(
        deliveries.len() == 4
            && deliveries
                .iter()
                .all(|d| d.dry_run && d.discord_message_id.is_none())
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn studio_ingest_and_announcement_are_atomic() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_studio(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_studio(pool: &PgPool) -> Result<()> {
    let service = Service::configured(pool.clone(), WriteMode::DryRun, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
    })
    .await?;
    let login = service.login("synthetic form value").await?;
    ensure!(
        login.status() == 303,
        "fixture login failed: {}",
        login.status()
    );
    let cookie = login
        .headers()
        .get("set-cookie")
        .ok_or_else(|| anyhow::anyhow!("fixture login returned no cookie"))?
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    let post = |path: &str| service.post(path).header("cookie", cookie);
    let read = |path: &str| service.get(path).header("cookie", cookie);
    tjarvis_db::ensure_guild(pool, GUILD).await?;
    sqlx::query(
        "insert into channels_cache (guild_id,channel_id,kind,bot_can_view,bot_can_send_messages)
        values ($1,$2,'text',true,true)",
    )
    .bind(GUILD)
    .bind(CHANNEL)
    .execute(pool)
    .await?;

    let overview: Value = read("/api/admin/overview")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(
        overview["guildId"] == GUILD
            && overview["apiMode"] == "rust"
            && overview["writeMode"] == "dry_run"
    );
    let sources: Value = read("/api/events/sources").send().await?.json().await?;
    ensure!(sources["sources"] == json!([]));
    let source: Value = post("/api/events/sources")
        .json(&json!({
            "guild_id": GUILD, "name": "Example source", "source_kind": "json",
            "config": {"announcement_channel_id": CHANNEL},
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let id = source["id"].as_str().context("expected source id")?;
    ensure!(source["enabled"] == false && source["guild_id"] == GUILD);
    let path = format!("/api/events/sources/{id}");
    ensure!(
        post(&format!("{path}/ingest"))
            .json(&json!({"payload":"[]"}))
            .send()
            .await?
            .status()
            == 409,
        "a paused source accepted an ingest"
    );
    let active: Value = service
        .client
        .patch(format!("{}{path}", service.base))
        .header("cookie", cookie)
        .json(&json!({"enabled": true}))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(active["id"] == id && active["enabled"] == true);
    let feed = json!({"payload": json!({"events": [{
        "external_id": "fixture-rehearsal",
        "title":"Synthetic event","starts_at":"2099-07-01T18:00:00Z",
        "ends_at":"2099-07-01T19:00:00Z","link":"https://example.invalid/event",
    }]}).to_string()});
    let preview: Value = post(&format!("{path}/preview"))
        .json(&feed)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(preview["source_id"] == id && preview["count"] == 1);

    // Force the last step to fail after event records and instances are inserted.
    sqlx::query(
        "alter table event_source_runs add constraint reject_success check (status <> 'succeeded')",
    )
    .execute(pool)
    .await?;
    let ingest = || post(&format!("{path}/ingest")).json(&feed);
    ensure!(ingest().send().await?.status() == 500);
    let rollback: bool = sqlx::query_scalar(
        "select not exists(select from events) and not exists(select from event_instances)
         and not exists(select from audit_log where action='events.ingest')
         and exists(select from event_source_runs where status='failed')",
    )
    .fetch_one(pool)
    .await?;
    ensure!(
        rollback,
        "a failed ingest must retain only its failure record"
    );
    sqlx::query("alter table event_source_runs drop constraint reject_success")
        .execute(pool)
        .await?;
    let stored: Value = ingest().send().await?.error_for_status()?.json().await?;
    let event = &stored["events"][0];
    let event_id = event["id"].as_str().context("expected inserted event")?;
    ensure!(stored["source_id"] == id && stored["run_id"].is_string());
    ensure!(event["event_source_id"] == id && event["guild_id"] == GUILD);
    let (one, two) = tokio::try_join!(ingest().send(), ingest().send())?;
    for reply in [one, two] {
        let replay: Value = reply.error_for_status()?.json().await?;
        ensure!(replay["events"][0]["id"] == event_id && replay["run_id"] != stored["run_id"]);
    }
    let totals: (i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from event_source_runs where status='succeeded'),
           (select count(*) from events), (select count(*) from event_instances)",
    )
    .fetch_one(pool)
    .await?;
    ensure!(
        totals == (3, 1, 1),
        "concurrent feed polls duplicated an event"
    );

    // A full history must not hide the next scheduled event in the bounded list.
    sqlx::query("with past as (
        insert into events (guild_id,title,starts_at)
        select $1,'Past fixture',now()-n*interval '1 day' from generate_series(1,101) n
        returning id,starts_at)
        insert into event_instances (event_id,starts_at,status) select id,starts_at,'scheduled' from past")
        .bind(GUILD).execute(pool).await?;
    let list: Value = read("/api/events")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(list["events"][0]["event_id"] == event_id);
    let announce = || {
        post(&format!("/api/events/{event_id}/announce")).json(&json!({
            "channel_id": CHANNEL, "alias": "Example host",
        }))
    };
    sqlx::query(
        "alter table jobs add constraint reject_job check (job_kind <> 'webhook.delivery')",
    )
    .execute(pool)
    .await?;
    ensure!(announce().send().await?.status() == 500);
    let rollback: bool = sqlx::query_scalar(
        "select not exists(select from event_posts) and not exists(select from webhook_deliveries)",
    )
    .fetch_one(pool)
    .await?;
    ensure!(rollback, "a failed enqueue left event or webhook receipts");
    sqlx::query("alter table jobs drop constraint reject_job")
        .execute(pool)
        .await?;
    let receipt: Value = announce().send().await?.error_for_status()?.json().await?;
    ensure!(receipt["event_id"] == event_id && receipt["dry_run"] == true);
    ensure!(receipt["preview"]["content"] == preview["previews"][0]["content"]);
    let linked: i64 = sqlx::query_scalar(
        "select count(*) from event_posts p
        join webhook_deliveries d on p.webhook_delivery_id=d.id
        join jobs j on j.payload->>'delivery_id'=d.id::text
        where p.id::text=$1 and d.id::text=$2 and j.id::text=$3
        and d.guild_id=$4 and d.channel_id=$5 and d.dry_run and p.dry_run",
    )
    .bind(receipt["event_post_id"].as_str())
    .bind(receipt["delivery_id"].as_str())
    .bind(receipt["job_id"].as_str())
    .bind(GUILD)
    .bind(CHANNEL)
    .fetch_one(pool)
    .await?;
    ensure!(linked == 1);

    let later = json!({"payload":json!({"events":[
        {"external_id":"fixture-rehearsal","starts_at":"2099-07-01T18:00:00Z",
         "title":"Updated rehearsal","ends_at":"2099-07-01T19:30:00Z","url":"https://example.invalid/first"},
        {"external_id":"fixture-rehearsal","starts_at":"2099-07-02T18:00:00Z",
         "title":"Second day","url":"https://example.invalid/second"},
        {"title":"Manual","starts_at":"2099-07-02T18:00:00Z"},
    ]}).to_string()});
    let mut ids = Vec::new();
    for _ in 0..2 {
        let reply: Value = post(&format!("{path}/ingest"))
            .json(&later)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let events = reply["events"].as_array().unwrap();
        ensure!(events.len() == 3 && events[0]["id"] == event_id && events[1]["id"] != event_id);
        ensure!(
            events[0]["metadata"]["url"] == "https://example.invalid/first"
                && events[1]["metadata"]["url"] == "https://example.invalid/second"
        );
        ids.push((events[1]["id"].clone(), events[2]["id"].clone()));
    }
    ensure!(ids[0].0 == ids[1].0 && ids[0].1 != ids[1].1);
    let linked: bool = sqlx::query_scalar(
        "select exists(select from event_posts p join event_instances i on p.event_instance_id=i.id
            join events e on i.event_id=e.id where p.id::text=$1 and e.id::text=$2
            and e.title='Updated rehearsal' and i.ends_at=e.ends_at
            and i.ends_at='2099-07-01T19:30:00Z'::timestamptz)",
    )
    .bind(receipt["event_post_id"].as_str())
    .bind(event_id)
    .fetch_one(pool)
    .await?;
    ensure!(
        linked,
        "a repeated UID dropped a post link or failed to update the instance"
    );

    // Legacy endpoints can no longer fabricate channels, times or languages.
    for (route, body) in [
        (
            "/api/events/schedule",
            json!({"guild_id": GUILD, "title":"Test", "details":"Test"}),
        ),
        (
            "/api/translation/mesh",
            json!({"guild_id": GUILD, "mesh_name":"Test", "webhook_alias":"Test",
            "prefer_libre":true, "routes":[{"channelId":CHANNEL,"twoWay":true},{"channelId":"302","twoWay":true}]}),
        ),
    ] {
        ensure!(post(route)
            .json(&body)
            .send()
            .await?
            .status()
            .is_client_error());
    }
    let scheduled: Value = post("/api/events/schedule")
        .json(&json!({
            "guild_id": GUILD, "channel_id": CHANNEL, "content":{"content":"Synthetic event"},
            "scheduled_for":"2099-07-01T18:00:00Z",
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(
        scheduled["announcement"]["channel_id"] == CHANNEL && scheduled["job"]["id"].is_string()
    );
    Ok(())
}
