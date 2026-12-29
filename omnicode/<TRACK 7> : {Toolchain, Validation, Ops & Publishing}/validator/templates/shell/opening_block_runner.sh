# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B External-Cache Runner     | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Paths | O.3 OS Cache | O.4 Exits | O.5 Model | O.6 Gate             || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Thin Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.runner : Thin cross-OS launcher (`runners/run.sh`, `hook.sh`; `zero_repo_bins=true`).   | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail` compatible with POSIX Bash 3.2+ (Linux & Darwin).  | || [O.0] ITEM_1    ||
# || | - [O.2]    [MIN/REQ] Reloc Paths  : Resolves `RUNNER_DIR`, `TOOL_ROOT` & target package root cleanly.            | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] External Bin : Maps Linux `$XDG_CACHE_HOME` / macOS `~/Library/Caches` (`zero_repo_bins`).  | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     Runner Exits : Pins `0` pass, `1` audit/build fail & `127` missing compiler exit codes.     | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict Bash 3.2+ Execution Latch | Z=0 THRESHOLD ]--------------------------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail` without Bash 4+-only extensions so macOS & Linux both match.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Thin runners execute inside Git hooks, CI containers, and developer terminals across all OS mirrors. | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Single strict latch line ahead of relocatable path and external cache calculation.                   | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Strict Fail-Fast Runner Latch ]--------------------------------------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [MIN/REQ] Relocatable Runner & Tool Root Resolution | Z=0 PATHS ]---------------------------------------+ || [MIN/REQ] O.2   ||
# || | DOC: WHAT - Resolves `RUNNER_DIR`, `TOOL_ROOT` and `RUNNER_PKG` relative to `${BASH_SOURCE[0]}`.                 | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Zero hardcoded user paths ensure every `.agents/` mirror and remote sandbox runs identically.        | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Quoted `cd`/`dirname`/`pwd` expansions compatible with Bash 3.2+ on Linux and Darwin.                | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Relocatable Directory Anchors ]--------------------------------------------------------------------- | || [O.2.1] PATHS   ||
# || | - - [ Group O.2.1.a: Runner & Tool Source Roots ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
readonly RUNNER_INTERFACE_REV=5                                                                                       # | || [O.2] REV=5     ||
readonly RUNNER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                                   # | || [O.2] RUN_DIR   ||
readonly TOOL_ROOT="$(cd "$RUNNER_DIR/.." && pwd)"                                                                    # | || [O.2] TOOL_RT   ||
readonly RUNNER_PKG="./cmd/tool"                                                                                      # | || [O.2] PKG_TGT   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] External OS Cache Binary Target (`zero_repo_bins=true`) | Z=0 CACHE ]-------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Selects `$XDG_CACHE_HOME/<tool>` (Linux) or `~/Library/Caches/<tool>` (Darwin) for compiled `$BIN`.  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees zero compiled ELF/Mach-O binaries are ever written into tracked repository folders.       | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Inspects `uname -s` and respects explicit `OMNI_RUNNER_CACHE_DIR` overrides when provided.           | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: OS-Aware Cache Directory & Binary Path ]------------------------------------------------------------ | || [O.3.1] CACHE   ||
# || | - - [ Group O.3.1.a: External Cache Target ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
RUNNER_OS="$(uname -s 2>/dev/null || echo Linux)"                                                                     # | || [O.3] OS_NAME   ||
if [ "$RUNNER_OS" = "Darwin" ]; then                                                                                  # | || [O.3] DAR_IF    ||
    RUNNER_DEF_CACHE="${XDG_CACHE_HOME:-$HOME/Library/Caches}/omni-runner"                                            # | || [O.3] DAR_DIR   ||
else                                                                                                                  # | || [O.3] LNX_EL    ||
    RUNNER_DEF_CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/omni-runner"                                                    # | || [O.3] LNX_DIR   ||
fi                                                                                                                    # | || [O.3] OS_FI     ||
readonly CACHE_ROOT="${OMNI_RUNNER_CACHE_DIR:-$RUNNER_DEF_CACHE}"                                                     # | || [O.3] CACHE_RT  ||
readonly BIN_PATH="$CACHE_ROOT/tool-bin"                                                                              # | || [O.3] BIN_PATH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Runner Exit-Code & Policy Pins | Z=0 ONTOLOGY ]---------------------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Locks `zero_repo_bins=true` policy flag and standard POSIX exit codes (`0`, `1`, `127`).             | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps missing-compiler (`127`) distinct from source-tree layout defects (`1`) in CI and hooks.       | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly scalars checked by Block 3 `--audit-only` and Block 4 toolchain guard.                      | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Runner Policy & Exit Codes ]------------------------------------------------------------------------ | || [O.4.1] EXITS   ||
# || | - - [ Group O.4.1.a: Exit Codes & Zero-Repo-Bin Flag ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
# DOC: RUNNER_EXIT_* locks zero_repo_bins policy and deterministic runner exit codes.                                 # | || [O.4] DOC_EX1   ||
#   Invariants: 0=OK, 1=layout/cache fault, 127=missing Go compiler on PATH.                                          # | || [O.4] DOC_EX2   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127; [W-LANG-0903] -> 0.                              # | || [O.4] DOC_EX3   ||
readonly RUNNER_ZERO_REPO_BINS="true"                                                                                 # | || [O.4] NO_RBIN   ||
readonly RUNNER_EXIT_OK=0                                                                                             # | || [O.4] EX_OK     ||
readonly RUNNER_EXIT_FAIL=1                                                                                           # | || [O.4] EX_FAIL   ||
readonly RUNNER_EXIT_MISSING_TOOL=127                                                                                 # | || [O.4] EX_127    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Routes compiled tools into your OS cache automatically so the repo stays spotless.      : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Resolves `TOOL_ROOT` cleanly from `${BASH_SOURCE[0]}` and picks XDG or Darwin     : || [O.5] INTERMED  ||
# ||   :   cache folders without requiring Bash 4+ features or GNU-only flags.                                          : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_opening.runner` (`zero_repo_bins=true`, `wx_safe=false`: || [O.5] ENGINE    ||
# ||   :   `posix_bash_3_2_plus`) matching live `cpi-si/runners/run.sh` and `open-source-era/runners/run.sh`.           : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.runner | wx_safe=false | zero_repo_bins=true | python=false                : || [O.6] PROMISE   ||
# ||   : @intake_posture+ strict_mode=euo_pipefail | width_ceiling=143 | record_bytes=144 | no_leak=true                : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=4 | groups=4                         : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict Bash 3.2+ latch, relocatable paths & external cache locked for Block 3 entry.    : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
