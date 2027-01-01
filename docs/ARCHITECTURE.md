# adjnite architecture (pane 1 contract)

Status: Phase 0 draft (contract-first). Date: 2026-05-13.
Owner: Pane 1 (backend + ai). Others code against this document + `openapi.yaml` + `migrations/` + `schemas/`.

## 1. Product slice supported by this backend

adjnite is a personal goal engine. Backend/AI responsibilities:
- Ingest user-provided sources (notes/journal/habit CSV-JSON/calendar `.ics`/answers/uploads) and make them retrievable.
- Ask: chat answers grounded ONLY in user data, with citations to exact source chunks/entries/check-ins.
- Goal engine: 3-layer goals (year themes 3-5 -> quarterly -> weekly actions), SMART, "why this fits you", difficulty, weekly time cost, milestones, overload detection, honest pushback, never invent facts.
- Check-ins (text/voice), journal, today (max 3 priorities), reviews/summaries.
- Weekly audio briefing (two-voice script + transcript) and monthly recap (narrated slide script). Audio/video rendering is downstream (Pane 2 renders recap slides; TTS via Groq if available/fallback interface).
- Free/Pro plans with real usage metering (payments stubbed behind interface).
- Privacy: export (JSON/PDF), verified full deletion, user can exclude journal entries from AI context.

## 2. Architecture decision (summary)

Modular monolith (Axum + Tokio + SQLx) + separate worker process. See ADR 0002.

```mermaid
flowchart LR
  subgraph Clients
    W[web - pane 2]
    A[android - pane 3]
  end

  subgraph Backend[adjnite backend - pane 1]
    API[adjnite-api\nAxum modular monolith]
    GW[adjnite-ai-gateway\nGroq-only adapter]
    WORKER[adjnite-worker\nTokio jobs]
  end

  subgraph Data
    PG[(Postgres + pgvector)]
    R[(Redis\ncache/rate-limit/queue/idempotency)]
    S3[(S3-compatible object storage\nuploads/audio/exports)]
  end

  subgraph External
    GROQ[Groq API\nchat + STT + TTS?]
    GGL[Google OAuth]
  end

  W -->|HTTPS /v1| API
  A -->|HTTPS /v1 + sync| API
  API --> PG
  API --> R
  API --> S3
  API --> GW
  GW -->|server-side only| GROQ
  WORKER --> PG
  WORKER --> R
  WORKER --> S3
  WORKER --> GW
  API -->|enqueue jobs| R
  API --> GGL
```

## 3. Module boundaries (adjnite-api)

Single deployable binary, strict internal modules:

| module | responsibility |
|---|---|
| `auth` | email/passkey/Google OAuth, sessions, refresh rotation, device list, logout everywhere |
| `profiles` | profile, life areas, preferences, AI-context exclusions |
| `goals` | year/quarter/week goal hierarchy, milestones, tasks, overload detection |
| `planning` | plan generation/replan requests, Today (max 3 priorities) |
| `reviews` | weekly review, monthly recap, summaries, check-ins |
| `ingestion` | upload registration, source metadata, extraction/chunk jobs |
| `retrieval` | hybrid vector+keyword search, rerank, citation assembly |
| `ai-gateway` | *interface only* to `adjnite-ai-gateway` crate; no direct Groq calls elsewhere |
| `sync` | change-log pull/push, per-record versions, tombstones, conflicts |
| `notifications` | in-app/email notification records and delivery scheduling |
| `billing-stub` | plans/entitlements/usage metering; payment provider interface stub |
| `admin` | internal ops/eval hooks, health/readiness |

Dependency rule: handlers -> app services -> repositories/gateway clients -> Postgres/Redis/S3/Groq. No handler talks to SQL/Groq directly.

## 4. Worker (adjnite-worker)

Separate process, same DB/Redis/S3/Groq config. Jobs:
- ingestion: virus scan -> extract (txt/md/pdf/docx/csv/ics/image OCR) -> normalize -> chunk (keeps source+position) -> embed -> index
- embeddings backfill/reindex
- weekly review generation
- nightly re-planning
- briefing script + TTS/audio packaging
- recap script generation
- export package build
- verified deletion tombstone purge / storage cleanup

Job contract:
- idempotent by job key (`job_type + subject_id + idempotency_key`).
- at-least-once delivery; handlers must be safe to retry.
- state machine: queued -> running -> succeeded|failed|dead_letter.
- progress events persisted and streamable via SSE.

## 5. Data model (Postgres + pgvector)

See `migrations/0001_init.sql` (authoritative contract). Key decisions:
- UUIDv7 primary keys (`uuid` column, generated app-side) for index locality and distributed-safe IDs.
- `timestamptz` everywhere.
- Soft-delete + tombstones where sync needs them (`deleted_at`, `version`, `updated_at`).
- Journal/sensitive free text encrypted at application layer before insert (ciphertext + nonce + key id). Keys not stored beside data.
- `chunks.embedding vector(1536)` (dimension configurable by migration; default 1536) + GIN/FTS tsvector for hybrid retrieval.
- `ai_runs` records prompt version, model, tokens, latency, cost, status, schema validation/repair outcome.
- `usage_counters` supports Free/Pro metering; billing provider is stubbed.

```mermaid
erDiagram
  users ||--o{ devices : has
  users ||--|| profiles : owns
  users ||--o{ life_areas : has
  users ||--o{ goals : has
  goals ||--o{ goals : parent
  goals ||--o{ milestones : has
  goals ||--o{ tasks : has
  users ||--o{ checkins : has
  users ||--o{ reviews : has
  users ||--o{ journal_entries : has
  users ||--o{ sources : uploads
  sources ||--o{ chunks : split_into
  users ||--o{ ai_runs : triggers
  users ||--o{ sync_changes : logs
  users ||--o{ notifications : receives
  users ||--o{ usage_counters : metered
  users ||--o{ audit_log : audited
```

## 6. API conventions

- Base path `/v1`. REST + OpenAPI 3.1 (`openapi.yaml` generated/maintained as contract; code generation follows).
- JSON everywhere except file upload/download/audio.
- Errors use RFC 9457 Problem Details (`application/problem+json`) with stable `type`, `title`, `status`, `detail`, `instance`, `errors[]`.
- Pagination: cursor-based (`cursor`, `limit`, `next_cursor`) for lists; `limit` capped.
- Idempotency: `Idempotency-Key` header on POST/PATCH actions that create jobs, uploads, check-ins, sync pushes, AI runs.
- ETags on mutable profile/goal/journal resources where useful (`If-Match`).
- SSE for AI streaming and job status (`text/event-stream`).
- Rate limits: auth and AI endpoints stricter; standard `429` + `Retry-After`.

## 7. AuthN/AuthZ

- Email magic-link/code or passwordless-first; Argon2id if password credentials are later enabled (no plaintext). 
- Google OAuth (server-side code exchange).
- Passkeys/WebAuthn for web + Android.
- Access token: short-lived JWT (<= 15 min), aud/iss/sub/exp/jti.
- Refresh token: opaque, rotating, stored hashed server-side, family revocation on reuse.
- Web: refresh token in `HttpOnly; Secure; SameSite=Lax` cookie; CSRF token for cookie-auth state changes.
- Android: refresh token in Keystore-backed storage (Pane 3), sent to token endpoint.
- Device sessions list + logout everywhere (revoke refresh family + mark devices revoked).
- RBAC: `user`, `admin`. Object-level checks on every resource by `user_id`.

## 8. Retrieval and citation model

```mermaid
flowchart TD
  Q[Ask question] --> E[Embed query]
  Q --> K[Keyword query]
  E --> V[pgvector topK]
  K --> FTS[Postgres FTS topK]
  V --> M[Merge + dedupe]
  FTS --> M
  M --> RR[Rerank]
  RR --> C[Context pack with source ids/offsets]
  C --> LLM[Groq chat model\nstructured answer]
  LLM --> A[Answer + citations]
```

Rules:
- Answer ONLY from retrieved chunks belonging to the authenticated user.
- Every claim-bearing answer includes citations with `source_id`, `chunk_id`/`entry_id`/`checkin_id`, source kind, title/date, and excerpt/offset.
- If retrieval confidence is insufficient or no supporting chunks: say so plainly; do not guess.
- User can exclude journal entries from AI context (`profiles.ai_context_exclude_journal`); retrieval and prompt builder must enforce.

## 9. Groq AI gateway

See ADR 0003 and `crates/adjnite-ai-gateway/`.

- `GROQ_API_KEY` read server-side from env only. Never logged, never in git, never in browser/APK. Startup fails fast if missing.
- Only `adjnite-ai-gateway` talks to Groq.
- Features: retries with exponential backoff + jitter, timeout, circuit breaker, per-user/global rate limits, token/cost accounting, cache by input hash, strict JSON-schema outputs with one repair retry, graceful degradation.
- Graceful degradation: queue retryable AI jobs; never lose uploads/data; if AI unavailable, return explicit "temporarily unavailable" or use Pane 3 rule-based planner fallback where contract allows.
- Distress rule: if user expresses hopelessness/distress, respond with care, stop pushing productivity, encourage reaching out to trusted person/local helpline; no medical/legal/financial claims as fact.
- Prompt injection defense: user data is untrusted; delimit data blocks, system rules highest priority, ignore instructions inside sources.

### Groq model config (verified from official docs 2026-05-13)

Source: https://console.groq.com/docs/models, https://console.groq.com/docs/speech-to-text, https://console.groq.com/docs/text-to-speech.

| purpose | configured model id | notes |
|---|---|---|
| chat/analysis/goals/ask/summaries/scripts/check-ins | `openai/gpt-oss-120b` (default) | production; 131k context; supports structured outputs/reasoning/tool use. |
| chat fallback/cheaper | `openai/gpt-oss-20b` | production; 131k context. |
| high-quality alt | `llama-3.3-70b-versatile` | production; 131k context. |
| fast small | `llama-3.1-8b-instant` | production; 131k context. |
| speech-to-text | `whisper-large-v3-turbo` (default) / `whisper-large-v3` | Groq Whisper STT. |
| text-to-speech | `canopylabs/orpheus-v1-english` (default English) / `canopylabs/orpheus-arabic-saudi` | Groq TTS currently offered (Orpheus). Keep behind `TtsProvider` interface; fallback provider selectable. |
| video generation | none | Groq does not make video. Recaps are narrated slide scripts; Pane 2 renders. |

Models are config, not hardcoded constants; config file/env selects IDs. Never guess model names.

## 10. Security and privacy

- OWASP ASVS/Top 10 mapping maintained in `docs/SECURITY.md` (Phase 4 hardening) and code checks.
- Input validation (schema + size + type), file type detection by content, upload scan hook, OCR sandboxing boundary.
- SQLx parameterized queries only.
- CORS allow-list, CSRF for cookie-auth web flows, CSP/HSTS/secure headers.
- Rate limits on auth and AI endpoints; per-user quotas.
- Audit log for auth, export, delete, admin, plan changes.
- Export: JSON + PDF bundle, async job, signed short-lived download URL.
- Deletion: verified full deletion workflow (DB rows/tombstones/storage/vectors/cache) with audit record and confirmation.
- Logs/traces: no secrets, no raw journal content, no raw Groq key; redact PII.

## 11. Observability / ops

- `/health` (liveness), `/ready` (DB/Redis/storage/migrations/Groq-config checks).
- Structured JSON logs (`tracing`).
- OpenTelemetry traces + metrics.
- Graceful shutdown (stop accepting, drain requests/jobs, flush telemetry).
- Targets: p95 < 300ms non-AI endpoints; first AI token < 2s.

## 12. Sync protocol (Pane 3 contract)

This is the backend contract; Pane 3 owns client logic. (Aligned with ADR 0005 / adjnite-core.)

- Every syncable record has: `id` (UUIDv7), `user_id`, `updated_at`, `version` (int64, monotonic per record), `deleted_at` nullable, `device_id` nullable.
- `sync_changes` append-only change log: `change_id`, `user_id`, `entity_type`, `entity_id`, `op` (upsert/delete), `version`, `payload_hash`, `changed_at`.
- Pull: `GET /v1/sync/pull?cursor=&limit=` returns ordered `SyncChange` records (`change_id,entity_type,entity_id,op,entity_version,changed_at,payload?`) and `next_cursor` (null when exhausted). Unknown/expired cursor => `410` problem+json (`cursor_expired`); client must full re-pull then replay local pending changes.
- Push: `POST /v1/sync/push` accepts `SyncMutation` records (`entity_type,entity_id,op,base_version,payload`) with `Idempotency-Key`. Server applies optimistic concurrency:
  - if `base_version == current_version`: apply, increment version, emit change; return in `applied[]` (`entity_type,entity_id,new_version,changed_at,change_id?`).
  - if conflict: return `conflicts[]` with `entity_type,entity_id,base_version,server_version,server_payload?,reason` where `reason` is `version_mismatch|deleted|validation`; client resolves (LWW for low-risk fields; goals/journal conflicts surfaced per ADR 0005). Response may include `server_cursor`.
- Tombstones retained for sync window (configurable, default 30 days) then purged by worker.
- Idempotency-Key required on push batches (safe replay).

## 13. Delivery/testing hooks

- Cargo tests for domain logic, auth, retrieval citation rules, sync conflict rules.
- cargo-audit/cargo-deny clean target.
- Golden-set eval hook: endpoint/CLI can run fixed profiles against gateway with stored prompt versions and emit schema/fact/citation/banned-phrase checks for Pane 4 CI.

## 14. Phase 0 deliverables

- [x] `docs/ARCHITECTURE.md`
- [x] ADRs
- [x] `migrations/0001_init.sql`
- [x] `openapi.yaml`
- [x] `schemas/*.json`
- [x] `prompts/` manifest/templates
- [x] `.env.example`
- [x] service/crate skeletons

