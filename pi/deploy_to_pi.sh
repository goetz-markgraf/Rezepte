#!/usr/bin/env bash
set -euo pipefail

# Ueberträgt das auf dem Mac gebaute Image per SSH und startet nur die App.
IMAGE_NAME="${IMAGE_NAME:-rezepte:latest}"
PI_HOST="${PI_HOST:-markgrafen-pi}"
PI_USER="${PI_USER:-${USER:-$(id -un)}}"
PI_SSH_TARGET="${PI_SSH_TARGET:-${PI_USER}@${PI_HOST}}"
PI_APP_DIR="${PI_APP_DIR:-/home/${PI_USER}/rezepte}"
PI_DATA_DIR="${PI_DATA_DIR:-${PI_APP_DIR}/data}"
CONTAINER_NAME="${CONTAINER_NAME:-rezepte}"
PI_DOCKER="${PI_DOCKER:-docker}"
read -r -a PI_DOCKER_COMMAND <<< "${PI_DOCKER}"
APP_BASE_PATH="${APP_BASE_PATH:-}"

remote() {
    # OpenSSH setzt die Argumente zu einem Remote-Shell-Kommando zusammen.
    # Jedes Argument daher vor der Übergabe für genau diese Shell quoten.
    local remote_command
    printf -v remote_command '%q ' "$@"
    # shellcheck disable=SC2029
    ssh "${PI_SSH_TARGET}" "${remote_command}"
}

remote_docker() {
    remote "${PI_DOCKER_COMMAND[@]}" "$@"
}

if ! docker image inspect "${IMAGE_NAME}" >/dev/null 2>&1; then
    echo "Image ${IMAGE_NAME} fehlt lokal. Zuerst pi/build.sh ausfuehren." >&2
    exit 1
fi

echo "Uebertrage ${IMAGE_NAME} nach ${PI_SSH_TARGET} ..."
docker save "${IMAGE_NAME}" | gzip | remote sh -c 'gunzip | "$@" load' _ "${PI_DOCKER_COMMAND[@]}"

remote mkdir -p "${PI_DATA_DIR}"

if remote test -f "${PI_DATA_DIR}/recipes.db"; then
    echo "Verwende die vorhandene Datenbank: ${PI_DATA_DIR}/recipes.db"
else
    echo "Hinweis: ${PI_DATA_DIR}/recipes.db existiert noch nicht und wird neu angelegt."
fi

if remote_docker container inspect "${CONTAINER_NAME}" >/dev/null 2>&1; then
    echo "Ersetze den vorhandenen Container ${CONTAINER_NAME} ..."
    remote_docker rm -f "${CONTAINER_NAME}"
fi

echo "Starte den Rezepte-Container mit Host-Netzwerk ..."
remote_docker run -d \
    --name "${CONTAINER_NAME}" \
    --restart unless-stopped \
    --network host \
    --volume "${PI_DATA_DIR}:/data" \
    --env DATABASE_URL=sqlite:/data/recipes.db \
    --env HOST=127.0.0.1 \
    --env PORT=8080 \
    --env RUST_LOG=info \
    --env APP_BASE_PATH="${APP_BASE_PATH}" \
    "${IMAGE_NAME}"

echo "Fertig. Die Datenbank wurde nicht kopiert oder ueberschrieben."
echo "Die App lauscht auf dem Pi ausschließlich auf 127.0.0.1:8080."
