"""Verify the daemon context with a synthetic, local-only BuildKit export."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


class DockerContext(unittest.TestCase):
    def test_daemon_build(self):
        builder = (ROOT / "deploy/Dockerfile").read_text().split("\nFROM ", 1)[0]
        self.assertEqual([line for line in builder.splitlines() if line.startswith("COPY ")], [
            "COPY Cargo.toml Cargo.lock ./",
            "COPY crates/ crates/",
            "COPY migrations/ migrations/",
        ])
        self.assertIn("RUN cargo build --locked --release --bin tjarvisd", builder.splitlines())

    def test_context_allowlist(self):
        # Reproduce the input names only. Never send the checkout to Docker.
        self.assertFalse((ROOT / "deploy/Dockerfile.dockerignore").exists(),
                         "A Dockerfile-specific ignore file would override the tested root rules")
        expected = {"Cargo.toml", "Cargo.lock", "crates/tjarvisd/src/nested/module.rs"}
        for pattern in ("crates/*/Cargo.toml", "crates/*/src/**/*.rs", "migrations/*.sql"):
            names = {file.relative_to(ROOT).as_posix() for file in ROOT.glob(pattern)}
            self.assertTrue(names, pattern)
            expected.update(names)
        excluded = {
            ".env", ".git/config", ".cargo/config.toml", "target/release/tjarvisd",
            "backups/example.dump", "docs/report.md", "apps/admin/.env.local",
            "deploy/docker-compose.yml", "crates/tjarvisd/.env", "crates/tjarvisd/src/key.pem",
            "crates/tjarvis_web/examples/isolated_dashboard.rs", "crates/unrelated/src/lib.rs",
            "migrations/backup.sql", "migrations/archive/001_old.sql",
        }
        with tempfile.TemporaryDirectory(prefix="v3-context-") as temp:
            context, output = Path(temp) / "context", Path(temp) / "output"
            for name in expected | excluded:
                path = context / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("synthetic\n")
            (context / ".dockerignore").write_bytes((ROOT / ".dockerignore").read_bytes())
            (context / "deploy/Dockerfile").write_text("FROM scratch\nCOPY . /\n")
            env = os.environ.copy()
            for key in ("DOCKER_HOST", "DOCKER_CONTEXT", "DOCKER_TLS", "DOCKER_TLS_VERIFY",
                        "DOCKER_CERT_PATH", "BUILDX_BUILDER"):
                env.pop(key, None)
            env["DOCKER_BUILDKIT"] = "1"
            env["BUILDX_GIT_INFO"] = "false"  # The synthetic .git directory is a canary.
            subprocess.run([
                "docker", "--host=unix:///var/run/docker.sock", "build", "--builder=default",
                "--network=none",
                "--pull=false", "--output", f"type=local,dest={output}", "-f", "deploy/Dockerfile", ".",
            ], cwd=context, env=env, check=True, timeout=60)
            actual = {file.relative_to(output).as_posix() for file in output.rglob("*") if file.is_file()}
            self.assertEqual(actual, expected)


if __name__ == "__main__":
    unittest.main()
