# ADR 0002: Modular monolith (Axum) + separate worker

- Status: accepted
- Date: 2026-05-13
- Deciders: Pane 1 (backend + ai)

## Context
adjnite needs a single-user-first but multi-user-safe backend that supports auth, sync, ingestion, retrieval, AI orchestration, scheduled jobs, and privacy workflows. The team is split into parallel panes with contract-first delivery. We need low operational complexity while keeping clear module boundaries.

## Decision
Use a modular monolith for the API (`services/api`, Rust + Axum + Tokio + SQLx) with explicit domain modules (`auth`, `profiles`, `goals`, `planning`, `reviews`, `ingestion`, `retrieval`, `ai-gateway`, `sync`, `notifications`, `billing-stub`, `admin`). Run a separate worker process (`services/worker`) for background jobs (ingestion, embeddings, reviews, replanning, briefing/recap generation, export/deletion).

Do not split into microservices in v1. Do not couple request handlers directly to Groq or SQL.

## Alternatives considered
1. **Microservices** (auth, goals, AI, ingestion separate)
   - Rejected: too much operational and contract overhead for one small team and early product; increases failure modes for sync/privacy flows.
2. **Single process including background jobs**
   - Rejected: long-running ingestion/embedding/export jobs would contend with API latency and complicate graceful shutdown/scaling.
3. **Serverless functions per endpoint**
   - Rejected: awkward for SQLx pooling, long-lived SSE/jobs, local dev parity, and Rust binary ergonomics.

## Consequences
- Positive: simple deploy/debug, one schema, clear module boundaries, easy local dev, worker scales independently.
- Positive: supports pane contract-first workflow (`openapi.yaml`, migrations, schemas).
- Negative: module discipline must be enforced by code review/lints; a bad module boundary can become "big ball of mud".
- Mitigation: module-owned routes/services/repos; no cross-module DB writes except through service interfaces; ADR required for boundary changes.

