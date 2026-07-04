#!/usr/bin/env bash
set -euo pipefail

if [[ "$EUID" -ne 0 ]]; then
  echo "Run this script with sudo/root." >&2
  exit 1
fi

ROOT_DIR=/home/terry/tjarvis-v3-rust

target() {
  install -m 0644 "$ROOT_DIR/deploy/systemd/system/$1" "/etc/systemd/system/$1"
}

kill_port_listener() {
  local port=$1
  if command -v fuser >/dev/null 2>&1; then
    if fuser -n tcp -k "${port}" </dev/null >/dev/null 2>&1; then
      echo "Cleared any listener on TCP port ${port}."
    fi
  fi
}

target tjarvis-admin-next.service
target tjarvisd.service

kill_port_listener 3090
kill_port_listener 8788
systemctl stop --now tjarvis-admin-next.service tjarvisd.service 2>/dev/null || true
systemctl daemon-reload
systemctl enable --now tjarvisd.service tjarvis-admin-next.service

systemctl status --no-pager --full tjarvisd.service tjarvis-admin-next.service

echo "Installed and started system units from $(readlink -f "$ROOT_DIR/deploy/systemd/system/tjarvisd.service")"
echo
echo "If you also have user units enabled, turn them off to avoid port conflicts:"
echo "  systemctl --user disable --now tjarvisd.service tjarvis-admin-next.service"
