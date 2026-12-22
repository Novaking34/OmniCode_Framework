#!/usr/bin/env bash
# OmniCode Framework / MillenniumOS -- Idempotent Cloud Sandbox & Workstation Bootstrap
# Invoked automatically by .agents/environment.json (Antigravity Remote Agents),
# .devcontainer/devcontainer.json (GitHub Codespaces), and GitHub Actions CI.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OMNI_DIR="$REPO_ROOT/omnicode"
T7_DIR="$OMNI_DIR/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"
SCRIPTURE_RS="$T7_DIR/validator/omnicheck/src/scripture.rs"
RUN_VERIFY=0

for arg in "$@"; do
  case "$arg" in
    --verify) RUN_VERIFY=1 ;;
    -h|--help)
      echo "Usage: bash scripts/agy_cloud_setup.sh [--verify]"
      exit 0
      ;;
    *)
      echo "[agy_cloud_setup] unknown option: $arg" >&2
      exit 2
      ;;
  esac
done

for d in "$HOME/.cargo/bin" "$HOME/.local/bin" "/usr/local/go/bin" "$HOME/go/bin"; do
  if [ -d "$d" ] && [[ ":$PATH:" != *":$d:"* ]]; then
    export PATH="$d:$PATH"
  fi
done

echo "[agy_cloud_setup] repo=$REPO_ROOT"

# 1. Check required C/C++/CMake/Ninja/JSON tools; install via apt only if missing & privileged.
MISSING_APT=()
command -v gcc >/dev/null 2>&1 || MISSING_APT+=(build-essential)
command -v g++ >/dev/null 2>&1 || MISSING_APT+=(build-essential)
command -v clang >/dev/null 2>&1 || MISSING_APT+=(clang)
command -v cmake >/dev/null 2>&1 || MISSING_APT+=(cmake)
command -v ninja >/dev/null 2>&1 || MISSING_APT+=(ninja-build)
command -v jq >/dev/null 2>&1 || MISSING_APT+=(jq)

if [ "${#MISSING_APT[@]}" -gt 0 ]; then
  # Deduplicate package list
  UNIQUE_PKGS=($(printf "%s\n" "${MISSING_APT[@]}" | sort -u))
  if command -v apt-get >/dev/null 2>&1; then
    if [ "$(id -u)" -eq 0 ]; then
      echo "[agy_cloud_setup] installing missing packages: ${UNIQUE_PKGS[*]}"
      DEBIAN_FRONTEND=noninteractive apt-get update -qq
      DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${UNIQUE_PKGS[@]}"
    elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
      echo "[agy_cloud_setup] installing missing packages via sudo: ${UNIQUE_PKGS[*]}"
      sudo DEBIAN_FRONTEND=noninteractive apt-get update -qq
      sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${UNIQUE_PKGS[@]}"
    else
      echo "[agy_cloud_setup] WARN: missing tools (${UNIQUE_PKGS[*]}) and non-interactive apt unavailable"
    fi
  else
    echo "[agy_cloud_setup] WARN: missing tools (${UNIQUE_PKGS[*]}) and apt-get unavailable"
  fi
else
  echo "[agy_cloud_setup] C/C++/CMake/Ninja/jq toolchain already present (zero apt changes)"
fi

# 2. Report Go & Rust toolchain availability.
if command -v go >/dev/null 2>&1; then
  echo "[agy_cloud_setup] go=$(go version)"
  make -C "$OMNI_DIR" omni-bin
else
  echo "[agy_cloud_setup] WARN: go not found on PATH; skipping omni-bin build"
fi

if command -v cargo >/dev/null 2>&1; then
  echo "[agy_cloud_setup] cargo=$(cargo --version)"
else
  echo "[agy_cloud_setup] WARN: cargo not found on PATH; Rust Track 0 suites unavailable"
fi

# 3. Boot CPI-SI Cognitive BIOS (non-fatal if offline/fresh container).
if [ -x "$OMNI_DIR/.agents/tools/cpi-si/runners/run.sh" ]; then
  bash "$OMNI_DIR/.agents/tools/cpi-si/runners/run.sh" boot || true
fi

# 4. Detect Mode A (Workstation with sovereign scripture.rs) vs Mode B (Cloud Sandbox).
if [ -f "$SCRIPTURE_RS" ]; then
  if [ ! -x "$OMNI_DIR/target/release/omnicheck" ] && command -v cargo >/dev/null 2>&1; then
    make -C "$OMNI_DIR" omnicheck-bin
  fi
  echo "[MODE-A WORKSTATION] scripture.rs present; omnicheck ALGO-02 V2 sealing active"
else
  echo "[MODE-B CLOUD-SANDBOX] scripture.rs absent (sovereign PC-only); run cloud-safe Track 0/7/BIOS gates and defer V2 sealing to PC Airlock PR sign-off"
fi

# 5. Optional fast verification gate (--verify).
if [ "$RUN_VERIFY" -eq 1 ]; then
  echo "[agy_cloud_setup] running cloud-safe verification gate (--verify)"
  make -C "$OMNI_DIR" ctest
  bash "$OMNI_DIR/.agents/tools/cpi-si/runners/run.sh" audit
fi

echo "[agy_cloud_setup] READY (+1:PROCEED)"
