#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
bash scripts/build-web.sh
exec python3 -m http.server "${1:-4173}" --bind 0.0.0.0 --directory dist
