#!/usr/bin/env bash
set -euo pipefail

if [[ "$EUID" -ne 0 ]]; then
  echo "Run this script with sudo/root." >&2
  exit 1
fi

ROOT_DIR=/home/terry/tjarvis-v3-rust

unit_dir="$ROOT_DIR/deploy/systemd/system"
target_dir=/etc/systemd/system
units=(tjarvisd.service tjarvis-admin-next.service)

# Check both units before replacing either file. Leave masked units alone.
for tool in install systemctl; do
  if ! command -v "$tool" >/dev/null; then
    echo "Missing required command: $tool" >&2
    exit 1
  fi
done
for unit in "${units[@]}"; do
  src="$unit_dir/$unit"
  dst="$target_dir/$unit"
  if [[ -L "$src" || ! -f "$src" || ! -s "$src" || ! -r "$src" ]]; then
    echo "Expected a readable, nonempty unit file: $src" >&2
    exit 1
  fi
  if [[ -L "$dst" || ( -e "$dst" && ! -f "$dst" ) ]]; then
    echo "Refusing to replace a link or non-file: $dst" >&2
    exit 1
  fi
done

for unit in "${units[@]}"; do
  install -m 0644 "$unit_dir/$unit" "$target_dir/$unit"
done

# Restart starts inactive units and applies changed definitions to active ones.
# A conflicting listener may belong to another service. Leave it untouched.
systemctl enable --no-reload "${units[@]}"
systemctl daemon-reload
systemctl restart "${units[@]}"
for unit in "${units[@]}"; do
  systemctl is-active --quiet "$unit"
done

echo "Installed and started the TJARVIS system units from $unit_dir"
