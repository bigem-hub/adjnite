# ADR 0008: Job queue on Postgres (`FOR UPDATE SKIP LOCKED`)

- Status: accepted
- Date: 2027-01-01
- Owners: single-agent (worker/backend)

## Context

adjnite needs a durable background job queue for ingestion, embeddings, briefings/recaps, exports, deletions, and other async work. Requirements (Task 3): transactional enqueue with business data, crash recovery, retry with exponential backoff + jitter, dead-letter after max attempts, idempotency keys, visibility timeouts/lock reclaim, graceful shutdown, job status observable over SSE, and simple operations at ~10k MAU with a path to 10x.

Current stack already runs Postgres (source of truth) and Redis (cache/rate limits). The worker is a separate Rust process (`services/worker`); API enqueues jobs.

## Options considered

### A) Postgres jobs table + `FOR UPDATE SKIP LOCKED` (chosen)

- **How:** `jobs` table; workers claim a batch with `SELECT ... WHERE status='queued' AND run_at <= now() ORDER BY run_at FOR UPDATE SKIP LOCKED LIMIT $n`, then mark `running` + set `locked_until`/`locked_by`. Reclaim when `locked_until < now()`.
- **Transactional enqueue:** yes - insert job in the same DB transaction as the business write (e.g. source upload row + ingestion job). No dual-write.
- **Durability/crash recovery:** Postgres WAL durability. A crashed worker leaves `running` rows whose `locked_until` expires; next poll reclaims them. No lost acknowledged jobs.
- **Retry/delay/dead-letter:** natural columns (`attempts`, `max_attempts`, `run_at` for backoff, `status='dead'`, `last_error`). Requeue = reset status/run_at.
- **Operational complexity:** low - no extra broker. Same backup/restore, migrations, metrics, and runbooks as the main DB.
- **Observability:** SQL queries for queue depth/age/failures/dead jobs; structured worker logs/metrics; SSE status stream can poll/listen against DB state.
- **Scale (10k MAU, path to 10x):** adequate. Job volume is low (user-triggered ingestion/exports/briefings), not a high-throughput event bus. Index on `(status, run_at)` / partial indexes keeps claim cheap. At 10x we can add more worker processes (SKIP LOCKED prevents double-claim), partition/archive old rows, and tune poll interval/batch size.

### B) Redis Streams

- **How:** XADD/XREADGROUP consumer groups, PEL for pending, XCLAIM/XAUTOCLAIM for stuck messages.
- **Transactional enqueue:** weaker - enqueue is a separate Redis write; needs outbox pattern to be atomic with Postgres business data.
- **Durability/crash recovery:** Redis AOF/RDB is durable but weaker than Postgres for "job is the record of work"; crash semantics depend on ack timing and Redis persistence config. PEL reclaim works but is another moving part.
- **Retry/delay/dead-letter:** no native delay/backoff/DLQ; requires delayed-set pattern or extra streams/keys. Dead-letter/requeue tooling is custom.
- **Operational complexity:** higher - Redis becomes a second job system of record (in addition to cache/rate-limit role), with consumer-group state, pending-entry management, and replay/outbox concerns.
- **Observability:** good primitives (XINFO/XPENDING) but split across Redis and Postgres.
- **Scale:** excellent throughput for event streams; more than we need now.

## Decision

Use **Postgres `jobs` table + `FOR UPDATE SKIP LOCKED`** as the job queue (Option A). Redis remains for cache/rate limits only.

Job status stream (`GET /v1/jobs/{id}/events`) uses **short polling of the jobs row** (1s interval, immediate emit on change, terminal-state close) rather than `LISTEN/NOTIFY`. Justification: polling is simple, works across API instances without a shared notify listener lifecycle, is correct after reconnect, and is sufficient at current scale; the poll query is a single indexed PK lookup. We can add LISTEN/NOTIFY as an optimization later without changing the API contract.

## Consequences

- Single transactional source of truth for business data + job enqueue.
- Simple crash recovery via `locked_until` visibility timeout reclaim.
- Worker and API share a small jobs module/crate for enqueue/claim/state transitions.
- Need DB indexes for claim/reclaim queries and periodic cleanup/retention for old succeeded jobs (later).
- Polling SSE is slightly higher latency (<= poll interval) than push; acceptable for job status.

## Revisit conditions (move to Redis streams / dedicated broker)

Move off Postgres queue when one or more are true:
- sustained queue throughput or contention makes claim polling/index scans a measured DB bottleneck (not just hypothetical);
- we need sub-second fanout/job event push semantics beyond simple status polling;
- we need multi-region/partitioned job routing that Postgres queue tables handle poorly;
- job volume grows to where retention/cleanup competes materially with product queries (even after partitioning/archival).

Migration path: keep the `jobs` table as the audit/outbox record; publish to Redis stream (or SQS/NATS) from an outbox dispatcher; switch workers to stream consumers. Because enqueue goes through one shared module, the change is localized.
