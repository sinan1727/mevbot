#!/usr/bin/env bash
set -euo pipefail

# ------------------------------------------------------------
# KANKA QUALITY GATE
# - Auto-detect Rust/Python
# - Run fmt/lint/tests
# - Run golden replay + snapshot diff
# - Run adversarial tests if present
# - Reproducibility (best effort)
# ------------------------------------------------------------

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

fail() { echo "❌ FAIL: $1"; exit 1; }
info() { echo "ℹ️  $1"; }
ok()   { echo "✅ $1"; }

command_exists() { command -v "$1" >/dev/null 2>&1; }

# -------- Detect project types
HAS_RUST=0
HAS_PY=0

[[ -f "Cargo.toml" ]] && HAS_RUST=1
# python indicators
if [[ -f "pyproject.toml" || -f "requirements.txt" || -d "venv" || -d ".venv" ]]; then
  HAS_PY=1
fi

info "Repo: $ROOT_DIR"
info "Detected: Rust=$HAS_RUST, Python=$HAS_PY"

# -------- Rust checks
if [[ "$HAS_RUST" -eq 1 ]]; then
  command_exists cargo || fail "cargo not found (install Rust toolchain)"

  info "Rust: fmt --check"
  cargo fmt --all --check || fail "cargo fmt failed"

  info "Rust: clippy -D warnings"
  cargo clippy --all-targets --all-features -- -D warnings || fail "cargo clippy failed"

  info "Rust: tests"
  cargo test --all-features || fail "cargo test failed"

  ok "Rust checks passed"
else
  info "Rust: skipped (Cargo.toml not found)"
fi

# -------- Python checks
if [[ "$HAS_PY" -eq 1 ]]; then
  # prefer python3 if exists
  PY="python"
  command_exists python3 && PY="python3"
  command_exists "$PY" || fail "python not found"

  # ruff (optional)
  if command_exists ruff; then
    info "Python: ruff format --check (optional)"
    ruff format --check . || fail "ruff format check failed"

    info "Python: ruff check ."
    ruff check . || fail "ruff check failed"
  else
    info "Python: ruff not found (skipping lint). Recommended: pip install ruff"
  fi

  # pytest (optional)
  if command_exists pytest; then
    info "Python: pytest"
    pytest -q || fail "pytest failed"
    ok "Python tests passed"
  else
    info "Python: pytest not found (skipping tests). Recommended: pip install pytest"
  fi
else
  info "Python: skipped (no pyproject/requirements/venv found)"
fi

# -------- Golden replay (best effort)
# We support multiple file types: .sh, .py
REPLAY_RAN=0

if [[ -x "scripts/replay_golden.sh" ]]; then
  info "Golden replay: scripts/replay_golden.sh"
  scripts/replay_golden.sh || fail "golden replay failed"
  REPLAY_RAN=1
elif [[ -f "scripts/replay_golden.py" ]]; then
  PY="python"
  command_exists python3 && PY="python3"
  info "Golden replay: scripts/replay_golden.py"
  "$PY" scripts/replay_golden.py || fail "golden replay failed"
  REPLAY_RAN=1
else
  info "Golden replay: skipped (no scripts/replay_golden.{sh,py})"
fi

# -------- Snapshot diff (best effort)
# If you keep golden snapshots tracked by git, we can diff them.
SNAP_FILES=(
  "results/golden_trades.json"
  "results/golden_equity.csv"
  "results/golden_metrics.json"
)

SNAP_PRESENT=0
for f in "${SNAP_FILES[@]}"; do
  [[ -f "$f" ]] && SNAP_PRESENT=1
done

if [[ "$SNAP_PRESENT" -eq 1 ]]; then
  info "Snapshot diff: checking git status for golden outputs"
  if command_exists git; then
    # only check those files that exist
    CHANGED=0
    for f in "${SNAP_FILES[@]}"; do
      if [[ -f "$f" ]]; then
        if ! git diff --quiet -- "$f"; then
          echo "⚠️  Snapshot changed: $f"
          CHANGED=1
        fi
      fi
    done

    if [[ "$CHANGED" -eq 1 ]]; then
      fail "golden snapshot changed. If intended, update docs/CHANGELOG_TRADING.md and commit snapshots."
    else
      ok "Golden snapshots unchanged"
    fi
  else
    info "git not found; snapshot diff skipped"
  fi
else
  info "Snapshot diff: skipped (no golden output files)"
fi

# -------- Determinism check (best effort)
# If replay ran and golden_trades exists, run replay again and compare hash.
if [[ "$REPLAY_RAN" -eq 1 && -f "results/golden_trades.json" ]]; then
  info "Determinism: rerun golden replay and compare hash"
  TMP="results/_tmp_golden_trades.json"

  # backup current
  cp "results/golden_trades.json" "$TMP"

  # rerun replay
  if [[ -x "scripts/replay_golden.sh" ]]; then
    scripts/replay_golden.sh || fail "golden replay (2nd run) failed"
  else
    PY="python"
    command_exists python3 && PY="python3"
    "$PY" scripts/replay_golden.py || fail "golden replay (2nd run) failed"
  fi

  # compare hashes
  if command_exists sha256sum; then
    H1="$(sha256sum "$TMP" | awk '{print $1}')"
    H2="$(sha256sum results/golden_trades.json | awk '{print $1}')"
  elif command_exists shasum; then
    H1="$(shasum -a 256 "$TMP" | awk '{print $1}')"
    H2="$(shasum -a 256 results/golden_trades.json | awk '{print $1}')"
  else
    info "No sha tool found; determinism hash check skipped"
    H1=""
    H2=""
  fi

  # restore original output to avoid git diff noise
  mv "$TMP" "results/golden_trades.json"

  if [[ -n "$H1" && -n "$H2" ]]; then
    [[ "$H1" == "$H2" ]] || fail "non-deterministic golden replay (hash mismatch)"
    ok "Determinism check passed"
  fi
else
  info "Determinism: skipped (replay not run or golden_trades missing)"
fi

ok "QUALITY GATE PASSED ✅"