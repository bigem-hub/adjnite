# adjnite runbooks

Status: Phase 0 skeleton. Expand with real commands/endpoints during Phase 3/4.

## General incident rules

- Protect user data first. No destructive actions without backup/confirmation.
- Never paste secrets (Groq key, DB creds, tokens) into logs/tickets.
- Record timeline, impact, mitigation, and follow-up ADR/issue.

## 1) Groq outage / AI degradation

**Symptoms:** AI responses failing, timeouts, 5xx from provider, latency spike, eval fallback path triggered.

**Immediate actions:**
1. Confirm scope: API logs/metrics show Groq errors; non-AI endpoints still healthy.
2. Enable/confirm fallback mode (`ADJNITE_AI_FALLBACK_MODE=local_plan_only`).
3. Communicate calm UI fallback (no "AI down" panic copy).
4. Do not retry infinitely; use bounded retries with backoff.
5. Check Groq status/quota/key validity (server-side only).

**Recovery:** restore normal AI mode after sustained success; run smoke eval.

**Verify:** create/edit goal without AI works; AI endpoint returns fallback or success; no data loss.

## 2) Database failover / Postgres outage

**Symptoms:** API 5xx, connection errors, migration failures, healthcheck failing.

**Immediate actions:**
1. Check Postgres health/container/service status.
2. Stop write-heavy jobs if corruption risk suspected.
3. Restore from latest verified backup if needed (see backup runbook).
4. Run migrations only after DB is healthy.

**Verify:** `/health` (API) returns ok; read/write smoke test passes; backup restore drill evidence recorded.

## 3) Bad deploy

**Symptoms:** elevated error rate/latency after deploy, failing smoke tests.

**Immediate actions:**
1. Freeze further deploys.
2. Roll back to previous known-good image/release.
3. If DB migration is backward-incompatible, execute migration rollback plan (must be pre-approved).
4. Capture logs/metrics for postmortem.

**Verify:** smoke tests green, error rate normal, key user flows pass.

## 4) Leaked key / secret exposure

**Symptoms:** secret found in git, logs, bundle, APK, ticket, or third-party alert.

**Immediate actions:**
1. Revoke/rotate the secret immediately (Groq key, DB password, signing key, etc.).
2. Assess blast radius (what systems used it, when).
3. Remove from source; if committed, rotate first, then clean history as needed.
4. Audit logs/access for misuse.
5. Add/verify secret scanning rule to prevent recurrence.

**Special case - Groq key:** rotate in provider console, update secret manager, invalidate old key, confirm no client bundle/APK contains key.

**Verify:** old key fails; new key works server-side only; secret scan clean.

## 5) Runaway AI cost / token spend

**Symptoms:** daily token spend alert, unusual request volume, repeated retries.

**Immediate actions:**
1. Check `ADJNITE_AI_DAILY_TOKEN_BUDGET` and current usage metrics.
2. Enable hard budget cap / degraded AI mode.
3. Identify abusive loop (client retry storm, worker loop, prompt blowup).
4. Throttle per-user/per-session requests; cap max tokens.
5. Disable non-essential AI jobs.

**Verify:** spend rate drops; caps enforced; users still have non-AI core flows.

## Backups / restore drill

- Daily Postgres backups.
- Backup encryption and access control.
- **Restore drill must be tested** before production launch (Phase 4 gate).
- Record drill date, backup ID, restore time, data integrity checks, and gaps.
