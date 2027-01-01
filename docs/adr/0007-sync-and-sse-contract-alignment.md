# ADR 0007: Sync and SSE contract alignment (Phase 0)

- Status: accepted
- Date: 2026-05-13
- Owners: pane 1 (backend + ai)

## Context

Phase 0 produced the initial OpenAPI sync/SSE contract. Pane 3 published ADR 0005 and `adjnite-core` sync types with concrete field names and conflict semantics. Pane 2 asked for stable Ask/job SSE event names/payloads. The contracts needed explicit alignment before Phase 1/2 implementation.

## Decision

### Sync (aligns with ADR 0005 / adjnite-core)

- `SyncChange` (pull): `change_id, entity_type, entity_id, op, entity_version, changed_at, payload?`.
- `SyncMutation` (push): `entity_type, entity_id, op, base_version, payload`; request includes `device_id` and optional `last_pulled_cursor` (diagnostic).
- `SyncPushResponse`: `applied[]`, `conflicts[]`, optional `server_cursor`.
- `SyncApplied`: `entity_type, entity_id, new_version, change_id, changed_at?`.
- `SyncConflict`: `entity_type, entity_id, base_version, server_version, server_payload?, reason` where reason is `version_mismatch | deleted | validation`.
- Pull cursor expired/unknown => HTTP `410` with RFC9457 `application/problem+json` (problem `type` indicates `cursor_expired`); client performs full re-pull and replays local pending changes.
- Idempotency-Key required on push; safe replay returns same result.

### Ask SSE (`POST /v1/ask`, `text/event-stream`)

Events (`event:` name, `data:` JSON):
- `meta`: `{"request_id","conversation_id","model","prompt_version"}` (first)
- `token`: `{"delta":"..."}` (0..n)
- `citation`: `{"citation": <AskCitation>}` (0..n)
- `final`: full object matching `schemas/ask-answer.schema.json` (exactly once on success, authoritative)
- `error`: RFC9457 Problem JSON (terminal)
- `done`: `{}` (terminal)

### Job SSE (`GET /v1/jobs/{job_id}/events`)

Events:
- `status`: `{"job_id","type","status","progress","updated_at"}` (first + transitions)
- `progress`: `{"job_id","progress","message"?}` (optional)
- `result`: `{"job_id","status":"succeeded","result":<object>}` (terminal success)
- `error`: RFC9457 Problem JSON (terminal failure)
- `done`: `{}` (terminal)

Status enum: `queued|running|succeeded|failed|dead_letter`.

## Consequences

- Pane 2/3 can codegen/mock against stable names.
- Server implementation must emit these exact event names and JSON shapes.
- Any breaking change requires a new ADR + CHANGES entry.
