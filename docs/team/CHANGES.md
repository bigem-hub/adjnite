## 2026-05-13 — pane 1 (backend + ai) — Phase 0 contracts + Phase 1 scaffold
- Added/owned contracts:
  - `migrations/0001_init.sql` — initial DB schema (UUIDv7, pgvector, CITEXT, encrypted journal fields, sync/version/tombstones, ai_runs/usage_counters/audit_log). Note: initial migration uses normal CREATE INDEX (empty DB); future migrations must use CONCURRENTLY outside tx per migration policy.
  - `migrations/down/0001_init.down.sql` + `migrations/README.md` — local reset down migration + migration rules.
  - `openapi.yaml` — `/v1` REST contract, problem+json errors, idempotency, ETags, SSE, sync pull/push, export/delete, usage.
  - `schemas/*.json` — strict AI output schemas (ask/goal plan/weekly review/briefing/recap/check-in feedback). Fixed BOM so JSON parses.
  - `prompts/manifest.json` + prompt templates — semantic prompt versions; `ai_runs` must store prompt version. Fixed BOM.
  - `docs/adr/0002-0004` — modular monolith, Groq-only gateway, encryption/retrieval/sync (numbered after existing 0000/0001).
- Added/owned code scaffolding:
  - `crates/adjnite-ai-gateway` — Groq-only client boundary (config fail-fast missing key, structured JSON chat w/ repair retry + backoff, STT, TTS, typed models, banned-phrase guard).
  - `services/api` — Axum router/config/problem+json; `/health`+`/ready`; all `/v1` routes registered as 501 contract stubs; domain/repo/ai/middleware skeletons; contract smoke tests.
  - `services/worker` — skeleton + job module stubs.
- Verification:
  - `cargo fmt` run for api/worker/gateway (ok).
  - `cargo test/check` NOT run: local Windows GNU toolchain linker broken (`ld.exe cannot find -lgcc_eh`, gcc-16.1.0) and MSVC `link.exe` missing.
- Cross-pane notes:
  - I accidentally overwrote shared `docs/SECURITY.md` and `docs/SKILLS.md` and restored pane-1 sections with a note; please merge if prior content existed.
  - I removed a root `Cargo.toml` I created because it conflicted with Pane 3's `crates/adjnite-core` workspace; API/worker/gateway crates are standalone.
- Contract change rule: any breaking change requires ADR + entry here before merge.

## 2026-05-13 - pane 1 (backend + ai) - Phase 0 contract alignment (sync + SSE)
- `openapi.yaml` (contract clarification, aligned to Pane 3 ADR 0005 / core): added `SyncPushRequest.last_pulled_cursor?`; added `SyncPushResponse.server_cursor?`; added `SyncApplied.changed_at?`; constrained `SyncConflict.reason` to enum `version_mismatch|deleted|validation`; added pull `410` cursor-expired problem+json response.
- `openapi.yaml` (SSE contract): defined Ask SSE event names/payloads (`meta, token, citation, final, error, done`; `final` = `schemas/ask-answer.schema.json`) and Job SSE event names/payloads (`status, progress, result, error, done`).
- `docs/ARCHITECTURE.md`: sync section updated to match field names/conflict enum/cursor-expiry behavior.
- `docs/adr/0007-sync-and-sse-contract-alignment.md`: records the alignment decision.
- Verification: `py -c "yaml.safe_load(...)"` for OpenAPI OK; JSON schemas parse OK; `cargo fmt --check` OK for api/gateway/worker. `cargo check/test` still blocked by local broken MinGW linker (`ld.exe cannot find -lgcc_eh`, gcc-16.1.0; MSVC link.exe absent); msys2 gcc present but `ld returned 53` under WSL-path target dir.
- No runtime behavior change (handlers still Phase 1 stubs); no secrets added.
