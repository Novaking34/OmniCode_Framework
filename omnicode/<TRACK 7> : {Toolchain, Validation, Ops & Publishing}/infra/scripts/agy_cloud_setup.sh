#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Cloud Sandbox & Chassis Bootstrap       | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional shell/runner drawer.         | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> cloud/local MIN/IDEAL/MAX chassis calibrator & tool bootstrap.   | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Script Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          <TRACK 7>/infra/scripts/agy_cloud_setup.sh                                                        | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.track7.infra.scripts.agy_cloud_setup                                                     | || [M.2] ID        ||
# || | @group         track7.infra.scripts                                                                              | || [M.2] GROUP     ||
# || | @layer         Track 7 Layer 3 (Rank 3) - Cloud Sandbox, Codespaces & Host Chassis Calibration Layer             | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Executable Shell Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     shell_script | operational | zero_python | posix_bash_3_2_plus                                    | || [M.2] KIND      ||
# || | @ontology      ACTIVE <executable> [ shell_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)            | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]------------------------------------------------ | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-21                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-30                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.4] OPEN      ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: Script Ownership & Maturity Posture ([MIN/REQ]) ]--------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        Antigravity Remote Agents + GitHub Codespaces + CI + Local Workstation Bootstrap                  | || [M.4] SYSTEM    ||
# || | @role          Init Submodules, Calibrate MIN/IDEAL/MAX, Align 4-Lang+NASM+Asciidoctor+FTS5 & Build omnicheck    | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | cgroup-v2/v1 aware | Inspiron-16-5640 IDEAL parity   | || [M.5] PROFILE   ||
# || | @scale         O(1) status/audit; idempotent submodule, apt/gem/sqlite3-fts5, Go/Rust & Mode A/B omnicheck build | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/audit-only | IDEAL=calibrated_pass | MAX=full_bootstrap_and_verify    | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true bare_line1_shebang:true                          | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: .agents/environment.json,.gitmodules | out: omnicode/target/cloud_chassis_{env,card}          | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero hardcoded secrets/tokens.   | || [M.6] INVAR 2   ||
# || |                3. Respects cgroup v2/v1 CPU & RAM ceilings; supports `--status`, `--audit-only`, `--self-audit`. | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Job 26:8                                                                                        : || [Z:-1] KJV (0)  ||
# ||   :   "He bindeth up the waters in his thick clouds; and the cloud is not rent under them." [C55.110[00--+]]       : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web Ezekiel 38:7                                                                                    : || [Z:-1] WEB (+1) ||
# ||   :   "Be prepared, yes, prepare yourself, you, and all your companies who are assembled to you..."                : || [Z:-1] LIGHT    ||
# ||   :   [C88.53[-0+++]]                                                                                              : || [Z:-1] LIGHT+   ||
# ||   : @principle     Bounded cgroup calibration holds heavy cloud workloads safely without tearing container limits  : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:92638206f62c094c53a47d76:c8b3a81631938af3816fb21ed3574f1b2aa18c9ce4e7c9a6       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Sets up any cloud computer or laptop to match our home workstation safely without     : || [M.8] HUMAN     ||
# ||   :     crashing small virtual machines or disturbing an already-configured local PC.                              : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Reads `.agents/environment.json`, probes cgroup/host CPU, RAM, cacheline &      : || [M.8] INTERMED  ||
# ||   :     SIMD, maps to Track 0 `MIN/IDEAL/MAX` tiers, aligns 4-Lang + NASM + FTS5 tools, and boots CPI-SI cleanly.  : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Rank 3 `shell_metadata.script` (`wx_safe=false`)     : || [M.8] ENGINE    ||
# ||   :     audited by `omnicheck shell -v` (`0` err, `0` warn) & invoked via `.agents/environment.json` & `omni`.     : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-Python contract & V2 witness locked; yielding Static X to Block 2.     : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Cloud Chassis Bootstrap Intake    | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Shell Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : Cloud sandbox, Codespaces & host MIN/IDEAL/MAX chassis calibrator intake.      | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & user-local `PATH`.    | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX utilities and locks `SHELL_PYTHON_ALLOWED=false`.    | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, repo/Track 7 paths & Inspiron IDEAL chassis threshold defaults. | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & User-Local PATH | Z=0 THRESHOLD ]-------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C` & prepends user Go/Cargo/bin paths.    | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures non-root user toolchains override stale distro binaries without unset-variable drift.        | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving workspace paths or probing cgroup ceilings.      | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Locale & User Toolchain PATH ]--------------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & Deterministic PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
_cloud_bins=("$HOME/.local/go/bin" "$HOME/.cargo/bin" "$HOME/.local/bin")                                             # | || [O.1] BIN_ARR1  ||
_cloud_bins+=("/usr/local/go/bin" "$HOME/go/bin")                                                                     # | || [O.1] BIN_ARR2  ||
for _p in "${_cloud_bins[@]}"; do                                                                                     # | || [O.1] PATH_LP   ||
    if [ -d "$_p" ] && [[ ":$PATH:" != *":$_p:"* ]]; then                                                             # | || [O.1] PATH_CHK  ||
        export PATH="$_p:$PATH"                                                                                       # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks required baseline POSIX tools (`awk grep sed uname df`) and forbids durable Python.            | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves OmniCode's Four-Language Line in the Sand across bare cloud containers and workstations.   | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before probing or installing.  | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Required Baseline Binary Policy Flags ]----------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed uname df"                                                                  # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Workspace Paths & Reference Axioms | Z=0 PINS ]---------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, repo/Track 3/Track 7 paths, Inspiron IDEAL baseline & MIN/IDEAL/MAX fallback bounds.    | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps script relocatable across local PCs, cloud sandboxes & Codespaces even before `jq` exists.     | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Derives `REPO_ROOT` (`../../../..`) from `BASH_SOURCE[0]` once and pins threshold defaults cleanly.  | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Chassis Threshold Defaults ]-------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path & Revision Anchors ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.3] SCR_DIR   ||
readonly REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/../../../.." && pwd)"                                                     # | || [O.3] REPO_RT   ||
readonly OMNI_DIR="$REPO_ROOT/omnicode"                                                                               # | || [O.3] OMNI_DR   ||
readonly T3_SCRIPTURE_DIR="$OMNI_DIR/<TRACK 3> : {Storage, VFS & Grounded Memory}/bedrock/scripture"                  # | || [O.3] T3_SCR    ||
readonly T7_DIR="$OMNI_DIR/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                     # | || [O.3] T7_DIR    ||
readonly ENV_JSON="$REPO_ROOT/.agents/environment.json"                                                               # | || [O.3] ENV_JS    ||
readonly AGENTS_MD="$REPO_ROOT/AGENTS.md"                                                                             # | || [O.3] AGT_MD    ||
readonly DEVCONT_JSON="$REPO_ROOT/.devcontainer/devcontainer.json"                                                    # | || [O.3] DEVC_JS   ||
readonly GITMODULES_F="$REPO_ROOT/.gitmodules"                                                                        # | || [O.3] GITM_F    ||
readonly SCRIPTURE_RS="$T7_DIR/validator/omnicheck/src/scripture/cipher.rs"                                           # | || [O.3] SCR_RS    ||
readonly BIOS_RUNNER="$OMNI_DIR/.agents/tools/cpi-si/runners/run.sh"                                                  # | || [O.3] BIOS_RN   ||
readonly TARGET_DIR="$OMNI_DIR/target"                                                                                # | || [O.3] TGT_DIR   ||
readonly CHASSIS_ENV_OUT="$TARGET_DIR/cloud_chassis_env.sh"                                                           # | || [O.3] ENV_OUT   ||
readonly CHASSIS_CARD_OUT="$TARGET_DIR/cloud_chassis_card.json"                                                       # | || [O.3] CRD_OUT   ||
readonly REF_HOST_LABEL="Dell Inspiron 16 5640 (10C/12T, 15672 MiB, 64B CL, 32B AVX2, IDEAL)"                         # | || [O.3] REF_HST   ||
readonly SHELL_DEFAULT_MODE="--calibrate"                                                                             # | || [O.3] DEF_MODE  ||
GO_TARGET_VER="1.26.8"                                                                                                # | || [O.3] GO_TGT    ||
readonly GO_MIN_MINOR=26                                                                                              # | || [O.3] GO_MIN    ||
readonly RUSTC_MIN_MINOR=85                                                                                           # | || [O.3] RS_MIN    ||
readonly ASCIIDOCTOR_MIN_VER="2.0.26"                                                                                 # | || [O.3] ADOC_MN   ||
readonly SQLITE_AMALG_VER="3460100"                                                                                   # | || [O.3] SQL_VER   ||
readonly SQLITE_AMALG_YEAR="2024"                                                                                     # | || [O.3] SQL_YR    ||
IDEAL_MIN_CPUS=4                                                                                                      # | || [O.3] ID_CPU    ||
IDEAL_MIN_RAM_MIB=6144                                                                                                # | || [O.3] ID_RAM    ||
MAX_MIN_CPUS=16                                                                                                       # | || [O.3] MX_CPU    ||
MAX_MIN_RAM_MIB=24576                                                                                                 # | || [O.3] MX_RAM    ||
MODE="calibrate"                                                                                                      # | || [O.3] MD_VAR    ||
RUN_VERIFY=0                                                                                                          # | || [O.3] VER_VAR   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives callers, CI runners, and Makefiles one uniform exit taxonomy across every Big House script.    | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer exit codes consumed by Block 3 calibration, Block 4 proofs & Block 5 dispatch.      | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Quad-State Exit Code Constants ]-------------------------------------------------------------------- | || [O.4.1] EXITS   ||
# || | - - [ Group O.4.1.a: T4 Exit Code Mapping ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
# DOC: T4_EXIT_* maps Quad-State verdicts to deterministic POSIX exit codes (0/0/1/2).                                # | || [O.4] DOC_EX1   ||
#   Invariants: Readonly scalars; 0=Proceed/Await, 1=Rollback, 2=Halt (zero overlap).                                 # | || [O.4] DOC_EX2   ||
#   DAR: [E-LANG-0901/0902 | Rollback] -> 1; [E-LANG-0904 | Halt] -> 2; [W-LANG-0903] -> 0.                           # | || [O.4] DOC_EX3   ||
readonly T4_EXIT_PROCEED=0                                                                                            # | || [O.4] EX_P1     ||
readonly T4_EXIT_AWAIT=0                                                                                              # | || [O.4] EX_0      ||
readonly T4_EXIT_ROLLBACK=1                                                                                           # | || [O.4] EX_N1     ||
readonly T4_EXIT_HALT=2                                                                                               # | || [O.4] EX_NULL   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Turns on strict shell safety stops and locks repo paths before calibrating any tools.   : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Separates `set -euo pipefail`, tool airlock, readonly workspace pins, and T4 exit : || [O.5] INTERMED  ||
# ||   :   codes cleanly in Block 2 so Block 3 probes & calibration functions stay source-safe and deterministic.       : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell intake axioms under `shell_opening.script` (`wx_safe=false: || [O.5] ENGINE    ||
# ||   :   strict_mode=euo_pipefail`) verified 1:1 by `auditors/framework/opening` across local and cloud containers.   : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | wx_safe=false | python=false | strict_mode=euo_pipefail           : || [O.6] PROMISE   ||
# ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                               : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict shell latch, tool airlock, paths & T4 exits locked ahead of Block 3 functions.   : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Cgroup Probe, Tiering & Toolchain Parity    | [Z:+1] BODY   || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Calibrator & Provisioner | [B.3] Tri-Aud WHY & Contract      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure host/cgroup probes (`B.1`) + tier calibration & provisioning (`B.2`).        | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `probe_chassis_hardware`, `probe_sqlite_fts5`. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `calibrate_chassis_tier`, `ensure_*`, `shell_run_action`.       | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host, Cgroup & Parity Probe Helpers | Z=0 PROBES ]-------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Probes PATH commands, cgroup v2/v1 CPU & RAM limits, cacheline, SIMD, disk, sqlite3 FTS5 & tools.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Cloud microVMs expose host `/proc/meminfo` while cgroup v2 enforces lower container ceilings.        | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v`, `awk`, `df`, and `IFS=' ' read` with zero side effects or Python deps.      | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Silicon & Remote Parity Probes ]---------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `probe_chassis_hardware`, `probe_sqlite_fts5` & Summary ] - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX or toolchain binary exists on PATH cleanly.                               # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required POSIX bin is absent.                                  # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host and revision summary.                                # | || [B.1] DOC_HS1   ||
#   Parameters: none (reads readonly SHELL_INTERFACE_REV and REPO_ROOT).                                              # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or environment.                                       # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name arch_name                                                                                           # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    arch_name="$(uname -m 2>/dev/null || printf 'unknown')"                                                           # | || [B.1] HS_ARCH   ||
    local fmt='rev=%s os=%s/%s repo=%s\n'                                                                             # | || [B.1] HS_FMT    ||
    printf "$fmt" "$SHELL_INTERFACE_REV" "$os_name" "$arch_name" "$REPO_ROOT"                                         # | || [B.1] HS_OUT    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# DOC: probe_sqlite_fts5 checks sqlite3 binary version and live FTS5 virtual table support.                           # | || [B.1] DOC_SQ1   ||
#   Parameters: none (sets globals SQLITE_VER and SQLITE_FTS5_OK).                                                    # | || [B.1] DOC_SQ2   ||
#   Returns / Exit Codes: 0 always; records version string or `missing`.                                              # | || [B.1] DOC_SQ3   ||
#   Invariants: Uses `:memory:` SQLite only; zero disk writes.                                                        # | || [B.1] DOC_SQ4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] when FTS5 needs user-local build.                                      # | || [B.1] DOC_SQ5   ||
probe_sqlite_fts5() {                                                                                                 # | || [B.1] FN_SQL    ||
    SQLITE_VER="missing"                                                                                              # | || [B.1] SQ_IN1    ||
    SQLITE_FTS5_OK=0                                                                                                  # | || [B.1] SQ_IN2    ||
    if ! shell_has_cmd sqlite3; then return 0; fi                                                                     # | || [B.1] SQ_CMD    ||
    SQLITE_VER="$(sqlite3 --version 2>/dev/null | awk '{print $1}' || printf 'unknown')"                              # | || [B.1] SQ_VER    ||
    local q="CREATE VIRTUAL TABLE _t USING fts5(x); SELECT sqlite_version();"                                         # | || [B.1] SQ_QRY    ||
    if sqlite3 :memory: "$q" >/dev/null 2>&1; then SQLITE_FTS5_OK=1; fi                                               # | || [B.1] SQ_FTS    ||
}                                                                                                                     # | || [B.1] FN_SQLE   ||
# DOC: probe_remote_parity_tools inspects submodules, asciidoctor, sqlite3, omnicheck & T3.                           # | || [B.1] DOC_RP1   ||
#   Parameters: none (populates SUBMODS_READY, ASCIIDOCTOR_VER, OMNICHECK_READY, SCRIPTURE_READY).                    # | || [B.1] DOC_RP2   ||
#   Returns / Exit Codes: 0 always; strictly read-only host inspection.                                               # | || [B.1] DOC_RP3   ||
#   Invariants: Zero network or disk mutations; verifies Track 3 Scripture index files.                               # | || [B.1] DOC_RP4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] when parity artifacts await calibrate.                                 # | || [B.1] DOC_RP5   ||
probe_remote_parity_tools() {                                                                                         # | || [B.1] FN_RPT    ||
    SUBMODS_READY=0                                                                                                   # | || [B.1] RP_I1     ||
    ASCIIDOCTOR_VER="missing"                                                                                         # | || [B.1] RP_I2     ||
    OMNICHECK_READY=0                                                                                                 # | || [B.1] RP_I3     ||
    SCRIPTURE_READY=0                                                                                                 # | || [B.1] RP_I4     ||
    local fn_r="$REPO_ROOT/FaithNet/README.md"                                                                        # | || [B.1] RP_FNR    ||
    local tl_r="$REPO_ROOT/Tenebris-and-Lux/README.md"                                                                # | || [B.1] RP_TLR    ||
    if [ -f "$fn_r" ] && [ -f "$tl_r" ]; then SUBMODS_READY=1; fi                                                     # | || [B.1] RP_SUB    ||
    if shell_has_cmd asciidoctor; then                                                                                # | || [B.1] RP_ADC    ||
        local av_raw                                                                                                  # | || [B.1] RP_AVL    ||
        av_raw="$(asciidoctor --version 2>/dev/null | awk 'NR==1{print $2}' || true)"                                 # | || [B.1] RP_ADV    ||
        ASCIIDOCTOR_VER="${av_raw:-unknown}"                                                                          # | || [B.1] RP_ADS    ||
    fi                                                                                                                # | || [B.1] RP_ADF    ||
    probe_sqlite_fts5                                                                                                 # | || [B.1] RP_SQL    ||
    if [ -x "$TARGET_DIR/release/omnicheck" ]; then OMNICHECK_READY=1; fi                                             # | || [B.1] RP_OMC    ||
    local s_idx="$T3_SCRIPTURE_DIR/indexes/parallel/ordinal/parallel-ordinal-index.bin"                               # | || [B.1] RP_SIDX   ||
    local s_ver="$T3_SCRIPTURE_DIR/KJV/Proverbs/Chapter_27/Verse_17.txt"                                              # | || [B.1] RP_SVER   ||
    if [ -r "$s_idx" ] && [ -r "$s_ver" ]; then SCRIPTURE_READY=1; fi                                                 # | || [B.1] RP_SCR    ||
}                                                                                                                     # | || [B.1] FN_RPTE   ||
# DOC: probe_chassis_hardware detects effective host and cgroup v2/v1 CPU, RAM & SIMD bounds.                         # | || [B.1] DOC_PH1   ||
#   Parameters: none (sets EFF_CPUS, EFF_RAM_MIB, EFF_AVAIL_MIB, CACHELINE_BYTES, SIMD_BYTES).                        # | || [B.1] DOC_PH2   ||
#   Returns / Exit Codes: 0 always; tolerates missing cgroup files gracefully.                                        # | || [B.1] DOC_PH3   ||
#   Invariants: Takes min(host, cgroup) using space IFS; strictly read-only.                                          # | || [B.1] DOC_PH4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] clamps MIN microVMs safely before builds.                              # | || [B.1] DOC_PH5   ||
probe_chassis_hardware() {                                                                                            # | || [B.1] FN_PRB    ||
    HOST_ARCH="$(uname -m 2>/dev/null || printf 'unknown')"                                                           # | || [B.1] ARCH      ||
    HOST_OS="$(uname -s 2>/dev/null || printf 'Linux')"                                                               # | || [B.1] OS_NM     ||
    HOST_CPUS="$(nproc 2>/dev/null || printf '1')"                                                                    # | || [B.1] NPROC     ||
    EFF_CPUS="$HOST_CPUS"                                                                                             # | || [B.1] EF_CPU0   ||
    local cg_q="" cg_p="" cg_cpus=0 cg1_d="/sys/fs/cgroup/cpu"                                                        # | || [B.1] LOC_CG    ||
    if [ -r /sys/fs/cgroup/cpu.max ]; then                                                                            # | || [B.1] CG2_CPU   ||
        IFS=' ' read -r cg_q cg_p < /sys/fs/cgroup/cpu.max || true                                                    # | || [B.1] CG2_RD    ||
        if [[ "$cg_q" =~ ^[0-9]+$ ]] && [[ "$cg_p" =~ ^[0-9]+$ ]] && [ "$cg_p" -gt 0 ]; then                          # | || [B.1] CG2_CK    ||
            cg_cpus=$(( (cg_q + cg_p - 1) / cg_p ))                                                                   # | || [B.1] CG2_CL    ||
            if [ "$cg_cpus" -ge 1 ] && [ "$cg_cpus" -lt "$EFF_CPUS" ]; then                                           # | || [B.1] CG2_MN    ||
                EFF_CPUS="$cg_cpus"                                                                                   # | || [B.1] CG2_ST    ||
            fi                                                                                                        # | || [B.1] CG2_MF    ||
        fi                                                                                                            # | || [B.1] CG2_FI    ||
    elif [ -r "$cg1_d/cpu.cfs_quota_us" ] && [ -r "$cg1_d/cpu.cfs_period_us" ]; then                                  # | || [B.1] CG1_CPU   ||
        cg_q="$(cat "$cg1_d/cpu.cfs_quota_us" 2>/dev/null || printf '%s' '-1')"                                       # | || [B.1] CG1_Q     ||
        cg_p="$(cat "$cg1_d/cpu.cfs_period_us" 2>/dev/null || printf '100000')"                                       # | || [B.1] CG1_P     ||
        if [[ "$cg_q" =~ ^[0-9]+$ ]] && [[ "$cg_p" =~ ^[0-9]+$ ]]; then                                               # | || [B.1] CG1_CK    ||
            if [ "$cg_q" -gt 0 ] && [ "$cg_p" -gt 0 ]; then                                                           # | || [B.1] CG1_POS   ||
                cg_cpus=$(( (cg_q + cg_p - 1) / cg_p ))                                                               # | || [B.1] CG1_CL    ||
                if [ "$cg_cpus" -ge 1 ] && [ "$cg_cpus" -lt "$EFF_CPUS" ]; then                                       # | || [B.1] CG1_MN    ||
                    EFF_CPUS="$cg_cpus"                                                                               # | || [B.1] CG1_ST    ||
                fi                                                                                                    # | || [B.1] CG1_MF    ||
            fi                                                                                                        # | || [B.1] CG1_PFI   ||
        fi                                                                                                            # | || [B.1] CG1_FI    ||
    fi                                                                                                                # | || [B.1] CG_END    ||
    local mi="/proc/meminfo"                                                                                          # | || [B.1] MEM_F     ||
    HOST_RAM_MIB="$(awk '/^MemTotal:/{printf "%d",$2/1024}' "$mi" 2>/dev/null || printf '4096')"                      # | || [B.1] RAM_TOT   ||
    HOST_AVAIL_MIB="$(awk '/^MemAvailable:/{printf "%d",$2/1024}' "$mi" 2>/dev/null || true)"                         # | || [B.1] RAM_AV0   ||
    HOST_AVAIL_MIB="${HOST_AVAIL_MIB:-2048}"                                                                          # | || [B.1] RAM_AVL   ||
    EFF_RAM_MIB="$HOST_RAM_MIB"                                                                                       # | || [B.1] EF_RAM0   ||
    EFF_AVAIL_MIB="$HOST_AVAIL_MIB"                                                                                   # | || [B.1] EF_AVL0   ||
    local cg_max="" cg_cur="" cg_max_mib=0 cg_avail_mib=0                                                             # | || [B.1] LOC_MR    ||
    if [ -r /sys/fs/cgroup/memory.max ]; then                                                                         # | || [B.1] CG2_MM    ||
        cg_max="$(cat /sys/fs/cgroup/memory.max 2>/dev/null || printf 'max')"                                         # | || [B.1] CG2_MRD   ||
        if [[ "$cg_max" =~ ^[0-9]+$ ]] && [ "$cg_max" -gt 0 ]; then                                                   # | || [B.1] CG2_MCK   ||
            cg_max_mib=$(( cg_max / 1048576 ))                                                                        # | || [B.1] CG2_MMB   ||
            if [ "$cg_max_mib" -gt 0 ] && [ "$cg_max_mib" -lt "$EFF_RAM_MIB" ]; then                                  # | || [B.1] CG2_MLT   ||
                EFF_RAM_MIB="$cg_max_mib"                                                                             # | || [B.1] CG2_MST   ||
                if [ -r /sys/fs/cgroup/memory.current ]; then                                                         # | || [B.1] CG2_CR    ||
                    cg_cur="$(cat /sys/fs/cgroup/memory.current 2>/dev/null || printf '0')"                           # | || [B.1] CG2_CRD   ||
                    if [[ "$cg_cur" =~ ^[0-9]+$ ]]; then                                                              # | || [B.1] CG2_CCK   ||
                        cg_avail_mib=$(( (cg_max - cg_cur) / 1048576 ))                                               # | || [B.1] CG2_CAV   ||
                        if [ "$cg_avail_mib" -lt 0 ]; then cg_avail_mib=0; fi                                         # | || [B.1] CG2_CZ    ||
                        if [ "$cg_avail_mib" -lt "$EFF_AVAIL_MIB" ]; then                                             # | || [B.1] CG2_CMN   ||
                            EFF_AVAIL_MIB="$cg_avail_mib"                                                             # | || [B.1] CG2_CST   ||
                        fi                                                                                            # | || [B.1] CG2_CMF   ||
                    fi                                                                                                # | || [B.1] CG2_CFI   ||
                fi                                                                                                    # | || [B.1] CG2_RFI   ||
            fi                                                                                                        # | || [B.1] CG2_MFI   ||
        fi                                                                                                            # | || [B.1] CG2_XFI   ||
    elif [ -r /sys/fs/cgroup/memory/memory.limit_in_bytes ]; then                                                     # | || [B.1] CG1_MM    ||
        local cg_lim=1125899906842624                                                                                 # | || [B.1] CG1_LIM   ||
        cg_max="$(cat /sys/fs/cgroup/memory/memory.limit_in_bytes 2>/dev/null || printf '0')"                         # | || [B.1] CG1_MRD   ||
        if [[ "$cg_max" =~ ^[0-9]+$ ]] && [ "$cg_max" -gt 0 ] && [ "$cg_max" -lt "$cg_lim" ]; then                    # | || [B.1] CG1_MCK   ||
            cg_max_mib=$(( cg_max / 1048576 ))                                                                        # | || [B.1] CG1_MMB   ||
            if [ "$cg_max_mib" -gt 0 ] && [ "$cg_max_mib" -lt "$EFF_RAM_MIB" ]; then                                  # | || [B.1] CG1_MLT   ||
                EFF_RAM_MIB="$cg_max_mib"                                                                             # | || [B.1] CG1_MST   ||
            fi                                                                                                        # | || [B.1] CG1_M2F   ||
        fi                                                                                                            # | || [B.1] CG1_MFI   ||
    fi                                                                                                                # | || [B.1] CG_MEND   ||
    if [ "$EFF_AVAIL_MIB" -gt "$EFF_RAM_MIB" ]; then EFF_AVAIL_MIB="$EFF_RAM_MIB"; fi                                 # | || [B.1] AVL_CAP   ||
    CACHELINE_BYTES=64                                                                                                # | || [B.1] CL_DEF    ||
    local cl_f="/sys/devices/system/cpu/cpu0/cache/index0/coherency_line_size"                                        # | || [B.1] CL_PTH    ||
    if [ -r "$cl_f" ]; then                                                                                           # | || [B.1] CL_SYS    ||
        local cl_val                                                                                                  # | || [B.1] CL_LOC    ||
        cl_val="$(cat "$cl_f" 2>/dev/null || printf '64')"                                                            # | || [B.1] CL_RD     ||
        if [[ "$cl_val" =~ ^[0-9]+$ ]] && [ "$cl_val" -gt 0 ]; then CACHELINE_BYTES="$cl_val"; fi                     # | || [B.1] CL_SET    ||
    fi                                                                                                                # | || [B.1] CL_END    ||
    SIMD_BYTES=8                                                                                                      # | || [B.1] SM_DEF    ||
    if [ -r /proc/cpuinfo ]; then                                                                                     # | || [B.1] SM_CPU    ||
        if grep -q -w "avx512f" /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=64                                         # | || [B.1] SM_512    ||
        elif grep -q -w "avx2" /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=32                                          # | || [B.1] SM_256    ||
        elif grep -q -E '\b(sse2|asimd|neon)\b' /proc/cpuinfo 2>/dev/null; then SIMD_BYTES=16; fi                     # | || [B.1] SM_128    ||
    fi                                                                                                                # | || [B.1] SM_END    ||
    DISK_FREE_MIB="$(df -Pm "$REPO_ROOT" 2>/dev/null | awk 'NR==2 {print $4}' || printf '0')"                         # | || [B.1] DSK_FR    ||
    IS_DESKTOP=0                                                                                                      # | || [B.1] DSK_DEF   ||
    if [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; then IS_DESKTOP=1; fi                                  # | || [B.1] DSK_CHK   ||
    probe_remote_parity_tools                                                                                         # | || [B.1] PRB_PRT   ||
}                                                                                                                     # | || [B.1] FN_PRBE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Tier Calibrator, Provisioners & Action Dispatcher | Z=0 WORKFLOW ]---------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Calibrates MIN/IDEAL/MAX bounds, writes chassis cards, aligns 4-Lang+NASM+FTS5 tools & dispatches.   | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps MIN microVMs safe from OOM while aligning cloud sandboxes to exact workstation build parity.   | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Idempotent functions with `# DOC:` headers and closed CLI mode dispatch (`shell_run_action`).        | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Chassis Calibration, Tool Alignment & CLI Dispatchers ]--------------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: Calibrators, Provisioners, Status & Action Dispatcher ] - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: load_json_thresholds overrides fallback tier bounds from .agents/environment.json.                             # | || [B.2] DOC_JL1   ||
#   Parameters: none (reads $ENV_JSON via jq when present).                                                           # | || [B.2] DOC_JL2   ||
#   Returns / Exit Codes: 0 always; silently retains Block 2 fallbacks if jq is missing.                              # | || [B.2] DOC_JL3   ||
#   Invariants: Strictly read-only JSON lookup with numeric regex guards.                                             # | || [B.2] DOC_JL4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] retains safe defaults pre-jq install.                                  # | || [B.2] DOC_JL5   ||
load_json_thresholds() {                                                                                              # | || [B.2] FN_JLD    ||
    if ! shell_has_cmd jq || [ ! -r "$ENV_JSON" ]; then return 0; fi                                                  # | || [B.2] JQ_CHK    ||
    local v="" qb='.block_3_body.chassis_tiers'                                                                       # | || [B.2] JQ_LOC    ||
    v="$(jq -r "${qb}.ideal.min_cpus // empty" "$ENV_JSON" 2>/dev/null || true)"                                      # | || [B.2] JQ_IC     ||
    if [[ "$v" =~ ^[0-9]+$ ]]; then IDEAL_MIN_CPUS="$v"; fi                                                           # | || [B.2] SET_IC    ||
    v="$(jq -r "${qb}.ideal.min_ram_mib // empty" "$ENV_JSON" 2>/dev/null || true)"                                   # | || [B.2] JQ_IR     ||
    if [[ "$v" =~ ^[0-9]+$ ]]; then IDEAL_MIN_RAM_MIB="$v"; fi                                                        # | || [B.2] SET_IR    ||
    v="$(jq -r "${qb}.max.min_cpus // empty" "$ENV_JSON" 2>/dev/null || true)"                                        # | || [B.2] JQ_MC     ||
    if [[ "$v" =~ ^[0-9]+$ ]]; then MAX_MIN_CPUS="$v"; fi                                                             # | || [B.2] SET_MC    ||
    v="$(jq -r "${qb}.max.min_ram_mib // empty" "$ENV_JSON" 2>/dev/null || true)"                                     # | || [B.2] JQ_MR     ||
    if [[ "$v" =~ ^[0-9]+$ ]]; then MAX_MIN_RAM_MIB="$v"; fi                                                          # | || [B.2] SET_MR    ||
    local qg='.block_2_opening.toolchain_targets.go_version_target // empty'                                          # | || [B.2] JQ_GQ     ||
    v="$(jq -r "$qg" "$ENV_JSON" 2>/dev/null || true)"                                                                # | || [B.2] JQ_GO     ||
    if [ -n "$v" ]; then GO_TARGET_VER="$v"; fi                                                                       # | || [B.2] SET_GO    ||
}                                                                                                                     # | || [B.2] FN_JLDE   ||
# DOC: calibrate_chassis_tier classifies silicon into MIN/IDEAL/MAX and exports job bounds.                           # | || [B.2] DOC_CT1   ||
#   Parameters: none (reads probed EFF_CPUS, EFF_RAM_MIB & IS_DESKTOP globals).                                       # | || [B.2] DOC_CT2   ||
#   Returns / Exit Codes: 0 always; exports OMNI_*, CARGO_BUILD_JOBS & GOMEMLIMIT.                                    # | || [B.2] DOC_CT3   ||
#   Invariants: Never sets BUILD_JOBS < 1 or GO_MEM_LIMIT_MIB < 768.                                                  # | || [B.2] DOC_CT4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] clamps job concurrency on MIN hosts.                                   # | || [B.2] DOC_CT5   ||
calibrate_chassis_tier() {                                                                                            # | || [B.2] FN_CAL    ||
    load_json_thresholds                                                                                              # | || [B.2] CALL_JL   ||
    local max_jobs=2 usable_mib=1024 mem_jobs=1                                                                       # | || [B.2] LOC_CL    ||
    if [ "$EFF_CPUS" -ge "$MAX_MIN_CPUS" ] && [ "$EFF_RAM_MIB" -ge "$MAX_MIN_RAM_MIB" ]; then                         # | || [B.2] IF_MAX    ||
        CHASSIS_TIER_ID=2                                                                                             # | || [B.2] SET_MX1   ||
        CHASSIS_TIER_NAME="MAX"                                                                                       # | || [B.2] SET_MX2   ||
        RAM_RESERVE_MIB=3072                                                                                          # | || [B.2] SET_MX3   ||
        max_jobs=16                                                                                                   # | || [B.2] SET_MX4   ||
        ANALYZE_GCC_JOBS=2                                                                                            # | || [B.2] SET_MX5   ||
        ANALYZE_TIDY_JOBS=8                                                                                           # | || [B.2] SET_MX6   ||
        VAULT_SLAB_BYTES=1152                                                                                         # | || [B.2] SET_MX7   ||
    elif [ "$EFF_CPUS" -ge "$IDEAL_MIN_CPUS" ] && [ "$EFF_RAM_MIB" -ge "$IDEAL_MIN_RAM_MIB" ]; then                   # | || [B.2] IF_IDL    ||
        CHASSIS_TIER_ID=1                                                                                             # | || [B.2] SET_ID1   ||
        CHASSIS_TIER_NAME="IDEAL"                                                                                     # | || [B.2] SET_ID2   ||
        max_jobs=8                                                                                                    # | || [B.2] SET_ID3   ||
        if [ "$IS_DESKTOP" -eq 1 ]; then RAM_RESERVE_MIB=3072; else RAM_RESERVE_MIB=1536; fi                          # | || [B.2] SET_ID4   ||
        ANALYZE_GCC_JOBS=1                                                                                            # | || [B.2] SET_ID5   ||
        ANALYZE_TIDY_JOBS=4                                                                                           # | || [B.2] SET_ID6   ||
        VAULT_SLAB_BYTES=576                                                                                          # | || [B.2] SET_ID7   ||
    else                                                                                                              # | || [B.2] EL_MIN    ||
        CHASSIS_TIER_ID=0                                                                                             # | || [B.2] SET_MN1   ||
        CHASSIS_TIER_NAME="MIN"                                                                                       # | || [B.2] SET_MN2   ||
        max_jobs=2                                                                                                    # | || [B.2] SET_MN3   ||
        if [ "$IS_DESKTOP" -eq 1 ]; then RAM_RESERVE_MIB=3072; else RAM_RESERVE_MIB=1024; fi                          # | || [B.2] SET_MN4   ||
        ANALYZE_GCC_JOBS=1                                                                                            # | || [B.2] SET_MN5   ||
        ANALYZE_TIDY_JOBS=1                                                                                           # | || [B.2] SET_MN6   ||
        VAULT_SLAB_BYTES=288                                                                                          # | || [B.2] SET_MN7   ||
    fi                                                                                                                # | || [B.2] FI_TR     ||
    usable_mib=$(( EFF_RAM_MIB - RAM_RESERVE_MIB ))                                                                   # | || [B.2] USE_MB    ||
    if [ "$usable_mib" -lt 1024 ]; then usable_mib=1024; fi                                                           # | || [B.2] USE_FL    ||
    mem_jobs=$(( usable_mib / 1280 ))                                                                                 # | || [B.2] MEM_JB    ||
    if [ "$mem_jobs" -lt 1 ]; then mem_jobs=1; fi                                                                     # | || [B.2] MEM_FL    ||
    BUILD_JOBS="$EFF_CPUS"                                                                                            # | || [B.2] JB_CPU    ||
    if [ "$BUILD_JOBS" -gt "$max_jobs" ]; then BUILD_JOBS="$max_jobs"; fi                                             # | || [B.2] JB_CAP    ||
    if [ "$BUILD_JOBS" -gt "$mem_jobs" ]; then BUILD_JOBS="$mem_jobs"; fi                                             # | || [B.2] JB_MEM    ||
    if [ "$BUILD_JOBS" -lt 1 ]; then BUILD_JOBS=1; fi                                                                 # | || [B.2] JB_MIN    ||
    GO_MEM_LIMIT_MIB=$(( usable_mib * 70 / 100 ))                                                                     # | || [B.2] GO_MEM    ||
    if [ "$GO_MEM_LIMIT_MIB" -lt 768 ]; then GO_MEM_LIMIT_MIB=768; fi                                                 # | || [B.2] GO_FLR    ||
    export OMNI_CHASSIS_TIER="$CHASSIS_TIER_NAME" OMNI_CHASSIS_TIER_ID="$CHASSIS_TIER_ID"                             # | || [B.2] EXP_T1    ||
    export OMNI_BUILD_JOBS="$BUILD_JOBS" OMNI_RAM_RESERVE_MIB="$RAM_RESERVE_MIB"                                      # | || [B.2] EXP_T2    ||
    export OMNI_ANALYZE_GCC_JOBS="$ANALYZE_GCC_JOBS"                                                                  # | || [B.2] EXP_T3A   ||
    export OMNI_ANALYZE_TIDY_JOBS="$ANALYZE_TIDY_JOBS"                                                                # | || [B.2] EXP_T3B   ||
    export OMNI_VAULT_SLAB_BYTES="$VAULT_SLAB_BYTES" CARGO_BUILD_JOBS="$BUILD_JOBS"                                   # | || [B.2] EXP_T4    ||
    export CMAKE_BUILD_PARALLEL_LEVEL="$BUILD_JOBS" GOMAXPROCS="$BUILD_JOBS"                                          # | || [B.2] EXP_T5    ||
    export GOMEMLIMIT="${GO_MEM_LIMIT_MIB}MiB" CARGO_TARGET_DIR="$TARGET_DIR"                                         # | || [B.2] EXP_T6    ||
}                                                                                                                     # | || [B.2] FN_CALE   ||
# DOC: write_runtime_chassis_cards emits omnicode/target/cloud_chassis_{env.sh,card.json}.                            # | || [B.2] DOC_WC1   ||
#   Parameters: none (reads calibrated tier and silicon globals).                                                     # | || [B.2] DOC_WC2   ||
#   Returns / Exit Codes: 0 on write success; writes strictly under gitignored target/.                               # | || [B.2] DOC_WC3   ||
#   Invariants: Zero secrets written; valid JSON card and sourceable POSIX env file.                                  # | || [B.2] DOC_WC4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on unwritable target/ directory.                                        # | || [B.2] DOC_WC5   ||
write_runtime_chassis_cards() {                                                                                       # | || [B.2] FN_WRC    ||
    mkdir -p "$TARGET_DIR"                                                                                            # | || [B.2] MK_TGT    ||
    local p_ex="\$HOME/.local/go/bin:\$HOME/.cargo/bin:\$HOME/.local/bin:\$PATH"                                      # | || [B.2] ENV_P0    ||
    {                                                                                                                 # | || [B.2] ENV_GRP   ||
        printf '# Generated by <TRACK 7>/infra/scripts/agy_cloud_setup.sh -- MIN/IDEAL/MAX\n'                         # | || [B.2] ENV_L1    ||
        printf 'export PATH="%s"\n' "$p_ex"                                                                           # | || [B.2] ENV_P1    ||
        printf 'export GOTOOLCHAIN="local"\n'                                                                         # | || [B.2] ENV_P2    ||
        printf 'export OMNI_CHASSIS_TIER="%s"\n' "$CHASSIS_TIER_NAME"                                                 # | || [B.2] ENV_L2    ||
        printf 'export OMNI_CHASSIS_TIER_ID="%s"\n' "$CHASSIS_TIER_ID"                                                # | || [B.2] ENV_L3    ||
        printf 'export OMNI_BUILD_JOBS="%s"\n' "$BUILD_JOBS"                                                          # | || [B.2] ENV_L4    ||
        printf 'export OMNI_RAM_RESERVE_MIB="%s"\n' "$RAM_RESERVE_MIB"                                                # | || [B.2] ENV_L5    ||
        printf 'export OMNI_ANALYZE_GCC_JOBS="%s"\n' "$ANALYZE_GCC_JOBS"                                              # | || [B.2] ENV_L6    ||
        printf 'export OMNI_ANALYZE_TIDY_JOBS="%s"\n' "$ANALYZE_TIDY_JOBS"                                            # | || [B.2] ENV_L7    ||
        printf 'export OMNI_VAULT_SLAB_BYTES="%s"\n' "$VAULT_SLAB_BYTES"                                              # | || [B.2] ENV_L8    ||
        printf 'export CARGO_BUILD_JOBS="%s"\n' "$BUILD_JOBS"                                                         # | || [B.2] ENV_L9    ||
        printf 'export CMAKE_BUILD_PARALLEL_LEVEL="%s"\n' "$BUILD_JOBS"                                               # | || [B.2] ENV_L10   ||
        printf 'export GOMAXPROCS="%s"\n' "$BUILD_JOBS"                                                               # | || [B.2] ENV_L11   ||
        printf 'export GOMEMLIMIT="%sMiB"\n' "$GO_MEM_LIMIT_MIB"                                                      # | || [B.2] ENV_L12   ||
        printf 'export CARGO_TARGET_DIR="%s"\n' "$TARGET_DIR"                                                         # | || [B.2] ENV_L13   ||
    } > "$CHASSIS_ENV_OUT"                                                                                            # | || [B.2] ENV_WR    ||
    local seal_mode="MODE-B-CLOUD-SANDBOX"                                                                            # | || [B.2] SM_B      ||
    if [ -f "$SCRIPTURE_RS" ]; then seal_mode="MODE-A-WORKSTATION"; fi                                                # | || [B.2] SM_A      ||
    {                                                                                                                 # | || [B.2] CRD_GRP   ||
        printf '{\n'                                                                                                  # | || [B.2] CRD_01    ||
        printf '  "chassis_tier": "%s",\n' "$CHASSIS_TIER_NAME"                                                       # | || [B.2] CRD_02    ||
        printf '  "chassis_tier_id": %s,\n' "$CHASSIS_TIER_ID"                                                        # | || [B.2] CRD_03    ||
        printf '  "seal_mode": "%s",\n' "$seal_mode"                                                                  # | || [B.2] CRD_04    ||
        printf '  "arch": "%s",\n' "$HOST_ARCH"                                                                       # | || [B.2] CRD_05    ||
        printf '  "os": "%s",\n' "$HOST_OS"                                                                           # | || [B.2] CRD_06    ||
        printf '  "effective_cpus": %s,\n' "$EFF_CPUS"                                                                # | || [B.2] CRD_07    ||
        printf '  "effective_ram_mib": %s,\n' "$EFF_RAM_MIB"                                                          # | || [B.2] CRD_08    ||
        printf '  "effective_avail_mib": %s,\n' "$EFF_AVAIL_MIB"                                                      # | || [B.2] CRD_09    ||
        printf '  "ram_reserve_mib": %s,\n' "$RAM_RESERVE_MIB"                                                        # | || [B.2] CRD_10    ||
        printf '  "cacheline_bytes": %s,\n' "$CACHELINE_BYTES"                                                        # | || [B.2] CRD_11    ||
        printf '  "simd_bytes": %s,\n' "$SIMD_BYTES"                                                                  # | || [B.2] CRD_12    ||
        printf '  "vault_slab_bytes": %s,\n' "$VAULT_SLAB_BYTES"                                                      # | || [B.2] CRD_13    ||
        printf '  "disk_free_mib": %s,\n' "$DISK_FREE_MIB"                                                            # | || [B.2] CRD_14    ||
        printf '  "build_jobs": %s,\n' "$BUILD_JOBS"                                                                  # | || [B.2] CRD_15    ||
        printf '  "gomemlimit": "%sMiB",\n' "$GO_MEM_LIMIT_MIB"                                                       # | || [B.2] CRD_16    ||
        printf '  "submodules_ready": %s,\n' "$SUBMODS_READY"                                                         # | || [B.2] CRD_17    ||
        printf '  "asciidoctor_version": "%s",\n' "$ASCIIDOCTOR_VER"                                                  # | || [B.2] CRD_18    ||
        printf '  "sqlite3_version": "%s",\n' "$SQLITE_VER"                                                           # | || [B.2] CRD_19    ||
        printf '  "sqlite3_fts5_ready": %s,\n' "$SQLITE_FTS5_OK"                                                      # | || [B.2] CRD_20    ||
        printf '  "omnicheck_ready": %s,\n' "$OMNICHECK_READY"                                                        # | || [B.2] CRD_21    ||
        printf '  "track3_scripture_ready": %s\n' "$SCRIPTURE_READY"                                                  # | || [B.2] CRD_22    ||
        printf '}\n'                                                                                                  # | || [B.2] CRD_23    ||
    } > "$CHASSIS_CARD_OUT"                                                                                           # | || [B.2] CRD_WR    ||
}                                                                                                                     # | || [B.2] FN_WRCE   ||
# DOC: print_chassis_parity_card prints the human-readable MIN/IDEAL/MAX silicon parity card.                         # | || [B.2] DOC_PC1   ||
#   Parameters: none (reads calibrated silicon and parity tool globals).                                              # | || [B.2] DOC_PC2   ||
#   Returns / Exit Codes: 0 always; strictly read-only stdout formatting.                                             # | || [B.2] DOC_PC3   ||
#   Invariants: Zero secrets emitted; reports Mode A vs Mode B posture explicitly.                                    # | || [B.2] DOC_PC4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] surfaces Mode B seal deferral clearly.                                 # | || [B.2] DOC_PC5   ||
print_chassis_parity_card() {                                                                                         # | || [B.2] FN_PRT    ||
    local seal_mode="MODE-B CLOUD-SANDBOX (cipher.rs PC-only; defer V2 seal to Airlock PR)"                           # | || [B.2] SM_B2     ||
    if [ -f "$SCRIPTURE_RS" ]; then seal_mode="MODE-A WORKSTATION (cipher.rs active)"; fi                             # | || [B.2] SM_A2     ||
    printf '=== AGY CLOUD / HOST CHASSIS PARITY CARD (MIN / IDEAL / MAX) ===\n'                                       # | || [B.2] HDR_L     ||
    printf '  Reference : %s\n' "$REF_HOST_LABEL"                                                                     # | || [B.2] REF_L     ||
    printf '  Live Host : %s/%s | eff_cpu=%s' "$HOST_OS" "$HOST_ARCH" "$EFF_CPUS"                                     # | || [B.2] HST_L1    ||
    printf ' (host=%s) | eff_ram=%sMiB (avail=%sMiB)\n' "$HOST_CPUS" "$EFF_RAM_MIB" "$EFF_AVAIL_MIB"                  # | || [B.2] HST_L2    ||
    printf '  Silicon   : cacheline=%sB | simd=%sB' "$CACHELINE_BYTES" "$SIMD_BYTES"                                  # | || [B.2] SIL_L1    ||
    printf ' | vault_slab=%sB | disk_free=%sMiB\n' "$VAULT_SLAB_BYTES" "$DISK_FREE_MIB"                               # | || [B.2] SIL_L2    ||
    local tn="$CHASSIS_TIER_NAME" ti="$CHASSIS_TIER_ID"                                                               # | || [B.2] TR_LOC    ||
    printf '  Tier Lock : TIER_%s (%s) | jobs=%s' "$tn" "$ti" "$BUILD_JOBS"                                           # | || [B.2] TR_L1     ||
    printf ' | reserve=%sMiB | gomem=%sMiB\n' "$RAM_RESERVE_MIB" "$GO_MEM_LIMIT_MIB"                                  # | || [B.2] TR_L2     ||
    printf '  Parity    : submods=%s | asciidoctor=%s' "$SUBMODS_READY" "$ASCIIDOCTOR_VER"                            # | || [B.2] PR_L1     ||
    printf ' | sqlite3=%s(fts5=%s)' "$SQLITE_VER" "$SQLITE_FTS5_OK"                                                   # | || [B.2] PR_L2     ||
    printf ' | omnicheck=%s | scripture=%s\n' "$OMNICHECK_READY" "$SCRIPTURE_READY"                                   # | || [B.2] PR_L3     ||
    printf '  Seal Mode : %s\n' "$seal_mode"                                                                          # | || [B.2] SM_L      ||
}                                                                                                                     # | || [B.2] FN_PRTE   ||
# DOC: ensure_git_submodules initializes FaithNet and Tenebris-and-Lux submodules idempotently.                       # | || [B.2] DOC_GS1   ||
#   Parameters: none (inspects $GITMODULES_F and submodule README files).                                             # | || [B.2] DOC_GS2   ||
#   Returns / Exit Codes: 0 always; warns calmly when offline without credentials.                                    # | || [B.2] DOC_GS3   ||
#   Invariants: Zero git mutations when both submodule READMEs already exist.                                         # | || [B.2] DOC_GS4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] warns cleanly on offline clone miss.                                   # | || [B.2] DOC_GS5   ||
ensure_git_submodules() {                                                                                             # | || [B.2] FN_SUB    ||
    if [ ! -f "$GITMODULES_F" ] || ! shell_has_cmd git; then return 0; fi                                             # | || [B.2] SUB_CK    ||
    local fn_r="$REPO_ROOT/FaithNet/README.md"                                                                        # | || [B.2] SUB_F1    ||
    local tl_r="$REPO_ROOT/Tenebris-and-Lux/README.md"                                                                # | || [B.2] SUB_F2    ||
    if [ -f "$fn_r" ] && [ -f "$tl_r" ]; then                                                                         # | || [B.2] SUB_OK    ||
        printf '[agy_cloud_setup] submodules FaithNet + Tenebris-and-Lux initialized (0 git)\n'                       # | || [B.2] SUB_MSG   ||
        return 0                                                                                                      # | || [B.2] SUB_RET   ||
    fi                                                                                                                # | || [B.2] SUB_FI    ||
    printf '[agy_cloud_setup] initializing recursive Git submodules...\n'                                             # | || [B.2] SUB_IN    ||
    local sm_cmd=(git submodule update --init --recursive)                                                            # | || [B.2] SUB_CMD   ||
    if (cd "$REPO_ROOT" && git submodule sync --recursive && "${sm_cmd[@]}"); then                                    # | || [B.2] SUB_RUN   ||
        printf '[agy_cloud_setup] submodules initialized cleanly\n'                                                   # | || [B.2] SUB_DN    ||
    else                                                                                                              # | || [B.2] SUB_EL    ||
        printf '[agy_cloud_setup] WARN: submodule init failed (offline or missing git auth)\n'                        # | || [B.2] SUB_WRN   ||
    fi                                                                                                                # | || [B.2] SUB_FE    ||
}                                                                                                                     # | || [B.2] FN_SUBE   ||
# DOC: ensure_apt_toolchain installs only missing C/C++/NASM/CMake/Ninja/SQLite apt packages.                         # | || [B.2] DOC_AP1   ||
#   Parameters: none (probes host PATH before calling apt-get if root or passwordless sudo).                          # | || [B.2] DOC_AP2   ||
#   Returns / Exit Codes: 0 always; warns cleanly when unprivileged without sudo.                                     # | || [B.2] DOC_AP3   ||
#   Invariants: Zero apt invocations when all required binaries are already present.                                  # | || [B.2] DOC_AP4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] reports missing packages without crashing.                             # | || [B.2] DOC_AP5   ||
ensure_apt_toolchain() {                                                                                              # | || [B.2] FN_APT    ||
    local missing=() unique_pkgs=()                                                                                   # | || [B.2] LOC_AP    ||
    shell_has_cmd gcc || missing+=(build-essential)                                                                   # | || [B.2] CHK_GC    ||
    shell_has_cmd g++ || missing+=(build-essential)                                                                   # | || [B.2] CHK_GP    ||
    shell_has_cmd clang || missing+=(clang)                                                                           # | || [B.2] CHK_CL    ||
    shell_has_cmd clang-tidy || missing+=(clang-tidy)                                                                 # | || [B.2] CHK_CT    ||
    shell_has_cmd nasm || missing+=(nasm)                                                                             # | || [B.2] CHK_NS    ||
    shell_has_cmd cmake || missing+=(cmake)                                                                           # | || [B.2] CHK_CM    ||
    shell_has_cmd ninja || missing+=(ninja-build)                                                                     # | || [B.2] CHK_NJ    ||
    shell_has_cmd jq || missing+=(jq)                                                                                 # | || [B.2] CHK_JQ    ||
    shell_has_cmd rg || missing+=(ripgrep)                                                                            # | || [B.2] CHK_RG    ||
    shell_has_cmd shellcheck || missing+=(shellcheck)                                                                 # | || [B.2] CHK_SC    ||
    shell_has_cmd sqlite3 || missing+=(sqlite3 libsqlite3-dev)                                                        # | || [B.2] CHK_SQ    ||
    shell_has_cmd ruby || missing+=(ruby-full)                                                                        # | || [B.2] CHK_RB    ||
    shell_has_cmd asciidoctor || missing+=(asciidoctor)                                                               # | || [B.2] CHK_AD    ||
    shell_has_cmd curl || missing+=(curl ca-certificates)                                                             # | || [B.2] CHK_CR    ||
    if [ "${#missing[@]}" -eq 0 ]; then                                                                               # | || [B.2] IF_OK     ||
        printf '[agy_cloud_setup] C/C++/NASM/Clang/CMake/Ninja/jq/rg/sqlite3/adoc ok (0 apt)\n'                       # | || [B.2] MSG_OK    ||
        return 0                                                                                                      # | || [B.2] RET_OK    ||
    fi                                                                                                                # | || [B.2] FI_OK     ||
    mapfile -t unique_pkgs < <(printf '%s\n' "${missing[@]}" | sort -u)                                               # | || [B.2] DEDUP     ||
    if ! shell_has_cmd apt-get; then                                                                                  # | || [B.2] NO_APT    ||
        printf '[agy_cloud_setup] WARN: missing (%s) and apt-get unavailable\n' "${unique_pkgs[*]}"                   # | || [B.2] W_NAPT    ||
        return 0                                                                                                      # | || [B.2] RET_NA    ||
    fi                                                                                                                # | || [B.2] FI_NA     ||
    if [ "$(id -u)" -eq 0 ]; then                                                                                     # | || [B.2] IF_RT     ||
        local de="DEBIAN_FRONTEND=noninteractive"                                                                     # | || [B.2] RT_ENV    ||
        env "$de" apt-get update -qq                                                                                  # | || [B.2] RT_UPD    ||
        env "$de" apt-get install -y --no-install-recommends "${unique_pkgs[@]}"                                      # | || [B.2] RT_INS    ||
    elif shell_has_cmd sudo && sudo -n true 2>/dev/null; then                                                         # | || [B.2] IF_SD     ||
        local de="DEBIAN_FRONTEND=noninteractive"                                                                     # | || [B.2] SD_ENV    ||
        sudo env "$de" apt-get update -qq                                                                             # | || [B.2] SD_UPD    ||
        sudo env "$de" apt-get install -y --no-install-recommends "${unique_pkgs[@]}"                                 # | || [B.2] SD_INS    ||
    else                                                                                                              # | || [B.2] EL_NP     ||
        printf '[agy_cloud_setup] WARN: missing (%s); apt needs sudo\n' "${unique_pkgs[*]}"                           # | || [B.2] W_NPRV    ||
    fi                                                                                                                # | || [B.2] FI_PRV    ||
}                                                                                                                     # | || [B.2] FN_APTE   ||
# DOC: ensure_go_toolchain verifies Go >= 1.26 or installs user-local Go under ~/.local/go.                           # | || [B.2] DOC_GO1   ||
#   Parameters: none (checks GO_MIN_MINOR and GO_TARGET_VER).                                                         # | || [B.2] DOC_GO2   ||
#   Returns / Exit Codes: 0 always; skips download when Go already meets floor.                                       # | || [B.2] DOC_GO3   ||
#   Invariants: Zero host mutation when Go >= 1.26 is present on PATH.                                                # | || [B.2] DOC_GO4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] warns cleanly on offline fetch miss.                                   # | || [B.2] DOC_GO5   ||
ensure_go_toolchain() {                                                                                               # | || [B.2] FN_GO     ||
    local go_minor=0 go_arch="" url="" tgz=""                                                                         # | || [B.2] LOC_GO    ||
    if shell_has_cmd go; then                                                                                         # | || [B.2] CHK_GO    ||
        go_minor="$(go version | sed -n 's/.*go1\.\([0-9]*\).*/\1/p' || printf '0')"                                  # | || [B.2] PRS_GO    ||
        if [[ "$go_minor" =~ ^[0-9]+$ ]] && [ "$go_minor" -ge "$GO_MIN_MINOR" ]; then                                 # | || [B.2] OK_GO     ||
            printf '[agy_cloud_setup] go=%s (meets >= 1.%s)\n' "$(go version)" "$GO_MIN_MINOR"                        # | || [B.2] MSG_GO    ||
            return 0                                                                                                  # | || [B.2] RET_GO    ||
        fi                                                                                                            # | || [B.2] FI_GO     ||
    fi                                                                                                                # | || [B.2] END_CG    ||
    if ! shell_has_cmd curl || [ "$HOST_OS" != "Linux" ]; then                                                        # | || [B.2] NO_DL     ||
        printf '[agy_cloud_setup] WARN: Go >= 1.%s missing; tarball fetch off\n' "$GO_MIN_MINOR"                      # | || [B.2] W_NODL    ||
        return 0                                                                                                      # | || [B.2] RET_ND    ||
    fi                                                                                                                # | || [B.2] FI_ND     ||
    case "$HOST_ARCH" in                                                                                              # | || [B.2] ARCH_CS   ||
        x86_64) go_arch="amd64" ;;                                                                                    # | || [B.2] AR_X64    ||
        aarch64) go_arch="arm64" ;;                                                                                   # | || [B.2] AR_A64    ||
        *)                                                                                                            # | || [B.2] AR_OTH    ||
            printf '[agy_cloud_setup] WARN: unsupported arch %s for Go\n' "$HOST_ARCH"                                # | || [B.2] AR_MSG    ||
            return 0 ;;                                                                                               # | || [B.2] AR_RET    ||
    esac                                                                                                              # | || [B.2] ARCH_CE   ||
    url="https://go.dev/dl/go${GO_TARGET_VER}.linux-${go_arch}.tar.gz"                                                # | || [B.2] GO_URL    ||
    tgz="/tmp/omni_go_${GO_TARGET_VER}.tar.gz"                                                                        # | || [B.2] GO_TGZ    ||
    printf '[agy_cloud_setup] installing user-local Go %s (%s)...\n' "$GO_TARGET_VER" "$go_arch"                      # | || [B.2] DL_MSG    ||
    if curl -fsSL "$url" -o "$tgz"; then                                                                              # | || [B.2] DL_RUN    ||
        rm -rf "$HOME/.local/go" && mkdir -p "$HOME/.local"                                                           # | || [B.2] DL_MK     ||
        tar -C "$HOME/.local" -xzf "$tgz" && rm -f "$tgz"                                                             # | || [B.2] DL_UNT    ||
        export PATH="$HOME/.local/go/bin:$PATH"                                                                       # | || [B.2] DL_PTH    ||
        if [ -d /usr/local/bin ]; then                                                                                # | || [B.2] DL_ULB    ||
            if [ "$(id -u)" -eq 0 ]; then                                                                             # | || [B.2] DL_RT     ||
                ln -sf "$HOME/.local/go/bin/go" /usr/local/bin/go || true                                             # | || [B.2] DL_L1     ||
                ln -sf "$HOME/.local/go/bin/gofmt" /usr/local/bin/gofmt || true                                       # | || [B.2] DL_L2     ||
            elif shell_has_cmd sudo && sudo -n true 2>/dev/null; then                                                 # | || [B.2] DL_SD     ||
                sudo ln -sf "$HOME/.local/go/bin/go" /usr/local/bin/go || true                                        # | || [B.2] DL_SL1    ||
                sudo ln -sf "$HOME/.local/go/bin/gofmt" /usr/local/bin/gofmt || true                                  # | || [B.2] DL_SL2    ||
            fi                                                                                                        # | || [B.2] DL_RFE    ||
        fi                                                                                                            # | || [B.2] DL_UFE    ||
        printf '[agy_cloud_setup] installed go=%s\n' "$(go version)"                                                  # | || [B.2] DL_OK     ||
    else                                                                                                              # | || [B.2] DL_EL     ||
        rm -f "$tgz"                                                                                                  # | || [B.2] DL_CLN    ||
        printf '[agy_cloud_setup] WARN: failed to fetch %s\n' "$url"                                                  # | || [B.2] DL_WRN    ||
    fi                                                                                                                # | || [B.2] DL_FI     ||
}                                                                                                                     # | || [B.2] FN_GOE    ||
# DOC: ensure_rust_toolchain checks Rust 2024 >= 1.85 or bootstraps minimal rustup stable.                            # | || [B.2] DOC_RS1   ||
#   Parameters: none (checks RUSTC_MIN_MINOR).                                                                        # | || [B.2] DOC_RS2   ||
#   Returns / Exit Codes: 0 always; cleans temporary rustup installer cleanly.                                        # | || [B.2] DOC_RS3   ||
#   Invariants: Never mutates host rustc when Rust >= 1.85 is already installed.                                      # | || [B.2] DOC_RS4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] warns cleanly if rustup download fails.                                # | || [B.2] DOC_RS5   ||
ensure_rust_toolchain() {                                                                                             # | || [B.2] FN_RS     ||
    local rs_minor=0 rv="" rs_sh="/tmp/omni_rustup_init.sh"                                                           # | || [B.2] LOC_RS    ||
    if shell_has_cmd rustc && shell_has_cmd cargo; then                                                               # | || [B.2] CHK_RS    ||
        rv="$(rustc --version)"                                                                                       # | || [B.2] RV_GET    ||
        rs_minor="$(printf '%s' "$rv" | sed -n 's/.*rustc 1\.\([0-9]*\).*/\1/p' || printf '0')"                       # | || [B.2] PRS_RS    ||
        if [[ "$rs_minor" =~ ^[0-9]+$ ]] && [ "$rs_minor" -ge "$RUSTC_MIN_MINOR" ]; then                              # | || [B.2] OK_RS     ||
            printf '[agy_cloud_setup] rust=%s (meets 2024 >= 1.%s)\n' "$rv" "$RUSTC_MIN_MINOR"                        # | || [B.2] MSG_RS    ||
            return 0                                                                                                  # | || [B.2] RET_RS    ||
        fi                                                                                                            # | || [B.2] FI_RS     ||
    fi                                                                                                                # | || [B.2] END_CR    ||
    if shell_has_cmd curl; then                                                                                       # | || [B.2] DL_RS     ||
        printf '[agy_cloud_setup] installing minimal rustup stable (Rust 2024)...\n'                                  # | || [B.2] RS_MSG    ||
        if curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$rs_sh"; then                               # | || [B.2] RS_DL     ||
            if sh "$rs_sh" -y --profile minimal --no-modify-path; then                                                # | || [B.2] RS_RUN    ||
                rm -f "$rs_sh"                                                                                        # | || [B.2] RS_RM1    ||
                export PATH="$HOME/.cargo/bin:$PATH"                                                                  # | || [B.2] RS_PTH    ||
                printf '[agy_cloud_setup] installed rust=%s\n' "$(rustc --version)"                                   # | || [B.2] RS_OK     ||
            else                                                                                                      # | || [B.2] RS_EL     ||
                rm -f "$rs_sh"                                                                                        # | || [B.2] RS_RM2    ||
                printf '[agy_cloud_setup] WARN: rustup bootstrap failed; Rust skipped\n'                              # | || [B.2] RS_WRN    ||
            fi                                                                                                        # | || [B.2] RS_FI2    ||
        else                                                                                                          # | || [B.2] RS_DLF    ||
            rm -f "$rs_sh"                                                                                            # | || [B.2] RS_RM3    ||
            printf '[agy_cloud_setup] WARN: rustup download failed; Rust skipped\n'                                   # | || [B.2] RS_DW2    ||
        fi                                                                                                            # | || [B.2] RS_FI     ||
    fi                                                                                                                # | || [B.2] END_DL    ||
}                                                                                                                     # | || [B.2] FN_RSE    ||
# DOC: ensure_asciidoctor_and_sqlite_fts5 upgrades asciidoctor >= 2.0.26 and sqlite3 FTS5.                            # | || [B.2] DOC_AS1   ||
#   Parameters: none (checks ASCIIDOCTOR_MIN_VER and SQLITE_FTS5_OK).                                                 # | || [B.2] DOC_AS2   ||
#   Returns / Exit Codes: 0 always; builds user-local sqlite3 FTS5 when distro lacks FTS5.                            # | || [B.2] DOC_AS3   ||
#   Invariants: Zero host mutation when asciidoctor and sqlite3 FTS5 already pass.                                    # | || [B.2] DOC_AS4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] warns cleanly when offline lacks FTS5.                                 # | || [B.2] DOC_AS5   ||
ensure_asciidoctor_and_sqlite_fts5() {                                                                                # | || [B.2] FN_ADSQ   ||
    local av="0.0.0" min_ok=0                                                                                         # | || [B.2] AS_LOC    ||
    if shell_has_cmd asciidoctor; then                                                                                # | || [B.2] AS_CHK    ||
        av="$(asciidoctor --version 2>/dev/null | awk 'NR==1{print $2}' || printf '0.0.0')"                           # | || [B.2] AS_VER    ||
        local low_v                                                                                                   # | || [B.2] AS_LV     ||
        low_v="$(printf '%s\n%s\n' "$ASCIIDOCTOR_MIN_VER" "$av" | sort -V | head -n1)"                                # | || [B.2] AS_CMP    ||
        if [ "$low_v" = "$ASCIIDOCTOR_MIN_VER" ]; then min_ok=1; fi                                                   # | || [B.2] AS_OK1    ||
    fi                                                                                                                # | || [B.2] AS_EF     ||
    if [ "$min_ok" -eq 1 ]; then                                                                                      # | || [B.2] AS_PR     ||
        printf '[agy_cloud_setup] asciidoctor=%s (meets >= %s)\n' "$av" "$ASCIIDOCTOR_MIN_VER"                        # | || [B.2] AS_MSG    ||
    elif shell_has_cmd gem; then                                                                                      # | || [B.2] AS_GEM    ||
        printf '[agy_cloud_setup] upgrading asciidoctor >= %s via gem...\n' "$ASCIIDOCTOR_MIN_VER"                    # | || [B.2] AS_UPG    ||
        if [ "$(id -u)" -eq 0 ]; then                                                                                 # | || [B.2] AS_RT     ||
            gem install --no-document asciidoctor || true                                                             # | || [B.2] AS_RGI    ||
        elif shell_has_cmd sudo && sudo -n true 2>/dev/null; then                                                     # | || [B.2] AS_SD     ||
            sudo gem install --no-document asciidoctor || true                                                        # | || [B.2] AS_SGI    ||
        else                                                                                                          # | || [B.2] AS_US     ||
            mkdir -p "$HOME/.local/bin"                                                                               # | || [B.2] AS_MK     ||
            local g_a=(--user-install --bindir "$HOME/.local/bin" --no-document asciidoctor)                          # | || [B.2] AS_UG0    ||
            gem install "${g_a[@]}" || true                                                                           # | || [B.2] AS_UGI    ||
            export PATH="$HOME/.local/bin:$PATH"                                                                      # | || [B.2] AS_PTH    ||
        fi                                                                                                            # | || [B.2] AS_GE     ||
    else                                                                                                              # | || [B.2] AS_EL     ||
        printf '[agy_cloud_setup] WARN: asciidoctor >= %s missing; no gem\n' "$ASCIIDOCTOR_MIN_VER"                   # | || [B.2] AS_WRN    ||
    fi                                                                                                                # | || [B.2] AS_END    ||
    probe_sqlite_fts5                                                                                                 # | || [B.2] SQ_PRB    ||
    if [ "$SQLITE_FTS5_OK" -eq 1 ]; then                                                                              # | || [B.2] SQ_OK     ||
        printf '[agy_cloud_setup] sqlite3=%s (FTS5 enabled)\n' "$SQLITE_VER"                                          # | || [B.2] SQ_MSG    ||
        return 0                                                                                                      # | || [B.2] SQ_RET    ||
    fi                                                                                                                # | || [B.2] SQ_FI     ||
    if shell_has_cmd gcc && shell_has_cmd curl && shell_has_cmd unzip; then                                           # | || [B.2] SQ_BLD    ||
        local sz="/tmp/omni_sqlite.zip" sd="/tmp/omni_sqlite_src"                                                     # | || [B.2] SQ_LOC    ||
        local sy="$SQLITE_AMALG_YEAR" sv="$SQLITE_AMALG_VER"                                                          # | || [B.2] SQ_YVR    ||
        local su="https://www.sqlite.org/${sy}/sqlite-amalgamation-${sv}.zip"                                         # | || [B.2] SQ_URL    ||
        printf '[agy_cloud_setup] building user-local sqlite3 with FTS5 enabled...\n'                                 # | || [B.2] SQ_BMG    ||
        if curl -fsSL "$su" -o "$sz"; then                                                                            # | || [B.2] SQ_DL     ||
            rm -rf "$sd" && mkdir -p "$sd" "$HOME/.local/bin"                                                         # | || [B.2] SQ_MK     ||
            if unzip -qo "$sz" -d "$sd"; then                                                                         # | || [B.2] SQ_UZ     ||
                local ss="$sd/sqlite-amalgamation-${sv}"                                                              # | || [B.2] SQ_SD     ||
                local sf=(-DSQLITE_ENABLE_FTS5 -DSQLITE_ENABLE_JSON1 -DSQLITE_THREADSAFE=1)                           # | || [B.2] SQ_FLG    ||
                local out_sq="$HOME/.local/bin/sqlite3"                                                               # | || [B.2] SQ_OUT    ||
                local sl=(-lpthread -ldl -lm)                                                                         # | || [B.2] SQ_LIB    ||
                if gcc -O2 "${sf[@]}" "$ss/shell.c" "$ss/sqlite3.c" "${sl[@]}" -o "$out_sq"; then                     # | || [B.2] SQ_GCC    ||
                    export PATH="$HOME/.local/bin:$PATH"                                                              # | || [B.2] SQ_PTH    ||
                fi                                                                                                    # | || [B.2] SQ_GCE    ||
            fi                                                                                                        # | || [B.2] SQ_UZE    ||
            rm -rf "$sz" "$sd"                                                                                        # | || [B.2] SQ_CLN    ||
        fi                                                                                                            # | || [B.2] SQ_DLE    ||
        probe_sqlite_fts5                                                                                             # | || [B.2] SQ_RP     ||
    fi                                                                                                                # | || [B.2] SQ_BDE    ||
    if [ "$SQLITE_FTS5_OK" -ne 1 ]; then                                                                              # | || [B.2] SQ_WR     ||
        printf '[agy_cloud_setup] WARN: sqlite3 with FTS5 not ready (needed by open-source-era)\n'                    # | || [B.2] SQ_WMG    ||
    fi                                                                                                                # | || [B.2] SQ_WRE    ||
}                                                                                                                     # | || [B.2] FN_ASE    ||
# DOC: boot_bios_and_omni builds omni and release omnicheck when stale and runs BIOS boot.                            # | || [B.2] DOC_BT1   ||
#   Parameters: none (reads MODE, TARGET_DIR, T7_DIR, OMNI_DIR, BIOS_RUNNER).                                         # | || [B.2] DOC_BT2   ||
#   Returns / Exit Codes: 0 on build/boot pass; skips builds in non-calibrate modes.                                  # | || [B.2] DOC_BT3   ||
#   Invariants: Uses CARGO_TARGET_DIR=$TARGET_DIR; never mutates tracked source files.                                # | || [B.2] DOC_BT4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on Cargo/Go build failure.                                          # | || [B.2] DOC_BT5   ||
boot_bios_and_omni() {                                                                                                # | || [B.2] FN_BT     ||
    if [ "$MODE" = "calibrate" ]; then                                                                                # | || [B.2] IF_CAL    ||
        if shell_has_cmd go; then make -C "$OMNI_DIR" omni-bin; fi                                                    # | || [B.2] MK_OMN    ||
        local oc="$TARGET_DIR/release/omnicheck" oc_dir="$T7_DIR/validator/omnicheck"                                 # | || [B.2] OC_PTH    ||
        local need_oc=0 newer_oc=""                                                                                   # | || [B.2] OC_LOC    ||
        if [ ! -x "$oc" ]; then                                                                                       # | || [B.2] OC_EX     ||
            need_oc=1                                                                                                 # | || [B.2] OC_N1     ||
        else                                                                                                          # | || [B.2] OC_EL     ||
            local f_src="$oc_dir/src" f_cg="$oc_dir/Cargo.toml" f_br="$oc_dir/build.rs"                               # | || [B.2] OC_FDS    ||
            newer_oc="$(find "$f_src" "$f_cg" "$f_br" -newer "$oc" 2>/dev/null || true)"                              # | || [B.2] OC_FN     ||
            if [ -n "$newer_oc" ]; then need_oc=1; fi                                                                 # | || [B.2] OC_N2     ||
        fi                                                                                                            # | || [B.2] OC_FE     ||
        if [ "$need_oc" -eq 1 ] && shell_has_cmd cargo; then                                                          # | || [B.2] CHK_OC    ||
            if shell_has_cmd go; then                                                                                 # | || [B.2] OC_GO     ||
                make -C "$OMNI_DIR" build-t7                                                                          # | || [B.2] MK_OC     ||
            else                                                                                                      # | || [B.2] OC_CG     ||
                local mf="$oc_dir/Cargo.toml"                                                                         # | || [B.2] CG_MF     ||
                CARGO_TARGET_DIR="$TARGET_DIR" cargo build --manifest-path "$mf" --release --bins                     # | || [B.2] CG_OC     ||
            fi                                                                                                        # | || [B.2] OC_GE     ||
        fi                                                                                                            # | || [B.2] FI_OC     ||
        make -C "$OMNI_DIR" alias >/dev/null 2>&1 || true                                                             # | || [B.2] MK_ALS    ||
    fi                                                                                                                # | || [B.2] FI_CAL    ||
    if [ -x "$BIOS_RUNNER" ]; then bash "$BIOS_RUNNER" boot || true; fi                                               # | || [B.2] RUN_BT    ||
}                                                                                                                     # | || [B.2] FN_BTE    ||
# DOC: shell_run_status prints the chassis parity card and runs read-only BIOS status boot.                           # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) after printing parity card.                                            # | || [B.2] DOC_ST3   ||
#   Invariants: Non-mutating read-only status inspection safe for remote startup terminals.                           # | || [B.2] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] confirms healthy standby inspection.                                   # | || [B.2] DOC_ST5   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    MODE="status"                                                                                                     # | || [B.2] ST_MD     ||
    probe_chassis_hardware                                                                                            # | || [B.2] ST_PRB    ||
    calibrate_chassis_tier                                                                                            # | || [B.2] ST_CAL    ||
    print_chassis_parity_card                                                                                         # | || [B.2] ST_CRD    ||
    boot_bios_and_omni                                                                                                # | || [B.2] ST_BT     ||
    printf '[agy_cloud_setup] STATUS READY (TIER_%s | +1:PROCEED)\n' "$CHASSIS_TIER_NAME"                             # | || [B.2] ST_OK     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: shell_run_action parses CLI flags and dispatches calibrate, status, audit, or proof.                           # | || [B.2] DOC_AC1   ||
#   Parameters: $@ - CLI mode flags (`--calibrate`, `--status`, `--audit-only`, `--self-audit`).                      # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on clear, 1 on audit/build failure, 2 on bad option or halt.                              # | || [B.2] DOC_AC3   ||
#   Invariants: Closed `case` table; zero `eval` or arbitrary command execution.                                      # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] on unsupported option.                                       # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    MODE="calibrate"                                                                                                  # | || [B.2] ACT_D0    ||
    RUN_VERIFY=0                                                                                                      # | || [B.2] ACT_D1    ||
    local arg                                                                                                         # | || [B.2] ACT_LOC   ||
    for arg in "$@"; do                                                                                               # | || [B.2] ACT_LP    ||
        case "$arg" in                                                                                                # | || [B.2] ACT_CS    ||
            --calibrate) MODE="calibrate" ;;                                                                          # | || [B.2] OPT_CAL   ||
            --status) MODE="status" ;;                                                                                # | || [B.2] OPT_STA   ||
            --audit-only) MODE="audit" ;;                                                                             # | || [B.2] OPT_AUD   ||
            --self-audit) MODE="self-audit" ;;                                                                        # | || [B.2] OPT_SA    ||
            --verify) MODE="calibrate"; RUN_VERIFY=1 ;;                                                               # | || [B.2] OPT_VER   ||
            -h|--help)                                                                                                # | || [B.2] OPT_HLP   ||
                printf 'Usage: bash "<TRACK 7>/infra/scripts/agy_cloud_setup.sh" '                                    # | || [B.2] HLP_1     ||
                printf '[--calibrate|--status|--audit-only|--self-audit|--verify]\n'                                  # | || [B.2] HLP_2     ||
                return "$T4_EXIT_AWAIT" ;;                                                                            # | || [B.2] HLP_RET   ||
            *)                                                                                                        # | || [B.2] OPT_BAD   ||
                printf '[agy_cloud_setup] unknown option: %s\n' "$arg" >&2                                            # | || [B.2] BAD_MSG   ||
                return "$T4_EXIT_HALT" ;;                                                                             # | || [B.2] BAD_RET   ||
        esac                                                                                                          # | || [B.2] ACT_CE    ||
    done                                                                                                              # | || [B.2] ACT_END   ||
    case "$MODE" in                                                                                                   # | || [B.2] DSP_CS    ||
        self-audit)                                                                                                   # | || [B.2] DSP_SA    ||
            shell_proof_sheet                                                                                         # | || [B.2] SA_RUN    ||
            return $? ;;                                                                                              # | || [B.2] SA_RET    ||
        audit)                                                                                                        # | || [B.2] DSP_AUD   ||
            probe_chassis_hardware                                                                                    # | || [B.2] AU_PRB    ||
            calibrate_chassis_tier                                                                                    # | || [B.2] AU_CAL    ||
            print_chassis_parity_card                                                                                 # | || [B.2] AU_CRD    ||
            audit_remote_contract                                                                                     # | || [B.2] AU_RUN    ||
            return $? ;;                                                                                              # | || [B.2] AU_RET    ||
        status)                                                                                                       # | || [B.2] DSP_STA   ||
            shell_run_status                                                                                          # | || [B.2] ST_RUN    ||
            return $? ;;                                                                                              # | || [B.2] ST_RT2    ||
        calibrate)                                                                                                    # | || [B.2] DSP_CAL   ||
            probe_chassis_hardware                                                                                    # | || [B.2] CA_PR1    ||
            calibrate_chassis_tier                                                                                    # | || [B.2] CA_CL1    ||
            ensure_git_submodules                                                                                     # | || [B.2] CA_SUB    ||
            ensure_apt_toolchain                                                                                      # | || [B.2] CA_APT    ||
            ensure_asciidoctor_and_sqlite_fts5                                                                        # | || [B.2] CA_ADSQ   ||
            ensure_go_toolchain                                                                                       # | || [B.2] CA_GO     ||
            ensure_rust_toolchain                                                                                     # | || [B.2] CA_RS     ||
            boot_bios_and_omni                                                                                        # | || [B.2] CA_BT     ||
            probe_chassis_hardware                                                                                    # | || [B.2] CA_PR2    ||
            calibrate_chassis_tier                                                                                    # | || [B.2] CA_CL2    ||
            write_runtime_chassis_cards                                                                               # | || [B.2] CA_WR     ||
            print_chassis_parity_card                                                                                 # | || [B.2] CA_CRD    ||
            audit_remote_contract || return $?                                                                        # | || [B.2] CA_AUD    ||
            if [ "$RUN_VERIFY" -eq 1 ]; then                                                                          # | || [B.2] IF_VER    ||
                make -C "$OMNI_DIR" ctest                                                                             # | || [B.2] VR_CT     ||
                bash "$BIOS_RUNNER" audit                                                                             # | || [B.2] VR_AU     ||
            fi                                                                                                        # | || [B.2] FI_VER    ||
            printf '[agy_cloud_setup] READY (TIER_%s | +1:PROCEED)\n' "$CHASSIS_TIER_NAME"                            # | || [B.2] CA_OK1    ||
            printf '[agy_cloud_setup] env=%s\n' "$CHASSIS_ENV_OUT"                                                    # | || [B.2] CA_OK2    ||
            return "$T4_EXIT_PROCEED" ;;                                                                              # | || [B.2] CA_RET    ||
    esac                                                                                                              # | || [B.2] DSP_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Probes your real CPU and RAM, picks MIN/IDEAL/MAX, installs missing tools, and boots.   : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Separates pure silicon/cgroup probes from idempotent toolchain provisioning and   : || [B.3] INTERMED  ||
# ||   :   runtime chassis card emission so `--status` and `--audit-only` remain 100% non-mutating.                     : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   cgroup v2/v1 bounds, Track 0 slab parity, NASM + FTS5 + Go 1.26 + Rust 2024 alignment & T4 exits.            : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTRACT+ ||
# ||   : Operational cloud bootstrap functions sealed inside 143+1 cols; yielding baton to Block 4 Audit Bench.         : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cloud Setup Shell QA Bench | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A Shell Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Live non-mutating cloud bootstrap self-audit, contract check & Proof Sheet.     | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, Python lock & workspace.     | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` & `audit_remote_contract` 5-Block checks.     | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` synthesizing 1x verdict receipt.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin & Workspace Verification) | Z=0 ALWAYS_PASS ]-----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `SHELL_INTERFACE_REV == 5`, `SHELL_PYTHON_ALLOWED == false`, script dir & `OMNI_DIR`.       | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops immediately on misconfigured pins or broken repo root before touching host toolchains.         | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin & Workspace Root Guard (`shell_verify_pins`) ]------------------------------------------- | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins validates immutable Block 2 revision, Python lock & paths.                                   # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins and OMNI_DIR).                                                   # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $T4_EXIT_HALT (2) on invariant drift.                                        # | || [A.1] DOC_VP3   ||
#   Invariants: Non-mutating static guard executed before any host probe.                                             # | || [A.1] DOC_VP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on pin or repo-root corruption.                                         # | || [A.1] DOC_VP5   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$T4_EXIT_HALT"                                                        # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_PY     ||
    [ -d "$SHELL_SCRIPT_DIR" ] || return "$T4_EXIT_HALT"                                                              # | || [A.1] VP_DIR    ||
    [ -d "$OMNI_DIR" ] || return "$T4_EXIT_HALT"                                                                      # | || [A.1] VP_OM     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain & Contract Self-Audit) | Z=0 NEVER_FAIL ]--------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks required POSIX tools (`shell_self_audit`) and 5-Block remote files (`audit_remote_contract`). | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Gives CI and remote agents zero-mutation checks proving remote continuity config has zero drift.     | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Uses `local IFS=' '` over `SHELL_REQUIRED_BINS` and validates JSON/devcontainer via `jq`.            | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Toolchain Presence & 5-Block Remote Contract Audit (`shell_self_audit`, `audit_remote_contract`) ]-- | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` & `audit_remote_contract` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
# DOC: shell_self_audit verifies pins and confirms every required POSIX binary exists.                                # | || [A.2] DOC_SA1   ||
#   Parameters: none (iterates $SHELL_REQUIRED_BINS with space IFS).                                                  # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on clear, 1 on missing binary, 2 on pin drift.                                            # | || [A.2] DOC_SA3   ||
#   Invariants: Strictly non-mutating; writes diagnostics only to stderr.                                             # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] on missing tool; [E-LANG-0904 | Halt] on pin drift.                                 # | || [A.2] DOC_SA5   ||
shell_self_audit() {                                                                                                  # | || [A.2] FN_SA     ||
    shell_verify_pins || return "$T4_EXIT_HALT"                                                                       # | || [A.2] SA_VP     ||
    local tool IFS=' '                                                                                                # | || [A.2] SA_LOC    ||
    for tool in $SHELL_REQUIRED_BINS; do                                                                              # | || [A.2] SA_FOR    ||
        if ! shell_has_cmd "$tool"; then                                                                              # | || [A.2] SA_CHK    ||
            printf '[agy_cloud_setup] missing required binary: %s\n' "$tool" >&2                                      # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# DOC: audit_remote_contract verifies AGENTS.md, environment.json, devcontainer & Track 3.                            # | || [A.2] DOC_AR1   ||
#   Parameters: none (reads AGENTS_MD, ENV_JSON, DEVCONT_JSON, GITMODULES_F & SCRIPTURE_READY).                       # | || [A.2] DOC_AR2   ||
#   Returns / Exit Codes: 0 on full 5-Block parity, 1 on any contract failure.                                        # | || [A.2] DOC_AR3   ||
#   Invariants: Strictly read-only; strips `//` JSONC comments before invoking `jq`.                                  # | || [A.2] DOC_AR4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on missing key or Track 3 store.                                    # | || [A.2] DOC_AR5   ||
audit_remote_contract() {                                                                                             # | || [A.2] FN_ARC    ||
    local errs=0 q5="" qh=""                                                                                          # | || [A.2] AR_ERR0   ||
    if [ ! -r "$AGENTS_MD" ]; then                                                                                    # | || [A.2] CK_AMD    ||
        printf '[AUDIT-ERR] missing %s\n' "$AGENTS_MD" >&2                                                            # | || [A.2] ER_AMD    ||
        errs=$((errs + 1))                                                                                            # | || [A.2] IN_AMD    ||
    fi                                                                                                                # | || [A.2] FI_AMD    ||
    if [ ! -r "$ENV_JSON" ]; then                                                                                     # | || [A.2] CK_EJS    ||
        printf '[AUDIT-ERR] missing %s\n' "$ENV_JSON" >&2                                                             # | || [A.2] ER_EJS    ||
        errs=$((errs + 1))                                                                                            # | || [A.2] IN_EJS    ||
    fi                                                                                                                # | || [A.2] FI_EJS    ||
    if [ ! -r "$DEVCONT_JSON" ]; then                                                                                 # | || [A.2] CK_DVC    ||
        printf '[AUDIT-ERR] missing %s\n' "$DEVCONT_JSON" >&2                                                         # | || [A.2] ER_DVC    ||
        errs=$((errs + 1))                                                                                            # | || [A.2] IN_DVC    ||
    fi                                                                                                                # | || [A.2] FI_DVC    ||
    if [ ! -r "$GITMODULES_F" ]; then                                                                                 # | || [A.2] CK_GM     ||
        printf '[AUDIT-ERR] missing %s\n' "$GITMODULES_F" >&2                                                         # | || [A.2] ER_GM     ||
        errs=$((errs + 1))                                                                                            # | || [A.2] IN_GM     ||
    fi                                                                                                                # | || [A.2] FI_GM     ||
    if shell_has_cmd jq && [ -r "$ENV_JSON" ]; then                                                                   # | || [A.2] IF_JQ     ||
        q5=".install and .terminals and .block_1_metadata and .block_2_opening"                                       # | || [A.2] Q5_A      ||
        q5="$q5 and .block_3_body and .block_4_audit and .block_5_closing"                                            # | || [A.2] Q5_B      ||
        if ! jq -e "$q5" "$ENV_JSON" >/dev/null 2>&1; then                                                            # | || [A.2] JQ_5BK    ||
            printf '[AUDIT-ERR] %s missing install/terminals or 5-Block keys\n' "$ENV_JSON" >&2                       # | || [A.2] JQ_ERR    ||
            errs=$((errs + 1))                                                                                        # | || [A.2] JQ_INC    ||
        fi                                                                                                            # | || [A.2] FI_5BK    ||
        local qsm='.install | contains("git submodule update --init --recursive")'                                    # | || [A.2] QSM_E     ||
        if ! jq -e "$qsm" "$ENV_JSON" >/dev/null 2>&1; then                                                           # | || [A.2] JQ_SME    ||
            printf '[AUDIT-ERR] %s install missing recursive submodule init\n' "$ENV_JSON" >&2                        # | || [A.2] SME_ER    ||
            errs=$((errs + 1))                                                                                        # | || [A.2] SME_IN    ||
        fi                                                                                                            # | || [A.2] FI_SME    ||
        qh=".hostRequirements.cpus and .hostRequirements.memory"                                                      # | || [A.2] QH_SET    ||
        local qsd='.onCreateCommand | contains("git submodule update --init --recursive")'                            # | || [A.2] QSM_D     ||
        if [ -r "$DEVCONT_JSON" ]; then                                                                               # | || [A.2] IF_DVC    ||
            local dc_clean                                                                                            # | || [A.2] DC_LOC    ||
            dc_clean="$(sed '/^[[:space:]]*\/\//d' "$DEVCONT_JSON")"                                                  # | || [A.2] DC_SED    ||
            if ! printf '%s\n' "$dc_clean" | jq -e "$qh" >/dev/null 2>&1; then                                        # | || [A.2] JQ_HRQ    ||
                printf '[AUDIT-ERR] %s missing hostRequirements\n' "$DEVCONT_JSON" >&2                                # | || [A.2] HRQ_ER    ||
                errs=$((errs + 1))                                                                                    # | || [A.2] HRQ_IN    ||
            fi                                                                                                        # | || [A.2] FI_HRQ    ||
            if ! printf '%s\n' "$dc_clean" | jq -e "$qsd" >/dev/null 2>&1; then                                       # | || [A.2] JQ_SMD    ||
                printf '[AUDIT-ERR] %s onCreateCommand missing submodule init\n' "$DEVCONT_JSON" >&2                  # | || [A.2] SMD_ER    ||
                errs=$((errs + 1))                                                                                    # | || [A.2] SMD_IN    ||
            fi                                                                                                        # | || [A.2] FI_SMD    ||
        fi                                                                                                            # | || [A.2] FI_DVC2   ||
    fi                                                                                                                # | || [A.2] FI_JQ     ||
    local parity_sh="$REPO_ROOT/.devcontainer/setup_workstation_parity.sh"                                            # | || [A.2] PAR_SH    ||
    if [ -e "$parity_sh" ] && [ ! -x "$parity_sh" ]; then                                                             # | || [A.2] PAR_CK    ||
        printf '[AUDIT-ERR] %s is not executable\n' "$parity_sh" >&2                                                  # | || [A.2] PAR_ER    ||
        errs=$((errs + 1))                                                                                            # | || [A.2] PAR_IN    ||
    fi                                                                                                                # | || [A.2] PAR_FI    ||
    if [ "$SCRIPTURE_READY" -ne 1 ]; then                                                                             # | || [A.2] CK_SCR    ||
        printf '[AUDIT-ERR] missing Track 3 bedrock/scripture store\n' >&2                                            # | || [A.2] ER_SCR    ||
        errs=$((errs + 1))                                                                                            # | || [A.2] IN_SCR    ||
    fi                                                                                                                # | || [A.2] FI_SCR    ||
    if [ "$errs" -ne 0 ]; then                                                                                        # | || [A.2] IF_ER     ||
        printf '[agy_cloud_setup] AUDIT FAILED (errors=%s) VERDICT: -1:ROLLBACK\n' "$errs" >&2                        # | || [A.2] AUD_FL    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [A.2] RET_FL    ||
    fi                                                                                                                # | || [A.2] FI_ER     ||
    printf '[agy_cloud_setup] AUDIT OK (5-Block env.json + AGENTS.md + devcontainer'                                  # | || [A.2] AUD_OK1   ||
    printf ' + TIER_%s) +1:PROCEED\n' "$CHASSIS_TIER_NAME"                                                            # | || [A.2] AUD_OK2   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] RET_OK    ||
}                                                                                                                     # | || [A.2] FN_ARCE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every cloud bootstrap exit failure directly to the chamber owning the fix (`O1..B2`, `A2`).     | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and Block 5 `C.2` exit mapping.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=pin_or_omni_miss  | res=R20 | restore=check O.3 paths   | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=contract_or_bin   | res=R10 | restore=fix env.json/bins | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/pipe | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly before Block 5 dispatches calibration.        | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Runs `shell_emerge_check()` with zero filesystem writes and returns `0` or `T4_EXIT_ROLLBACK`.       | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Read-Only Emergence Check (`shell_emerge_check`) ]------------------------------------- | || [A.4.1] EMERGE  ||
# || | - - [ Group A.4.1.a: `shell_emerge_check` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
# DOC: shell_emerge_check verifies non-empty host summary output without disk writes.                                 # | || [A.4] DOC_EM1   ||
#   Parameters: none.                                                                                                 # | || [A.4] DOC_EM2   ||
#   Returns / Exit Codes: 0 on non-empty summary, else $T4_EXIT_ROLLBACK (1).                                         # | || [A.4] DOC_EM3   ||
#   Invariants: Zero filesystem writes; tests Block 2 + Block 3 composition live.                                     # | || [A.4] DOC_EM4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on failed emergence proof.                                              # | || [A.4] DOC_EM5   ||
shell_emerge_check() {                                                                                                # | || [A.4] FN_EM     ||
    local summary                                                                                                     # | || [A.4] EM_LOC    ||
    summary="$(shell_probe_host_summary)"                                                                             # | || [A.4] EM_RUN    ||
    [ -n "$summary" ] || return "$T4_EXIT_ROLLBACK"                                                                   # | || [A.4] EM_CHK    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.4] EM_OK     ||
}                                                                                                                     # | || [A.4] FN_EME    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [MIN/REQ] [PROOF] Executable Shell Proof Sheet (`shell_proof_sheet`) | Z=0 PROOF_SHEET ]----------------+ || [MIN/REQ] A.5   ||
# || | DOC: WHAT - Runs `shell_self_audit` + `shell_emerge_check` once (`1x`) and emits deterministic Proof receipt.    | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Lets `omnicheck`, CI, and Block 5 `main` verify all 4 sections with one non-mutating call.           | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Emits `PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED` and returns `0`.       | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Valid & Sound Proof Sheet Emitter (`shell_proof_sheet`) ]------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: `shell_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
# DOC: shell_proof_sheet runs self-audit and emergence once (1x) and prints T4 receipt.                               # | || [A.5] DOC_PS1   ||
#   Parameters: none.                                                                                                 # | || [A.5] DOC_PS2   ||
#   Returns / Exit Codes: 0 on VALID+SOUND proof, else propagates audit/emerge code.                                  # | || [A.5] DOC_PS3   ||
#   Invariants: Single-pass read-only proof emitted ahead of Block 5 dispatch.                                        # | || [A.5] DOC_PS4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] on failed proof checks.                                      # | || [A.5] DOC_PS5   ||
shell_proof_sheet() {                                                                                                 # | || [A.5] FN_PS     ||
    shell_self_audit || return $?                                                                                     # | || [A.5] PS_SA     ||
    shell_emerge_check || return $?                                                                                   # | || [A.5] PS_EM     ||
    printf 'PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n'                                  # | || [A.5] PS_OUT    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Passing `--audit-only` or `--self-audit` checks workspace files safely with 0 writes.   : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet` and audits `.agents/environment.json` & `.devcontainer/` 5-Block contracts.       : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `shell_audit.script` bench enforcing 4-section proofs    : || [A.6] ENGINE    ||
# ||   :   and deterministic POSIX exit codes (`0`/`1`/`2`) ahead of Block 5 `main "$@"` commit dispatch.               : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=shell_audit.script | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | four_sections=true | proof_sheet=true | dar_table=true | no_leak=true     : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ non_destructive=true | audience=tri | schema_tier=standard | subsections=5 | groups=5         : || [A.6] CONTR_3   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | SCRIPT  | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=shell_closing.script | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-----+ || [MIN/REQ] C.0   ||
# || | - [class]   shell_closing.script : Cloud bootstrap readiness check, T4 exit projector, `main "$@"` & 3rd key.    | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether cloud bootstrap is cleared for live dispatch.    | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Prevents tool installation or calibration when required POSIX tools or repo pins have drifted.       | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Pure wrapper around Block 4 `shell_self_audit` returning `0` (`Proceed`) or non-zero failure.        | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Pre-Dispatch Readiness Gate (`shell_is_ready`) ]---------------------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: `shell_is_ready` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
# DOC: shell_is_ready gates Block 5 execution on Block 4 shell_self_audit clearance.                                  # | || [C.1] DOC_RD1   ||
#   Parameters: none.                                                                                                 # | || [C.1] DOC_RD2   ||
#   Returns / Exit Codes: 0 when ready, else propagates 1 (Rollback) or 2 (Halt).                                     # | || [C.1] DOC_RD3   ||
#   Invariants: Read-only readiness gate invoked by main before dispatch.                                             # | || [C.1] DOC_RD4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] blocks execution on failed audit.                                       # | || [C.1] DOC_RD5   ||
shell_is_ready() {                                                                                                    # | || [C.1] FN_RDY    ||
    shell_self_audit                                                                                                  # | || [C.1] RDY_SA    ||
}                                                                                                                     # | || [C.1] FN_RDYE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Quad-State Exit-Code Verdict Projector | Z=0 PROJECT ]----------------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Maps numeric POSIX exit codes (`0`, `1`, `2`) into canonical OmniCode T4 verdict tokens.             | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps shell script output logs aligned with Rust `omnicheck` and Go `omni` T4 status lines.          | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - `case "$1"` printing `+1:PROCEED`, `-1:ROLLBACK`, or `NULL:HALT` deterministically.                  | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: POSIX Exit-Code to T4 Verdict Mapper (`shell_project_verdict`) ]------------------------------------ | || [C.2.1] PROJ    ||
# || | - - [ Group C.2.1.a: `shell_project_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: shell_project_verdict maps POSIX exit codes (0/1/2) to canonical T4 labels.                                    # | || [C.2] DOC_PV1   ||
#   Parameters: $1 - numeric POSIX exit code (defaults to 2 when omitted).                                            # | || [C.2] DOC_PV2   ||
#   Returns / Exit Codes: prints `+1:PROCEED`, `-1:ROLLBACK`, or `NULL:HALT` (exit 0).                                # | || [C.2] DOC_PV3   ||
#   Invariants: Pure total case mapping aligned to Rust/Go T4 labels.                                                 # | || [C.2] DOC_PV4   ||
#   DAR: 1 -> [E-LANG-0902 | Rollback]; 2/* -> [E-LANG-0904 | Halt].                                                  # | || [C.2] DOC_PV5   ||
shell_project_verdict() {                                                                                             # | || [C.2] FN_PV     ||
    case "${1:-2}" in                                                                                                 # | || [C.2] PV_CS     ||
        0) printf '+1:PROCEED\n' ;;                                                                                   # | || [C.2] PV_0      ||
        1) printf '-1:ROLLBACK\n' ;;                                                                                  # | || [C.2] PV_1      ||
        *) printf 'NULL:HALT\n' ;;                                                                                    # | || [C.2] PV_2      ||
    esac                                                                                                              # | || [C.2] PV_CE     ||
}                                                                                                                     # | || [C.2] FN_PVE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Baton Seal & Proof Card Reconciliation | Z=0 RECORD ]--------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Declares `SHELL_SCRIPT_SEALED=1` and binds Block 3 functions + Block 4 `shell_proof_sheet`.          | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Gives sourcing test harnesses an O(1) readiness symbol matching Rust/Go `*_SEALED` constants.        | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer baton alongside explicit `PROOF_CARD` reconciliation banner.                        | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Earned Baton Constant & Proof Card Binding ]-------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: `SHELL_SCRIPT_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
readonly SHELL_SCRIPT_SEALED=1                                                                                        # | || [C.3] SEALED    ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=CLOUD_CHASSIS_BOOTSTRAP_OK    | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, forwards CLI flags, and stays safe when sourced.        | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows test harnesses and CI to `source` functions without triggering automatic provisioning.        | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of cloud bootstrap flag dispatch.                                # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - caller CLI flags (defaults to $SHELL_DEFAULT_MODE when empty).                                   # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: 0 (Proceed/Await), 1 (Rollback), or 2 (Halt).                                               # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe; invoked directly only when BASH_SOURCE[0] == $0.                                         # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.4] DOC_MN5   ||
main() {                                                                                                              # | || [C.4] FN_MN     ||
    shell_is_ready || return $?                                                                                       # | || [C.4] MN_RDY    ||
    if [ "$#" -eq 0 ]; then                                                                                           # | || [C.4] MN_IF     ||
        shell_run_action "$SHELL_DEFAULT_MODE"                                                                        # | || [C.4] MN_DEF    ||
    else                                                                                                              # | || [C.4] MN_EL     ||
        shell_run_action "$@"                                                                                         # | || [C.4] MN_ACT    ||
    fi                                                                                                                # | || [C.4] MN_FI     ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    main "$@"                                                                                                         # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Checks safety first, calibrates your cloud or local box cleanly, and prints status.     : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so tests can source probes       : || [C.5] INTERMED  ||
# ||   :   without side effects while direct invocations pass through `shell_is_ready` -> `shell_run_action`.           : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Chassis calibrated, 4-Lang+NASM+FTS5 ready & 5-Block contract verified (0). : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Mode B sandbox active or resting at `--status`/`--help` with 0 writes (0).  : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing tool or 5-Block remote contract failure rejected cleanly (`exit 1`).: || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken repo root, or unknown CLI flag halts closed (`exit 2`).   : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Matthew 6:32 (open:WEB) [C95.237[+++0-]]                                                  : || [C.5] 3RD_KEY   ||
# ||   :   "For the Gentiles seek after all these things, for your heavenly Father knows that you need all these..."    : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
