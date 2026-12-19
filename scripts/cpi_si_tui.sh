#!/usr/bin/env bash
# ==============================================================================
# CPI-SI Antigravity TUI Terminal Workbench Launcher & Status Probe
# Connects: Ghostty + Zellij (cpisi-agy.kdl) + agy + Level 2 Zero-Brick Sandbox
# ==============================================================================
set -euo pipefail

export PATH="${HOME}/.local/bin:${HOME}/go/bin:${HOME}/.gemini/antigravity/bin:${PATH}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
ZELLIJ_LAYOUT="${HOME}/.config/zellij/layouts/cpisi-agy.kdl"
GHOSTTY_CFG="${HOME}/.config/ghostty/config"
SESSION_NAME="cpisi-agy"

print_usage() {
  cat <<'EOF'
Usage: scripts/cpi_si_tui.sh [OPTION]

Options:
  --status              Show Antigravity TUI stack versions, layout status & gated lanes
  --launch              Attach or create the 'cpisi-agy' Zellij TUI workbench in current terminal
  --ghostty             Open Ghostty Wayland terminal directly into the 'cpisi-agy' Zellij layout
  --agy-sandbox-remote  Start guarded Lane 2 (agy --sandbox --remote-control) inside OmniCode
  --airlock-local       Start Phone <-> PC T4 Airlock HTTP API + HUD + /mcp on 127.0.0.1:8777
  --airlock-lan         Start Phone <-> PC T4 Airlock on 0.0.0.0:8777 (FaithNet faithnet.lan:8777)
  --airlock-tunnel      Start Rung 2 away-from-home outbound cloudflared tunnel -> 127.0.0.1:8777
  --airlock-pickup      Run Rung 3 Drive Mobile_Inbox -> _PHONE_REVIEW/ pickup & outbox sync
  --google-auth         Interactive host OAuth login for standalone gdrive + gdocs
  --google-auth-status  Show gcloud + standalone host gdrive/gdocs OAuth login status
  -h, --help            Show this help message
EOF
}

print_tool_line() {
  local label="$1"
  local bin="$2"
  local ver_cmd="$3"
  if command -v "${bin}" >/dev/null 2>&1; then
    local ver
    ver="$(eval "${ver_cmd}" 2>/dev/null | head -n 1 || true)"
    printf "  [READY]   %-12s : %s\n" "${label}" "${ver:-installed}"
  else
    printf "  [MISSING] %-12s : not found on PATH\n" "${label}"
  fi
}

run_status() {
  echo "=== CPI-SI Antigravity TUI Workbench Status ==="
  echo "Workspace : ${REPO_ROOT}"
  print_tool_line "agy" "agy" "agy --version"
  print_tool_line "zellij" "zellij" "zellij --version"
  print_tool_line "ghostty" "ghostty" "ghostty --version"
  print_tool_line "lazygit" "lazygit" "lazygit --version"
  print_tool_line "yazi" "yazi" "yazi --version | awk 'NR<=2{printf \"%s \", \$0}'"
  print_tool_line "tmux" "tmux" "tmux -V"
  print_tool_line "btop" "btop" "btop --version"
  print_tool_line "cpisi-airlock" "cpisi-airlock" "echo '0-dep Go T4 Airlock + MCP'"
  print_tool_line "cloudflared" "cloudflared" "cloudflared --version"
  print_tool_line "gemini-api" "gemini-api" "gemini-api --version"
  echo "--- Configuration Anchors ---"
  if [ -f "${ZELLIJ_LAYOUT}" ]; then
    printf "  [READY]   Zellij KDL   : %s\n" "${ZELLIJ_LAYOUT}"
  else
    printf "  [MISSING] Zellij KDL   : %s\n" "${ZELLIJ_LAYOUT}"
  fi
  if [ -f "${GHOSTTY_CFG}" ]; then
    printf "  [READY]   Ghostty Cfg  : %s\n" "${GHOSTTY_CFG}"
  else
    printf "  [MISSING] Ghostty Cfg  : %s\n" "${GHOSTTY_CFG}"
  fi
  echo "--- Remote Control Daemon Posture (0:AWAIT Until Operator Activates) ---"
  if command -v agy >/dev/null 2>&1; then
    agy remote-control status 2>&1 | sed 's/^/  /' || true
  fi
  echo "--- 3-Rung Light-IDE <-> Full-IDE Continuity & T4 Lanes ---"
  if command -v systemctl >/dev/null 2>&1; then
    local pickup_state
    pickup_state="$(systemctl --user is-active cpisi-airlock-pickup.timer 2>/dev/null || echo 'inactive')"
    printf "  Rung 3 Power-On Pickup Timer     : cpisi-airlock-pickup.timer (%s)\n" "${pickup_state}"
  fi
  echo "  Rung 1 (+1:CLEAR FaithNet LAN)   : scripts/cpi_si_tui.sh --airlock-lan (http://faithnet.lan:8777/)"
  echo "  Rung 2 (0:CATCH Outbound Tunnel) : scripts/cpi_si_tui.sh --airlock-tunnel (cloudflared -> :8777)"
  echo "  Rung 3 (0:AWAIT Drive Pickup)    : scripts/cpi_si_tui.sh --airlock-pickup (-> _PHONE_REVIEW/)"
  echo "  Lane 1 (0:AWAIT Docs-Only)       : agy-docs-remote"
  echo "  Lane 2 (PROCEED:CATCH Sandbox)   : scripts/cpi_si_tui.sh --agy-sandbox-remote"
  echo "  Lane 3 (CLEAR:AWAIT Cloud PRs)   : agy-remote + agy-bridge stage-review"
  echo "  Local TUI Workbench              : scripts/cpi_si_tui.sh --launch (or --ghostty)"
}

case "${1:---status}" in
  --status)
    run_status
    ;;
  --launch)
    if ! command -v zellij >/dev/null 2>&1; then
      echo "[TUI-ERR] zellij is not installed on PATH" >&2
      exit 1
    fi
    cd "${REPO_ROOT}"
    exec zellij --layout "${ZELLIJ_LAYOUT}" attach --create "${SESSION_NAME}"
    ;;
  --ghostty)
    if ! command -v ghostty >/dev/null 2>&1; then
      echo "[TUI-ERR] ghostty is not installed on PATH" >&2
      exit 1
    fi
    cd "${REPO_ROOT}"
    exec ghostty -e bash -lc "exec \"${REPO_ROOT}/scripts/cpi_si_tui.sh\" --launch"
    ;;
  --agy-sandbox-remote)
    if ! command -v agy >/dev/null 2>&1; then
      echo "[TUI-ERR] agy CLI is not installed on PATH" >&2
      exit 1
    fi
    cd "${REPO_ROOT}"
    echo "Launching Lane 2 (PROCEED:CATCH) guarded Antigravity Remote Control inside sandbox..."
    echo "Zero-Brick PreToolUse/PostToolUse hooks active; push approvals route to antigravity.google.com."
    exec agy --sandbox --remote-control
    ;;
  --airlock-local)
    cd "${REPO_ROOT}"
    echo "Launching CPI-SI Phone <-> PC T4 Airlock on loopback (127.0.0.1:8777)..."
    exec "${REPO_ROOT}/omnicode/.agents/tools/cpi-si/runners/run.sh" airlock \
      --agents-dir "${REPO_ROOT}/omnicode/.agents" --serve --bind 127.0.0.1:8777
    ;;
  --airlock-lan)
    cd "${REPO_ROOT}"
    echo "Launching CPI-SI Phone <-> PC T4 Airlock on FaithNet-HomeRoom LAN (0.0.0.0:8777)..."
    echo "Phone HUD: http://faithnet.lan:8777/ | Remote Phone MCP: http://faithnet.lan:8777/mcp"
    exec "${REPO_ROOT}/omnicode/.agents/tools/cpi-si/runners/run.sh" airlock \
      --agents-dir "${REPO_ROOT}/omnicode/.agents" --serve --lan
    ;;
  --airlock-tunnel)
    exec "${REPO_ROOT}/scripts/cpi_si_airlock_pickup.sh" --tunnel
    ;;
  --airlock-pickup)
    exec "${REPO_ROOT}/scripts/cpi_si_airlock_pickup.sh" --pickup
    ;;
  --google-auth)
    exec "${REPO_ROOT}/scripts/cpi_si_airlock_pickup.sh" --auth-google
    ;;
  --google-auth-status)
    exec "${REPO_ROOT}/scripts/cpi_si_airlock_pickup.sh" --auth-status
    ;;
  -h|--help)
    print_usage
    ;;
  *)
    echo "[TUI-ERR] unknown option: $1" >&2
    print_usage >&2
    exit 2
    ;;
esac
