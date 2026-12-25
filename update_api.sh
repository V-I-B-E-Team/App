#!/usr/bin/env bash

# Regenerates the frontend API client from the backend's OpenAPI spec.
#
#   1. backend `openapi` command -> frontend/openapi.json (no database needed)
#   2. orval                      -> frontend/src/api/generated.ts
#
# Only Docker is required. Commit both generated files; CI fails if they're
# out of date.

set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUN_IMAGE="oven/bun:1.4.2"

echo "Building backend..."
docker build --quiet --target debug -t vibe-server:openapi "$ROOT_DIR/backend" >/dev/null

echo "Exporting OpenAPI spec..."
docker run --rm vibe-server:openapi /app/target/debug/backend openapi \
  > "$ROOT_DIR/frontend/openapi.json"

echo "Generating TypeScript client..."
docker run --rm \
  --user "$(id -u):$(id -g)" \
  -e HOME=/tmp \
  -v "$ROOT_DIR/frontend:/app" \
  -w /app \
  "$BUN_IMAGE" \
  sh -c 'bun install --frozen-lockfile && bun run generate-api'

echo "Done: frontend/openapi.json and frontend/src/api/generated.ts updated."
