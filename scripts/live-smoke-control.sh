#!/usr/bin/env bash
set -euo pipefail

PROJECT_ROOT="${TJARVIS_PROJECT_ROOT:-/home/terry/tjarvis-v3-rust}"
CARGO="${TJARVIS_CARGO:-/home/terry/.cargo/bin/cargo}"
GUILD_ID="${TJARVIS_SMOKE_GUILD_ID:-1521789484956516402}"
SOURCE_CHANNEL_ID="${TJARVIS_SMOKE_SOURCE_CHANNEL_ID:-1521789485925531659}"
TARGET_CHANNEL_ID="${TJARVIS_SMOKE_TARGET_CHANNEL_ID:-1521789485925531660}"
WEBHOOK_NAME="${TJARVIS_SMOKE_WEBHOOK_NAME:-TJARVIS V3 Translation}"
LOG_PATH="${TJARVIS_DAEMON_LOG:-/tmp/tjarvisd-v3.log}"
CONFIRM_TEXT="LIVE_TJARVIS_V3"

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<EOF
usage: scripts/live-smoke-control.sh <status|arm|disarm> [--confirm ${CONFIRM_TEXT}]

Controls the host-run TJARVIS V3 Translation Mesh live-smoke switch.

Commands:
  status   Print the guarded live-smoke readiness report.
  arm      Set TJARVIS_WRITE_MODE=live, restart tjarvisd, and create/check the target webhook.
           Requires --confirm ${CONFIRM_TEXT}.
  disarm   Set TJARVIS_WRITE_MODE=dry_run and restart tjarvisd.

Environment overrides:
  TJARVIS_PROJECT_ROOT
  TJARVIS_CARGO
  TJARVIS_SMOKE_GUILD_ID
  TJARVIS_SMOKE_SOURCE_CHANNEL_ID
  TJARVIS_SMOKE_TARGET_CHANNEL_ID
  TJARVIS_SMOKE_WEBHOOK_NAME
  TJARVIS_DAEMON_LOG
EOF
}

assert_project_path() {
  case "$PWD" in
    "$PROJECT_ROOT"|"$PROJECT_ROOT"/*) ;;
    *tjarvis-current*|*tjarvis-local-dev*|*legacy-archive*)
      die "refusing to run from legacy/pre-V3 path: $PWD"
      ;;
    *)
      die "run this from $PROJECT_ROOT"
      ;;
  esac
  [[ -f Cargo.toml ]] || die "Cargo.toml not found; run from the V3 project root"
  [[ -f .env ]] || die ".env not found; run setup first"
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"
}

env_value() {
  local key="$1"
  awk -F= -v key="$key" '
    $1 == key {
      value = substr($0, length(key) + 2)
      gsub(/^[[:space:]]+|[[:space:]]+$/, "", value)
      print value
      exit
    }
  ' .env
}

set_env_value() {
  local key="$1"
  local value="$2"
  local tmp
  local backup
  local found=0

  tmp="$(mktemp .env.live-smoke.XXXXXX)"
  chmod 600 "$tmp"
  while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$line" == "$key="* ]]; then
      printf '%s=%s\n' "$key" "$value" >>"$tmp"
      found=1
    else
      printf '%s\n' "$line" >>"$tmp"
    fi
  done <.env
  if [[ "$found" -eq 0 ]]; then
    printf '\n%s=%s\n' "$key" "$value" >>"$tmp"
  fi

  backup=".env.backup.live-smoke.$(date -u +%Y%m%dT%H%M%SZ)"
  cp -p .env "$backup"
  chmod 600 "$backup"
  mv "$tmp" .env
  chmod 600 .env
  printf 'updated %s; previous .env backed up to %s\n' "$key" "$backup"
}

wait_for_ready() {
  local ready=0
  local base_url
  base_url="$(env_value TJARVIS_PUBLIC_BASE_URL)"
  base_url="${base_url:-http://127.0.0.1:8787}"
  base_url="${base_url%/}"
  for _ in $(seq 1 30); do
    if curl -fsS "${base_url}/ready" >/tmp/tjarvis-live-smoke-ready.json 2>/tmp/tjarvis-live-smoke-ready.err; then
      ready=1
      break
    fi
    sleep 1
  done
  [[ "$ready" -eq 1 ]] || die "tjarvisd did not become ready; inspect ${LOG_PATH}"
  cat /tmp/tjarvis-live-smoke-ready.json
  printf '\n'
}

restart_daemon() {
  if pgrep -x tjarvisd >/dev/null 2>&1; then
    pkill -x tjarvisd
    for _ in $(seq 1 20); do
      pgrep -x tjarvisd >/dev/null 2>&1 || break
      sleep 1
    done
  fi
  pgrep -x tjarvisd >/dev/null 2>&1 && die "existing tjarvisd did not stop"

  "$CARGO" build -q -p tjarvisd
  nohup env RUST_LOG=info ./target/debug/tjarvisd >"$LOG_PATH" 2>&1 &
  printf 'started tjarvisd pid=%s log=%s\n' "$!" "$LOG_PATH"
  wait_for_ready
}

readiness() {
  "$CARGO" run -q -p tjarvisctl -- translation live-smoke-readiness \
    --guild-id "$GUILD_ID" \
    --source-channel-id "$SOURCE_CHANNEL_ID" \
    --target-channel-id "$TARGET_CHANNEL_ID"
}

status_command() {
  printf 'live_smoke_status\n'
  printf 'guild=%s source=%s target=%s env_write_mode=%s\n' \
    "$GUILD_ID" \
    "$SOURCE_CHANNEL_ID" \
    "$TARGET_CHANNEL_ID" \
    "$(env_value TJARVIS_WRITE_MODE)"
  readiness
}

arm_command() {
  set_env_value TJARVIS_WRITE_MODE live
  restart_daemon
  "$CARGO" run -q -p tjarvisctl -- webhooks ensure \
    --guild-id "$GUILD_ID" \
    --channel-id "$TARGET_CHANNEL_ID" \
    --name "$WEBHOOK_NAME" \
    --actor-user-id live-smoke-arm
  "$CARGO" run -q -p tjarvisctl -- webhooks list --guild-id "$GUILD_ID"
  readiness
  printf 'Run /tjarvis live in the V3 test server, then rerun status before sending a human message.\n'
}

disarm_command() {
  set_env_value TJARVIS_WRITE_MODE dry_run
  restart_daemon
  readiness
  printf 'Global live writes are disabled. If /tjarvis live was used, run /tjarvis dryrun in Discord too.\n'
}

main() {
  local command="${1:-}"
  shift || true
  local confirmed=0

  case "$command" in
    status|arm|disarm) ;;
    --help|-h|"")
      usage
      return 0
      ;;
    *)
      die "unknown command: $command"
      ;;
  esac

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --confirm)
        [[ $# -ge 2 ]] || die "--confirm requires a value"
        [[ "$2" == "$CONFIRM_TEXT" ]] || die "confirmation must be ${CONFIRM_TEXT}"
        confirmed=1
        shift 2
        ;;
      *)
        die "unknown argument: $1"
        ;;
    esac
  done

  assert_project_path
  need_cmd curl

  case "$command" in
    status)
      status_command
      ;;
    arm)
      [[ "$confirmed" -eq 1 ]] || die "arm requires --confirm ${CONFIRM_TEXT}"
      arm_command
      ;;
    disarm)
      disarm_command
      ;;
  esac
}

main "$@"
