"""Opt-in SQLx and libpq hostname checks for the disposable PostgreSQL fixture."""

from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import signal
from socketserver import BaseRequestHandler, TCPServer
import subprocess
from urllib.parse import urlencode


HOST = "db.fixture.invalid"


def tls_server(work, env):
    # The CA key stays outside the container mount, inside the private test directory.
    def issue(name, subject, *options):
        subprocess.run([
            "openssl", "req", "-x509", "-newkey", "rsa:2048", "-noenc", "-days", "1",
            "-subj", f"/CN={subject}", "-keyout", f"{name}.key", "-out", f"{name}.crt",
            *options,
        ], env=env, cwd=work, capture_output=True, check=True, timeout=30)

    issue("ca", "Fixture CA", "-addext", "basicConstraints=critical,CA:TRUE")
    issue("pg/server", HOST, "-CA", "ca.crt", "-CAkey", "ca.key",
          "-addext", "basicConstraints=critical,CA:FALSE", "-addext", f"subjectAltName=DNS:{HOST}")
    (work / "pg" / "pg_hba.conf").write_text(
        "local all postgres trust\nhostssl all postgres 127.0.0.1/32 trust\n"
    )
    # Install a postgres-owned copy only on the container's tmpfs.
    return [
        "--entrypoint", "sh", "postgres:18-alpine", "-ec",
        'install -m 600 -o postgres /fixture/server.key /fixture/server.crt '
        '/fixture/pg_hba.conf /var/lib/postgresql/\n'
        'exec docker-entrypoint.sh postgres "$@"', "fixture",
        "-c", "listen_addresses=127.0.0.1", "-c", "hba_file=/var/lib/postgresql/pg_hba.conf",
        "-c", "ssl=on", "-c", "ssl_cert_file=/var/lib/postgresql/server.crt",
        "-c", "ssl_key_file=/var/lib/postgresql/server.key",
    ]


@contextmanager
def loopback(work, env, container_exec):
    # Both endpoints stay on loopback. Docker carries the opaque byte stream
    # across network namespaces with no exposed container port.
    class Relay(BaseRequestHandler):
        def handle(self):
            self.server.connections += 1
            result = subprocess.run([*container_exec, "nc", "127.0.0.1", "5432"],
                                    stdin=self.request, stdout=self.request, env=env, cwd=work,
                                    timeout=30)
            # A client can close before the final TLS shutdown bytes are relayed.
            # Each client result and the database effects are checked separately.
            if result.returncode != -signal.SIGPIPE:
                result.check_returncode()

    class Server(TCPServer):
        connections = 0

        def handle_error(self, request, client_address):
            raise  # Propagate relay errors through the future to the test runner.

    with Server(("127.0.0.1", 0), Relay) as server, ThreadPoolExecutor(max_workers=1) as pool:
        serving = pool.submit(server.serve_forever, 0.05)
        try:
            yield server
        finally:
            server.shutdown()
            serving.result()


def tls_smoke(binaries, work, env, sql, container_exec, source, guild):
    with loopback(work, env, container_exec) as server:
        port = server.server_address[1]
        for order in ("host-first", "hostaddr-first"):
            directory = work / order
            target = "tls_restore_" + order.replace("-", "_")
            sql(f"create database {target}")

            def run(args, database, *, wrong_name=False, ambient_only=False):
                host = "127.0.0.1" if wrong_name or ambient_only else HOST
                params = [("host", host)]
                if not ambient_only:
                    params.append(("hostaddr", "127.0.0.1"))
                if order == "hostaddr-first":
                    params.reverse()
                params.extend([("sslmode", "verify-full"), ("sslrootcert", work / "ca.crt")])
                url = f"postgresql://postgres:fixture@127.0.0.1:{port}/{database}?{urlencode(params)}"
                # Explicit URL port and TLS options must override ambient defaults.
                child = {**env, "DATABASE_URL": url, "TJARVIS_ENV": "test",
                         "TJARVIS_BACKUP_DIR": str(directory), "PGHOSTADDR": "127.0.0.2",
                         "PGPORT": "1", "PGSSLMODE": "disable",
                         "PGSSLROOTCERT": str(work / "unused.crt")}
                start = server.connections
                result = subprocess.run([binaries / "tjarvisctl", *args], cwd=work, env=child,
                                        capture_output=True, text=True, timeout=45)
                connected = server.connections > start
                label = f"{' '.join(args[:2])} ({order})"
                if ambient_only:
                    if connected or not result.returncode or "PGHOSTADDR" not in result.stderr:
                        raise AssertionError(f"{label} did not reject inherited PGHOSTADDR")
                elif wrong_name:
                    expected = {"check": "certificate", "create": "pg_dump failed",
                                "restore": "pg_restore failed"}[args[1]]
                    if not connected or not result.returncode or expected not in result.stderr.lower():
                        raise AssertionError(f"{label} did not fail on the wrong TLS identity")
                elif connected and result.returncode and "certificate" in result.stderr.lower():
                    raise AssertionError(f"{label} rejected the DNS-only fixture certificate")
                elif result.returncode or not connected:
                    raise AssertionError(f"{label} failed to reach the verified TLS endpoint")
                return result.stdout

            check = ["db", "check"]
            create = ["backup", "create"]
            if f"database={source} " not in run(check, source):
                raise AssertionError("SQLx checked the wrong fixture database")
            run(create, source)
            archive, = directory.glob("*.dump")
            restore = ["backup", "restore", "--file", archive, "--confirm-database", target]
            for command, database in [(check, source), (create, source), (restore, target)]:
                run(command, database, wrong_name=True)
                run(command, database, ambient_only=True)
            if list(directory.iterdir()) != [archive] or sql(
                "select to_regclass('public.guilds') is null", target
            ) != "t":
                raise AssertionError("Rejected TLS operation published a backup or restored data")
            run(restore, target)
            if sql("select guild_id from guilds", target) != guild:
                raise AssertionError("TLS restore did not reproduce the fixture guild")
            print(f"CLI verified SQLx, dump and restore TLS and rejected wrong identity and "
                  f"inherited address ({order})", flush=True)
