# pane 1 skills log (backend + ai)

## loaded / used
- `api-design` (installed) — REST resource naming, problem+json errors, pagination, idempotency, versioning, rate-limit headers. Applied to `/v1` contract and OpenAPI conventions.
- `postgres-patterns` (installed) — indexing, data types, RLS, cursor pagination, queue patterns, partial indexes, JSONB/pgvector considerations. Applied to schema and migration choices.
- `rust-patterns` (installed) — ownership, error handling (`thiserror`/`anyhow` boundaries), module layout, typed IDs/newtypes, async/concurrency hygiene. Applied to service/crate skeletons.
- `security-review` (installed) — secrets handling, input validation, authz, SSRF/injection defenses, logging redaction, dependency hygiene. Applied to threat model, auth, Groq key handling, upload pipeline.
- `database-migrations` (installed) — expand/contract, safe index creation, reversible migrations, lock awareness. Applied to migration plan.
- `architecture-decision-records` (installed) — ADR structure/lifecycle. Applied to `docs/adr/`.

## searched / missing (proceeded with documented assumptions)
- No installed skill named specifically `axum`, `sqlx`, `pgvector`, `rag`, `groq`, `prompt-engineering`, `owasp`, or `humanizer` was found in the local skills registry during this session.
- Web skill discovery/install not performed (no install mechanism in scope); web search tool was unavailable (402).
- Groq model names were verified against Groq official docs via direct fetch (https://console.groq.com/docs/models, /docs/speech-to-text, /docs/text-to-speech) on 2026-05-13; not guessed.

## gaps / follow-ups
- Add a dedicated `axum`/`sqlx` skill if available for extractor/migration ergonomics.
- Add a prompt-eval/humanizer skill for Pane 4 golden-set workflow integration.
- Confirm Groq TTS voice catalog/limits at integration time (docs confirm endpoint/models; voice catalog may change).
