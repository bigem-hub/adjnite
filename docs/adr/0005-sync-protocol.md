# ADR 0005: Offline Sync Protocol (adjnite-core / Android)

- Status: accepted (Phase 0 contract, owned by Pane 3)
- Date: 2027-01-01
- Owners: pane 3 (rust core + android)

## Context

adjnite must work offline (read + check-off), sync in background, and never lose data after long offline periods. The API contract (Pane 1 `openapi.yaml`) exposes `/v1/sync/pull` and `/v1/sync/push` with cursor-based change-log semantics. Android and core must define the client-side protocol: record versioning, conflict resolution, tombstones, retry, and journal merge.

Constraints:
- Core is pure Rust, no I/O.
- No secrets in APK; app talks only to `/v1`.
- Server is authoritative for auth/quotas but clients create data offline.
- AI is optional; sync must not depend on AI.

## Decision

### 1. Change-log model

Every mutable entity carries:
- `id` (UUIDv4 client-generated; stable across devices)
- `version` (`u64`, monotonic per record, incremented on every local mutation)
- `updated_at` (UTC RFC3339)
- `deleted_at` (nullable; set for tombstones)

Sync payload is an ordered list of `ChangeEnvelope<T>`:

```json
{
  "entity": "task",
  "entity_id": "uuid",
  "op": "upsert|delete",
  "version": 3,
  "updated_at": "2027-01-01T12:00:00Z",
  "deleted_at": null,
  "payload": { /* full record */ }
}
```

`op=delete` requires `deleted_at` and may omit payload. Tombstones are retained until all known devices have pulled past the delete cursor (server policy; client keeps local tombstone until confirmed).

### 2. Cursors

- `pull` request: `cursor` (opaque server cursor, string) + `limit`.
- `pull` response: `changes[]`, `server_cursor`, `next_cursor?`.
- Client stores `last_pulled_cursor` durably in SQLite after a pull batch is fully applied locally.
- `push` request includes `device_id`, `last_pulled_cursor` (for diagnostics/staleness), and `changes[]`.
- Server acknowledges accepted changes and returns conflicts.

### 3. Conflict resolution (field-level LWW)

Default rule for structured records (goals, milestones, tasks, check-ins, reviews, cards):
1. Higher `version` wins.
2. If versions tie, later `updated_at` wins.
3. If still tied, server wins (deterministic convergence).

Client applies the same rule locally before/after push so UI is stable. Server remains final authority.

### 4. Journal text merge (CRDT-lite)

Journal entries use a text clock (`text_clock: u64`) in addition to record version.
- If text is identical: LWW by version/updated_at.
- If different and one `text_clock` is greater: higher clock wins.
- If clocks tie but text differs: deterministic lexical winner + bump `text_clock` and `version` (convergence rule). This is safe/deterministic for Phase 0; can be replaced by a richer CRDT (e.g. Yjs/Automerge equivalent) behind the same interface without changing record IDs.

### 5. Retry/backoff

- Push/pull use exponential backoff with jitter: 1s, 2s, 4s, 8s... capped at 5m.
- Retry on network errors, 429, 5xx. Honor `Retry-After`.
- Do not retry 4xx validation errors; surface to sync state and keep local data.
- Idempotency-Key on push = hash(device_id + batch ids + versions) so replay is safe.

### 6. Long offline periods

- Client accumulates local change log continuously (no data loss).
- Pull is paginated; client loops until `next_cursor` is null.
- Push is batched (e.g. 100 changes) to avoid oversized requests.
- If cursor is expired/unknown, server returns `409`/problem with `cursor_expired`; client performs full re-pull by entity snapshot and replays unapplied local changes (local wins only when version is higher).
- Tombstones older than retention window are handled by snapshot re-pull path.

### 7. Sequence (normal sync)

```mermaid
sequenceDiagram
  participant App as Android/SQLite
  participant Core as adjnite-core
  participant API as /v1 sync
  App->>Core: load pending local changes since last ack
  App->>API: POST /v1/sync/push {device_id,cursor,changes[]}
  API-->>App: {accepted[],conflicts[],server_cursor}
  App->>Core: apply conflicts via LWW/merge_journal
  App->>API: GET /v1/sync/pull?cursor=...
  API-->>App: {changes[],next_cursor}
  App->>Core: validate + merge changes
  App->>App: persist to SQLite in tx, save cursor
  Note over App,API: repeat pull until next_cursor null
```

## Alternatives considered

1. **Server-wins only** - rejected: loses offline edits.
2. **Full CRDT for all entities** - rejected for Phase 0 complexity; structured records fit LWW well.
3. **Clock-only LWW without versions** - rejected: device clock skew causes silent loss.
4. **No tombstones** - rejected: deletes resurrect after offline period.

## Consequences

- Positive: deterministic, testable in pure core; safe offline UX.
- Positive: compatible with Pane 1 cursor/change-log API shape.
- Negative: lexical journal tie-break is simplistic (rare). Replaceable.
- Risk: Pane 1 and Pane 3 must agree on exact field names (`version`, `updated_at`, `deleted_at`, `entity_id`, `op`).

## Contract impact / follow-up

- Pane 1 request is already open in `docs/team/REQUESTS.md` for payload confirmation.
- Any field-name change requires ADR update + `docs/team/CHANGES.md` line.

## Verification

- `adjnite-core` unit/property tests cover LWW, journal merge, tombstone validation.
- Android integration test (Phase 3): offline create/check-off, reconnect, pull/push, no data loss.
- Long-offline simulation: apply 2 weeks of local changes then sync.
