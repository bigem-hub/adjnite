#!/usr/bin/env bash
set -euo pipefail

# adjnite eval runner skeleton (Phase 2 will execute against Pane 1 AI gateway)
# Current behavior: validates golden case structure so CI can wire early.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GOLDEN_DIR="$ROOT_DIR/evals/golden"

echo "adjnite evals: skeleton runner"

if [ ! -d "$GOLDEN_DIR" ]; then
  echo "ERROR: missing $GOLDEN_DIR"
  exit 1
fi

shopt -s nullglob
cases=("$GOLDEN_DIR"/*.json)
shopt -u nullglob

count=0
for f in "${cases[@]}"; do
  base="$(basename "$f")"
  if [ "$base" = "schema.json" ]; then
    continue
  fi
  count=$((count + 1))
  # Basic structural checks (no jq dependency required in skeleton)
  grep -q '"id"' "$f" || (echo "ERROR: $f missing id" && exit 1)
  grep -q '"input"' "$f" || (echo "ERROR: $f missing input" && exit 1)
  grep -q '"expect"' "$f" || (echo "ERROR: $f missing expect" && exit 1)
  grep -q '"banned_phrases"' "$f" || (echo "ERROR: $f missing banned_phrases expectation" && exit 1)
done

echo "adjnite evals: validated $count golden case(s)"

if [ "$count" -lt 30 ]; then
  echo "NOTE: golden set incomplete ($count/30+). Phase 2 must add full set before release gating."
fi

echo "adjnite evals: skeleton PASS (structure only; model execution pending Pane 1 gateway)"
