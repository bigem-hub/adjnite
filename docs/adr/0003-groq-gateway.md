# ADR 0003: Groq-only AI gateway behind server-side interface

- Status: accepted
- Date: 2026-05-13
- Deciders: Pane 1 (backend + ai)

## Context
adjnite uses Groq for AI features (goals, Ask, summaries, scripts, check-ins, STT, optional TTS). The API key must never reach clients. AI calls need reliability controls, cost visibility, structured outputs, and safe degradation. User data is untrusted and may contain prompt-injection attempts.

## Decision
Create `crates/adjnite-ai-gateway` as the only code that talks to Groq. API and worker call the gateway through typed Rust interfaces.

Gateway responsibilities:
- Read `GROQ_API_KEY` from server env; fail fast at startup if missing.
- Model IDs from config (verified against Groq docs; never guessed).
- Chat via Groq OpenAI-compatible chat completions endpoint; structured outputs using JSON schema mode where supported.
- STT via Groq Whisper endpoints; TTS via Groq Orpheus endpoint when enabled.
- Retries with exponential backoff + jitter (retry only safe/transient errors).
- Request timeout, circuit breaker, per-user and global rate limits.
- Token/cost accounting and `ai_runs` persistence.
- Cache by normalized input hash for deterministic requests.
- Strict JSON-schema validation; one repair retry on invalid JSON.
- Graceful degradation: queue/retry; never lose uploads/data; explicit unavailable state.

Safety:
- Data blocks are delimited as untrusted input.
- System/developer rules override user/source content.
- Distress rule: respond with care, stop productivity push, encourage trusted person/local helpline; no medical/legal/financial claims.
- Banned phrases removed by post-generation lint/humanizer pass for user-facing text.

## Alternatives considered
1. **Call Groq directly from handlers/workers**
   - Rejected: duplicates retry/cost/safety logic; high leak risk.
2. **Use multiple AI providers in v1**
   - Rejected: adds complexity and conflicting semantics; Groq is required product constraint.
3. **Client-side AI calls**
   - Rejected: exposes key, breaks metering, unsafe.

## Consequences
- Positive: single audit point for secrets, cost, prompts, safety, and outages.
- Positive: testable with fake gateway; Pane 4 can run golden-set evals against stable interface.
- Negative: gateway becomes critical path; needs good fallback behavior.
- Mitigation: circuit breaker + queued jobs + rule-based fallback for planning where possible.

