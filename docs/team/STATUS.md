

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

**Task 3 done (B. Worker, durable jobs)**
- ADR: `docs/adr/0008-job-queue-postgres-skip-locked.md` (Postgres `FOR UPDATE SKIP LOCKED` chosen over Redis streams; includes transactional-enqueue/durability/ops/retry/DLQ/observability/scale comparison + move-to-Redis-streams conditions). `docs/adr/README.md` updated.
- Schema: `migrations/0002_jobs.sql` + `migrations/down/0002_jobs.down.sql` (jobs table: id UUIDv7, type, payload jsonb, status queued/running/succeeded/failed/dead(+dead_letter compat), attempts/max_attempts, run_at, locked_until/locked_by, idempotency_key unique per type, owner_user_id, last_error, timestamps; claim/reclaim/status indexes; updated_at trigger). Applied to local Postgres.
- Code: new `crates/adjnite-jobs` shared module (enqueue/idempotent enqueue_tx, SKIP LOCKED batch claim, visibility-timeout reclaim, exponential backoff+jitter, dead-letter after max_attempts, list/requeue dead, heartbeat lock extension, graceful shutdown, queue metrics; handlers `echo`/`fail_n_times`/`sleep`). `services/worker` now real queue worker (poll/claim/dispatch, SIGTERM/Ctrl-C graceful drain, structured logs/metrics). `services/api` exposes temporary admin/dev-seam job endpoints + SSE: `POST /v1/jobs` enqueue, `GET /v1/jobs`, `GET /v1/jobs/{id}`, `POST /v1/jobs/{id}/requeue`, `GET /v1/jobs/{id}/events` (polling SSE, authz via owner header/admin token seam, terminal close). `openapi.yaml` updated.
- Verify (WSL, real local Postgres): `cargo test --manifest-path crates/adjnite-jobs/Cargo.toml -- --test-threads=1` => 7 passed (idempotent enqueue, two workers no double-run, crash recovery via lock expiry, backoff bounds, dead-letter after max attempts, requeue dead, graceful shutdown stops claiming/in-flight completes). `cargo test --manifest-path services/api/Cargo.toml` => 2 unit + 4 integration passed (incl. jobs enqueue/get/SSE + authz). `cargo check --manifest-path services/worker/Cargo.toml` PASS. `cargo fmt --manifest-path crates/adjnite-jobs/Cargo.toml -- --check` + worker/api fmt PASS.

**Handoff (next: Task 4, auth/C area) — STOP at B->C boundary**
- Durable job queue is in place (Postgres SKIP LOCKED) with real-DB tests + SSE job status; worker/API share `adjnite-jobs`. Job endpoints are an explicit temporary auth seam (owner/admin-token/local) and must be replaced by real auth in Task 4.
- Next: Task 4 auth (email + Google + passkeys, rotating refresh tokens, device list), integration tests on real Postgres, update OpenAPI. Do not start Task 4 work in this turn beyond this handoff.
- 3-line handoff: switching to C. Backend/Auth next; queue/worker/SSE contract is done and tested; job auth is temporary seam only (Task 4 replaces it).