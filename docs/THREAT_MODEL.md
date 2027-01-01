# adjnite threat model (STRIDE) + OWASP checklist

Status: Phase 0 baseline (to be deepened in Phase 1). Owner: quality/devops pane.

## Scope

`adjnite` is a personal goal engine with:
- Web app (`apps/web`)
- Android APK (`apps/android`, Rust core)
- API + worker (`services/api`, `services/worker`)
- Postgres (pgvector), Redis, Minio
- Groq AI (server-side only)

Sensitive data: personal notes/journal imports, habit/calendar data, goals, profile answers, auth/session data.

## Trust boundaries

1. User device (browser / Android) -> public internet
2. Public internet -> API edge
3. API -> internal services (worker, Postgres, Redis, Minio)
4. API/worker -> Groq API (external)
5. CI/CD -> build/release/deploy infrastructure

## STRIDE analysis (baseline)

| Threat | Example | Impact | Mitigation | Verification |
|---|---|---|---|---|
| Spoofing | stolen session/token, fake client | account takeover | httpOnly secure cookies, short-lived sessions, server-side auth checks, device/session revocation | auth integration tests; no token in localStorage |
| Tampering | modified API payloads, goal data manipulation | corrupted plans/data | schema validation (server-side), parameterized queries, signed requests where needed, audit logs | contract/integration tests; fuzz invalid payloads |
| Repudiation | user/admin actions not traceable | weak incident response | structured audit events for sensitive actions (no PII/secrets) | log review in staging; runbook drill |
| Information disclosure | Groq key leak, PII in logs, public bucket | severe privacy breach | key server-side only, secret scanning, redaction, private Minio bucket, least privilege | gitleaks; bundle/APK scan; log audit; access tests |
| Denial of service | request floods, expensive AI prompts, worker loops | outage/cost spike | rate limits, timeouts, budgets, queue limits, backoff, WAF/rate limiting at edge | k6/load tests; budget cap test |
| Elevation of privilege | missing authz, IDOR, RLS bypass | cross-user data access | object-level authorization on every resource, deny-by-default, tests for cross-user access | authz integration tests; security review |

## OWASP Top 10 (2021) mapping

| OWASP | Risk in adjnite | Required control | Phase |
|---|---|---|---|
| A01 Broken Access Control | cross-user goal/note access, IDOR | server-side object authz on every endpoint; tests | 1-2 |
| A02 Cryptographic Failures | secrets/PII exposure in transit/rest | TLS, encrypted secrets, no secrets in git, secure cookies | 1-4 |
| A03 Injection | SQL/command/template injection | parameterized queries/ORM, input validation, no shelling user input | 1-2 |
| A04 Insecure Design | unsafe AI actions, data-loss flows | threat model, safe fallback, explicit confirmation for destructive actions | 0-4 |
| A05 Security Misconfiguration | public buckets, debug on, permissive CORS | secure defaults, private Minio, env validation, hardened headers/CORS | 1-3 |
| A06 Vulnerable Components | dependency CVEs | cargo-audit/deny, npm audit, Dependabot/Renovate (later) | 1+ |
| A07 Identification/Auth Failures | weak session handling | secure session cookies, rate limits, password/auth best practices | 1-2 |
| A08 Software/Data Integrity Failures | tampered CI artifacts/releases | pinned actions where possible, signed APK, reviewed deploys | 2-4 |
| A09 Logging/Monitoring Failures | missing detection | OpenTelemetry, structured logs, alerts, no sensitive data in logs | 3 |
| A10 SSRF | unsafe URL fetch/import features | allowlist/deny private IPs for URL fetches, validate imports | 2-3 |

## AI-specific risks (Groq)

| Risk | Control |
|---|---|
| Groq key leaked to client/APK/logs/git | server-side only env var; CI secret scanning; bundle/APK inspection; never log key |
| Prompt injection via imported notes/journal/calendar | treat user content as untrusted; system prompts constrain behavior; schema-validate outputs |
| Model invents facts/goals | eval golden set checks "no invented facts" and citation correctness; require source references |
| Harmful productivity push during distress | eval rule: care, no productivity push, suggest reaching out to someone trusted or a local helpline |
| Runaway token cost | daily budget, max tokens, rate limits, alerts, kill switch/fallback mode |
| Provider outage | timeout/circuit breaker, fallback mode, no data loss |

## Data protection requirements

- Analytics off by default (`ADJNITE_ANALYTICS_ENABLED=false`).
- Data export and full account deletion must work end-to-end before release.
- Minio bucket private by default; signed URLs only when needed.
- Backups encrypted; restore drill tested.
- Logs must not contain secrets, Groq prompts/responses with raw personal data unless explicitly redacted/approved.

## Review checklist (apply to every pane)

- [ ] No secrets in code, git history, web bundle, Android APK, or logs
- [ ] All inputs validated server-side
- [ ] Authz checks on every object access
- [ ] CORS restricted to known origins
- [ ] Rate limiting on auth/AI/expensive endpoints
- [ ] Security headers set
- [ ] Dependency scans pass
- [ ] Export/delete flows tested
- [ ] Groq outage/fallback tested
