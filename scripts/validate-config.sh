#!/usr/bin/env sh
set -eu

ENV_FILE="${1:-.env}"

if [ ! -f "$ENV_FILE" ]; then
  echo "adjnite config: missing $ENV_FILE" >&2
  echo "Run: cp .env.example .env" >&2
  exit 1
fi

# shellcheck disable=SC1090
set -a
# dash (sh) resolves `.` via PATH when name has no slash; force a path.
case "$ENV_FILE" in
  */*) . "$ENV_FILE" ;;
  *) . "./$ENV_FILE" ;;
esac
set +a

missing=0
require() {
  var_name="$1"
  eval "var_value=\${$var_name:-}"
  if [ -z "$var_value" ]; then
    echo "adjnite config: required variable missing: $var_name" >&2
    missing=1
  fi
}

require_any() {
  label="$1"
  shift
  found=0
  for var_name in "$@"; do
    eval "var_value=\${$var_name:-}"
    if [ -n "$var_value" ]; then
      found=1
      break
    fi
  done
  if [ "$found" -ne 1 ]; then
    echo "adjnite config: required variable missing: ${label} (set one of: $*)" >&2
    missing=1
  fi
}

# Required for local/full stack
require ADJNITE_ENV
require ADJNITE_POSTGRES_DB
require ADJNITE_POSTGRES_USER
require ADJNITE_POSTGRES_PASSWORD
require ADJNITE_DATABASE_URL
require ADJNITE_REDIS_URL
require ADJNITE_API_PORT
require ADJNITE_WEB_PORT

# Storage backend: fs (local fallback, no MinIO) or s3 (S3-compatible/MinIO).
STORAGE_BACKEND="${ADJNITE_STORAGE_BACKEND:-fs}"
case "$STORAGE_BACKEND" in
  fs|filesystem|local)
    # FS backend: optional root (defaults in code), no S3 creds required.
    :
    ;;
  s3|minio)
    require_any ADJNITE_S3_ENDPOINT "ADJNITE_S3_ENDPOINT" "ADJNITE_MINIO_ENDPOINT"
    require_any ADJNITE_S3_BUCKET "ADJNITE_S3_BUCKET" "ADJNITE_MINIO_BUCKET"
    require_any ADJNITE_S3_ACCESS_KEY_ID "ADJNITE_S3_ACCESS_KEY_ID" "ADJNITE_MINIO_ROOT_USER"
    require_any ADJNITE_S3_SECRET_ACCESS_KEY "ADJNITE_S3_SECRET_ACCESS_KEY" "ADJNITE_MINIO_ROOT_PASSWORD"
    ;;
  *)
    echo "adjnite config: ADJNITE_STORAGE_BACKEND must be fs or s3 (got '$STORAGE_BACKEND')." >&2
    missing=1
    ;;
esac

# Groq key is required for AI features but must never be a real key in committed files.
# In local scaffold mode we allow placeholder, but warn loudly.
if [ -z "${GROQ_API_KEY:-}" ]; then
  echo "adjnite config: GROQ_API_KEY is missing (required for AI features; server-side only)." >&2
  missing=1
fi

# Auth secret: required outside local; recommended in local.
if [ -z "${ADJNITE_AUTH_SECRET:-}" ]; then
  if [ "${ADJNITE_ENV:-}" != "local" ]; then
    echo "adjnite config: required variable missing: ADJNITE_AUTH_SECRET" >&2
    missing=1
  else
    echo "adjnite config: ADJNITE_AUTH_SECRET missing (ok for local scaffold; required for real auth)." >&2
  fi
fi

if [ "${ADJNITE_ENV:-}" != "local" ]; then
  # Fail fast outside local if obvious placeholders remain.
  for v in ADJNITE_POSTGRES_PASSWORD ADJNITE_S3_SECRET_ACCESS_KEY ADJNITE_MINIO_ROOT_PASSWORD ADJNITE_AUTH_SECRET GROQ_API_KEY; do
    eval "val=\${$v:-}"
    case "$val" in
      *replace-with*|*placeholder*|*changeme*)
        echo "adjnite config: $v contains a placeholder outside local environment." >&2
        missing=1
        ;;
    esac
  done
fi

if [ "$missing" -ne 0 ]; then
  echo "adjnite config: validation failed." >&2
  exit 1
fi

if [ "${GROQ_API_KEY:-}" = "replace-with-groq-api-key" ]; then
  echo "adjnite config: GROQ_API_KEY is placeholder (ok for local scaffold; AI calls will fail until set)." >&2
fi

echo "adjnite config: ok (${ENV_FILE}, env=${ADJNITE_ENV}, storage=${STORAGE_BACKEND})"
