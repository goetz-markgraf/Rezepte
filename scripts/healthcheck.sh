#!/bin/sh
set -eu

# Dieselbe Normalisierung wie Config::normalize_base_path für akzeptierte Werte.
base_path="${APP_BASE_PATH:-}"
base_path="${base_path#"${base_path%%[![:space:]]*}"}"
base_path="${base_path%"${base_path##*[![:space:]]}"}"
base_path="${base_path%/}"
case "$base_path" in
    ''|/*) ;;
    *) base_path="/$base_path" ;;
esac

curl --fail --silent --show-error "http://127.0.0.1:8080${base_path}/health"
