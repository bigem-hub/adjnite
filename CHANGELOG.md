# Changelog

All notable changes to `adjnite` will be documented in this file.

The format is based on Keep a Changelog, and this project follows Conventional Commits.

## [Unreleased]

### Added
- Phase 0 monorepo scaffold (`apps/`, `services/`, `crates/`, `packages/`, `prompts/`, `schemas/`, `evals/`, `infra/`, `docs/`, `scripts/`, `tests/`).
- Local dev stack with Docker Compose: `adjnite-postgres` (pgvector), `adjnite-redis`, `adjnite-minio`, placeholder app services.
- One-command local setup (`make dev`) and config validation scripts.
- `.env.example` with `ADJNITE_` placeholders (no secrets).
- CI skeleton workflows (lint/test/build/eval/security placeholders by phase).
- Team protocol docs (`docs/team/*`), ADR seed, testing/threat-model/runbook/placeholder docs.
- Pre-commit hooks config, issue/PR templates, CONTRIBUTING, SECURITY.
