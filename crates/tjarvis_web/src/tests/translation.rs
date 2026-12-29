//! V3 contract tests. Real models are checked separately inside the disconnected service image.
use super::*;
use tjarvis_translation::LibreTranslateClient;

#[tokio::test]
async fn provider_rejects_errors_malformed_json_and_stalled_requests() -> Result<()> {
    let app = Router::new()
        .route(
            "/languages",
            get(|| async { StatusCode::SERVICE_UNAVAILABLE }),
        )
        .route(
            "/translate",
            post(|Json(body): Json<Value>| async move {
                match body["target"].as_str() {
                    Some("de") => (StatusCode::OK, "not json"),
                    Some("fr") => std::future::pending().await,
                    _ => (StatusCode::BAD_REQUEST, "fixture"),
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let client = LibreTranslateClient::new(format!("http://{}", listener.local_addr()?), None)?;
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let health = client.health().await;
    ensure!(health.status == "blocked" && health.supported_languages.is_empty());
    ensure!(health.error.unwrap_or_default().contains("503"));
    for (target, error) in [("zz", "HTTP 400"), ("de", "not valid JSON")] {
        let result = client
            .translate("en", target, "Synthetic")
            .await
            .unwrap_err();
        ensure!(result.to_string().contains(error));
    }
    // Exercise the production client's own timeout with a hung loopback response.
    let stalled = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        client.translate("en", "fr", "Synthetic"),
    )
    .await?
    .unwrap_err();
    task.abort();
    ensure!(stalled
        .downcast_ref::<reqwest::Error>()
        .is_some_and(reqwest::Error::is_timeout));
    Ok(())
}

#[tokio::test]
#[ignore = "requires the isolated TJARVIS_TEST_DATABASE_URL fixture"]
async fn translation_preview_and_three_channel_test_fanout() -> Result<()> {
    let pool = postgres::fixture_pool().await?;
    let result = exercise_mesh(&pool).await;
    postgres::close_fixture(pool).await?;
    result
}

async fn exercise_mesh(pool: &PgPool) -> Result<()> {
    let app = Router::new()
        .route(
            "/languages",
            get(|| async {
                Json(json!([
                    {"code":"de","name":"German","targets":["en","fr"]},
                    {"code":"en","name":"English","targets":["fr","de"]},
                    {"code":"fr","name":"French","targets":["en","de"]}
                ]))
            }),
        )
        .route(
            "/translate",
            post(|Json(body): Json<Value>| async move {
                if body == json!({"source":"en","target":"fr","q":"The cat","format":"text"}) {
                    Json(json!({"translatedText": "Le chat"})).into_response()
                } else {
                    StatusCode::BAD_REQUEST.into_response()
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let provider = format!("http://{}", listener.local_addr()?);
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let service = Service::configured(pool.clone(), WriteMode::DryRun, |config| {
        config.discord.dev_guild_id = Some(GUILD.into());
        config.libretranslate_url = provider;
    })
    .await?;
    let login = service.login("synthetic form value").await?;
    ensure!(login.status() == 303);
    let cookie = login.headers()["set-cookie"]
        .to_str()?
        .split(';')
        .next()
        .unwrap();
    let post = |path: &str| service.post(path).header("cookie", cookie);
    let health: Value = service
        .get("/api/translation/provider/health")
        .header("cookie", cookie)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(
        health["status"] == "ok" && health["supported_languages"].as_array().unwrap().len() == 3
    );
    let sample = json!({"source_language":"en","target_language":"fr","text":"The cat"});
    let path = "/api/translation/test";
    ensure!(service.post(path).json(&sample).send().await?.status() == 401);
    let preview: Value = post(path)
        .json(&sample)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    ensure!(preview["translated_text"] == "Le chat");
    let invalid = json!({"source_language":"en","target_language":"zz","text":"The cat"});
    ensure!(post(path).json(&invalid).send().await?.status() == 502);
    task.abort();

    // Group tests plan a dry run. They must not contact the provider or Discord.
    let channels = [
        ("500000000000000001", "en"),
        ("500000000000000002", "fr"),
        ("500000000000000003", "de"),
    ];
    tjarvis_db::ensure_guild(pool, GUILD).await?;
    let group = tjarvis_db::create_translation_group(
        pool,
        GUILD,
        "Synthetic",
        &channels.map(|(id, lang)| tjarvis_db::NewTranslationGroupChannel {
            channel_id: id.into(),
            language: lang.into(),
        }),
        None,
    )
    .await?;
    let path = format!("/api/translation/groups/{}/test", group.id);
    for (source, language) in channels {
        let result: Value = post(&path)
            .json(&json!({"source_channel_id":source}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ensure!(result["dry_run"] == true && result["delivery_ids"].as_array().unwrap().len() == 2);
        let plans = result["plans"].as_array().unwrap();
        ensure!(plans.len() == 2);
        for (target, destination) in channels.into_iter().filter(|(id, _)| *id != source) {
            ensure!(plans.iter().any(|plan| plan["source_channel_id"] == source
                && plan["source_language"] == language
                && plan["target_channel_id"] == target
                && plan["target_language"] == destination
                && plan["dry_run"] == true));
        }
    }
    ensure!(
        post(&path)
            .json(&json!({"source_channel_id":"unrelated"}))
            .send()
            .await?
            .status()
            == 409
    );
    let counts: (i64, i64) = sqlx::query_as(
        "select count(*), count(distinct (source_channel_id, target_channel_id))
         filter (where dry_run and status = 'dry_run' and source_channel_id <> target_channel_id)
         from translation_deliveries where guild_id = $1 and group_id = $2",
    )
    .bind(GUILD)
    .bind(group.id)
    .fetch_one(pool)
    .await?;
    ensure!(counts == (6, 6));
    Ok(())
}
