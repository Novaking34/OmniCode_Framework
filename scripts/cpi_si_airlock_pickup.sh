#!/usr/bin/env bash
# ==============================================================================
# CPI-SI 3-Rung Continuity & Power-On Airlock Pickup Conductor
# - Rung 1 (+1:CLEAR): FaithNet-HomeRoom LAN (faithnet.lan:8777)
# - Rung 2 (0:CATCH):  Away-from-home outbound cloudflared tunnel -> :8777
# - Rung 3 (0:AWAIT):  Power-on / periodic Drive Mobile_Inbox -> _PHONE_REVIEW/
# ==============================================================================
set -euo pipefail

export PATH="${HOME}/.local/bin:${HOME}/go/bin:${HOME}/.gemini/antigravity/bin:${PATH}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
AGY_BIN_DIR="${HOME}/.gemini/antigravity/bin"
AIRLOCK_RUNNER="${REPO_ROOT}/omnicode/.agents/tools/cpi-si/runners/run.sh"
AGENTS_DIR="${REPO_ROOT}/omnicode/.agents"
ENV_FILE="${REPO_ROOT}/.env"
SYSTEMD_USER_DIR="${HOME}/.config/systemd/user"
SERVICE_NAME="cpisi-airlock-pickup.service"
TIMER_NAME="cpisi-airlock-pickup.timer"
LOCK_FILE="${REPO_ROOT}/omnicode/target/companion_airlock/pickup.lock"

print_usage() {
  cat <<'EOF'
Usage: scripts/cpi_si_airlock_pickup.sh [OPTION]

Options:
  --pickup           Run power-on / periodic Drive Mobile_Inbox -> _PHONE_REVIEW/
                     drain and push latest PC_TO_PHONE_OUTBOX_LIVE.md to Drive
  --tunnel           Launch local 127.0.0.1:8777 Airlock + outbound cloudflared
                     tunnel (reads CLOUDFLARE_TUNNEL_TOKEN from .env via env var)
  --status           Show 3-rung continuity posture, _PHONE_REVIEW/ & timer state
  --auth-status      Check gcloud + standalone host gdrive/gdocs OAuth status
  --auth-google      Interactive browser login for standalone gdrive + gdocs
                     (powers background cpisi-airlock-pickup.timer & raw shells)
  --auth-google-all  Interactive login for gdrive, gdocs, gcalendar, gsheets & gslides
  --install-systemd  Install & enable ~/.config/systemd/user/cpisi-airlock-pickup.timer
  -h, --help         Show this help message
EOF
}

read_dotenv_var() {
  local key="$1"
  if [ ! -f "${ENV_FILE}" ]; then
    return 1
  fi
  local line val
  line="$(grep -E "^(export[[:space:]]+)?${key}=" "${ENV_FILE}" 2>/dev/null | head -n 1 || true)"
  if [ -z "${line}" ]; then
    return 1
  fi
  val="${line#*=}"
  val="${val#\"}"
  val="${val%\"}"
  val="${val#\'}"
  val="${val%\'}"
  if [ -z "${val}" ]; then
    return 1
  fi
  printf '%s' "${val}"
}

run_pickup() {
  mkdir -p "$(dirname "${LOCK_FILE}")"
  exec 9>"${LOCK_FILE}"
  if command -v flock >/dev/null 2>&1; then
    if ! flock -n 9; then
      echo "[PICKUP] another airlock pickup pass is already running; exiting cleanly."
      return 0
    fi
  fi

  cd "${REPO_ROOT}"
  "${AIRLOCK_RUNNER}" airlock --agents-dir "${AGENTS_DIR}" --init >/dev/null

  echo "=== CPI-SI Airlock Power-On / Periodic Pickup ($(date -u +%Y-%m-%dT%H:%M:%SZ)) ==="
  if go run "${REPO_ROOT}/scripts/sync_drive_bridge.go" --pull-inbox; then
    echo "[PICKUP] Drive Mobile_Inbox -> _PHONE_REVIEW/ sweep complete (+1:CLEAR)."
  else
    echo "[PICKUP] Offline or Drive unreachable; falling back to cached local sweep (0:AWAIT)."
    go run "${REPO_ROOT}/scripts/sync_drive_bridge.go" --pull-inbox --offline || true
  fi

  if go run "${REPO_ROOT}/scripts/sync_drive_bridge.go" --push-outbox; then
    echo "[PICKUP] Drive Mobile_Outbox sync complete (+1:CLEAR)."
  else
    echo "[PICKUP] Drive Mobile_Outbox deferred cleanly until connectivity returns (0:AWAIT)."
  fi
}

run_tunnel() {
  if ! command -v cloudflared >/dev/null 2>&1; then
    echo "[TUNNEL-ERR] cloudflared is not installed on PATH." >&2
    exit 1
  fi
  local cf_token=""
  if [ -n "${CLOUDFLARE_TUNNEL_TOKEN:-}" ]; then
    cf_token="${CLOUDFLARE_TUNNEL_TOKEN}"
  else
    cf_token="$(read_dotenv_var "CLOUDFLARE_TUNNEL_TOKEN" || true)"
  fi
  if [ -z "${cf_token}" ]; then
    echo "[TUNNEL-ERR] CLOUDFLARE_TUNNEL_TOKEN not found in env or ${ENV_FILE}." >&2
    exit 1
  fi

  cd "${REPO_ROOT}"
  "${AIRLOCK_RUNNER}" airlock --agents-dir "${AGENTS_DIR}" --init >/dev/null
  echo "=== CPI-SI Rung 2 Away-From-Home Outbound Airlock Tunnel (0:CATCH) ==="
  echo "Starting local Airlock HTTP/HUD/remote-/mcp on 127.0.0.1:8777 ..."
  "${AIRLOCK_RUNNER}" airlock --agents-dir "${AGENTS_DIR}" --serve --bind 127.0.0.1:8777 &
  local airlock_pid=$!
  cleanup_tunnel() {
    kill "${airlock_pid}" 2>/dev/null || true
    wait "${airlock_pid}" 2>/dev/null || true
  }
  trap cleanup_tunnel EXIT INT TERM

  sleep 1
  echo "Connecting outbound cloudflared tunnel -> http://127.0.0.1:8777 (token passed via env var only)..."
  TUNNEL_TOKEN="${cf_token}" cloudflared tunnel --no-autoupdate run --url http://127.0.0.1:8777
}

install_systemd() {
  mkdir -p "${SYSTEMD_USER_DIR}"
  cat >"${SYSTEMD_USER_DIR}/${SERVICE_NAME}" <<EOF
[Unit]
Description=CPI-SI Power-On & Periodic Drive Airlock Pickup (_PHONE_REVIEW/)
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
WorkingDirectory=${REPO_ROOT}
ExecStart=${REPO_ROOT}/scripts/cpi_si_airlock_pickup.sh --pickup
Nice=10

[Install]
WantedBy=default.target
EOF

  cat >"${SYSTEMD_USER_DIR}/${TIMER_NAME}" <<EOF
[Unit]
Description=CPI-SI Periodic Airlock Pickup Timer (OnStartup 45s, every 5m)

[Timer]
OnStartupSec=45s
OnUnitActiveSec=5m
Persistent=true
Unit=${SERVICE_NAME}

[Install]
WantedBy=timers.target
EOF

  if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload
    systemctl --user enable --now "${TIMER_NAME}"
    systemctl --user is-active "${TIMER_NAME}"
    echo "[SYSTEMD] Installed & enabled ${TIMER_NAME} in ${SYSTEMD_USER_DIR}"
  else
    echo "[SYSTEMD] Unit files written to ${SYSTEMD_USER_DIR}; systemctl not available in this session."
  fi
}

run_status() {
  echo "=== CPI-SI 3-Rung Continuity & Pickup Status ==="
  echo "Workspace       : ${REPO_ROOT}"
  echo "Overlay Folder  : ${REPO_ROOT}/_PHONE_REVIEW"
  if [ -d "${REPO_ROOT}/_PHONE_REVIEW" ]; then
    echo "Overlay State   : [READY] materialized & gitignored"
  else
    echo "Overlay State   : [UNINIT] run cpisi-airlock --init"
  fi
  if command -v cloudflared >/dev/null 2>&1; then
    local cf_ver
    cf_ver="$(cloudflared --version 2>/dev/null | head -n 1 || true)"
    echo "Rung 2 Tunnel   : [READY] ${cf_ver}"
  else
    echo "Rung 2 Tunnel   : [MISSING] cloudflared not found"
  fi
  if read_dotenv_var "CLOUDFLARE_TUNNEL_TOKEN" >/dev/null 2>&1; then
    echo "Tunnel Secret   : [WIRED] CLOUDFLARE_TUNNEL_TOKEN present in .env (redacted)"
  else
    echo "Tunnel Secret   : [UNSET] CLOUDFLARE_TUNNEL_TOKEN absent"
  fi
  if command -v systemctl >/dev/null 2>&1; then
    local t_state
    t_state="$(systemctl --user is-active "${TIMER_NAME}" 2>/dev/null || echo "inactive")"
    echo "Rung 3 Timer    : ${TIMER_NAME} = ${t_state}"
  else
    echo "Rung 3 Timer    : systemctl unavailable"
  fi
  if command -v gdrive >/dev/null 2>&1 && command -v gdocs >/dev/null 2>&1; then
    echo "Drive/Docs CLIs : [READY] $(command -v gdrive) | $(command -v gdocs)"
  else
    echo "Drive/Docs CLIs : [MISSING] ensure ${AGY_BIN_DIR} is populated"
  fi
  "${AIRLOCK_RUNNER}" airlock --agents-dir "${AGENTS_DIR}" --status
}

run_auth_status() {
  echo "=== CPI-SI Host Google Auth Status (Outside Antigravity IDE) ==="
  echo "Note: Inside Antigravity IDE, all 6 Google plugins (gdrive, gdocs, gmail,"
  echo "      gcalendar, gsheets, gslides) are already managed by Antigravity OAuth."
  echo "--- Google Cloud SDK (gcloud) ---"
  if command -v gcloud >/dev/null 2>&1; then
    local gc_acct gc_proj
    gc_acct="$(gcloud config get-value account --quiet 2>/dev/null || echo "unset")"
    gc_proj="$(gcloud config get-value project --quiet 2>/dev/null || echo "unset")"
    echo "  Account : ${gc_acct}"
    echo "  Project : ${gc_proj}"
  else
    echo "  [MISSING] gcloud not on PATH"
  fi
  echo "--- Standalone Host CLIs (${AGY_BIN_DIR}) ---"
  local tool status_line
  for tool in gdrive gdocs gcalendar gsheets gslides; do
    if [ -x "${AGY_BIN_DIR}/${tool}" ]; then
      status_line="$("${AGY_BIN_DIR}/${tool}" auth status 2>&1 | tr '\n' ' ' | sed 's/[[:space:]]\+/ /g' || true)"
      printf "  %-10s : %s\n" "${tool}" "${status_line}"
    else
      printf "  %-10s : [MISSING] %s/%s\n" "${tool}" "${AGY_BIN_DIR}" "${tool}"
    fi
  done
  echo "  gmail      : Managed via Antigravity IDE Gmail plugin (Google restricts standalone CLI gmail OAuth)"
}

run_auth_google() {
  local mode="${1:-core}"
  local tools=(gdrive gdocs)
  if [ "${mode}" = "all" ]; then
    tools=(gdrive gdocs gcalendar gsheets gslides)
  fi

  echo "=== CPI-SI Standalone Host Google OAuth Login (${mode}) ==="
  echo "This stores persistent local OAuth credentials so background"
  echo "cpisi-airlock-pickup.timer and raw Ghostty/Zellij terminals can sync Drive/Docs"
  echo "even when Antigravity IDE is closed."
  echo "(Note: Gmail stays authenticated through Antigravity's built-in Gmail plugin;"
  echo " Google restricts standalone CLI OAuth on restricted gmail.* scopes.)"
  echo ""

  local tool
  for tool in "${tools[@]}"; do
    if [ ! -x "${AGY_BIN_DIR}/${tool}" ]; then
      echo "[AUTH-ERR] Missing ${AGY_BIN_DIR}/${tool}. Open Antigravity IDE once to initialize plugins." >&2
      exit 1
    fi
    echo "--- Logging in: ${tool} (approve in browser) ---"
    "${AGY_BIN_DIR}/${tool}" auth login
    "${AGY_BIN_DIR}/${tool}" auth status
    echo ""
  done

  echo "=== Verifying Live Background Pickup Pass ==="
  run_pickup
}

case "${1:---status}" in
  --pickup)
    run_pickup
    ;;
  --tunnel)
    run_tunnel
    ;;
  --status)
    run_status
    ;;
  --auth-status)
    run_auth_status
    ;;
  --auth-google)
    run_auth_google "core"
    ;;
  --auth-google-all)
    run_auth_google "all"
    ;;
  --install-systemd)
    install_systemd
    ;;
  -h|--help)
    print_usage
    ;;
  *)
    echo "[PICKUP-ERR] unknown option: $1" >&2
    print_usage >&2
    exit 2
    ;;
esac
