# adjnite-ai-gateway

The only crate allowed to call Groq.

## Responsibilities
- Read `GROQ_API_KEY` from server env only; fail fast when missing.
- Call Groq chat completions for structured JSON outputs.
- Call Groq speech-to-text (`/audio/transcriptions`) and text-to-speech (`/audio/speech`).
- Retry transient failures with backoff, enforce timeouts, and expose hooks for rate/cost tracking.
- Validate structured JSON outputs (schema validation hook; full validator wired in Phase 2).

## Non-negotiables
- No API key in logs, errors, git, browser, or Android.
- No direct Groq calls outside this crate.
- Prompts and schema names/versions are passed in and recorded by caller in `ai_runs`.
