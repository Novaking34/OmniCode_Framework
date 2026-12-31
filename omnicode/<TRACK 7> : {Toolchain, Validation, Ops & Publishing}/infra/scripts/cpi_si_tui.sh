#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | CPI-SI Antigravity TUI Workbench        | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional shell/runner drawer.         | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> Ghostty + Zellij + agy + 3-rung Airlock & Open-Era launcher.     | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Script Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          <TRACK 7>/infra/scripts/cpi_si_tui.sh                                                             | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.track7.infra.scripts.cpi_si_tui                                                          | || [M.2] ID        ||
# || | @group         track7.infra.scripts                                                                              | || [M.2] GROUP     ||
# || | @layer         Track 7 Layer 3 (Rank 3) - Antigravity & Open-Source-Era TUI Terminal Workbench Launcher          | || [M.2] LAYER     ||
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
# || | @system        CPI-SI Antigravity & Open-Source-Era TUI Terminal Workbench (Ghostty + Zellij + Airlock)          | || [M.4] SYSTEM    ||
# || | @role          Probe TUI Stack Health & Dispatch Zellij, Ghostty, Sandbox Remote, Airlock & Open-Era Lanes       | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | zero-eval | strict `set -euo pipefail` | 7-bit ASCII | || [M.5] PROFILE   ||
# || | @scale         O(1) status/self-audit & direct exec delegation to Zellij, Ghostty, Airlock & Open-Era runners    | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/self-audit | IDEAL=launch/airlock | MAX=ghostty_or_era_workbench      | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true bare_line1_shebang:true                          | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: CLI flags | uses: zellij, ghostty, agy, airlock_pickup, open-era tui | out: status / exec     | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero `eval` or arbitrary exec.   | || [M.6] INVAR 2   ||
# || |                3. Closed `case` version dispatch; delegates Track 7 airlock & Open-Era runners cleanly.          | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Isaiah 21:5                                                                                     : || [Z:-1] KJV (0)  ||
# ||   :   "Prepare the table, watch in the watchtower, eat, drink: arise, ye princes..." [C74.58[-+-00]]               : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web 2 Chronicles 34:16                                                                              : || [Z:-1] WEB (+1) ||
# ||   :   "All that was committed to your servants, they are doing." [C49.44[-00++]]                                   : || [Z:-1] LIGHT    ||
# ||   : @principle     An orderly terminal watchtower reports every tool honestly and dispatches lanes without drift   : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:6b48b9f7c90cf56bfc70f5e3:1356aa81ae419045a6907f96ab69d0c704599a59677252b4       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Checks your terminal tools (Ghostty, Zellij, agy, Airlock) and launches your full     : || [M.8] HUMAN     ||
# ||   :     workbench or offline Open-Source-Era desk with one predictable command.                                    : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Replaces dynamic `eval` probing with a closed `case` dispatcher and routes      : || [M.8] INTERMED  ||
# ||   :     Airlock tunnel, pickup, Google OAuth, and Open-Era TUI launches through canonical Track 7 paths.           : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Rank 3 `shell_metadata.script` (`wx_safe=false`)     : || [M.8] ENGINE    ||
# ||   :     swept by `omnicheck shell -v` (`0` err, `0` warn) & invoked via `make tui-status` / `omni tui status`.     : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-Python contract & V2 witness locked; yielding Static X to Block 2.     : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CPI-SI TUI Workbench Intake       | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Shell Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : Antigravity + Open-Source-Era TUI workbench status probe & launcher intake.    | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & user tool `PATH`.     | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX tools and locks `SHELL_PYTHON_ALLOWED=false`.        | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, Track 7 sibling runners, Zellij/Ghostty paths & session name.   | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & Host Tool PATH | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C` & prepends local/Go/Antigravity PATH.  | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures Ghostty/Zellij shells find `agy`, `zellij`, `cloudflared` and Track 7 tools cleanly.         | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving Track 7 paths or probing installed tools.        | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Locale & Deterministic Host PATH ]----------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & Deterministic PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
_tui_bins=("$HOME/.local/bin" "$HOME/.local/go/bin" "$HOME/go/bin" "$HOME/.gemini/antigravity/bin")                   # | || [O.1] BIN_ARR   ||
for _p in "${_tui_bins[@]}"; do                                                                                       # | || [O.1] PATH_LP   ||
    if [ -d "$_p" ] && [[ ":$PATH:" != *":$_p:"* ]]; then                                                             # | || [O.1] PATH_CHK  ||
        export PATH="$_p:$PATH"                                                                                       # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks required baseline POSIX tools (`awk grep sed uname`) and forbids durable Python or `eval`.     | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves OmniCode's Four-Language Line and eliminates dynamic `eval` command injection risk.        | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before probing or launching.   | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Required Binary Policy Flags ]-------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed uname"                                                                     # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Workspace & Terminal Config Pins | Z=0 PINS ]-----------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, Track 7 pickup script, BIOS Airlock runner, Open-Era TUI, Zellij KDL & Ghostty config.  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps all TUI and 3-rung continuity lanes routed through canonical Track 7 paths without drift.      | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Derives `REPO_ROOT` (`../../../..`) and `T7_DIR` once via quoted `cd`/`dirname`/`pwd`.               | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Terminal Configs ]------------------------------------------ | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path & Session Anchors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.3] SCR_DIR   ||
readonly REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/../../../.." && pwd)"                                                     # | || [O.3] REPO_RT   ||
readonly T7_REL="<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                               # | || [O.3] T7_REL    ||
readonly T7_DIR="$REPO_ROOT/omnicode/$T7_REL"                                                                         # | || [O.3] T7_DIR    ||
readonly TUI_SELF_SH="$T7_DIR/infra/scripts/cpi_si_tui.sh"                                                            # | || [O.3] TUI_SH    ||
readonly PICKUP_SH="$T7_DIR/infra/scripts/cpi_si_airlock_pickup.sh"                                                   # | || [O.3] PCK_SH    ||
readonly AIRLOCK_RUNNER="$REPO_ROOT/omnicode/.agents/tools/cpi-si/runners/run.sh"                                     # | || [O.3] AIR_RUN   ||
readonly AGENTS_DIR="$REPO_ROOT/omnicode/.agents"                                                                     # | || [O.3] AGT_DIR   ||
readonly ERA_TUI_SH="$REPO_ROOT/omnicode/.[open-source-era]/runners/tui.sh"                                           # | || [O.3] ERA_SH    ||
readonly ZELLIJ_LAYOUT="$HOME/.config/zellij/layouts/cpisi-agy.kdl"                                                   # | || [O.3] ZLJ_KDL   ||
readonly GHOSTTY_CFG="$HOME/.config/ghostty/config"                                                                   # | || [O.3] GHT_CFG   ||
readonly SESSION_NAME="cpisi-agy"                                                                                     # | || [O.3] SES_NM    ||
readonly SHELL_DEFAULT_MODE="--status"                                                                                # | || [O.3] DEF_MODE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives Makefiles, `omni tui`, and operators one uniform exit taxonomy across every terminal lane.     | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer exit codes consumed by Block 3 actions, Block 4 proofs & Block 5 closing gate.      | || [O.4] DOC_HOW   ||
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
# ||   : For Everyday Builders: Locks safe paths and terminal configs up front before probing tools or opening panes.   : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Separates `set -euo pipefail`, Track 7 sibling paths, Zellij/Ghostty configs,     : || [O.5] INTERMED  ||
# ||   :   and T4 exits cleanly in Block 2 so Block 3 status probes and launchers stay zero-eval and source-safe.       : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell intake axioms under `shell_opening.script` (`wx_safe=false: || [O.5] ENGINE    ||
# ||   :   strict_mode=euo_pipefail`) verified 1:1 by `auditors/framework/opening` across local and remote shells.      : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | wx_safe=false | python=false | strict_mode=euo_pipefail           : || [O.6] PROMISE   ||
# ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                               : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict shell latch, tool airlock, paths & T4 exits locked ahead of Block 3 functions.   : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Eval TUI Status & Lane Dispatcher      | [Z:+1] BODY   || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Status & Lane Launchers | [B.3] Tri-Aud WHY & Contract       || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Zero-eval tool probes (`B.1`) + bounded TUI/Airlock/Open-Era dispatch (`B.2`).    | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `shell_probe_host_summary`, `probe_tool_ver`.  | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `shell_run_status`, `launch_*` & `shell_run_action` table.      | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Zero-Eval Tool Version & Host Summary Probes | Z=0 PROBES ]--------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Probes PATH commands, formats read-only tool versions via closed `case`, and prints usage help.      | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Eliminates dynamic `eval` completely while keeping `--status` and `--self-audit` side-effect-free.   | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses direct argv invocation inside closed `probe_tool_version` and `<= 100`-col POSIX primitives.    | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Zero-Eval Version & Usage Helpers ]------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `shell_probe_host_summary`, `probe_tool_version` & Usage ] - - - - - - -   | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX or TUI binary exists on PATH cleanly.                                     # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required POSIX bin is absent.                                  # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host and workspace summary.                               # | || [B.1] DOC_HS1   ||
#   Parameters: none (reads readonly SHELL_INTERFACE_REV and REPO_ROOT).                                              # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or environment.                                       # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name                                                                                                     # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    local sfmt='rev=%s os=%s session=%s repo=%s\n'                                                                    # | || [B.1] HS_FMT    ||
    printf "$sfmt" "$SHELL_INTERFACE_REV" "$os_name" "$SESSION_NAME" "$REPO_ROOT"                                     # | || [B.1] HS_OUT    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# DOC: probe_tool_version prints a single tool version line without using eval.                                       # | || [B.1] DOC_PV1   ||
#   Parameters: $1 - display label; $2 - executable binary name in closed case table.                                 # | || [B.1] DOC_PV2   ||
#   Returns / Exit Codes: 0 always; prints `[READY]` or `[MISSING]` status line.                                      # | || [B.1] DOC_PV3   ||
#   Invariants: Strictly zero `eval`; dispatches direct argv commands per tool name.                                  # | || [B.1] DOC_PV4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] flags optional missing TUI utilities.                                  # | || [B.1] DOC_PV5   ||
probe_tool_version() {                                                                                                # | || [B.1] FN_PV     ||
    local label="$1" bin="$2" ver=""                                                                                  # | || [B.1] PV_LOC    ||
    if ! shell_has_cmd "$bin"; then                                                                                   # | || [B.1] PV_CHK    ||
        printf '  [MISSING] %-12s : not found on PATH\n' "$label"                                                     # | || [B.1] PV_MIS    ||
        return 0                                                                                                      # | || [B.1] PV_MRET   ||
    fi                                                                                                                # | || [B.1] PV_FI     ||
    case "$bin" in                                                                                                    # | || [B.1] PV_CS     ||
        tmux) ver="$(tmux -V 2>/dev/null | head -n 1 || true)" ;;                                                     # | || [B.1] PV_TMX    ||
        yazi) ver="$(yazi --version 2>/dev/null | awk 'NR<=2{printf "%s ", $0}' || true)" ;;                          # | || [B.1] PV_YZ     ||
        cpisi-airlock) ver="0-dep Go T4 Airlock + MCP" ;;                                                             # | || [B.1] PV_AIR    ||
        *) ver="$("$bin" --version 2>/dev/null | head -n 1 || true)" ;;                                               # | || [B.1] PV_DEF    ||
    esac                                                                                                              # | || [B.1] PV_CE     ||
    printf '  [READY]   %-12s : %s\n' "$label" "${ver:-installed}"                                                    # | || [B.1] PV_OUT    ||
}                                                                                                                     # | || [B.1] FN_PVE    ||
# DOC: print_usage prints the bounded CLI help summary for cpi_si_tui.sh.                                             # | || [B.1] DOC_US1   ||
#   Parameters: none.                                                                                                 # | || [B.1] DOC_US2   ||
#   Returns / Exit Codes: 0 always.                                                                                   # | || [B.1] DOC_US3   ||
#   Invariants: Pure stdout documentation; strictly <= 100 cols per line.                                             # | || [B.1] DOC_US4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] standby help output.                                                   # | || [B.1] DOC_US5   ||
print_usage() {                                                                                                       # | || [B.1] FN_US     ||
    printf 'Usage: bash "<TRACK 7>/infra/scripts/cpi_si_tui.sh" [OPTION]\n\n'                                         # | || [B.1] US_01     ||
    printf 'Options:\n'                                                                                               # | || [B.1] US_02     ||
    printf '  --status              Show TUI stack versions, layout & continuity lanes\n'                             # | || [B.1] US_03     ||
    printf '  --self-audit          Run Block 4 Proof Sheet non-destructively (0 writes)\n'                           # | || [B.1] US_04     ||
    printf '  --launch              Attach or create cpisi-agy Zellij TUI workbench\n'                                # | || [B.1] US_05     ||
    printf '  --ghostty             Open Ghostty terminal into cpisi-agy Zellij layout\n'                             # | || [B.1] US_06     ||
    printf '  --agy-sandbox-remote  Start guarded Lane 2 (agy --sandbox --remote-control)\n'                          # | || [B.1] US_07     ||
    printf '  --airlock-local       Start T4 Airlock HTTP/HUD/MCP on 127.0.0.1:8777\n'                                # | || [B.1] US_08     ||
    printf '  --airlock-lan         Start T4 Airlock on 0.0.0.0:8777 (FaithNet LAN)\n'                                # | || [B.1] US_09     ||
    printf '  --airlock-tunnel      Start Rung 2 outbound cloudflared tunnel -> :8777\n'                              # | || [B.1] US_10     ||
    printf '  --airlock-pickup      Run Rung 3 Drive Mobile_Inbox -> _PHONE_REVIEW/\n'                                # | || [B.1] US_11     ||
    printf '  --google-auth         Interactive host OAuth login for gdrive + gdocs\n'                                # | || [B.1] US_12     ||
    printf '  --google-auth-status  Show gcloud + standalone host gdrive/gdocs OAuth\n'                               # | || [B.1] US_13     ||
    printf '  --era                 Launch standalone Silas Open-Source-Era TUI\n'                                    # | || [B.1] US_14     ||
    printf '  --era-ghostty         Open Ghostty window into Open-Source-Era workbench\n'                             # | || [B.1] US_15     ||
    printf '  --era-web             Start :11435 router + OpenCode web server (:4096)\n'                              # | || [B.1] US_16     ||
    printf '  --era-status          Show Open-Source-Era router, Ollama & TUI status\n'                               # | || [B.1] US_17     ||
    printf '  -h, --help            Show this help message\n'                                                         # | || [B.1] US_18     ||
}                                                                                                                     # | || [B.1] FN_USE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> TUI Status Reporter & Bounded Lane Dispatcher | Z=0 WORKFLOW ]-------------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Reports TUI stack posture and dispatches Zellij, Ghostty, Airlock, OAuth & Open-Source-Era lanes.    | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Routes all continuity launchers cleanly through canonical Track 7 paths without shell `eval`.        | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Defines `shell_run_status`, bounded `exec` helpers, and closed `shell_run_action` `case` dispatch.   | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Status Probe & Bounded Lane Action Dispatcher ]----------------------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: `shell_run_status` & `shell_run_action` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: shell_run_status prints the complete TUI stack, config & 3-rung continuity status.                             # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) after read-only host probe.                                            # | || [B.2] DOC_ST3   ||
#   Invariants: Zero `eval`, zero disk mutations, zero secret emission.                                               # | || [B.2] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] flags missing optional TUI tools.                                      # | || [B.2] DOC_ST5   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    printf '=== CPI-SI Antigravity TUI Workbench Status ===\n'                                                        # | || [B.2] ST_01     ||
    printf 'Workspace : %s\n' "$REPO_ROOT"                                                                            # | || [B.2] ST_02     ||
    probe_tool_version "agy" "agy"                                                                                    # | || [B.2] ST_03     ||
    probe_tool_version "zellij" "zellij"                                                                              # | || [B.2] ST_04     ||
    probe_tool_version "ghostty" "ghostty"                                                                            # | || [B.2] ST_05     ||
    probe_tool_version "lazygit" "lazygit"                                                                            # | || [B.2] ST_06     ||
    probe_tool_version "yazi" "yazi"                                                                                  # | || [B.2] ST_07     ||
    probe_tool_version "tmux" "tmux"                                                                                  # | || [B.2] ST_08     ||
    probe_tool_version "btop" "btop"                                                                                  # | || [B.2] ST_09     ||
    probe_tool_version "cpisi-airlock" "cpisi-airlock"                                                                # | || [B.2] ST_10     ||
    probe_tool_version "cloudflared" "cloudflared"                                                                    # | || [B.2] ST_11     ||
    probe_tool_version "gemini-api" "gemini-api"                                                                      # | || [B.2] ST_12     ||
    printf '%s\n' '--- Configuration Anchors ---'                                                                     # | || [B.2] ST_13     ||
    if [ -f "$ZELLIJ_LAYOUT" ]; then                                                                                  # | || [B.2] ST_14     ||
        printf '  [READY]   Zellij KDL   : %s\n' "$ZELLIJ_LAYOUT"                                                     # | || [B.2] ST_15     ||
    else                                                                                                              # | || [B.2] ST_16     ||
        printf '  [MISSING] Zellij KDL   : %s\n' "$ZELLIJ_LAYOUT"                                                     # | || [B.2] ST_17     ||
    fi                                                                                                                # | || [B.2] ST_18     ||
    if [ -f "$GHOSTTY_CFG" ]; then                                                                                    # | || [B.2] ST_19     ||
        printf '  [READY]   Ghostty Cfg  : %s\n' "$GHOSTTY_CFG"                                                       # | || [B.2] ST_20     ||
    else                                                                                                              # | || [B.2] ST_21     ||
        printf '  [MISSING] Ghostty Cfg  : %s\n' "$GHOSTTY_CFG"                                                       # | || [B.2] ST_22     ||
    fi                                                                                                                # | || [B.2] ST_23     ||
    printf '%s\n' '--- Remote Control Daemon Posture (0:AWAIT Until Operator Activates) ---'                          # | || [B.2] ST_24     ||
    if shell_has_cmd agy; then                                                                                        # | || [B.2] ST_25     ||
        agy remote-control status 2>&1 | sed 's/^/  /' || true                                                        # | || [B.2] ST_26     ||
    fi                                                                                                                # | || [B.2] ST_27     ||
    printf '%s\n' '--- 3-Rung Light-IDE <-> Full-IDE Continuity & T4 Lanes ---'                                       # | || [B.2] ST_28     ||
    if shell_has_cmd systemctl; then                                                                                  # | || [B.2] ST_29     ||
        local p_st p_unit="cpisi-airlock-pickup.timer"                                                                # | || [B.2] ST_30     ||
        p_st="$(systemctl --user is-active "$p_unit" 2>/dev/null || printf 'inactive')"                               # | || [B.2] ST_31     ||
        printf '  Rung 3 Power-On Pickup Timer     : cpisi-airlock-pickup.timer (%s)\n' "$p_st"                       # | || [B.2] ST_32     ||
    fi                                                                                                                # | || [B.2] ST_33     ||
    printf '  Rung 1 (+1:CLEAR FaithNet LAN)   : make tui-status | omni tui --airlock-lan\n'                          # | || [B.2] ST_34     ||
    printf '  Rung 2 (0:CATCH Outbound Tunnel) : omni tui --airlock-tunnel (cloudflared)\n'                           # | || [B.2] ST_35     ||
    printf '  Rung 3 (0:AWAIT Drive Pickup)    : make airlock-pickup (-> _PHONE_REVIEW/)\n'                           # | || [B.2] ST_36     ||
    printf '  Lane 1 (0:AWAIT Docs-Only)       : agy-docs-remote\n'                                                   # | || [B.2] ST_37     ||
    printf '  Lane 2 (PROCEED:CATCH Sandbox)   : omni tui --agy-sandbox-remote\n'                                     # | || [B.2] ST_38     ||
    printf '  Lane 3 (CLEAR:AWAIT Cloud PRs)   : agy-remote + agy-bridge stage-review\n'                              # | || [B.2] ST_39     ||
    printf '  Local TUI Workbench              : omni tui --launch (or --ghostty)\n'                                  # | || [B.2] ST_40     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: require_tui_bin verifies an interactive launcher dependency exists before exec.                                # | || [B.2] DOC_RB1   ||
#   Parameters: $1 - binary name (zellij, ghostty, or agy).                                                           # | || [B.2] DOC_RB2   ||
#   Returns / Exit Codes: 0 when found, $T4_EXIT_ROLLBACK (1) when missing.                                           # | || [B.2] DOC_RB3   ||
#   Invariants: Writes clear diagnostic to stderr; zero side effects.                                                 # | || [B.2] DOC_RB4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on missing interactive dependency.                                  # | || [B.2] DOC_RB5   ||
require_tui_bin() {                                                                                                   # | || [B.2] FN_RB     ||
    if ! shell_has_cmd "$1"; then                                                                                     # | || [B.2] RB_CHK    ||
        printf '[TUI-ERR] %s is not installed on PATH\n' "$1" >&2                                                     # | || [B.2] RB_ERR    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] RB_RET    ||
    fi                                                                                                                # | || [B.2] RB_FI     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] RB_OK     ||
}                                                                                                                     # | || [B.2] FN_RBE    ||
# DOC: shell_run_action dispatches bounded TUI, Airlock, OAuth & Open-Source-Era options.                             # | || [B.2] DOC_AC1   ||
#   Parameters: $1 - CLI mode flag (defaults to $SHELL_DEFAULT_MODE).                                                 # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on clear/standby, 1 on missing tool, 2 on unknown option.                                 # | || [B.2] DOC_AC3   ||
#   Invariants: Closed `case` table; zero `eval`; quotes Track 7 paths cleanly.                                       # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] on invalid flag.                                             # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --status) shell_run_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --self-audit|--audit-only) shell_proof_sheet ;;                                                               # | || [B.2] ACT_SA    ||
        --launch)                                                                                                     # | || [B.2] ACT_LN0   ||
            require_tui_bin zellij || return $?                                                                       # | || [B.2] ACT_LN1   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_LN2   ||
            exec zellij --layout "$ZELLIJ_LAYOUT" attach --create "$SESSION_NAME" ;;                                  # | || [B.2] ACT_LN3   ||
        --ghostty)                                                                                                    # | || [B.2] ACT_GH0   ||
            require_tui_bin ghostty || return $?                                                                      # | || [B.2] ACT_GH1   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_GH2   ||
            exec ghostty -e bash "$TUI_SELF_SH" --launch ;;                                                           # | || [B.2] ACT_GH3   ||
        --agy-sandbox-remote)                                                                                         # | || [B.2] ACT_SB0   ||
            require_tui_bin agy || return $?                                                                          # | || [B.2] ACT_SB1   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_SB2   ||
            printf 'Launching Lane 2 (PROCEED:CATCH) guarded Antigravity Remote Control...\n'                         # | || [B.2] ACT_SB3   ||
            exec agy --sandbox --remote-control ;;                                                                    # | || [B.2] ACT_SB4   ||
        --airlock-local)                                                                                              # | || [B.2] ACT_AL0   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_AL1   ||
            printf 'Launching CPI-SI Phone <-> PC T4 Airlock on 127.0.0.1:8777...\n'                                  # | || [B.2] ACT_AL2   ||
            local al_a=(airlock --agents-dir "$AGENTS_DIR" --serve --bind 127.0.0.1:8777)                             # | || [B.2] ACT_AL3A  ||
            exec "$AIRLOCK_RUNNER" "${al_a[@]}" ;;                                                                    # | || [B.2] ACT_AL3B  ||
        --airlock-lan)                                                                                                # | || [B.2] ACT_AN0   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_AN1   ||
            printf 'Launching CPI-SI Phone <-> PC T4 Airlock on FaithNet LAN (0.0.0.0:8777)...\n'                     # | || [B.2] ACT_AN2   ||
            exec "$AIRLOCK_RUNNER" airlock --agents-dir "$AGENTS_DIR" --serve --lan ;;                                # | || [B.2] ACT_AN3   ||
        --airlock-tunnel) exec bash "$PICKUP_SH" --tunnel ;;                                                          # | || [B.2] ACT_TN    ||
        --airlock-pickup) exec bash "$PICKUP_SH" --pickup ;;                                                          # | || [B.2] ACT_PK    ||
        --google-auth) exec bash "$PICKUP_SH" --auth-google ;;                                                        # | || [B.2] ACT_GA    ||
        --google-auth-status) exec bash "$PICKUP_SH" --auth-status ;;                                                 # | || [B.2] ACT_GS    ||
        --era) exec bash "$ERA_TUI_SH" --launch ;;                                                                    # | || [B.2] ACT_E1    ||
        --era-ghostty) exec bash "$ERA_TUI_SH" --ghostty ;;                                                           # | || [B.2] ACT_E2    ||
        --era-web) exec bash "$ERA_TUI_SH" --web ;;                                                                   # | || [B.2] ACT_E3    ||
        --era-status) exec bash "$ERA_TUI_SH" --status ;;                                                             # | || [B.2] ACT_E4    ||
        -h|--help) print_usage; return "$T4_EXIT_AWAIT" ;;                                                            # | || [B.2] ACT_HP    ||
        *)                                                                                                            # | || [B.2] ACT_UN0   ||
            printf '[TUI-ERR] unknown option: %s\n' "$mode" >&2                                                       # | || [B.2] ACT_UN1   ||
            print_usage >&2                                                                                           # | || [B.2] ACT_UN2   ||
            return "$T4_EXIT_HALT" ;;                                                                                 # | || [B.2] ACT_UN3   ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Shows every terminal tool version cleanly and opens Ghostty/Zellij or Open-Era panes.   : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Replaces dynamic `eval` with a closed `case` probe (`probe_tool_version`) and     : || [B.3] INTERMED  ||
# ||   :   routes Airlock, OAuth, and Open-Era commands straight through canonical Track 7 & BIOS script paths.         : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   zero `eval`, direct `exec` delegation & T4 exit codes ready for Block 4 `shell_self_audit` & Block 5 `main`. : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTRACT+ ||
# ||   : Operational TUI workbench functions sealed inside 143+1 cols; yielding baton to Block 4 Audit Bench.           : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | TUI Workbench QA Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A Shell Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Live non-mutating TUI workbench self-audit, signal triad & Proof Sheet emitter. | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, Python lock & Track 7 dir.   | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirming required POSIX binaries on PATH.   | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` synthesizing 1x verdict receipt.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin & Workspace Verification) | Z=0 ALWAYS_PASS ]-----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `SHELL_INTERFACE_REV == 5`, `SHELL_PYTHON_ALLOWED == false`, script dir & `T7_DIR`.         | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops immediately on misconfigured pins or missing Track 7 root before dispatching terminal lanes.   | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin & Track 7 Directory Guard (`shell_verify_pins`) ]---------------------------------------- | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins validates immutable Block 2 revision, Python lock & Track 7 dir.                             # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins and T7_DIR).                                                     # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $T4_EXIT_HALT (2) on invariant drift.                                        # | || [A.1] DOC_VP3   ||
#   Invariants: Non-mutating static guard executed before any TUI probe or launch.                                    # | || [A.1] DOC_VP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on pin or Track 7 root corruption.                                      # | || [A.1] DOC_VP5   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$T4_EXIT_HALT"                                                        # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_PY     ||
    [ -d "$SHELL_SCRIPT_DIR" ] || return "$T4_EXIT_HALT"                                                              # | || [A.1] VP_DIR    ||
    [ -d "$T7_DIR" ] || return "$T4_EXIT_HALT"                                                                        # | || [A.1] VP_T7     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 NEVER_FAIL ]----------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks every binary listed in `SHELL_REQUIRED_BINS` is executable on `PATH` without mutating disk.   | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Catches missing POSIX tools early with explicit diagnostics before opening Zellij or Airlock lanes.  | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Temporarily binds `local IFS=' '` to iterate `SHELL_REQUIRED_BINS` via `shell_has_cmd`.              | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Missing-Tool Self-Audit (`shell_self_audit`) ]------------------------------------------ | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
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
            printf '[tui:audit] missing required binary: %s\n' "$tool" >&2                                            # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every TUI workbench exit failure directly to the chamber owning the fix (`O1..B2`, `A2`).       | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and Block 5 `C.2` exit mapping.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=pin_or_t7_drift   | res=R20 | restore=check O.3 paths   | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=missing_tui_bin   | res=R10 | restore=install zellij/sh | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/pipe | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly before Block 5 dispatches TUI sessions.       | || [A.4] DOC_WHY   ||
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
# || | DOC: WHY  - Lets `omnicheck`, `omni tui`, and Block 5 `main` verify all 4 sections without mutating disk.        | || [A.5] DOC_WHY   ||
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
# ||   : For Everyday Builders: Passing `--self-audit` checks TUI paths and tools safely with zero workspace edits.     : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet` with zero `eval`, turning launcher drift into exact `DAR_MAP` pointers.           : || [A.6] INTERMED+ ||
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
# || | - [class]   shell_closing.script : TUI workbench readiness check, T4 exit projector, `main "$@"` & 3rd witness.  | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether the TUI launcher is cleared for dispatch.        | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no terminal session or Airlock lane launches when POSIX tools or Track 7 paths drift.        | || [C.1] DOC_WHY   ||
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
# || | DOC: WHY  - Keeps TUI workbench output aligned with Rust `omnicheck` and Go `omni` T4 status conventions.        | || [C.2] DOC_WHY   ||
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
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=CPI_SI_TUI_WORKBENCH_SEALED   | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows verification harnesses to `source` probes cleanly without triggering interactive exec calls.  | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of bounded TUI workbench dispatch.                               # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - caller CLI arguments (defaults $1 to $SHELL_DEFAULT_MODE).                                       # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: 0 (Proceed/Await), 1 (Rollback), or 2 (Halt).                                               # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe; invoked directly only when BASH_SOURCE[0] == $0.                                         # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.4] DOC_MN5   ||
main() {                                                                                                              # | || [C.4] FN_MN     ||
    shell_is_ready || return $?                                                                                       # | || [C.4] MN_RDY    ||
    shell_run_action "${1:-$SHELL_DEFAULT_MODE}"                                                                      # | || [C.4] MN_ACT    ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    main "$@"                                                                                                         # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Checks safety first, reports TUI readiness, and opens your chosen workbench cleanly.    : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` and zero `eval`, routing every   : || [C.5] INTERMED  ||
# ||   :   Airlock, OAuth, Ghostty, and Open-Era launch through canonical Track 7 & BIOS script entrypoints.            : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : TUI status/proof passes or interactive lane execs cleanly (`exit 0`).       : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Script sourced or resting at `--status`/`--help` with zero disk writes (0). : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing zellij, ghostty, or agy rejected cleanly before exec (`exit 1`).    : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken Track 7 root, or unknown CLI flag halts closed (`exit 2`).: || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Isaiah 7:10 (open:WEB) [C73.57[-+-0-]]                                                    : || [C.5] 3RD_KEY   ||
# ||   :   "Yahweh spoke again to Ahaz, saying,"                                                                        : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
