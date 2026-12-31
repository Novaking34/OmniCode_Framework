#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Mode B Clean-Room Parity Harness        | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SHELL SUBCLASS DISPATCH (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional shell/runner drawer.         | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> isolated /tmp Mode B workspace parity staging & Cargo verifier.  | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & Shell Script Lineage ([MIN/REQ]) ]-------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          <TRACK 7>/infra/scripts/verify_omnicheck_mode_b.sh                                                | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.track7.infra.scripts.verify_omnicheck_mode_b                                             | || [M.2] ID        ||
# || | @group         track7.infra.scripts                                                                              | || [M.2] GROUP     ||
# || | @layer         Track 7 Layer 3 (Rank 3) - Clean-Room Mode B Parity Staging & Cargo Harness                       | || [M.2] LAYER     ||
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
# || | @system        OmniCode Track 7 Operational Verification Harness (Mode B Public Parity Runner)                   | || [M.4] SYSTEM    ||
# || | @role          Stage Cipher-Free /tmp Parity Workspace, Build Mode B Bins & Verify All 1287 Public Rust Tests    | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | strict `set -euo pipefail` | 7-bit ASCII LF          | || [M.5] PROFILE   ||
# || | @scale         O(1) symlink parity stage + isolated /tmp Cargo Mode B build and 7-binary test suite              | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/self-audit | IDEAL=stage-only | MAX=full-1287-mode-b-verify           | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script zero_python:true bare_line1_shebang:true                          | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: CLI flags | uses: POSIX tools, cargo, rustc | out: isolated /tmp Mode B report & exit 0..2    | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero host target/repo mutation.  | || [M.6] INVAR 2   ||
# || |                3. Stages strictly public parity anchors, strips cipher.rs, excludes crate target/, cleans /tmp.  | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv Psalms 100:5                                                                                    : || [Z:-1] KJV (0)  ||
# ||   :   "For the LORD is good; his mercy is everlasting; and his truth endureth to all generations."                 : || [Z:-1] KJV_TXT  ||
# ||   :   [C63.204[+00+-]]                                                                                             : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web 2 Chronicles 31:20                                                                              : || [Z:-1] WEB (+1) ||
# ||   :   "Thus did Hezekiah throughout all Judah; and he worked that which was good and right and faithful before     : || [Z:-1] WEB_TXT  ||
# ||   :    Yahweh his God." [C48.212[+0+0+]]                                                                           : || [Z:-1] LIGHT    ||
# ||   : @principle     Faithful Mode B verification proves public workspace parity cleanly without touching secrets    : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:2fa8b32256114e614fe6c644:4027123f078ad4a590b9948eb0069126fd7c1ca72414a154       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Runs one safe command to verify public Mode B `omnicheck` in a clean temp folder      : || [M.8] HUMAN     ||
# ||   :     without ever touching your local cipher key or leaving stray temporary build folders behind.               : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Stages exact repo symlink parity for Track 0..7, copies `validator/omnicheck`   : || [M.8] INTERMED  ||
# ||   :     without `target/` or `cipher.rs`, builds Mode B binaries, and runs all 1287 public Cargo tests cleanly.    : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Rank 3 `shell_metadata.script` (`wx_safe=false`)     : || [M.8] ENGINE    ||
# ||   :     swept natively by `omnicheck track` & invoked via `make mode-b` / `omni mode-b` to seal Mode B CI parity.  : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, zero-Python contract & V2 witness locked; yielding Static X to Block 2.     : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Mode B Parity Harness Intake      | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Shell Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : Operational Mode B parity staging & isolated Cargo verification harness.       | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & user-local `PATH`.    | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX/Cargo utilities and forbids durable Python.          | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, repo/Track 7 paths, `EXPECTED_MODE_B_TESTS=1287` & default.     | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & PATH Pin | Z=0 THRESHOLD ]--------------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C` & prepends user-local Cargo/Go bins.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Prevents unset vars, masked pipe failures, locale sort drift & missing `$HOME/.cargo/bin` in shells. | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving paths or staging isolated Mode B mirrors.        | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Locale & User Toolchain PATH ]--------------------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & Deterministic PATH ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
for _p in "$HOME/.cargo/bin" "$HOME/.local/go/bin" "$HOME/.local/bin"; do                                             # | || [O.1] PATH_LP   ||
    if [ -d "$_p" ] && [[ ":$PATH:" != *":$_p:"* ]]; then                                                             # | || [O.1] PATH_CHK  ||
        export PATH="$_p:$PATH"                                                                                       # | || [O.1] PATH_ADD  ||
    fi                                                                                                                # | || [O.1] PATH_FI   ||
done                                                                                                                  # | || [O.1] PATH_END  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX & Rust Utility Airlock | Z=0 FIREWALL ]-----------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks required POSIX/Rust tools (`awk`..`rustc`) and forbids durable Python dependencies.            | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves OmniCode's Four-Language Line in the Sand across local, cloud, and CI Linux/macOS shells.  | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before staging begins.         | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Required Binary Policy Flags ]-------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk cp grep ln mktemp rm sed uname cargo rustc"                                         # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Workspace Path & Mode Pins | Z=0 PINS ]-----------------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, repo/Track 7 paths, expected Mode B test count (`1287`) & default `--verify` mode.      | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps parity staging and Cargo execution relocatable regardless of caller current working directory. | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Derives `SHELL_SCRIPT_DIR` & `REPO_ROOT` (`../../../..`) via quoted `cd`/`dirname`/`pwd` readonly.   | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Anchors & Expected Count ]-------------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path & Verification Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
readonly SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                             # | || [O.3] SCR_DIR   ||
readonly REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/../../../.." && pwd)"                                                     # | || [O.3] REPO_RT   ||
readonly OMNI_ROOT="$REPO_ROOT/omnicode"                                                                              # | || [O.3] OMNI_RT   ||
readonly T7_REL="<TRACK 7> : {Toolchain, Validation, Ops & Publishing}"                                               # | || [O.3] T7_REL    ||
readonly T7_DIR="$OMNI_ROOT/$T7_REL"                                                                                  # | || [O.3] T7_DIR    ||
readonly CRATE_DIR="$T7_DIR/validator/omnicheck"                                                                      # | || [O.3] CRATE_DR  ||
readonly EXPECTED_MODE_B_TESTS=1287                                                                                   # | || [O.3] EXP_CNT   ||
readonly SHELL_DEFAULT_MODE="--verify"                                                                                # | || [O.3] DEF_MODE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives callers, CI runners, and Makefiles one uniform exit taxonomy across every Big House script.    | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer exit codes and verdict labels consumed by Block 4 proofs and Block 5 closing gate.  | || [O.4] DOC_HOW   ||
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
# ||   : For Everyday Builders: Turns on strict shell safety stops and locks repo paths before touching `/tmp`.         : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Separates `set -euo pipefail`, tool airlock, readonly workspace pins, and T4 exit : || [O.5] INTERMED  ||
# ||   :   codes cleanly in Block 2 so Block 3 staging & Cargo functions stay concise and zero-side-effect on source.   : || [O.5] INTERMED+ ||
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
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mode B Staging & Cargo Verifier             | [Z:+1] BODY   || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Parity Stager & Verifier | [B.3] Tri-Aud WHY & Contract      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Shell Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure probes (`B.1`) + Mode B parity staging & Cargo harness (`B.2`); zero top.    | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `shell_probe_host_summary`, `link_if_present`. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `stage_mode_b_workspace`, `verify_mode_b_*`, `shell_run_*`.     | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host, Command & Symlink Helpers | Z=0 PROBES ]-----------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Probes PATH tools (`shell_has_cmd`), summarizes host mode & links existing public parity anchors.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps read-only checks side-effect-free while factoring symlink staging cleanly under 100 columns.   | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v`, `uname -s`, and guarded `ln -s` with zero external or Python dependencies.  | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Summary & Guarded Link Helpers ]---------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `shell_probe_host_summary` & `link_if_present` ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
# DOC: shell_has_cmd checks whether a POSIX or Rust command exists on PATH cleanly.                                   # | || [B.1] DOC_HC1   ||
#   Parameters: $1 - command name to look up via `command -v`.                                                        # | || [B.1] DOC_HC2   ||
#   Returns / Exit Codes: 0 when found, non-zero when missing.                                                        # | || [B.1] DOC_HC3   ||
#   Invariants: Pure read-only lookup; suppresses stdout/stderr cleanly.                                              # | || [B.1] DOC_HC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] when required binary is absent.                                     # | || [B.1] DOC_HC5   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
# DOC: shell_probe_host_summary prints a one-line read-only host, repo & mode summary.                                # | || [B.1] DOC_HS1   ||
#   Parameters: none (reads readonly SHELL_INTERFACE_REV, REPO_ROOT & CRATE_DIR).                                     # | || [B.1] DOC_HS2   ||
#   Returns / Exit Codes: 0 on stdout print; never mutates disk or environment.                                       # | || [B.1] DOC_HS3   ||
#   Invariants: Pure POSIX `uname -s` + `printf`; zero Python or external deps.                                       # | || [B.1] DOC_HS4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if empty output fails A.4 emergence check.                              # | || [B.1] DOC_HS5   ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name host_mode                                                                                           # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    if [ -f "$CRATE_DIR/src/scripture/cipher.rs" ]; then                                                              # | || [B.1] HS_IF     ||
        host_mode="mode_a_cipher_present"                                                                             # | || [B.1] HS_MA     ||
    else                                                                                                              # | || [B.1] HS_EL     ||
        host_mode="mode_b_public"                                                                                     # | || [B.1] HS_MB     ||
    fi                                                                                                                # | || [B.1] HS_FI     ||
    local fmt='rev=%s os=%s host_mode=%s repo=%s\n'                                                                   # | || [B.1] HS_FMT    ||
    printf "$fmt" "$SHELL_INTERFACE_REV" "$os_name" "$host_mode" "$REPO_ROOT"                                         # | || [B.1] HS_OUT    ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
# DOC: link_if_present creates a read-only symlink when source path exists on disk.                                   # | || [B.1] DOC_LP1   ||
#   Parameters: $1 - source absolute path; $2 - destination symlink path.                                             # | || [B.1] DOC_LP2   ||
#   Returns / Exit Codes: 0 always when source absent or symlink succeeds.                                            # | || [B.1] DOC_LP3   ||
#   Invariants: Never copies or mutates source targets; skips absent optional files.                                  # | || [B.1] DOC_LP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on symlink target creation failure.                                     # | || [B.1] DOC_LP5   ||
link_if_present() {                                                                                                   # | || [B.1] FN_LP     ||
    if [ -e "$1" ] || [ -L "$1" ]; then                                                                               # | || [B.1] LP_CHK    ||
        ln -s "$1" "$2"                                                                                               # | || [B.1] LP_LN     ||
    fi                                                                                                                # | || [B.1] LP_FI     ||
}                                                                                                                     # | || [B.1] FN_LPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Mode B Workspace Stager & Isolated Cargo Verifier | Z=0 WORKFLOW ]---------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Stages public Mode B parity tree in `/tmp`, strips `cipher.rs`, builds bins & runs 1287 Cargo tests. | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Gives CI, remote agents & local developers deterministic Mode B verification with zero repo dirt.    | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Copies strictly crate sources (skipping stale `target/`), links Tracks 0..7 & verifies test counts.  | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Parity Stager, Isolated Cargo Runner & CLI Action Dispatcher ]-------------------------------------- | || [B.2.1] WORK    ||
# || | - - [ Group B.2.1.a: `stage_mode_b_workspace`, `verify_mode_b_*` & `shell_run_*` ] - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: stage_mode_b_workspace constructs a cipher-free Mode B repo parity tree in $1.                                 # | || [B.2] DOC_SM1   ||
#   Parameters: $1 - target staging directory path (created if missing).                                              # | || [B.2] DOC_SM2   ||
#   Returns / Exit Codes: 0 on verified cipher-free parity stage, 1/2 on error.                                       # | || [B.2] DOC_SM3   ||
#   Invariants: Excludes .env, _INCOMING, _PHONE_REVIEW, crate target/ & cipher.rs.                                   # | || [B.2] DOC_SM4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] if cipher.rs survives in staged crate.                                  # | || [B.2] DOC_SM5   ||
stage_mode_b_workspace() {                                                                                            # | || [B.2] FN_SM     ||
    local stage_root="${1:-}"                                                                                         # | || [B.2] SM_ARG    ||
    if [ -z "$stage_root" ]; then                                                                                     # | || [B.2] SM_CHK    ||
        printf '[mode-b:error] stage_mode_b_workspace requires a target directory\n' >&2                              # | || [B.2] SM_ERR    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] SM_RB     ||
    fi                                                                                                                # | || [B.2] SM_FI     ||
    local stage_omni="$stage_root/omnicode"                                                                           # | || [B.2] SM_OM     ||
    local stage_t7="$stage_omni/$T7_REL"                                                                              # | || [B.2] SM_T7     ||
    local stage_val="$stage_t7/validator"                                                                             # | || [B.2] SM_VL     ||
    local stage_crate="$stage_val/omnicheck"                                                                          # | || [B.2] SM_CR     ||
    mkdir -p "$stage_crate"                                                                                           # | || [B.2] SM_MK     ||
    local item                                                                                                        # | || [B.2] SM_IT     ||
    local root_items=(                                                                                                # | || [B.2] SM_R0     ||
        "![.agents]" ".adocweave.toml" ".agents" ".devcontainer" ".env.example"                                       # | || [B.2] SM_R1     ||
        ".github" ".gitignore" ".gitmodules" ".links" ".markdownlint.json"                                            # | || [B.2] SM_R2     ||
        "AGENTS.md" "Cargo.lock" "Cargo.toml" "FaithNet" "Makefile" "README.md"                                       # | || [B.2] SM_R3     ||
        "Tenebris-and-Lux" "docs" "manifest.omni" "manifest.tape" "storage"                                           # | || [B.2] SM_R4     ||
    )                                                                                                                 # | || [B.2] SM_RE     ||
    for item in "${root_items[@]}"; do                                                                                # | || [B.2] SM_RLP    ||
        link_if_present "$REPO_ROOT/$item" "$stage_root/$item"                                                        # | || [B.2] SM_RLN    ||
    done                                                                                                              # | || [B.2] SM_REND   ||
    local omni_items=(                                                                                                # | || [B.2] SM_O0     ||
        ".[open-source-era]" ".agents" ".cargo" ".clangd" "Makefile"                                                  # | || [B.2] SM_O1     ||
        "README.adoc" "README.md" "cmake" "docs"                                                                      # | || [B.2] SM_O2     ||
        "<TRACK 0> : {Silicon, Boot & Hardware Probes}"                                                               # | || [B.2] SM_O3     ||
        "<TRACK 1> : {Core Runtime, VM, Cognitive Kernel & DAR}"                                                      # | || [B.2] SM_O4     ||
        "<TRACK 2> : {Language, Lexicon & Standard Library}"                                                          # | || [B.2] SM_O5     ||
        "<TRACK 3> : {Storage, VFS & Grounded Memory}"                                                                # | || [B.2] SM_O6     ||
        "<TRACK 4> : {Networking & Sovereign Comms}"                                                                  # | || [B.2] SM_O7     ||
        "<TRACK 5> : {Login, Session, Display & Desktop Home}"                                                        # | || [B.2] SM_O8     ||
        "<TRACK 6> : {Engines, Studios & Applications}"                                                               # | || [B.2] SM_O9     ||
    )                                                                                                                 # | || [B.2] SM_OE     ||
    for item in "${omni_items[@]}"; do                                                                                # | || [B.2] SM_OLP    ||
        link_if_present "$OMNI_ROOT/$item" "$stage_omni/$item"                                                        # | || [B.2] SM_OLN    ||
    done                                                                                                              # | || [B.2] SM_OEND   ||
    local t7_items=(                                                                                                  # | || [B.2] SM_T70    ||
        "CMakeLists.txt" "TRACK.adoc" "cmake.slate" "track.frame" "track.toml"                                        # | || [B.2] SM_T71    ||
        "archives" "infra" "publishing" "standards"                                                                   # | || [B.2] SM_T72    ||
    )                                                                                                                 # | || [B.2] SM_T73    ||
    for item in "${t7_items[@]}"; do                                                                                  # | || [B.2] SM_T7L    ||
        link_if_present "$T7_DIR/$item" "$stage_t7/$item"                                                             # | || [B.2] SM_T7N    ||
    done                                                                                                              # | || [B.2] SM_T7E    ||
    local val_items=("git_hooks" "ledger" "omniscaffold" "rules" "syntax" "templates")                                # | || [B.2] SM_VLI    ||
    for item in "${val_items[@]}"; do                                                                                 # | || [B.2] SM_VLL    ||
        link_if_present "$T7_DIR/validator/$item" "$stage_val/$item"                                                  # | || [B.2] SM_VLN    ||
    done                                                                                                              # | || [B.2] SM_VLE    ||
    local crate_items=(                                                                                               # | || [B.2] SM_C0     ||
        "Cargo.lock" "Cargo.toml" "README.adoc" "README.md" "build.rs" "cargo.slate"                                  # | || [B.2] SM_C1     ||
        "src" "tests"                                                                                                 # | || [B.2] SM_C2     ||
    )                                                                                                                 # | || [B.2] SM_CE     ||
    for item in "${crate_items[@]}"; do                                                                               # | || [B.2] SM_CLP    ||
        if [ -e "$CRATE_DIR/$item" ]; then                                                                            # | || [B.2] SM_CCH    ||
            cp -a "$CRATE_DIR/$item" "$stage_crate/$item"                                                             # | || [B.2] SM_CCP    ||
        fi                                                                                                            # | || [B.2] SM_CFI    ||
    done                                                                                                              # | || [B.2] SM_CEND   ||
    rm -f "$stage_crate/src/scripture/cipher.rs"                                                                      # | || [B.2] SM_RM     ||
    if [ -e "$stage_crate/src/scripture/cipher.rs" ]; then                                                            # | || [B.2] SM_V0     ||
        printf '[mode-b:halt] cipher.rs survived Mode B staging\n' >&2                                                # | || [B.2] SM_V1     ||
        return "$T4_EXIT_HALT"                                                                                        # | || [B.2] SM_V2     ||
    fi                                                                                                                # | || [B.2] SM_VE     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] SM_OK     ||
}                                                                                                                     # | || [B.2] FN_SME    ||
# DOC: verify_mode_b_in_stage compiles Mode B bins and runs all 1287 public tests.                                    # | || [B.2] DOC_VS1   ||
#   Parameters: $1 - staged Mode B root directory created by mktemp.                                                  # | || [B.2] DOC_VS2   ||
#   Returns / Exit Codes: 0 when all 1287 tests pass and failed == 0, else 1/2.                                       # | || [B.2] DOC_VS3   ||
#   Invariants: Uses isolated CARGO_TARGET_DIR inside $1; never touches host target/.                                 # | || [B.2] DOC_VS4   ||
#   DAR: [E-LANG-0902 | Rollback] on test/count fail; [E-LANG-0904 | Halt] on leak.                                   # | || [B.2] DOC_VS5   ||
verify_mode_b_in_stage() {                                                                                            # | || [B.2] FN_VS     ||
    local stage_root="$1"                                                                                             # | || [B.2] VS_RT     ||
    local stage_crate="$stage_root/omnicode/$T7_REL/validator/omnicheck"                                              # | || [B.2] VS_CR     ||
    local manifest="$stage_crate/Cargo.toml"                                                                          # | || [B.2] VS_MF     ||
    local stage_tgt="$stage_root/target"                                                                              # | || [B.2] VS_TG     ||
    local test_log="$stage_root/cargo_mode_b_test.log"                                                                # | || [B.2] VS_LG     ||
    stage_mode_b_workspace "$stage_root" || return $?                                                                 # | || [B.2] VS_STG    ||
    (                                                                                                                 # | || [B.2] VS_SB0    ||
        export OMNICODE_WORKSPACE_ROOT="$stage_root"                                                                  # | || [B.2] VS_ENV1   ||
        export CARGO_TARGET_DIR="$stage_tgt"                                                                          # | || [B.2] VS_ENV2   ||
        cd "$stage_root/omnicode"                                                                                     # | || [B.2] VS_CD     ||
        cargo build --bins --manifest-path "$manifest"                                                                # | || [B.2] VS_BLD    ||
        "$stage_tgt/debug/omnicheck" status                                                                           # | || [B.2] VS_STS    ||
        "$stage_tgt/debug/omnicheck" seal --verify -q "$stage_crate/src/lib.rs"                                       # | || [B.2] VS_SEAL   ||
        cargo test --all-targets --manifest-path "$manifest" 2>&1 | tee "$test_log"                                   # | || [B.2] VS_TST    ||
    ) || return "$T4_EXIT_ROLLBACK"                                                                                   # | || [B.2] VS_SBE    ||
    local prog='/^test result:/ { p += $4; f += $6 } END { printf "%d %d\n", p+0, f+0 }'                              # | || [B.2] VS_AWK    ||
    local counts passed failed                                                                                        # | || [B.2] VS_CN0    ||
    counts="$(awk "$prog" "$test_log")"                                                                               # | || [B.2] VS_CN1    ||
    passed="${counts%% *}"                                                                                            # | || [B.2] VS_PS     ||
    failed="${counts##* }"                                                                                            # | || [B.2] VS_FL     ||
    if [ "$failed" -ne 0 ] || [ "$passed" -ne "$EXPECTED_MODE_B_TESTS" ]; then                                        # | || [B.2] VS_CHK    ||
        local efmt='[mode-b:verify] FAIL passed=%s expected=%s failed=%s\n'                                           # | || [B.2] VS_EFMT   ||
        printf "$efmt" "$passed" "$EXPECTED_MODE_B_TESTS" "$failed" >&2                                               # | || [B.2] VS_ERR    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [B.2] VS_RB     ||
    fi                                                                                                                # | || [B.2] VS_FI     ||
    local pfmt='[mode-b:verify] PASS tests_passed=%s tests_failed=%s cipher_rs=absent\n'                              # | || [B.2] VS_PFMT   ||
    printf "$pfmt" "$passed" "$failed"                                                                                # | || [B.2] VS_OKP    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] VS_OK     ||
}                                                                                                                     # | || [B.2] FN_VSE    ||
ACTIVE_STAGE_DIR=""                                                                                                   # | || [B.2] STG_VAR   ||
# DOC: cleanup_active_stage removes the temporary Mode B staging folder safely.                                       # | || [B.2] DOC_CL1   ||
#   Parameters: none (reads global ACTIVE_STAGE_DIR set by verify_mode_b_isolated).                                   # | || [B.2] DOC_CL2   ||
#   Returns / Exit Codes: 0 always; guards non-empty `/tmp` prefix before `rm -rf`.                                   # | || [B.2] DOC_CL3   ||
#   Invariants: Never deletes outside `/tmp/omnicode_mode_b.*`.                                                       # | || [B.2] DOC_CL4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] confirms clean teardown.                                               # | || [B.2] DOC_CL5   ||
cleanup_active_stage() {                                                                                              # | || [B.2] FN_CLN    ||
    if [ -n "$ACTIVE_STAGE_DIR" ] && [ -d "$ACTIVE_STAGE_DIR" ]; then                                                 # | || [B.2] CLN_IF    ||
        case "$ACTIVE_STAGE_DIR" in                                                                                   # | || [B.2] CLN_CS    ||
            /tmp/omnicode_mode_b.*) rm -rf "$ACTIVE_STAGE_DIR" ;;                                                     # | || [B.2] CLN_RM    ||
        esac                                                                                                          # | || [B.2] CLN_CE    ||
    fi                                                                                                                # | || [B.2] CLN_FI    ||
    ACTIVE_STAGE_DIR=""                                                                                               # | || [B.2] CLN_RST   ||
}                                                                                                                     # | || [B.2] FN_CLNE   ||
# DOC: verify_mode_b_isolated creates a temp dir, runs Mode B tests, and cleans up.                                   # | || [B.2] DOC_VI1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_VI2   ||
#   Returns / Exit Codes: 0 on full Mode B verification pass, else 1/2.                                               # | || [B.2] DOC_VI3   ||
#   Invariants: Traps EXIT/INT/TERM so `/tmp/omnicode_mode_b.*` never leaks.                                          # | || [B.2] DOC_VI4   ||
#   DAR: [E-LANG-0902 | Rollback] on test drift; [E-LANG-0904 | Halt] on mktemp fail.                                 # | || [B.2] DOC_VI5   ||
verify_mode_b_isolated() {                                                                                            # | || [B.2] FN_VI     ||
    ACTIVE_STAGE_DIR="$(mktemp -d /tmp/omnicode_mode_b.XXXXXX)"                                                       # | || [B.2] VI_MK     ||
    trap cleanup_active_stage EXIT INT TERM                                                                           # | || [B.2] VI_TRP    ||
    local rc=0                                                                                                        # | || [B.2] VI_RC     ||
    verify_mode_b_in_stage "$ACTIVE_STAGE_DIR" || rc=$?                                                               # | || [B.2] VI_RUN    ||
    cleanup_active_stage                                                                                              # | || [B.2] VI_RM     ||
    trap - EXIT INT TERM                                                                                              # | || [B.2] VI_UNT    ||
    return "$rc"                                                                                                      # | || [B.2] VI_RET    ||
}                                                                                                                     # | || [B.2] FN_VIE    ||
# DOC: shell_run_status prints the read-only `[mode-b:status]` banner and summary.                                    # | || [B.2] DOC_ST1   ||
#   Parameters: none.                                                                                                 # | || [B.2] DOC_ST2   ||
#   Returns / Exit Codes: $T4_EXIT_PROCEED (0) after printing status line.                                            # | || [B.2] DOC_ST3   ||
#   Invariants: Strictly read-only inspection safe to invoke anywhere.                                                # | || [B.2] DOC_ST4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] confirms healthy standby inspection.                                   # | || [B.2] DOC_ST5   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    printf '[mode-b:status] '                                                                                         # | || [B.2] ST_PFX    ||
    shell_probe_host_summary                                                                                          # | || [B.2] ST_CALL   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# DOC: shell_run_action dispatches Mode B CLI flags and rejects unknown modes cleanly.                                # | || [B.2] DOC_AC1   ||
#   Parameters: $1 - CLI mode flag; $2 - optional stage dir for `--stage-only`.                                       # | || [B.2] DOC_AC2   ||
#   Returns / Exit Codes: 0 on success, 1 on bad flag or test failure, 2 on halt.                                     # | || [B.2] DOC_AC3   ||
#   Invariants: Closed `case` table; zero unquoted eval or arbitrary command execution.                               # | || [B.2] DOC_AC4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on unsupported CLI mode flag.                                       # | || [B.2] DOC_AC5   ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    local extra="${2:-}"                                                                                              # | || [B.2] ACT_EX    ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --verify) verify_mode_b_isolated ;;                                                                           # | || [B.2] ACT_VR    ||
        --status) shell_run_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --self-audit|--audit-only) shell_proof_sheet ;;                                                               # | || [B.2] ACT_AU    ||
        --stage-only) stage_mode_b_workspace "$extra" ;;                                                              # | || [B.2] ACT_SG    ||
        -h|--help)                                                                                                    # | || [B.2] ACT_HP0   ||
            printf 'Usage: bash "<TRACK 7>/infra/scripts/verify_omnicheck_mode_b.sh" '                                # | || [B.2] ACT_HP1   ||
            printf '[--verify|--status|--self-audit|--stage-only <dir>]\n'                                            # | || [B.2] ACT_HP2   ||
            return "$T4_EXIT_AWAIT" ;;                                                                                # | || [B.2] ACT_HP3   ||
        *)                                                                                                            # | || [B.2] ACT_UN0   ||
            printf '[mode-b:error] unknown mode: %s\n' "$mode" >&2                                                    # | || [B.2] ACT_UN1   ||
            return "$T4_EXIT_ROLLBACK" ;;                                                                             # | || [B.2] ACT_UN2   ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Runs isolated Mode B checks in a clean temp folder and deletes it automatically after.  : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Mirrors every public Track 0..7 parity anchor via read-only symlinks, copies      : || [B.3] INTERMED  ||
# ||   :   only tracked `validator/omnicheck` crate files without `cipher.rs`, and checks all 1287 public tests.        : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   isolated `CARGO_TARGET_DIR`, trap-safe cleanup & exact T4 exit codes ready for Block 4 & Block 5 dispatch.   : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTRACT+ ||
# ||   : Operational Mode B staging & test functions sealed inside 143+1 cols; yielding baton to Block 4 Audit Bench.   : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Mode B Shell QA Bench      | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A Shell Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Live non-mutating Mode B script self-audit, signal triad & Proof Sheet emitter. | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, Python lock & Cargo.toml.    | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirming required POSIX/Rust binaries.      | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` synthesizing 1x verdict receipt.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin & Workspace Verification) | Z=0 ALWAYS_PASS ]-----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies `SHELL_INTERFACE_REV == 5`, `SHELL_PYTHON_ALLOWED == false`, script dir & `Cargo.toml`.     | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops immediately on misconfigured pins or missing Track 7 crate before touching `/tmp`.             | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin, Script Directory & Crate Manifest Guard (`shell_verify_pins`) ]------------------------- | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# DOC: shell_verify_pins validates immutable Block 2 revision, Python lock & paths.                                   # | || [A.1] DOC_VP1   ||
#   Parameters: none (inspects Block 2 readonly pins and CRATE_DIR/Cargo.toml).                                       # | || [A.1] DOC_VP2   ||
#   Returns / Exit Codes: 0 on match, or $T4_EXIT_HALT (2) on invariant drift.                                        # | || [A.1] DOC_VP3   ||
#   Invariants: Non-mutating static guard executed before any host probe.                                             # | || [A.1] DOC_VP4   ||
#   DAR: [E-LANG-0904 | Tryte5 243/0xF3 Halt] on pin or script-root corruption.                                       # | || [A.1] DOC_VP5   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$T4_EXIT_HALT"                                                        # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_PY     ||
    [ -d "$SHELL_SCRIPT_DIR" ] || return "$T4_EXIT_HALT"                                                              # | || [A.1] VP_DIR    ||
    [ -f "$CRATE_DIR/Cargo.toml" ] || return "$T4_EXIT_HALT"                                                          # | || [A.1] VP_CR     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain Presence Self-Audit) | Z=0 NEVER_FAIL ]----------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks every binary listed in `SHELL_REQUIRED_BINS` is executable on `PATH` without mutating disk.   | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Catches missing POSIX or Rust binaries early with explicit diagnostics before staging `/tmp`.        | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Temporarily binds `local IFS=' '` to iterate `SHELL_REQUIRED_BINS` via `shell_has_cmd`.              | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Missing-Tool Self-Audit (`shell_self_audit`) ]------------------------------------------ | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
# DOC: shell_self_audit verifies pins and confirms every required binary exists.                                      # | || [A.2] DOC_SA1   ||
#   Parameters: none (iterates $SHELL_REQUIRED_BINS with space IFS).                                                  # | || [A.2] DOC_SA2   ||
#   Returns / Exit Codes: 0 on clear, 1 on missing binary, 2 on pin drift.                                            # | || [A.2] DOC_SA3   ||
#   Invariants: Strictly non-mutating; writes diagnostics only to stderr.                                             # | || [A.2] DOC_SA4   ||
#   DAR: [E-LANG-0902 | Rollback] on missing tool; [E-LANG-0904 | Halt] on pin drift.                                 # | || [A.2] DOC_SA5   ||
shell_self_audit() {                                                                                                  # | || [A.2] FN_SA     ||
    shell_verify_pins || return "$T4_EXIT_HALT"                                                                       # | || [A.2] SA_VP     ||
    local tool IFS=' '                                                                                                # | || [A.2] SA_LOC    ||
    for tool in $SHELL_REQUIRED_BINS; do                                                                              # | || [A.2] SA_FOR    ||
        if ! shell_has_cmd "$tool"; then                                                                              # | || [A.2] SA_CHK    ||
            printf '[mode-b:audit] missing required binary: %s\n' "$tool" >&2                                         # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every Mode B harness exit failure directly to the chamber owning the fix (`O1..B2`, `A2`).      | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and Block 5 `C.2` exit mapping.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0904 | target=pin_or_crate_miss | res=R20 | restore=check O.3 paths   | halt=2  | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0902 | target=missing_bin_tool  | res=R10 | restore=install cargo/bin | halt=1  | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | code=E-LANG-0901 | target=shebang_strict    | res=R15 | restore=fix shebang/set -e| halt=1  | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | code=W-LANG-0903 | target=summary_emerge    | res=R5  | restore=verify uname/pipe | halt=1  | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly before Block 5 dispatches Mode B runs.        | || [A.4] DOC_WHY   ||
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
# ||   : For Everyday Builders: Passing `--self-audit` checks every tool and path safely without modifying any files.   : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet`, turning vague shell failures into exact `DAR_MAP` repair pointers.               : || [A.6] INTERMED+ ||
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
# || | - [class]   shell_closing.script : Mode B harness readiness check, T4 exit projector, `main "$@"` & 3rd witness. | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether the harness is cleared for Mode B dispatch.      | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no staging or Cargo test runs when required POSIX/Rust binaries or workspace pins drift.     | || [C.1] DOC_WHY   ||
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
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=MODE_B_PARITY_HARNESS_SEALED  | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows external verification suites to `source` functions without triggering unintended execution.   | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
# DOC: main enforces Sandwich-Effect readiness ahead of bounded Mode B subcommand dispatch.                           # | || [C.4] DOC_MN1   ||
#   Parameters: $@ - caller CLI arguments ($1 mode, optional $2 stage dir).                                           # | || [C.4] DOC_MN2   ||
#   Returns / Exit Codes: 0 (Proceed/Await), 1 (Rollback), or 2 (Halt).                                               # | || [C.4] DOC_MN3   ||
#   Invariants: Source-safe; invoked directly only when BASH_SOURCE[0] == $0.                                         # | || [C.4] DOC_MN4   ||
#   DAR: [E-LANG-0902 | Rollback] / [E-LANG-0904 | Halt] propagate verbatim.                                          # | || [C.4] DOC_MN5   ||
main() {                                                                                                              # | || [C.4] FN_MN     ||
    shell_is_ready || return $?                                                                                       # | || [C.4] MN_RDY    ||
    shell_run_action "${1:-$SHELL_DEFAULT_MODE}" "${2:-}"                                                             # | || [C.4] MN_ACT    ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    main "$@"                                                                                                         # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Checks safety first, runs isolated Mode B verification cleanly, and exits clearly.      : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so harnesses can source helpers  : || [C.5] INTERMED  ||
# ||   :   without side effects while direct invocations pass through `shell_is_ready` -> `shell_run_action`.           : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                              : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : All 1215 Mode B tests pass with cipher.rs absent & clean `/tmp` teardown.   : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Script sourced or resting at `--status`/`--help` with zero disk writes (0). : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing tool, bad CLI flag, or test regression rejected cleanly (`exit 1`). : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, missing Cargo.toml, or cipher.rs leak halts closed (`exit 2`).   : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Isaiah 60:1 (open:WEB) [C77.115[00-+0]]                                                   : || [C.5] 3RD_KEY   ||
# ||   :   "Arise, shine; for your light is come, and the glory of Yahweh is risen on you."                             : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
