# adjnite team status

## pane 1 (backend + ai) — 2026-05-13
**Phase:** Phase 0 contracts aligned; Phase 1 scaffold in place (compile/test blocked by local toolchain)

**Done**
- Loaded relevant installed skills: `api-design`, `postgres-patterns`, `rust-patterns`, `security-review`, `database-migrations`, `architecture-decision-records` (logged in `docs/SKILLS.md`).
- Verified Groq model IDs/endpoints from official Groq docs via direct fetch (models/STT/TTS pages). No guessed model names.
- Published Phase 0 contracts (owned):
  - `docs/ARCHITECTURE.md` (modular monolith + worker, Mermaid diagrams, sync contract, Groq config)
  - `docs/adr/README.md`, `docs/adr/0002-modular-monolith.md`, `docs/adr/0003-groq-gateway.md`, `docs/adr/0004-data-encryption-and-retrieval.md`
  - `migrations/0001_init.sql` (+ `migrations/down/0001_init.down.sql`, `migrations/README.md`)
  - `openapi.yaml` (`/v1`, problem+json, idempotency, ETags, SSE, sync/export/delete/usage)
  - `schemas/*.json` (goal plan, ask answer, weekly review, briefing script, recap script, check-in feedback)
  - `prompts/manifest.json` + versioned prompt templates
  - `.env.example` (placeholders only)
  - `docs/SECURITY_BACKEND.md` (+ pane-1 section added to shared `docs/SECURITY.md`)
- Rust implementation scaffolding (owned):
  - `crates/adjnite-ai-gateway` — real Groq-only boundary: config fail-fast missing key, structured JSON chat (schema response_format + 1 repair retry + backoff), STT (`/audio/transcriptions`), TTS (`/audio/speech`), typed request/response models, no key logging. Unit test: banned-phrase guard.
  - `services/api` — Axum app: config loads `.env`, startup validates `GROQ_API_KEY`, `/health` + `/ready` handlers, all `/v1` contract routes registered and returning RFC9457 `application/problem+json` `501` stubs; problem mapper; domain/repo/ai/middleware module skeletons for Phase 1. Contract smoke tests added (`services/api/tests/contract_smoke.rs`).
  - `services/worker` — worker skeleton + job module stubs (ingestion/briefing/export).
- Fixed JSON BOM in `schemas/*.json` and `prompts/manifest.json` (now parse as valid JSON).

**In progress**
- Awaiting Pane 3 sync payload confirmation and Pane 2 SSE event confirmation (see `docs/team/REQUESTS.md`).

**Blocked (environment)**
- `cargo check/test` could not complete: local toolchain defaults to `stable-x86_64-pc-windows-gnu` but MinGW linker is broken (`ld.exe cannot find -lgcc_eh`, gcc-16.1.0); MSVC target exists but `link.exe` is not installed. `rustc/cargo` are installed (`C:\Users\bigem\.cargo\bin\cargo.exe`). Code was `cargo fmt`'d.

**Next (Phase 1/2)**
- DB pool + migrations runner, auth (email/Google/passkeys), real handlers, OpenAPI/code alignment, idempotency/ETag middleware.
- Sync push/pull DB logic after Pane 3 confirmation; ingestion/retrieval/AI gateway end-to-end + eval hooks for Pane 4.

**How to verify**
- Read contracts: `docs/ARCHITECTURE.md`, `openapi.yaml`, `migrations/0001_init.sql`, `schemas/*.json`, `prompts/manifest.json`.
- Secret check: `rg -n "GROQ_API_KEY=replace-with-groq-api-key|gsk_" .env.example docs crates services schemas prompts migrations openapi.yaml` (should only show placeholder).
- Compile/tests (healthy Rust toolchain): `cargo fmt --manifest-path services/api/Cargo.toml --check && cargo test --manifest-path crates/adjnite-ai-gateway/Cargo.toml && cargo test --manifest-path services/api/Cargo.toml`.

## pane 2 (web + design)
(no update from pane 1)

## pane 3 (rust core + android)
(no update from pane 1)

## pane 4 (quality + devops)
(no update from pane 1)

- Local Docker infra: `adjnite-postgres` + `adjnite-redis` running/healthy; migration `0001_init.sql` applied. MinIO image pull was blocked by registry access in this environment (no MinIO container started).
