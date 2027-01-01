# adjnite integration checkpoints

Quality pane owns integration checkpoints. Merge order: **backend > core > web > android > quality**.
No next phase starts until checkpoint is green (or explicit accepted risk is recorded by owner).

## Phase 0 checkpoint (2026-06-10)

- **Status:** YELLOW (scaffold published; compose config validated; postgres+redis brought up healthy; MinIO image pull blocked by local Docker registry access)
- **Scope:** monorepo scaffold, docker-compose, CI skeleton, team/docs baseline
- **Merge order applied:** N/A (parallel pane work in same workspace; no git merges performed)

### Checks

| Check | Result | Evidence | Notes |
|---|---|---|---|
| Required scaffold files present | PASS | file creation in repo | README/Makefile/docker-compose/.env.example/docs/team/*/workflows created |
| `.env.example` placeholders only (no real secrets) | PASS | manual inspection | `GROQ_API_KEY=replace-with-groq-api-key`; no real keys committed |
| Config validation script (local) | PASS | `powershell -ExecutionPolicy Bypass -File ./scripts/validate-config.ps1 -EnvFile <temp copy of .env.example>` | Output: `adjnite config: ok (..., env=local)` with expected placeholder warning for GROQ key |
| Docker Compose config validates | PASS | `docker compose config --quiet` | Exit code 0 |
| `make dev` brings up infra | PARTIAL | `docker compose --env-file .env.example up -d adjnite-postgres adjnite-redis` (from temp copy to avoid WSL mount issue) | `adjnite-postgres` healthy, `adjnite-redis` healthy. Postgres extensions verified: `pgcrypto`, `uuid-ossp`, `vector`. |
| MinIO bring-up | BLOCKED | `docker pull minio/minio:*` / `quay.io/minio/minio:*` denied in this environment | Docker Hub/Quay access denied from this machine (`pull access denied` / 401). Compose includes `adjnite-minio` service; verify on a machine with registry access. |
| CI workflows syntax/structure | PASS (static) | files reviewed | GitHub Actions is source of truth on push |
| Other panes merged | N/A | parallel workspace activity observed | Pane 2 published design/tokens/web scaffold; Pane 1 touched `.env.example` (reconciled) |

### What broke

- **MinIO image pull blocked:** this environment could not pull `minio/minio` tags (access denied). Postgres/redis pulled and ran successfully.
- **WSL bind-mount path issue from Windows Docker context:** direct `docker compose` from the Windows path to the WSL UNC path failed with `distro-services/ubuntu.sock` mount error; workaround was running compose from a temp Windows copy. Running from inside WSL with Docker WSL integration enabled should work; also works from a native Linux/Windows checkout.
- **Env contract conflict (resolved for scaffold):** Pane 1 overwrote `.env.example` with different names/ports; quality reconciled superset (R-005).
- **Shared team docs overwritten by Pane 2:** STATUS/REQUESTS merged back; panes must append only their sections.

### Who owns fix

- Quality pane: verify MinIO on a machine with Docker Hub/Quay access; consider pinning a confirmed-accessible MinIO image/tag in ADR/update.
- Pane 1: confirm canonical env contract (R-005) and publish OpenAPI/health endpoint.
- All panes: follow team-doc section ownership.

### Exit criteria for Phase 0

- [x] Scaffold/layout published
- [x] CI skeleton published
- [x] Team docs published
- [x] `.env.example` placeholders only
- [x] `docker compose config` passes in Docker-enabled environment
- [x] Postgres (pgvector) + Redis brought up healthy locally
- [ ] MinIO brought up locally (blocked by image registry access in this environment)

## Next checkpoint

Phase 1: lint/test pipelines active per stack, threat model deepened, eval harness skeleton wired.