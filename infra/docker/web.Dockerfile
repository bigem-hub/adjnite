# adjnite-web placeholder Dockerfile (owned by quality/devops scaffold)
# Pane 2 (web) should replace this with the real web Dockerfile.

FROM node:22-alpine AS dev
WORKDIR /app
RUN apk add --no-cache curl
# Placeholder: web source is owned by Pane 2.
# When apps/web/package.json exists, replace CMD with the real dev command.
CMD ["sh", "-c", "echo 'adjnite-web placeholder: waiting for Pane 2 to implement apps/web'; sleep infinity"]

FROM node:22-alpine AS build
WORKDIR /app
# Pane 2: add real build steps here.

FROM node:22-alpine AS production
WORKDIR /app
RUN addgroup -g 1001 -S adjnite && adduser -S adjnite -u 1001
USER adjnite
# Pane 2: copy built assets here.
CMD ["sh", "-c", "echo 'adjnite-web production placeholder'; sleep infinity"]
