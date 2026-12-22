#!/usr/bin/env bash
# ==============================================================================
# BLOCK 1: METADATA BLOCK
# ( Zero-Clutter External-Cache Runner for omnicode/.[open-source-era]/ )
# ==============================================================================
# @project       OmniCode Framework / Big House Ecosystem
# @file          omnicode/.[open-source-era]/runners/run.sh
# @id            omnicode.open_source_era.runners.posix
# @layer         Cross-Surface Launcher (CLI, IDE Profiles, Tasks)
# @version       0.1.3-dev
# @interface_rev Rev 5
# @created       2026-12-19
# @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
# @invariants    1. Never writes compiled binaries inside the Git repository.
#                2. Always double-quotes paths containing .[open-source-era].
#                3. Rebuilds automatically only when Go sources are newer.
# ==============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ERA_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
CACHE_ROOT="${XDG_CACHE_HOME:-${HOME}/.cache}/omnicode/open-source-era"
BIN_PATH="${CACHE_ROOT}/omni-era"

mkdir -p "${CACHE_ROOT}"

needs_build=0
if [ ! -x "${BIN_PATH}" ]; then
  needs_build=1
else
  if find "${ERA_DIR}/cmd" "${ERA_DIR}/era" "${ERA_DIR}/go.mod" -type f -newer "${BIN_PATH}" 2>/dev/null | grep -q .; then
    needs_build=1
  fi
fi

if [ "${needs_build}" -eq 1 ]; then
  (
    cd "${ERA_DIR}"
    go build -o "${BIN_PATH}" ./cmd/omni-era
  )
fi

exec "${BIN_PATH}" "$@"
