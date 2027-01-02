#!/usr/bin/env bash
# Older Mask command lists still invoke this check after project initialization.
set -eu
if [[ ${1:-} == check ]]; then
  grep -q '"productName": "Tymeit"' crates/desktop/tauri.conf.json
else
  echo "This project has already been initialized as Tymeit." >&2
  exit 1
fi
