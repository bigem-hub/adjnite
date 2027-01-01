SHELL := /bin/sh
.DEFAULT_GOAL := help

# Prefer Docker Desktop CLI from WSL when present (handles WSL-without-integration case), else native docker.
DOCKER_BIN := $(shell if command -v docker.exe >/dev/null 2>&1; then echo docker.exe; elif command -v docker >/dev/null 2>&1; then echo docker; else echo docker; fi)
COMPOSE := $(DOCKER_BIN) compose
ENV_FILE := .env
ENV_EXAMPLE := .env.example

.PHONY: help setup dev dev-s3 dev-app down stop logs ps clean reset validate-config lint test ci

help: ## Show available commands
	@echo "adjnite commands"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-20s %s\n", $$1, $$2}'

setup: ## Create .env from template and validate config
	@if [ ! -f $(ENV_FILE) ]; then cp $(ENV_EXAMPLE) $(ENV_FILE); echo "Created $(ENV_FILE) from $(ENV_EXAMPLE). Review placeholders before non-local use."; else echo "$(ENV_FILE) already exists."; fi
	@$(SHELL) ./scripts/validate-config.sh

validate-config: ## Validate required adjnite environment configuration
	@$(SHELL) ./scripts/validate-config.sh

dev: setup ## Start local infra (postgres, redis; +minio when ADJNITE_STORAGE_BACKEND=s3)
	@backend=$${ADJNITE_STORAGE_BACKEND:-fs}; \
	if [ "$$backend" = "s3" ] || [ "$$backend" = "minio" ]; then \
		echo "adjnite dev: storage=$$backend -> starting postgres, redis, minio (s3 profile)"; \
		$(COMPOSE) --profile s3 up -d adjnite-postgres adjnite-redis adjnite-minio adjnite-minio-init; \
	else \
		echo "adjnite dev: storage=$$backend -> starting postgres, redis (no-s3; fs storage)"; \
		$(COMPOSE) up -d adjnite-postgres adjnite-redis || $(COMPOSE) up -d --no-recreate adjnite-postgres adjnite-redis; \
	fi
	@echo ""
	@echo "adjnite local infra is starting."
	@echo "  postgres: localhost:$${ADJNITE_POSTGRES_PORT:-5432} (db: adjnite)"
	@echo "  redis:    localhost:$${ADJNITE_REDIS_PORT:-6379}"
	@backend=$${ADJNITE_STORAGE_BACKEND:-fs}; \
	if [ "$$backend" = "s3" ] || [ "$$backend" = "minio" ]; then \
		echo "  minio:    http://localhost:9000 (console: http://localhost:$${ADJNITE_MINIO_CONSOLE_PORT:-9001})"; \
	else \
		echo "  storage:  fs ($${ADJNITE_STORAGE_FS_ROOT:-.adjnite-storage}) (no MinIO)"; \
		echo "  (optional) run 'make dev-s3' for MinIO/S3-compatible storage"; \
	fi
	@echo ""
	@echo "App services (api/worker/web) are profile-gated until pane implementations land."
	@echo "Run 'make dev-app' after service code is ready."

dev-s3: setup ## Start local infra with MinIO (S3 profile)
	$(COMPOSE) --profile s3 up -d --build adjnite-postgres adjnite-redis adjnite-minio adjnite-minio-init
	@echo "adjnite local infra started (postgres, redis, minio)."

dev-app: setup ## Start full stack including app/worker/web (requires pane implementations)
	$(COMPOSE) --profile app up -d --build
	@echo "adjnite full stack started (app profile)."

down: ## Stop containers (keep data)
	$(COMPOSE) --profile app --profile s3 down

stop: down ## Alias for down

logs: ## Tail compose logs
	$(COMPOSE) --profile app --profile s3 logs -f --tail=200

ps: ## Show container status
	$(COMPOSE) --profile app --profile s3 ps

clean: ## Stop containers and remove volumes (DESTRUCTIVE local reset)
	$(COMPOSE) --profile app --profile s3 down -v --remove-orphans
	@echo "Removed adjnite containers and volumes."

reset: clean dev ## Destructive reset then fresh local infra

lint: ## Run repo lint checks (Phase 1+ expands per stack)
	@echo "lint: scaffold phase - checking required files"
	@test -f README.md && test -f docker-compose.yml && test -f .env.example && test -f docs/PLACEHOLDERS.md

test: ## Run tests (Phase 1+ expands per stack)
	@echo "test: scaffold phase - no product tests yet; run 'make validate-config'"

ci: lint test ## Local CI smoke (scaffold)
	@echo "ci: scaffold checks passed"
