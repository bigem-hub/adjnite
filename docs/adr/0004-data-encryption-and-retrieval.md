# ADR 0004: Data encryption, retrieval, and sync semantics

- Status: accepted
- Date: 2026-05-13
- Deciders: Pane 1 (backend + ai)

## Context
adjnite stores sensitive personal data (journal, check-ins, imported notes). It must support grounded Ask with citations, offline-capable sync, export, and verified deletion. User can exclude journal entries from AI context.

## Decision
### Encryption
- Encrypt sensitive free-text fields at application layer before DB write (envelope encryption). Store ciphertext, nonce, key id/version; never store plaintext journal body.
- Keys come from server-side key management/config (`ADJNITE_MASTER_KEY`/KMS adapter interface). Keys are not stored beside data rows.

### Retrieval
- Store source chunks with source + position metadata.
- Hybrid retrieval: pgvector cosine similarity + Postgres FTS/BM25-like ranking merge; optional rerank step in service layer.
- Ask responses must cite exact source/chunk/entry/check-in IDs used.
- Retrieval excludes journal when profile toggle is set.

### Sync
- Syncable entities carry `version` (int64), `updated_at`, `deleted_at` tombstone.
- `sync_changes` is append-only change log for pull.
- Push uses optimistic concurrency on `base_version`.
- Conflicts returned for goals/journal; low-risk fields may use last-write-wins only when explicitly marked safe.
- Idempotency-Key required for push.

## Alternatives considered
1. **DB-only transparent encryption**
   - Rejected as sole control: does not protect against app-layer overexposure and makes field-level exclusion harder to reason about.
2. **Vector-only retrieval**
   - Rejected: misses exact keyword/date matches and weakens citation precision.
3. **Timestamp-only sync**
   - Rejected: clock skew and concurrent edits make conflicts ambiguous.

## Consequences
- Positive: defensible privacy posture, precise citations, deterministic sync conflict handling.
- Negative: app-layer encryption complicates search/indexing of encrypted bodies (we index allowed chunks/metadata, not raw encrypted journal text when excluded).
- Mitigation: store searchable metadata/chunk text only for sources allowed in AI context; journal exclusion removes/omits embeddings for excluded entries.

