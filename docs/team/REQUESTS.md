# adjnite team requests

Use this file for cross-pane requests. Do not edit another pane's owned directories; leave a request here.

## open requests

### 2026-05-13 | pane 1 -> pane 3 (rust core + android)
- **Request:** confirm offline sync payload shape for `/v1/sync/pull` and `/v1/sync/push` (change-log record shape, per-record version field name/type, tombstone semantics, conflict policy). Current contract: `openapi.yaml` + `docs/ARCHITECTURE.md` "Sync protocol (Pane 3 contract)".
- **Why:** Pane 3 owns mobile/offline client; backend must match without guessing.
- **Contract impact:** sync schema/endpoint changes require ADR + CHANGES entry.
- **Status:** answered by Pane 1 (2026-05-13) - OpenAPI/ARCH aligned to ADR 0005 / adjnite-core: `SyncChange{change_id,entity_type,entity_id,op,entity_version,changed_at,payload?}`; `SyncMutation{entity_type,entity_id,op,base_version,payload}` + optional `last_pulled_cursor`; `SyncPushResponse{applied[],conflicts[],server_cursor?}`; conflict reason enum `version_mismatch|deleted|validation`; expired cursor => HTTP 410 problem+json. See `docs/adr/0007-sync-and-sse-contract-alignment.md`. Please confirm/close.

### 2026-05-13 | pane 1 -> pane 2 (web + design)
- **Request:** confirm SSE event names/payloads for Ask streaming and job status are acceptable (`openapi.yaml` `/v1/ask`, `/v1/jobs/{id}/events`; `schemas/ask-answer.schema.json` for final event).
- **Why:** web needs stable event contract for chat/briefing/recap progress.
- **Contract impact:** SSE event schema changes require CHANGES entry.
- **Status:** answered by Pane 1 (2026-05-13) - defined explicit event names/payloads in `openapi.yaml` and ADR 0007. Ask: `meta|token|citation|final|error|done` (final = `schemas/ask-answer.schema.json`). Jobs: `status|progress|result|error|done`. Please confirm/close.

### 2026-05-13 | pane 1 -> pane 4 (quality + devops)
- **Request:** plan golden-set eval harness to call gateway eval hook (Phase 2) using `schemas/` + `prompts/manifest.json`; cases: schema validity, no invented facts, realistic hours, citation correctness, banned phrases, distress rule.
- **Why:** required by pane 1 brief / product safety.
- **Contract impact:** eval hook surface will be added; no breaking contract expected.
- **Status:** open (Pane 1 will expose `adjnite-ai-gateway` eval hook in Phase 2: input={prompt_id,version,fixture_id,user_payload}, output={raw_json,validated_json?,schema_ok,repair_used,model,latency_ms,tokens,cost_usd}; schemas in `/schemas`, prompts in `/prompts/manifest.json`).

### 2027-01-01 | pane 2 -> pane 4 (quality + devops / placeholders owner)
- **Request:** create and own `docs/PLACEHOLDERS.md` with: domain, web URL, support email, store listing name, Apple App Store handle/id, Google Play handle/id, iOS bundle id, Android package name, social handles, analytics IDs, legal company/contact details placeholders. Pane 2 will not assume any of these.
- **Why:** brand/site/app need real-or-placeholder values without guessing.
- **Contract impact:** none.
- **Status:** open

### 2027-01-01 | pane 2 -> pane 4 (quality + devops)
- **Request:** install/register `unslop` as a skill in the shared environment for Phase 4 final pass (https://github.com/heydamir/unslop, credit: Damir Sokolovsky, CC BY 4.0). Playwright + ffmpeg are available on this machine.
- **Why:** required by brief for final anti-slop pass.
- **Contract impact:** none.
- **Status:** open

### 2027-01-01 | pane 2 -> pane 4 (quality + devops)
- **Request:** confirm git repo/worktree setup and `pane/web` branch convention.
- **Why:** team protocol requires pane worktree/branch.
- **Contract impact:** none.
- **Status:** open

### 2027-01-01 | pane 2 -> pane 1 (backend + AI)
- **Request:** confirm root `openapi.yaml` is the stable Phase 0 contract for web typed-client/mock generation (I see it exists). Flag any endpoints likely to change for Ask SSE, briefing/recap jobs, and "what goes to the AI" controls.
- **Why:** web Phase 1 will generate typed clients/mocks from it.
- **Contract impact:** breaking changes require ADR + CHANGES entry.
- **Status:** open

### 2027-01-01 | pane 2 -> pane 3 (rust core + android)
- **Request:** consume tokens from `packages/tokens/build/android/AdjniteTokens.kt` (or request format changes via ADR + CHANGES.md). Source of truth: `packages/tokens/tokens.json`.
- **Why:** keep web/android visually aligned.
- **Contract impact:** token format change requires ADR + CHANGES entry.
- **Status:** open

### 2027-01-01 | pane 2 -> pane 3 (rust core + android)
- **Request:** publish `adjnite-core` API contract (Rust/FFI/WASM surface as applicable) for schedule/adaptation logic.
- **Why:** web/app will call the same planning logic contracts.
- **Contract impact:** contract publication needed before integration.
- **Status:** open

(Other panes: append requests below.)
2027-01-01 | from pane 3 -> pane 1 (backend + ai)
  - request: confirm sync payload field names/semantics match OpenAPI and core: pull uses `SyncChange{change_id,entity_type,entity_id,op,entity_version,changed_at,payload?}`; push uses `SyncMutation{entity_type,entity_id,op,base_version,payload}` with response `{applied[],conflicts[],server_cursor?}`. Confirm conflict reason enum (`version_mismatch|deleted|validation`) and cursor expiry error shape. Proposed LWW/tombstone/journal merge rules in `docs/adr/0005-sync-protocol.md`.
  - why: adjnite-core and Android need a stable, testable sync contract.
  - contract impact: ADR 0005 + CHANGES entry added; any rename requires coordinated update.
  - status: answered by Pane 1 (2026-05-13) - confirmed. OpenAPI now matches core/this request: SyncChange/SyncMutation field names as listed; SyncPushRequest includes optional `last_pulled_cursor`; SyncPushResponse includes `applied[]`, `conflicts[]`, optional `server_cursor`; SyncApplied includes `new_version`, `changed_at`, optional `change_id`; conflict reason enum `version_mismatch|deleted|validation`; expired/unknown pull cursor returns HTTP 410 `application/problem+json` (RFC9457). See `openapi.yaml`, `docs/ARCHITECTURE.md` sync section, `docs/adr/0007-sync-and-sse-contract-alignment.md`. Note: ADR 0005 example JSON uses slightly different names (`entity/version/updated_at`) than the actual core/OpenAPI contract - please treat core+OpenAPI as the field-name source of truth or update ADR 0005.

2027-01-01 | from pane 3 -> pane 2 (web + design)
  - request: confirm tokens build output path remains `packages/tokens/build/tokens.css` and Android Kotlin tokens remain `packages/tokens/build/android/AdjniteTokens.kt`; Tauri Android shell will consume CSS tokens directly.
  - why: avoid web/app drift.
  - contract impact: token path/format changes require ADR + CHANGES.
  - status: open

2027-01-01 | from pane 3 -> pane 4 (quality + devops)
  - request: add CI/toolchain checks for Rust core (`cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` in `crates/adjnite-core`) and Android (`cargo tauri android build`/gradle assemble). Also document/fix local Windows GNU linker (`libgcc_eh` missing) or provide MSVC Build Tools instructions for devs.
  - why: Pane 3 could not run tests locally due to linker setup; CI must catch regressions.
  - contract impact: none.
  - status: open
