# pane 1 API (Rust/Axum)

Phase 0 contract + Phase 1 skeleton.

## What exists now
- `GET /health`, `GET /ready` (real handlers)
- All `/v1/*` routes from `openapi.yaml` registered as contract stubs returning RFC9457 `application/problem+json` with `501 not_implemented`
- Startup config fails fast when `GROQ_API_KEY` is missing (`services/api/src/config.rs`)
- Groq calls isolated in `crates/adjnite-ai-gateway` (no direct Groq calls in API routes)

## Run (local)
```powershell
cp .env.example .env   # set real local values; never commit .env
cargo run --manifest-path services/api/Cargo.toml
```

## Verify
```powershell
cargo fmt --manifest-path services/api/Cargo.toml --check
cargo test --manifest-path services/api/Cargo.toml
cargo check --manifest-path services/api/Cargo.toml
```

> Note (2026-05-13): `cargo test/check` could not be executed in this session because the local Windows Rust GNU toolchain linker is broken (`ld.exe cannot find -lgcc_eh`, gcc-16.1.0) and MSVC `link.exe` is not installed. Code is formatted; compile verification should be run on a healthy toolchain/CI.

## Phase 1 next
- wire SQLx pool + migrations
- real auth (email/Google/passkeys) + session/device revocation
- idempotency middleware, ETag/version checks
- real handlers for goals/journal/checkins/sync/ask jobs
