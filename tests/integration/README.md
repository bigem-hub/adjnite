# adjnite integration tests

Phase 2+.

Planned coverage:
- API + real Postgres (testcontainers)
- OpenAPI contract tests
- worker queue/job behavior
- auth/session flows
- data export/delete end-to-end
- Groq outage/fallback (no data loss)

Integration tests must use isolated test data and never real Groq keys in recorded artifacts.
