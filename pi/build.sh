#!/usr/bin/env bash
set -euo pipefail

# Baut auf dem Mac das Image fuer den Raspberry Pi (ARM64).
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
IMAGE_NAME="${IMAGE_NAME:-rezepte:latest}"
BUILD_PLATFORM="${BUILD_PLATFORM:-linux/arm64}"

echo "Baue ${IMAGE_NAME} fuer ${BUILD_PLATFORM} ..."

docker buildx build \
    --file "${SCRIPT_DIR}/Dockerfile" \
    --platform "${BUILD_PLATFORM}" \
    --tag "${IMAGE_NAME}" \
    --load \
    "${ROOT_DIR}"
