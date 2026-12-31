#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | CPI-SI 3-Rung Airlock Pickup Conductor  | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional shell/runner drawer.         | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> 3-rung continuity pickup, cloudflared tunnel & systemd helper.   | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Script Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          <TRACK 7>/infra/scripts/cpi_si_airlock_pickup.sh                                                  | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.track7.infra.scripts.cpi_si_airlock_pickup                                               | || [M.2] ID        ||
# || | @group         track7.infra.scripts                                                                              | || [M.2] GROUP     ||
# || | @layer         Track 7 Layer 3 (Rank 3) - 3-Rung Continuity & Power-On Airlock Pickup Conductor                  | || [M.2] LAYER     ||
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
# || | @system        CPI-SI Light-IDE (Phone) <-> Full-IDE (PC) 3-Rung Airlock & Drive Pickup Conductor                | || [M.4] SYSTEM    ||
# || | @role          Drain Drive Mobile_Inbox Into _PHONE_REVIEW/, Manage Outbound Tunnel & Install User Systemd Unit  | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | flock lock | quoted systemd ExecStart | 7-bit ASCII  | || [M.5] PROFILE   ||
# || | @scale         O(1) status/self-audit; flock-guarded Go Drive bridge pass & trap-cleaned cloudflared tunnel      | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/self-audit | IDEAL=pickup/systemd | MAX=outbound_tunnel_session       | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true bare_line1_shebang:true                          | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: CLI flags + .env | uses: infra/bridge + airlock + cloudflared | out: _PHONE_REVIEW & systemd  | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero hardcoded tokens or eval.   | || [M.6] INVAR 2   ||
# || |                3. Quotes Track 7 ExecStart in systemd unit; passes CLOUDFLARE_TUNNEL_TOKEN via env var only.     | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Ezekiel 41:24                                                                                   : || [Z:-1] KJV (0)  ||
# ||   :   "And the doors had two leaves apiece, two turning leaves; two leaves for the one door..." [C88.166[+--00]]   : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web Exodus 40:28                                                                                    : || [Z:-1] WEB (+1) ||
# ||   :   "He put up the screen of the door to the tent." [C11.62[-+-++]]                                              : || [Z:-1] LIGHT    ||
# ||   : @principle     Guarded two-leaf airlock doors screen mobile inbox notes safely across LAN, tunnel, and Drive   : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:c9ab821230e978a9238e4c52:32442021d91cdf9cc049f0881e4b6bf89e12e1de7f21aa45       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Syncs phone notes into `_PHONE_REVIEW/` automatically on boot and lets you inspect    : || [M.8] HUMAN     ||
# ||   :     tunnel, timer, and Google Drive login health with one clear status command.                                : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Runs flock-guarded Go `infra/bridge` pickup passes, manages `cloudflared`       : || [M.8] INTERMED  ||
# ||   :     loopback tunneling, and installs quoted user systemd service/timer units safely.                           : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Rank 3 `shell_metadata.script` (`wx_safe=false`)     : || [M.8] ENGINE    ||
# ||   :     swept by `omnicheck shell -v` (`0` err, `0` warn) & invoked via `make airlock-pickup` / `omni`.            : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-Python contract & V2 witness locked; yielding Static X to Block 2.     : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Airlock Pickup Conductor Intake   | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Shell Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : 3-rung Phone <-> PC Airlock pickup, tunnel, Google auth & systemd conductor.   | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & host tool `PATH`.     | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX tools and locks `SHELL_PYTHON_ALLOWED=false`.        | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, repo/Track 7/bridge paths, systemd unit names & lock path.      | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & Host Tool PATH | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C` & prepends local/Go/Antigravity PATH.  | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures background systemd timers find `go`, `gdrive`, `gdocs`, and `cloudflared` deterministically. | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving Track 7 paths or probing host tools.             | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Locale & Deterministic Host PATH ]----------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & Deterministic PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
_ap_bins=("$HOME/.local/bin" "$HOME/.local/go/bin" "$HOME/go/bin" "$HOME/.gemini/antigravity/bin")                    # | || [O.1] BIN_ARR   ||
for _p in "${_ap_bins[@]}"; do                                                                                        # | || [O.1] PATH_LP   ||
    if [ -d "$_p" ] && [[ ":$PATH:" != *":$_p:"* ]]; then                                                             # | || [O.1] PATH_CHK  ||
        export PATH="$_p:$PATH"                                                                                       # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks required baseline POSIX tools (`awk grep sed uname tr`) and forbids durable Python.            | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps background pickup units lightweight, self-checking, and aligned to the Four-Language Line.     | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before dispatch.               | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Required Binary Policy Flags ]-------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed uname tr"                                                                  # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Workspace, Bridge & Systemd Pins | Z=0 PINS ]-----------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, Track 7 script/bridge paths, BIOS Airlock runner, `.env`, systemd unit names & lock.    | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps systemd user units and CLI runs relocatable and immune to unquoted path/space bugs.            | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Derives `REPO_ROOT` (`../../../..`) and `T7_DIR` once via quoted `cd`/`dirname`/`pwd`.               | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Systemd Constants ]----------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path & Unit Anchors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.3] SCR_DIR   ||
readonly REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/../../../.." && pwd)"                                                     # | || [O.3] REPO_RT   ||
readonly T7_REL="<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                               # | || [O.3] T7_REL    ||
readonly T7_DIR="$REPO_ROOT/omnicode/$T7_REL"                                                                         # | || [O.3] T7_DIR    ||
readonly BRIDGE_DIR="$T7_DIR/infra/bridge"                                                                            # | || [O.3] BRG_DIR   ||
readonly AGY_BIN_DIR="$HOME/.gemini/antigravity/bin"                                                                  # | || [O.3] AGY_BIN   ||
readonly AIRLOCK_RUNNER="$REPO_ROOT/omnicode/.agents/tools/cpi-si/runners/run.sh"                                     # | || [O.3] AIR_RUN   ||
readonly AGENTS_DIR="$REPO_ROOT/omnicode/.agents"                                                                     # | || [O.3] AGT_DIR   ||
readonly ENV_FILE="$REPO_ROOT/.env"                                                                                   # | || [O.3] ENV_F     ||
readonly SYSTEMD_USER_DIR="$HOME/.config/systemd/user"                                                                # | || [O.3] SYSD_DR   ||
readonly SERVICE_NAME="cpisi-airlock-pickup.service"                                                                  # | || [O.3] SVC_NM    ||
readonly TIMER_NAME="cpisi-airlock-pickup.timer"                                                                      # | || [O.3] TMR_NM    ||
readonly LOCK_FILE="$REPO_ROOT/omnicode/target/companion_airlock/pickup.lock"                                         # | || [O.3] LCK_F     ||
readonly SHELL_DEFAULT_MODE="--status"                                                                                # | || [O.3] DEF_MODE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives systemd timers, Makefiles, and operators uniform exit behavior across all pickup lanes.        | || [O.4] DOC_WHY   ||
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
# ||   : For Everyday Builders: Locks safe paths and background timer settings before touching Drive or tunnels.        : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Separates `set -euo pipefail`, PATH pins, Track 7 bridge paths, and T4 exits      : || [O.5] INTERMED  ||
# ||   :   cleanly in Block 2 so Block 3 pickup, tunnel, auth, and systemd helpers remain clean and source-safe.        : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell intake axioms under `shell_opening.script` (`wx_safe=false: || [O.5] ENGINE    ||
# ||   :   strict_mode=euo_pipefail`) verified 1:1 by `auditors/framework/opening` across local and systemd runs.       : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | wx_safe=false | python=false | strict_mode=euo_pipefail           : || [O.6] PROMISE   ||
# ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                               : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict shell latch, tool airlock, paths & T4 exits locked ahead of Block 3 functions.   : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 3-Rung Airlock Pickup & Systemd Engine      | [Z:+1] BODY   || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Pickup, Tunnel, Auth & Systemd | [B.3] Tri-Aud WHY & Seal    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure probes (`B.1`) + pickup, tunnel, Google auth & 5-Block systemd install.      | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `shell_probe_host_summary`, `read_dotenv_var`. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `run_pickup`, `run_tunnel`, `install_systemd`, `shell_run_*`.   | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host, Summary & Dotenv Helpers | Z=0 PROBES ]------------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Probes PATH commands, prints host summary, and reads redacted `.env` keys without printing secrets.  | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps `--status` and `--self-audit` strictly read-only while keeping tunnel secrets out of args.     | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v`, `uname -s`, and quoted `grep` key parsing strictly `<= 100` active cols.    | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Summary & Redacted Dotenv Helpers ]------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `shell_probe_host_summary`, `read_dotenv_var` & Usage ] - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX or host CLI exists on PATH cleanly.                                       # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required POSIX bin is absent.                                  # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host and workspace summary.                               # | || [B.1] DOC_HS1   ||
#   Parameters: none (reads readonly SHELL_INTERFACE_REV and REPO_ROOT).                                              # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or prints secrets.                                    # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name                                                                                                     # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    printf 'rev=%s os=%s repo=%s\n' "$SHELL_INTERFACE_REV" "$os_name" "$REPO_ROOT"                                    # | || [B.1] HS_OUT    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# DOC: read_dotenv_var extracts a single key value from local .env without shell sourcing.                            # | || [B.1] DOC_EV1   ||
#   Parameters: $1 - exact environment variable name to look up in $ENV_FILE.                                         # | || [B.1] DOC_EV2   ||
#   Returns / Exit Codes: 0 and prints value when non-empty, else returns 1.                                          # | || [B.1] DOC_EV3   ||
#   Invariants: Never executes .env as code; strips single/double quotes safely.                                      # | || [B.1] DOC_EV4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] when .env or requested key is absent.                                  # | || [B.1] DOC_EV5   ||
read_dotenv_var() {                                                                                                   # | || [B.1] FN_EV     ||
    local key="$1"                                                                                                    # | || [B.1] EV_KEY    ||
    if [ ! -f "$ENV_FILE" ]; then return 1; fi                                                                        # | || [B.1] EV_CHK    ||
    local line="" val=""                                                                                              # | || [B.1] EV_LOC    ||
    line="$(grep -E "^(export[[:space:]]+)?${key}=" "$ENV_FILE" 2>/dev/null | head -n 1 || true)"                     # | || [B.1] EV_GRP    ||
    if [ -z "$line" ]; then return 1; fi                                                                              # | || [B.1] EV_EMP    ||
    val="${line#*=}"                                                                                                  # | || [B.1] EV_EQ     ||
    val="${val#\"}"                                                                                                   # | || [B.1] EV_Q1     ||
    val="${val%\"}"                                                                                                   # | || [B.1] EV_Q2     ||
    val="${val#\'}"                                                                                                   # | || [B.1] EV_Q3     ||
    val="${val%\'}"                                                                                                   # | || [B.1] EV_Q4     ||
    if [ -z "$val" ]; then return 1; fi                                                                               # | || [B.1] EV_VEM    ||
    printf '%s' "$val"                                                                                                # | || [B.1] EV_OUT    ||
}                                                                                                                     # | || [B.1] FN_EVE    ||
# DOC: print_usage displays the bounded CLI help summary for cpi_si_airlock_pickup.sh.                                # | || [B.1] DOC_US1   ||
#   Parameters: none.                                                                                                 # | || [B.1] DOC_US2   ||
#   Returns / Exit Codes: 0 always.                                                                                   # | || [B.1] DOC_US3   ||
#   Invariants: Pure stdout documentation; strictly <= 100 cols per line.                                             # | || [B.1] DOC_US4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] standby help output.                                                   # | || [B.1] DOC_US5   ||
print_usage() {                                                                                                       # | || [B.1] FN_US     ||
    printf 'Usage: bash "<TRACK 7>/infra/scripts/cpi_si_airlock_pickup.sh" [OPTION]\n\n'                              # | || [B.1] US_01     ||
    printf 'Options:\n'                                                                                               # | || [B.1] US_02     ||
    printf '  --pickup           Drain Drive Mobile_Inbox -> _PHONE_REVIEW/ & push outbox\n'                          # | || [B.1] US_03     ||
    printf '  --tunnel           Launch local 127.0.0.1:8777 Airlock + cloudflared tunnel\n'                          # | || [B.1] US_04     ||
    printf '  --status           Show 3-rung continuity posture, overlay & timer state\n'                             # | || [B.1] US_05     ||
    printf '  --self-audit       Run Block 4 Proof Sheet non-destructively (0 writes)\n'                              # | || [B.1] US_06     ||
    printf '  --auth-status      Check gcloud + standalone host gdrive/gdocs OAuth\n'                                 # | || [B.1] US_07     ||
    printf '  --auth-google      Interactive browser login for standalone gdrive + gdocs\n'                           # | || [B.1] US_08     ||
    printf '  --auth-google-all  Interactive login for gdrive/gdocs/gcal/gsheets/gslides\n'                           # | || [B.1] US_09     ||
    printf '  --install-systemd  Deploy V2-sealed 5-Block systemd user service & timer\n'                             # | || [B.1] US_10     ||
    printf '  -h, --help         Show this help message\n'                                                            # | || [B.1] US_11     ||
}                                                                                                                     # | || [B.1] FN_USE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Pickup, Tunnel, Auth, 5-Block Systemd & Dispatch | Z=0 WORKFLOW ]----------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Runs flock-guarded Go Drive bridge pickup, cloudflared tunnel, OAuth checks & 5-Block systemd setup. | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Phone <-> PC continuity resilient across LAN, tunnel, and Drive power-on pickup with 0 Python. | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Calls `go -C "$BRIDGE_DIR" run ./cmd/sync_drive_bridge` and deploys Track 7 5-Block systemd units.   | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Pickup, Tunnel, Systemd Deployment, Auth & Action Dispatcher ]-------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: `run_pickup`, `run_tunnel`, `install_systemd`, `run_auth_*` & `shell_run_*` ] - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: run_bridge_cmd invokes the Track 7 pure-Go Drive bridge CLI with repository root.                              # | || [B.2] DOC_BR1   ||
#   Parameters: $@ - flags forwarded to `sync_drive_bridge` (e.g. `--pull-inbox`).                                    # | || [B.2] DOC_BR2   ||
#   Returns / Exit Codes: propagates Go bridge CLI exit code (0 clear, non-zero error).                               # | || [B.2] DOC_BR3   ||
#   Invariants: Runs zero-dep Go module inside $BRIDGE_DIR with explicit --repo-root.                                 # | || [B.2] DOC_BR4   ||
#   DAR: [E-LANG-0902 | Rollback] when Go or infra/bridge module is unavailable.                                      # | || [B.2] DOC_BR5   ||
run_bridge_cmd() {                                                                                                    # | || [B.2] FN_BR     ||
    if [ -f "$BRIDGE_DIR/go.mod" ]; then                                                                              # | || [B.2] BR_MOD    ||
        go -C "$BRIDGE_DIR" run ./cmd/sync_drive_bridge --repo-root "$REPO_ROOT" "$@"                                 # | || [B.2] BR_NEW    ||
    else                                                                                                              # | || [B.2] BR_EL     ||
        printf '[PICKUP-ERR] missing Track 7 bridge module: %s\n' "$BRIDGE_DIR" >&2                                   # | || [B.2] BR_ERR    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] BR_RB     ||
    fi                                                                                                                # | || [B.2] BR_FI     ||
}                                                                                                                     # | || [B.2] FN_BRE    ||
# DOC: run_pickup performs a flock-guarded Drive Mobile_Inbox drain and outbox sync pass.                             # | || [B.2] DOC_PK1   ||
#   Parameters: none (uses LOCK_FILE, AIRLOCK_RUNNER & BRIDGE_DIR).                                                   # | || [B.2] DOC_PK2   ||
#   Returns / Exit Codes: 0 on clear or graceful offline fallback.                                                    # | || [B.2] DOC_PK3   ||
#   Invariants: Prevents overlapping systemd timer runs via non-blocking flock(9).                                    # | || [B.2] DOC_PK4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] falls back to offline cache cleanly.                                   # | || [B.2] DOC_PK5   ||
run_pickup() {                                                                                                        # | || [B.2] FN_PK     ||
    mkdir -p "$(dirname "$LOCK_FILE")"                                                                                # | || [B.2] PK_MK     ||
    exec 9>"$LOCK_FILE"                                                                                               # | || [B.2] PK_FD     ||
    if shell_has_cmd flock; then                                                                                      # | || [B.2] PK_FL0    ||
        if ! flock -n 9; then                                                                                         # | || [B.2] PK_FL1    ||
            printf '[PICKUP] another airlock pickup pass is running; exiting cleanly.\n'                              # | || [B.2] PK_FL2    ||
            return "$T4_EXIT_AWAIT"                                                                                   # | || [B.2] PK_FL3    ||
        fi                                                                                                            # | || [B.2] PK_FL4    ||
    fi                                                                                                                # | || [B.2] PK_FLE    ||
    cd "$REPO_ROOT"                                                                                                   # | || [B.2] PK_CD     ||
    "$AIRLOCK_RUNNER" airlock --agents-dir "$AGENTS_DIR" --init >/dev/null                                            # | || [B.2] PK_INIT   ||
    local ts                                                                                                          # | || [B.2] PK_TSL    ||
    ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"                                                                               # | || [B.2] PK_TS     ||
    printf '=== CPI-SI Airlock Power-On / Periodic Pickup (%s) ===\n' "$ts"                                           # | || [B.2] PK_HDR    ||
    if run_bridge_cmd --pull-inbox; then                                                                              # | || [B.2] PK_IN0    ||
        printf '[PICKUP] Drive Mobile_Inbox -> _PHONE_REVIEW/ sweep complete (+1:CLEAR).\n'                           # | || [B.2] PK_IN1    ||
    else                                                                                                              # | || [B.2] PK_IN2    ||
        printf '[PICKUP] Offline or Drive unreachable; local cached sweep (0:AWAIT).\n'                               # | || [B.2] PK_IN3    ||
        run_bridge_cmd --pull-inbox --offline || true                                                                 # | || [B.2] PK_IN4    ||
    fi                                                                                                                # | || [B.2] PK_INE    ||
    if run_bridge_cmd --push-outbox; then                                                                             # | || [B.2] PK_OU0    ||
        printf '[PICKUP] Drive Mobile_Outbox sync complete (+1:CLEAR).\n'                                             # | || [B.2] PK_OU1    ||
    else                                                                                                              # | || [B.2] PK_OU2    ||
        printf '[PICKUP] Drive Mobile_Outbox deferred until connectivity returns (0:AWAIT).\n'                        # | || [B.2] PK_OU3    ||
    fi                                                                                                                # | || [B.2] PK_OUE    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] PK_RET    ||
}                                                                                                                     # | || [B.2] FN_PKE    ||
AIRLOCK_BG_PID=""                                                                                                     # | || [B.2] BG_PID    ||
# DOC: cleanup_tunnel terminates the background loopback Airlock server on signal exit.                               # | || [B.2] DOC_CT1   ||
#   Parameters: none (reads global AIRLOCK_BG_PID).                                                                   # | || [B.2] DOC_CT2   ||
#   Returns / Exit Codes: 0 always; ignores already-exited PIDs cleanly.                                              # | || [B.2] DOC_CT3   ||
#   Invariants: Triggered by EXIT/INT/TERM trap inside run_tunnel.                                                    # | || [B.2] DOC_CT4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] ensures zero orphan loopback daemons.                                  # | || [B.2] DOC_CT5   ||
cleanup_tunnel() {                                                                                                    # | || [B.2] FN_CT     ||
    if [ -n "$AIRLOCK_BG_PID" ]; then                                                                                 # | || [B.2] CT_CHK    ||
        kill "$AIRLOCK_BG_PID" 2>/dev/null || true                                                                    # | || [B.2] CT_KL     ||
        wait "$AIRLOCK_BG_PID" 2>/dev/null || true                                                                    # | || [B.2] CT_WT     ||
    fi                                                                                                                # | || [B.2] CT_FI     ||
    AIRLOCK_BG_PID=""                                                                                                 # | || [B.2] CT_RST    ||
}                                                                                                                     # | || [B.2] FN_CTE    ||
# DOC: run_tunnel launches local 127.0.0.1:8777 Airlock and outbound cloudflared tunnel.                              # | || [B.2] DOC_TN1   ||
#   Parameters: none (reads CLOUDFLARE_TUNNEL_TOKEN from env or .env via env var only).                               # | || [B.2] DOC_TN2   ||
#   Returns / Exit Codes: 0 on clean exit, 1 on missing cloudflared or token.                                         # | || [B.2] DOC_TN3   ||
#   Invariants: Never passes token on CLI flags; always cleans up loopback server.                                    # | || [B.2] DOC_TN4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on missing cloudflared or token.                                    # | || [B.2] DOC_TN5   ||
run_tunnel() {                                                                                                        # | || [B.2] FN_TN     ||
    if ! shell_has_cmd cloudflared; then                                                                              # | || [B.2] TN_CF0    ||
        printf '[TUNNEL-ERR] cloudflared is not installed on PATH.\n' >&2                                             # | || [B.2] TN_CF1    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] TN_CF2    ||
    fi                                                                                                                # | || [B.2] TN_CFE    ||
    local cf_token=""                                                                                                 # | || [B.2] TN_TK0    ||
    if [ -n "${CLOUDFLARE_TUNNEL_TOKEN:-}" ]; then                                                                    # | || [B.2] TN_TK1    ||
        cf_token="$CLOUDFLARE_TUNNEL_TOKEN"                                                                           # | || [B.2] TN_TK2    ||
    else                                                                                                              # | || [B.2] TN_TK3    ||
        cf_token="$(read_dotenv_var "CLOUDFLARE_TUNNEL_TOKEN" || true)"                                               # | || [B.2] TN_TK4    ||
    fi                                                                                                                # | || [B.2] TN_TKE    ||
    if [ -z "$cf_token" ]; then                                                                                       # | || [B.2] TN_EM0    ||
        printf '[TUNNEL-ERR] CLOUDFLARE_TUNNEL_TOKEN not found in env or %s.\n' "$ENV_FILE" >&2                       # | || [B.2] TN_EM1    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] TN_EM2    ||
    fi                                                                                                                # | || [B.2] TN_EME    ||
    cd "$REPO_ROOT"                                                                                                   # | || [B.2] TN_CD     ||
    "$AIRLOCK_RUNNER" airlock --agents-dir "$AGENTS_DIR" --init >/dev/null                                            # | || [B.2] TN_INIT   ||
    printf '=== CPI-SI Rung 2 Away-From-Home Outbound Airlock Tunnel (0:CATCH) ===\n'                                 # | || [B.2] TN_HDR    ||
    printf 'Starting local Airlock HTTP/HUD/remote-/mcp on 127.0.0.1:8777 ...\n'                                      # | || [B.2] TN_MSG    ||
    "$AIRLOCK_RUNNER" airlock --agents-dir "$AGENTS_DIR" --serve --bind 127.0.0.1:8777 &                              # | || [B.2] TN_SRV    ||
    AIRLOCK_BG_PID="$!"                                                                                               # | || [B.2] TN_PID    ||
    trap cleanup_tunnel EXIT INT TERM                                                                                 # | || [B.2] TN_TRP    ||
    sleep 1                                                                                                           # | || [B.2] TN_SLP    ||
    printf 'Connecting outbound cloudflared -> http://127.0.0.1:8777 (env token)...\n'                                # | || [B.2] TN_CON    ||
    TUNNEL_TOKEN="$cf_token" cloudflared tunnel --no-autoupdate run --url http://127.0.0.1:8777                       # | || [B.2] TN_RUN    ||
}                                                                                                                     # | || [B.2] FN_TNE    ||
# DOC: deploy_systemd_unit installs one V2-sealed 5-Block unit from Track 7 infra/systemd.                            # | || [B.2] DOC_DU1   ||
#   Parameters: $1 - unit filename (`cpisi-airlock-pickup.service` or `.timer`).                                      # | || [B.2] DOC_DU2   ||
#   Returns / Exit Codes: 0 on copy/render success, 1 if source 5-Block unit is missing.                              # | || [B.2] DOC_DU3   ||
#   Invariants: Preserves exact V2-sealed unit verbatim when REPO_ROOT == $HOME/OmniCode.                             # | || [B.2] DOC_DU4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] if canonical Track 7 unit is missing.                               # | || [B.2] DOC_DU5   ||
deploy_systemd_unit() {                                                                                               # | || [B.2] FN_DU     ||
    local unit_name="$1"                                                                                              # | || [B.2] DU_NM     ||
    local src_unit="$T7_DIR/infra/systemd/$unit_name"                                                                 # | || [B.2] DU_SRC    ||
    local dst_unit="$SYSTEMD_USER_DIR/$unit_name"                                                                     # | || [B.2] DU_DST    ||
    if [ ! -r "$src_unit" ]; then                                                                                     # | || [B.2] DU_CHK    ||
        printf '[SYSTEMD-ERR] missing Track 7 5-Block unit: %s\n' "$src_unit" >&2                                     # | || [B.2] DU_ERR    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] DU_RB     ||
    fi                                                                                                                # | || [B.2] DU_FI     ||
    if [ "$REPO_ROOT" = "$HOME/OmniCode" ]; then                                                                      # | || [B.2] DU_DEF    ||
        cp -f "$src_unit" "$dst_unit"                                                                                 # | || [B.2] DU_CP     ||
    else                                                                                                              # | || [B.2] DU_REL    ||
        sed "s|%h/OmniCode|$REPO_ROOT|g" "$src_unit" > "$dst_unit"                                                    # | || [B.2] DU_SED    ||
    fi                                                                                                                # | || [B.2] DU_END    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] DU_OK     ||
}                                                                                                                     # | || [B.2] FN_DUE    ||
# DOC: install_systemd deploys Track 7 5-Block service/timer units, verifies & enables timer.                         # | || [B.2] DOC_IS1   ||
#   Parameters: none (installs into $SYSTEMD_USER_DIR).                                                               # | || [B.2] DOC_IS2   ||
#   Returns / Exit Codes: 0 on verified deployment, 1 if unit templates are missing.                                  # | || [B.2] DOC_IS3   ||
#   Invariants: Installs from V2-sealed 5-Block Track 7 templates; zero raw heredoc units.                            # | || [B.2] DOC_IS4   ||
#   DAR: [E-LANG-0902 | Rollback] on missing source unit; [W-LANG-0903] if no systemctl.                              # | || [B.2] DOC_IS5   ||
install_systemd() {                                                                                                   # | || [B.2] FN_IS     ||
    mkdir -p "$SYSTEMD_USER_DIR"                                                                                      # | || [B.2] IS_MK     ||
    deploy_systemd_unit "$SERVICE_NAME" || return $?                                                                  # | || [B.2] IS_SVC    ||
    deploy_systemd_unit "$TIMER_NAME" || return $?                                                                    # | || [B.2] IS_TMR    ||
    if shell_has_cmd systemd-analyze; then                                                                            # | || [B.2] IS_SA0    ||
        local svc_p="$SYSTEMD_USER_DIR/$SERVICE_NAME" tmr_p="$SYSTEMD_USER_DIR/$TIMER_NAME"                           # | || [B.2] IS_SAP    ||
        systemd-analyze --user verify "$svc_p" "$tmr_p" >/dev/null 2>&1 || true                                       # | || [B.2] IS_SA1    ||
    fi                                                                                                                # | || [B.2] IS_SAE    ||
    if shell_has_cmd systemctl; then                                                                                  # | || [B.2] IS_SC0    ||
        systemctl --user daemon-reload                                                                                # | || [B.2] IS_SC1    ||
        systemctl --user enable --now "$TIMER_NAME"                                                                   # | || [B.2] IS_SC2    ||
        systemctl --user is-active "$TIMER_NAME"                                                                      # | || [B.2] IS_SC3    ||
        printf '[SYSTEMD] Installed & enabled 5-Block %s in %s\n' "$TIMER_NAME" "$SYSTEMD_USER_DIR"                   # | || [B.2] IS_SC4    ||
    else                                                                                                              # | || [B.2] IS_SC5    ||
        printf '[SYSTEMD] 5-Block units written to %s; systemctl unavailable.\n' "$SYSTEMD_USER_DIR"                  # | || [B.2] IS_SC6    ||
    fi                                                                                                                # | || [B.2] IS_SCE    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] IS_OK     ||
}                                                                                                                     # | || [B.2] FN_ISE    ||
# DOC: shell_run_status prints 3-rung continuity, _PHONE_REVIEW/, tunnel, timer & airlock.                            # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) after printing read-only status summary.                               # | || [B.2] DOC_ST3   ||
#   Invariants: Never prints secret values; strictly read-only host inspection.                                       # | || [B.2] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] reports uninitialized overlay calmly.                                  # | || [B.2] DOC_ST5   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    printf '=== CPI-SI 3-Rung Continuity & Pickup Status ===\n'                                                       # | || [B.2] ST_01     ||
    printf 'Workspace       : %s\n' "$REPO_ROOT"                                                                      # | || [B.2] ST_02     ||
    printf 'Overlay Folder  : %s/_PHONE_REVIEW\n' "$REPO_ROOT"                                                        # | || [B.2] ST_03     ||
    if [ -d "$REPO_ROOT/_PHONE_REVIEW" ]; then                                                                        # | || [B.2] ST_04     ||
        printf 'Overlay State   : [READY] materialized & gitignored\n'                                                # | || [B.2] ST_05     ||
    else                                                                                                              # | || [B.2] ST_06     ||
        printf 'Overlay State   : [UNINIT] run cpisi-airlock --init\n'                                                # | || [B.2] ST_07     ||
    fi                                                                                                                # | || [B.2] ST_08     ||
    if shell_has_cmd cloudflared; then                                                                                # | || [B.2] ST_09     ||
        local cf_ver                                                                                                  # | || [B.2] ST_10     ||
        cf_ver="$(cloudflared --version 2>/dev/null | head -n 1 || true)"                                             # | || [B.2] ST_11     ||
        printf 'Rung 2 Tunnel   : [READY] %s\n' "$cf_ver"                                                             # | || [B.2] ST_12     ||
    else                                                                                                              # | || [B.2] ST_13     ||
        printf 'Rung 2 Tunnel   : [MISSING] cloudflared not found\n'                                                  # | || [B.2] ST_14     ||
    fi                                                                                                                # | || [B.2] ST_15     ||
    if read_dotenv_var "CLOUDFLARE_TUNNEL_TOKEN" >/dev/null 2>&1; then                                                # | || [B.2] ST_16     ||
        printf 'Tunnel Secret   : [WIRED] CLOUDFLARE_TUNNEL_TOKEN present in .env (redacted)\n'                       # | || [B.2] ST_17     ||
    else                                                                                                              # | || [B.2] ST_18     ||
        printf 'Tunnel Secret   : [UNSET] CLOUDFLARE_TUNNEL_TOKEN absent\n'                                           # | || [B.2] ST_19     ||
    fi                                                                                                                # | || [B.2] ST_20     ||
    if shell_has_cmd systemctl; then                                                                                  # | || [B.2] ST_21     ||
        local t_state                                                                                                 # | || [B.2] ST_22     ||
        t_state="$(systemctl --user is-active "$TIMER_NAME" 2>/dev/null || printf 'inactive')"                        # | || [B.2] ST_23     ||
        printf 'Rung 3 Timer    : %s = %s\n' "$TIMER_NAME" "$t_state"                                                 # | || [B.2] ST_24     ||
    else                                                                                                              # | || [B.2] ST_25     ||
        printf 'Rung 3 Timer    : systemctl unavailable\n'                                                            # | || [B.2] ST_26     ||
    fi                                                                                                                # | || [B.2] ST_27     ||
    if shell_has_cmd gdrive && shell_has_cmd gdocs; then                                                              # | || [B.2] ST_28     ||
        printf 'Drive/Docs CLIs : [READY] %s | %s\n' "$(command -v gdrive)" "$(command -v gdocs)"                     # | || [B.2] ST_29     ||
    else                                                                                                              # | || [B.2] ST_30     ||
        printf 'Drive/Docs CLIs : [MISSING] ensure %s is populated\n' "$AGY_BIN_DIR"                                  # | || [B.2] ST_31     ||
    fi                                                                                                                # | || [B.2] ST_32     ||
    if [ -x "$AIRLOCK_RUNNER" ]; then                                                                                 # | || [B.2] ST_33     ||
        "$AIRLOCK_RUNNER" airlock --agents-dir "$AGENTS_DIR" --status || true                                         # | || [B.2] ST_34     ||
    fi                                                                                                                # | || [B.2] ST_35     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: run_auth_status checks gcloud and standalone Antigravity Google CLI OAuth status.                              # | || [B.2] DOC_AS1   ||
#   Parameters: none (inspects gcloud and $AGY_BIN_DIR/{gdrive..gslides}).                                            # | || [B.2] DOC_AS2   ||
#   Returns / Exit Codes: 0 always; strictly read-only status inspection.                                             # | || [B.2] DOC_AS3   ||
#   Invariants: Never prints access tokens or credential files.                                                       # | || [B.2] DOC_AS4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] flags missing standalone plugins cleanly.                              # | || [B.2] DOC_AS5   ||
run_auth_status() {                                                                                                   # | || [B.2] FN_AS     ||
    printf '=== CPI-SI Host Google Auth Status (Outside Antigravity IDE) ===\n'                                       # | || [B.2] AS_01     ||
    printf 'Note: Inside Antigravity IDE, Google plugins use built-in Antigravity OAuth.\n'                           # | || [B.2] AS_02     ||
    printf '%s\n' '--- Google Cloud SDK (gcloud) ---'                                                                 # | || [B.2] AS_03     ||
    if shell_has_cmd gcloud; then                                                                                     # | || [B.2] AS_04     ||
        local gc_acct gc_proj                                                                                         # | || [B.2] AS_05     ||
        gc_acct="$(gcloud config get-value account --quiet 2>/dev/null || printf 'unset')"                            # | || [B.2] AS_06     ||
        gc_proj="$(gcloud config get-value project --quiet 2>/dev/null || printf 'unset')"                            # | || [B.2] AS_07     ||
        printf '  Account : %s\n' "$gc_acct"                                                                          # | || [B.2] AS_08     ||
        printf '  Project : %s\n' "$gc_proj"                                                                          # | || [B.2] AS_09     ||
    else                                                                                                              # | || [B.2] AS_10     ||
        printf '  [MISSING] gcloud not on PATH\n'                                                                     # | || [B.2] AS_11     ||
    fi                                                                                                                # | || [B.2] AS_12     ||
    printf -- '--- Standalone Host CLIs (%s) ---\n' "$AGY_BIN_DIR"                                                    # | || [B.2] AS_13     ||
    local tool status_line tools=(gdrive gdocs gcalendar gsheets gslides)                                             # | || [B.2] AS_14     ||
    for tool in "${tools[@]}"; do                                                                                     # | || [B.2] AS_15     ||
        if [ -x "$AGY_BIN_DIR/$tool" ]; then                                                                          # | || [B.2] AS_16     ||
            local raw                                                                                                 # | || [B.2] AS_17A    ||
            raw="$("$AGY_BIN_DIR/$tool" auth status 2>&1 || true)"                                                    # | || [B.2] AS_17B    ||
            status_line="$(printf '%s' "$raw" | tr '\n' ' ' | sed 's/[[:space:]]\+/ /g')"                             # | || [B.2] AS_17C    ||
            printf '  %-10s : %s\n' "$tool" "$status_line"                                                            # | || [B.2] AS_18     ||
        else                                                                                                          # | || [B.2] AS_19     ||
            printf '  %-10s : [MISSING] %s/%s\n' "$tool" "$AGY_BIN_DIR" "$tool"                                       # | || [B.2] AS_20     ||
        fi                                                                                                            # | || [B.2] AS_21     ||
    done                                                                                                              # | || [B.2] AS_22     ||
    printf '  gmail      : Managed via Antigravity IDE Gmail plugin\n'                                                # | || [B.2] AS_23     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] AS_RET    ||
}                                                                                                                     # | || [B.2] FN_ASE    ||
# DOC: run_auth_google runs interactive standalone OAuth login for core or all Google CLIs.                           # | || [B.2] DOC_AG1   ||
#   Parameters: $1 - `core` (gdrive+gdocs) or `all` (gdrive..gslides).                                                # | || [B.2] DOC_AG2   ||
#   Returns / Exit Codes: 0 on verified login + pickup, 1 if plugin binary is missing.                                # | || [B.2] DOC_AG3   ||
#   Invariants: Interactive user browser OAuth only; zero stored plaintext passwords.                                 # | || [B.2] DOC_AG4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] if standalone CLI binary is absent.                                 # | || [B.2] DOC_AG5   ||
run_auth_google() {                                                                                                   # | || [B.2] FN_AG     ||
    local mode="${1:-core}" tools=(gdrive gdocs) tool                                                                 # | || [B.2] AG_01     ||
    if [ "$mode" = "all" ]; then tools=(gdrive gdocs gcalendar gsheets gslides); fi                                   # | || [B.2] AG_02     ||
    printf '=== CPI-SI Standalone Host Google OAuth Login (%s) ===\n' "$mode"                                         # | || [B.2] AG_03     ||
    printf 'Stores persistent OAuth for background timer & Ghostty/Zellij shells.\n\n'                                # | || [B.2] AG_04     ||
    for tool in "${tools[@]}"; do                                                                                     # | || [B.2] AG_05     ||
        if [ ! -x "$AGY_BIN_DIR/$tool" ]; then                                                                        # | || [B.2] AG_06     ||
            local afmt='[AUTH-ERR] Missing %s/%s. Open Antigravity IDE once.\n'                                       # | || [B.2] AG_07A    ||
            printf "$afmt" "$AGY_BIN_DIR" "$tool" >&2                                                                 # | || [B.2] AG_07B    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [B.2] AG_08     ||
        fi                                                                                                            # | || [B.2] AG_09     ||
        printf -- '--- Logging in: %s (approve in browser) ---\n' "$tool"                                             # | || [B.2] AG_10     ||
        "$AGY_BIN_DIR/$tool" auth login                                                                               # | || [B.2] AG_11     ||
        "$AGY_BIN_DIR/$tool" auth status                                                                              # | || [B.2] AG_12     ||
        printf '\n'                                                                                                   # | || [B.2] AG_13     ||
    done                                                                                                              # | || [B.2] AG_14     ||
    printf '=== Verifying Live Background Pickup Pass ===\n'                                                          # | || [B.2] AG_15     ||
    run_pickup                                                                                                        # | || [B.2] AG_16     ||
}                                                                                                                     # | || [B.2] FN_AGE    ||
# DOC: shell_run_action dispatches bounded Airlock pickup CLI options safely.                                         # | || [B.2] DOC_AC1   ||
#   Parameters: $1 - CLI mode flag (defaults to $SHELL_DEFAULT_MODE).                                                 # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on clear/standby, 1 on failure, 2 on unknown option.                                      # | || [B.2] DOC_AC3   ||
#   Invariants: Closed `case` table; zero `eval` or arbitrary command execution.                                      # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] on invalid flag.                                             # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --pickup) run_pickup ;;                                                                                       # | || [B.2] ACT_PK    ||
        --tunnel) run_tunnel ;;                                                                                       # | || [B.2] ACT_TN    ||
        --status) shell_run_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --self-audit|--audit-only) shell_proof_sheet ;;                                                               # | || [B.2] ACT_SA    ||
        --auth-status) run_auth_status ;;                                                                             # | || [B.2] ACT_AS    ||
        --auth-google) run_auth_google "core" ;;                                                                      # | || [B.2] ACT_AG1   ||
        --auth-google-all) run_auth_google "all" ;;                                                                   # | || [B.2] ACT_AG2   ||
        --install-systemd) install_systemd ;;                                                                         # | || [B.2] ACT_SY    ||
        -h|--help) print_usage; return "$T4_EXIT_AWAIT" ;;                                                            # | || [B.2] ACT_HP    ||
        *)                                                                                                            # | || [B.2] ACT_UN0   ||
            printf '[PICKUP-ERR] unknown option: %s\n' "$mode" >&2                                                    # | || [B.2] ACT_UN1   ||
            print_usage >&2                                                                                           # | || [B.2] ACT_UN2   ||
            return "$T4_EXIT_HALT" ;;                                                                                 # | || [B.2] ACT_UN3   ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Syncs phone notes cleanly, launches tunnels safely, and installs verified boot timers.  : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Routes Drive pickup through Track 7 `infra/bridge` (`go -C`) and deploys V2-sealed: || [B.3] INTERMED  ||
# ||   :   5-Block systemd units directly from `<TRACK 7>/infra/systemd/` instead of ad-hoc inline heredocs.            : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   flock concurrency guard, env-only tunnel tokens, trap cleanup & T4 exit codes ready for Block 4/5 gates.     : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTRACT+ ||
# ||   : Operational Airlock pickup functions sealed inside 143+1 cols; yielding baton to Block 4 Audit Bench.          : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Airlock Pickup QA Bench    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A Shell Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Live non-mutating Airlock pickup self-audit, signal triad & Proof Sheet bench.  | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, Python lock & Track 7 paths. | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirming required POSIX binaries on PATH.   | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` invoked by systemd ExecCondition. | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin & Workspace Verification) | Z=0 ALWAYS_PASS ]-----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `SHELL_INTERFACE_REV == 5`, `SHELL_PYTHON_ALLOWED == false`, script dir & `T7_DIR`.         | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Lets systemd `ExecCondition=--self-audit` halt cleanly before touching Drive or user units.          | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin & Track 7 Directory Guard (`shell_verify_pins`) ]---------------------------------------- | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins validates immutable Block 2 revision, Python lock & Track 7 dir.                             # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins and T7_DIR).                                                     # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $T4_EXIT_HALT (2) on invariant drift.                                        # | || [A.1] DOC_VP3   ||
#   Invariants: Non-mutating static guard executed before any pickup or systemd call.                                 # | || [A.1] DOC_VP4   ||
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
# || | DOC: WHY  - Catches missing POSIX tools early before background systemd pickup or tunnel setup begins.           | || [A.2] DOC_WHY   ||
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
            printf '[pickup:audit] missing required binary: %s\n' "$tool" >&2                                         # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every pickup/tunnel/systemd failure directly to the chamber owning the fix (`O1..B2`, `A2`).    | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and systemd `SuccessExitStatus`.   | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=pin_or_t7_drift   | res=R20 | restore=check O.3 paths   | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=missing_bin_unit  | res=R10 | restore=check POSIX/unit  | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/pipe | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly ahead of systemd or operator dispatch.        | || [A.4] DOC_WHY   ||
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
# || | DOC: WHY  - Lets systemd `ExecCondition`, `omnicheck`, and Block 5 `main` verify readiness with zero writes.     | || [A.5] DOC_WHY   ||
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
# ||   : For Everyday Builders: Passing `--self-audit` checks tools and paths safely without touching Drive or systemd. : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet`, powering systemd `ExecCondition=--self-audit` before every scheduled pickup.     : || [A.6] INTERMED+ ||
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
# || | - [class]   shell_closing.script : Airlock pickup readiness check, T4 exit projector, `main "$@"` & 3rd witness. | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether Airlock pickup is cleared for dispatch.          | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no Drive sync, tunnel, or systemd deploy runs when POSIX tools or Track 7 paths drift.       | || [C.1] DOC_WHY   ||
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
# || | DOC: WHY  - Keeps pickup logs and systemd journal lines aligned with Rust `omnicheck` and Go `omni` verdicts.    | || [C.2] DOC_WHY   ||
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
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=AIRLOCK_PICKUP_CONDUCTOR_OK   | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows test harnesses to `source` functions cleanly while direct runs pass through preflight first.  | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of bounded Airlock pickup dispatch.                              # | || [C.4] DOC_MN1   ||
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
# ||   : For Everyday Builders: Verifies safety first, syncs phone notes cleanly, and installs verified boot timers.    : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so harnesses can source helpers  : || [C.5] INTERMED  ||
# ||   :   without side effects while systemd `ExecCondition=--self-audit` checks Block 4 before every pickup run.      : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Pickup/tunnel/systemd deployment completes cleanly & exits `0`.             : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Resting at `--status`, `--help`, or offline Drive cache fallback (`0`).     : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing tool, missing 5-Block unit, or missing token fails cleanly (`1`).   : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken Track 7 root, or unknown CLI option halts closed (`2`).   : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Genesis 48:6 (open:WEB) [C5.242[+++++]]                                                   : || [C.5] 3RD_KEY   ||
# ||   :   "Your issue, who you become the father of after them, will be yours. They will be called after..."           : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
