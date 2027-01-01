# adjnite

`adjnite` (always lowercase) is a personal goal engine. It learns about you from what you give it (notes, journal, habit CSV/JSON, calendar `.ics`, answers), then sets, schedules, and adapts your 2027 goals with AI.

It ships as:
- a web app (modeled on the calm, focused feel of https://alice.tech, with adjnite's own brand), and
- a Rust-built Android APK.

AI runs on the Groq API. The Groq key lives **only on the server** (`GROQ_API_KEY` in `.env` / secret manager) and is never shipped to web or Android clients.

> Status: **Phase 0 scaffold**. Infra/CI/docs are in place; product features are being built in parallel by 4 panes (backend+AI, web+design, Rust core+Android, quality+devops).

## Quick start (under 10 minutes)

Prerequisites:
- Docker Desktop (or Docker Engine) with Compose v2
- Git
- Make (optional but recommended). On Windows without `make`, use the PowerShell commands below.

### 1) Configure

```sh
cp .env.example .env
```

Review `.env`. For local scaffold, placeholders are fine except values you want to customize.
For AI features, set a real `GROQ_API_KEY` (server-side only, never commit it).

Storage defaults to local filesystem (`ADJNITE_STORAGE_BACKEND=fs`, no MinIO required).
To use S3-compatible storage (MinIO), set `ADJNITE_STORAGE_BACKEND=s3` and provide `ADJNITE_S3_*` values.

### 2) Start local infra

```sh
make dev
```

`make dev` picks the working path:
- `ADJNITE_STORAGE_BACKEND=fs` (default): starts **postgres + redis** only (no MinIO / no-s3 path).
- `ADJNITE_STORAGE_BACKEND=s3`: starts postgres + redis + MinIO (`s3` profile) and creates the bucket.

Optional MinIO (S3) path:

```sh
make dev-s3
```

Windows PowerShell (no `make`):

```powershell
Copy-Item .env.example .env -ErrorAction SilentlyContinue
./scripts/validate-config.ps1
docker compose up -d --build adjnite-postgres adjnite-redis
# optional S3/MinIO:
# docker compose --profile s3 up -d --build adjnite-postgres adjnite-redis adjnite-minio adjnite-minio-init
```

This starts:
- `adjnite-postgres` (Postgres + pgvector) on `localhost:5432`
- `adjnite-redis` on `localhost:6379`
- `adjnite-minio` (optional, `s3` profile) on `http://localhost:9000` (console `http://localhost:9001`)

### 3) Verify

```sh
docker compose ps
make validate-config
```

Expected: postgres/redis healthy (and minio healthy when using `s3` profile), config validation `ok`.

### 4) Full app stack (when pane implementations land)

```sh
make dev-app
```

This starts placeholder `adjnite-api`, `adjnite-worker`, and `adjnite-web` containers too. They are scaffold placeholders until Pane 1 (API/worker) and Pane 2 (web) deliver real services.

## Repo layout

```text
/apps/web            # web app (Pane 2)
/apps/android        # Android app shell (Pane 3)
/services/api        # API service (Pane 1)
/services/worker     # background worker (Pane 1)
/crates              # Rust core crates (Pane 3)
/packages            # shared packages (cross-pane, contract-first)
/prompts             # AI prompt templates (Pane 1 owns content; changes via contract)
/schemas             # shared schemas/contracts (contract-first)
/evals               # AI eval harness + golden sets (Pane 4)
/infra               # Docker/Terraform/observability (Pane 4)
/docs                # ADRs, team protocol, runbooks, testing, threat model
/scripts             # dev/CI helpers (Pane 4)
/tests               # e2e/load/integration test suites (Pane 4)
```

## Common commands

```sh
make help            # list commands
make dev             # local infra (postgres+redis; no-s3 fs default)
make dev-s3          # local infra + MinIO (S3 profile)
make dev-app         # full stack (app profile)
make logs            # tail logs
make ps              # container status
make validate-config # fail-fast config check
make down            # stop containers
make clean           # destructive reset (removes volumes)
```

## WSL setup (recommended for this repo)

The Rust toolchain and Android build are verified in WSL. Use WSL2 (Ubuntu) for `cargo`/`make` and keep Docker Desktop WSL integration enabled.

```sh
# inside WSL (Ubuntu)
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev curl git make

# Rust (user install)
curl https://sh.rustup.rs -sSf | sh -s -- -y
source "$HOME/.cargo/env"
rustup default stable

# verify
cargo --version
rustc --version
```

Android (for APK builds) inside WSL:

```sh
# Java 17 + Android command line tools (example; adjust paths to your setup)
sudo apt-get install -y openjdk-17-jdk unzip

# Android SDK / cmdline-tools (install via Android command line tools)
# Set these in ~/.bashrc:
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"

# Install required SDK components (versions used by this repo)
sdkmanager --install "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;29.0.13846066"
```

Notes:
- The Groq key (`GROQ_API_KEY`) stays server-side in `.env` (never in web/Android bundles).
- If MinIO image pull is blocked on your network, keep `ADJNITE_STORAGE_BACKEND=fs` (default) and use `make dev`.
- Native Windows MSVC `link.exe` is not required when building Rust in WSL.

## Configuration

- Template: `.env.example` (placeholders only, no secrets).
- Prefix: `ADJNITE_` for app-owned variables.
- `GROQ_API_KEY` is server-side only. It must never appear in web bundles, Android APK, logs, or git history.
- Validation: `scripts/validate-config.sh` / `scripts/validate-config.ps1` fails fast on missing required config.

## Contracts and team workflow

This is a 4-pane parallel build. Shared contracts are owned and coordinated through:

- `docs/team/STATUS.md` - per-pane status / blockers / how to verify
- `docs/team/REQUESTS.md` - cross-pane requests (do not edit other panes' dirs)
- `docs/team/CHANGES.md` - shared contract changes
- `docs/team/INTEGRATION.md` - integration checkpoint reports (quality pane)
- `docs/adr/` - architecture decisions

Contract-first rule: changing a shared contract requires an ADR and a `CHANGES.md` entry.

## Quality gates (CI)

GitHub Actions (`.github/workflows/`) run:
- lint/format/type checks (per stack)
- unit/integration tests (real Postgres via testcontainers)
- OpenAPI contract tests
- AI evals (golden set, fail on regressions)
- security scans (cargo-audit/deny, npm audit, secret scan)
- web build, Android signed release APK build
- e2e/load/a11y smoke gates (phased rollout)

See `docs/TESTING.md` and `docs/THREAT_MODEL.md`.

## Security & privacy

- Groq key server-side only.
- Analytics off by default (`ADJNITE_ANALYTICS_ENABLED=false`).
- Data export and full account deletion are required product capabilities (verified before release).
- Report vulnerabilities via `SECURITY.md`.

## Docs

- `docs/TESTING.md` - test strategy and commands
- `docs/RUNBOOKS.md` - incident runbooks
- `docs/THREAT_MODEL.md` - STRIDE + OWASP mapping
- `docs/PLACEHOLDERS.md` - values/names you must verify/replace
- `docs/SKILLS.md` - skill discovery log
- `CONTRIBUTING.md` - dev workflow

## License

TBD (owner decision required; tracked in `docs/PLACEHOLDERS.md`).
