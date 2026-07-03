#!/usr/bin/env bash
set -euo pipefail

PROJECT_ROOT="${TJARVIS_PROJECT_ROOT:-/home/terry/tjarvis-v3-rust}"
CARGO="${TJARVIS_CARGO:-/home/terry/.cargo/bin/cargo}"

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
  [[ -f Cargo.toml ]] || die "Cargo.toml not found; run from the V3 project root"
  [[ -f .env ]] || die ".env not found; run Discord setup first"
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

set_env_values() {
  local tmp
  local backup
  tmp="$(mktemp .env.admin-rbac.XXXXXX)"
  chmod 600 "$tmp"

  awk -F= \
    -v public_base_url="$PUBLIC_BASE_URL" \
    -v bind_addr="$BIND_ADDR" \
    -v client_secret="$CLIENT_SECRET" \
    -v session_secret="$SESSION_SECRET" \
    -v session_ttl="$SESSION_TTL" \
    '
      BEGIN {
        wanted["TJARVIS_BIND_ADDR"] = bind_addr
        wanted["TJARVIS_PUBLIC_BASE_URL"] = public_base_url
        wanted["DISCORD_CLIENT_SECRET"] = client_secret
        wanted["TJARVIS_ADMIN_MODE"] = "discord_rbac"
        wanted["TJARVIS_ADMIN_SESSION_SECRET"] = session_secret
        wanted["TJARVIS_ADMIN_SESSION_TTL_SECONDS"] = session_ttl
      }
      {
        key = $1
        if (key in wanted) {
          print key "=" wanted[key]
          seen[key] = 1
        } else {
          print $0
        }
      }
      END {
        for (key in wanted) {
          if (!(key in seen)) {
            print key "=" wanted[key]
          }
        }
      }
    ' .env >"$tmp"

  backup=".env.backup.admin-rbac.$(date -u +%Y%m%dT%H%M%SZ)"
  cp -p .env "$backup"
  chmod 600 "$backup"
  mv "$tmp" .env
  chmod 600 .env
  printf 'updated admin OAuth/RBAC env; previous .env backed up to %s\n' "$backup"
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

random_session_secret() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -hex 48 | tr -d '\n'
  else
    python3 - <<'PY'
import secrets
print(secrets.token_hex(48), end="")
PY
  fi
}

url_host_port() {
  local url="$1"
  local without_scheme
  without_scheme="${url#*://}"
  printf '%s' "${without_scheme%%/*}"
}

url_host() {
  local host_port="$1"
  printf '%s' "${host_port%%:*}"
}

url_port() {
  local url="$1"
  local host_port="$2"
  if [[ "$host_port" == *:* ]]; then
    printf '%s' "${host_port##*:}"
  elif [[ "$url" == https://* ]]; then
    printf '443'
  else
    printf '80'
  fi
}

snowflake_ok() {
  [[ "$1" =~ ^[0-9]{17,20}$ ]]
}

main() {
  assert_project_path
  need_cmd awk
  need_cmd mktemp
  [[ -x "$CARGO" ]] || die "cargo not found at $CARGO"

  local current_public_base_url
  local current_bind_addr
  local current_guild_id
  local current_owner_user_id
  local host_port
  local host
  local port
  local default_bind_addr
  local redirect_uri

  current_public_base_url="$(env_value TJARVIS_PUBLIC_BASE_URL)"
  current_public_base_url="${current_public_base_url:-http://127.0.0.1:8787}"
  current_bind_addr="$(env_value TJARVIS_BIND_ADDR)"
  current_bind_addr="${current_bind_addr:-127.0.0.1:8787}"
  current_guild_id="$(env_value DISCORD_DEV_GUILD_ID)"
  current_owner_user_id="$(env_value DISCORD_OWNER_USER_ID)"

  printf 'TJARVIS V3 Discord admin RBAC setup\n'
  printf 'Project: %s\n' "$PROJECT_ROOT"
  printf 'Guild for role cache/RBAC: %s\n' "${current_guild_id:-not set}"
  printf 'Owner user id: %s\n' "${current_owner_user_id:-not set}"
  printf '\n'

  PUBLIC_BASE_URL="$(read_visible 'Public base URL browsers will use' "$current_public_base_url")"
  PUBLIC_BASE_URL="${PUBLIC_BASE_URL%/}"
  [[ "$PUBLIC_BASE_URL" == http://* || "$PUBLIC_BASE_URL" == https://* ]] \
    || die "public base URL must start with http:// or https://"

  host_port="$(url_host_port "$PUBLIC_BASE_URL")"
  host="$(url_host "$host_port")"
  port="$(url_port "$PUBLIC_BASE_URL" "$host_port")"
  if [[ "$host" == "127.0.0.1" || "$host" == "localhost" || "$host" == "::1" ]]; then
    default_bind_addr="$current_bind_addr"
  else
    default_bind_addr="${host}:${port}"
  fi
  BIND_ADDR="$(read_visible 'Admin bind address' "$default_bind_addr")"
  [[ "$BIND_ADDR" == *:* ]] || die "admin bind address must include host:port, e.g. 100.72.197.69:8787"

  redirect_uri="${PUBLIC_BASE_URL}/admin/auth/discord/callback"

  printf '\nAdd this redirect URI in Discord Developer Portal -> OAuth2:\n'
  printf '%s\n\n' "$redirect_uri"

  CLIENT_SECRET="$(read_hidden 'Paste DISCORD_CLIENT_SECRET')"
  [[ -n "$CLIENT_SECRET" ]] || die "DISCORD_CLIENT_SECRET cannot be empty"

  SESSION_SECRET="$(read_hidden 'Paste TJARVIS_ADMIN_SESSION_SECRET, or leave blank to generate')"
  if [[ -z "$SESSION_SECRET" ]]; then
    SESSION_SECRET="$(random_session_secret)"
    printf 'generated TJARVIS_ADMIN_SESSION_SECRET locally; it will not be printed\n'
  fi
  [[ "${#SESSION_SECRET}" -ge 32 ]] || die "TJARVIS_ADMIN_SESSION_SECRET must be at least 32 characters"

  SESSION_TTL="$(read_visible 'Session TTL seconds' "$(env_value TJARVIS_ADMIN_SESSION_TTL_SECONDS || true)")"
  SESSION_TTL="${SESSION_TTL:-86400}"
  [[ "$SESSION_TTL" =~ ^[0-9]+$ && "$SESSION_TTL" -gt 0 ]] \
    || die "session TTL must be a positive integer"

  set_env_values

  printf '\nValidating config...\n'
  "$CARGO" run -q -p tjarvisctl -- config validate

  if [[ -n "$current_guild_id" ]] && snowflake_ok "$current_guild_id"; then
    printf '\nRefreshing Discord channel and role cache for guild %s...\n' "$current_guild_id"
    "$CARGO" run -q -p tjarvisctl -- discord channels sync --guild "$current_guild_id"
  else
    printf '\nSkipping role cache sync because DISCORD_DEV_GUILD_ID is not set to a snowflake.\n'
  fi

  printf '\nRestarting daemon in dry-run mode...\n'
  scripts/live-smoke-control.sh disarm

  printf '\nAdmin RBAC OAuth is configured.\n'
  printf 'Redirect URI: %s\n' "$redirect_uri"
  printf 'Bind address: %s\n' "$BIND_ADDR"
  printf 'Admin URL: %s/admin/setup?guild_id=%s\n' "$PUBLIC_BASE_URL" "${current_guild_id:-<guild-id>}"
  printf '\nOwner bypass uses DISCORD_OWNER_USER_ID. If you log in as that Discord user, you should be admitted even before selecting extra roles.\n'
  printf 'After login, use Setup -> Frontend RBAC to select any extra Discord roles such as assistant admin.\n'
}

main "$@"
