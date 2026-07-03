# Operations Runbook

## SSH

```bash
ssh terry@100.72.197.69
cd /home/terry/tjarvis-v3-rust
```

## Health

```bash
curl -fsS http://100.72.197.69:8787/ready
curl -fsS http://100.72.197.69:8787/health
```

## Build

```bash
cd /home/terry/tjarvis-v3-rust
/home/terry/.cargo/bin/cargo fmt --all
/home/terry/.cargo/bin/cargo check -p tjarvisd
/home/terry/.cargo/bin/cargo build -p tjarvisd
```

Broader gates when time allows:

```bash
/home/terry/.cargo/bin/cargo check --workspace
/home/terry/.cargo/bin/cargo clippy --workspace --all-targets -- -D warnings
/home/terry/.cargo/bin/cargo test --workspace
```

## Restart Daemon

```bash
cd /home/terry/tjarvis-v3-rust
old_pid=$(pgrep -x tjarvisd || true)
if [ -n "$old_pid" ]; then
  kill $old_pid
  sleep 1
fi
set -a
. ./.env >/dev/null 2>&1
set +a
nohup ./target/debug/tjarvisd > /tmp/tjarvisd.log 2>&1 &
sleep 2
curl -fsS http://100.72.197.69:8787/ready
pgrep -x tjarvisd -a
```

## Live-Smoke Control

Status:

```bash
scripts/live-smoke-control.sh status
```

Arm live smoke only when intentionally testing:

```bash
scripts/live-smoke-control.sh arm --confirm LIVE_TJARVIS_V3
```

Disarm back to dry-run:

```bash
scripts/live-smoke-control.sh disarm
```

Note: as of this handover the host `.env` reports `TJARVIS_WRITE_MODE=live`. Still check `/api/status`, Doctor, guild runtime state, and active webhooks before sending anything real.

## Discord Cache

```bash
cd /home/terry/tjarvis-v3-rust
cargo run -p tjarvisctl -- discord live-smoke-preflight
cargo run -p tjarvisctl -- discord guilds
cargo run -p tjarvisctl -- discord channels sync --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels list --guild 1521789484956516402
cargo run -p tjarvisctl -- discord channels doctor --guild 1521789484956516402
```

## Source Clean Scan

Use this encoded scan to avoid typing the old label into new docs or UI:

```bash
needle=$(printf '\143\157\144\145\170')
find crates README.md scripts migrations Cargo.toml .env.example deploy docs -type f -print0 2>/dev/null \
  | xargs -0 grep -InFi "$needle" >/tmp/tjarvis-old-label-scan.txt || true
wc -l < /tmp/tjarvis-old-label-scan.txt
```

Expected result for current source:

```text
0
```

