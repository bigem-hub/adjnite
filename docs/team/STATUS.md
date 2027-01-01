

## single-agent (all roles) ? 2027-01-01 (Step 0 + Task 1)
**Phase:** Step 0 context rebuilt; Task 1 (storage abstraction) done

**Step 0 (verified)**
- Read: `docs/ARCHITECTURE.md`, `openapi.yaml`, `docs/DESIGN.md`, `docs/adr/*`, `docs/team/STATUS.md`, repo tree.
- Tests (WSL, `$HOME/.cargo/bin`): `adjnite-core` PASS (14 tests, 3 bins); `adjnite-ai-gateway` PASS (3); `adjnite-api` PASS (2 unit + 2 integration contract smoke; uses real local Postgres/Redis); `adjnite-worker` `cargo check` PASS.
- Web: `apps/web npm run lint` PASS. No `npm test` script.
- `make dev` FAILS on this machine: `scripts/validate-config.sh` uses `sh .env` which breaks (`.env: not found`) and expects `ADJNITE_MINIO_*`/`ADJNITE_AUTH_SECRET` names not present in `.env`/`.env.example` (actual names are `ADJNITE_S3_*`); MinIO image pull denied (`minio/minio` access denied). Postgres+Redis already healthy.
- Created `docs/TASKS.md` (numbered queue, memory file).

**Task 1 done (A. Storage)**
- Added `crates/adjnite-storage` crate: `ObjectStorage` trait + `FsStorage` (local fs, dev fallback) + `S3Storage` (S3-compatible/MinIO via `object_store`) + config (`ADJNITE_STORAGE_BACKEND=fs|s3`, fs root, S3 endpoint/bucket/creds/path-style).
- Same contract test suite runs against fs backend; S3 contract test is gated (`ADJNITE_TEST_S3=1` + S3 env) so it runs when MinIO/S3 is available.
- Verify: `cargo test --manifest-path crates/adjnite-storage/Cargo.toml` => 6 passed, 0 failed.

**Task 2 done (A. Storage/infra)**
- `docker-compose.yml`: MinIO uses `quay.io/minio/minio` behind `s3` profile + `adjnite-minio-init`; default path is no-s3 (postgres+redis only). API/worker no longer depend on MinIO; storage env/volume wired (`ADJNITE_STORAGE_BACKEND`, `ADJNITE_STORAGE_FS_ROOT`).
- `scripts/validate-config.sh`: fixed `sh` sourcing (`. "./$ENV_FILE"`), accepts `fs` (default) vs `s3` requirements, accepts `ADJNITE_S3_*` or legacy `ADJNITE_MINIO_*`, warns (not fails) on missing `ADJNITE_AUTH_SECRET` in local. `validate-config.ps1` updated to match.
- `Makefile`: `make dev` picks working path (fs => postgres+redis; s3 => +minio profile); added `dev-s3`; `docker.exe` fallback for WSL; no-recreate fallback.
- `.env.example` + `README.md`: documented storage backend default (fs) and WSL setup (Rust/Android SDK/NDK).
- Verify: `make validate-config` => `adjnite config: ok (.env, env=local, storage=fs)` (warns only about missing AUTH_SECRET in local). `make dev` => success (exit 0), picked fs/no-s3 path; postgres+redis running/healthy. `docker compose config --services` shows postgres/redis by default; `--profile s3` adds minio+init.

**Handoff (next: Task 3, worker/B area)**
- Storage abstraction + no-s3 local dev path are in place (MinIO optional via `s3` profile). API/worker not yet using storage crate. Next task: ADR (Redis streams vs Postgres SKIP LOCKED) + durable worker queue (retries/backoff/dead-letter/idempotency/visibility timeout/graceful shutdown/job status over SSE) with tests. 3-line note: switching to B. Worker next; no API contract change yet; keep worker/API behavior compatible with existing /ready and demo endpoints.

﻿# adjnite team status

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