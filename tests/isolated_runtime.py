"""Exercise the compiled V3 CLI and daemon using a new isolated PostgreSQL.

Requires local Docker, the postgres:18-alpine image, pg_dump and pg_restore 18.
No application .env, existing database, Discord credentials or network needed.
"""

import argparse
import concurrent.futures
import contextlib
import http.client
import json
import os
from pathlib import Path
import re
import secrets
import socket
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote
import uuid


ROOT = Path(__file__).resolve().parents[1]
SOURCE = "tjarvis_fixture"
RESTORE = "tjarvis_restore_fixture"
GUILD = "100000000000000001"


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def until(probe, description, timeout=60):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if probe():
            return
        time.sleep(0.25)
    raise RuntimeError(f"Timed out waiting for {description}")


@contextlib.contextmanager
def postgres(work, env, tls=False):
    socket_dir = work / "pg"
    require("," not in str(socket_dir) and len(os.fsencode(socket_dir / ".s.PGSQL.5432")) < 108,
            "Choose a shorter local TMPDIR without commas for the PostgreSQL Unix socket")
    socket_dir.mkdir()
    # The host parent is private. Only the isolated postgres user needs access
    # to this socket directory, mounted separately inside its container.
    socket_dir.chmod(0o1777)
    docker = ["docker", "--host=unix:///var/run/docker.sock"]
    server = ["postgres:18-alpine", "-c", "listen_addresses="]
    if tls:
        from support.postgres_tls import tls_server

        server = tls_server(work, env)
    container = subprocess.check_output([
        *docker, "run", "--detach", "--pull=never", "--rm", "--network=none",
        "--tmpfs", "/var/lib/postgresql:rw,size=512m",
        "--mount", f"type=bind,source={socket_dir},target=/fixture",
        "--env", "POSTGRES_HOST_AUTH_METHOD=trust", "--env", f"POSTGRES_DB={SOURCE}",
        *server,
        "-c", "unix_socket_directories=/var/run/postgresql,/fixture",
    ], text=True, env=env, cwd=work).strip()
    require(re.fullmatch(r"[a-f0-9]{64}", container), "Unexpected container ID")

    def sql(query, database=SOURCE, check=True):
        result = subprocess.run([
            *docker, "exec", container, "psql", "-XAt", "-U", "postgres", "-d", database,
            "-v", "ON_ERROR_STOP=1", "-c", query,
        ], capture_output=True, text=True, env=env, cwd=work, check=check, timeout=20)
        return result.stdout.strip()

    def ready():
        if not (socket_dir / ".s.PGSQL.5432").is_socket():
            return False
        # The image starts a temporary server during initialization. Wait
        # for the final server to replace the entrypoint before migrating.
        pid_one = subprocess.run([*docker, "exec", container, "cat", "/proc/1/comm"],
                                 capture_output=True, text=True, env=env, cwd=work, timeout=10)
        return pid_one.stdout.strip() == "postgres" and sql(
            "select current_database() where inet_server_addr() is null", check=False
        ) == SOURCE

    try:
        until(ready, "the new PostgreSQL socket")
        # Use an explicitly synthetic value on the trust-only connection so
        # SQLx and libpq have no need to consult a user's password file.
        host = quote(str(socket_dir), safe="/")
        url = f"postgresql://postgres:fixture@localhost:5432/{SOURCE}?host={host}"
        yield sql, url, [*docker, "exec", "-i", container]
    finally:
        subprocess.run([*docker, "stop", "--time=5", container], cwd=work,
                       env=env, check=True, stdout=subprocess.DEVNULL)


def cli_smoke(binaries, work, env, sql):
    def cli(*args, override=None, success=True):
        child_env = {**env, **(override or {})}
        result = subprocess.run([binaries / "tjarvisctl", *args], env=child_env,
                                cwd=work, capture_output=True, text=True, timeout=60)
        require((result.returncode == 0) == success,
                f"Unexpected result for {' '.join(args[:2])} ({result.returncode})")
        return result.stdout

    cli("db", "migrate")
    cli("db", "check")
    migrations = int(sql("select count(*) from _sqlx_migrations where success"))
    require(migrations == len(list((ROOT / "migrations").glob("*.sql"))), "Migration count")
    print(f"CLI applied and checked {migrations} migrations", flush=True)
    sql(f"insert into guilds (guild_id, name, is_allowed) values ('{GUILD}','Example guild',true)")

    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
        list(executor.map(lambda _: cli("backup", "create"), range(2)))
    directory = Path(env["TJARVIS_BACKUP_DIR"])
    archives = list(directory.glob("*.dump"))
    require(len(archives) == 2 and len(list(directory.iterdir())) == 2,
            "Concurrent archives collided or left staging files")
    listing = cli("backup", "list")
    for archive in archives:
        require(archive.name in listing and archive.stat().st_mode & 0o077 == 0, "Archive visibility")
        cli("backup", "verify", "--file", archive)
    partial = work / "truncated.dump"
    contents = archives[0].read_bytes()
    partial.write_bytes(contents[:len(contents) // 2])
    cli("backup", "verify", "--file", partial, success=False)
    require(not (work / "-").exists(), "Archive verification wrote SQL to disk")
    bad_socket = env["DATABASE_URL"].replace("?host=", "?host=/nonexistent")
    cli("backup", "create", override={"DATABASE_URL": bad_socket}, success=False)
    require(set(directory.iterdir()) == set(archives), "Failed backup became visible")

    # Only ever restore into a separate, newly created database on the same
    # isolated socket. A rejected request must leave the destination empty.
    sql(f"create database {RESTORE}")
    destination = env["DATABASE_URL"].replace(f"/{SOURCE}?", f"/{RESTORE}?")
    args = ["backup", "restore", "--file", archives[0], "--confirm-database"]
    for deployment, confirmation in [("production", RESTORE), ("test", SOURCE), ("", RESTORE)]:
        cli(*args, confirmation, override={"DATABASE_URL": destination, "TJARVIS_ENV": deployment},
            success=False)
    require(sql("select to_regclass('public.guilds') is null", RESTORE) == "t", "Restore guard")
    cli(*args, RESTORE, override={"DATABASE_URL": destination})
    require(sql("select guild_id from guilds", RESTORE) == GUILD, "Restored fixture guild")
    print("CLI verified two concurrent archives and restored synthetic data to a separate database", flush=True)

    # Queue into the disposable database, well beyond the daemon smoke test.
    schedule = ["jobs", "schedule-announcement", "--guild-id", GUILD, "--channel-id",
                "500000000000000001", "--content", "Fixture", "--scheduled-for", "2099-07-01T12:00:00Z"]
    require("dry_run=true" in cli(*schedule), "Default Test mode missing in CLI output")
    # No worker is running. Enable both fixture switches only for two CLI
    # commands so the explicit flag has a measurable effect.
    sql(f"insert into settings (guild_id,setting_key,value) values "
        f"('{GUILD}','runtime.write_mode',jsonb_build_object('write_mode','live'))")
    live_cli = {"TJARVIS_WRITE_MODE": "live"}
    require("dry_run=false" in cli(*schedule, override=live_cli), "CLI ignored the effective mode")
    require("dry_run=true" in cli(*schedule, "--dry-run", override=live_cli), "CLI ignored --dry-run")
    sql(f"update settings set value=jsonb_build_object('write_mode','dry_run') "
        f"where guild_id='{GUILD}' and setting_key='runtime.write_mode'")
    require(sql("select count(*) from jobs where job_kind='scheduled.announcement.dispatch' "
                "and payload->'dry_run'='true'::jsonb and status='queued'") == "2",
            "Scheduled Test intent missing in storage")
    require(sql("select count(*) from jobs where job_kind='scheduled.announcement.dispatch' "
                "and payload->'dry_run'='false'::jsonb and status='queued'") == "1",
            "Live-capable fixture job missing in storage")
    print("CLI preserved implicit and explicit Test mode on queued announcements", flush=True)


def daemon_smoke(binaries, work, env, sql):
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    admin_key = secrets.token_urlsafe(32)
    daemon_env = {
        **env, "TJARVIS_BIND_ADDR": f"127.0.0.1:{port}", "TJARVIS_ADMIN_MODE": "tailscale_only",
        "TJARVIS_ADMIN_SHARED_SECRET": admin_key, "LIBRETRANSLATE_URL": "http://127.0.0.1:1",
    }
    daemon = subprocess.Popen([binaries / "tjarvisd"], cwd=work, env=daemon_env,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def request(path, body=None, auth=False, expected=200):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
        headers = {"content-type": "application/json"}
        if auth:
            headers["x-tjarvis-admin-secret"] = admin_key
        try:
            connection.request("GET" if body is None else "POST", path,
                               None if body is None else json.dumps(body), headers)
            response = connection.getresponse()
            require(response.status == expected, f"{path} returned {response.status}, expected {expected}")
            return json.loads(response.read())
        finally:
            connection.close()

    def ready():
        require(daemon.poll() is None, "Isolated daemon stopped before readiness")
        try:
            return request("/ready")["database_ready"]
        except ConnectionRefusedError:
            return False

    try:
        until(ready, "V3 readiness")
        request("/health")
        status = request("/api/status")
        require(not status["discord_configured"] and status["write_mode"] == "test_mode", "Daemon mode")
        direct = "/api/admin/write-mode"
        mode = {"guild_id": GUILD, "write_mode": "live"}
        request(direct, mode, expected=401)
        request(direct, mode, auth=True, expected=409)
        mode["write_mode"] = "dry_run"
        require(not request(direct, mode, auth=True)["liveReady"], "Test mode did not persist")
        job = request("/api/backups", {}, auth=True, expected=202)["job"]
        job_id = uuid.UUID(job["id"])
        until(lambda: sql(f"select status from jobs where id='{job_id}'") == "succeeded",
              "the daemon backup worker")
        items = request("/api/backups")["backups"]
        require(len(items) == 3, "Worker did not publish exactly one new archive")
        for item in items:
            data = request("/api/backups/verify", {"file": item["filename"]}, auth=True)
            require(data["verified"], "Worker backup failed verification")
        request("/api/backups/verify", {"file": "../truncated.dump"}, auth=True, expected=400)
        print("Daemon readiness, write gates, durable worker and archive verification passed", flush=True)
    finally:
        daemon.terminate()
        try:
            daemon.wait(timeout=10)
        except subprocess.TimeoutExpired:
            daemon.kill()
            daemon.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=ROOT / "target" / "debug")
    parser.add_argument("--workspace-tests", action="store_true",
                        help="Also run the offline Rust suite including the opt-in PostgreSQL tests.")
    parser.add_argument("--postgres-tls", action="store_true",
                        help="Also test verify-full with a disposable OpenSSL 3 CA and loopback relay.")
    parser.add_argument("--dashboard", action="store_true",
                        help="Run the built Next dashboard with the isolated Rust fixture and Chromium.")
    args = parser.parse_args()
    binaries = args.bin_dir.resolve()
    for name in ["tjarvisctl", "tjarvisd"]:
        require((binaries / name).is_file(), "Build the locked Rust binaries before running this test")
    if args.dashboard:
        from support.dashboard import dashboard_smoke

        require((binaries / "examples" / "isolated_dashboard").is_file(),
                "Build the isolated_dashboard example before running the browser test")
    with tempfile.TemporaryDirectory(prefix="v3-test-") as directory:
        work = Path(directory)
        (work / ".env").touch()  # Stop dotenv lookup before it reaches parent directories.
        clean = {"HOME": directory, "PATH": os.environ["PATH"], "TMPDIR": directory}
        for name in ["pg_dump", "pg_restore"]:
            version = subprocess.check_output([name, "--version"], text=True, env=clean, cwd=work)
            require(re.search(r"\b18\.", version), f"Use PostgreSQL 18 {name} for this test")
        with postgres(work, clean, args.postgres_tls) as (sql, url, container_exec):
            env = {**clean, "TJARVIS_ENV": "test", "DATABASE_URL": url,
                   "TJARVIS_WRITE_MODE": "dry_run", "TJARVIS_BACKUP_DIR": str(work / "backups")}
            cli_smoke(binaries, work, env, sql)
            if args.postgres_tls:
                from support.postgres_tls import tls_smoke

                tls_smoke(binaries, work, clean, sql, container_exec, SOURCE, GUILD)
            daemon_smoke(binaries, work, env, sql)
            if args.dashboard:
                dashboard_smoke(binaries, work, clean, url)
            if args.workspace_tests or args.dashboard:
                test_env = {**clean, "TJARVIS_TEST_DATABASE_URL": url}
                for key in ["CARGO_HOME", "RUSTUP_HOME", "CARGO_TARGET_DIR", "CARGO_BUILD_JOBS",
                            "CARGO_PROFILE_TEST_DEBUG", "CARGO_PROFILE_DEV_DEBUG", "CARGO_INCREMENTAL"]:
                    if key in os.environ:
                        test_env[key] = os.environ[key]
                test_env.setdefault("CARGO_HOME", str(Path.home() / ".cargo"))
                test_env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
                # Only the Rust test harness can issue a synthetic member
                # session. Keep the ordinary workspace suite browser-free.
                if args.dashboard:
                    test_env["TJARVIS_TEST_DASHBOARD"] = "1"
                    # Reuse the runner's virtual environment and installed browsers
                    # while the child keeps an empty home and no application config.
                    test_env["PATH"] = str(Path(sys.executable).parent) + os.pathsep + clean["PATH"]
                    cache_dir = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
                    test_env["PLAYWRIGHT_BROWSERS_PATH"] = os.environ.get(
                        "PLAYWRIGHT_BROWSERS_PATH", str(cache_dir / "ms-playwright"))
                if args.workspace_tests:
                    suite = ["--workspace", "--", "--include-ignored"]
                else:
                    suite = ["-p", "tjarvis_web", "--lib", "--", "--ignored", "--exact",
                             "tests::guild_session_bounds_reads_writes_and_rechecks_policy"]
                subprocess.run(["cargo", "test", "--locked", "--offline", *suite],
                               env=test_env, cwd=ROOT, check=True)
                if args.dashboard:
                    # Cargo also exits successfully when a filter matches no tests.
                    require((work / "role-browser.passed").is_file(), "Role browser check did not run")
            require(sql("select count(*) from pg_namespace where nspname like 'fixture_%'") == "0",
                    "A test schema was not cleaned up")


if __name__ == "__main__":
    main()
