# adjnite local dev helper (Windows PowerShell)
$ErrorActionPreference = "Stop"

if (-not (Test-Path ".env")) {
  Copy-Item ".env.example" ".env"
  Write-Host "Created .env from .env.example"
}

./scripts/validate-config.ps1 -EnvFile ".env"
docker compose up -d --build adjnite-postgres adjnite-redis adjnite-minio adjnite-minio-init

Write-Host ""
Write-Host "adjnite local infra is starting."
Write-Host "  postgres: localhost:5432 (db: adjnite)"
Write-Host "  redis:    localhost:6379"
Write-Host "  minio:    http://localhost:9000 (console: http://localhost:9001)"
