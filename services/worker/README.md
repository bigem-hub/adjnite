# adjnite-worker

Background worker for adjnite (Pane 1).

## Jobs (planned)
- ingestion: scan -> extract -> chunk -> embed -> index
- weekly review generation
- nightly re-plan
- briefing script + TTS packaging
- monthly recap script
- export build
- verified deletion / tombstone purge

## Run
```powershell
cp .env.example .env
cargo run --manifest-path services/worker/Cargo.toml
```

Phase 0 status: skeleton loop only; no queue consumer yet.
