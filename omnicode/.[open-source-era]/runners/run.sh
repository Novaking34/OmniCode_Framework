#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Open-Source-Era External-Cache Runner   | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional runner metadata drawer.      | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classB] Thin Runner  : shell_metadata.runner (zero_repo_bins=true external OS cache static Go build & exec).  | || [M.0] CLASS_B   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Runner Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          omnicode/.[open-source-era]/runners/run.sh                                                        | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.open_source_era.runners.posix                                                            | || [M.2] ID        ||
# || | @group         omnicode.open_source_era                                                                          | || [M.2] GROUP     ||
# || | @layer         Cross-Surface Launcher (CLI, 3-MCP Stdio, IDE Profiles & Remote Sandbox Bridge)                   | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Executable Shell Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     shell_runner | operational | zero_python | posix_bash_3_2_plus | zero_repo_bins                   | || [M.2] KIND      ||
# || | @ontology      ACTIVE <executable> [ shell_runner ] | Option A 143+1 LF = 144 B (shebang bare line 1)            | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]------------------------------------------------ | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-19                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-29                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.4] OPEN      ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: Script Ownership & Maturity Posture ([MIN/REQ]) ]--------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Open-Source-Era Continuity Router & 3-MCP Constellation (`omni-era`)                     | || [M.4] SYSTEM    ||
# || | @role          Compile & Exec Zero-Dep `omni-era` Strictly Inside External OS Cache With Zero Repo Clutter       | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | GOPROXY=off | CGO_ENABLED=0 | 7-bit ASCII LF         | || [M.5] PROFILE   ||
# || | @scale         O(1) cached pass or atomic rebuild on `cmd/`, `era/`, and `go.mod` mtime changes                  | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_external_cache_runner                                                                       | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=--audit-only | IDEAL=cached_exec | MAX=atomic_go_rebuild                     | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_runner zero_python:true zero_repo_bins:true bare_line1_shebang:true      | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: go.mod, cmd/omni-era, era/** | out: $XDG_CACHE_HOME/omnicode/open-source-era/omni-era         | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero repo-resident binaries.     | || [M.6] INVAR 2   ||
# || |                3. Atomic temp build (`GOPROXY=off CGO_ENABLED=0`) + `--audit-only`/`--self-audit` proofs.        | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Jeremiah 51:31                                                                                  : || [Z:-1] KJV (0)  ||
# ||   :   "One post shall run to meet another, and one messenger to meet another, to shew the king of Babylon that     : || [Z:-1] KJV_TXT  ||
# ||   :   his city is taken at one end," [C83.74[-++-+]]                                                               : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web James 1:19                                                                                      : || [Z:-1] WEB (+1) ||
# ||   :   "So, then, my beloved brothers, let every man be swift to hear, slow to speak, and slow to anger;"           : || [Z:-1] WEB_TXT  ||
# ||   :   [C124.164[+---+]]                                                                                            : || [Z:-1] LIGHT    ||
# ||   : @principle     A disciplined external-cache runner verifies source truth first and hands off swiftly cleanly.  : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:f5fc8edcec7cc0228f8eaa58:2f9ff845536b5e9a2ce2c486f4aa0fbcb9791385b6d584ac       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Runs `omni-era` and all 3 local MCP servers cleanly while compiling only in OS cache. : || [M.8] HUMAN     ||
# ||   :   For Intermediate Developers: Checks Go source mtimes across `cmd/`, `era/`, and `go.mod`, atomically swaps   : || [M.8] INTERMED  ||
# ||   :     the static binary inside `$XDG_CACHE_HOME`, and hands off via `exec` with zero repo clutter.               : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Governs `shell_*.runner` Option A 143+1 LF = 144 B (`wx_safe=false`,   : || [M.8] ENGINE    ||
# ||   :     `zero_repo_bins=true`) verified by `omnicheck shell -v` across Linux and macOS workstations.               : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata.runner | modules=10 | tags=24 | seal=V2 | wx_safe=false            : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=6 | groups=6              : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-repo-bin contract & V2 witness locked; yielding Static X to Block 2.   : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B External-Cache Runner     | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Paths | O.3 OS Cache | O.4 Exits | O.5 Model | O.6 Gate             || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Thin Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.runner : External-cache launcher (`omnicode/.[open-source-era]/runners/run.sh`).        | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail` & user-local Go PATH (POSIX Bash 3.2+ safe).       | || [O.0] ITEM_1    ||
# || | - [O.2]    [MIN/REQ] Reloc Paths  : Resolves `RUNNER_DIR`, `TOOL_ROOT` (`ERA_DIR`) & `./cmd/omni-era` cleanly.   | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] External Bin : Maps Linux `$XDG_CACHE_HOME` / macOS `~/Library/Caches` (`zero_repo_bins`).  | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     Runner Exits : Pins `0` pass, `1` audit/build fail & `127` missing compiler exit codes.     | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict Bash 3.2+ Execution Latch & Go PATH | Z=0 THRESHOLD ]----------------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables `set -euo pipefail` and prepends user-local Go toolchains when present without duplicates.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps MCP stdio, IDE tasks, and cloud sandboxes locating Go 1.26+ cleanly across non-root hosts.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Single strict latch + loop over `$HOME/.local/go/bin` and `/usr/local/go/bin` strictly <= 96 cols.   | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Strict Fail-Fast Runner Latch & Go PATH Prep ]------------------------------------------------------ | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & User-Local Go PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
for _go_d in "${HOME}/.local/go/bin" "/usr/local/go/bin"; do                                                          # | || [O.1] PATH_LP   ||
    if [ -d "$_go_d" ] && [[ ":$PATH:" != *":$_go_d:"* ]]; then                                                       # | || [O.1] PATH_IF   ||
        export PATH="$_go_d:$PATH"                                                                                    # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [MIN/REQ] Relocatable Runner & Tool Root Resolution | Z=0 PATHS ]---------------------------------------+ || [MIN/REQ] O.2   ||
# || | DOC: WHAT - Resolves `RUNNER_DIR`, `TOOL_ROOT`, `ERA_DIR` and `RUNNER_PKG` relative to `${BASH_SOURCE[0]}`.      | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Double-quoted paths keep literal brackets in `.[open-source-era]` immune from shell globbing.        | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Quoted `cd`/`dirname`/`pwd` expansions compatible with Bash 3.2+ on Linux and Darwin.                | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Relocatable Directory Anchors ]--------------------------------------------------------------------- | || [O.2.1] PATHS   ||
# || | - - [ Group O.2.1.a: Runner & Tool Source Roots ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
readonly RUNNER_INTERFACE_REV=5                                                                                       # | || [O.2] REV=5     ||
readonly RUNNER_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.2] RUN_DIR   ||
readonly TOOL_ROOT="$(cd -- "$RUNNER_DIR/.." && pwd)"                                                                 # | || [O.2] TOOL_RT   ||
readonly ERA_DIR="$TOOL_ROOT"                                                                                         # | || [O.2] ERA_DIR   ||
readonly RUNNER_PKG="./cmd/omni-era"                                                                                  # | || [O.2] PKG_TGT   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] External OS Cache Binary Target (`zero_repo_bins=true`) | Z=0 CACHE ]-------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Selects `$XDG_CACHE_HOME/omnicode/open-source-era` (Linux) or `~/Library/Caches/...` (Darwin).       | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees zero compiled ELF/Mach-O binaries are ever written into tracked repository folders.       | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Inspects `uname -s` and respects explicit `OMNI_ERA_CACHE_DIR` overrides when provided.              | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: OS-Aware Cache Directory & Binary Path ]------------------------------------------------------------ | || [O.3.1] CACHE   ||
# || | - - [ Group O.3.1.a: External Cache Target ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
RUNNER_OS="$(uname -s 2>/dev/null || echo Linux)"                                                                     # | || [O.3] OS_NAME   ||
if [ "$RUNNER_OS" = "Darwin" ]; then                                                                                  # | || [O.3] DAR_IF    ||
    RUNNER_DEF_CACHE="${XDG_CACHE_HOME:-$HOME/Library/Caches}/omnicode/open-source-era"                               # | || [O.3] DAR_DIR   ||
else                                                                                                                  # | || [O.3] LNX_EL    ||
    RUNNER_DEF_CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/omnicode/open-source-era"                                       # | || [O.3] LNX_DIR   ||
fi                                                                                                                    # | || [O.3] OS_FI     ||
readonly CACHE_ROOT="${OMNI_ERA_CACHE_DIR:-$RUNNER_DEF_CACHE}"                                                        # | || [O.3] CACHE_RT  ||
readonly BIN_PATH="$CACHE_ROOT/omni-era"                                                                              # | || [O.3] BIN_PATH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Runner Exit-Code & Policy Pins | Z=0 ONTOLOGY ]---------------------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Locks `zero_repo_bins=true` policy flag and standard POSIX exit codes (`0`, `1`, `127`).             | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps missing-compiler (`127`) distinct from source-tree layout defects (`1`) in CI and MCP hosts.   | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly scalars checked by Block 4 `runner_self_audit` and Block 5 `runner_main`.                   | || [O.4] DOC_HOW   ||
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
# ||   : For Everyday Builders: Routes the compiled `omni-era` binary into your OS cache so the repo stays clean.       : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Resolves `TOOL_ROOT` cleanly from `${BASH_SOURCE[0]}` and picks XDG or Darwin     : || [O.5] INTERMED  ||
# ||   :   cache folders without requiring Bash 4+ features or GNU-only flags.                                          : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_opening.runner` (`zero_repo_bins=true`, `wx_safe=false`: || [O.5] ENGINE    ||
# ||   :   `posix_bash_3_2_plus`) driving `omni-era` CLI, `:11435` router, `mcp-omnicode` & `mcp-memory` cleanly.       : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.runner | wx_safe=false | zero_repo_bins=true | python=false                : || [O.6] PROMISE   ||
# ||   : @intake_posture+ strict_mode=euo_pipefail | width_ceiling=143 | record_bytes=144 | no_leak=true                : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                                : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict Bash 3.2+ latch, relocatable paths & external cache locked for Block 3 entry.    : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class B Staleness & Build Helpers            | [Z:+1] BODY  || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Staleness Probe | [B.2] Atomic Build | [B.3] Tri-Aud WHY & Contract              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Runner Helper Map (class=shell_body.runner | B.1..B.2 -> B.3 | BODY --> AUDIT) ]-------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.runner : Staleness check (`find -newer`) + atomic `$BIN_PATH.tmp.$$` external cache build. | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Staleness Check: `runner_needs_build` comparing `cmd/`, `era/` & `go.mod` mtime. | || [B.0] ITEM_1    ||
# || | - [B.2]    [MIN/REQ] <Triangle> Atomic Rebuild : `runner_build_cached` compiling `GOPROXY=off CGO_ENABLED=0`.    | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Source-Staleness Detection (`find -newer`) | Z=0 STALE ]-----------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Returns `0` (rebuild needed) when `$BIN_PATH` is absent, forced, or older than `cmd/`/`era/`/`go.mod`| || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps hot MCP/CLI runs O(1) while guaranteeing source edits recompile automatically with zero drift. | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `find -newer` over quoted source paths (zero GNU-only `find -quit` extensions).           | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Portable Source Staleness Probe (`runner_needs_build`) ]-------------------------------------------- | || [B.1.1] STALE   ||
# || | - - [ Group B.1.1.a: `runner_needs_build` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: runner_needs_build probes whether external cache binary is absent, forced, or stale.                           # | || [B.1] DOC_NB1   ||
#   Parameters: none (compares $TOOL_ROOT cmd/, era/ & go.mod mtimes against $BIN_PATH).                              # | || [B.1] DOC_NB2   ||
#   Returns / Exit Codes: 0 when rebuild is required, 1 when cached binary is fresh.                                  # | || [B.1] DOC_NB3   ||
#   Invariants: Strictly Bash 3.2+ and POSIX find/grep/head; quotes literal brackets cleanly.                         # | || [B.1] DOC_NB4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] triggers safe atomic cache refresh.                                    # | || [B.1] DOC_NB5   ||
runner_needs_build() {                                                                                                # | || [B.1] FN_NB     ||
    if [ ! -x "$BIN_PATH" ] || [ "${OMNI_ERA_REBUILD:-0}" = "1" ]; then                                               # | || [B.1] NB_IF     ||
        return 0                                                                                                      # | || [B.1] NB_YES1   ||
    fi                                                                                                                # | || [B.1] NB_FI1    ||
    local new_all newer_src d1="$TOOL_ROOT/cmd" d2="$TOOL_ROOT/era" d3="$TOOL_ROOT/go.mod"                            # | || [B.1] NB_LOC    ||
    new_all="$(find "$d1" "$d2" "$d3" -type f -newer "$BIN_PATH" -print 2>/dev/null || true)"                         # | || [B.1] NB_F1     ||
    newer_src="$(printf '%s\n' "$new_all" | grep -E '\.(go|mod)$' | head -n 1 || true)"                               # | || [B.1] NB_GREP   ||
    [ -n "$newer_src" ]                                                                                               # | || [B.1] NB_RET    ||
}                                                                                                                     # | || [B.1] FN_NBE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [MIN/REQ] <Triangle> Atomic External-Cache Compiler (`runner_build_cached`) | Z=0 BUILD ]---------------+ || [MIN/REQ] B.2   ||
# || | DOC: WHAT - Compiles `RUNNER_PKG` with `GOPROXY=off CGO_ENABLED=0` into `$BIN_PATH.tmp.$$` and swaps atomically. | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Atomic `mv -f` prevents concurrent MCP servers from reading a partially written executable.          | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Creates `$CACHE_ROOT` outside the repo, builds static binary, and swaps cleanly in one rename.       | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Static Zero-Dep Go External Cache Builder (`runner_build_cached`) ]--------------------------------- | || [B.2.1] BUILD   ||
# || | - - [ Group B.2.1.a: `runner_build_cached` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: runner_build_cached compiles RUNNER_PKG offline with CGO_ENABLED=0 and swaps atomically.                       # | || [B.2] DOC_BL1   ||
#   Parameters: none (builds $RUNNER_PKG from $TOOL_ROOT into $BIN_PATH.tmp.$$).                                      # | || [B.2] DOC_BL2   ||
#   Returns / Exit Codes: 0 on atomic mv swap, non-zero if go build fails.                                            # | || [B.2] DOC_BL3   ||
#   Invariants: Writes strictly inside external $CACHE_ROOT (zero_repo_bins=true).                                    # | || [B.2] DOC_BL4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on build or cache permission error.                                 # | || [B.2] DOC_BL5   ||
runner_build_cached() {                                                                                               # | || [B.2] FN_BLD    ||
    mkdir -p "$CACHE_ROOT"                                                                                            # | || [B.2] BLD_MK    ||
    local tmp_bin="$BIN_PATH.tmp.$$"                                                                                  # | || [B.2] BLD_TMP   ||
    (                                                                                                                 # | || [B.2] BLD_S0    ||
        cd "$TOOL_ROOT"                                                                                               # | || [B.2] BLD_CD    ||
        GOPROXY=off CGO_ENABLED=0 go build -o "$tmp_bin" "$RUNNER_PKG"                                                # | || [B.2] BLD_GO    ||
    )                                                                                                                 # | || [B.2] BLD_S1    ||
    chmod +x "$tmp_bin"                                                                                               # | || [B.2] BLD_CHM   ||
    mv -f "$tmp_bin" "$BIN_PATH"                                                                                      # | || [B.2] BLD_MV    ||
}                                                                                                                     # | || [B.2] FN_BLDE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Rebuilds automatically only when Go sources change, keeping every CLI/MCP run instant.  : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Pairs portable `find -newer` checks with `tmp.$$` -> `mv -f` atomic swaps so      : || [B.3] INTERMED  ||
# ||   :   concurrent `omnicode-mcp` and `omni-memory` processes never race on a partial binary.                        : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.runner` (`zero_repo_bins=true`, `CGO_ENABLED=0`,  : || [B.3] ENGINE    ||
# ||   :   `GOPROXY=off`, `zero_python=true`, `no_leak=true`) yielding to Block 4 toolchain & layout self-audit.        : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.runner | archetype=operational | zero_repo_bins=true | zero_python=true        : || [B.3] CONTRACT  ||
# ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                  : || [B.3] CONTRACT+ ||
# ||   : External-cache runner helpers sealed inside 143+1 cols; yielding baton to Block 4 Runner Audit Bench.          : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Class B Runner QA Bench    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class B Runner Bench (class=shell_audit.runner | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.runner : Non-mutating `--audit-only` layout, cache-isolation & Go toolchain bench.       | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `runner_verify_layout` verifying `go.mod` & cache separation.    | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `runner_self_audit` verifying `go` toolchain on `PATH` (`127`).  | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` posture + `DAR_MAP 1..4` coordinates.  | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Non-Mutating : `--audit-only`/`--self-audit` probe with zero disk writes.       | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `runner_proof_sheet` synthesizing 1x audit receipt.   | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Source Layout & External Cache Isolation) | Z=0 VERIFY ]----+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `RUNNER_INTERFACE_REV == 5`, `go.mod` presence, and `BIN_PATH` lies outside `$TOOL_ROOT`.   | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees compiled binaries never leak back into tracked `.[open-source-era]/` folders.             | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only filesystem checks returning `RUNNER_EXIT_FAIL` (`1`) on any layout violation.         | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Source Layout & Zero-Repo-Bin Isolation Check (`runner_verify_layout`) ]---------------------------- | || [A.1.1] LAYOUT  ||
# || | - - [ Group A.1.1.a: `runner_verify_layout` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
# DOC: runner_verify_layout verifies rev pin, go.mod presence, and external cache isolation.                          # | || [A.1] DOC_VL1   ||
#   Parameters: none (checks readonly Block 2 path & policy pins).                                                    # | || [A.1] DOC_VL2   ||
#   Returns / Exit Codes: 0 on clean layout, $RUNNER_EXIT_FAIL (1) on any drift.                                      # | || [A.1] DOC_VL3   ||
#   Invariants: Read-only check enforcing CACHE_ROOT != TOOL_ROOT & BIN_PATH outside repo.                            # | || [A.1] DOC_VL4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on missing go.mod or repo cache leak.                               # | || [A.1] DOC_VL5   ||
runner_verify_layout() {                                                                                              # | || [A.1] FN_VL     ||
    [ "$RUNNER_INTERFACE_REV" -eq 5 ] || return "$RUNNER_EXIT_FAIL"                                                   # | || [A.1] VL_REV    ||
    [ "$RUNNER_ZERO_REPO_BINS" = "true" ] || return "$RUNNER_EXIT_FAIL"                                               # | || [A.1] VL_ZRB    ||
    [ -f "$TOOL_ROOT/go.mod" ] || return "$RUNNER_EXIT_FAIL"                                                          # | || [A.1] VL_MOD    ||
    [ "$CACHE_ROOT" != "$TOOL_ROOT" ] || return "$RUNNER_EXIT_FAIL"                                                   # | || [A.1] VL_ISO    ||
    if [[ "$BIN_PATH" == "$TOOL_ROOT"/* ]]; then return "$RUNNER_EXIT_FAIL"; fi                                       # | || [A.1] VL_OUT    ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.1] VL_OK     ||
}                                                                                                                     # | || [A.1] FN_VLE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 VALIDATE ]------------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Verifies layout plus `go` compiler availability on `PATH`, exiting `127` if toolchain is absent.     | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Fails cleanly with standard POSIX exit `127` when a fresh host lacks Go before invoking builds.      | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Chains `runner_verify_layout` and `command -v go >/dev/null 2>&1`.                                   | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Toolchain Presence & Layout Guard (`runner_self_audit`) ]------------------------------------------- | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `runner_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
# DOC: runner_self_audit validates layout and confirms the `go` toolchain exists on PATH.                             # | || [A.2] DOC_SA1   ||
#   Parameters: none.                                                                                                 # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on ready, 1 on layout fault, 127 if `go` is absent.                                       # | || [A.2] DOC_SA3   ||
#   Invariants: Zero filesystem writes; safe under `--audit-only` & `--self-audit`.                                   # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [A.2] DOC_SA5   ||
runner_self_audit() {                                                                                                 # | || [A.2] FN_SA     ||
    runner_verify_layout || return "$RUNNER_EXIT_FAIL"                                                                # | || [A.2] SA_VL     ||
    if ! command -v go >/dev/null 2>&1; then                                                                          # | || [A.2] SA_GO     ||
        printf '[omni-era/run.sh] go toolchain not found in PATH\n' >&2                                               # | || [A.2] SA_ERR    ||
        return "$RUNNER_EXIT_MISSING_TOOL"                                                                            # | || [A.2] SA_127    ||
    fi                                                                                                                # | || [A.2] SA_FI     ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Runner Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]-----------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state runner signals (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair pointers.               | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Localizes missing Go toolchains (`127`), layout skew (`1`), or cache permission faults instantly.    | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Paired 1:1 with `runner_proof_sheet` (`A5`) and Block 5 `exec "$BIN_PATH" "$@"`.                     | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Runner DAR_MAP ]------------------------------------------------------------ | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exec/pass 0) | 0:CATCH (--audit-only 0) | -1:THROW (layout 1) | NULL:TRIPWIRE (no go 127)   | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0902 | target=missing_go_mod | res=R20 | restore=check TOOL_ROOT/go.mod| halt=1 | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0904 | target=missing_go_bin | res=R10 | restore=install Go 1.26+ PATH | hlt=127| || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=cache_in_repo  | res=R15 | restore=use XDG/Library cache | halt=1 | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=atomic_swap    | res=R5  | restore=check CACHE_ROOT perm | halt=1 | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Audit-Only Probe (`--audit-only`) | Z=0 EMERGENCE ]-------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Verifies runner layout and `go` toolchain cleanly without creating cache directories or compiling.   | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Lets BIOS audits and CI sweeps verify runner scripts in Ring 0/1 with zero filesystem side effects.  | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Executed inside `runner_proof_sheet` and triggered directly on `--audit-only` or `--self-audit`.     | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: Zero-Write Audit-Only Readiness Emitter (`runner_proof_sheet`) ]------------------------------------ | || [A.4.1] EMERGE  ||
# || | - - [ Group A.4.1.a: `runner_proof_sheet` (A.4 + A.5 Combined 1x Eval) ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [MIN/REQ] [PROOF] Executable Runner Proof Sheet (`runner_proof_sheet`) | Z=0 PROOF_SHEET ]--------------+ || [MIN/REQ] A.5   ||
# DOC: runner_proof_sheet runs runner_self_audit once (1x) and emits the T4 receipt.                                  # | || [A.5] DOC_PS1   ||
#   Parameters: none.                                                                                                 # | || [A.5] DOC_PS2   ||
#   Returns / Exit Codes: 0 on VALID+SOUND proof, else propagates 1 or 127.                                           # | || [A.5] DOC_PS3   ||
#   Invariants: Strictly zero-write proof invoked by `--audit-only` / `--self-audit`.                                 # | || [A.5] DOC_PS4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [A.5] DOC_PS5   ||
runner_proof_sheet() {                                                                                                # | || [A.5] FN_PS     ||
    runner_self_audit || return $?                                                                                    # | || [A.5] PS_SA     ||
    printf '[omni-era/run.sh] audit=PASS era=%s bin=%s (+1:PROCEED)\n' "$TOOL_ROOT" "$BIN_PATH"                       # | || [A.5] PS_P1     ||
    printf 'PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n'                                  # | || [A.5] PS_OUT    ||
    return "$RUNNER_EXIT_OK"                                                                                          # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Running `--audit-only` checks that `omni-era` source and Go compiler are ready cleanly. : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Separates layout/cache isolation (`1`) from missing Go (`127`) cleanly before     : || [A.6] INTERMED  ||
# ||   :   any build directory or compiled binary is touched on disk.                                                   : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `shell_audit.runner` bench verifying `zero_repo_bins`,   : || [A.6] ENGINE    ||
# ||   :   Go toolchain health & 1x `runner_proof_sheet` ahead of Block 5 `exec "$BIN_PATH" "$@"`.                      : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=shell_audit.runner | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | four_sections=true | proof_sheet=true | dar_table=true | no_leak=true     : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ zero_repo_bins=true | non_destructive=true | audience=tri | schema_tier=standard              : || [A.6] CONTR_3   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | RUNNER  | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=shell_closing.runner | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-----+ || [MIN/REQ] C.0   ||
# || | - [class]   shell_closing.runner : `--audit-only` exit, atomic rebuild trigger, `exec "$BIN_PATH" "$@"` & seal.  | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `runner_is_ready()` verifying layout & toolchain before build/exec.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] Exit Map  : Maps `0` (`+1:PROCEED`), `1` (`-1:ROLLBACK`) & `127` (`NULL:HALT`).  | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_RUNNER_SEALED=1` & zero-repo-bin Proof Card.        | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Exec Gate : Source-safe `runner_main "$@"` executing `exec "$BIN_PATH" "$@"`.    | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Exec Readiness Gate (`runner_is_ready`) | Z=0 PLAY ]-------------------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Verifies `runner_self_audit` passes before triggering any external cache build or `exec` handoff.    | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures clean POSIX exit codes (`1` or `127`) when prerequisites are absent.                         | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Thin readiness gate invoked by `runner_main` ahead of `runner_needs_build` and `exec`.               | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Pre-Exec Readiness Predicate (`runner_is_ready`) ]-------------------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: `runner_is_ready` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
# DOC: runner_is_ready gates cache builds and exec handoff on runner_self_audit.                                      # | || [C.1] DOC_RD1   ||
#   Parameters: none.                                                                                                 # | || [C.1] DOC_RD2   ||
#   Returns / Exit Codes: 0 on ready, 1 on layout fault, 127 if Go is absent.                                         # | || [C.1] DOC_RD3   ||
#   Invariants: Read-only readiness gate invoked prior to any cache build.                                            # | || [C.1] DOC_RD4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.1] DOC_RD5   ||
runner_is_ready() {                                                                                                   # | || [C.1] FN_RDY    ||
    runner_self_audit                                                                                                 # | || [C.1] RDY_SA    ||
}                                                                                                                     # | || [C.1] FN_RDYE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Runner Exit-Code Projection | Z=0 PROJECT ]---------------------------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Projects runner exit codes (`0`, `1`, `127`) onto canonical OmniCode T4 states.                      | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps launcher diagnostics uniform across Linux, macOS, MCP stdio, and CI pipelines.                 | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Pure `case` function mapping `0 -> +1:PROCEED`, `1 -> -1:ROLLBACK`, `127/* -> NULL:HALT`.            | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Exit-Code to T4 Verdict Projector (`runner_project_verdict`) ]-------------------------------------- | || [C.2.1] PROJ    ||
# || | - - [ Group C.2.1.a: `runner_project_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
# DOC: runner_project_verdict maps runner exit codes (0/1/127) onto T4 verdict strings.                               # | || [C.2] DOC_PV1   ||
#   Parameters: $1 - numeric runner exit code (defaults to 127 when omitted).                                         # | || [C.2] DOC_PV2   ||
#   Returns / Exit Codes: prints `+1:PROCEED`, `-1:ROLLBACK`, or `NULL:HALT` (exit 0).                                # | || [C.2] DOC_PV3   ||
#   Invariants: Pure total case mapping aligned across Linux/Darwin runners.                                          # | || [C.2] DOC_PV4   ||
#   DAR: 1 -> [E-LANG-0902 | Rollback]; 127/* -> [E-LANG-0904 | Halt].                                                # | || [C.2] DOC_PV5   ||
runner_project_verdict() {                                                                                            # | || [C.2] FN_PV     ||
    case "${1:-127}" in                                                                                               # | || [C.2] PV_CS     ||
        0) printf '+1:PROCEED\n' ;;                                                                                   # | || [C.2] PV_0      ||
        1) printf '-1:ROLLBACK\n' ;;                                                                                  # | || [C.2] PV_1      ||
        *) printf 'NULL:HALT\n' ;;                                                                                    # | || [C.2] PV_127    ||
    esac                                                                                                              # | || [C.2] PV_CE     ||
}                                                                                                                     # | || [C.2] FN_PVE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Baton Seal & Zero-Repo-Bin Proof Card | Z=0 RECORD ]---------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Declares `SHELL_RUNNER_SEALED=1` and binds `runner_proof_sheet` (`zero_repo_bins=true`).             | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Certifies that zero compiled executables exist inside tracked source trees before `exec`.            | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Readonly baton scalar + explicit `PROOF_CARD` reconciliation banner.                                 | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Runner Baton Seal & Proof Card ]-------------------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: `SHELL_RUNNER_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
readonly SHELL_RUNNER_SEALED=1                                                                                        # | || [C.3] SEALED    ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=OPEN_SOURCE_ERA_RUNNER        | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Exec Handoff Gate (`runner_main "$@"`) | Z=0 COMMIT ]--------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Handles `--audit-only`/`--self-audit`, rebuilds `$CACHE_ROOT` if stale, and replaces via `exec`.     | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Zero extra shell wrapper process stays resident; signals & exit codes pass 1:1 from `omni-era`.      | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Guarded by `[ "${BASH_SOURCE[0]}" = "$0" ]` so verification harnesses can source functions safely.   | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Runner Dispatch & `exec "$BIN_PATH" "$@"` Handoff ]------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `runner_main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
# DOC: runner_main handles `--audit-only`/`--self-audit`, rebuilds cache, and execs `$BIN_PATH`.                      # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - forwarded CLI flags or `--audit-only`/`--self-audit` dry probe.                                  # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: replaces process via `exec` on live run, or returns 0/1/127.                                # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe when sourced; zero resident shell wrapper on `exec`.                                      # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 127.                                                  # | || [C.4] DOC_MN5   ||
runner_main() {                                                                                                       # | || [C.4] FN_MN     ||
    if [ "${1:-}" = "--audit-only" ] || [ "${1:-}" = "--self-audit" ]; then                                           # | || [C.4] MN_AUD    ||
        runner_proof_sheet                                                                                            # | || [C.4] MN_PS     ||
        return $?                                                                                                     # | || [C.4] MN_RET    ||
    fi                                                                                                                # | || [C.4] MN_FI1    ||
    if runner_needs_build; then                                                                                       # | || [C.4] MN_NB     ||
        runner_is_ready || return $?                                                                                  # | || [C.4] MN_RDY    ||
        runner_build_cached                                                                                           # | || [C.4] MN_BLD    ||
    fi                                                                                                                # | || [C.4] MN_FI2    ||
    exec "$BIN_PATH" "$@"                                                                                             # | || [C.4] MN_EXEC   ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    runner_main "$@"                                                                                                  # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Launches `omni-era` and all MCP servers cleanly with zero repo binary clutter.          : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Supports `--audit-only` without building, rebuilds into OS cache only when stale, : || [C.5] INTERMED  ||
# ||   :   and hands control off via `exec "$BIN_PATH" "$@"` so exit codes and stdio JSON-RPC stay 100% transparent.    : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.runner` (`zero_repo_bins=true`, `exec` handoff,     : || [C.5] ENGINE    ||
# ||   :   `SHELL_RUNNER_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.                : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.runner | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ zero_repo_bins=true | double_rail=true | proof_bound=true | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Cached or freshly compiled external binary executes via `exec` cleanly (`0`): || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : `--audit-only` clears cleanly (`0`) with zero cache build or disk writes.   : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing `go.mod` or repo-local cache leak rejected cleanly (`exit 1`).      : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Missing `go` compiler on `PATH` stops fail-closed (`exit 127`).             : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key 1 Samuel 20:33 (open:WEB) [C31.231[++0+-]]                                                : || [C.5] 3RD_KEY   ||
# ||   :   "Saul cast his spear at him to strike him. By this Jonathan knew that his father was determined to put       : || [C.5] 3RD_TXT   ||
# ||   :   David to death."                                                                                             : || [C.5] 3RD_TX2   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
