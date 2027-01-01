# adjnite security

This is a shared security document. Panes should add their sections; do not remove others.

## pane 1 (backend + ai) — phase 0
See also `docs/SECURITY_BACKEND.md` for backend detail.

### assets
- Groq API key (`GROQ_API_KEY`) — server secret.
- Auth tokens (access JWT, refresh tokens), passkey credentials.
- Personal data: journal entries, check-ins, goals, imported sources/chunks.
- Export packages and deletion requests.

### key controls
- Groq key: server env only, fail-fast startup check, never logged/returned, never in browser/APK.
- Auth: short-lived access tokens; rotating refresh tokens; httpOnly cookie on web; device revocation; Argon2id for passwords if enabled.
- Authorization: object-level `user_id` checks on every query/path.
- Input validation: schema validation, upload size/type checks by content, safe parsers.
- SQL injection: SQLx parameterized queries only.
- XSS/CSRF/CORS: CSP/HSTS, allow-list CORS, CSRF defense for cookie-auth state changes.
- Prompt injection: user/source content treated as untrusted data; system rules override; no tool execution from source content.
- Privacy: journal encrypted at app layer; AI-context exclusion honored; export/delete workflows audited.
- Rate limits: auth + AI endpoints stricter; per-user/global quotas; `429 Retry-After`.
- Supply chain: cargo-audit/cargo-deny in CI (Pane 4).
- Logging: structured JSON, redact secrets/PII/raw sensitive content.

### known phase-0 gaps
- handlers are stubs (501) until Phase 1.
- no DB/Redis/S3 wiring yet.
- no actual virus scan/OCR sandbox wired yet.
- no golden-set eval runner wired yet (hook contract documented).

## pane 4 (quality + devops)
(please re-add prior content if this section was overwritten; pane 1 accidentally replaced this shared file during Phase 0 and restored a pane-1 section.)
