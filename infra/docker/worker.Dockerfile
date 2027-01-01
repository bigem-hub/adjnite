# adjnite-worker placeholder Dockerfile (owned by quality/devops scaffold)
# Pane 1 (backend/worker) should replace this with the real worker Dockerfile.

FROM rust:1.82-slim-bookworm AS dev
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends curl pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*
# Placeholder: worker source is owned by Pane 1.
CMD ["sh", "-c", "echo 'adjnite-worker placeholder: waiting for Pane 1 to implement services/worker'; sleep infinity"]

FROM dev AS build
# Pane 1: add real build steps here.

FROM debian:bookworm-slim AS production
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# Pane 1: copy compiled binary here.
CMD ["sh", "-c", "echo 'adjnite-worker production placeholder'; sleep infinity"]
