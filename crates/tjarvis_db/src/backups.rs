//! PostgreSQL backup tools shared by the CLI and the background worker.
//! Keep the database URL and subprocess diagnostics out of logs and job records.
use anyhow::{bail, ensure, Context, Result};
use chrono::Utc;
use percent_encoding::percent_decode_str;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use url::Url;
use uuid::Uuid;

pub struct Backup {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub dump_method: &'static str,
    pub verify_method: &'static str,
}

// No Debug implementation. The libpq environment can include a password.
struct Target {
    database: String,
    env: BTreeMap<&'static str, String>,
    local_compose: bool,
}

fn decode(value: &str) -> Result<String> {
    Ok(percent_decode_str(value)
        .decode_utf8()
        .context("invalid PostgreSQL URL encoding")?
        .into_owned())
}

impl Target {
    fn parse(database_url: &str, deployment: &str) -> Result<Self> {
        let url = Url::parse(database_url).context("invalid DATABASE_URL")?;
        ensure!(
            matches!(url.scheme(), "postgres" | "postgresql") && url.fragment().is_none(),
            "DATABASE_URL must be a PostgreSQL URL"
        );
        let local_compose = deployment == "development"
            && url.host_str() == Some("127.0.0.1")
            && url.port() == Some(5432)
            && url.username() == "tjarvis"
            && url.path() == "/tjarvis"
            && url.query().is_none();
        let host = url.host_str().unwrap_or_default();
        let mut env = BTreeMap::from([
            (
                "PGHOST",
                decode(host.trim_start_matches('[').trim_end_matches(']'))?,
            ),
            ("PGPORT", url.port().unwrap_or(5432).to_string()),
            ("PGUSER", decode(url.username())?),
            ("PGDATABASE", decode(url.path().trim_start_matches('/'))?),
        ]);
        if let Some(password) = url.password() {
            env.insert("PGPASSWORD", decode(password)?);
        }
        // SQLx accepts query parameters that override the authority, notably
        // host=/path/to/socket. Never silently fall back to another endpoint.
        for (key, value) in url.query_pairs() {
            let name = match key.as_ref() {
                "host" | "hostaddr" => "PGHOST",
                "port" => "PGPORT",
                "user" => "PGUSER",
                "password" => "PGPASSWORD",
                "dbname" => "PGDATABASE",
                "sslmode" | "ssl-mode" => "PGSSLMODE",
                "sslrootcert" | "ssl-root-cert" | "ssl-ca" => "PGSSLROOTCERT",
                "sslcert" | "ssl-cert" => "PGSSLCERT",
                "sslkey" | "ssl-key" => "PGSSLKEY",
                "application_name" => "PGAPPNAME",
                "options" => "PGOPTIONS",
                "statement-cache-capacity" => continue,
                _ => bail!("unsupported DATABASE_URL option for PostgreSQL backup tools"),
            };
            env.insert(name, value.into_owned());
        }
        let database = env.remove("PGDATABASE").unwrap_or_default();
        // libpq also accepts a connection string in --dbname. Only pass a
        // literal database name, so it cannot override the validated target.
        ensure!(
            !database.is_empty() && !database.contains(['=', '/', '\0']),
            "backup tools require a literal database name"
        );
        ensure!(
            !env["PGHOST"].is_empty()
                && !env["PGHOST"].contains(',')
                && !env["PGUSER"].is_empty()
                && env["PGPORT"].parse::<u16>().is_ok_and(|port| port > 0),
            "backup tools require one PostgreSQL host or socket, port and username"
        );
        Ok(Self {
            database,
            env,
            local_compose,
        })
    }

    fn configure(&self, command: &mut Command) {
        command
            .envs(&self.env)
            .env("PGCONNECT_TIMEOUT", "10")
            .args(["--no-password", "--dbname", &self.database]);
    }
}

fn tool(program: &str) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
}

fn local_docker() -> Command {
    let mut docker = tool("docker");
    docker.arg("--host=unix:///var/run/docker.sock");
    docker
}

// A matching container name alone is insufficient. Verify the published
// endpoint and Compose labels, then pin the ID for the actual command.
fn compose_exec() -> Result<Command> {
    ensure!(
        ["DOCKER_HOST", "DOCKER_CONTEXT", "COMPOSE_PROJECT_NAME"]
            .iter()
            .all(|key| std::env::var_os(key).is_none()),
        "Docker overrides prevent automatic local Compose fallback"
    );
    let inspection = local_docker()
        .args([
            "inspect",
            "--format",
            concat!(
                "{{.Id}} {{index .Config.Labels \"com.docker.compose.project\"}} ",
                "{{index .Config.Labels \"com.docker.compose.service\"}} ",
                "{{range (index .NetworkSettings.Ports \"5432/tcp\")}}{{.HostIp}}:{{.HostPort}} {{end}}"
            ),
            "tjarvis-v3-postgres-1",
        ])
        .stdout(Stdio::piped())
        .output()
        .context("failed to inspect local Compose PostgreSQL")?;
    ensure!(
        inspection.status.success(),
        "local Compose PostgreSQL lookup failed"
    );
    let result = String::from_utf8_lossy(&inspection.stdout);
    let mut docker = local_docker();
    docker.args(["exec", "-i", compose_container_id(&result)?]);
    Ok(docker)
}

fn compose_container_id(result: &str) -> Result<&str> {
    let fields = result.split_whitespace().collect::<Vec<_>>();
    ensure!(
        fields.len() == 4
            && fields[0].len() == 64
            && fields[0].bytes().all(|b| b.is_ascii_hexdigit())
            && fields[1..] == ["tjarvis-v3", "postgres", "127.0.0.1:5432"],
        "could not confirm the local Compose PostgreSQL endpoint"
    );
    Ok(fields[0])
}

fn run(
    program: &'static str,
    args: &[&str],
    target: Option<&Target>,
    allow_compose: bool,
    input: Option<&File>,
    output: Option<&File>,
) -> Result<&'static str> {
    let invoke = |mut command: Command| -> io::Result<_> {
        if let Some(file) = input {
            command.stdin(file.try_clone()?);
        }
        if let Some(file) = output {
            command.stdout(file.try_clone()?);
        }
        command.args(args).status()
    };
    let mut command = tool(program);
    if let Some(target) = target {
        target.configure(&mut command);
    }
    let (method, status) = match invoke(command) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && allow_compose => {
            let mut docker = compose_exec()?;
            docker.arg(program);
            if target.is_some() {
                docker.args(["--no-password", "-U", "tjarvis", "-d", "tjarvis"]);
            }
            (
                "docker",
                invoke(docker).context("failed to start local Compose backup tool")?,
            )
        }
        result => (
            program,
            result.with_context(|| format!("failed to start {program}"))?,
        ),
    };
    ensure!(status.success(), "{program} failed with status {status}");
    Ok(method)
}

fn open_dump(path: &Path) -> Result<File> {
    ensure!(path.is_file(), "backup path must identify a regular file");
    File::open(path).context("failed to open backup file")
}

fn check_archive(file: &File, allow_compose: bool) -> Result<&'static str> {
    // Decode all data into discarded SQL output without connecting to a database.
    // A catalog listing alone can succeed for an archive with truncated data.
    run(
        "pg_restore",
        &["--format=custom", "--file=-"],
        None,
        allow_compose,
        Some(file),
        None,
    )
}

pub fn verify(path: &Path) -> Result<()> {
    check_archive(&open_dump(path)?, false)?;
    Ok(())
}

pub fn verify_local(path: &Path, database_url: &str, deployment: &str) -> Result<()> {
    let fallback = Target::parse(database_url, deployment).is_ok_and(|t| t.local_compose);
    check_archive(&open_dump(path)?, fallback)?;
    Ok(())
}

pub fn create(dir: &Path, database_url: &str, deployment: &str) -> Result<Backup> {
    let target = Target::parse(database_url, deployment)?;
    publish(dir, |file| {
        let dump = run(
            "pg_dump",
            &["--format=custom", "--no-owner", "--no-privileges"],
            Some(&target),
            target.local_compose,
            None,
            Some(file),
        )?;
        file.rewind()?;
        let check = check_archive(file, target.local_compose)?;
        Ok((dump, check))
    })
}

fn publish(
    dir: &Path,
    write_and_check: impl FnOnce(&mut File) -> Result<(&'static str, &'static str)>,
) -> Result<Backup> {
    let mut directories = fs::DirBuilder::new();
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        directories.mode(0o700);
        options.mode(0o600);
    }
    directories
        .recursive(true)
        .create(dir)
        .context("failed to create backup directory")?;
    let id = Uuid::new_v4().simple();
    let stage = dir.join(format!(".staging-{id}"));
    directories
        .recursive(false)
        .create(&stage)
        .context("failed to stage backup")?;
    let pending = stage.join("archive");
    let result = (|| {
        let mut file = options
            .read(true)
            .write(true)
            .create_new(true)
            .open(&pending)?;
        let (dump_method, verify_method) = write_and_check(&mut file)?;
        let size_bytes = file.metadata()?.len();
        ensure!(size_bytes > 0, "PostgreSQL produced an empty backup");
        file.sync_all()?;
        drop(file);
        let stamp = Utc::now().format("%Y%m%d%H%M%S");
        let path = dir.join(format!("tjarvis-v3-{stamp}-{id}.dump"));
        // A same-filesystem hard link publishes the verified file atomically
        // and cannot replace an existing backup, even under concurrent writes.
        fs::hard_link(&pending, &path).context("failed to publish verified backup")?;
        Ok(Backup {
            path,
            size_bytes,
            dump_method,
            verify_method,
        })
    })();
    let _ = fs::remove_file(pending);
    let _ = fs::remove_dir(stage);
    result
}

pub fn restore(
    path: &Path,
    database_url: &str,
    deployment: &str,
    confirm_database: &str,
) -> Result<()> {
    ensure!(
        matches!(deployment, "development" | "test"),
        "backup restore requires an explicit development or test environment"
    );
    let target = Target::parse(database_url, deployment)?;
    ensure!(
        confirm_database == target.database,
        "restore database confirmation does not match"
    );
    let mut file = open_dump(path)?;
    check_archive(&file, false)?;
    file.rewind()?;
    run(
        "pg_restore",
        &[
            "--format=custom",
            "--clean",
            "--if-exists",
            "--no-owner",
            "--no-privileges",
            "--single-transaction",
            "--exit-on-error",
        ],
        Some(&target),
        false,
        Some(&file),
        None,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const COMPOSE: &str = "postgresql://tjarvis@127.0.0.1:5432/tjarvis";

    #[test]
    fn database_options_go_to_libpq_without_credentials_in_arguments() -> Result<()> {
        let url = format!(
            "postgresql://user%2Bfixture:{}@localhost:5433/fixture%2Ddb?host=%2Ffixture&sslmode=require",
            "fixture%2B%40%25"
        );
        let target = Target::parse(&url, "test")?;
        assert_eq!(target.database, "fixture-db");
        assert_eq!(target.env["PGHOST"], "/fixture");
        assert_eq!(target.env["PGPORT"], "5433");
        assert_eq!(target.env["PGUSER"], "user+fixture");
        assert_eq!(target.env["PGPASSWORD"], "fixture+@%");
        assert_eq!(target.env["PGSSLMODE"], "require");
        let mut command = tool("pg_dump");
        target.configure(&mut command);
        assert!(command
            .get_args()
            .eq(["--no-password", "--dbname", "fixture-db"]));
        Ok(())
    }

    #[test]
    fn docker_fallback_only_matches_the_documented_local_development_endpoint() -> Result<()> {
        assert!(Target::parse(COMPOSE, "development")?.local_compose);
        assert!(!Target::parse(COMPOSE, "production")?.local_compose);
        for url in [
            "postgresql://tjarvis@127.0.0.1:5432/tjarvis?host=/fixture",
            "postgresql://tjarvis@127.0.0.1:5432/tjarvis?sslmode=require",
            "postgresql://tjarvis@127.0.0.1:5433/tjarvis",
            "postgresql://tjarvis@127.0.0.1:5432/other",
            "postgresql://tjarvis@postgres:5432/tjarvis",
            "postgresql://other@127.0.0.1:5432/tjarvis",
        ] {
            assert!(!Target::parse(url, "development")?.local_compose);
        }
        for invalid in [
            "https://example.invalid/",
            "postgresql://localhost/fixture",
            "postgresql://fixture@localhost/host%3Dother",
            "postgresql://fixture@localhost/fixture?service=other",
        ] {
            assert!(Target::parse(invalid, "development").is_err());
        }
        Ok(())
    }

    #[test]
    fn compose_fallback_requires_its_labels_and_one_exact_loopback_port() -> Result<()> {
        let id = "a".repeat(64);
        let valid = format!("{id} tjarvis-v3 postgres 127.0.0.1:5432\n");
        assert_eq!(compose_container_id(&valid)?, id);
        for invalid in [
            valid.replace("tjarvis-v3", "other"),
            valid.replace("postgres", "other"),
            valid.replace("127.0.0.1", "0.0.0.0"),
            valid.replace("5432", "5433"),
            format!("{valid}127.0.0.1:5433"),
            String::new(),
        ] {
            assert!(compose_container_id(&invalid).is_err());
        }
        Ok(())
    }

    #[test]
    fn restore_rejects_untrusted_targets_before_opening_the_file() {
        for deployment in ["", "prod", "Production", "production", "unknown"] {
            let error = restore(Path::new(""), COMPOSE, deployment, "tjarvis").unwrap_err();
            assert!(error.to_string().contains("development or test"));
        }
        let mismatch = restore(Path::new(""), COMPOSE, "test", "different").unwrap_err();
        assert!(mismatch.to_string().contains("confirmation"));
    }

    #[test]
    fn publication_never_replaces_or_exposes_unverified_files() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("v3-publish-{}", Uuid::new_v4()));
        let write_fixture = |file: &mut File| {
            file.write_all(b"synthetic")?;
            Ok(("fixture", "fixture"))
        };
        let first = publish(&dir, write_fixture)?;
        let second = publish(&dir, write_fixture)?;
        assert_ne!(first.path, second.path);
        assert_eq!(first.size_bytes, 9);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(first.path.metadata()?.permissions().mode() & 0o777, 0o600);
        }
        let failure = publish(&dir, |file| {
            file.write_all(b"partial")?;
            let listed = fs::read_dir(&dir)?
                .flatten()
                .filter(|entry| entry.path().is_file())
                .count();
            assert_eq!(listed, 2);
            bail!("simulated verification failure");
        });
        assert!(failure.is_err());
        assert!(publish(&dir, |_| Ok(("empty", "empty"))).is_err());
        assert_eq!(fs::read_dir(&dir)?.count(), 2);
        fs::remove_file(first.path)?;
        fs::remove_file(second.path)?;
        fs::remove_dir(dir)?;
        Ok(())
    }
}
