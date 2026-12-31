#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Open-Source-Era Standalone TUI Launcher | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional workbench metadata drawer.   | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_metadata.script (standalone out-of-IDE OpenCode/Zellij/Ghostty/Web launcher).    | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Standalone TUI Script Lineage ([MIN/REQ]) ]----------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          omnicode/.[open-source-era]/runners/tui.sh                                                        | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.open_source_era.runners.tui                                                              | || [M.2] ID        ||
# || | @group         omnicode.open_source_era                                                                          | || [M.2] GROUP     ||
# || | @layer         Standalone Out-of-IDE Interactive Terminal Workbench (OpenCode TUI + Zellij + Ghostty + Web)      | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Executable Shell Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     shell_script | operational | zero_python | standalone_tui_workbench                               | || [M.2] KIND      ||
# || | @ontology      ACTIVE <executable> [ shell_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)            | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]------------------------------------------------ | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-29                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-29                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.4] OPEN      ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: Script Ownership & Maturity Posture ([MIN/REQ]) ]--------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Open-Source-Era Continuity Router & Out-of-IDE Silas Workbench (`omni-era`)              | || [M.4] SYSTEM    ||
# || | @role          Launch Zero-Electron Silas TUI/Web Workbench Over :11435 Router, Ollama & 3 Local MCP Servers     | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | zero-electron | 7-bit ASCII LF                       | || [M.5] PROFILE   ||
# || | @scale         O(1) health probe & single-command attach into Zellij `cpisi-era` or direct `opencode` TUI        | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=--status/--audit-only | IDEAL=--launch/--opencode | MAX=--ghostty/--web      | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true zero_electron:true bare_line1_shebang:true       | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: runners/run.sh, ide/cpisi-era.kdl | out: :11435 router, opencode TUI/serve, zellij/ghostty    | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols); lines 2..EOF stay exact 143+1 cols.      | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero hardcoded secrets/tokens.   | || [M.6] INVAR 2   ||
# || |                3. `--status` & `--audit-only`/`--self-audit` perform zero mutations and exit 0 cleanly.          | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Isaiah 21:8                                                                                     : || [Z:-1] KJV (0)  ||
# ||   :   "And he cried, A lion: My lord, I stand continually upon the watchtower in the daytime, and I am set in my   : || [Z:-1] KJV_TXT  ||
# ||   :   ward whole nights:" [C74.61[-+-+0]]                                                                          : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web Psalms 118:20                                                                                   : || [Z:-1] WEB (+1) ||
# ||   :   "This is the gate of Yahweh; the righteous will enter into it." [C65.98[0-0++]]                              : || [Z:-1] LIGHT    ||
# ||   : @principle     A vigilant terminal watchtower opens Silas's offline workbench cleanly outside any heavy IDE.   : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:8607c5c285116ca8d08aac96:d5ec9d16c82213956b0ec4719582c7c1110df57378776c11       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Opens a full interactive Silas Oren workspace right inside Ghostty or any terminal    : || [M.8] HUMAN     ||
# ||   :     with zero heavy Electron IDE overhead so almost all 16 GB RAM stays free for local AI models.              : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Automates `sync-bios`, loopback `:11435` router startup, Zellij `cpisi-era.kdl` : || [M.8] INTERMED  ||
# ||   :     layout attachment, direct `opencode` TUI, and `opencode serve --port 4096` local web server mode.          : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Implements `shell_*.script` (`zero_python=true`, `zero_electron=true`) : || [M.8] ENGINE    ||
# ||   :     verified by `omnicheck shell -v` and bridged into Track 7 `cpi_si_tui.sh` & `.vscode/settings.json`.       : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata.script | modules=10 | tags=24 | seal=V2 | wx_safe=false            : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=6 | groups=6              : || [M.9] CONTRACT+ ||
# ||   : Identity, standalone TUI launcher law, zero-Electron contract & V2 witness locked; yielding Static X.          : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Standalone TUI Workbench Intake   | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Paths/Ports | O.4 Exits | O.5 Model | O.6 Gate        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Standalone TUI Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : Out-of-IDE Silas TUI/Zellij/Ghostty/Web launcher (`runners/tui.sh`).           | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS`, `LC_ALL=C` & user-local tool `PATH`.       | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Enforces zero Python and verifies baseline POSIX utilities (`awk/grep/sed`). | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, `ERA_DIR`, `REPO_ROOT`, `:11435`, `:4096` & `cpisi-era.kdl`.    | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & Tool PATH | Z=0 THRESHOLD ]-------------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables `set -euo pipefail`, safe `IFS`, `LC_ALL=C`, and prepends `~/.opencode/bin` & `~/.local/bin`.| || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures standalone desktop launchers & Ghostty shells find `opencode`, `zellij`, and `go` cleanly.   | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving workspace paths or probing ports.                | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options & User-Local Tool PATH ]---------------------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & PATH Prep ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
for _bin_d in "${HOME}/.opencode/bin" "${HOME}/.local/bin" "${HOME}/.local/go/bin"; do                                # | || [O.1] PATH_LP   ||
    if [ -d "$_bin_d" ] && [[ ":$PATH:" != *":$_bin_d:"* ]]; then                                                     # | || [O.1] PATH_IF   ||
        export PATH="$_bin_d:$PATH"                                                                                   # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks allowed host utilities (`awk`, `grep`, `sed`) and forbids durable Python dependencies.         | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves OmniCode's Four-Language Line in the Sand across local and offline terminal launches.      | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `tui_self_audit` before execution.                | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Read-Only Safety Policy Flags ]------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed"                                                                           # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Workspace, Layout & Loopback Port Pins | Z=0 PINS ]-----------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, `ERA_DIR`, `REPO_ROOT`, `RUN_SH`, `ERA_LAYOUT`, loopback `:11435` & OpenCode `:4096`.   | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps all out-of-IDE launches deterministic regardless of working directory or terminal emulator.    | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Quoted `cd`/`dirname`/`pwd` (`bash 3.2+` safe) and `readonly` declarations in `O.3.1`.               | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Loopback Ports ]-------------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path, Session & Loopback Port Anchors ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"                                       # | || [O.3] SCR_DIR   ||
readonly ERA_DIR="$(cd -- "$SHELL_SCRIPT_DIR/.." && pwd)"                                                             # | || [O.3] ERA_DIR   ||
readonly REPO_ROOT="$(cd -- "$ERA_DIR/../.." && pwd)"                                                                 # | || [O.3] REPO_RT   ||
readonly RUN_SH="$SHELL_SCRIPT_DIR/run.sh"                                                                            # | || [O.3] RUN_SH    ||
readonly ERA_LAYOUT="$ERA_DIR/ide/cpisi-era.kdl"                                                                      # | || [O.3] LAYOUT    ||
readonly ERA_SESSION="cpisi-era"                                                                                      # | || [O.3] SESS_NM   ||
readonly ERA_ROUTER_URL="http://127.0.0.1:11435"                                                                      # | || [O.3] RTR_URL   ||
readonly ERA_WEB_PORT="4096"                                                                                          # | || [O.3] WEB_PRT   ||
readonly SHELL_DEFAULT_MODE="--status"                                                                                # | || [O.3] DEF_MODE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives terminals, `.vscode/tasks.json`, and `cpi_si_tui.sh` one deterministic exit taxonomy.          | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer exit codes consumed by Block 4 proofs and Block 5 closing dispatch gate.            | || [O.4] DOC_HOW   ||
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
# ||   : For Everyday Builders: Sets paths and loopback ports up front so one command opens Silas outside any IDE.      : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Binds `run.sh`, `ide/cpisi-era.kdl`, `:11435` router, and `:4096` OpenCode web    : || [O.5] INTERMED  ||
# ||   :   strictly on loopback with zero hardcoded `/home/` paths and full `--audit-only` / `--status` safety.         : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell intake axioms under `shell_opening.script` (`wx_safe=false: || [O.5] ENGINE    ||
# ||   :   strict_mode=euo_pipefail`) verified 1:1 by `omnicheck shell -v` across workstation terminals.                : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | wx_safe=false | python=false | strict_mode=euo_pipefail           : || [O.6] PROMISE   ||
# ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                               : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict shell latch, tool airlock, paths & T4 exits locked ahead of Block 3 functions.   : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Out-of-IDE TUI Probes & Launchers            | [Z:+1] BODY  || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Read-Only Probes | [B.2] Launchers | [B.3] Tri-Aud WHY & Contract                || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & TUI Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]--------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure probes (`B.1`) + standalone TUI/Ghostty/Web launchers (`B.2`); source-safe.  | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `tui_router_alive` & `tui_print_status`.       | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Launchers      : `tui_ensure_router`, `tui_launch_*` & `shell_run_action`.       | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host, Router, Ollama & Silicon Probes | Z=0 PROBES ]-----------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Inspects command availability, `:11435` router health, Ollama models, THP, zram & CPU governor.      | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps `--status` and `--self-audit` side-effect-free so operators see real silicon headroom cleanly. | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v`, loopback `curl -sf`, and `/sys`/`/proc` reads strictly <= 96 active cols.   | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Router & Silicon Status Probes ]---------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `tui_router_alive` & `tui_print_status` ] - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX command exists on PATH without executing it.                              # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required POSIX bin is absent.                                  # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: tui_router_alive probes whether the loopback :11435 continuity router responds.                                # | || [B.1] DOC_RA1   ||
#   Parameters: none (queries $ERA_ROUTER_URL/health with 1s max-time).                                               # | || [B.1] DOC_RA2   ||
#   Returns / Exit Codes: 0 when healthy, non-zero when offline or curl missing.                                      # | || [B.1] DOC_RA3   ||
#   Invariants: Strictly IPv4 loopback; zero external network egress.                                                 # | || [B.1] DOC_RA4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] signals router standby before launch.                                  # | || [B.1] DOC_RA5   ||
tui_router_alive() {                                                                                                  # | || [B.1] FN_RA     ||
    shell_has_cmd curl && curl -sf --max-time 1 "$ERA_ROUTER_URL/health" >/dev/null 2>&1                              # | || [B.1] RA_CURL   ||
}                                                                                                                     # | || [B.1] FN_RAE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host and layout summary.                                  # | || [B.1] DOC_HS1   ||
#   Parameters: none.                                                                                                 # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or environment.                                       # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name rev="$SHELL_INTERFACE_REV"                                                                          # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    printf 'rev=%s os=%s sess=%s era=%s\n' "$rev" "$os_name" "$ERA_SESSION" "$ERA_DIR"                                # | || [B.1] HS_OUT1   ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# DOC: tui_print_status renders read-only status for router, Ollama, TUI tools & silicon.                             # | || [B.1] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.1] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) cleanly with zero mutations.                                           # | || [B.1] DOC_ST3   ||
#   Invariants: Never writes state files or leaks secrets from .env.                                                  # | || [B.1] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] safe pre-launch workbench inspection.                                  # | || [B.1] DOC_ST5   ||
tui_print_status() {                                                                                                  # | || [B.1] FN_ST     ||
    local rtr="STANDBY" thp="unknown" epp="unknown"                                                                   # | || [B.1] ST_LOC    ||
    if tui_router_alive; then rtr="LIVE ($ERA_ROUTER_URL)"; fi                                                        # | || [B.1] ST_RTR    ||
    if [ -r /sys/kernel/mm/transparent_hugepage/enabled ]; then                                                       # | || [B.1] ST_THP0   ||
        thp="$(cat /sys/kernel/mm/transparent_hugepage/enabled 2>/dev/null || echo unknown)"                          # | || [B.1] ST_THP1   ||
    fi                                                                                                                # | || [B.1] ST_THP2   ||
    local epp_p="/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference"                                  # | || [B.1] ST_EP0    ||
    if [ -r "$epp_p" ]; then epp="$(cat "$epp_p" 2>/dev/null || echo unknown)"; fi                                    # | || [B.1] ST_EP1    ||
    printf '=== Silas Open-Source-Era Standalone TUI Workbench Status ===\n'                                          # | || [B.1] ST_H1     ||
    printf '  Router (:11435) : %s\n' "$rtr"                                                                          # | || [B.1] ST_H2     ||
    printf '  Layout (Zellij) : %s\n' "$ERA_LAYOUT"                                                                   # | || [B.1] ST_H3     ||
    printf '  Silicon Tuning  : THP=%s | CPU_EPP=%s\n' "$thp" "$epp"                                                  # | || [B.1] ST_H4     ||
    local bin                                                                                                         # | || [B.1] ST_B0     ||
    for bin in opencode zellij ghostty ollama lazygit btop; do                                                        # | || [B.1] ST_LP     ||
        if shell_has_cmd "$bin"; then                                                                                 # | || [B.1] ST_IF     ||
            printf '  [READY]   %-10s : %s\n' "$bin" "$(command -v "$bin")"                                           # | || [B.1] ST_OK     ||
        else                                                                                                          # | || [B.1] ST_EL     ||
            printf '  [MISSING] %-10s : not on PATH\n' "$bin"                                                         # | || [B.1] ST_MS     ||
        fi                                                                                                            # | || [B.1] ST_FI     ||
    done                                                                                                              # | || [B.1] ST_DN     ||
    printf '  Launch Modes    : --launch (Zellij) | --opencode | --ghostty | --web\n'                                 # | || [B.1] ST_MD     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.1] ST_RET    ||
}                                                                                                                     # | || [B.1] FN_STE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Router Bootstrap & Standalone TUI / Ghostty / Web Launchers | Z=0 LAUNCH ]-------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Syncs BIOS, ensures `:11435` router runs, and launches Zellij, OpenCode TUI, Ghostty, or Web UI.     | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Gives a full Claude/Antigravity-grade local workspace at < 80 MiB RAM with zero Electron overhead.   | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Closed `case` table invoking `$RUN_SH`, `opencode`, `zellij`, or `ghostty` with quoted paths.        | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Router Assurance & Out-of-IDE Launch Workflows ]---------------------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: `tui_ensure_router`, `tui_launch_*` & `shell_run_action` ] - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
# DOC: tui_ensure_router syncs BIOS and starts :11435 continuity router if not already live.                          # | || [B.2] DOC_ER1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ER2   ||
#   Returns / Exit Codes: 0 when synced and loopback router is responsive or launched.                                # | || [B.2] DOC_ER3   ||
#   Invariants: Writes router background log strictly inside $ERA_DIR/state/router.log.                               # | || [B.2] DOC_ER4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] if run.sh is missing.                                               # | || [B.2] DOC_ER5   ||
tui_ensure_router() {                                                                                                 # | || [B.2] FN_ER     ||
    bash "$RUN_SH" sync-bios >/dev/null 2>&1 || true                                                                  # | || [B.2] ER_SYNC   ||
    if tui_router_alive; then return 0; fi                                                                            # | || [B.2] ER_LIVE   ||
    mkdir -p "$ERA_DIR/state"                                                                                         # | || [B.2] ER_MK     ||
    nohup bash "$RUN_SH" serve >"$ERA_DIR/state/router.log" 2>&1 </dev/null &                                         # | || [B.2] ER_BG     ||
    local i                                                                                                           # | || [B.2] ER_I      ||
    for i in 1 2 3 4 5 6 7 8 9 10; do                                                                                 # | || [B.2] ER_LP     ||
        if tui_router_alive; then return 0; fi                                                                        # | || [B.2] ER_HIT    ||
        sleep 0.25                                                                                                    # | || [B.2] ER_SLP    ||
    done                                                                                                              # | || [B.2] ER_DN     ||
    return 0                                                                                                          # | || [B.2] ER_RET    ||
}                                                                                                                     # | || [B.2] FN_ERE    ||
# DOC: tui_launch_workbench opens Zellij cpisi-era layout or falls back to direct opencode.                           # | || [B.2] DOC_LW1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_LW2   ||
#   Returns / Exit Codes: replaces process via exec into zellij or opencode.                                          # | || [B.2] DOC_LW3   ||
#   Invariants: Runs from $REPO_ROOT so all 3 local MCP servers resolve workspace cleanly.                            # | || [B.2] DOC_LW4   ||
#   DAR: [E-LANG-0902 | Rollback] when neither zellij nor opencode exists on PATH.                                    # | || [B.2] DOC_LW5   ||
tui_launch_workbench() {                                                                                              # | || [B.2] FN_LW     ||
    tui_ensure_router                                                                                                 # | || [B.2] LW_RTR    ||
    cd "$REPO_ROOT"                                                                                                   # | || [B.2] LW_CD     ||
    if shell_has_cmd zellij && [ -f "$ERA_LAYOUT" ]; then                                                             # | || [B.2] LW_Z0     ||
        if zellij list-sessions 2>/dev/null | grep -q "^${ERA_SESSION}\b"; then                                       # | || [B.2] LW_Z1     ||
            exec zellij attach "$ERA_SESSION"                                                                         # | || [B.2] LW_Z2     ||
        fi                                                                                                            # | || [B.2] LW_Z3     ||
        exec zellij --new-session-with-layout "$ERA_LAYOUT" --session "$ERA_SESSION"                                  # | || [B.2] LW_Z4     ||
    fi                                                                                                                # | || [B.2] LW_ZE     ||
    if shell_has_cmd opencode; then exec opencode "$REPO_ROOT"; fi                                                    # | || [B.2] LW_OC     ||
    printf '[omni-era/tui.sh] install opencode or zellij to launch TUI\n' >&2                                         # | || [B.2] LW_ERR    ||
    return "$T4_EXIT_ROLLBACK"                                                                                        # | || [B.2] LW_RB     ||
}                                                                                                                     # | || [B.2] FN_LWE    ||
# DOC: shell_run_action dispatches status, audit, launch, opencode, ghostty, or web mode.                             # | || [B.2] DOC_AC1   ||
#   Parameters: $1 - CLI mode flag (defaults to --status).                                                            # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on clean pass, 1 on missing binary or unknown mode.                                       # | || [B.2] DOC_AC3   ||
#   Invariants: Closed case table; zero eval; zero Electron overhead.                                                 # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on unsupported mode or absent tool.                                 # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --status) tui_print_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --audit-only|--self-audit) shell_proof_sheet ;;                                                               # | || [B.2] ACT_AU    ||
        --launch) tui_launch_workbench ;;                                                                             # | || [B.2] ACT_LN    ||
        --opencode)                                                                                                   # | || [B.2] ACT_OC0   ||
            tui_ensure_router                                                                                         # | || [B.2] ACT_OC1   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_OC2   ||
            exec opencode "$REPO_ROOT" ;;                                                                             # | || [B.2] ACT_OC3   ||
        --ghostty)                                                                                                    # | || [B.2] ACT_GH0   ||
            shell_has_cmd ghostty || return "$T4_EXIT_ROLLBACK"                                                       # | || [B.2] ACT_GH1   ||
            exec ghostty -e bash "$SHELL_SCRIPT_DIR/tui.sh" --launch ;;                                               # | || [B.2] ACT_GH2   ||
        --web)                                                                                                        # | || [B.2] ACT_WB0   ||
            tui_ensure_router                                                                                         # | || [B.2] ACT_WB1   ||
            cd "$REPO_ROOT"                                                                                           # | || [B.2] ACT_WB2   ||
            exec opencode serve --port "$ERA_WEB_PORT" ;;                                                             # | || [B.2] ACT_WB3   ||
        *)                                                                                                            # | || [B.2] ACT_UN0   ||
            printf '[omni-era/tui.sh] unknown mode: %s\n' "$mode" >&2                                                 # | || [B.2] ACT_UN1   ||
            return "$T4_EXIT_ROLLBACK" ;;                                                                             # | || [B.2] ACT_UN2   ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Gives one clean command for terminal, Ghostty, or browser access outside heavy IDEs.    : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Separates read-only status/silicon probes from `:11435` startup and Zellij/TUI    : || [B.3] INTERMED  ||
# ||   :   execution so `--audit-only` and `--status` remain 100% side-effect-free.                                     : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`)      : || [B.3] ENGINE    ||
# ||   :   bridging `:11435` + `opencode` + `zellij` cleanly ahead of Block 4 audit & Block 5 `main "$@"`.              : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTRACT+ ||
# ||   : Out-of-IDE TUI workbench helpers sealed inside 143+1 cols; yielding baton to Block 4 Shell Audit Bench.        : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Standalone TUI QA Bench    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A TUI Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]---------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Non-mutating out-of-IDE TUI self-audit, signal triad & Proof Sheet emitter.     | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, run.sh & ERA_DIR.            | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirming POSIX bins & zero Python.          | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` synthesizing 1x verdict receipt.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin, Era Root & Runner Verification) | Z=0 ALWAYS_PASS ]----+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `SHELL_INTERFACE_REV == 5`, `SHELL_PYTHON_ALLOWED == false`, `-d "$ERA_DIR"` & `$RUN_SH`.   | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops fail-closed on broken workspace anchors before attempting to start `:11435` or Zellij.         | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin, Era Directory & Runner Guard (`shell_verify_pins`) ]------------------------------------ | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins validates immutable Block 2 revision, Python lock & Era paths.                               # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins).                                                                # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $T4_EXIT_HALT (2) on invariant drift.                                        # | || [A.1] DOC_VP3   ||
#   Invariants: Non-mutating static guard executed before any host probe.                                             # | || [A.1] DOC_VP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on pin or runner-anchor corruption.                                     # | || [A.1] DOC_VP5   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$T4_EXIT_HALT"                                                        # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_PY     ||
    [ -d "$ERA_DIR" ] && [ -f "$RUN_SH" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_DIR    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 NEVER_FAIL ]----------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks every binary listed in `SHELL_REQUIRED_BINS` is executable on `PATH` without mutating disk.   | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Catches missing POSIX tools early with an explicit error message instead of mid-launch crashes.      | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Iterates `SHELL_REQUIRED_BINS` via `shell_has_cmd` and returns `T4_EXIT_ROLLBACK` (`1`) if missing.  | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Missing-Tool Self-Audit (`shell_self_audit`) ]------------------------------------------ | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
# DOC: shell_self_audit verifies pins and confirms every required POSIX binary exists.                                # | || [A.2] DOC_SA1   ||
#   Parameters: none (iterates $SHELL_REQUIRED_BINS).                                                                 # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on clear, 1 on missing binary, 2 on pin drift.                                            # | || [A.2] DOC_SA3   ||
#   Invariants: Strictly non-mutating; writes diagnostics only to stderr.                                             # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] on missing tool; [E-LANG-0904 | Halt] on pin drift.                                 # | || [A.2] DOC_SA5   ||
shell_self_audit() {                                                                                                  # | || [A.2] FN_SA     ||
    shell_verify_pins || return "$T4_EXIT_HALT"                                                                       # | || [A.2] SA_VP     ||
    local tool                                                                                                        # | || [A.2] SA_LOC    ||
    local -a req_bins                                                                                                 # | || [A.2] SA_ARR    ||
    IFS=' ' read -r -a req_bins <<< "$SHELL_REQUIRED_BINS"                                                            # | || [A.2] SA_SPL    ||
    for tool in "${req_bins[@]}"; do                                                                                  # | || [A.2] SA_FOR    ||
        if ! shell_has_cmd "$tool"; then                                                                              # | || [A.2] SA_CHK    ||
            printf '[omni-era/tui.sh] missing required binary: %s\n' "$tool" >&2                                      # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every launcher exit failure directly to the chamber owning the fix (`O1`, `O3`, `B2`, `A2`).    | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and Block 5 `C.2` exit mapping.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) TUI DAR_MAP Table ]--------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=era_or_run_sh     | res=R20 | restore=check O.3 anchors | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=missing_posix_bin | res=R10 | restore=install POSIX bin | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/pipe | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly before Block 5 dispatches live work.          | || [A.4] DOC_WHY   ||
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
    printf '[omni-era/tui.sh] audit=PASS layout=%s (+1:PROCEED)\n' "$ERA_LAYOUT"                                      # | || [A.5] PS_PASS   ||
    printf 'PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n'                                  # | || [A.5] PS_OUT    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Passing `--audit-only` checks paths and tools safely without starting any services.     : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet`, pinpointing missing binaries or paths with exact `DAR_MAP` repair pointers.      : || [A.6] INTERMED+ ||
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
# || | - [class]   shell_closing.script : Live TUI readiness check, T4 exit projector, `main "$@"` & 3rd witness.       | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before launch.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether the launcher is cleared for live dispatch.       | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no terminal workbench starts when workspace anchors or POSIX utilities are broken.           | || [C.1] DOC_WHY   ||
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
# || | DOC: WHY  - Keeps terminal launcher exit status uniform with Rust `omnicheck` and Go `omni-era` T4 labels.       | || [C.2] DOC_WHY   ||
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
# || | DOC: WHAT - Declares `SHELL_SCRIPT_SEALED=1` and binds Block 3 launchers + Block 4 `shell_proof_sheet`.          | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Gives sourcing test harnesses an O(1) readiness symbol matching Rust/Go `*_SEALED` constants.        | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer baton alongside explicit `PROOF_CARD` reconciliation banner.                        | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Earned Baton Constant & Proof Card Binding ]-------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: `SHELL_SCRIPT_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
readonly SHELL_SCRIPT_SEALED=1                                                                                        # | || [C.3] SEALED    ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=OPEN_SOURCE_ERA_TUI           | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows external verification suites to `source` functions without launching Zellij or OpenCode.      | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of standalone TUI workbench dispatch.                            # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - caller CLI arguments (defaults $1 to --status).                                                  # | || [C.4] DOC_MN2   ||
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
# ||   : For Everyday Builders: Opens Silas's offline workbench in Ghostty, terminal, or web with zero IDE bloat.       : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so tests can source functions    : || [C.5] INTERMED  ||
# ||   :   safely while `--launch`, `--opencode`, `--ghostty`, and `--web` share one `:11435` continuity router.        : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : `shell_self_audit`, `shell_proof_sheet` & requested mode exit `0` cleanly.  : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Script sourced or resting at `--status` with zero disk mutations (`0`).     : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing tool or unsupported CLI flag rejected cleanly (`exit 1`).           : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken Era root, or Python policy trip stops closed (`2`).       : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Jeremiah 22:17 (open:WEB) [C80.35[-0-++]]                                                 : || [C.5] 3RD_KEY   ||
# ||   :   "But your eyes and your heart are not but for your covetousness, and for shedding innocent blood, and for    : || [C.5] 3RD_TXT   ||
# ||   :   oppression, and for violence, to do it."                                                                     : || [C.5] 3RD_TX2   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
