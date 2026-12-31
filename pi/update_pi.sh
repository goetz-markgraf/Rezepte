#!/usr/bin/env bash
set -euo pipefail

# Ein Kommando fuer ein Update: auf dem Mac bauen, per SSH uebertragen, App neu starten.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Standard fuer Updates: /rezepte, sofern APP_BASE_PATH nicht gesetzt ist.
# Ein explizit leerer Wert bleibt erhalten und bedeutet Root-Betrieb.
export APP_BASE_PATH="${APP_BASE_PATH-/rezepte}"

"${SCRIPT_DIR}/build.sh"
"${SCRIPT_DIR}/deploy_to_pi.sh"
