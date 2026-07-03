#!/usr/bin/env bash
set -euo pipefail

PROJECT_ROOT="/home/terry/tjarvis-v3-rust"
DISCORD_API_BASE="https://discord.com/api/v10"
INVITE_PERMISSIONS="2684734528"

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"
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
}

snowflake_ok() {
  [[ "$1" =~ ^[0-9]{17,20}$ ]]
}

env_value() {
  local key="$1"
  if [[ ! -f .env ]]; then
    return 0
  fi
  awk -F= -v key="$key" '
    $1 == key {
      value = substr($0, length(key) + 2)
      gsub(/^[[:space:]]+|[[:space:]]+$/, "", value)
      print value
      exit
    }
  ' .env
}

read_visible() {
  local prompt="$1"
  local default="${2:-}"
  local value
  if [[ -n "$default" ]]; then
    read -r -p "$prompt [$default]: " value
    printf '%s' "${value:-$default}"
  else
    read -r -p "$prompt: " value
    printf '%s' "$value"
  fi
}

read_hidden() {
  local prompt="$1"
  local value
  read -r -s -p "$prompt: " value
  printf '\n' >&2
  printf '%s' "$value"
}

random_secret() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -base64 48 | tr -d '\n'
  else
    python3 - <<'PY'
import secrets
print(secrets.token_urlsafe(48), end="")
PY
  fi
}

redacted_discord_error() {
  jq -r '.message // .error // "Discord API request failed"' "$1" 2>/dev/null | head -c 240
}

validate_bot_token() {
  local token="$1"
  local body
  local code
  body="$(mktemp)"
  code="$(
    curl -sS -o "$body" -w '%{http_code}' \
      -H "Authorization: Bot ${token}" \
      "${DISCORD_API_BASE}/users/@me" || true
  )"
  if [[ "$code" != "200" ]]; then
    local message
    message="$(redacted_discord_error "$body")"
    rm -f "$body"
    die "Discord rejected the bot token with HTTP ${code}: ${message}"
  fi

  BOT_USER_ID="$(jq -r '.id // empty' "$body")"
  BOT_USERNAME="$(jq -r '.username // empty' "$body")"
  BOT_IS_BOT="$(jq -r '.bot // false' "$body")"
  rm -f "$body"

  [[ "$BOT_IS_BOT" == "true" ]] || die "Discord token validated, but it is not a bot token"
  snowflake_ok "$BOT_USER_ID" || die "Discord returned an invalid bot user id"
}

derive_application_id() {
  local token="$1"
  local body
  local code
  body="$(mktemp)"
  code="$(
    curl -sS -o "$body" -w '%{http_code}' \
      -H "Authorization: Bot ${token}" \
      "${DISCORD_API_BASE}/oauth2/applications/@me" || true
  )"
  if [[ "$code" == "200" ]]; then
    jq -r '.id // empty' "$body"
  fi
  rm -f "$body"
}

invite_url() {
  local application_id="$1"
  printf 'https://discord.com/oauth2/authorize?client_id=%s&permissions=%s&scope=bot%%20applications.commands' \
    "$application_id" \
    "$INVITE_PERMISSIONS"
}

write_env_file() {
  local token="$1"
  local application_id="$2"
  local guild_id="$3"
  local owner_user_id="$4"
  local postgres_password="$5"
  local admin_secret="$6"
  local webhook_token_key="$7"
  local tmp_env

  tmp_env="$(mktemp .env.tmp.XXXXXX)"
  chmod 600 "$tmp_env"
  cat >"$tmp_env" <<EOF
# Runtime
TJARVIS_ENV=development
TJARVIS_BIND_ADDR=127.0.0.1:8787
TJARVIS_PUBLIC_BASE_URL=http://127.0.0.1:8787
TJARVIS_INSTANCE_NAME=tjarvis-v3

# PostgreSQL
TJARVIS_POSTGRES_PASSWORD=${postgres_password}
DATABASE_URL=postgresql://tjarvis:${postgres_password}@127.0.0.1:5432/tjarvis

# Discord
DISCORD_TOKEN=${token}
DISCORD_APPLICATION_ID=${application_id}
DISCORD_DEV_GUILD_ID=${guild_id}
DISCORD_OWNER_USER_ID=${owner_user_id}

# Discord feature gates
TJARVIS_ENABLE_MESSAGE_CONTENT=true
TJARVIS_ENABLE_GUILD_MEMBERS=true
TJARVIS_ENABLE_VOICE=false

# LibreTranslate
LIBRETRANSLATE_URL=http://127.0.0.1:5000
LIBRETRANSLATE_API_KEY=

# Security
TJARVIS_ADMIN_MODE=tailscale_only
TJARVIS_ADMIN_SHARED_SECRET=${admin_secret}
TJARVIS_WEBHOOK_TOKEN_KEY=${webhook_token_key}

# Backups
TJARVIS_BACKUP_DIR=/home/terry/tjarvis-v3-rust/backups
TJARVIS_BACKUP_RETENTION_DAYS=14

# Write mode
TJARVIS_WRITE_MODE=dry_run
EOF

  if [[ -f .env ]]; then
    local backup=".env.backup.$(date -u +%Y%m%d%H%M%S)"
    cp -p .env "$backup"
    chmod 600 "$backup"
    printf 'existing .env backed up to %s\n' "$backup"
  fi
  mv "$tmp_env" .env
  chmod 600 .env
}

main() {
  assert_project_path

  case "${1:-}" in
    --check-path-only)
      printf 'path ok: %s\n' "$PWD"
      return 0
      ;;
    --invite-url)
      [[ $# -eq 2 ]] || die "usage: $0 --invite-url <application-id>"
      snowflake_ok "$2" || die "application id must be a Discord snowflake"
      invite_url "$2"
      printf '\n'
      return 0
      ;;
    --help|-h)
      printf 'usage: %s\n' "$0"
      printf 'interactive safe V3 Discord .env setup for TJARVIS V3\n'
      return 0
      ;;
  esac

  need_cmd curl
  need_cmd jq
  need_cmd mktemp

  printf 'TJARVIS V3 Discord setup\n'
  printf 'Project root: %s\n' "$PROJECT_ROOT"
  printf 'Use a fresh V3 Discord Developer Portal bot token only.\n'
  printf 'Do not paste the token into chat, docs, logs, or shell history.\n'
  printf 'This script reads the token with hidden input, validates it with Discord, and writes .env with 0600 permissions.\n'
  printf 'This script does not inspect legacy V1/V2 env files.\n\n'

  local token
  token="$(read_hidden 'Paste the fresh V3 Discord bot token here')"
  [[ -n "$token" ]] || die "Discord bot token cannot be empty"

  validate_bot_token "$token"
  printf 'Discord token validated for bot: %s (%s)\n' "$BOT_USERNAME" "$BOT_USER_ID"

  local application_id
  application_id="$(derive_application_id "$token")"
  if ! snowflake_ok "$application_id"; then
    application_id="$(read_visible 'Discord application ID')"
  else
    printf 'Discord application ID derived safely: %s\n' "$application_id"
  fi
  snowflake_ok "$application_id" || die "Discord application ID must be a snowflake"

  local existing_guild_id
  local guild_id
  existing_guild_id="$(env_value DISCORD_DEV_GUILD_ID)"
  guild_id="$(read_visible 'Discord dev/test guild ID' "$existing_guild_id")"
  snowflake_ok "$guild_id" || die "Discord dev/test guild ID must be a snowflake"

  local existing_owner_user_id
  local owner_user_id
  existing_owner_user_id="$(env_value DISCORD_OWNER_USER_ID)"
  owner_user_id="$(read_visible 'Terry Discord owner user ID' "$existing_owner_user_id")"
  snowflake_ok "$owner_user_id" || die "Discord owner user ID must be a snowflake"

  local postgres_password
  postgres_password="$(env_value TJARVIS_POSTGRES_PASSWORD)"
  if [[ -z "$postgres_password" || "$postgres_password" == "change_me" ]]; then
    postgres_password="$(read_hidden 'PostgreSQL password for V3')"
  fi
  [[ -n "$postgres_password" ]] || die "PostgreSQL password cannot be empty"

  local admin_secret
  admin_secret="$(env_value TJARVIS_ADMIN_SHARED_SECRET)"
  if [[ -z "$admin_secret" || "$admin_secret" == "change_me_for_initial_private_admin" ]]; then
    admin_secret="$(read_hidden 'Initial admin shared secret')"
  fi
  [[ -n "$admin_secret" ]] || die "admin shared secret cannot be empty"

  local webhook_token_key
  webhook_token_key="$(env_value TJARVIS_WEBHOOK_TOKEN_KEY)"
  if [[ -z "$webhook_token_key" ]]; then
    webhook_token_key="$(random_secret)"
    printf 'Generated a new TJARVIS_WEBHOOK_TOKEN_KEY.\n'
  fi

  write_env_file \
    "$token" \
    "$application_id" \
    "$guild_id" \
    "$owner_user_id" \
    "$postgres_password" \
    "$admin_secret" \
    "$webhook_token_key"

  printf '\n.env written with 0600 permissions.\n'
  printf 'Invite URL:\n%s\n\n' "$(invite_url "$application_id")"
  printf 'Invite the bot to the test Discord server using the printed URL, then run:\n\n'
  printf 'cargo run -p tjarvisctl -- discord live-smoke-preflight\n'
  printf 'cargo run -p tjarvisctl -- discord guilds\n'
  printf 'cargo run -p tjarvisctl -- discord channels sync --guild %s\n' "$guild_id"
  printf 'cargo run -p tjarvisctl -- discord channels list --guild %s\n' "$guild_id"
  printf 'cargo run -p tjarvisctl -- discord channels doctor --guild %s\n' "$guild_id"
  printf '\nKeep TJARVIS_WRITE_MODE=dry_run until Doctor and channel checks are clear.\n'
}

main "$@"
