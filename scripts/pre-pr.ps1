#!/usr/bin/env pwsh
$ErrorActionPreference = "Stop"

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Push-Location $RepoRoot
try {
    & cargo xtask pre-pr @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
