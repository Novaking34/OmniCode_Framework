#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Open-Source-Era External-Cache Runner | [Z:+1] SOVEREIGN  || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 Grounding | M.8 Purpose | M.9 Contract  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]------------------+ || [M.0] INDEX     ||
# || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, version, rev & dates.       | || [M.0] ITEM_1    ||
# || | - [M.4..M.6] Role, Chassis & Seams : Zero-clutter external OS cache compiler/launcher for `omni-era`.            | || [M.0] ITEM_2    ||
# || | - [M.7..M.9] Grounding & Contract  : Tri-audience stewardship, 7-bit ASCII, POSIX/Bash safety & X-handoff.       | || [M.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE ]--------------------------------+ || [Z:0] M.1..M.3  ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          omnicode/.[open-source-era]/runners/run.sh                                                        | || [M.1] FILE      ||
# || | @id            omnicode.open_source_era.runners.posix                                                            | || [M.2] IDENTITY  ||
# || | @group         omnicode.open_source_era                                                                          | || [M.2] GROUP     ||
# || | @layer         Cross-Surface Launcher (CLI, IDE Profiles, Tasks & Remote Sandbox Bridge)                         | || [M.2] LAYER     ||
# || | @archetype     operational | external_cache_runner | posix_bash_launcher                                         | || [M.2] KIND      ||
# || | @ontology      <ACTIVE> <executable> [ bash_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)           | || [M.2] ONTOLOGY  ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | @created       2026-12-19                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-25                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]-----------------------------------+ || [Z:0] M.4..M.6  ||
# || | @system        OmniCode Open-Source-Era Continuity Router & .agents/ BIOS Bridge (`omni-era`)                    | || [M.4] SYSTEM    ||
# || | @role          Compile & Exec Zero-Dep `omni-era` Strictly Inside `$XDG_CACHE_HOME` With Zero Repo Clutter       | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B; 0 Python; 0 shellcheck warnings; Bash 3.2+ safe)               | || [M.4] MATURITY  ||
# || | @chassis       bash | zero-python | CGO_ENABLED=0 | GOPROXY=off | external cache build                           | || [M.5] CHASSIS   ||
# || | @scale         O(1) freshness stat over `cmd/`, `era/`, and `go.mod`; instant `exec` when binary is current      | || [M.5] SCALE     ||
# || | @seams         reads: go.mod, cmd/omni-era, era/*.go | writes: $XDG_CACHE_HOME/omnicode/open-source-era/omni-era | || [M.6] SEAMS     ||
# || | @invariants    1. Line 1 stays bare #!/usr/bin/env bash for Linux execve safety; lines 2..EOF stay 143 cols.     | || [M.6] INVAR 1   ||
# || |                2. Never writes compiled binaries inside the Git repository; double-quotes bracketed paths.       | || [M.6] INVAR 2   ||
# || |                3. Rebuilds cleanly with CGO_ENABLED=0 only when Go sources are newer than cached binary.         | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE | M.9: @metadata_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [Z:-1] M.8/M.9  ||
# ||   : For Everyday Builders: Runs `omni-era` with one short command and auto-rebuilds in your OS cache when needed.  : || [Z:-1] HUMAN    ||
# ||   : For Intermediate Developers: Checks mtimes across `cmd/`, `era/`, and `go.mod`, compiling cleanly with         : || [Z:-1] INTERMED ||
# ||   :   `CGO_ENABLED=0` and handing off via `exec` while supporting `--audit-only` dry validation.                   : || [Z:-1] INTERMED+||
# ||   : For Senior Engineers & CPI-SI Agents: Zero-clutter POSIX Bash launcher framed in Option A 143+1 columns.       : || [Z:-1] ENGINE   ||
# ||   : @metadata_contract archetype=bash_runner | modules=9 | rev=5 | zero_python=true | no_secrets=true              : || [M.9] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [M.9] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Strict Shell Guards & External Cache Paths          || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.1] Shell Firewall | [O.2] Path Resolution | [O.3] Cache & Build Pins | [O.4] Intake Posture     || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.1: Strict POSIX/Bash Execution Guard & User-Local Go PATH | Z=0 FIREWALL ]---------------------------------+ || [O.1] GUARDS    ||
# || | DOC: WHAT - Enables fail-fast shell traps and prepends user-local Go toolchains when present cleanly.            | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Prevents silent unbound-variable failures and locates Go 1.26+ in non-root cloud/desktop shells.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Runs set -euo pipefail and prepends $HOME/.local/go/bin + /usr/local/go/bin without duplicates.      | || [O.1] DOC_HOW   ||
set -euo pipefail                                                                                                     # | || [O.1] STRICT    ||
for _go_d in "${HOME}/.local/go/bin" "/usr/local/go/bin"; do                                                          # | || [O.1] PATH_LP   ||
  if [ -d "${_go_d}" ] && [[ ":${PATH}:" != *":${_go_d}:"* ]]; then export PATH="${_go_d}:${PATH}"; fi                # | || [O.1] PATH_ADD  ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: Relocatable Era Root & External OS Cache Path Resolution | Z=0 PATHS ]----------------------------------+ || [O.2] PATHS     ||
# || | DOC: WHAT - Resolves SCRIPT_DIR, ERA_DIR, CACHE_ROOT, and BIN_PATH strictly outside the Git repository tree.     | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves zero committed binaries inside `omnicode/.[open-source-era]/` across every host OS.        | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Quotes every path expansion safely so literal brackets in `.[open-source-era]` never glob-expand.    | || [O.2] DOC_HOW   ||
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"                                                      # | || [O.2] SCR_DIR   ||
ERA_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"                                                                          # | || [O.2] ERA_DIR   ||
CACHE_ROOT="${XDG_CACHE_HOME:-${HOME}/.cache}/omnicode/open-source-era"                                               # | || [O.2] CACHE_RT  ||
BIN_PATH="${CACHE_ROOT}/omni-era"                                                                                     # | || [O.2] BIN_PATH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: Build Policy Pins & Dry-Audit Mode Flag | Z=0 BOUNDS ]--------------------------------------------------+ || [O.3] BOUNDS    ||
# || | DOC: WHAT - Pins CGO_ENABLED=0 static build policy and detects optional `--audit-only` dry inspection mode.      | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps cached binaries self-contained and lets CI verify runner paths without executing subcommands.  | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Checks `${1:-}` once before Block 3 builds or executes `${BIN_PATH}`.                                | || [O.3] DOC_HOW   ||
AUDIT_ONLY=0                                                                                                          # | || [O.3] AUD_OFF   ||
if [ "${1:-}" = "--audit-only" ]; then AUDIT_ONLY=1; fi                                                               # | || [O.3] AUD_CHK   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# ||   + - [ O.4: Tri-Audience Model & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [O.4] POSTURE   ||
# ||   : For Everyday Builders: Picks the external cache folder safely so no binaries ever clutter your repo tree.      : || [Z:-1] HUMAN    ||
# ||   : For Systems Programmers: Enforces strict Bash traps, quoted paths, and CGO_ENABLED=0 ahead of Block 3 build.   : || [Z:-1] ENGINE   ||
# ||   : @intake_posture class=bash_runner | zero_python=true | no_secrets=true | width_ceiling=143 | record_bytes=144  : || [O.4] PROMISE   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.4] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | External-Cache Freshness Check & CGO=0 Static Build         || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org | [B.1] ensure_cached_binary() | [B.2] Body Contract                                         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Organization Map (class=bash_runner | B.0 -> B.1 -> B.2) | Z=0 MAP ]---------------------------+ || [B.0] ORG CHART ||
# || | - [B.1] [Square] ensure_cached_binary() : Stats Go sources vs cached binary and compiles CGO_ENABLED=0 cleanly.  | || [B.0] COG_1     ||
# || | - [B.2] {Circle} Body Contract          : Zero repo binary writes; passes clean build state into Block 4.        | || [B.0] COG_2     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] External Cache Preparation & On-Demand CGO_ENABLED=0 Build | Z=0 BUILD ]-----------------------+ || [B.1] BUILD     ||
# || | DOC: WHAT - Creates `${CACHE_ROOT}`, checks if Go sources are newer than `${BIN_PATH}`, and rebuilds if needed.  | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps startup instant when unchanged while guaranteeing edits compile cleanly without repo clutter.  | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses `find -newer` over quoted `cmd/`, `era/`, and `go.mod` and builds with `CGO_ENABLED=0`.         | || [B.1] DOC_HOW   ||
ensure_cached_binary() {                                                                                              # | || [B.1.1] FN_BLD  ||
  mkdir -p "${CACHE_ROOT}"                                                                                            # | || [B.1.1] MK_DIR  ||
  local needs_build=0                                                                                                 # | || [B.1.1] FLAG_0  ||
  local srcs=("${ERA_DIR}/cmd" "${ERA_DIR}/era" "${ERA_DIR}/go.mod")                                                  # | || [B.1.1] SRC_ARR ||
  if [ ! -x "${BIN_PATH}" ]; then                                                                                     # | || [B.1.1] CHK_EX  ||
    needs_build=1                                                                                                     # | || [B.1.1] FLAG_1A ||
  elif find "${srcs[@]}" -type f -newer "${BIN_PATH}" 2>/dev/null | grep -q .; then                                   # | || [B.1.1] FND_NEW ||
    needs_build=1                                                                                                     # | || [B.1.1] FLAG_1B ||
  fi                                                                                                                  # | || [B.1.1] CHK_FI  ||
  if [ "${needs_build}" -eq 1 ]; then                                                                                 # | || [B.1.1] BLD_IF  ||
    (                                                                                                                 # | || [B.1.1] SUB_OP  ||
      cd "${ERA_DIR}"                                                                                                 # | || [B.1.1] CD_ERA  ||
      CGO_ENABLED=0 go build -o "${BIN_PATH}" ./cmd/omni-era                                                          # | || [B.1.1] GO_BLD  ||
    )                                                                                                                 # | || [B.1.1] SUB_CL  ||
  fi                                                                                                                  # | || [B.1.1] BLD_FI  ||
}                                                                                                                     # | || [B.1.1] FN_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# ||   + - [ B.2: {Circle} Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [B.2] CONTRACT  ||
# ||   : @body_contract class=bash_runner | archetype=operational | zero_python=true | cgo=false | no_repo_bins=true    : || [B.2] PROMISE   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.2] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Runner Pre-Exec Self-Audit                || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify Paths | [A.2] Dry Audit Mode | [A.3] Audit Contract                        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: Runner Verification Bench (A.0 -> A.1..A.3 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------------------+ || [A.0] QA_INDEX  ||
# || | - [A.1] [VERIFY]   verify_runner_paths() : Confirms ERA_DIR/go.mod exists and BIN_PATH stays outside ERA_DIR.    | || [A.0] ITEM_1    ||
# || | - [A.2] [VALIDATE] audit_only_gate()     : Prints non-destructive path summary when `--audit-only` is passed.    | || [A.0] ITEM_2    ||
# || | - [A.3] [WHY]      @audit_contract       : Fail-closed pre-exec guard refusing repo-local binary writes.         | || [A.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [VERIFY] Module Root & Zero-Repo-Binary Path Caliper | Z=0 CALIBERS ]-----------------------------------+ || [A.1] CALIPERS  ||
# || | DOC: WHAT - Verifies `${ERA_DIR}/go.mod` exists, `go` is discoverable, and `${BIN_PATH}` lies outside repo.      | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Fails closed with exit 2 before compiling if paths are corrupted or `go` is absent from PATH.        | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Checks file readability and prefix containment using pure Bash string matching (zero subprocesses).  | || [A.1] DOC_HOW   ||
verify_runner_paths() {                                                                                               # | || [A.1.1] FN_VER  ||
  if [ ! -f "${ERA_DIR}/go.mod" ]; then                                                                               # | || [A.1.1] CHK_GM  ||
    printf '[omni-era/run.sh] missing go.mod under %s\n' "${ERA_DIR}" >&2                                             # | || [A.1.1] ERR_GM  ||
    return 2                                                                                                          # | || [A.1.1] RET_2A  ||
  fi                                                                                                                  # | || [A.1.1] END_GM  ||
  if [[ "${BIN_PATH}" == "${ERA_DIR}"/* ]]; then                                                                      # | || [A.1.1] CHK_IN  ||
    printf '[omni-era/run.sh] refusing repo-local binary path: %s\n' "${BIN_PATH}" >&2                                # | || [A.1.1] ERR_IN  ||
    return 2                                                                                                          # | || [A.1.1] RET_2B  ||
  fi                                                                                                                  # | || [A.1.1] END_IN  ||
  if ! command -v go >/dev/null 2>&1; then                                                                            # | || [A.1.1] CHK_GO  ||
    printf '[omni-era/run.sh] go toolchain not found on PATH\n' >&2                                                   # | || [A.1.1] ERR_GO  ||
    return 2                                                                                                          # | || [A.1.1] RET_2C  ||
  fi                                                                                                                  # | || [A.1.1] END_GO  ||
  return 0                                                                                                            # | || [A.1.1] RET_OK  ||
}                                                                                                                     # | || [A.1.1] FN_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# ||   + - [ A.3: [WHY] Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - + || [A.3] CONTRACT  ||
# ||   : @audit_contract class=bash_runner | non_destructive=true | zero_repo_bins=true | t4_tripwires=true             : || [A.3] PROMISE   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | Exec Port               || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY Exec Port | [C.2] PROJECT T4 Exits | [C.3] Closing Contract & Seal           || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=bash_runner | role=external_cache_launcher | AUDIT --> CLOSING) | Z=0 PORT ]-------+ || [C.0] INDEX     ||
# || | - [C.1] [PLAY]    Audit-Gated Dispatch : Runs verify_runner_paths -> --audit-only or ensure_cached_binary -> exec| || [C.0] ITEM_1    ||
# || | - [C.2] [PROJECT] Quad-State Exit Map  : 0 (+1:PROCEED/0:AWAIT) | 1 (-1:ROLLBACK) | 2 (NULL:HALT path/go miss).  | || [C.0] ITEM_2    ||
# || | - [C.3] [COMMIT]  @closing_contract    : Zero-clutter external-cache launcher seal (`OPEN_SOURCE_ERA_RUNNER`).   | || [C.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [PLAY] [EXEC] Sandwich-Gated Build & Binary Hand-Off | Z=0 EXEC ]---------------------------------------+ || [C.1] EXEC      ||
# || | DOC: WHAT - Runs Block 4 `verify_runner_paths`, handles `--audit-only`, ensures cached binary, then `exec`s it.  | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Sandwich gating blocks execution on broken module paths or repo-local binary leakage cleanly.        | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Uses `exec "${BIN_PATH}" "$@"` so signals and exit codes flow transparently back to the caller.      | || [C.1] DOC_HOW   ||
verify_runner_paths                                                                                                   # | || [C.1.1] GATE    ||
if [ "${AUDIT_ONLY}" -eq 1 ]; then                                                                                    # | || [C.1.1] CHK_AUD ||
  printf '[omni-era/run.sh] audit=PASS era_dir=%s bin_path=%s (+1:PROCEED)\n' "${ERA_DIR}" "${BIN_PATH}"              # | || [C.1.1] AUD_OK  ||
  exit 0                                                                                                              # | || [C.1.1] AUD_EX  ||
fi                                                                                                                    # | || [C.1.1] AUD_FI  ||
ensure_cached_binary                                                                                                  # | || [C.1.1] BLD_RUN ||
exec "${BIN_PATH}" "$@"                                                                                               # | || [C.1.1] EXEC_GO ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# ||   + - [ C.3: [COMMIT] & [WITNESS] Closing Contract & T4 Seal | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -  + || [C.3] SEAL      ||
# ||   : @closing_contract class=bash_runner | t4_positions=4 | zero_python=true | zero_repo_bins=true | no_leak=true   : || [C.3] CONTRACT  ||
# ||   : Status: OPEN_SOURCE_ERA_RUNNER_SEALED (+1:PROCEED) -> CPI- : -SI (CLEAR:AWAIT)                                 : || [C.3] WITNESS   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.3] FLOOR     ||
# +=======================================================================================================================+===================+
