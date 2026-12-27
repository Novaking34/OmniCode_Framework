#!/usr/bin/env bash
# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | <SHELL> DEVCONTAINER WORKSTATION PARITY | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index+Dispatch | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      || [M.0] OPEN      ||
# || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & PARITY SCRIPT MAP (M.0 -> M.1..M.9) | Z=0 INDEX ]-----------------------+ || [MIN/REQ] M.0   ||
# || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional workstation parity drawer.   | || [M.0] TIER_KEY  ||
# || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]). | || [M.0] HIERARCHY ||
# || | - [classA] Ops Script   : shell_<blk>.script -> non-destructive --status/--self-audit + idempotent --provision.  | || [M.0] CLASS_A   ||
# || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT] + bare line-1 `#!`.  | || [M.0] ITEM_1    ||
# || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.        | || [M.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# ||                                                                                                                      || [M.1] OPEN      ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & DevContainer Script Lineage ([MIN/REQ]) ]------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          .devcontainer/setup_workstation_parity.sh                                                         | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Shell Ontology ([STD]) ]--------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            root.devcontainer.workstation_parity                                                              | || [M.2] ID        ||
# || | @group         root.devcontainer                                                                                 | || [M.2] GROUP     ||
# || | @layer         Operational Shell Script - Local PC (TIER_IDEAL) Workstation Parity Provisioner                   | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Executable Shell Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     shell_script | operational | zero_python | devcontainer_workstation_parity                        | || [M.2] KIND      ||
# || | @ontology      ACTIVE <executable> [ shell_script ] | Option A 143+1 LF = 144 B (shebang bare line 1)            | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]------------------------------------------------ | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-27                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-27                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.4] OPEN      ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: Script Ownership & Maturity Posture ([MIN/REQ]) ]--------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Sovereign DevContainer Workstation Parity Harness                                        | || [M.4] SYSTEM    ||
# || | @role          Audit & Idempotently Provision Local PC C/C++/Rust/Go/AsciiDoc/TUI Parity                         | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B lines 2..EOF; bare line-1 shebang; strict `set -euo pipefail`)  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Shell Drawers ([STD]/[OPT/EXT]) ]--------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Shell Chassis & Executable Posture ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       bash >=3.2 | POSIX utilities | zero-python | strict `set -euo pipefail` | 7-bit ASCII LF          | || [M.5] PROFILE   ||
# || | @scale         O(1) read-only parity probe (`--status`) or idempotent apt/rustup/gem pass (`--provision`)        | || [M.5] SCALE     ||
# || | @wx_safe       false                                                                                             | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Envelope & Custom Tags ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.b   ||
# || | @format        shell_operational_script                                                                          | || [OPT/EXT] FMT   ||
# || | @envelope      NULL:HALT (-2) | MIN=status/self-audit | IDEAL=container_parity_sync | MAX=full_workstation_stack | || [OPT/EXT] ENV   ||
# || | @tags          domain:shell class:shell_script devcontainer:true zero_python:true bare_line1_shebang:true        | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Shell Invariants ([MIN/REQ]) ]--------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: .devcontainer/devcontainer.json | uses: apt/rustup/gem/make | out: container parity & stdout  | || [M.6] WIRING    ||
# || | @invariants    1. Line 1 stays bare `#!/usr/bin/env bash` (<=100 cols) for Linux/macOS execve; lines 2..EOF 143. | || [M.6] INVAR 1   ||
# || |                2. Active code strictly <=100 cols before `# | ||`, zero Python, zero hardcoded secrets/tokens.   | || [M.6] INVAR 2   ||
# || |                3. Never overwrites existing host Zellij layouts or mutates shell rc files outside containers.    | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||                                                                                                                      || [M.7] OPEN      ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv 2 Chronicles 2:7                                                                                : || [Z:-1] KJV (0)  ||
# ||   :   "Send me now therefore a man cunning to work in gold, and in silver, and in brass, and in iron, and in       : || [Z:-1] ANCHOR   ||
# ||   :    purple, and crimson, and blue, and that can skill to grave with the cunning men that are with me in Judah   : || [Z:-1] ANCHOR+  ||
# ||   :    and in Jerusalem, whom David my father did provide." [C46.40[-0000]]                                        : || [Z:-1] ANCHOR++ ||
# ||   : @scripture_web Ephesians 2:22                                                                                  : || [Z:-1] WEB (+1) ||
# ||   :   "in whom you also are built together for a habitation of God in the Spirit." [C120.100[0-+-0]]               : || [Z:-1] LIGHT    ||
# ||   : @principle     Skilled tools and joined chambers mirror our home workstation inside every container            : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:3c6f65bcbc4012162044a499:44b10990fb2bce15fccbd582049e812ac59c1d5faf237b64       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.8] OPEN      ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Checks or equips a cloud devcontainer with the same C/C++, Rust, Go, AsciiDoc PDF,    : || [M.8] HUMAN     ||
# ||   :     QEMU, font, and TUI tools installed on our home laptop while keeping `--status` 100% read-only and safe.   : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Idempotently installs apt packages (filtered via apt-cache), `fd`/`bat` shims,  : || [M.8] INTERMED  ||
# ||   :     bare-metal/UEFI Rust targets, Ruby AsciiDoc gems, portable Zellij layout & container-only rc hooks.        : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Governs `shell_<blk>.script` Option A 143+1 LF = 144 B workstation     : || [M.8] ENGINE    ||
# ||   :     parity orchestration audited by `auditors/framework` (`MetadataFileKind::Shell`, `wx_safe=false`).         : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||                                                                                                                      || [M.9] OPEN      ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=shell_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, bare line-1 shebang law, host-safety boundary & V2 witness locked; yielding Static X to Block 2.     : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Workstation Parity Intake          | [Z:+1] OPENING || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Strict | O.2 Airlock | O.3 Pins | O.4 States | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Workstation Parity Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [MIN/REQ] O.0   ||
# || | - [class]  shell_opening.script : Operational parity script (`.devcontainer/setup_workstation_parity.sh`).       | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Strict Latch : Locks `set -euo pipefail`, `IFS=$'\n\t'`, `LC_ALL=C` & user-local `PATH`.    | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Tool Airlock : Declares required POSIX utilities and rejects active Python dependencies.    | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Readonly Pins: Locks Rev 5, repo paths, default `--status`, & workstation package catalogs. | || [O.0] ITEM_3    ||
# || | - [O.4]    [STD]     T4 Exit Pins : Maps `+1:PROCEED` (`0`), `0:AWAIT` (`0`), `-1:ROLLBACK` (`1`), `HALT` (`2`). | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Strict POSIX/Bash Execution Latch & Local PATH | Z=0 THRESHOLD ]------------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Enables fail-fast `set -euo pipefail`, safe `IFS`, `LC_ALL=C`, and user-local `~/.local/bin` PATH.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Prevents unset vars, masked pipe failures, locale sort drift, and missing `~/.local/bin` shims.      | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Executed immediately after Block 1 before resolving workspace paths or inspecting toolchain state.   | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Fail-Fast Shell Options, Deterministic Locale & User-Local PATH ]----------------------------------- | || [O.1.1] STRICT  ||
# || | - - [ Group O.1.1.a: Execution Latch & User-Local Binaries ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
set -euo pipefail                                                                                                     # | || [O.1] SET_EUO   ||
IFS=$'\n\t'                                                                                                           # | || [O.1] IFS_SAFE  ||
export LC_ALL=C                                                                                                       # | || [O.1] LC_ALL_C  ||
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"                                                                 # | || [O.1] PATH_PIN  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Python POSIX Utility Airlock | Z=0 FIREWALL ]------------------------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks allowed base utilities (`awk`, `grep`, `sed`) and forbids durable Python dependencies.         | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Preserves OmniCode's Four-Language Line in the Sand across local, cloud, and CI Linux containers.    | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Declares readonly policy flags verified by Block 4 `shell_self_audit` before any command executes.   | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Zero-Python & Read-Only Safety Policy Flags ]------------------------------------------------------- | || [O.2.1] AIRLOCK ||
# || | - - [ Group O.2.1.a: Airlock Policy Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
readonly SHELL_PYTHON_ALLOWED="false"                                                                                 # | || [O.2] NO_PY     ||
readonly SHELL_REQUIRED_BINS="awk grep sed"                                                                           # | || [O.2] REQ_BINS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Immutable Revision, Paths & Workstation Catalog Pins | Z=0 PINS ]-----------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks Rev 5, repo paths, default `--status` mode, and local PC apt/rustup/gem parity catalogs.       | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Gives `--status` and `--provision` one authoritative manifest mirroring our Dell Inspiron 16 5640.   | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Separates `$(...)` assignment from `readonly` (`SC2155` clean) and stores tools in readonly arrays.  | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Interface Revision, Workspace Roots & Mode Defaults ]----------------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Immutable Path & Revision Anchors ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
readonly SHELL_INTERFACE_REV=5                                                                                        # | || [O.3] REV=5     ||
SHELL_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"                                                      # | || [O.3] SCR_DIR   ||
readonly SHELL_SCRIPT_DIR                                                                                             # | || [O.3] SCR_RO    ||
REPO_ROOT="$(cd "$SHELL_SCRIPT_DIR/.." && pwd)"                                                                       # | || [O.3] REPO_DIR  ||
readonly REPO_ROOT                                                                                                    # | || [O.3] REPO_RO   ||
readonly OMNI_DIR="$REPO_ROOT/omnicode"                                                                               # | || [O.3] OMNI_DIR  ||
readonly SHELL_DEFAULT_MODE="--status"                                                                                # | || [O.3] DEF_MODE  ||
# || | - - [ Group O.3.1.b: Local Workstation APT, Rustup & Ruby Gem Parity Catalogs ] - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
readonly -a PARITY_APT_BUILD=(                                                                                        # | || [O.3] APT_B0    ||
    build-essential gcc g++ clang clangd clang-tidy clang-format lldb gdb valgrind cppcheck                           # | || [O.3] APT_B1    ||
    cmake ninja-build pkg-config mold sccache nasm qemu-system-x86 ovmf                                               # | || [O.3] APT_B2    ||
)                                                                                                                     # | || [O.3] APT_BE    ||
readonly -a PARITY_APT_DOCS=(                                                                                         # | || [O.3] APT_D0    ||
    ruby ruby-dev pandoc poppler-utils graphviz sqlite3 jq fonts-ubuntu fonts-dejavu-core                             # | || [O.3] APT_D1    ||
    fonts-liberation                                                                                                  # | || [O.3] APT_D2    ||
)                                                                                                                     # | || [O.3] APT_DE    ||
readonly -a PARITY_APT_TUI=(                                                                                          # | || [O.3] APT_T0    ||
    zsh tmux btop ripgrep fd-find bat fzf shellcheck git-delta hyperfine tokei                                        # | || [O.3] APT_T1    ||
)                                                                                                                     # | || [O.3] APT_TE    ||
readonly -a PARITY_RUST_TARGETS=(                                                                                     # | || [O.3] RS_T0     ||
    x86_64-unknown-linux-gnu x86_64-unknown-none x86_64-unknown-uefi                                                  # | || [O.3] RS_T1     ||
)                                                                                                                     # | || [O.3] RS_TE     ||
readonly -a PARITY_RUST_COMPS=(clippy rustfmt rust-src rust-docs)                                                     # | || [O.3] RS_CMP    ||
readonly -a PARITY_RUBY_GEMS=(                                                                                        # | || [O.3] GEM_0     ||
    asciidoctor asciidoctor-pdf asciidoctor-diagram asciidoctor-lists asciidoctor-bibtex                              # | || [O.3] GEM_1     ||
    asciidoctor-epub3 asciidoctor-reducer rouge                                                                       # | || [O.3] GEM_2     ||
)                                                                                                                     # | || [O.3] GEM_E     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [STD] Quad-State T4 Verdict & POSIX Exit Code Map | Z=0 ONTOLOGY ]--------------------------------------+ || [STD] O.4 PODS  ||
# || | DOC: WHAT - Pins quad-state T4 status strings and POSIX exit codes (`0` Proceed/Await, `1` Rollback, `2` Halt).  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Gives DevContainer hooks, CI runners, and Makefiles one uniform exit taxonomy across every script.   | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer exit codes consumed by Block 3 provisioners, Block 4 proofs, and Block 5 gate.      | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Quad-State Exit Code Constants ]-------------------------------------------------------------------- | || [O.4.1] EXITS   ||
# || | - - [ Group O.4.1.a: T4 Exit Code Mapping ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
readonly T4_EXIT_PROCEED=0                                                                                            # | || [O.4] EX_P1     ||
readonly T4_EXIT_AWAIT=0                                                                                              # | || [O.4] EX_0      ||
export T4_EXIT_AWAIT                                                                                                  # | || [O.4] EX_0E     ||
readonly T4_EXIT_ROLLBACK=1                                                                                           # | || [O.4] EX_N1     ||
readonly T4_EXIT_HALT=2                                                                                               # | || [O.4] EX_NULL   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Turns on strict shell safety stops and locks our exact local PC tool roster up front.   : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Separates `set -euo pipefail`, tool airlock, readonly arrays, and T4 exit codes   : || [O.5] INTERMED  ||
# ||   :   cleanly in Block 2 so Block 3 provisioning stays idempotent, auditable, and free of host-mutating surprises. : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell intake axioms under `shell_opening.script` (`wx_safe=false: || [O.5] ENGINE    ||
# ||   :   strict_mode=euo_pipefail`) verified 1:1 by `auditors/framework/opening` across local and cloud containers.   : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=shell_opening.script | wx_safe=false | python=false | strict_mode=euo_pipefail           : || [O.6] PROMISE   ||
# ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=5                                               : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Strict latch, tool airlock, workstation catalogs & T4 exits locked ahead of Block 3.    : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Workstation Parity Probes & Provisioners      | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Pure Probes | [B.2] Parity Status & Provisioners | [B.3] Tri-Aud WHY & Contract  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Parity Function Map (class=shell_body.script | B.1..B.2 -> B.3 | BODY --> AUDIT) ]-----+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.script : Pure probes (`B.1`) + idempotent workstation parity workflows (`B.2`).            | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Pure Probes    : `shell_has_cmd`, `is_container_env`, `shell_probe_host_summary`.| || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Core Workflow  : `shell_run_status`, `provision_*` & `shell_run_action`.         | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Read-Only Host, Container & Tool Probe Helpers | Z=0 PROBES ]------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Detects commands (`shell_has_cmd`), container runtime (`is_container_env`) & present tool counts.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps `--status` and `--self-audit` 100% side-effect-free while protecting local PC rc/layouts.      | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `command -v`, `uname -s`, and container markers strictly within `<= 100` active columns.  | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Non-Mutating Command, Container & Summary Helpers ]------------------------------------------------- | || [B.1.1] PROBES  ||
# || | - - [ Group B.1.1.a: `shell_has_cmd`, `is_container_env`, `shell_probe_host_summary` & `count_present_cmds` ] -  | || [GRP] B.1.1.a   ||
shell_has_cmd() {                                                                                                     # | || [B.1] FN_HC     ||
    command -v "$1" >/dev/null 2>&1                                                                                   # | || [B.1] HC_CMD    ||
}                                                                                                                     # | || [B.1] FN_HCE    ||
is_container_env() {                                                                                                  # | || [B.1] FN_CE     ||
    [ -f /.dockerenv ] || [ "${CODESPACES:-}" = "true" ] || [ "${REMOTE_CONTAINERS:-}" = "true" ]                     # | || [B.1] CE_CHK    ||
}                                                                                                                     # | || [B.1] FN_CEE    ||
shell_probe_host_summary() {                                                                                          # | || [B.1] FN_HS     ||
    local os_name env_kind="host"                                                                                     # | || [B.1] HS_LOC    ||
    os_name="$(uname -s 2>/dev/null || printf 'unknown')"                                                             # | || [B.1] HS_OS     ||
    if is_container_env; then env_kind="container"; fi                                                                # | || [B.1] HS_ENV    ||
    printf 'rev=%s os=%s env=%s ' "$SHELL_INTERFACE_REV" "$os_name" "$env_kind"                                       # | || [B.1] HS_OUT1   ||
    printf 'repo=%s\n' "$REPO_ROOT"                                                                                   # | || [B.1] HS_OUT2   ||
}                                                                                                                     # | || [B.1] FN_HSE    ||
count_present_cmds() {                                                                                                # | || [B.1] FN_CC     ||
    local have=0 total=0 bin                                                                                          # | || [B.1] CC_LOC    ||
    for bin in "$@"; do                                                                                               # | || [B.1] CC_FOR    ||
        total=$((total + 1))                                                                                          # | || [B.1] CC_TOT    ||
        if shell_has_cmd "$bin"; then have=$((have + 1)); fi                                                          # | || [B.1] CC_CHK    ||
    done                                                                                                              # | || [B.1] CC_DONE   ||
    printf '%s/%s' "$have" "$total"                                                                                   # | || [B.1] CC_OUT    ||
}                                                                                                                     # | || [B.1] FN_CCE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Read-Only Parity Status & Idempotent Provisioning | Z=0 WORKFLOW ]---------------------+ || [STD] B.2 WORK  ||
# || | DOC: WHAT - Reports live parity across 4 tool lanes and idempotently provisions apt, rustup, gems & container rc.| || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Gives Codespaces & Dev Containers local-PC parity while never mutating host rc files or Zellij cfg.  | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Filters apt packages via `apt-cache show`, adds `fd`/`bat` shims, writes KDL via `printf` if absent. | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Read-Only Parity Status Reporter (`shell_run_status`) ]--------------------------------------------- | || [B.2.1] STATUS  ||
# || | - - [ Group B.2.1.a: `shell_run_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
shell_run_status() {                                                                                                  # | || [B.2] FN_ST     ||
    local c_cc c_rg c_doc c_tui r_tgt="0/3" z_lay="missing"                                                           # | || [B.2] ST_LOC    ||
    local -a cc_bins=(gcc clang clangd cmake ninja mold sccache nasm qemu-system-x86_64 gdb)                          # | || [B.2] ST_CC0    ||
    c_cc="$(count_present_cmds "${cc_bins[@]}")"                                                                      # | || [B.2] ST_CC     ||
    c_rg="$(count_present_cmds go rustc cargo rustup node gh)"                                                        # | || [B.2] ST_RG     ||
    c_doc="$(count_present_cmds ruby asciidoctor asciidoctor-pdf pandoc pdftoppm dot sqlite3 jq)"                     # | || [B.2] ST_DOC    ||
    c_tui="$(count_present_cmds zsh tmux btop rg fzf shellcheck delta hyperfine tokei)"                               # | || [B.2] ST_TUI    ||
    if shell_has_cmd rustup; then                                                                                     # | || [B.2] ST_RS0    ||
        local rt_have=0 t_item                                                                                        # | || [B.2] ST_RS1    ||
        local rt_list                                                                                                 # | || [B.2] ST_RS2    ||
        rt_list="$(rustup target list --installed 2>/dev/null || true)"                                               # | || [B.2] ST_RS3    ||
        for t_item in "${PARITY_RUST_TARGETS[@]}"; do                                                                 # | || [B.2] ST_RS4    ||
            if printf '%s\n' "$rt_list" | grep -qx "$t_item"; then rt_have=$((rt_have + 1)); fi                       # | || [B.2] ST_RS5    ||
        done                                                                                                          # | || [B.2] ST_RS6    ||
        r_tgt="${rt_have}/${#PARITY_RUST_TARGETS[@]}"                                                                 # | || [B.2] ST_RS7    ||
    fi                                                                                                                # | || [B.2] ST_RSE    ||
    if [ -f "$HOME/.config/zellij/layouts/cpisi-agy.kdl" ]; then z_lay="present"; fi                                  # | || [B.2] ST_ZL     ||
    printf '[workstation-parity:status] '                                                                             # | || [B.2] ST_PFX    ||
    shell_probe_host_summary                                                                                          # | || [B.2] ST_SUM    ||
    printf '  c_cpp_qemu=%s rust_go_node=%s rust_targets=%s\n' "$c_cc" "$c_rg" "$r_tgt"                               # | || [B.2] ST_L1     ||
    printf '  docs_sqlite=%s tui_cli=%s zellij_layout=%s\n' "$c_doc" "$c_tui" "$z_lay"                                # | || [B.2] ST_L2     ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ST_RET    ||
}                                                                                                                     # | || [B.2] FN_STE    ||
# || | ---[ B.2.2: Idempotent APT, Rustup, Ruby Gems, Zellij Layout & Container RC Provisioners ]---------------------- | || [B.2.2] PROV    ||
# || | - - [ Group B.2.2.a: `provision_apt_and_shims` & `provision_rust_and_gems` ] - - - - - - - - - - - - - - - - -   | || [GRP] B.2.2.a   ||
provision_apt_and_shims() {                                                                                           # | || [B.2] FN_PA     ||
    local -a sudo_cmd=() avail=() all_pkgs=()                                                                         # | || [B.2] PA_LOC    ||
    local pkg                                                                                                         # | || [B.2] PA_PKG    ||
    if [ "$(id -u)" -ne 0 ]; then                                                                                     # | || [B.2] PA_UID    ||
        if shell_has_cmd sudo; then sudo_cmd=(sudo); else                                                             # | || [B.2] PA_SUD    ||
            printf '[workstation-parity:warn] no root/sudo; skipping apt install\n' >&2                               # | || [B.2] PA_WRN    ||
            return "$T4_EXIT_PROCEED"                                                                                 # | || [B.2] PA_SKP    ||
        fi                                                                                                            # | || [B.2] PA_SFI    ||
    fi                                                                                                                # | || [B.2] PA_UFI    ||
    if shell_has_cmd apt-get; then                                                                                    # | || [B.2] PA_APT    ||
        "${sudo_cmd[@]}" apt-get update -qq || true                                                                   # | || [B.2] PA_UPD    ||
        all_pkgs=("${PARITY_APT_BUILD[@]}" "${PARITY_APT_DOCS[@]}")                                                   # | || [B.2] PA_ALL1   ||
        all_pkgs+=("${PARITY_APT_TUI[@]}" lazygit yq)                                                                 # | || [B.2] PA_ALL2   ||
        for pkg in "${all_pkgs[@]}"; do                                                                               # | || [B.2] PA_FOR    ||
            if apt-cache show "$pkg" >/dev/null 2>&1; then avail+=("$pkg"); fi                                        # | || [B.2] PA_AV     ||
        done                                                                                                          # | || [B.2] PA_DONE   ||
        if [ "${#avail[@]}" -gt 0 ]; then                                                                             # | || [B.2] PA_CNT    ||
            local -a apt_opts=(-y -qq --no-install-recommends)                                                        # | || [B.2] PA_OPT    ||
            local -a apt_cmd=(env DEBIAN_FRONTEND=noninteractive apt-get install)                                     # | || [B.2] PA_IN1    ||
            "${sudo_cmd[@]}" "${apt_cmd[@]}" "${apt_opts[@]}" "${avail[@]}" || true                                   # | || [B.2] PA_IN2    ||
        fi                                                                                                            # | || [B.2] PA_CFI    ||
    fi                                                                                                                # | || [B.2] PA_AFI    ||
    mkdir -p "$HOME/.local/bin"                                                                                       # | || [B.2] PA_MKD    ||
    if shell_has_cmd fdfind && ! shell_has_cmd fd; then                                                               # | || [B.2] PA_FD0    ||
        ln -sf "$(command -v fdfind)" "$HOME/.local/bin/fd"                                                           # | || [B.2] PA_FD1    ||
    fi                                                                                                                # | || [B.2] PA_FDE    ||
    if shell_has_cmd batcat && ! shell_has_cmd bat; then                                                              # | || [B.2] PA_BT0    ||
        ln -sf "$(command -v batcat)" "$HOME/.local/bin/bat"                                                          # | || [B.2] PA_BT1    ||
    fi                                                                                                                # | || [B.2] PA_BTE    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] PA_RET    ||
}                                                                                                                     # | || [B.2] FN_PAE    ||
provision_rust_and_gems() {                                                                                           # | || [B.2] FN_RG     ||
    local item g_item                                                                                                 # | || [B.2] RG_LOC    ||
    local -a gem_sudo=()                                                                                              # | || [B.2] RG_SUD    ||
    if shell_has_cmd rustup; then                                                                                     # | || [B.2] RG_RS0    ||
        for item in "${PARITY_RUST_TARGETS[@]}"; do                                                                   # | || [B.2] RG_T0     ||
            rustup target add "$item" >/dev/null 2>&1 || true                                                         # | || [B.2] RG_T1     ||
        done                                                                                                          # | || [B.2] RG_TE     ||
        for item in "${PARITY_RUST_COMPS[@]}"; do                                                                     # | || [B.2] RG_C0     ||
            rustup component add "$item" >/dev/null 2>&1 || true                                                      # | || [B.2] RG_C1     ||
        done                                                                                                          # | || [B.2] RG_CE     ||
    fi                                                                                                                # | || [B.2] RG_RSE    ||
    if shell_has_cmd gem; then                                                                                        # | || [B.2] RG_GM0    ||
        if [ "$(id -u)" -ne 0 ] && shell_has_cmd sudo; then gem_sudo=(sudo); fi                                       # | || [B.2] RG_GSU    ||
        for g_item in "${PARITY_RUBY_GEMS[@]}"; do                                                                    # | || [B.2] RG_FOR    ||
            if ! gem list -i "^${g_item}$" >/dev/null 2>&1; then                                                      # | || [B.2] RG_CHK    ||
                "${gem_sudo[@]}" gem install --no-document "$g_item" >/dev/null 2>&1 || true                          # | || [B.2] RG_INS    ||
            fi                                                                                                        # | || [B.2] RG_CFI    ||
        done                                                                                                          # | || [B.2] RG_DONE   ||
    fi                                                                                                                # | || [B.2] RG_GME    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] RG_RET    ||
}                                                                                                                     # | || [B.2] FN_RGE    ||
# || | - - [ Group B.2.2.b: `provision_zellij_and_shell_rc` & `shell_run_action` ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.2.b   ||
provision_zellij_and_shell_rc() {                                                                                     # | || [B.2] FN_ZL     ||
    local z_dir="$HOME/.config/zellij/layouts" z_file="$HOME/.config/zellij/layouts/cpisi-agy.kdl"                    # | || [B.2] ZL_LOC    ||
    local rc_file marker="# [CPI-SI-CHASSIS-ENV]"                                                                     # | || [B.2] ZL_RC0    ||
    if [ ! -f "$z_file" ]; then                                                                                       # | || [B.2] ZL_IF     ||
        mkdir -p "$z_dir"                                                                                             # | || [B.2] ZL_MKD    ||
        {                                                                                                             # | || [B.2] ZL_B0     ||
            printf '// Portable CPI-SI Zellij Workbench Layout (cpisi-agy.kdl)\nlayout {\n'                           # | || [B.2] ZL_B1     ||
            printf '  default_tab_template {\n    pane size=1 borderless=true {\n'                                    # | || [B.2] ZL_B2     ||
            printf '      plugin location="zellij:tab-bar"\n    }\n    children\n'                                    # | || [B.2] ZL_B3     ||
            printf '    pane size=2 borderless=true { plugin location="zellij:status-bar"; }\n  }\n'                  # | || [B.2] ZL_B4     ||
            printf '  tab name="AGY Workbench" focus=true {\n'                                                        # | || [B.2] ZL_B5A    ||
            printf '    pane split_direction="vertical" {\n'                                                          # | || [B.2] ZL_B5B    ||
            printf '      pane name="AGY CLI" size="58%%" focus=true cwd="%s"\n' "$REPO_ROOT"                         # | || [B.2] ZL_B6     ||
            printf '      pane split_direction="horizontal" size="42%%" {\n'                                          # | || [B.2] ZL_B7     ||
            printf '        pane name="Sandbox" size="55%%" cwd="%s" {\n' "$REPO_ROOT"                                # | || [B.2] ZL_B8     ||
            printf '          command "%s/.agents/tools/cpi-si/runners/run.sh"\n' "$OMNI_DIR"                         # | || [B.2] ZL_B9     ||
            printf '          args "sandbox" "--shell"\n        }\n'                                                  # | || [B.2] ZL_B10    ||
            printf '        pane name="Diff Review" size="45%%" cwd="%s"\n' "$REPO_ROOT"                              # | || [B.2] ZL_B11A   ||
            printf '      }\n    }\n  }\n'                                                                            # | || [B.2] ZL_B11B   ||
            printf '  tab name="Vault Navigator" {\n    pane split_direction="vertical" {\n'                          # | || [B.2] ZL_B12    ||
            printf '      pane name="Vault" size="55%%" cwd="%s"\n' "$REPO_ROOT"                                      # | || [B.2] ZL_B13    ||
            printf '      pane name="System (btop)" size="45%%" cwd="%s" {\n' "$REPO_ROOT"                            # | || [B.2] ZL_B14A   ||
            printf '        command "btop"\n      }\n'                                                                # | || [B.2] ZL_B14B   ||
            printf '    }\n  }\n  tab name="Bridge & Baton" {\n'                                                      # | || [B.2] ZL_B15A   ||
            printf '    pane split_direction="horizontal" {\n'                                                        # | || [B.2] ZL_B15B   ||
            printf '      pane name="Bridge Status" size="55%%" cwd="%s"\n' "$REPO_ROOT"                              # | || [B.2] ZL_B16    ||
            printf '      pane name="Telemetry" size="45%%" cwd="%s"\n    }\n  }\n}\n' "$REPO_ROOT"                   # | || [B.2] ZL_B17    ||
        } > "$z_file"                                                                                                 # | || [B.2] ZL_BE     ||
    fi                                                                                                                # | || [B.2] ZL_IFE    ||
    if is_container_env; then                                                                                         # | || [B.2] RC_CT0    ||
        for rc_file in "$HOME/.bashrc" "$HOME/.zshrc"; do                                                             # | || [B.2] RC_FOR    ||
            if [ ! -f "$rc_file" ] || ! grep -Fq "$marker" "$rc_file"; then                                           # | || [B.2] RC_CHK    ||
                {                                                                                                     # | || [B.2] RC_W0     ||
                    printf '\n%s\n' "$marker"                                                                         # | || [B.2] RC_W1     ||
                    printf 'export PATH="%s"\n' "\$HOME/.local/bin:\$HOME/.cargo/bin:\$PATH"                          # | || [B.2] RC_W2     ||
                    printf '[ -r "%s/target/cloud_chassis_env.sh" ] && ' "$OMNI_DIR"                                  # | || [B.2] RC_W3     ||
                    printf '. "%s/target/cloud_chassis_env.sh"\n' "$OMNI_DIR"                                         # | || [B.2] RC_W4     ||
                } >> "$rc_file"                                                                                       # | || [B.2] RC_WE     ||
            fi                                                                                                        # | || [B.2] RC_CFI    ||
        done                                                                                                          # | || [B.2] RC_DONE   ||
        if shell_has_cmd make && [ -f "$OMNI_DIR/Makefile" ]; then                                                    # | || [B.2] MK_AL0    ||
            make -C "$OMNI_DIR" alias >/dev/null 2>&1 || true                                                         # | || [B.2] MK_AL1    ||
        fi                                                                                                            # | || [B.2] MK_ALE    ||
    fi                                                                                                                # | || [B.2] RC_CTE    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [B.2] ZL_RET    ||
}                                                                                                                     # | || [B.2] FN_ZLE    ||
shell_run_action() {                                                                                                  # | || [B.2] FN_ACT    ||
    local mode="${1:-$SHELL_DEFAULT_MODE}"                                                                            # | || [B.2] ACT_MOD   ||
    case "$mode" in                                                                                                   # | || [B.2] ACT_CS    ||
        --status) shell_run_status ;;                                                                                 # | || [B.2] ACT_ST    ||
        --self-audit|--audit-only) shell_proof_sheet ;;                                                               # | || [B.2] ACT_AU    ||
        --provision)                                                                                                  # | || [B.2] ACT_PR0   ||
            provision_apt_and_shims                                                                                   # | || [B.2] ACT_PR1   ||
            provision_rust_and_gems                                                                                   # | || [B.2] ACT_PR2   ||
            provision_zellij_and_shell_rc                                                                             # | || [B.2] ACT_PR3   ||
            shell_run_status ;;                                                                                       # | || [B.2] ACT_PR4   ||
        *)                                                                                                            # | || [B.2] ACT_UN0   ||
            printf '[workstation-parity:error] unknown mode: %s\n' "$mode" >&2                                        # | || [B.2] ACT_UN1   ||
            return "$T4_EXIT_ROLLBACK" ;;                                                                             # | || [B.2] ACT_UN2   ||
    esac                                                                                                              # | || [B.2] ACT_CE    ||
}                                                                                                                     # | || [B.2] FN_ACTE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Checking `--status` never modifies your computer, while `--provision` equips cloud      : || [B.3] HUMAN     ||
# ||   :   containers with the exact compilers, AsciiDoc PDF gems, fonts, and TUI tools from our local laptop.          : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Guards host shell rc files behind `is_container_env`, preserves any existing      : || [B.3] INTERMED  ||
# ||   :   Zellij layout, filters apt candidates via `apt-cache show`, and links `fd`/`bat` shims into `~/.local/bin`.  : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.script` (`zero_python=true`, `no_leak=true`) with : || [B.3] ENGINE    ||
# ||   :   explicit T4 exit codes (`0`/`1`/`2`) ready for Block 4 `shell_self_audit` and Block 5 `main "$@"`.           : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.script | archetype=operational | zero_python=true | no_leak=true               : || [B.3] CONTRACT  ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=4                                 : || [B.3] CONTRACT+ ||
# ||   : Workstation parity probes & provisioners sealed inside 143+1 cols; yielding baton to Block 4 Audit Bench.      : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Workstation Parity Bench   | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Workstation Parity Bench (class=shell_audit.script | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]--+ || [MIN/REQ] A.0   ||
# || | - [class]   shell_audit.script : Live non-mutating POSIX/Bash self-audit, signal triad & Proof Sheet emitter.    | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `shell_verify_pins` checking Rev 5, roots & 3 Rust target pins.  | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `shell_self_audit` confirming required POSIX bins & devcontainer.| || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Signal Triad : Quad-State `+1/0/-1/NULL` mapping + `DAR_MAP 1..4` repair table. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   Smoke Probe  : Non-mutating `shell_probe_host_summary` emergence check.         | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable `shell_proof_sheet` synthesizing 1x verdict receipt.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`. | || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Pin, Root & Catalog Verification) | Z=0 ALWAYS_PASS ]-------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies Rev 5, zero-Python policy, script/repo/omnicode directories, and 3 Rust target pins.        | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops immediately on misconfigured pins or broken workspace anchors before probing or provisioning.  | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Pure read-only predicate returning `0` on clear or `T4_EXIT_HALT` (`2`) on invariant drift.          | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Static Pin, Directory & Catalog Guard (`shell_verify_pins`) ]--------------------------------------- | || [A.1.1] PINS    ||
# || | - - [ Group A.1.1.a: `shell_verify_pins` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
shell_verify_pins() {                                                                                                 # | || [A.1] FN_VP     ||
    [ "$SHELL_INTERFACE_REV" -eq 5 ] || return "$T4_EXIT_HALT"                                                        # | || [A.1] VP_REV    ||
    [ "$SHELL_PYTHON_ALLOWED" = "false" ] || return "$T4_EXIT_HALT"                                                   # | || [A.1] VP_PY     ||
    [ -d "$SHELL_SCRIPT_DIR" ] || return "$T4_EXIT_HALT"                                                              # | || [A.1] VP_DIR    ||
    [ -d "$REPO_ROOT" ] && [ -d "$OMNI_DIR" ] || return "$T4_EXIT_HALT"                                               # | || [A.1] VP_REPO   ||
    [ "${#PARITY_RUST_TARGETS[@]}" -eq 3 ] || return "$T4_EXIT_HALT"                                                  # | || [A.1] VP_RTGT   ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.1] VP_OK     ||
}                                                                                                                     # | || [A.1] FN_VPE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Toolchain & Manifest Self-Audit) | Z=0 NEVER_FAIL ]--------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Checks every binary in `SHELL_REQUIRED_BINS` is on `PATH` and `.devcontainer/devcontainer.json` OK.  | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Catches missing POSIX tools or detached container manifests early with explicit stderr diagnostics.  | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Iterates `SHELL_REQUIRED_BINS` via `shell_has_cmd` and returns `T4_EXIT_ROLLBACK` (`1`) if missing.  | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Missing-Tool & Manifest Self-Audit (`shell_self_audit`) ]------------------------------- | || [A.2.1] AUDIT   ||
# || | - - [ Group A.2.1.a: `shell_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
shell_self_audit() {                                                                                                  # | || [A.2] FN_SA     ||
    shell_verify_pins || return "$T4_EXIT_HALT"                                                                       # | || [A.2] SA_VP     ||
    local tool                                                                                                        # | || [A.2] SA_LOC    ||
    local -a req_bins                                                                                                 # | || [A.2] SA_ARR    ||
    IFS=' ' read -r -a req_bins <<< "$SHELL_REQUIRED_BINS"                                                            # | || [A.2] SA_SPL    ||
    for tool in "${req_bins[@]}"; do                                                                                  # | || [A.2] SA_FOR    ||
        if ! shell_has_cmd "$tool"; then                                                                              # | || [A.2] SA_CHK    ||
            printf '[workstation-parity:audit] missing required binary: %s\n' "$tool" >&2                             # | || [A.2] SA_ERR    ||
            return "$T4_EXIT_ROLLBACK"                                                                                # | || [A.2] SA_RB     ||
        fi                                                                                                            # | || [A.2] SA_FI     ||
    done                                                                                                              # | || [A.2] SA_DONE   ||
    if [ ! -r "$REPO_ROOT/.devcontainer/devcontainer.json" ]; then                                                    # | || [A.2] SA_DC0    ||
        printf '[workstation-parity:audit] missing .devcontainer/devcontainer.json\n' >&2                             # | || [A.2] SA_DC1    ||
        return "$T4_EXIT_ROLLBACK"                                                                                    # | || [A.2] SA_DC2    ||
    fi                                                                                                                # | || [A.2] SA_DC3    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.2] SA_OK     ||
}                                                                                                                     # | || [A.2] FN_SAE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Signal Triad & DAR_MAP Coordinates | Z=0 ASSERTIONS ]------------------------+ || [STD] A.3 TRIAD ||
# || | DOC: WHAT - Binds quad-state T4 signal posture (`+1/0/-1/NULL`) and 4 O(1) `DAR_MAP` repair coordinates.         | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Maps every shell exit failure directly to the chamber owning the fix (`O3`, `A2`, `B2`, `A4`).       | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Static audit contract paired with live `shell_proof_sheet` (`A5`) and Block 5 `C.2` exit mapping.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Four-Signal Quad & O(1) Shell DAR_MAP Table ]------------------------------------------------------- | || [A.3.1] DAR_MAP ||
# || | - - [ Group A.3.1.a: Signal Semantics & Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# || | SIGNALS  : +1:CLEAR (exit 0) | 0:CATCH (standby exit 0) | -1:THROW (exit 1) | NULL:TRIPWIRE (exit 2)             | || [A.3] SIG_QUAD  ||
# || | DAR_MAP 1: sec=A.1 | target=pin_or_root_drift | res=R20 | restore=check O.3 rev, repo root & targets  | halt=2   | || [A.3] DAR_1     ||
# || | DAR_MAP 2: sec=A.2 | target=missing_bin_or_dc | res=R10 | restore=install POSIX bin / check .devcont  | halt=1   | || [A.3] DAR_2     ||
# || | DAR_MAP 3: sec=A.3 | target=unknown_cli_mode  | res=R15 | restore=pass --status|--self-audit|--prov   | halt=1   | || [A.3] DAR_3     ||
# || | DAR_MAP 4: sec=A.4 | target=summary_emerge    | res=R5  | restore=verify uname & stdout pipe health   | halt=1   | || [A.3] DAR_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - Non-Mutating Emergence Probe | Z=0 EMERGENCE ]-------------------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Executes `shell_probe_host_summary` into a local capture verifying non-empty read-only output.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Proves Block 2 pins and Block 3 probes compose cleanly before Block 5 dispatches live work.          | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Runs `shell_emerge_check()` with zero filesystem writes and returns `0` or `T4_EXIT_ROLLBACK`.       | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Read-Only Emergence Check (`shell_emerge_check`) ]------------------------------------- | || [A.4.1] EMERGE  ||
# || | - - [ Group A.4.1.a: `shell_emerge_check` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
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
shell_proof_sheet() {                                                                                                 # | || [A.5] FN_PS     ||
    shell_self_audit || return $?                                                                                     # | || [A.5] PS_SA     ||
    shell_emerge_check || return $?                                                                                   # | || [A.5] PS_EM     ||
    printf 'PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED\n'                                  # | || [A.5] PS_OUT    ||
    return "$T4_EXIT_PROCEED"                                                                                         # | || [A.5] PS_OK     ||
}                                                                                                                     # | || [A.5] FN_PSE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Passing `--self-audit` checks every pin and manifest safely without changing any file.  : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Chains `shell_verify_pins` -> `shell_self_audit` -> `shell_emerge_check` once     : || [A.6] INTERMED  ||
# ||   :   inside `shell_proof_sheet`, turning vague container failures into exact `DAR_MAP` repair pointers.           : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `shell_audit.script` bench enforcing 4-section proofs    : || [A.6] ENGINE    ||
# ||   :   and deterministic POSIX exit codes (`0`/`1`/`2`) ahead of Block 5 `main "$@"` commit dispatch.               : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=shell_audit.script | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | four_sections=true | proof_sheet=true | dar_table=true | no_leak=true     : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ non_destructive=true | audience=tri | schema_tier=standard | subsections=5 | groups=5         : || [A.6] CONTR_3   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+

# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | PARITY  | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=shell_closing.script | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-----+ || [MIN/REQ] C.0   ||
# || | - [class]   shell_closing.script : Live readiness gate, T4 exit projector, source-safe `main "$@"` & 3rd key.    | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY]    Readiness : `shell_is_ready()` proving `shell_self_audit` clears before dispatch.| || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT] T4 Exits  : `shell_project_verdict()` mapping POSIX exit codes to T4 labels.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]  Baton     : Immutable `SHELL_SCRIPT_SEALED=1` & Proof Card reconciliation.       | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]  Main Gate : Source-safe `main "$@"` entrypoint gated on `shell_is_ready`.        | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS] 3rd Key   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] Pre-Execution Readiness Predicate (`shell_is_ready`) | Z=0 PLAY ]----------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs `shell_self_audit` quietly and reports whether the parity script is cleared for live dispatch.  | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Ensures no provisioning or status command runs when required POSIX tools or pins are degraded.       | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Pure wrapper around Block 4 `shell_self_audit` returning `0` (`Proceed`) or non-zero failure.        | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Pre-Dispatch Readiness Gate (`shell_is_ready`) ]---------------------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: `shell_is_ready` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
shell_is_ready() {                                                                                                    # | || [C.1] FN_RDY    ||
    shell_self_audit                                                                                                  # | || [C.1] RDY_SA    ||
}                                                                                                                     # | || [C.1] FN_RDYE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Quad-State Exit-Code Verdict Projector | Z=0 PROJECT ]----------------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Maps numeric POSIX exit codes (`0`, `1`, `2`) into canonical OmniCode T4 verdict tokens.             | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps workstation parity logs aligned with Rust `omnicheck` and Go `omni` T4 status lines.           | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - `case "$1"` printing `+1:PROCEED`, `-1:ROLLBACK`, or `NULL:HALT` deterministically.                  | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: POSIX Exit-Code to T4 Verdict Mapper (`shell_project_verdict`) ]------------------------------------ | || [C.2.1] PROJ    ||
# || | - - [ Group C.2.1.a: `shell_project_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
shell_project_verdict() {                                                                                             # | || [C.2] FN_PV     ||
    case "${1:-2}" in                                                                                                 # | || [C.2] PV_CS     ||
        0) printf '+1:PROCEED\n' ;;                                                                                   # | || [C.2] PV_0      ||
        1) printf '-1:ROLLBACK\n' ;;                                                                                  # | || [C.2] PV_1      ||
        *) printf 'NULL:HALT\n' ;;                                                                                    # | || [C.2] PV_2      ||
    esac                                                                                                              # | || [C.2] PV_CE     ||
}                                                                                                                     # | || [C.2] FN_PVE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Baton Seal & Proof Card Reconciliation | Z=0 RECORD ]--------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Declares `SHELL_SCRIPT_SEALED=1` and binds Block 3 provisioners + Block 4 `shell_proof_sheet`.       | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Gives sourcing test harnesses an O(1) readiness symbol matching Rust/Go `*_SEALED` constants.        | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Readonly integer baton alongside explicit `PROOF_CARD` reconciliation banner.                        | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Earned Baton Constant & Proof Card Binding ]-------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: `SHELL_SCRIPT_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
readonly SHELL_SCRIPT_SEALED=1                                                                                        # | || [C.3] SEALED    ||
export SHELL_SCRIPT_SEALED                                                                                            # | || [C.3] SEAL_EX   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=WORKSTATION_PARITY_SEALED     | || [C.3] PCARD     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# || +---[ C.4: [MIN/REQ] [COMMIT] Source-Safe Main Entrypoint Gate (`main "$@"`) | Z=0 COMMIT ]------------------------+ || [MIN/REQ] C.4   ||
# || | DOC: WHAT - Gates live CLI dispatch on `shell_is_ready`, invokes `shell_run_action`, and stays safe if sourced.  | || [C.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows external verification suites to `source` functions without triggering unintended execution.   | || [C.4] DOC_WHY   ||
# || | DOC: HOW  - Compares `${BASH_SOURCE[0]}` against `$0` before executing `main "$@"`.                              | || [C.4] DOC_HOW   ||
# || | ---[ C.4.1: Gated Main Function & Source Guard ]---------------------------------------------------------------- | || [C.4.1] MAIN    ||
# || | - - [ Group C.4.1.a: `main` & Direct-Execution Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
main() {                                                                                                              # | || [C.4] FN_MN     ||
    shell_is_ready || return $?                                                                                       # | || [C.4] MN_RDY    ||
    shell_run_action "${1:-$SHELL_DEFAULT_MODE}"                                                                      # | || [C.4] MN_ACT    ||
}                                                                                                                     # | || [C.4] FN_MNE    ||
if [ "${BASH_SOURCE[0]}" = "$0" ]; then                                                                               # | || [C.4] SRC_IF    ||
    main "$@"                                                                                                         # | || [C.4] SRC_RUN   ||
fi                                                                                                                    # | || [C.4] SRC_FI    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Checks safety first, runs `--status` or `--provision`, and exits with a clear status.   : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Guards `main "$@"` with `${BASH_SOURCE[0]} = $0` so tests can source functions    : || [C.5] INTERMED  ||
# ||   :   without side effects while direct invocations pass through `shell_is_ready` -> `shell_run_action`.           : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `shell_closing.script` readiness gate, T4 exit projector, baton    : || [C.5] ENGINE    ||
# ||   :   seal (`SHELL_SCRIPT_SEALED=1`), 4-state witnesses, `@closing_contract` & ALGO-02 V2 3rd-key anchor.          : || [C.5] ENGINE+   ||
# ||   : @closing_contract class=shell_closing.script | archetype=operational | t4_state=+1:PROCEED | t4_positions=4    : || [C.5] CONTRACT  ||
# ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true : || [C.5] CONTRACT+ ||
# ||   : @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4 | third_key=true             : || [C.5] CONTR_3   ||
# ||   : - witness_proceed  (+1:PROCEED)  : `shell_self_audit`, `shell_proof_sheet` & requested mode exit `0` cleanly.  : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Script sourced or resting at `--status` with zero disk mutations (`0`).     : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Missing POSIX tool, missing devcontainer.json, or bad flag exits `1`.       : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Pin drift, broken repo root, or Python policy trip stops closed (`2`).      : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Numbers 29:30 (open:WEB) [C19.22[--+00]]                                                  : || [C.5] 3RD_KEY   ||
# ||   :   "and their meal offering and their drink offerings for the bulls, for the rams, and for the lambs,           : || [C.5] 3RD_TXT   ||
# ||   :    according to their number, after the ordinance;"                                                            : || [C.5] 3RD_TXT+  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
