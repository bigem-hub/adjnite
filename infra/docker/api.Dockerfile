# adjnite-api placeholder Dockerfile (owned by quality/devops scaffold)
# Pane 1 (backend) should replace this with the real service Dockerfile.
# This placeholder keeps docker-compose wiring valid during Phase 0.

FROM rust:1.82-slim-bookworm AS dev
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends curl pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*
# Placeholder: API source is owned by Pane 1. This container idles until real service is implemented.
# When services/api/Cargo.toml exists, replace CMD with: cargo run --manifest-path services/api/Cargo.toml
CMD ["sh", "-c", "echo 'adjnite-api placeholder: waiting for Pane 1 to implement services/api'; sleep infinity"]

FROM dev AS build
# Pane 1: add real build steps here.

FROM debian:bookworm-slim AS production
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# Pane 1: copy compiled binary here.
CMD ["sh", "-c", "echo 'adjnite-api production placeholder'; sleep infinity"]
