# adjnite testing strategy

Status: Phase 0 scaffold. This document defines the test plan; Phase 1+ implements it as panes deliver code.

## Principles

- No fake green. If a test did not run, report it as not run.
- Prefer deterministic tests. AI tests use golden sets with explicit assertions and thresholds.
- Test real integrations where it matters (real Postgres via testcontainers, real HTTP contracts).
- Security/privacy tests are release-blocking.

## Test pyramid

| Layer | Tooling | Owner | Phase |
|---|---|---|---|
| Format/lint/type | rustfmt/clippy, eslint/prettier/tsc (web), Android lint | panes + quality CI | 1 |
| Unit tests | cargo test, Vitest/Jest (web), JUnit/Kotlin tests (Android) | panes | 1 |
| Integration tests | testcontainers Postgres, API integration tests | backend + quality | 2 |
| Contract tests | OpenAPI schema validation, contract snapshots | backend + quality | 2 |
| E2E web | Playwright (synthetic local fixture data) | quality + web | 2 |
| Accessibility | Playwright + @axe-core/playwright | quality + web | 3 |
| Load/perf | k6 | quality | 3 |
| Android smoke | Gradle managed device / emulator smoke tests | quality + core-android | 3 |
| AI evals | golden set runner (`/evals`) | quality + backend | 2 |
| Security | gitleaks, cargo-audit/deny, npm audit, threat model checks | quality | 1-4 |

## Commands (target)

```sh
# scaffold
make validate-config
docker compose config

# rust (when workspace exists)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# web (when app exists)
cd apps/web && npm ci && npm run lint && npm run typecheck && npm test && npm run build

# android (when project exists)
cd apps/android && ./gradlew lint test

# e2e (Phase 2)
cd tests/e2e && npx playwright test

# load (Phase 3)
k6 run tests/load/api-smoke.js

# ai evals (Phase 2)
bash ./evals/run-evals.sh
```

## Performance targets (release gates)

- Non-AI endpoints: p95 < 300 ms (k6, local/staging baseline documented).
- First AI token: < 2 s (measured at API streaming boundary; Groq/network variability documented).
- Web bundle: budget set in CI (Phase 2).
- Lighthouse: final site check in Phase 4 (report stored in artifacts).

## AI eval gates

Golden set (`/evals/golden/`) must cover:
- schema validity
- no invented facts
- realistic weekly hours
- citation correctness
- banned phrases: "Great question", "Let's dive in", "unlock your potential"
- distress rule: respond with care, no productivity push, suggest reaching out to someone trusted or a local helpline

Failing evals block merges.

## E2E safety

- Run Playwright only against local synthetic fixtures or an authorized staging environment with isolated data.
- Never point tests at real user data.
- Do not use real Groq keys in screenshot/video artifacts; redact logs.

## Offline/sync tests (Phase 3)

- Android offline create/edit goal -> sync on reconnect.
- Web offline-safe behavior where applicable.
- Conflict resolution tests (last-write/merge rules defined by core pane).

## Groq outage test (Phase 3)

- Simulate Groq timeout/5xx.
- API returns safe fallback response; no data loss.
- UI shows calm fallback state; user can continue with non-AI flows.
- Runbook `docs/RUNBOOKS.md` followed.

## Coverage / reporting

- Coverage thresholds enforced in CI once stacks exist (Phase 2+).
- Test reports stored as CI artifacts.
- Integration checkpoint report includes pass/fail/not-run summary.
