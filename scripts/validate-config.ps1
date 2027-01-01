param(
  [string]$EnvFile = ".env"
)

if (-not (Test-Path $EnvFile)) {
  Write-Error "adjnite config: missing $EnvFile. Run: Copy-Item .env.example .env"
  exit 1
}

$vars = @{}
Get-Content $EnvFile | ForEach-Object {
  $line = $_.Trim()
  if ($line -and -not $line.StartsWith('#')) {
    $parts = $line.Split('=', 2)
    if ($parts.Count -eq 2) { $vars[$parts[0].Trim()] = $parts[1].Trim() }
  }
}

$required = @(
  'ADJNITE_ENV','ADJNITE_POSTGRES_DB','ADJNITE_POSTGRES_USER','ADJNITE_POSTGRES_PASSWORD',
  'ADJNITE_DATABASE_URL','ADJNITE_REDIS_URL','ADJNITE_MINIO_ENDPOINT','ADJNITE_MINIO_ROOT_USER',
  'ADJNITE_MINIO_ROOT_PASSWORD','ADJNITE_MINIO_BUCKET','ADJNITE_API_PORT','ADJNITE_WEB_PORT',
  'ADJNITE_AUTH_SECRET','GROQ_API_KEY'
)

$missing = $false
foreach ($name in $required) {
  if (-not $vars.ContainsKey($name) -or [string]::IsNullOrWhiteSpace($vars[$name])) {
    Write-Error "adjnite config: required variable missing: $name"
    $missing = $true
  }
}

if ($vars['ADJNITE_ENV'] -ne 'local') {
  foreach ($name in @('ADJNITE_POSTGRES_PASSWORD','ADJNITE_MINIO_ROOT_PASSWORD','ADJNITE_AUTH_SECRET','GROQ_API_KEY')) {
    $val = $vars[$name]
    if ($val -match 'replace-with|placeholder|changeme') {
      Write-Error "adjnite config: $name contains placeholder outside local environment."
      $missing = $true
    }
  }
}

if ($missing) { exit 1 }

if ($vars['GROQ_API_KEY'] -eq 'replace-with-groq-api-key') {
  Write-Warning "adjnite config: GROQ_API_KEY is placeholder (ok for local scaffold; AI calls will fail until set)."
}

Write-Host "adjnite config: ok ($EnvFile, env=$($vars['ADJNITE_ENV']))"
