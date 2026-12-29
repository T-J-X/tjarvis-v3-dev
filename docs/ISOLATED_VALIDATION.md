# Validate V3 in isolation

Run these checks from the root of a clean V3 checkout in a disposable Linux workspace. Leave application environment files, personal accounts, live databases, Discord credentials, webhooks and backup archives out of the checkout. The test fixtures create their own guilds, users, roles, events and audit records.

[Source Validation](../.github/workflows/source-validation.yml) runs the Rust and dashboard jobs separately. Record the PR head from GitHub. Use `git show -s --format='%H %T'` for the tested checkout, which can be a merge commit. Compare trees before attributing results to a candidate.

## Rust and PostgreSQL

Use Rust 1.96.1 for CI parity, rustfmt, Clippy, Python 3, Bash, local Docker on `/var/run/docker.sock` and PostgreSQL 18 clients on `PATH`. Check `rustc --version`, `pg_dump --version` and `pg_restore --version`. Docker must be able to bind-mount the workspace's temporary directory. Choose a short, local `TMPDIR` without commas so the socket fits on Linux.

If the build cache or local image is missing, fetch the public dependencies first.

```sh
cargo fetch --locked
docker --host=unix:///var/run/docker.sock pull postgres:18-alpine
```

Run the checks and build the two binaries used by the runtime test.

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo build --workspace --bins --locked --offline
python3 tests/isolated_runtime.py --bin-dir "${CARGO_TARGET_DIR:-target}/debug" --workspace-tests
```

The runner starts a fresh, network-disabled PostgreSQL container with an in-memory data directory, a private Unix socket and no published ports. It runs the CLI against that socket, applies all checked-in migrations, checks two concurrent backups and rejects a truncated archive and a missing socket. It checks the restore guards before restoring a generated archive into a second empty database inside the same disposable container.

The CLI queues three far-future announcements. The runner compares the Test default with both fixture switches enabled and verifies that an explicit Test flag still wins. It checks the stored intent and disarms the fixture before starting the daemon on an ephemeral loopback port. It checks readiness, rejects unauthenticated and disarmed writes, queues a worker backup and verifies the resulting files through HTTP. The service runs without a Discord token.

`--workspace-tests` adds the full offline Rust suite including the database tests that a normal `cargo test` skips. The runner provides the test-only socket URL. Each opt-in test creates its own schema, runs migrations there and removes the schema on success. A final check looks for leftovers. The wrapper stops its own container and removes its temporary files on exit. A failed test returns a nonzero status.

## PostgreSQL TLS

With OpenSSL 3 available, add `--postgres-tls` to the isolated runner. This option generates a temporary CA and a DNS-only server certificate. PostgreSQL listens only on loopback inside its network-disabled container. A local relay uses Docker exec and the image's `nc` to carry the TLS connection without publishing a container port.

```sh
python3 -B tests/isolated_runtime.py --bin-dir "${CARGO_TARGET_DIR:-target}/debug" --postgres-tls
```

The real CLI checks the source database, creates an archive and restores into a separate fixture for each order of `host` and `hostaddr`. A mismatched identity and an inherited address must fail for all three commands. Rejection must leave the archive set and destination unchanged. The ordinary socket checks still run.

## Translation Mesh provider

V3 keeps LibreTranslate as its default service at `http://libretranslate:5000`. [Compose](../deploy/docker-compose.yml) pins the [official v1.11.0 image](https://hub.docker.com/r/libretranslate/libretranslate/tags?name=v1.11.0) by its multi-platform index. Preserve the shared index so the host can select its native image.

| OCI object | SHA-256 |
| --- | --- |
| v1.11.0 index | `0fc2e45e252c94adb64046e8f21a6635f860bdeceeff1a15283434a7b7f98c30` |
| Linux amd64 | `b8a2fac922e257660b16d23900b8e73c6dd596c007474c4163590e9d3cfe1555` |
| Linux arm64 | `4c287199eb7014f52c609da493952058c6eaaa3426c08ea4e0ea99e77bb3a458` |

[Upstream source](https://github.com/LibreTranslate/LibreTranslate/tree/9ea7a9939fc60d329465ca49f7870123f0cc57d0) is [AGPLv3](https://github.com/LibreTranslate/LibreTranslate/blob/9ea7a9939fc60d329465ca49f7870123f0cc57d0/LICENSE). Keep applicable notices and corresponding source available when conveying the image. If modifying it, account for the network source offer under section 13. Review each language model's license separately before redistribution. The patch ships no models or third-party binaries.

### Disconnected check on each architecture

Use an isolated Linux amd64 host and an isolated Linux arm64 host in turn. Record native architecture, engine version, image index and selected platform digest. Prepare the image and the seven public files in advance. The standard service image does not include the translation models. A clean offline host needs a populated model cache. This check uses temporary storage and leaves the deployed cache and Compose behavior alone.

1. Resolve the image below and verify both the index and platform digest. Use a preloaded local image for the test. Discard any mismatch.
2. In an empty directory called `models`, place only the four [Argos packages](https://github.com/argosopentech/argospm-index/blob/ff90de60728f7c1338ff6b75974e4c89b2442d22/index.json) for English ↔ French 1.9 and English ↔ German 1.3, plus `en.onnx`, `fr.onnx` and `de.onnx` from [MiniSBD](https://github.com/LibreTranslate/MiniSBD/releases/tag/v0.0.1). Use the filenames and SHA-256 values in the [fixture](../tests/support/translation_service.py). Make the read-only files accessible to the image user, UID 1032.
3. Run from the checkout root. The Python fixture runs inside LibreTranslate with only loopback networking. It starts the upstream entrypoint with one worker and no Discord, database or customer data.

```sh
image='libretranslate/libretranslate:v1.11.0@sha256:0fc2e45e252c94adb64046e8f21a6635f860bdeceeff1a15283434a7b7f98c30'
docker image inspect --format '{{.Os}}/{{.Architecture}} {{.RepoDigests}}' "$image"
docker run --rm --pull=never --network=none --read-only --cap-drop=ALL \
  --security-opt=no-new-privileges --tmpfs /tmp:rw,mode=1777 \
  --tmpfs /home/libretranslate:rw,uid=1032,gid=1032,mode=0700,size=1400m \
  --tmpfs /app/db:rw,uid=1032,gid=1032,mode=0700 \
  --mount "type=bind,src=$PWD/models,dst=/tmp/models,readonly" \
  --mount "type=bind,src=$PWD/tests/support/translation_service.py,dst=/tmp/fixture.py,readonly" \
  -e LT_DISABLE_WEB_UI=true -e LT_THREADS=1 -e LT_LOAD_ONLY=en,fr,de \
  -e ARGOS_CHUNK_TYPE=MINISBD -e OMP_NUM_THREADS=1 -e OPENBLAS_NUM_THREADS=1 \
  -e PYTHONDONTWRITEBYTECODE=1 --entrypoint /app/venv/bin/python "$image" /tmp/fixture.py
```

Expect exactly three languages and all six directed pairs, including French ↔ German with English as the available pivot. Verify a glossary override, its absence on a subsequent request, rejection of malformed glossaries and an unsupported target. [Glossaries arrived in 1.10](https://github.com/LibreTranslate/LibreTranslate/releases/tag/v1.10.0). This tests the service capability. The V3 client sends plain text and has no glossary setting.

Run `cargo test --locked --offline -p tjarvis_translation -p tjarvis_web --lib` for loop prevention, HTTP failures, malformed JSON and the 10-second client timeout. The isolated `--workspace-tests` run above also exercises the authenticated preview and all six Test receipts in PostgreSQL against synthetic channels. A group Test plans dry runs without contacting the provider. Keep model correctness and receipt checks separate. Record timeouts and memory on both targets before declaring either host ready.

### Optional future provider

[Google Cloud Translation Basic v2](https://docs.cloud.google.com/translate/docs/reference/rest/v2/translate) would require a dedicated server-side adapter. No alternate provider or failover is enabled. Require explicit customer consent for message transfer, project billing and quotas. Resolve the authorized guild to its customer's secret reference. Prefer a restricted service identity and short-lived OAuth credentials. Never expose or log secrets, token-bearing URLs, or message text. Isolate caches, limits and audit events by tenant and guild. Support rotation and revocation.

The adapter would use [language inventory](https://docs.cloud.google.com/translate/docs/reference/rest/v2/languages) and `POST /language/translate/v2` with `q`, `source`, `target` and `format=text`. Map `data.translations[].translatedText` back to the original inputs. Preserve permission, timeout, loop and dry-run checks. Keep glossary support disabled for Basic. On missing authorization, limits or provider failure, stop and report the error without switching providers or retrying a billed request automatically.

## Packaging checks

```sh
bash -n deploy/systemd/system/install-root-services.sh
python3 -B tests/test_install_root_services.py -v
python3 -B tests/test_docker_context.py -v
```

Never execute the real installer as a test. The suite redirects a copy to two dummy unit files, stubs the installation and service commands, clears the command search path and checks each failure point. Only the two named services may be managed. Earlier successful steps are not rolled back on a later failure.

The Docker check needs a local BuildKit builder. It exports synthetic files from a scratch stage with no network or image pull, then checks the context allowlist and exclusions. These checks leave real service startup and production image execution unverified.

## Next dashboard

Use Node.js 24 and npm. Dependency installation and the existing Next font build require access to public package and font hosts. Run the build before the tests so the route checks use the current production output.

```sh
(
  set -e
  cd apps/admin
  export NEXT_TELEMETRY_DISABLED=1
  npm ci --ignore-scripts --no-audit --no-fund
  npm run check
  npm test
)
```

`npm run check` runs ESLint, stable TypeScript, native preview TypeScript and the production build. `npm test` starts temporary loopback servers for the compiled routes and mock API. It covers cookies, redirects, backend failures and interrupted writes alongside the dashboard data, posting intent, timezone and receipt tests.

The developer-login tests start a fresh Next process for each configuration. With the opt-in missing or disabled, an implicit or production environment, a non-RBAC mode, incomplete credentials, or a missing or different guild, the form must disappear. A direct POST must return 403 without a cookie, redirect, credential echo or upstream request.

## Security Audit

[Security Audit](../.github/workflows/security-audit.yml) runs separately. CI uses stable Rust with `rustsec/audit-check@v2.0.0` and Node 24 with the full npm audit. For local comparison, use a verified `cargo-audit` on `PATH` and the dashboard lockfile. Run each check independently and record the exit status, tool version, RustSec database revision and remaining findings.

```sh
cargo audit
```

```sh
(cd apps/admin && npm audit)
```

An unavailable scanner or registry leaves its gate unverified. Keep the full audit even when an affected dependency is absent from `cargo tree --locked --offline -p tjarvisd --edges normal`.

## Optional browser check

Use the PostgreSQL prerequisites above, a fresh dashboard build, Playwright for Python and either `chromium` on `PATH` or Playwright's installed browser. This extra check runs outside hosted CI. Build the CLI, daemon and example from the repository root.

```sh
cargo build --locked --offline --workspace --bins --example isolated_dashboard
python3 -B tests/isolated_runtime.py --bin-dir "${CARGO_TARGET_DIR:-target}/debug" --dashboard
```

This runs the CLI and daemon checks first. Then a loopback-only Rust example starts the actual Axum router and worker in a new test schema. The compiled Next server uses that backend. Chromium blocks requests outside these two loopback servers. The example supplies a synthetic sign-in form and no Discord token. It is excluded from the daemon image.

The test signs in, verifies the guild boundary, creates a paused source, enables it, imports an event and queues one test announcement to a selected destination. After the worker finishes, it checks the receipt and confirms that the session, source and event indicators each show one current result. It compares launch and workflow scores and the Events metric with Rust, and checks the overview card layout. It also tests audit totals, search, the desktop account menu and mobile logout.

The browser measures all four Events publishing controls and verifies a single visible account menu at nine widths from 320px through 901px, including both sides of the 560px and 900px breakpoints. It checks tab heights and active underlines on desktop and mobile and verifies that the overview actions fit at 320px. For further visual review, test stale tabs, failed saves and session outages against synthetic data.

The Translation Mesh check stores a three-channel group through Rust and edits it while a one-way route has the same source selected. The browser simulates provider health, a missing channel and a channel inventory outage. It uses the real group Test action to refresh the editor, checks that all selectors stay visible while saving is blocked, then replaces one destination and verifies all three saved language assignments through Rust.

The same session opens the built-in Rust console directly. Chromium intercepts eight submitted requests before they can run a second operation. It verifies that event source setup, event announcement, scheduling, reminders, webhook creation, webhook checks, webhook sends and role-panel publishing each carry an explicit Test flag.

`--dashboard` also runs the offline Rust guild-access test. Two isolated browser contexts represent a role member and a developer owner. Rust passes a short-lived synthetic member cookie to the browser helper over stdin. The member can save Test mode and receives 403 on backups. After the owner removes the allowed role, the same cookie gets 401 on reads and writes and the protected page redirects to login. The database must record only the authorized write. Combine `--workspace-tests` and `--dashboard` to include this check in the full suite. The workspace suite alone does not require Chromium.

These checks leave live OAuth, Discord gateway connectivity, Discord sends, production routing and existing backup-volume permissions unverified.
