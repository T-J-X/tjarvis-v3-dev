#!/usr/bin/env bash
set -euo pipefail

REMOTE="${TJARVIS_REMOTE:-terry@100.72.197.69}"
REMOTE_ROOT="${TJARVIS_REMOTE_ROOT:-/home/terry/tjarvis-v3-rust}"
REMOTE_CARGO="${TJARVIS_REMOTE_CARGO:-/home/terry/.cargo/bin/cargo}"

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

shell_quote() {
  printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

usage() {
  cat <<'EOF'
usage: scripts/open-discord-setup-terminal.sh [--print-command]

Opens a macOS Terminal window running the remote TJARVIS V3 Discord setup flow.
The Discord bot token is entered directly into that terminal with hidden input.

Environment overrides:
  TJARVIS_REMOTE       default: terry@100.72.197.69
  TJARVIS_REMOTE_ROOT  default: /home/terry/tjarvis-v3-rust
  TJARVIS_REMOTE_CARGO default: /home/terry/.cargo/bin/cargo
EOF
}

case "${1:-}" in
  --help|-h)
    usage
    exit 0
    ;;
  --print-command|"")
    ;;
  *)
    die "unknown argument: $1"
    ;;
esac

remote_command="cd $(shell_quote "$REMOTE_ROOT") && $(shell_quote "$REMOTE_CARGO") run -p tjarvisctl -- setup discord-env"
terminal_command="ssh -t $(shell_quote "$REMOTE") $(shell_quote "$remote_command"); status=\$?; printf '\\nSetup exited with status %s.\\n' \"\$status\"; printf 'Press Enter to close this terminal...'; read _; exit \"\$status\""

if [[ "${1:-}" == "--print-command" ]]; then
  printf '%s\n' "$terminal_command"
  exit 0
fi

[[ "$(uname -s)" == "Darwin" ]] || die "Terminal launcher requires macOS; run this command manually instead: $terminal_command"
command -v osascript >/dev/null 2>&1 || die "osascript is required to open Terminal"

escaped_command="$(printf '%s' "$terminal_command" | sed 's/\\/\\\\/g; s/"/\\"/g')"

osascript <<OSA
tell application "Terminal"
  activate
  do script "$escaped_command"
end tell
OSA

printf 'Opened a Terminal window for remote TJARVIS V3 Discord setup.\n'
