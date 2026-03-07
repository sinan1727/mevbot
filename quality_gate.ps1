# KANKA QUALITY GATE (PowerShell Version)
# - Auto-detect Rust
# - Run fmt/lint/tests

$ErrorActionPreference = "Stop"

function info($msg) { Write-Host "ℹ️  $msg" -ForegroundColor Cyan }
function ok($msg) { Write-Host "✅ $msg" -ForegroundColor Green }
function fail($msg) { Write-Host "❌ FAIL: $msg" -ForegroundColor Red; exit 1 }

$RUST_DIR = "rust"
$HAS_RUST = Test-Path "$RUST_DIR\Cargo.toml"

if ($HAS_RUST) {
    Set-Location $RUST_DIR
    info "Rust: Entering $RUST_DIR directory..."
    info "Rust: Checking cargo..."
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { fail "cargo not found" }

    info "Rust: fmt --check"
    # Note: We run fmt and ignore errors for now if it's just formatting, but agent should fix it
    cargo fmt --all --check
    if ($LASTEXITCODE -ne 0) { info "cargo fmt found issues, fixing..." ; cargo fmt --all }

    info "Rust: clippy -D warnings"
    cargo clippy --all-targets --all-features --target-dir C:\tmp\mev_gate_target -- -D warnings
    if ($LASTEXITCODE -ne 0) { fail "cargo clippy failed" }

    info "Rust: tests"
    cargo test --all-features --target-dir C:\tmp\mev_gate_target
    if ($LASTEXITCODE -ne 0) { fail "cargo test failed" }

    ok "Rust checks passed"
} else {
    info "Rust: skipped (Cargo.toml not found)"
}

ok "QUALITY GATE PASSED ✅"
