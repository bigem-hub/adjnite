# ADR 0001: Deployment host selection (initial)

- Status: proposed
- Date: 2026-06-10
- Owners: quality/devops (decision requires owner confirmation)

## Context

`adjnite` needs a small, cost-sensible deployment for:
- web app
- API service
- worker
- Postgres with pgvector
- Redis
- S3-compatible object storage (or equivalent)
- secret management
- staged rollout / rollback

Constraints:
- pre-release, likely low initial traffic
- must support Dockerized services and background worker
- must keep Groq key server-side only
- must support backups, logs/metrics, and simple rollback
- avoid over-engineering (no Kubernetes by default)

## Decision (proposed)

Default proposal: **Fly.io** for app/worker + managed Postgres (or Fly Postgres with disciplined backups) + managed Redis + S3-compatible object storage (Tigris/S3) + GitHub Actions deploy.

This is provisional. Final selection requires owner confirmation based on budget, region, and operational preference.

## Alternatives considered

- **Render**: simple PaaS, good DX; may be higher cost/less control for worker+redis mix.
- **Hetzner VM + Docker Compose**: cheapest/control; more ops burden (patching, backups, monitoring) for a solo project.
- **AWS ECS/Fargate**: robust but too much overhead/cost for Phase 0-1.
- **Kubernetes**: rejected for now (complexity/cost not justified).

## Consequences

### Positive
- Small, simple deployment path.
- Docker-friendly.
- Supports staged rollout and rollback with image-based deploys.

### Negative / risks
- Managed Postgres + pgvector availability/pricing must be confirmed.
- Vendor lock-in for platform-specific deploy config.
- Need to verify backup/restore drill on chosen platform.

## Security / privacy impact

- Secrets stored in platform secret manager / GitHub Actions secrets, never in repo.
- TLS required for public endpoints.
- Private networking between services where possible.

## Verification

- Staging deploy succeeds.
- Health checks pass.
- Rollback to previous release works.
- Backup restore drill passes.
- Groq key not present in client bundles/APK/logs.
