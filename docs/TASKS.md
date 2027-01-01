# adjnite tasks (single-agent queue)

> Memory file. Update after EVERY task. If context is lost, rebuild from here.
> Rule: one task at a time. Definition of done = code + tests pass + lint/types pass + OpenAPI updated if API changed + TASKS.md and STATUS.md updated. Never claim works unless ran.

## Current snapshot (2027-01-01, Step 0)

- **Brand:** `adjnite` (always lowercase).
- **Running now (local):** web on :3000 (Next.js dev), API on :4000 (Rust, connected to Postgres+Redis), Postgres+Redis Docker healthy. MinIO not running (registry pull denied for `minio/minio`; see Task 1).
- **Verified this session:**
  - `cargo test -p adjnite-core` PASS (5+4+5 = 14 tests across 3 test bins)
  - `cargo test -p adjnite-ai-gateway` PASS (3 tests)
  - `cargo test -p adjnite-api` PASS (2 unit + 2 integration contract smoke; uses real local Postgres/Redis)
  - `cargo check -p adjnite-worker` PASS
  - `apps/web`: `npm run lint` PASS (no warnings/errors). No `npm test` script yet.
  - `make dev` FAILS (see blockers): `scripts/validate-config.sh` sources `.env` in a way that breaks under `sh` (`.env: not found`) AND expects `ADJNITE_MINIO_*`/`ADJNITE_AUTH_SECRET` vars that don't exist in `.env`/`.env.example` (actual vars are `ADJNITE_S3_*`); MinIO image pull denied (`minio/minio` access denied) so compose minio can't start.
- **Known blockers:** MinIO image pull denied here; most /v1 endpoints are 501 stubs (only demo/meta/health/ready real); worker has no real queue; Play Store signing is manual (owner); native Windows MSVC `link.exe` missing (work in WSL).
- **Key contracts:** `openapi.yaml` (/v1), `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, ADRs 0001-0007, `migrations/0001_init.sql`, `schemas/*.json`.

## Queue

| # | Area | Task | Status | Notes / verify |
|---:|---|---|---|---|
| 0 | docs | Read context, run tests + `make dev`, create TASKS.md | done | Tests pass; `make dev` issues recorded above. |
| 1 | A. Storage | Storage trait + two backends: S3-compatible (MinIO/prod) and local filesystem (dev fallback), chosen by `ADJNITE_STORAGE_BACKEND`. Same test suite runs against both. | done | Added `crates/adjnite-storage` (`ObjectStorage` trait, `FsStorage`, `S3Storage`, config/env). Verify: `cargo test --manifest-path crates/adjnite-storage/Cargo.toml` => 6 passed (fs contract + disk + config + s3-contract test is gated by `ADJNITE_TEST_S3=1`). |
| 2 | A. Storage | docker-compose: try `quay.io/minio/minio`; add a "no-s3" profile that runs without MinIO on fs backend; `make dev` picks the working path. Fix validate-config/make dev. README: add WSL setup (Rust, Android SDK, NDK inside WSL). | done | Switched MinIO to `quay.io/minio/minio` under `s3` profile (+ init); default `make dev` brings up postgres+redis only (fs/no-s3). Fixed `validate-config.sh` (sh `./.env` sourcing + fs-vs-s3 var rules + AUTH_SECRET warning-in-local) and `validate-config.ps1`. Makefile prefers `docker.exe` fallback for WSL-without-integration and tolerates no-recreate. `.env.example`/README updated (storage backend + WSL setup). Verify: `make validate-config` => ok (env=local, storage=fs); `make dev` => exited 0 and picked fs/no-s3 path (postgres+redis running/healthy). |
| 3 | B. Worker | ADR: Redis streams vs Postgres SKIP LOCKED. Implement durable jobs with retries, exponential backoff, dead-letter, idempotency keys, visibility timeouts, graceful shutdown, and job status over SSE. Tests for each. | done | ADR `docs/adr/0008-job-queue-postgres-skip-locked.md`. Added `crates/adjnite-jobs` (queue + worker loop + handlers), `migrations/0002_jobs.sql` (+down), worker uses real queue, API job endpoints + SSE (`/v1/jobs`, `/v1/jobs/{id}`, `/v1/jobs/{id}/events`, `/v1/jobs/{id}/requeue`) + `openapi.yaml` updated. Verify (WSL, real Postgres): `cargo test --manifest-path crates/adjnite-jobs/Cargo.toml -- --test-threads=1` => 7 passed; `cargo test --manifest-path services/api/Cargo.toml` => 4 unit/integration passed incl. jobs SSE+auth tests; `cargo check --manifest-path services/worker/Cargo.toml` PASS; `cargo fmt --check` PASS (jobs/api/worker). |
| 4 | C. Backend | auth (email + Google + passkeys, rotating refresh tokens, device list) | todo | Integration tests on real Postgres; OpenAPI updated. |
| 5 | C. Backend | profiles | todo | Integration tests; OpenAPI updated. |
| 6 | C. Backend | goals and milestones (3-layer hierarchy) | todo | Integration tests; OpenAPI updated. |
| 7 | C. Backend | check-ins and reviews | todo | Integration tests; OpenAPI updated. |
| 8 | C. Backend | notes and journal (application-level encryption) | todo | Integration tests; OpenAPI updated. |
| 9 | C. Backend | sync endpoints (change-log, per-record versions, tombstones) | todo | Integration tests; OpenAPI updated. |
| 10 | C. Backend | sources upload + ingestion jobs (extract > chunk > embed > index) | todo | Integration tests; OpenAPI updated. |
| 11 | C. Backend | AI gateway (retries, circuit breaker, rate limits, cost tracking, JSON-schema outputs, fallback plan from adjnite-core) | todo | Integration tests; OpenAPI updated. |
| 12 | C. Backend | goal generation + Ask with citations (answers only from my data) | todo | Integration tests; OpenAPI updated. |
| 13 | C. Backend | briefings and recaps (script generation, STT/TTS interfaces) | todo | Integration tests; OpenAPI updated. |
| 14 | C. Backend | usage metering for Free/Pro | todo | Integration tests; OpenAPI updated. |
| 15 | C. Backend | export and full account deletion | todo | Integration tests; OpenAPI updated. |
| 16 | D. Web | Replace mocks with generated API client, one screen per task: onboarding, Today, goals dashboard, Ask, check-in, briefing player, journal, settings. | todo | Split per screen; verify each against real API. |
| 17 | D. Web | Marketing site gaps, SEO, PWA, accessibility, Lighthouse 90+, unslop pass. | todo | Real Lighthouse/axe evidence. |
| 18 | E. Android | Sync against real API, offline flows, notifications, background audio. | todo | Device/emulator evidence; note unverified if no device. |
| 19 | E. Android | Release signing script reading keystore path/passwords from env vars only; apksigner verify step; Play App Signing checklist. Owner supplies real keystore. | todo | Script + verify step; no secrets in git. |
| 20 | F. Hardening | Threat-model review, golden-set evals in CI, load tests (p95 < 300 ms), axe, backup restore drill, runbooks, final readiness report stating plainly anything unverified. | todo | Real evidence for each claim. |

## How to resume

1. Read this file + `docs/team/STATUS.md`.
2. Pick the first `todo`/`doing` task (currently #1).
3. Do it (one task), verify, commit (`feat(...): ...`), mark done here, add handoff note to STATUS.md.
