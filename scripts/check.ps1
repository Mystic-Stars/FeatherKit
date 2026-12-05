$ErrorActionPreference = 'Stop'

function Invoke-Step {
    param(
        [string]$Name,
        [scriptblock]$Command
    )
    Write-Host "`n==> $Name" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name (exit code $LASTEXITCODE)" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

Invoke-Step "cargo fmt --all -- --check" { cargo fmt --all -- --check }
Invoke-Step "cargo clippy --workspace --all-targets -- -D warnings" { cargo clippy --workspace --all-targets -- -D warnings }
Invoke-Step "cargo test --workspace" { cargo test --workspace }
Invoke-Step "cargo build -p featherkit --release" { cargo build -p featherkit --release }

$exe = Join-Path $PSScriptRoot "..\target\release\featherkit.exe"
if (Test-Path $exe) {
    $sizeMb = [math]::Round((Get-Item $exe).Length / 1MB, 2)
    Write-Host "`nRelease binary: $exe ($sizeMb MB)" -ForegroundColor Green
}

Write-Host "`nAll quality gates passed!" -ForegroundColor Green
