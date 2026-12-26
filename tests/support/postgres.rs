//! Shared by opt-in integration tests only. Never use the application's DATABASE_URL.
use anyhow::{ensure, Context, Result};
use sqlx::{postgres::PgConnectOptions, postgres::PgPoolOptions, AssertSqlSafe, PgPool};
use uuid::Uuid;

fn fixture_options() -> Result<PgConnectOptions> {
    let url = std::env::var("TJARVIS_TEST_DATABASE_URL")
        .context("set TJARVIS_TEST_DATABASE_URL to the disposable PostgreSQL fixture socket")?;
    let options: PgConnectOptions = url.parse()?;
    ensure!(
        options.get_database() == Some("tjarvis_fixture") && options.get_socket().is_some(),
        "tests require the isolated tjarvis_fixture database on a Unix socket"
    );
    Ok(options)
}

pub async fn fixture_pool() -> Result<PgPool> {
    let options = fixture_options()?;
    let schema = format!("fixture_{}", Uuid::new_v4().simple());
    // Restrict every connection to this test's schema, including migration bookkeeping.
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options.options([("search_path", schema.as_str())]))
        .await?;
    // The identifier is entirely generated here, never read from a caller.
    sqlx::query(AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&pool)
        .await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

pub async fn close_fixture(pool: PgPool) -> Result<()> {
    let (database, schema): (String, String) =
        sqlx::query_as("SELECT current_database()::text, current_schema()::text")
            .fetch_one(&pool)
            .await?;
    let id = schema
        .strip_prefix("fixture_")
        .context("invalid test schema")?;
    ensure!(
        database == "tjarvis_fixture"
            && id.len() == 32
            && id.bytes().all(|c| c.is_ascii_hexdigit()),
        "refusing to clean up a non-fixture schema"
    );
    sqlx::query(AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&pool)
        .await?;
    pool.close().await;
    Ok(())
}
