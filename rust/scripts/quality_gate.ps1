$ErrorActionPreference = "Stop"

function info([string]$msg) { Write-Host "[INFO] $msg" -ForegroundColor Cyan }
function ok([string]$msg) { Write-Host "[OK] $msg" -ForegroundColor Green }
function fail([string]$msg) { Write-Host "[FAIL] $msg" -ForegroundColor Red; exit 1 }

$RUST_DIR = "C:\Users\sinan1727\Desktop\yeni sistem\mev-intelligence\rust"
Set-Location $RUST_DIR
info 'Rust: Entering Rust Directory...'

info 'Rust: Checking cargo...'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { fail 'cargo not found' }

info 'Rust: fmt check'
cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { info 'cargo fmt found issues, fixing in bg' ; cargo fmt --all }

info 'Rust: clippy checks'
cargo clippy --all-targets --all-features -- -D warnings
if ($LASTEXITCODE -ne 0) { fail 'cargo clippy failed' }

info 'Rust: Unit and Integration Tests'
cargo test --all-features
if ($LASTEXITCODE -ne 0) { fail 'cargo test failed' }

ok 'Rust code analysis and unit tests passed!'

info 'Golden Replay: Generating Snapshots...'
if (Test-Path "scripts\replay_golden.ps1") {
    powershell.exe -ExecutionPolicy Bypass -File "scripts\replay_golden.ps1"
    if ($LASTEXITCODE -ne 0) { fail 'Golden Replay Failed' }
}
else {
    info 'Golden replay file missing, skipping for now.'
}

info 'Checking Git Snapshots diff for Reproducibility...'
$SNAP_FILES = @("results\golden_trades.json", "results\golden_equity.csv", "results\golden_metrics.json")
$CHANGED = $false

foreach ($f in $SNAP_FILES) {
    if (Test-Path $f) {
        $git_status = git diff --exit-code -- $f
        if ($LASTEXITCODE -ne 0) {
            Write-Host "[WARN] Snapshot changed: $f" -ForegroundColor Yellow
            $CHANGED = $true
        }
    }
}

if ($CHANGED) {
    fail 'Golden snapshot changed! If intended, update Docs and commit.'
}
else {
    ok 'Golden snapshots unchanged'
}

ok 'QUALITY GATE PASSED'
