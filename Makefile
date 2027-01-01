SHELL := /bin/sh
.DEFAULT_GOAL := help

COMPOSE := docker compose
ENV_FILE := .env
ENV_EXAMPLE := .env.example

.PHONY: help setup dev dev-app down stop logs ps clean reset validate-config lint test ci

help: ## Show available commands
	@echo "adjnite commands"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-20s %s\n", $$1, $$2}'

setup: ## Create .env from template and validate config
	@if [ ! -f $(ENV_FILE) ]; then cp $(ENV_EXAMPLE) $(ENV_FILE); echo "Created $(ENV_FILE) from $(ENV_EXAMPLE). Review placeholders before non-local use."; else echo "$(ENV_FILE) already exists."; fi
	@$(SHELL) ./scripts/validate-config.sh

validate-config: ## Validate required adjnite environment configuration
	@$(SHELL) ./scripts/validate-config.sh

dev: setup ## Start local infra (postgres, redis, minio) - one command setup
	$(COMPOSE) up -d --build adjnite-postgres adjnite-redis adjnite-minio
	@echo ""
	@echo "adjnite local infra is starting."
	@echo "  postgres: localhost:$${ADJNITE_POSTGRES_PORT:-5432} (db: adjnite)"
	@echo "  redis:    localhost:$${ADJNITE_REDIS_PORT:-6379}"
	@echo "  minio:    http://localhost:9000 (console: http://localhost:$${ADJNITE_MINIO_CONSOLE_PORT:-9001})"
	@echo ""
	@echo "Create/check the MinIO bucket if needed (first run):"
	@echo "  docker run --rm --network adjnite-network --entrypoint=/bin/sh minio/mc -c \"mc alias set a http://adjnite-minio:9000 $$ADJNITE_MINIO_ROOT_USER $$ADJNITE_MINIO_ROOT_PASSWORD && mc mb --ignore-existing a/$$ADJNITE_MINIO_BUCKET\""
	@echo ""
	@echo "App services (api/worker/web) are placeholders until other panes implement them."
	@echo "Run 'make dev-app' after Pane 1/2 deliver service code."

dev-app: setup ## Start full stack including app/worker/web (requires pane implementations)
	$(COMPOSE) --profile app up -d --build
	@echo "adjnite full stack started (app profile)."

down: ## Stop containers (keep data)
	$(COMPOSE) --profile app down

stop: down ## Alias for down

logs: ## Tail compose logs
	$(COMPOSE) --profile app logs -f --tail=200

ps: ## Show container status
	$(COMPOSE) --profile app ps

clean: ## Stop containers and remove volumes (DESTRUCTIVE local reset)
	$(COMPOSE) --profile app down -v --remove-orphans
	@echo "Removed adjnite containers and volumes."

reset: clean dev ## Destructive reset then fresh local infra

lint: ## Run repo lint checks (Phase 1+ expands per stack)
	@echo "lint: scaffold phase - checking required files"
	@test -f README.md && test -f docker-compose.yml && test -f .env.example && test -f docs/PLACEHOLDERS.md

test: ## Run tests (Phase 1+ expands per stack)
	@echo "test: scaffold phase - no product tests yet; run 'make validate-config'"

ci: lint test ## Local CI smoke (scaffold)
	@echo "ci: scaffold checks passed"
