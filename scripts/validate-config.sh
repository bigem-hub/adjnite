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
. "$ENV_FILE"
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

# Required for local/full stack
require ADJNITE_ENV
require ADJNITE_POSTGRES_DB
require ADJNITE_POSTGRES_USER
require ADJNITE_POSTGRES_PASSWORD
require ADJNITE_DATABASE_URL
require ADJNITE_REDIS_URL
require ADJNITE_MINIO_ENDPOINT
require ADJNITE_MINIO_ROOT_USER
require ADJNITE_MINIO_ROOT_PASSWORD
require ADJNITE_MINIO_BUCKET
require ADJNITE_API_PORT
require ADJNITE_WEB_PORT
require ADJNITE_AUTH_SECRET

# Groq key is required for AI features but must never be a real key in committed files.
# In local scaffold mode we allow placeholder, but warn loudly.
if [ -z "${GROQ_API_KEY:-}" ]; then
  echo "adjnite config: GROQ_API_KEY is missing (required for AI features; server-side only)." >&2
  missing=1
fi

if [ "${ADJNITE_ENV:-}" != "local" ]; then
  # Fail fast outside local if obvious placeholders remain.
  for v in ADJNITE_POSTGRES_PASSWORD ADJNITE_MINIO_ROOT_PASSWORD ADJNITE_AUTH_SECRET GROQ_API_KEY; do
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

echo "adjnite config: ok (${ENV_FILE}, env=${ADJNITE_ENV})"
