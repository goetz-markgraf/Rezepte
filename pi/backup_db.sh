#!/usr/bin/env bash
set -euo pipefail

# Sichert die Datenbank vom bisherigen Pfad auf dem Raspberry Pi auf den Mac.
PI_HOST="${PI_HOST:-markgrafen-pi}"
PI_USER="${PI_USER:-${USER:-$(id -un)}}"
PI_SSH_TARGET="${PI_SSH_TARGET:-${PI_USER}@${PI_HOST}}"
PI_APP_DIR="${PI_APP_DIR:-/home/${PI_USER}/rezepte}"
PI_DATA_DIR="${PI_DATA_DIR:-${PI_APP_DIR}/data}"
BACKUP_DIR="${BACKUP_DIR:-./backup}"

TIMESTAMP=$(date +"%Y-%m-%d_%H-%M")
BACKUP_FILE="${BACKUP_DIR}/recipes_${TIMESTAMP}.db"

mkdir -p "${BACKUP_DIR}"

echo "Sichere Datenbank von ${PI_SSH_TARGET} ..."
scp "${PI_SSH_TARGET}:${PI_DATA_DIR}/recipes.db" "${BACKUP_FILE}"

echo "Gesichert: ${BACKUP_FILE}"
