param(
  [string]$EnvFile = ".env"
)

$ErrorActionPreference = "Stop"

if (!(Test-Path $EnvFile)) {
  Write-Error "adjnite config: missing $EnvFile. Run: Copy-Item .env.example .env"
}

$vars = @{}
Get-Content $EnvFile | ForEach-Object {
  $line = $_.Trim()
  if ($line -eq "" -or $line.StartsWith("#")) { return }
  $idx = $line.IndexOf("=")
  if ($idx -lt 1) { return }
  $name = $line.Substring(0, $idx).Trim()
  $value = $line.Substring($idx + 1)
  $vars[$name] = $value
}

$missing = @()
function Require-Var([string]$Name) {
  if (-not $vars.ContainsKey($Name) -or [string]::IsNullOrWhiteSpace($vars[$Name])) {
    $script:missing += $Name
  }
}
function Require-Any([string]$Label, [string[]]$Names) {
  $found = $false
  foreach ($n in $Names) {
    if ($vars.ContainsKey($n) -and -not [string]::IsNullOrWhiteSpace($vars[$n])) { $found = $true; break }
  }
  if (-not $found) { $script:missing += "$Label (one of: $($Names -join ', '))" }
}

@(
  "ADJNITE_ENV",
  "ADJNITE_POSTGRES_DB",
  "ADJNITE_POSTGRES_USER",
  "ADJNITE_POSTGRES_PASSWORD",
  "ADJNITE_DATABASE_URL",
  "ADJNITE_REDIS_URL",
  "ADJNITE_API_PORT",
  "ADJNITE_WEB_PORT"
) | ForEach-Object { Require-Var $_ }

$storage = if ($vars.ContainsKey("ADJNITE_STORAGE_BACKEND") -and $vars["ADJNITE_STORAGE_BACKEND"]) { $vars["ADJNITE_STORAGE_BACKEND"].ToLower() } else { "fs" }
switch ($storage) {
  "fs" { }
  "filesystem" { }
  "local" { }
  "s3" {
    Require-Any "ADJNITE_S3_ENDPOINT" @("ADJNITE_S3_ENDPOINT","ADJNITE_MINIO_ENDPOINT")
    Require-Any "ADJNITE_S3_BUCKET" @("ADJNITE_S3_BUCKET","ADJNITE_MINIO_BUCKET")
    Require-Any "ADJNITE_S3_ACCESS_KEY_ID" @("ADJNITE_S3_ACCESS_KEY_ID","ADJNITE_MINIO_ROOT_USER")
    Require-Any "ADJNITE_S3_SECRET_ACCESS_KEY" @("ADJNITE_S3_SECRET_ACCESS_KEY","ADJNITE_MINIO_ROOT_PASSWORD")
  }
  "minio" {
    Require-Any "ADJNITE_S3_ENDPOINT" @("ADJNITE_S3_ENDPOINT","ADJNITE_MINIO_ENDPOINT")
    Require-Any "ADJNITE_S3_BUCKET" @("ADJNITE_S3_BUCKET","ADJNITE_MINIO_BUCKET")
    Require-Any "ADJNITE_S3_ACCESS_KEY_ID" @("ADJNITE_S3_ACCESS_KEY_ID","ADJNITE_MINIO_ROOT_USER")
    Require-Any "ADJNITE_S3_SECRET_ACCESS_KEY" @("ADJNITE_S3_SECRET_ACCESS_KEY","ADJNITE_MINIO_ROOT_PASSWORD")
  }
  default { $missing += "ADJNITE_STORAGE_BACKEND must be fs or s3 (got '$storage')" }
}

if (-not $vars.ContainsKey("GROQ_API_KEY") -or [string]::IsNullOrWhiteSpace($vars["GROQ_API_KEY"])) {
  $missing += "GROQ_API_KEY"
}

$envName = $vars["ADJNITE_ENV"]
if ($envName -ne "local") {
  foreach ($name in @("ADJNITE_POSTGRES_PASSWORD","ADJNITE_S3_SECRET_ACCESS_KEY","ADJNITE_MINIO_ROOT_PASSWORD","ADJNITE_AUTH_SECRET","GROQ_API_KEY")) {
    if ($vars.ContainsKey($name)) {
      $val = $vars[$name]
      if ($val -match "replace-with|placeholder|changeme") {
        $missing += "$name (placeholder outside local)"
      }
    }
  }
  if (-not $vars.ContainsKey("ADJNITE_AUTH_SECRET") -or [string]::IsNullOrWhiteSpace($vars["ADJNITE_AUTH_SECRET"])) {
    $missing += "ADJNITE_AUTH_SECRET"
  }
} else {
  if (-not $vars.ContainsKey("ADJNITE_AUTH_SECRET") -or [string]::IsNullOrWhiteSpace($vars["ADJNITE_AUTH_SECRET"])) {
    Write-Warning "adjnite config: ADJNITE_AUTH_SECRET missing (ok for local scaffold; required for real auth)."
  }
}

if ($missing.Count -gt 0) {
  Write-Error ("adjnite config: validation failed. Missing/invalid: " + ($missing -join ", "))
}

if ($vars["GROQ_API_KEY"] -eq "replace-with-groq-api-key") {
  Write-Warning "adjnite config: GROQ_API_KEY is placeholder (ok for local scaffold; AI calls will fail until set)."
}

Write-Host "adjnite config: ok ($EnvFile, env=$($vars["ADJNITE_ENV"]), storage=$storage)"
