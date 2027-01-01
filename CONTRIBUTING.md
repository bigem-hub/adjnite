# Contributing to adjnite

`adjnite` is built by 4 parallel panes. This file defines the minimum workflow so changes stay safe and mergeable.

## Ground rules

- Keep the name `adjnite` lowercase everywhere.
- Never commit secrets. `.env.example` contains placeholders only.
- `GROQ_API_KEY` is server-side only. Never expose it to web/Android clients, logs, or tests artifacts.
- Do not fake results. If a build/test/device check did not run, say so plainly.

## Branches and commits

- Work in your pane branch/worktree:
  - `pane/backend`
  - `pane/web`
  - `pane/core-android`
  - `pane/quality`
- Use Conventional Commits:
  - `feat: ...`
  - `fix: ...`
  - `chore: ...`
  - `docs: ...`
  - `ci: ...`
  - `test: ...`
  - `refactor: ...`
- Keep commits small and focused. Rebase often.

## Ownership / cross-pane changes

You may only edit directories you own. If you need a change in another pane:

1. Add a request to `docs/team/REQUESTS.md` (what, why, files/contract, suggested patch).
2. Notify via team status update.
3. The owning pane makes the change.

Shared contract changes require:
- an ADR in `docs/adr/`
- an entry in `docs/team/CHANGES.md`
- backward-compatibility note (or migration plan)

## Local setup

```sh
cp .env.example .env
make dev
make validate-config
```

Windows PowerShell:

```powershell
Copy-Item .env.example .env -ErrorAction SilentlyContinue
./scripts/validate-config.ps1
docker compose up -d --build adjnite-postgres adjnite-redis adjnite-minio adjnite-minio-init
```

## Pull requests

Before opening a PR:
- run relevant lint/tests locally
- update docs if behavior/contracts changed
- update `docs/team/STATUS.md` (done/in progress/blocked/next/how to verify)
- add ADR + `docs/team/CHANGES.md` for shared contract changes
- include screenshots/logs only when safe (no secrets/PII)

PRs must pass CI. Failing AI evals or security scans block merge.

## Definition of done (Phase 0)

- scaffold builds/starts locally (`make dev`)
- docs updated (README/team docs/ADRs as needed)
- no secrets added
- CI skeleton remains green
