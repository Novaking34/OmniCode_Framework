#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | CPI-SI Wi-Fi Fall-Down & Rise-Up Guard  | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional shell/runner drawer.         | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> 4-tier Wi-Fi fall-down, rise-up hysteresis & phy#0 channel guard.| || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Script Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          <TRACK 7>/infra/scripts/cpi_si_wifi_guard.sh                                                      | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.track7.infra.scripts.cpi_si_wifi_guard                                                   | || [M.2] ID        ||
# || | @group         track7.infra.scripts                                                                              | || [M.2] GROUP     ||
# || | @layer         Track 7 Layer 3 (Rank 3) - Host Wi-Fi Fall-Down, Rise-Up & Single-PHY Channel Guardian            | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Executable Shell Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     shell_script | operational | zero_python | posix_bash_3_2_plus                                    | || [M.2] KIND      ||
# || | @ontology      ACTIVE <executable> [ shell_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)            | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]------------------------------------------------ | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-30                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-30                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.4] OPEN      ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: Script Ownership & Maturity Posture ([MIN/REQ]) ]--------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Host Wi-Fi Priority Ladder, Rise-Up Hysteresis & L3 Dead-Gateway Fall-Down Guard         | || [M.4] SYSTEM    ||
# || | @role          Hold Primary Home Wi-Fi, Fall Down Cleanly On L3 Blackhole & Rise Back Up When Home Returns       | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | nmcli + iw + ip + ping | zero-python | flock lock | zero PSK access | 7-bit ASCII    | || [M.5] PROFILE   ||
# || | @scale         O(1) 60s hysteresis tick; zero secret I/O; safe single-PHY coexistence with ap0 FaithNet-HomeRoom | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/self-test | IDEAL=60s_hysteresis_check | MAX=systemd_plus_dispatcher  | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true zero_secrets:true bare_line1_shebang:true        | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: CLI flags + nmcli/iw/ip | out: state file + ~/.config/systemd/user + NM dispatcher hook       | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero PSK or `--show-secrets`.    | || [M.6] INVAR 2   ||
# || |                3. Anti-flap hysteresis (rise>=2 ticks @>=45% signal; fall-down>=3 L3 fails) & zero ap0 disrupt.  | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv 1 Kings 14:27                                                                                   : || [Z:-1] KJV (0)  ||
# ||   :   "And king Rehoboam made in their stead brasen shields, and committed them unto the hands of the chief of     : || [Z:-1] ANCHOR   ||
# ||   :   the guard, which kept the door of the king's house." [C38.11[--0-+]]                                         : || [Z:-1] ANCHOR+  ||
# ||   : @scripture_web Exodus 27:20                                                                                    : || [Z:-1] WEB (+1) ||
# ||   :   "You shall command the children of Israel, that they bring to you pure olive oil beaten for the light, to    : || [Z:-1] LIGHT    ||
# ||   :   cause a lamp to burn continually." [C9.105[0-++-]]                                                           : || [Z:-1] LIGHT+   ||
# ||   : @principle     Steadfast watch keeps the primary link steady and rises back cleanly when home beacons return   : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:0634f9ba684678ddbd703a68:2f4a53b84ea8e5a1127f3d6ee2832fc7d16b74c9927661f3       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Keeps your laptop on home Wi-Fi (`TheTribe`), switches down to `iPhone` hotspot only  : || [M.8] HUMAN     ||
# ||   :     when home internet genuinely dies, and automatically switches back home the moment `TheTribe` returns.     : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Implements 2-tick RSSI rise-up hysteresis (`>=45%`), 3-tick L3 gateway failure  : || [M.8] INTERMED  ||
# ||   :     fall-down, single-PHY `ap0`/`wlp3s0` channel inspection, `--dry-run`, `--self-test` & systemd deployment.  : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Rank 3 `shell_metadata.script` (`wx_safe=false`)     : || [M.8] ENGINE    ||
# ||   :     swept by `omnicheck shell -v` (`0` err, `0` warn) & invoked via `make wifi-status` / `make wifi-guard`.    : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-PSK contract & V2 witness locked; yielding Static X to Block 2.        : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Wi-Fi Guardian Intake & Pins      | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Shell Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : 4-tier Wi-Fi rise-up hysteresis, L3 dead-gateway fall-down & phy#0 inspector.  | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & system tool `PATH`.   | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX/network tools & locks `SHELL_PYTHON_ALLOWED=false`.  | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, Wi-Fi tier profiles, hysteresis caps, state & systemd paths.    | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & Host Tool PATH | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C` & deterministic sbin/bin PATH.         | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures systemd timers & NM dispatcher hooks find `nmcli`, `iw`, `ip`, `ping` & `flock` cleanly.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before inspecting interfaces or modifying state counters.         | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Locale & Deterministic Host PATH ]----------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & Deterministic PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
_wg_bins=("/usr/sbin" "/sbin" "/usr/bin" "/bin" "$HOME/.local/bin")                                                   # | || [O.1] BIN_ARR   ||
for _p in "${_wg_bins[@]}"; do                                                                                        # | || [O.1] PATH_LP   ||
    if [ -d "$_p" ] && [[ ":$PATH:" != *":$_p:"* ]]; then                                                             # | || [O.1] PATH_CHK  ||
        export PATH="$_p:$PATH"                                                                                       # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks required baseline POSIX utilities (`awk grep sed uname tr`) and forbids durable Python.        | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps background Wi-Fi guardian lightweight, auditable, and aligned to the Four-Language Line.       | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before dispatch.               | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Required Binary Policy Flags ]-------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed uname tr"                                                                  # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Wi-Fi Tier, Hysteresis & Unit Pins | Z=0 PINS ]---------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, Track 7 paths, interface `wlp3s0`, Tier 1..3 SSIDs, RSSI/L3 caps & systemd unit names.  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps rise-up hysteresis (`2` ticks @ `>=45%`) & L3 fall-down (`3` fails) bounded and deterministic. | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Uses environment overrides for dry-run/self-test isolation while defaulting strictly to host pins.   | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Wi-Fi Hysteresis Constants ]-------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path, Profile & Hysteresis Anchors ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.3] SCR_DIR   ||
readonly REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/../../../.." && pwd)"                                                     # | || [O.3] REPO_RT   ||
readonly T7_REL="<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                               # | || [O.3] T7_REL    ||
readonly T7_DIR="$REPO_ROOT/omnicode/$T7_REL"                                                                         # | || [O.3] T7_DIR    ||
readonly WIFI_IFACE="${CPISI_WIFI_IFACE:-wlp3s0}"                                                                     # | || [O.3] IFACE     ||
readonly AP_IFACE="${CPISI_AP_IFACE:-ap0}"                                                                            # | || [O.3] AP_IFACE  ||
readonly PRIMARY_SSID="${CPISI_WIFI_PRIMARY:-TheTribe}"                                                               # | || [O.3] PRIM_ID   ||
readonly SECONDARY_SSID="${CPISI_WIFI_SECONDARY:-Its A Wise World}"                                                   # | || [O.3] SEC_ID    ||
readonly FALLBACK_SSID="${CPISI_WIFI_FALLBACK:-iPhone}"                                                               # | || [O.3] FALL_ID   ||
readonly RISE_MIN_SIGNAL="${CPISI_WIFI_RISE_SIGNAL:-45}"                                                              # | || [O.3] RSSI_MIN  ||
readonly RISE_HYSTERESIS="${CPISI_WIFI_RISE_TICKS:-2}"                                                                # | || [O.3] RISE_HYST ||
readonly L3_FAIL_LIMIT="${CPISI_WIFI_L3_FAILS:-3}"                                                                    # | || [O.3] L3_FAILS  ||
readonly L3_FALLBACK_IP="${CPISI_WIFI_PROBE_IP:-1.1.1.1}"                                                             # | || [O.3] PROBE_IP  ||
readonly RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp}"                                                                       # | || [O.3] RUN_DIR   ||
readonly STATE_FILE="${CPISI_WIFI_STATE:-$RUNTIME_DIR/cpisi_wifi_guard.state}"                                        # | || [O.3] STATE_F   ||
readonly LOCK_FILE="${CPISI_WIFI_LOCK:-$RUNTIME_DIR/cpisi_wifi_guard.lock}"                                           # | || [O.3] LOCK_F    ||
readonly SYSTEMD_USER_DIR="$HOME/.config/systemd/user"                                                                # | || [O.3] SYSD_DR   ||
readonly SERVICE_NAME="cpisi-wifi-guard.service"                                                                      # | || [O.3] SVC_NM    ||
readonly TIMER_NAME="cpisi-wifi-guard.timer"                                                                          # | || [O.3] TMR_NM    ||
readonly DISPATCHER_HOOK="/etc/NetworkManager/dispatcher.d/90-cpisi-wifi-guard"                                       # | || [O.3] NM_DISP   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Exit Code Lattice | Z=0 T4_PINS ]---------------------------------------------------+ || [STD] O.4 T4    ||
# || | DOC: WHAT - Binds OmniCode T4 outcomes (`PROCEED`/`AWAIT`/`ROLLBACK`/`HALT`) onto POSIX exit codes `0`/`1`/`2`.  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Lets systemd `SuccessExitStatus=0` and `RestartPreventExitStatus=2` enforce deterministic recovery.  | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer constants referenced across Block 3 handlers, Block 4 audits & Block 5 dispatch.    | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Quad-State Exit Constants ]------------------------------------------------------------------------- | || [O.4.1] EXITS   ||
# || | - - [ Group O.4.1.a: T4 POSIX Exit Codes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
readonly EXIT_PROCEED=0                                                                                               # | || [O.4] EX_PRO    ||
readonly EXIT_AWAIT=0                                                                                                 # | || [O.4] EX_AWT    ||
readonly EXIT_ROLLBACK=1                                                                                              # | || [O.4] EX_RBK    ||
readonly EXIT_HALT=2                                                                                                  # | || [O.4] EX_HLT    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Watches home Wi-Fi quietly every minute so you stay off mobile hotspot data whenever    : || [O.5] HUMAN     ||
# ||   :   `TheTribe` is healthy, without touching or printing a single Wi-Fi password anywhere.                        : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Separates Layer-2 NetworkManager priority profiles from Layer-3 gateway health    : || [O.5] INTERMED  ||
# ||   :   and 2-tick RSSI rise-up hysteresis (`>=45%`) stored cleanly in `$XDG_RUNTIME_DIR/cpisi_wifi_guard.state`.    : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Governs `shell_opening.script` (`set -euo pipefail`, `LC_ALL=C`, zero    : || [O.5] ENGINE    ||
# ||   :   Python, zero PSK exposure) with single-PHY `ap0`/`wlp3s0` awareness ahead of Block 3 handler functions.      : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | strict_euo=true | python_allowed=false | wx_safe=false            : || [O.6] PROMISE   ||
# ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                 : || [O.6] PROMISE+  ||
# ||   : Equilibrium Confirmed: Strict latch, Wi-Fi tier pins & T4 exit codes locked ahead of Block 3 Body.             : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Wi-Fi Fall-Down & Rise-Up Handlers       | [Z:+1] BODY      || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Index | [B.1] Probes & State | [B.2] Hysteresis Check, Status & Systemd | [B.3] WHY & Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Workflow Map (class=shell_body.script | B.1..B.2 -> B.3) | Z=0 INDEX ]-----------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Non-secret nmcli/iw/ip probes, hysteresis state, check & systemd deployment.      | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Probes/State  : `wg_has_cmd`, state I/O, active conn, RSSI, L3 & phy#0 channels. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Ops Dispatch  : `wg_do_status`, `wg_do_check`, `wg_do_install_systemd`, router.  | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal  : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`.  | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Network Probes & Hysteresis State Helpers | Z=0 PROBES ]-------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Probes active wlp3s0 profile, RSSI signal, L3 gateway ping, phy#0 channels & hysteresis counters.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Isolates read-only host sensing from mutating switches so `--status` and `--self-test` stay pure.    | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses nmcli/iw/ip/ping with zero `--show-secrets` and atomic temp+mv updates for `$STATE_FILE`.       | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Utility, State, Signal, L3 & Single-PHY Channel Probes ]-------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, State Read/Write & Link Probes ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd tests whether a binary is resolvable on PATH without invoking it.                                # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to check.                                                                           # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero otherwise.                                                           # | || [B.1] DOC_HC3   ||
#   Invariants: Strictly non-mutating POSIX builtin check (`command -v`).                                             # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Rollback] when required POSIX utility is missing.                                             # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_RUN    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: wg_read_state loads rise_streak and l3_fail_streak integers safely from STATE_FILE.                            # | || [B.1] DOC_RS1   ||
#   Parameters: none (sets globals WG_RISE_STREAK and WG_L3_FAILS).                                                   # | || [B.1] DOC_RS2   ||
#   Returns / Exit Codes: 0 always; defaults missing or corrupt keys to 0.                                            # | || [B.1] DOC_RS3   ||
#   Invariants: Pure awk parse (never sources untrusted state files).                                                 # | || [B.1] DOC_RS4   ||
#   DAR: Corrupt state resets cleanly to 0 (`0:AWAIT` hysteresis floor).                                              # | || [B.1] DOC_RS5   ||
wg_read_state() {                                                                                                     # | || [B.1] FN_RS     ||
    WG_RISE_STREAK=0                                                                                                  # | || [B.1] RS_DEF1   ||
    WG_L3_FAILS=0                                                                                                     # | || [B.1] RS_DEF2   ||
    if [ -f "$STATE_FILE" ]; then                                                                                     # | || [B.1] RS_IF     ||
        local r_val f_val                                                                                             # | || [B.1] RS_LOC    ||
        r_val="$(awk -F= '$1=="rise_streak"{print $2; exit}' "$STATE_FILE" 2>/dev/null || true)"                      # | || [B.1] RS_R      ||
        f_val="$(awk -F= '$1=="l3_fail_streak"{print $2; exit}' "$STATE_FILE" 2>/dev/null || true)"                   # | || [B.1] RS_F      ||
        [[ "$r_val" =~ ^[0-9]+$ ]] && WG_RISE_STREAK="$r_val"                                                         # | || [B.1] RS_RV     ||
        [[ "$f_val" =~ ^[0-9]+$ ]] && WG_L3_FAILS="$f_val"                                                            # | || [B.1] RS_FV     ||
    fi                                                                                                                # | || [B.1] RS_FI     ||
}                                                                                                                     # | || [B.1] FN_RSE    ||
# DOC: wg_write_state atomically persists rise_streak and l3_fail_streak to STATE_FILE.                               # | || [B.1] DOC_WS1   ||
#   Parameters: $1 - rise_streak int; $2 - l3_fail_streak int.                                                        # | || [B.1] DOC_WS2   ||
#   Returns / Exit Codes: 0 on atomic write+rename, else non-zero.                                                    # | || [B.1] DOC_WS3   ||
#   Invariants: Skips writes under WG_DRY_RUN=1; zero secrets persisted.                                              # | || [B.1] DOC_WS4   ||
#   DAR: [E-LANG-0902 | Rollback] on unwritable runtime directory.                                                    # | || [B.1] DOC_WS5   ||
wg_write_state() {                                                                                                    # | || [B.1] FN_WS     ||
    [ "${WG_DRY_RUN:-0}" -eq 1 ] && return 0                                                                          # | || [B.1] WS_DRY    ||
    local tmp_f="${STATE_FILE}.tmp.$$"                                                                                # | || [B.1] WS_TMP    ||
    printf 'rise_streak=%d\nl3_fail_streak=%d\n' "${1:-0}" "${2:-0}" >"$tmp_f"                                        # | || [B.1] WS_PUT    ||
    mv -f "$tmp_f" "$STATE_FILE"                                                                                      # | || [B.1] WS_MV     ||
}                                                                                                                     # | || [B.1] FN_WSE    ||
# DOC: wg_active_conn prints the active NetworkManager connection profile on WIFI_IFACE.                              # | || [B.1] DOC_AC1   ||
#   Parameters: none (reads $WIFI_IFACE).                                                                             # | || [B.1] DOC_AC2   ||
#   Returns / Exit Codes: 0 always; prints empty string when disconnected or nmcli absent.                            # | || [B.1] DOC_AC3   ||
#   Invariants: Read-only nmcli query; never touches secrets.                                                         # | || [B.1] DOC_AC4   ||
#   DAR: Empty output signals disconnected L2 state (`0:AWAIT` rise-up candidate).                                    # | || [B.1] DOC_AC5   ||
wg_active_conn() {                                                                                                    # | || [B.1] FN_AC     ||
    shell_has_cmd nmcli || return 0                                                                                   # | || [B.1] AC_CMD    ||
    local raw=""                                                                                                      # | || [B.1] AC_RAW    ||
    raw="$(nmcli -t -f DEVICE,CONNECTION device 2>/dev/null || true)"                                                 # | || [B.1] AC_NM1    ||
    printf '%s\n' "$raw" | awk -F: -v d="$WIFI_IFACE" '$1==d{print $2; exit}' || true                                 # | || [B.1] AC_NM2    ||
}                                                                                                                     # | || [B.1] FN_ACE    ||
# DOC: wg_scan_signal prints the strongest visible RSSI percentage (0..100) for a target SSID.                        # | || [B.1] DOC_SS1   ||
#   Parameters: $1 - target SSID name.                                                                                # | || [B.1] DOC_SS2   ||
#   Returns / Exit Codes: 0 always; prints 0 when SSID is not visible.                                                # | || [B.1] DOC_SS3   ||
#   Invariants: Pure read-only nmcli wifi scan parse.                                                                 # | || [B.1] DOC_SS4   ||
#   DAR: Values < $RISE_MIN_SIGNAL hold rise-up cleanly at 0:AWAIT.                                                   # | || [B.1] DOC_SS5   ||
wg_scan_signal() {                                                                                                    # | || [B.1] FN_SS     ||
    local target="$1" best="0" raw="" prog='BEGIN{m=0} $1==s&&($2+0)>m{m=$2+0} END{print m}'                          # | || [B.1] SS_LOC    ||
    if shell_has_cmd nmcli; then                                                                                      # | || [B.1] SS_IF     ||
        raw="$(nmcli -t -f SSID,SIGNAL device wifi list ifname "$WIFI_IFACE" 2>/dev/null || true)"                    # | || [B.1] SS_NM1    ||
        best="$(printf '%s\n' "$raw" | awk -F: -v s="$target" "$prog")"                                               # | || [B.1] SS_NM2    ||
    fi                                                                                                                # | || [B.1] SS_FI     ||
    printf '%s\n' "${best:-0}"                                                                                        # | || [B.1] SS_OUT    ||
}                                                                                                                     # | || [B.1] FN_SSE    ||
# DOC: wg_probe_l3 verifies default gateway or public IP reachability over WIFI_IFACE.                                # | || [B.1] DOC_L31   ||
#   Parameters: none (probes default route on $WIFI_IFACE, fallback $L3_FALLBACK_IP).                                 # | || [B.1] DOC_L32   ||
#   Returns / Exit Codes: 0 when L3 responds, 1 when dead-gateway / blackhole detected.                               # | || [B.1] DOC_L33   ||
#   Invariants: Bounded 2s ICMP timeout; zero routing mutations.                                                      # | || [B.1] DOC_L34   ||
#   DAR: 3 consecutive failures trigger safe L3 fall-down to $FALLBACK_SSID.                                          # | || [B.1] DOC_L35   ||
wg_probe_l3() {                                                                                                       # | || [B.1] FN_L3     ||
    shell_has_cmd ping || return 0                                                                                    # | || [B.1] L3_PIN    ||
    local gw=""                                                                                                       # | || [B.1] L3_GW     ||
    if shell_has_cmd ip; then                                                                                         # | || [B.1] L3_IP     ||
        gw="$(ip route show dev "$WIFI_IFACE" default 2>/dev/null | awk '{print $3; exit}' || true)"                  # | || [B.1] L3_RT     ||
    fi                                                                                                                # | || [B.1] L3_FI     ||
    if [ -n "$gw" ] && ping -I "$WIFI_IFACE" -c 1 -W 2 "$gw" >/dev/null 2>&1; then                                    # | || [B.1] L3_P1     ||
        return 0                                                                                                      # | || [B.1] L3_OK1    ||
    fi                                                                                                                # | || [B.1] L3_F1     ||
    ping -I "$WIFI_IFACE" -c 1 -W 2 "$L3_FALLBACK_IP" >/dev/null 2>&1                                                 # | || [B.1] L3_P2     ||
}                                                                                                                     # | || [B.1] FN_L3E    ||
# DOC: wg_phy_channels prints active channel summary for wlp3s0 and ap0 on shared phy#0.                              # | || [B.1] DOC_PC1   ||
#   Parameters: none (reads `iw dev`).                                                                                # | || [B.1] DOC_PC2   ||
#   Returns / Exit Codes: 0 always; prints `iw=unavailable` when iw is absent.                                        # | || [B.1] DOC_PC3   ||
#   Invariants: Pure read-only radio inspection protecting FaithNet-HomeRoom ap0.                                     # | || [B.1] DOC_PC4   ||
#   DAR: Channel mismatch across shared phy#0 surfaces clearly in `--status`.                                         # | || [B.1] DOC_PC5   ||
wg_phy_channels() {                                                                                                   # | || [B.1] FN_PC     ||
    if ! shell_has_cmd iw; then                                                                                       # | || [B.1] PC_NOIW   ||
        printf 'iw=unavailable\n'                                                                                     # | || [B.1] PC_OUT0   ||
        return 0                                                                                                      # | || [B.1] PC_RET0   ||
    fi                                                                                                                # | || [B.1] PC_FI     ||
    local prog='/Interface /{i=$2} /channel /{printf "  phy_vif=%-8s channel=%s %s\n",i,$2,$3}'                       # | || [B.1] PC_AWK1   ||
    iw dev 2>/dev/null | awk "$prog" || true                                                                          # | || [B.1] PC_AWK2   ||
}                                                                                                                     # | || [B.1] FN_PCE    ||
# DOC: shell_probe_host_summary prints one-line read-only host Wi-Fi posture for emergence audit.                     # | || [B.1] DOC_HS1   ||
#   Parameters: none.                                                                                                 # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 always with non-empty ASCII summary line.                                                 # | || [B.1] DOC_HS3   ||
#   Invariants: Zero mutations; exercised by Block 4 `shell_emerge_check`.                                            # | || [B.1] DOC_HS4   ||
#   DAR: Empty stdout triggers [E-LANG-0904 | Halt] inside Block 4.                                                   # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local conn os_nm fmt='os=%s iface=%s active=%s primary=%s\n'                                                      # | || [B.1] HS_LOC    ||
    conn="$(wg_active_conn)"                                                                                          # | || [B.1] HS_CON    ||
    os_nm="$(uname -s)"                                                                                               # | || [B.1] HS_OS     ||
    printf "$fmt" "$os_nm" "$WIFI_IFACE" "${conn:-none}" "$PRIMARY_SSID"                                              # | || [B.1] HS_PR1    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Status, Hysteresis Check, Systemd Installer & Action Router | Z=0 OPS ]----------------+ || [STD] B.2 OPS   ||
# || | DOC: WHAT - Runs `--status`, flock-guarded `--check`, `--install-systemd` & `--self-test` cleanly.               | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Gives NetworkManager automatic rise-up back to TheTribe & safe L3 fall-down to iPhone hotspot.       | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Uses `flock -n` non-blocking lock, `--dry-run` no-mutation switch & quoted 5-Block systemd deploys.  | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Status, Watchdog Check, Systemd Deploy & CLI Action Router ]---------------------------------------- | || [B.2.1] HANDLER ||
# || | - - [ Group B.2.1.a: `wg_do_status`, `wg_do_check`, `wg_do_install_systemd` & `shell_run_action` ] - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: wg_do_status prints Wi-Fi priority ladder, active link, phy#0 channels & timer health.                         # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: 0 always (read-only status report).                                                         # | || [B.2] DOC_ST3   ||
#   Invariants: Zero mutations; zero Wi-Fi secret output.                                                             # | || [B.2] DOC_ST4   ||
#   DAR: Reports `0:AWAIT` cleanly when disconnected or on fallback hotspot.                                          # | || [B.2] DOC_ST5   ||
wg_do_status() {                                                                                                      # | || [B.2] FN_ST     ||
    wg_read_state                                                                                                     # | || [B.2] ST_RD     ||
    local conn tmr="inactive" disp="absent" f_tier f_hys                                                              # | || [B.2] ST_LOC    ||
    conn="$(wg_active_conn)"                                                                                          # | || [B.2] ST_CON    ||
    if shell_has_cmd systemctl; then                                                                                  # | || [B.2] ST_SY     ||
        tmr="$(systemctl --user is-active "$TIMER_NAME" 2>/dev/null || echo inactive)"                                # | || [B.2] ST_TM     ||
    fi                                                                                                                # | || [B.2] ST_FI     ||
    [ -x "$DISPATCHER_HOOK" ] && disp="installed"                                                                     # | || [B.2] ST_DS     ||
    f_tier='  Tiers       : T1=%s(100) | T2=%s(50) | T3=%s(10,metered)\n'                                             # | || [B.2] ST_F1     ||
    f_hys='  Hysteresis  : rise=%d/%d (>=%d%%)'                                                                       # | || [B.2] ST_F2     ||
    printf '=== CPI-SI Host Wi-Fi Fall-Down & Rise-Up Status ===\n'                                                   # | || [B.2] ST_H1     ||
    printf '  Interface   : %s (active=%s)\n' "$WIFI_IFACE" "${conn:-disconnected}"                                   # | || [B.2] ST_H2     ||
    printf "$f_tier" "$PRIMARY_SSID" "$SECONDARY_SSID" "$FALLBACK_SSID"                                               # | || [B.2] ST_H3     ||
    printf "$f_hys" "$WG_RISE_STREAK" "$RISE_HYSTERESIS" "$RISE_MIN_SIGNAL"                                           # | || [B.2] ST_H4     ||
    printf ' | l3_fails=%d/%d\n' "$WG_L3_FAILS" "$L3_FAIL_LIMIT"                                                      # | || [B.2] ST_H5     ||
    printf '  Watchdog    : timer=%s (%s) | nm_dispatcher=%s\n' "$TIMER_NAME" "$tmr" "$disp"                          # | || [B.2] ST_H7     ||
    wg_phy_channels                                                                                                   # | || [B.2] ST_PC     ||
    printf '[wifi-guard] STATUS READY (+1:PROCEED)\n'                                                                 # | || [B.2] ST_OK     ||
    return "$EXIT_PROCEED"                                                                                            # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: wg_do_check runs one flock-guarded hysteresis tick for rise-up or L3 fall-down.                                # | || [B.2] DOC_CK1   ||
#   Parameters: none (honors WG_DRY_RUN=1 for non-mutating check).                                                    # | || [B.2] DOC_CK2   ||
#   Returns / Exit Codes: 0 on healthy/await/switched, 1 on transient nmcli failure.                                  # | || [B.2] DOC_CK3   ||
#   Invariants: Never flaps on single blip; never disturbs FaithNet-HomeRoom ap0.                                     # | || [B.2] DOC_CK4   ||
#   DAR: Logs explicit `+1:CLEAR`, `0:AWAIT`, `RISE_UP`, or `FALL_DOWN` transition line.                              # | || [B.2] DOC_CK5   ||
wg_nm_up() {                                                                                                          # | || [B.2] FN_UP     ||
    nmcli connection up "$1" ifname "$WIFI_IFACE" >/dev/null 2>&1                                                     # | || [B.2] UP_RUN    ||
}                                                                                                                     # | || [B.2] FN_UPE    ||
# DOC: wg_do_check_inner runs unlocked hysteresis state machine for rise-up & L3 fall-down.                           # | || [B.2] DOC_CKI   ||
wg_do_check_inner() {                                                                                                 # | || [B.2] FN_CKI    ||
    wg_read_state                                                                                                     # | || [B.2] CKI_RD    ||
    local conn sig fb_sig next_rise next_l3 fmt                                                                       # | || [B.2] CKI_LOC   ||
    conn="$(wg_active_conn)"                                                                                          # | || [B.2] CKI_CON   ||
    if [ "$conn" = "$PRIMARY_SSID" ]; then                                                                            # | || [B.2] CKI_PRI   ||
        if wg_probe_l3; then                                                                                          # | || [B.2] CKI_L3O   ||
            wg_write_state 0 0                                                                                        # | || [B.2] CKI_W0    ||
            printf '[wifi-guard] +1:CLEAR primary=%s l3=ok\n' "$PRIMARY_SSID"                                         # | || [B.2] CKI_P0    ||
            return "$EXIT_PROCEED"                                                                                    # | || [B.2] CKI_R0    ||
        fi                                                                                                            # | || [B.2] CKI_FL3   ||
        next_l3=$((WG_L3_FAILS + 1))                                                                                  # | || [B.2] CKI_INC   ||
        if [ "$next_l3" -ge "$L3_FAIL_LIMIT" ]; then                                                                  # | || [B.2] CKI_LIM   ||
            fb_sig="$(wg_scan_signal "$FALLBACK_SSID")"                                                               # | || [B.2] CKI_FB    ||
            if [ "${fb_sig:-0}" -gt 0 ]; then                                                                         # | || [B.2] CKI_FOK   ||
                wg_write_state 0 0                                                                                    # | || [B.2] CKI_WFB   ||
                fmt='[wifi-guard] FALL_DOWN %s -> %s (l3_fails=%d sig=%s%%)\n'                                        # | || [B.2] CKI_PF1   ||
                printf "$fmt" "$PRIMARY_SSID" "$FALLBACK_SSID" "$next_l3" "$fb_sig"                                   # | || [B.2] CKI_PF2   ||
                if [ "${WG_DRY_RUN:-0}" -eq 0 ] && shell_has_cmd nmcli; then                                          # | || [B.2] CKI_DR1   ||
                    wg_nm_up "$FALLBACK_SSID" || return "$EXIT_ROLLBACK"                                              # | || [B.2] CKI_UP1   ||
                fi                                                                                                    # | || [B.2] CKI_DRF   ||
                return "$EXIT_PROCEED"                                                                                # | || [B.2] CKI_RFB   ||
            fi                                                                                                        # | || [B.2] CKI_FFI   ||
        fi                                                                                                            # | || [B.2] CKI_LFI   ||
        wg_write_state 0 "$next_l3"                                                                                   # | || [B.2] CKI_WL3   ||
        fmt='[wifi-guard] 0:AWAIT primary=%s l3_fails=%d/%d\n'                                                        # | || [B.2] CKI_PL1   ||
        printf "$fmt" "$PRIMARY_SSID" "$next_l3" "$L3_FAIL_LIMIT"                                                     # | || [B.2] CKI_PL3   ||
        return "$EXIT_AWAIT"                                                                                          # | || [B.2] CKI_RL3   ||
    fi                                                                                                                # | || [B.2] CKI_EPR   ||
    if [ "${WG_DRY_RUN:-0}" -eq 0 ] && shell_has_cmd nmcli; then                                                      # | || [B.2] CKI_RSC   ||
        nmcli device wifi rescan ifname "$WIFI_IFACE" >/dev/null 2>&1 || true                                         # | || [B.2] CKI_RS2   ||
    fi                                                                                                                # | || [B.2] CKI_RSF   ||
    sig="$(wg_scan_signal "$PRIMARY_SSID")"                                                                           # | || [B.2] CKI_SIG   ||
    if [ "${sig:-0}" -ge "$RISE_MIN_SIGNAL" ]; then                                                                   # | || [B.2] CKI_SOK   ||
        next_rise=$((WG_RISE_STREAK + 1))                                                                             # | || [B.2] CKI_RIN   ||
        if [ "$next_rise" -ge "$RISE_HYSTERESIS" ]; then                                                              # | || [B.2] CKI_HOK   ||
            wg_write_state 0 0                                                                                        # | || [B.2] CKI_WR0   ||
            fmt='[wifi-guard] RISE_UP %s -> %s (sig=%s%% ticks=%d)\n'                                                 # | || [B.2] CKI_PR1   ||
            printf "$fmt" "${conn:-none}" "$PRIMARY_SSID" "$sig" "$next_rise"                                         # | || [B.2] CKI_PR2   ||
            if [ "${WG_DRY_RUN:-0}" -eq 0 ] && shell_has_cmd nmcli; then                                              # | || [B.2] CKI_DR2   ||
                wg_nm_up "$PRIMARY_SSID" || return "$EXIT_ROLLBACK"                                                   # | || [B.2] CKI_UP2   ||
            fi                                                                                                        # | || [B.2] CKI_DF2   ||
            return "$EXIT_PROCEED"                                                                                    # | || [B.2] CKI_RR0   ||
        fi                                                                                                            # | || [B.2] CKI_HFI   ||
        wg_write_state "$next_rise" 0                                                                                 # | || [B.2] CKI_WRN   ||
        fmt='[wifi-guard] 0:AWAIT rise_streak=%d/%d primary=%s sig=%s%%\n'                                            # | || [B.2] CKI_PRN   ||
        printf "$fmt" "$next_rise" "$RISE_HYSTERESIS" "$PRIMARY_SSID" "$sig"                                          # | || [B.2] CKI_PR3   ||
        return "$EXIT_AWAIT"                                                                                          # | || [B.2] CKI_RAN   ||
    fi                                                                                                                # | || [B.2] CKI_SFI   ||
    wg_write_state 0 0                                                                                                # | || [B.2] CKI_W00   ||
    fmt='[wifi-guard] 0:AWAIT active=%s primary_sig=%s%% (<%d%%)\n'                                                   # | || [B.2] CKI_PA1   ||
    printf "$fmt" "${conn:-none}" "${sig:-0}" "$RISE_MIN_SIGNAL"                                                      # | || [B.2] CKI_PA2   ||
    return "$EXIT_AWAIT"                                                                                              # | || [B.2] CKI_RA0   ||
}                                                                                                                     # | || [B.2] FN_CKIE   ||
# DOC: wg_do_check acquires non-blocking flock around wg_do_check_inner to prevent overlaps.                          # | || [B.2] DOC_CKW   ||
wg_do_check() {                                                                                                       # | || [B.2] FN_CK     ||
    if shell_has_cmd flock; then                                                                                      # | || [B.2] CK_FLK    ||
        (                                                                                                             # | || [B.2] CK_SUB1   ||
            flock -n 9 || { printf '[wifi-guard] 0:AWAIT lock busy\n'; exit 0; }                                      # | || [B.2] CK_FLK2   ||
            wg_do_check_inner                                                                                         # | || [B.2] CK_CALL   ||
        ) 9>"$LOCK_FILE"                                                                                              # | || [B.2] CK_SUB2   ||
        return $?                                                                                                     # | || [B.2] CK_RET    ||
    fi                                                                                                                # | || [B.2] CK_FI     ||
    wg_do_check_inner                                                                                                 # | || [B.2] CK_FB     ||
}                                                                                                                     # | || [B.2] FN_CKE    ||
# DOC: wg_do_install_systemd deploys 5-Block service/timer units & optional NM dispatcher hook.                       # | || [B.2] DOC_IS1   ||
#   Parameters: none (reads Track 7 infra/systemd/cpisi-wifi-guard.{service,timer}).                                  # | || [B.2] DOC_IS2   ||
#   Returns / Exit Codes: 0 on deploy+enable, 1 on missing units.                                                     # | || [B.2] DOC_IS3   ||
#   Invariants: Copies verbatim 5-Block unit files; adds global NM hook when sudo -n works.                           # | || [B.2] DOC_IS4   ||
#   DAR: [E-LANG-0902 | Rollback] when Track 7 systemd units are missing.                                             # | || [B.2] DOC_IS5   ||
wg_install_dispatcher() {                                                                                             # | || [B.2] FN_ID     ||
    local l1='#!/usr/bin/env bash' l2='set -euo pipefail' h="$DISPATCHER_HOOK"                                        # | || [B.2] ID_L12    ||
    local l3="[ \"\${1:-}\" = \"$WIFI_IFACE\" ] || exit 0"                                                            # | || [B.2] ID_L3     ||
    local l4='case "${2:-}" in down|connectivity-change)'                                                             # | || [B.2] ID_L4     ||
    local scr="$SHELL_SCRIPT_DIR/cpi_si_wifi_guard.sh"                                                                # | || [B.2] ID_SCR    ||
    local l5="  runuser -u \"$USER\" -- bash \"$scr\" --check || true ;;"                                             # | || [B.2] ID_L5     ||
    local l6='esac'                                                                                                   # | || [B.2] ID_L6     ||
    printf '%s\n' "$l1" "$l2" "$l3" "$l4" "$l5" "$l6" | sudo -n tee "$h" >/dev/null                                   # | || [B.2] ID_TEE    ||
    sudo -n chmod 0755 "$h"                                                                                           # | || [B.2] ID_CHM    ||
    printf '[SYSTEMD] Installed global NM dispatcher hook: %s\n' "$h"                                                 # | || [B.2] ID_GLB    ||
}                                                                                                                     # | || [B.2] FN_IDE    ||
# DOC: wg_do_install_systemd deploys 5-Block service/timer units & optional NM dispatcher hook.                       # | || [B.2] DOC_ISW   ||
wg_do_install_systemd() {                                                                                             # | || [B.2] FN_IS     ||
    local src_svc="$T7_DIR/infra/systemd/$SERVICE_NAME"                                                               # | || [B.2] IS_SRC1   ||
    local src_tmr="$T7_DIR/infra/systemd/$TIMER_NAME"                                                                 # | || [B.2] IS_SRC2   ||
    if [ ! -f "$src_svc" ] || [ ! -f "$src_tmr" ]; then                                                               # | || [B.2] IS_CHK    ||
        printf '[wifi-guard] missing 5-Block units\n' >&2                                                             # | || [B.2] IS_ERR    ||
        return "$EXIT_ROLLBACK"                                                                                       # | || [B.2] IS_RB     ||
    fi                                                                                                                # | || [B.2] IS_FI     ||
    mkdir -p "$SYSTEMD_USER_DIR"                                                                                      # | || [B.2] IS_MKD    ||
    cp -f "$src_svc" "$SYSTEMD_USER_DIR/$SERVICE_NAME"                                                                # | || [B.2] IS_CP1    ||
    cp -f "$src_tmr" "$SYSTEMD_USER_DIR/$TIMER_NAME"                                                                  # | || [B.2] IS_CP2    ||
    systemctl --user daemon-reload                                                                                    # | || [B.2] IS_RLD    ||
    systemctl --user enable --now "$TIMER_NAME"                                                                       # | || [B.2] IS_ENB    ||
    systemctl --user is-active "$TIMER_NAME"                                                                          # | || [B.2] IS_ACT    ||
    if sudo -n true 2>/dev/null; then                                                                                 # | || [B.2] IS_SUD    ||
        wg_install_dispatcher                                                                                         # | || [B.2] IS_DSP    ||
    fi                                                                                                                # | || [B.2] IS_SFI    ||
    printf '[SYSTEMD] Installed & enabled 5-Block %s in %s\n' "$TIMER_NAME" "$SYSTEMD_USER_DIR"                       # | || [B.2] IS_OK     ||
    return "$EXIT_PROCEED"                                                                                            # | || [B.2] IS_RET    ||
}                                                                                                                     # | || [B.2] FN_ISE    ||
# DOC: shell_run_action routes CLI flags cleanly across status, check, self-test, audit & install.                    # | || [B.2] DOC_RA1   ||
#   Parameters: $1 - CLI mode flag; optional $2 `--dry-run`.                                                          # | || [B.2] DOC_RA2   ||
#   Returns / Exit Codes: 0 (Proceed/Await), 1 (Rollback), or 2 (Halt on unknown option).                             # | || [B.2] DOC_RA3   ||
#   Invariants: Zero eval; explicit case allowlist only.                                                              # | || [B.2] DOC_RA4   ||
#   DAR: Unknown flags return $EXIT_HALT (2) cleanly.                                                                 # | || [B.2] DOC_RA5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_RA     ||
    local mode="${1:---status}" use_msg                                                                               # | || [B.2] RA_MOD    ||
    use_msg='Usage: cpi_si_wifi_guard.sh [--status|--check|--dry-run|--self-test|--install-systemd]'                  # | || [B.2] RA_UM     ||
    WG_DRY_RUN=0                                                                                                      # | || [B.2] RA_DR0    ||
    [ "${2:-}" = "--dry-run" ] && WG_DRY_RUN=1                                                                        # | || [B.2] RA_DR1    ||
    case "$mode" in                                                                                                   # | || [B.2] RA_CS     ||
        --status) wg_do_status ;;                                                                                     # | || [B.2] RA_ST     ||
        --check) wg_do_check ;;                                                                                       # | || [B.2] RA_CK     ||
        --dry-run) WG_DRY_RUN=1; wg_do_check ;;                                                                       # | || [B.2] RA_DR     ||
        --self-test|--self-audit) shell_proof_sheet ;;                                                                # | || [B.2] RA_AT     ||
        --install-systemd) wg_do_install_systemd ;;                                                                   # | || [B.2] RA_IS     ||
        --help|-h) printf '%s\n' "$use_msg"; return "$EXIT_AWAIT" ;;                                                  # | || [B.2] RA_HP     ||
        *) printf '[wifi-guard] unknown flag: %s\n' "$mode" >&2; return "$EXIT_HALT" ;;                               # | || [B.2] RA_DF     ||
    esac                                                                                                              # | || [B.2] RA_CE     ||
}                                                                                                                     # | || [B.2] FN_RAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Keeps Wi-Fi switching calm and invisible -- resisting brief blips while bringing you    : || [B.3] HUMAN     ||
# ||   :   back home to `TheTribe` automatically as soon as your home router returns strongly.                          : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Separates non-mutating probes (`wg_active_conn`, `wg_scan_signal`, `wg_probe_l3`, : || [B.3] INTERMED  ||
# ||   :   `wg_phy_channels`) from flock-guarded transitions (`wg_do_check`) and verbatim 5-Block unit deployment.      : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Governs `shell_body.script` with zero Python, zero `eval`, zero PSK      : || [B.3] ENGINE    ||
# ||   :   access, atomic state persistence, and clean single-PHY coexistence with `ap0` (`FaithNet-HomeRoom`).         : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | zero_eval=true             : || [B.3] CONTRACT  ||
# ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                  : || [B.3] CONTRACT+ ||
# ||   : Operational Wi-Fi probes, hysteresis engine & systemd installer locked; yielding baton to Block 4 Audit Bench. : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Wi-Fi Guard Shell QA Bench | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Shell Audit Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]---------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Non-destructive pin check, POSIX binary check, emergence & Proof Sheet bench.   | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` locks Rev 5, zero-Python & Track 7 paths.    | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirms all required POSIX binaries exist.   | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State POSIX exits `0/1/2` + `DAR_MAP 1..4` repair table.    | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Emergence    : `shell_emerge_check` confirms read-only host Wi-Fi summary.      | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : `shell_proof_sheet` runs `1x` & emits VALID+SOUND T4 verdict.    | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin & Hysteresis Bounds Verification) | Z=0 ALWAYS_PASS ]---+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies Rev 5, zero-Python lock, positive hysteresis bounds, script directory & Track 7 root.       | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops misconfigured paths or zero-threshold hysteresis from causing rapid Wi-Fi interface flapping.  | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Non-mutating predicate returning `$EXIT_PROCEED` (0) or `$EXIT_HALT` (2) before any network action.  | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin & Hysteresis Boundary Check (`shell_verify_pins`) ]-------------------------------------- | || [A.1.1] VERIFY  ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins checks Rev 5, zero-Python policy, Track 7 root & hysteresis caps.                            # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins).                                                                # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $EXIT_HALT (2) on invariant drift.                                           # | || [A.1] DOC_VP3   ||
#   Invariants: Strictly read-only preflight check before any nmcli or systemd call.                                  # | || [A.1] DOC_VP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on pin or hysteresis bound corruption.                                  # | || [A.1] DOC_VP5   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$EXIT_HALT"                                                           # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$EXIT_HALT"                                                      # | || [A.1] VP_PY     ||
    [ "$RISE_HYSTERESIS" -ge 1 ] && [ "$L3_FAIL_LIMIT" -ge 1 ] || return "$EXIT_HALT"                                 # | || [A.1] VP_HYS    ||
    [ -d "$SHELL_SCRIPT_DIR" ] && [ -d "$T7_DIR" ] || return "$EXIT_HALT"                                             # | || [A.1] VP_T7     ||
    return "$EXIT_PROCEED"                                                                                            # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 NEVER_FAIL ]----------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks every binary listed in `SHELL_REQUIRED_BINS` is executable on `PATH` without mutating disk.   | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Catches missing POSIX tools early before background systemd watchdog checks begin.                   | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Temporarily binds `local IFS=' '` to iterate `SHELL_REQUIRED_BINS` via `shell_has_cmd`.              | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Missing-Tool Self-Audit (`shell_self_audit`) ]------------------------------------------ | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
# DOC: shell_self_audit verifies pins and confirms every required POSIX binary exists.                                # | || [A.2] DOC_SA1   ||
#   Parameters: none (iterates $SHELL_REQUIRED_BINS with space IFS).                                                  # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on clear, 1 on missing binary, 2 on pin drift.                                            # | || [A.2] DOC_SA3   ||
#   Invariants: Strictly non-mutating; writes diagnostics only to stderr.                                             # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] on missing tool; [E-LANG-0904 | Halt] on pin drift.                                 # | || [A.2] DOC_SA5   ||
shell_self_audit() {                                                                                                  # | || [A.2] FN_SA     ||
    shell_verify_pins || return "$EXIT_HALT"                                                                          # | || [A.2] SA_VP     ||
    local tool IFS=' '                                                                                                # | || [A.2] SA_LOC    ||
    for tool in $SHELL_REQUIRED_BINS; do                                                                              # | || [A.2] SA_FOR    ||
        if ! shell_has_cmd "$tool"; then                                                                              # | || [A.2] SA_CHK    ||
            printf '[wifi-guard:audit] missing required binary: %s\n' "$tool" >&2                                     # | || [A.2] SA_ERR    ||
            return "$EXIT_ROLLBACK"                                                                                   # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$EXIT_PROCEED"                                                                                            # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every Wi-Fi check or unit failure directly to the chamber owning the fix (`O1..B2`, `A2`).      | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and systemd `SuccessExitStatus`.   | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=pin_or_hyst_drift | res=R20 | restore=check O.3 pins    | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=missing_bin_unit  | res=R10 | restore=check POSIX/unit  | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/nm   | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly ahead of systemd or operator dispatch.        | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Runs `shell_emerge_check()` with zero filesystem writes and returns `0` or `EXIT_ROLLBACK`.          | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Read-Only Emergence Check (`shell_emerge_check`) ]------------------------------------- | || [A.4.1] EMERGE  ||
# || | - - [ Group A.4.1.a: `shell_emerge_check` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
# DOC: shell_emerge_check verifies non-empty host Wi-Fi summary output without disk writes.                           # | || [A.4] DOC_EM1   ||
#   Parameters: none.                                                                                                 # | || [A.4] DOC_EM2   ||
#   Returns / Exit Codes: 0 on non-empty summary, else $EXIT_ROLLBACK (1).                                            # | || [A.4] DOC_EM3   ||
#   Invariants: Zero filesystem writes; tests Block 2 + Block 3 composition live.                                     # | || [A.4] DOC_EM4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on failed emergence proof.                                              # | || [A.4] DOC_EM5   ||
shell_emerge_check() {                                                                                                # | || [A.4] FN_EM     ||
    local summary                                                                                                     # | || [A.4] EM_LOC    ||
    summary="$(shell_probe_host_summary)"                                                                             # | || [A.4] EM_RUN    ||
    [ -n "$summary" ] || return "$EXIT_ROLLBACK"                                                                      # | || [A.4] EM_CHK    ||
    return "$EXIT_PROCEED"                                                                                            # | || [A.4] EM_OK     ||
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
    return "$EXIT_PROCEED"                                                                                            # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Passing `--self-test` verifies tools and paths safely without touching Wi-Fi links.     : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet`, powering systemd `ExecCondition=--self-test` ahead of every 60s check pass.      : || [A.6] INTERMED+ ||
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
# || | - [class]   shell_closing.script : Wi-Fi guardian readiness check, T4 exit projector, `main "$@"` & 3rd witness. | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether Wi-Fi guardian is cleared for dispatch.          | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no `nmcli` transition or systemd deploy runs when POSIX tools or Track 7 paths drift.        | || [C.1] DOC_WHY   ||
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
# || | DOC: WHY  - Keeps Wi-Fi watchdog logs aligned with Rust `omnicheck` and Go `omni` T4 verdict vocabulary.         | || [C.2] DOC_WHY   ||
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
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=WIFI_GUARD_CONDUCTOR_OK       | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows test harnesses to `source` helpers cleanly while direct runs pass through preflight first.    | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of bounded Wi-Fi guard dispatch.                                 # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - caller CLI arguments (defaults $1 to `--status`).                                                # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: 0 (Proceed/Await), 1 (Rollback), or 2 (Halt).                                               # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe; invoked directly only when BASH_SOURCE[0] == $0.                                         # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.4] DOC_MN5   ||
main() {                                                                                                              # | || [C.4] FN_MN     ||
    shell_is_ready || return $?                                                                                       # | || [C.4] MN_RDY    ||
    shell_run_action "${1:---status}" "${2:-}"                                                                        # | || [C.4] MN_ACT    ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    main "$@"                                                                                                         # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Keeps your laptop reliably on `TheTribe`, switches safely when internet dies, and       : || [C.5] HUMAN     ||
# ||   :   returns home automatically without touching a single Wi-Fi password.                                         : || [C.5] HUMAN+    ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so harnesses can source probes   : || [C.5] INTERMED  ||
# ||   :   cleanly while systemd `ExecCondition=--self-test` verifies Block 4 ahead of every 60s hysteresis check.      : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Primary `TheTribe` healthy, clean rise-up/fall-down, or systemd install ok. : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Hysteresis counting, `--dry-run`, `--status`, or lock busy resting cleanly. : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing tool, missing 5-Block unit, or failed nmcli transition exits `1`.   : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken Track 7 root, or unknown CLI flag halts closed (`2`).     : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Isaiah 9:4 (open:WEB) [C73.98[0-0++]]                                                     : || [C.5] 3RD_KEY   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
