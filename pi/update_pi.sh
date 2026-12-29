#!/usr/bin/env bash
set -euo pipefail

# Ein Kommando fuer ein Update: auf dem Mac bauen, per SSH uebertragen, App neu starten.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

"${SCRIPT_DIR}/build.sh"
"${SCRIPT_DIR}/deploy_to_pi.sh"
