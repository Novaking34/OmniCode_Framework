# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | SHARED WORKSPACE FLOOR 2 | FLOOR 2 REG  | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Tri-Aud | M.9 Contract    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]------------------+ || [MIN/REQ] M.0   ||
# || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates. | || [M.0] ITEM_1    ||
# || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
# || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.         | || [M.0] ITEM_3    ||
# || | - [M.8]      Tri-Audience Purpose  : Everyday Builder + Intermediate Dev + Senior/CPI-SI Floor 2 reader summary. | || [M.0] ITEM_4    ||
# || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).      | || [M.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [MIN/REQ] M1..3 ||
# || | ---[ M.1.1: Project & File Lineage ]---------------------------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          cmake/registry_reader.cmake                                                                       | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Build Ontology ]----------------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.cmake.registry_reader                                                                    | || [M.2] ID        ||
# || | @group         workspace.cmake.floor2_registry_reader                                                            | || [M.2] GROUP     ||
# || | @layer         Workspace Floor 2 - Track-Agnostic Include Registry Reader & Programmatic CTest Target Generator  | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Active Cog Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     operational | cmake_module                                                                        | || [M.2] KIND      ||
# || | @ontology      ACTIVE build_cog [ cmake_module ] | Floor 2 Shared Registry Reader | Option A 143+1 LF = 144 B    | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ]-------------------------------------------------------- | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-23                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-23                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [MIN/REQ] M4..6 ||
# || | ---[ M.4.1: System Ownership & Maturity Posture ]--------------------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Shared CMake House (Floor 2 Single-Source Registry Reader & CTest Shortcut Factory)      | || [M.4] SYSTEM    ||
# || | @role          Derive Floor Header Lists From include/registry.toml & Generate Ninja CTest Label Targets         | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B; Floor 2 Shared Module Sealed)                                  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Build Drawers ]--------------------------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Chassis, Scale & W^X Passivity ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       zero-deps | pure CMake >=3.20 | Floor 0 toolchain | read-only TOML reader | Triple-Rail T4        | || [M.5] PROFILE   ||
# || | @scale         O(L) single-pass TOML reader + O(T) programmatic Ninja CTest label shortcuts across Tracks 0..7   | || [M.5] SCALE     ||
# || | @wx_safe       true                                                                                              | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Generator & Custom Tags ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.5.1.b   ||
# || | @format        cmake_module | floor2_shared_registry_reader                                                      | || [OPT/EXT] FMT   ||
# || | @generator     Ninja out-of-source (`../target/cmake_trackN`) via parent `CMakeLists.txt`                        | || [OPT/EXT] GEN   ||
# || | @envelope      NULL:HALT | MIN=1_FLOOR | IDEAL=7_FLOORS_103_HDRS | MAX=MULTI_TRACK_SINGLE_SOURCE_READER          | || [OPT/EXT] ENV   ||
# || | @tags          domain:build class:cmake_module floor:2 rank:2 track_agnostic:true single_source:true t4:3rail    | || [OPT/EXT] TAGS  ||
# || | ---[ M.6.1: Directional Seams & Hard Invariants ]--------------------------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: cmake/toolchain.cmake | out: cmake/track_<N>/headers.cmake | orch: <TRACK N>/CMakeLists.txt   | || [M.6] WIRING    ||
# || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active CMake; 80 banner).  | || [M.6] INVAR 1   ||
# || |                2. Zero Track-private paths or literals; escapes `;`, `[` and `]` before splitting TOML lines.    | || [M.6] INVAR 2   ||
# || |                3. Strictly read-only on source registries; validates prefixes & label pairs before emitting.     | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
# ||   : @scripture_kjv 1 Chronicles 28:19                                                                              : || [Z:-1] KJV (0)  ||
# ||   :   "All this, said David, the LORD made me understand in writing by his hand upon me, even all the works of     : || [Z:-1] ANCHOR   ||
# ||   :    this pattern." [C45.227[++0-+]]                                                                             : || [Z:-1] ANCHOR+  ||
# ||   : @scripture_web 2 Chronicles 31:11                                                                              : || [Z:-1] WEB (+1) ||
# ||   :   "Then Hezekiah commanded to prepare chambers in the house of Yahweh; and they prepared them."                : || [Z:-1] LIGHT    ||
# ||   :   [C48.203[+000+]]                                                                                             : || [Z:-1] LIGHT+   ||
# ||   : @principle     Reading one written registry pattern prepares every Track floor and test chamber from one SSOT  : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:053ac0fef98cd29bd77baf08:f2035f8b9b5e887b11e31cb7f2127b3c8c3f2e01ce312ef5       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -  + || [STD] M.8 BRIEF ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Reads Track header floor plans directly from `include/registry.toml` and builds Ninja : || [M.8] HUMAN     ||
# ||   :     test shortcuts automatically so nobody has to copy-paste 100+ filenames across build scripts by hand.      : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Exports `omnicode_read_include_registry` and                                    : || [M.8] INTERMED  ||
# ||   :     `omnicode_register_ctest_label_targets` at shared Floor 2 (`rank=2`, `deps=[0]`) in pure zero-dep CMake.   : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Eliminates CMake/TOML duplication via `;`/`[`/`]`-safe single-pass     : || [M.8] ENGINE    ||
# ||   :     parsing, exposes per-floor `${out_prefix}_FLOOR<N>` lists, and gates every malformed call via T4 tripwires.: || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [MIN/REQ] M.9   ||
# ||   : @metadata_contract archetype=cmake_module | floor=2 | rank=2 | deps=1 | seal=V2 | wx_safe=true | no_leak=true  : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, Floor 2 shared registry-reader purity, W^X passivity & V2 witness locked; yielding to Block 2.       : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B CMake Module (Floor 2)    | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Guard+Flr0 | O.2 Firewall | O.3 Limits | O.4 Baton | O.5 Tri-Aud | O.6 Gate      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Floor 2 Registry Reader Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [MIN/REQ] O.0   ||
# || | - [class]  cmake_opening.module : Shared Floor 2 TOML include-registry reader & CTest label target generator.    | || [O.0] HOST_CLS  ||
# || | - [O.1]    [MIN/REQ] Guard+Flr0 : Locks `include_guard(GLOBAL)` and climbs strictly from Floor 0 `toolchain`.    | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Firewall   : Zero-Python, zero-Fetch, read-only registry inspection guarantees.             | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Limits     : Pins safe prefix regex, sentinel escapes & expected exported cog quota (`2`).  | || [O.0] ITEM_3    ||
# || | - [O.4]    [OPT/EXT] Baton Seam : Snapshots Floor 0 toolchain baton (`OMNI_CMAKE_TOOLCHAIN_READY`) upfront.      | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.        | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Global Idempotent Include Guard & Monotonic Floor 0 Import | Z=0 THRESHOLD ]------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Locks `include_guard(GLOBAL)` and imports strictly lower Floor 0 `toolchain.cmake` (`0 < 2`).        | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees `omnicode_t4_reduce` and `omnicode_verify_ready_baton` exist before Floor 2 executes.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Calls `include_guard(GLOBAL)` followed immediately by `include(toolchain)`.                          | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Global Include Guard & Floor 0 Toolchain Mount ]---------------------------------------------------- | || [O.1.1] GUARD   ||
# || | - - [ Group O.1.1.a: Idempotent Guard & Floor 0 Import ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
include_guard(GLOBAL)                                                                                                 # | || [O.1] INC_GUARD ||
include(toolchain)                                                                                                    # | || [O.1] INC_TC    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Dep Offline & Read-Only Registry Inspection Firewall | Z=0 FIREWALL ]------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks zero-Python, zero-Fetch & read-only registry posture upfront before any file read runs.        | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Shared registry helpers must never shell out to Python, touch network, or mutate Track files.        | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Defines immutable `FALSE` policy switches verified by Audit Section 1 (`A.1.1`).                     | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline & Read-Only Registry Inspection Policy ]---------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: No-Python & No-Fetch Booleans ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
set(OMNI_REG_READER_PYTHON_ALLOWED FALSE)                                                                             # | || [O.2] NO_PYTHON ||
set(OMNI_REG_READER_ALLOW_FETCH FALSE)                                                                                # | || [O.2] NO_FETCH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Safe Identifier Regex, Escape Tokens & Cog Quota | Z=0 BOUNDS ]-------------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Locks identifier regex, semicolon/bracket escape sentinels & expected exported cog quota (`2`).      | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Escaping `;`, `[` and `]` before splitting lines prevents CMake list-splitting bugs on TOML arrays.  | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Defines module-scope constants consumed directly by Block 3 parsers and Block 4 assertions.          | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Identifier Regex, Escape Sentinels & Cog Quota ]---------------------------------------------------- | || [O.3.1] BOUNDS  ||
# || | - - [ Group O.3.1.a: Safe Regex, Escape Tokens & Expected Cogs ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
set(OMNI_REG_READER_IDENT_REGEX "^[A-Za-z_][A-Za-z0-9_]*$")                                                           # | || [O.3] ID_REGEX  ||
set(OMNI_REG_READER_TOK_SC "__OMNI_RR_SC__")                                                                          # | || [O.3] TOK_SC    ||
set(OMNI_REG_READER_TOK_LB "__OMNI_RR_LB__")                                                                          # | || [O.3] TOK_LB    ||
set(OMNI_REG_READER_TOK_RB "__OMNI_RR_RB__")                                                                          # | || [O.3] TOK_RB    ||
set(OMNI_REG_READER_EXPECTED_COGS 2)                                                                                  # | || [O.3] EXP_COGS  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [OPT/EXT] Upstream Floor 0 Baton Intake Snapshot | Z=0 SEAM ]-------------------------------------------+ || [OPT/EXT] O.4   ||
# || | DOC: WHAT - Captures Floor 0 readiness baton (`OMNI_CMAKE_TOOLCHAIN_READY`) & closing state at Floor 2 entry.    | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Allows Block 4 Airlock to verify Floor 0 cleanly without mutating parent orchestrator variables.     | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Snapshots `_rr_f0_ready` and `_rr_f0_state` from Floor 0 globals ahead of Block 3 Body.              | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Upstream Floor 0 Baton Snapshot ]------------------------------------------------------------------- | || [O.4.1] SEAM    ||
# || | - - [ Group O.4.1.a: Floor 0 Toolchain Readiness Latch ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
set(_rr_f0_ready "${OMNI_CMAKE_TOOLCHAIN_READY}")                                                                     # | || [O.4] F0_READY  ||
set(_rr_f0_state "${OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE}")                                                             # | || [O.4] F0_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Prepares safe text markers so CMake can read any Track's `include/registry.toml` floor  : || [O.5] HUMAN     ||
# ||   :   plan and create Ninja test shortcuts without ever needing Python or hand-copied header lists.                : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Pins `include_guard(GLOBAL)`, imports Floor 0 (`0 < 2`), defines `;`/`[`/`]`      : || [O.5] INTERMED  ||
# ||   :   escape tokens, and snapshots the Floor 0 readiness baton before Block 3 defines reusable helper cogs.        : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Establishes Floor 2 (`rank=2`, `deps=[0]`) track-agnostic intake         : || [O.5] ENGINE    ||
# ||   :   under `cmake_opening.module` (`wx_safe=true`, `read_only=true`) ahead of pure-CMake TOML/CTest cogs.         : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=cmake_opening.module | floor=2 | rank=2 | deps=1 | wx_safe=true | zero_deps=true         : || [O.6] PROMISE   ||
# ||   : @intake_posture+ python=false | read_only=true | width_ceiling=143 | record_bytes=144 | no_leak=true           : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ track_agnostic=true | audience=tri | schema_tier=standard | subsections=4 | groups=4          : || [O.6] PROMISE++ ||
# ||   : Floor 0 baton & TOML escape sentinels locked; yielding cleanly from Block 2 Opening into Block 3 Body.         : || [O.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Floor 2 Single-Source Registry & CTest Cogs | [Z:+1] BODY   || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Chart | [B.1] Include Registry Reader | [B.2] CTest Label Factory | [B.3] Tri-Aud/Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Floor 2 Cog Map (class=cmake_body.module | B.1..B.2 -> B.3) | Z=0 NAVIGATION ]---------+ || [MIN/REQ] B.0   ||
# || | B.0 Internal Flow (Y-Space):                                                                                     | || [B.0] FLOW      ||
# || |   [O.6] -> [B.1] omnicode_read_include_registry() -> [B.2] omnicode_register_ctest_label_targets() -> [B.3]      | || [B.0] PIPELINE  ||
# || | - [B.1] [Square] Include Registry Reader   : Parses `[[floors]]` `rank` + `headers` -> `${out_prefix}_FLOOR<N>`. | || [B.0] ITEM_1    ||
# || | - [B.2] <Triangle> CTest Label Factory     : Registers `<prefix>_<suffix>` Ninja CTest shortcut targets cleanly. | || [B.0] ITEM_2    ||
# || | - [B.3] {Circle}   Tri-Aud WHY & Contract  : Exports `@body_contract` (`exported_cogs=2`, `track_agnostic=true`).| || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] Pure-CMake `include/registry.toml` Floor Reader (4-State) | Z=0 REGISTRY_READER ]--------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Reads `[[floors]]` entries from any Track's `include/registry.toml` into per-floor CMake lists.      | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Eliminates hardcoded 100+-string header arrays in CMake so `include/registry.toml` is one true SSOT. | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Escapes `;`/`[`/`]` once, streams stripped lines, collects `rank` + `headers` (1-line or multi-line).| || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Single-Source Floor Header Parser (`omnicode_read_include_registry`) ]------------------------------ | || [B.1.1] FN_RIR  ||
# || | - - [ Group B.1.1.a: Semicolon/Bracket-Safe TOML Floor Reader ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
function(omnicode_read_include_registry reg_path out_prefix out_total_var)                                            # | || [B.1.1] SIG_RIR ||
    if(NOT reg_path OR NOT out_prefix OR NOT out_total_var)                                                           # | || [B.1.1] CHK_EMP ||
        set(OMNI_REG_READER_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                     # | || [B.1.1] TRP_EMP ||
        set(OMNI_REG_READER_LAST_DAR "B.1.1:empty_registry_args" PARENT_SCOPE)                                        # | || [B.1.1] DAR_EMP ||
        return()                                                                                                      # | || [B.1.1] RET_EMP ||
    endif()                                                                                                           # | || [B.1.1] END_EMP ||
    if(NOT out_prefix MATCHES "${OMNI_REG_READER_IDENT_REGEX}"                                                        # | || [B.1.1] CHK_ID1 ||
        OR NOT out_total_var MATCHES "${OMNI_REG_READER_IDENT_REGEX}")                                                # | || [B.1.1] CHK_ID2 ||
        set(OMNI_REG_READER_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                     # | || [B.1.1] TRP_ID  ||
        set(OMNI_REG_READER_LAST_DAR "B.1.1:invalid_out_ident:${out_prefix}" PARENT_SCOPE)                            # | || [B.1.1] DAR_ID  ||
        return()                                                                                                      # | || [B.1.1] RET_ID  ||
    endif()                                                                                                           # | || [B.1.1] END_ID  ||
    if(NOT EXISTS "${reg_path}" OR IS_DIRECTORY "${reg_path}")                                                        # | || [B.1.1] CHK_EX  ||
        set(OMNI_REG_READER_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                          # | || [B.1.1] THW_EX  ||
        set(OMNI_REG_READER_LAST_DAR "B.1.1:missing_registry:${reg_path}" PARENT_SCOPE)                               # | || [B.1.1] DAR_EX  ||
        set("${out_total_var}" 0 PARENT_SCOPE)                                                                        # | || [B.1.1] OUT_EX  ||
        return()                                                                                                      # | || [B.1.1] RET_EX  ||
    endif()                                                                                                           # | || [B.1.1] END_EX  ||
    file(READ "${reg_path}" _rr_raw)                                                                                  # | || [B.1.1] RD_RAW  ||
    string(REPLACE "\r\n" "\n" _rr_raw "${_rr_raw}")                                                                  # | || [B.1.1] NORM_NL ||
    string(REPLACE ";" "${OMNI_REG_READER_TOK_SC}" _rr_raw "${_rr_raw}")                                              # | || [B.1.1] ESC_SC  ||
    string(REPLACE "[" "${OMNI_REG_READER_TOK_LB}" _rr_raw "${_rr_raw}")                                              # | || [B.1.1] ESC_LB  ||
    string(REPLACE "]" "${OMNI_REG_READER_TOK_RB}" _rr_raw "${_rr_raw}")                                              # | || [B.1.1] ESC_RB  ||
    string(REPLACE "\n" ";" _rr_lines "${_rr_raw}")                                                                   # | || [B.1.1] SPL_LN  ||
    set(_rr_in_floor FALSE)                                                                                           # | || [B.1.1] IN_FLR  ||
    set(_rr_in_hdrs FALSE)                                                                                            # | || [B.1.1] IN_HDR  ||
    set(_rr_cur_rank "")                                                                                              # | || [B.1.1] CUR_RK  ||
    set(_rr_cur_hdrs "")                                                                                              # | || [B.1.1] CUR_HD  ||
    set(_rr_all_hdrs "")                                                                                              # | || [B.1.1] ALL_HD  ||
    set(_rr_floor_cnt 0)                                                                                              # | || [B.1.1] FLR_CN  ||
    set(_rr_hdr_re "^${OMNI_REG_READER_TOK_LB}${OMNI_REG_READER_TOK_LB}floors")                                       # | || [B.1.1] RE_FL1  ||
    string(APPEND _rr_hdr_re "${OMNI_REG_READER_TOK_RB}${OMNI_REG_READER_TOK_RB}$")                                   # | || [B.1.1] RE_FL2  ||
    foreach(_rr_ln IN LISTS _rr_lines)                                                                                # | || [B.1.1] LP_LN   ||
        string(REGEX REPLACE "#.*$" "" _rr_cl "${_rr_ln}")                                                            # | || [B.1.1] STRP_CM ||
        string(STRIP "${_rr_cl}" _rr_cl)                                                                              # | || [B.1.1] STRP_WS ||
        if(_rr_cl STREQUAL "")                                                                                        # | || [B.1.1] SKP_EMP ||
            continue()                                                                                                # | || [B.1.1] CNT_EMP ||
        endif()                                                                                                       # | || [B.1.1] END_SKP ||
        if(_rr_cl MATCHES "${_rr_hdr_re}")                                                                            # | || [B.1.1] HIT_FLR ||
            if(_rr_in_floor AND NOT _rr_cur_rank STREQUAL "")                                                         # | || [B.1.1] FLSH_P1 ||
                set("${out_prefix}_FLOOR${_rr_cur_rank}" "${_rr_cur_hdrs}" PARENT_SCOPE)                              # | || [B.1.1] EXP_FP1 ||
                list(APPEND _rr_all_hdrs ${_rr_cur_hdrs})                                                             # | || [B.1.1] APP_FP1 ||
                math(EXPR _rr_floor_cnt "${_rr_floor_cnt} + 1")                                                       # | || [B.1.1] INC_FP1 ||
            endif()                                                                                                   # | || [B.1.1] END_FP1 ||
            set(_rr_in_floor TRUE)                                                                                    # | || [B.1.1] SET_FLR ||
            set(_rr_in_hdrs FALSE)                                                                                    # | || [B.1.1] RST_HD  ||
            set(_rr_cur_rank "")                                                                                      # | || [B.1.1] RST_RK  ||
            set(_rr_cur_hdrs "")                                                                                      # | || [B.1.1] RST_HLS ||
            continue()                                                                                                # | || [B.1.1] CNT_FLR ||
        elseif(_rr_cl MATCHES "^${OMNI_REG_READER_TOK_LB}")                                                           # | || [B.1.1] HIT_OTH ||
            if(_rr_in_floor AND NOT _rr_cur_rank STREQUAL "")                                                         # | || [B.1.1] FLSH_P2 ||
                set("${out_prefix}_FLOOR${_rr_cur_rank}" "${_rr_cur_hdrs}" PARENT_SCOPE)                              # | || [B.1.1] EXP_FP2 ||
                list(APPEND _rr_all_hdrs ${_rr_cur_hdrs})                                                             # | || [B.1.1] APP_FP2 ||
                math(EXPR _rr_floor_cnt "${_rr_floor_cnt} + 1")                                                       # | || [B.1.1] INC_FP2 ||
            endif()                                                                                                   # | || [B.1.1] END_FP2 ||
            set(_rr_in_floor FALSE)                                                                                   # | || [B.1.1] CLR_FLR ||
            set(_rr_in_hdrs FALSE)                                                                                    # | || [B.1.1] CLR_HDR ||
            set(_rr_cur_rank "")                                                                                      # | || [B.1.1] CLR_RK  ||
            set(_rr_cur_hdrs "")                                                                                      # | || [B.1.1] CLR_HLS ||
            continue()                                                                                                # | || [B.1.1] CNT_OTH ||
        endif()                                                                                                       # | || [B.1.1] END_TBL ||
        if(NOT _rr_in_floor)                                                                                          # | || [B.1.1] SKP_NON ||
            continue()                                                                                                # | || [B.1.1] CNT_NON ||
        endif()                                                                                                       # | || [B.1.1] END_NON ||
        if(_rr_in_hdrs)                                                                                               # | || [B.1.1] IF_MLH  ||
            string(REGEX MATCHALL "\"[^\"]+\"" _rr_qs "${_rr_cl}")                                                    # | || [B.1.1] MT_MLH  ||
            foreach(_rr_q IN LISTS _rr_qs)                                                                            # | || [B.1.1] LP_MLH  ||
                string(REGEX REPLACE "^\"(.*)\"$" "\\1" _rr_v "${_rr_q}")                                             # | || [B.1.1] UNQ_MLH ||
                list(APPEND _rr_cur_hdrs "${_rr_v}")                                                                  # | || [B.1.1] APP_MLH ||
            endforeach()                                                                                              # | || [B.1.1] END_MLH ||
            if(_rr_cl MATCHES "${OMNI_REG_READER_TOK_RB}")                                                            # | || [B.1.1] CHK_ERB ||
                set(_rr_in_hdrs FALSE)                                                                                # | || [B.1.1] END_ARR ||
            endif()                                                                                                   # | || [B.1.1] END_ERB ||
        elseif(_rr_cl MATCHES "^rank[ ]*=[ ]*([0-9]+)$")                                                              # | || [B.1.1] MT_RK   ||
            set(_rr_cur_rank "${CMAKE_MATCH_1}")                                                                      # | || [B.1.1] SET_RK  ||
        elseif(_rr_cl MATCHES "^headers[ ]*=[ ]*${OMNI_REG_READER_TOK_LB}(.*)$")                                      # | || [B.1.1] MT_HDR  ||
            set(_rr_rest "${CMAKE_MATCH_1}")                                                                          # | || [B.1.1] SET_RST ||
            string(REGEX MATCHALL "\"[^\"]+\"" _rr_qs "${_rr_rest}")                                                  # | || [B.1.1] MT_1LH  ||
            foreach(_rr_q IN LISTS _rr_qs)                                                                            # | || [B.1.1] LP_1LH  ||
                string(REGEX REPLACE "^\"(.*)\"$" "\\1" _rr_v "${_rr_q}")                                             # | || [B.1.1] UNQ_1LH ||
                list(APPEND _rr_cur_hdrs "${_rr_v}")                                                                  # | || [B.1.1] APP_1LH ||
            endforeach()                                                                                              # | || [B.1.1] END_1LH ||
            if(NOT _rr_rest MATCHES "${OMNI_REG_READER_TOK_RB}")                                                      # | || [B.1.1] IF_OPEN ||
                set(_rr_in_hdrs TRUE)                                                                                 # | || [B.1.1] OPEN_AR ||
            endif()                                                                                                   # | || [B.1.1] END_OPN ||
        endif()                                                                                                       # | || [B.1.1] END_FLD ||
    endforeach()                                                                                                      # | || [B.1.1] END_LP  ||
    if(_rr_in_floor AND NOT _rr_cur_rank STREQUAL "")                                                                 # | || [B.1.1] FLSH_FN ||
        set("${out_prefix}_FLOOR${_rr_cur_rank}" "${_rr_cur_hdrs}" PARENT_SCOPE)                                      # | || [B.1.1] EXP_FFN ||
        list(APPEND _rr_all_hdrs ${_rr_cur_hdrs})                                                                     # | || [B.1.1] APP_FFN ||
        math(EXPR _rr_floor_cnt "${_rr_floor_cnt} + 1")                                                               # | || [B.1.1] INC_FFN ||
    endif()                                                                                                           # | || [B.1.1] END_FFN ||
    list(LENGTH _rr_all_hdrs _rr_tot)                                                                                 # | || [B.1.1] LEN_ALL ||
    if(_rr_floor_cnt LESS 1 OR _rr_tot LESS 1)                                                                        # | || [B.1.1] CHK_TOT ||
        set(OMNI_REG_READER_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                          # | || [B.1.1] THW_TOT ||
        set(OMNI_REG_READER_LAST_DAR "B.1.1:empty_floors:${_rr_floor_cnt}:${_rr_tot}" PARENT_SCOPE)                   # | || [B.1.1] DAR_TOT ||
        set("${out_total_var}" 0 PARENT_SCOPE)                                                                        # | || [B.1.1] OUT_ZRO ||
        return()                                                                                                      # | || [B.1.1] RET_TOT ||
    endif()                                                                                                           # | || [B.1.1] END_TOT ||
    set("${out_prefix}_FLOOR_COUNT" "${_rr_floor_cnt}" PARENT_SCOPE)                                                  # | || [B.1.1] EXP_FC  ||
    set("${out_prefix}_ALL_HEADERS" "${_rr_all_hdrs}" PARENT_SCOPE)                                                   # | || [B.1.1] EXP_ALL ||
    set("${out_total_var}" "${_rr_tot}" PARENT_SCOPE)                                                                 # | || [B.1.1] EXP_TOT ||
    set(OMNI_REG_READER_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                              # | || [B.1.1] CLR_RIR ||
    set(OMNI_REG_READER_LAST_DAR "" PARENT_SCOPE)                                                                     # | || [B.1.1] DAR_CLR ||
endfunction()                                                                                                         # | || [B.1.1] END_RIR ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: <Triangle> Programmatic Ninja CTest Label Target Factory (4-State) | Z=0 CTEST_FACTORY ]----------------+ || [STD] B.2 CTEST ||
# || | DOC: WHAT - Registers `<prefix>_<suffix>` Ninja custom targets running `ctest --output-on-failure -L <label>`.   | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps root `CMakeLists.txt` concise and reusable across Tracks without hand-writing target loops.    | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Validates `target_prefix` and each `"suffix:label"` item before emitting guarded `add_custom_target`.| || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Guarded CTest Label Target Generator (`omnicode_register_ctest_label_targets`) ]-------------------- | || [B.2.1] FN_CT   ||
# || | - - [ Group B.2.1.a: Suffix:Label Ninja CTest Target Loop ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
function(omnicode_register_ctest_label_targets target_prefix pair_list out_count_var)                                 # | || [B.2.1] SIG_CT  ||
    if(NOT target_prefix OR NOT out_count_var                                                                         # | || [B.2.1] CHK_C1  ||
        OR NOT target_prefix MATCHES "${OMNI_REG_READER_IDENT_REGEX}"                                                 # | || [B.2.1] CHK_C2  ||
        OR NOT out_count_var MATCHES "${OMNI_REG_READER_IDENT_REGEX}")                                                # | || [B.2.1] CHK_C3  ||
        set(OMNI_REG_READER_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                     # | || [B.2.1] TRP_C1  ||
        set(OMNI_REG_READER_LAST_DAR "B.2.1:invalid_prefix:${target_prefix}" PARENT_SCOPE)                            # | || [B.2.1] DAR_C1  ||
        return()                                                                                                      # | || [B.2.1] RET_C1  ||
    endif()                                                                                                           # | || [B.2.1] END_C1  ||
    list(LENGTH pair_list _ct_len)                                                                                    # | || [B.2.1] LEN_PL  ||
    if(_ct_len LESS 1)                                                                                                # | || [B.2.1] CHK_PL  ||
        set(OMNI_REG_READER_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                          # | || [B.2.1] THW_PL  ||
        set(OMNI_REG_READER_LAST_DAR "B.2.1:empty_pair_list" PARENT_SCOPE)                                            # | || [B.2.1] DAR_PL  ||
        set("${out_count_var}" 0 PARENT_SCOPE)                                                                        # | || [B.2.1] OUT_Z0  ||
        return()                                                                                                      # | || [B.2.1] RET_PL  ||
    endif()                                                                                                           # | || [B.2.1] END_PL  ||
    set(_ct_cnt 0)                                                                                                    # | || [B.2.1] CNT_0   ||
    foreach(_ct_pair IN LISTS pair_list)                                                                              # | || [B.2.1] LP_PR   ||
        if(NOT _ct_pair MATCHES "^([A-Za-z0-9_]+):([A-Za-z0-9_]+)$")                                                  # | || [B.2.1] CHK_PR  ||
            set(OMNI_REG_READER_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                 # | || [B.2.1] TRP_PR  ||
            set(OMNI_REG_READER_LAST_DAR "B.2.1:malformed_pair:${_ct_pair}" PARENT_SCOPE)                             # | || [B.2.1] DAR_PR  ||
            set("${out_count_var}" "${_ct_cnt}" PARENT_SCOPE)                                                         # | || [B.2.1] OUT_PR  ||
            return()                                                                                                  # | || [B.2.1] RET_PR  ||
        endif()                                                                                                       # | || [B.2.1] END_PR  ||
        set(_ct_sfx "${CMAKE_MATCH_1}")                                                                               # | || [B.2.1] GET_SX  ||
        set(_ct_lbl "${CMAKE_MATCH_2}")                                                                               # | || [B.2.1] GET_LB  ||
        set(_ct_tgt "${target_prefix}_${_ct_sfx}")                                                                    # | || [B.2.1] MK_TGT  ||
        if(NOT TARGET "${_ct_tgt}")                                                                                   # | || [B.2.1] IF_NTG  ||
            add_custom_target("${_ct_tgt}"                                                                            # | || [B.2.1] ADD_TG  ||
                COMMAND "${CMAKE_CTEST_COMMAND}" --output-on-failure -L "${_ct_lbl}"                                  # | || [B.2.1] CMD_TG  ||
                WORKING_DIRECTORY "${CMAKE_BINARY_DIR}" USES_TERMINAL)                                                # | || [B.2.1] WRK_TG  ||
        endif()                                                                                                       # | || [B.2.1] END_TG  ||
        math(EXPR _ct_cnt "${_ct_cnt} + 1")                                                                           # | || [B.2.1] INC_CT  ||
    endforeach()                                                                                                      # | || [B.2.1] END_LP  ||
    set("${out_count_var}" "${_ct_cnt}" PARENT_SCOPE)                                                                 # | || [B.2.1] OUT_CT  ||
    set(OMNI_REG_READER_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                              # | || [B.2.1] CLR_CT  ||
    set(OMNI_REG_READER_LAST_DAR "" PARENT_SCOPE)                                                                     # | || [B.2.1] DAR_CT  ||
endfunction()                                                                                                         # | || [B.2.1] END_CT  ||
set(OMNI_REG_READER_BODY_T4 "+1:CLEAR")                                                                               # | || [B.2.1] BDY_ST  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Gives every Track two clean shared helpers -- one reads header floors straight out of   : || [B.3] HUMAN     ||
# ||   :   `include/registry.toml`, and the other builds Ninja `ctest` shortcut targets automatically from short pairs. : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Keeps TOML parsing `;`/`[`/`]`-safe in pure CMake and prevents duplicate target   : || [B.3] INTERMED  ||
# ||   :   errors with `if(NOT TARGET ...)` while routing malformed args or missing files to `LAST_T4`/`LAST_DAR`.      : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `cmake_body.module` at Floor 2 (`exported_cogs=2`, zero       : || [B.3] ENGINE    ||
# ||   :   Track 0 private literals, `t4_rails=3`) so Tracks 0..7 share one single-source registry reader cog.          : || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_body.module | archetype=operational | factory=omnicode_read_include_registry        : || [B.3] CONTRACT  ||
# ||   : @body_contract+ exported_cogs=2 | subsystems=2 | track_agnostic=true | t4_rails=3 | no_leak=true               : || [B.3] CONTRACT+ ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                 : || [B.3] CONTR_2   ||
# ||   : Floor 2 shared registry reader & CTest label factory sealed; yielding baton to Block 4 Audit Airlock.          : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2 Airlock 4x4 Proof | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 Tri-Aud+WHY      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Floor 2 Registry Reader Bench (class=cmake_audit.module | A.0 -> A.1..A.6) | Z=0 ]-----------+ || [MIN/REQ] A.0   ||
# || | - [A.1] [MIN/REQ] [VERIFY]   : Verifies Floor 0 baton, firewall switches & identifier regex bounds.              | || [A.0] ITEM_1    ||
# || | - [A.2] [MIN/REQ] [VALIDATE] : Live adversarial probes on both Floor 2 cogs (`NULL:TRIPWIRE` & `-1:THROW`).      | || [A.0] ITEM_2    ||
# || | - [A.3] [STD]     [ASSERT]   : Counts `2/2` exported Floor 2 cogs via live `COMMAND` inspection loop.            | || [A.0] ITEM_3    ||
# || | - [A.4] [STD]     [EMERGE]   : Proves zero Track 0 symbol leakage into shared Floor 2 & binds `DAR_MAP 1..4`.    | || [A.0] ITEM_4    ||
# || | - [A.5] [MIN/REQ] [PROOF]    : Synthesizes `SEC1..SEC4` via Floor 0 `omnicode_t4_reduce` into Proof Sheet.       | || [A.0] ITEM_5    ||
# || | - [A.6] [MIN/REQ] [WHY]      : Tri-Audience contract sealing Floor 2 Airlock cleanly ahead of Block 5 Closing.   | || [A.0] ITEM_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Floor 0 Baton & Firewall Bounds) | Z=0 ALWAYS_PASS ]--------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Checks Floor 0 readiness baton via `omnicode_verify_ready_baton` and O.2/O.3 firewall & regex bounds.| || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Fails closed into DAR immediately if Floor 0 toolchain failed or O.2 read-only switches mutated.     | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Evaluates non-aborting `_rr_sec1` ahead of adversarial validation probes in `A.2`.                   | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Floor 0 Baton, Firewall & Regex Caliper ]----------------------------------------------------------- | || [A.1.1] VFY_CK  ||
# || | - - [ Group A.1.1.a: Signal Registers, Floor 0 Baton & Bounds ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
set(_rr_sec1 "+1:CLEAR")                                                                                              # | || [A.1.1] S1_INIT ||
set(_rr_sec2 "+1:CLEAR")                                                                                              # | || [A.1.1] S2_INIT ||
set(_rr_sec3 "+1:CLEAR")                                                                                              # | || [A.1.1] S3_INIT ||
set(_rr_sec4 "+1:CLEAR")                                                                                              # | || [A.1.1] S4_INIT ||
set(_rr_dar_sec "")                                                                                                   # | || [A.1.1] DS_INIT ||
set(_rr_dar_target "")                                                                                                # | || [A.1.1] DT_INIT ||
set(_rr_dar_restore "")                                                                                               # | || [A.1.1] DR_INIT ||
set(_rr_fault_msg "")                                                                                                 # | || [A.1.1] MG_INIT ||
omnicode_verify_ready_baton("${_rr_f0_ready}" "${_rr_f0_state}" _rr_f0_ok)                                            # | || [A.1.1] BTN_F0  ||
if(NOT _rr_f0_ok)                                                                                                     # | || [A.1.1] CHK_F0  ||
    set(_rr_sec1 "-1:THROW")                                                                                          # | || [A.1.1] S1_F0   ||
    set(_rr_dar_sec "A.1")                                                                                            # | || [A.1.1] DS_F0   ||
    set(_rr_dar_target "floor0_baton")                                                                                # | || [A.1.1] DT_F0   ||
    set(_rr_dar_restore "repair Floor 0 toolchain.cmake baton first")                                                 # | || [A.1.1] DR_F0   ||
    set(_rr_fault_msg "Registry Reader Floor 0 baton bad: r=${_rr_f0_ready} s=${_rr_f0_state}")                       # | || [A.1.1] MG_F0   ||
elseif(OMNI_REG_READER_PYTHON_ALLOWED OR OMNI_REG_READER_ALLOW_FETCH                                                  # | || [A.1.1] CHK_FW  ||
    OR NOT OMNI_REG_READER_IDENT_REGEX)                                                                               # | || [A.1.1] CHK_FW2 ||
    set(_rr_sec1 "-1:THROW")                                                                                          # | || [A.1.1] S1_FW   ||
    set(_rr_dar_sec "A.1")                                                                                            # | || [A.1.1] DS_FW   ||
    set(_rr_dar_target "firewall_regex")                                                                              # | || [A.1.1] DT_FW   ||
    set(_rr_dar_restore "lock O.2 firewall and O.3 identifier regex")                                                 # | || [A.1.1] DR_FW   ||
    set(_rr_fault_msg "Registry Reader Verify failed: firewall or regex invalid")                                     # | || [A.1.1] MG_FW   ||
endif()                                                                                                               # | || [A.1.1] END_S1  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Live Adversarial Guard Probes) | Z=0 NEVER_FAIL ]----------+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Probes both Floor 2 functions with hostile empty/bad/missing inputs (`NULL:TRIPWIRE` / `-1:THROW`).  | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Confirms malformed arguments or missing registries fail closed before any Track target is emitted.   | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Runs 4 negative domain probes without touching disk or adding CMake targets, then resets `LAST_*`.   | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial Reader & CTest Factory Domain Probes ]-------------------------------------------------- | || [A.2.1] ADV_RUN ||
# || | - - [ Group A.2.1.a: Quad Negative Reader & Label-Factory Probes ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
if(_rr_sec1 STREQUAL "+1:CLEAR" OR _rr_sec1 STREQUAL "0:CATCH")                                                       # | || [A.2.1] GATE_S1 ||
    if(COMMAND omnicode_read_include_registry AND COMMAND omnicode_register_ctest_label_targets)                      # | || [A.2.1] ADV_DO  ||
        omnicode_read_include_registry("" "_rr_adv" _rr_adv_n)                                                        # | || [A.2.1] ADV_1   ||
        if(NOT OMNI_REG_READER_LAST_T4 STREQUAL "NULL:TRIPWIRE")                                                      # | || [A.2.1] ADV_1C  ||
            set(_rr_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A1   ||
            set(_rr_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A1   ||
            set(_rr_dar_target "reader_empty_guard")                                                                  # | || [A.2.1] DT_A1   ||
            set(_rr_dar_restore "restore B.1.1 empty-arg NULL:TRIPWIRE guard")                                        # | || [A.2.1] DR_A1   ||
            set(_rr_fault_msg "Adversarial empty registry call did not trip NULL:TRIPWIRE")                           # | || [A.2.1] MG_A1   ||
        endif()                                                                                                       # | || [A.2.1] END_A1  ||
        omnicode_read_include_registry("__nonexistent__/registry.toml" "_rr_adv" _rr_adv_n)                           # | || [A.2.1] ADV_2   ||
        if(_rr_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_REG_READER_LAST_T4 STREQUAL "-1:THROW")                          # | || [A.2.1] ADV_2C  ||
            set(_rr_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A2   ||
            set(_rr_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A2   ||
            set(_rr_dar_target "reader_missing_guard")                                                                # | || [A.2.1] DT_A2   ||
            set(_rr_dar_restore "restore B.1.1 missing-file -1:THROW guard")                                          # | || [A.2.1] DR_A2   ||
            set(_rr_fault_msg "Adversarial missing registry call did not return -1:THROW")                            # | || [A.2.1] MG_A2   ||
        endif()                                                                                                       # | || [A.2.1] END_A2  ||
        omnicode_register_ctest_label_targets("bad:pfx" "a:b" _rr_adv_c)                                              # | || [A.2.1] ADV_3   ||
        if(_rr_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_REG_READER_LAST_T4 STREQUAL "NULL:TRIPWIRE")                     # | || [A.2.1] ADV_3C  ||
            set(_rr_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A3   ||
            set(_rr_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A3   ||
            set(_rr_dar_target "ctest_prefix_guard")                                                                  # | || [A.2.1] DT_A3   ||
            set(_rr_dar_restore "restore B.2.1 target_prefix regex NULL:TRIPWIRE guard")                              # | || [A.2.1] DR_A3   ||
            set(_rr_fault_msg "Adversarial bad prefix did not trip NULL:TRIPWIRE")                                    # | || [A.2.1] MG_A3   ||
        endif()                                                                                                       # | || [A.2.1] END_A3  ||
        omnicode_register_ctest_label_targets("_omni_rr_adv" "malformed_no_colon" _rr_adv_c)                          # | || [A.2.1] ADV_4   ||
        if(_rr_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_REG_READER_LAST_T4 STREQUAL "NULL:TRIPWIRE")                     # | || [A.2.1] ADV_4C  ||
            set(_rr_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A4   ||
            set(_rr_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A4   ||
            set(_rr_dar_target "ctest_pair_guard")                                                                    # | || [A.2.1] DT_A4   ||
            set(_rr_dar_restore "restore B.2.1 suffix:label pair NULL:TRIPWIRE guard")                                # | || [A.2.1] DR_A4   ||
            set(_rr_fault_msg "Adversarial malformed pair did not trip NULL:TRIPWIRE")                                # | || [A.2.1] MG_A4   ||
        endif()                                                                                                       # | || [A.2.1] END_A4  ||
        set(OMNI_REG_READER_LAST_T4 "+1:CLEAR")                                                                       # | || [A.2.1] RST_T4  ||
        set(OMNI_REG_READER_LAST_DAR "")                                                                              # | || [A.2.1] RST_DAR ||
    endif()                                                                                                           # | || [A.2.1] END_ADV ||
endif()                                                                                                               # | || [A.2.1] END_S2  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Live Assertions (2/2 Shared Cogs Exported) | Z=0 ASSERTIONS ]----------------+ || [STD] A.3 LIVE  ||
# || | DOC: WHAT - Verifies 2/2 exported Floor 2 shared cogs (`read_include_registry`, `register_ctest_label_targets`). | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees Track header leaves and root orchestrators always find both helpers ready on load.        | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Counts live `COMMAND` definitions against `OMNI_REG_READER_EXPECTED_COGS` (`2`).                     | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Exported Cog Count Loop (EQUAL 2 Cogs) ]------------------------------------------------------- | || [A.3.1] LIVE_R  ||
# || | - - [ Group A.3.1.a: Dynamic Exported-Cog Verification Loop ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
set(_rr_observed_cogs 0)                                                                                              # | || [A.3.1] OBS_0   ||
foreach(_rr_fn IN ITEMS omnicode_read_include_registry omnicode_register_ctest_label_targets)                         # | || [A.3.1] LP_FN   ||
    if(COMMAND "${_rr_fn}")                                                                                           # | || [A.3.1] IF_FN   ||
        math(EXPR _rr_observed_cogs "${_rr_observed_cogs} + 1")                                                       # | || [A.3.1] INC_FN  ||
    endif()                                                                                                           # | || [A.3.1] END_IF  ||
endforeach()                                                                                                          # | || [A.3.1] END_LP  ||
if(NOT _rr_observed_cogs EQUAL OMNI_REG_READER_EXPECTED_COGS)                                                         # | || [A.3.1] CHK_N   ||
    set(_rr_sec3 "-1:THROW")                                                                                          # | || [A.3.1] S3_N    ||
    if(NOT _rr_dar_sec)                                                                                               # | || [A.3.1] DAR_G3  ||
        set(_rr_dar_sec "A.3")                                                                                        # | || [A.3.1] DS_N    ||
        set(_rr_dar_target "exported_cogs")                                                                           # | || [A.3.1] DT_N    ||
        set(_rr_dar_restore "restore B.1.1 and B.2.1 registry reader functions")                                      # | || [A.3.1] DR_N    ||
        set(_rr_fault_msg "Registry Reader expected 2 cogs, observed ${_rr_observed_cogs}")                           # | || [A.3.1] MG_N    ||
    endif()                                                                                                           # | || [A.3.1] END_D3  ||
endif()                                                                                                               # | || [A.3.1] END_S3  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - 1-Layer-Up Purity, Signals & DAR_MAP | Z=0 EMERGENCE ]-----------------------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Verifies zero Track 0 symbol leakage into shared Floor 2 and records `DAR_MAP 1..4` coordinates.     | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Floor 2 genuinely reusable across Tracks 0..7 without coupling upward into Track 0 modules.    | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Checks `NOT COMMAND omnicode_add_track0_probe` and publishes deterministic `DAR_MAP 1..4` entries.   | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Track-Agnostic Purity Check ]---------------------------------------------------------- | || [A.4.1] SIG_MAP ||
# || | - - [ Group A.4.1.a: Zero Track-Private Leakage Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
if(COMMAND omnicode_add_track0_probe)                                                                                 # | || [A.4.1] CHK_LK  ||
    set(_rr_sec4 "-1:THROW")                                                                                          # | || [A.4.1] S4_LK   ||
    if(NOT _rr_dar_sec)                                                                                               # | || [A.4.1] DAR_G4  ||
        set(_rr_dar_sec "A.4")                                                                                        # | || [A.4.1] DS_LK   ||
        set(_rr_dar_target "track0_leak")                                                                             # | || [A.4.1] DT_LK   ||
        set(_rr_dar_restore "remove Track-private symbols from shared Floor 2 reader")                                # | || [A.4.1] DR_LK   ||
        set(_rr_fault_msg "Track 0 symbol leaked into shared Floor 2 registry_reader")                                # | || [A.4.1] MG_LK   ||
    endif()                                                                                                           # | || [A.4.1] END_D4  ||
endif()                                                                                                               # | || [A.4.1] END_S4  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------- | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Floor 2 Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 -> target=floor0_baton+regex | fix=repair Floor 0 baton or O.2/O.3 firewall & regex bounds    | || [A.4.2] DAR_1   ||
# || | DAR_MAP 2: sec=A.2 -> target=domain_guards | fix=restore B.1.1/B.2.1 NULL:TRIPWIRE & -1:THROW input guards       | || [A.4.2] DAR_2   ||
# || | DAR_MAP 3: sec=A.3 -> target=exported_cogs | fix=sync B.1.1 + B.2.1 shared function definitions (`2/2`)          | || [A.4.2] DAR_3   ||
# || | DAR_MAP 4: sec=A.4 -> target=track0_leak | fix=keep Floor 2 registry_reader strictly track-agnostic              | || [A.4.2] DAR_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [MIN/REQ] [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]---+ || [MIN/REQ] A.5   ||
# || | DOC: WHAT - Reduces `A.1..A.4` via Floor 0 `omnicode_t4_reduce` into `OMNI_CMAKE_REGISTRY_READER_T4_VERDICT`.    | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Preserves Block 5 as the sole commit/halt judge across `+1`, `0`, `-1`, and `NULL` outcomes.         | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Invokes `omnicode_t4_reduce` and exports DAR coordinates cleanly to Block 5 Closing.                 | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Live T4 Proof Sheet Reduction & DAR Export ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Floor 2 T4 Synthesis & DAR Exports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
if(COMMAND omnicode_t4_reduce)                                                                                        # | || [A.5] IF_RED    ||
    omnicode_t4_reduce(                                                                                               # | || [A.5] CALL_RED  ||
        "${_rr_sec1}" "${_rr_sec2}" "${_rr_sec3}" "${_rr_sec4}"                                                       # | || [A.5] ARG_RED   ||
        OMNI_CMAKE_REGISTRY_READER_T4_VERDICT OMNI_CMAKE_REGISTRY_READER_VALIDITY                                     # | || [A.5] OUT_REDA  ||
        OMNI_CMAKE_REGISTRY_READER_SOUNDNESS)                                                                         # | || [A.5] OUT_REDB  ||
else()                                                                                                                # | || [A.5] EL_RED    ||
    set(OMNI_CMAKE_REGISTRY_READER_VALIDITY "INVALID")                                                                # | || [A.5] FB_VAL    ||
    set(OMNI_CMAKE_REGISTRY_READER_SOUNDNESS "CONFUSED")                                                              # | || [A.5] FB_SND    ||
    set(OMNI_CMAKE_REGISTRY_READER_T4_VERDICT "NULL:HALT")                                                            # | || [A.5] FB_VRD    ||
endif()                                                                                                               # | || [A.5] END_SYN   ||
set(OMNI_CMAKE_REGISTRY_READER_DAR_SEC "${_rr_dar_sec}")                                                              # | || [A.5] EXP_DS    ||
set(OMNI_CMAKE_REGISTRY_READER_DAR_TARGET "${_rr_dar_target}")                                                        # | || [A.5] EXP_DT    ||
set(OMNI_CMAKE_REGISTRY_READER_DAR_RESTORE "${_rr_dar_restore}")                                                      # | || [A.5] EXP_DR    ||
set(OMNI_CMAKE_REGISTRY_READER_FAULT_MSG "${_rr_fault_msg}")                                                          # | || [A.5] EXP_MSG   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Confirms our shared registry reader and Ninja shortcut maker reject broken inputs       : || [A.6] HUMAN     ||
# ||   :   cleanly before any Track header list or test target is generated.                                            : || [A.6] HUMAN+    ||
# ||   : For Intermediate Developers: Exercises Floor 0 baton verification, 4 adversarial input probes, live `2/2`      : || [A.6] INTERMED  ||
# ||   :   `COMMAND` counting & zero Track-private leakage without touching disk or emitting fake build targets.        : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-aborting `cmake_audit.module` at Floor 2 (`rank=2`, `airlock_only`)  : || [A.6] ENGINE    ||
# ||   :   synthesizing `SEC1..SEC4` via Floor 0 `omnicode_t4_reduce` ahead of Block 5 4-way baton routing.             : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=cmake_audit.module | archetype=operational | floor=2 | rank=2 | verify=true              : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ validate=true | t4_tripwires=true | four_sections=true | live_assertions=true                 : || [A.6] CONTR_2   ||
# ||   : @audit_contract+ proof_sheet=true | dar_table=true | bounds_checked=true | non_destructive=true | no_leak=true : || [A.6] CONTR_3   ||
# ||   : @audit_contract+ airlock_only=true | audience=tri | schema_tier=standard | subsections=6 | groups=6            : || [A.6] CONTR_4   ||
# ||   : Floor 2 Registry Reader Airlock locked; handing verdict baton cleanly across Audit --> Closing seam.           : || [A.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | FLOOR 2 | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | C.1 Baton Router | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Tri-Aud+Key        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=cmake_closing.module | floor=2 | PLAY..WITNESS) | Z=0 T4 PORT ]--------------------+ || [MIN/REQ] C.0   ||
# || | - [C.1] [MIN/REQ] [PLAY]    : Live 4-way T4 baton router exporting `OMNI_CMAKE_REGISTRY_READER_READY`.           | || [C.0] ITEM_1    ||
# || | - [C.2] [STD]     [PROJECT] : 4 safe-stop exit positions (`OMNI_REG_READER_T4_*`) aligned with Triple-Rail T4.   | || [C.0] ITEM_2    ||
# || | - [C.3] [MIN/REQ] [RECORD]  : Floor 2 Proof Card + root orchestrator cleanup delegation boundary.                | || [C.0] ITEM_3    ||
# || | - [C.4] [MIN/REQ] [COMMIT]  : `@closing_contract` commit gate locking `pass_on` / `rest` / `refused`.            | || [C.0] ITEM_4    ||
# || | - [C.5] [MIN/REQ] [WITNESS] : Tri-Audience WHY, 4 witness clauses & derived 3rd Scripture key.                   | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] [EXEC] Live 4-Way Floor 2 Baton Router & Triple-Rail Airlock | Z=0 EXEC ]--------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Routes Block 4 `OMNI_CMAKE_REGISTRY_READER_T4_VERDICT` across `+1`, `0`, `-1`, `NULL` arms.          | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Exports `OMNI_CMAKE_REGISTRY_READER_READY` only when Floor 2 clears (`+1:PROCEED` or `0:AWAIT`).     | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Executes `if/elseif` 4-way router with Triple-Rail reverse walk + DAR output on failure.             | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Parent Baton Export & Live 4-Way Verdict Switch ]--------------------------------------------------- | || [C.1.1] BATON   ||
# || | - - [ Group C.1.1.a: Quad-State Floor 2 Baton Router ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
if(OMNI_CMAKE_REGISTRY_READER_T4_VERDICT STREQUAL "+1:PROCEED")                                                       # | || [C.1.1] SW_P1   ||
    set(OMNI_CMAKE_REGISTRY_READER_COMMIT_MODE "pass_on")                                                             # | || [C.1.1] CMT_P1  ||
    set(OMNI_CMAKE_REGISTRY_READER_CLOSING_STATE "+1:PROCEED")                                                        # | || [C.1.1] ST_P1   ||
    set(OMNI_CMAKE_REGISTRY_READER_READY TRUE)                                                                        # | || [C.1.1] RDY_P1  ||
    set(OMNI_CMAKE_REGISTRY_READER_STATUS "FLOOR2_REGISTRY_READER_SEALED")                                            # | || [C.1.1] STAT_P1 ||
    message(STATUS "[omni-cmake:reg-reader] +1:PROCEED "                                                              # | || [C.1.1] LOG_P1  ||
        "cogs=${_rr_observed_cogs}/2 track_agnostic=true")                                                            # | || [C.1.1] LOG_P1B ||
elseif(OMNI_CMAKE_REGISTRY_READER_T4_VERDICT STREQUAL "0:AWAIT")                                                      # | || [C.1.1] SW_0    ||
    set(OMNI_CMAKE_REGISTRY_READER_COMMIT_MODE "rest")                                                                # | || [C.1.1] CMT_0   ||
    set(OMNI_CMAKE_REGISTRY_READER_CLOSING_STATE "0:AWAIT")                                                           # | || [C.1.1] ST_0    ||
    set(OMNI_CMAKE_REGISTRY_READER_READY TRUE)                                                                        # | || [C.1.1] RDY_0   ||
    set(OMNI_CMAKE_REGISTRY_READER_STATUS "FLOOR2_REGISTRY_READER_AWAIT")                                             # | || [C.1.1] STAT_0  ||
    message(STATUS "[omni-cmake:reg-reader] 0:AWAIT -> Floor 2 standing by calmly")                                   # | || [C.1.1] LOG_0   ||
elseif(OMNI_CMAKE_REGISTRY_READER_T4_VERDICT STREQUAL "-1:ROLLBACK")                                                  # | || [C.1.1] SW_N1   ||
    set(OMNI_CMAKE_REGISTRY_READER_COMMIT_MODE "refused")                                                             # | || [C.1.1] CMT_N1  ||
    set(OMNI_CMAKE_REGISTRY_READER_CLOSING_STATE "-1:ROLLBACK")                                                       # | || [C.1.1] ST_N1   ||
    set(OMNI_CMAKE_REGISTRY_READER_READY FALSE)                                                                       # | || [C.1.1] RDY_N1  ||
    set(OMNI_CMAKE_REGISTRY_READER_STATUS "FLOOR2_REGISTRY_READER_ROLLBACK")                                          # | || [C.1.1] STAT_N1 ||
    message(FATAL_ERROR                                                                                               # | || [C.1.1] HLT_N1A ||
        "[omni-cmake:reg-reader] ROLLBACK Closing<--Audit(${OMNI_CMAKE_REGISTRY_READER_DAR_SEC}"                      # | || [C.1.1] HLT_N1B ||
        ":${OMNI_CMAKE_REGISTRY_READER_DAR_TARGET})<--Body(${OMNI_REG_READER_BODY_T4}) "                              # | || [C.1.1] HLT_N1C ||
        "msg=${OMNI_CMAKE_REGISTRY_READER_FAULT_MSG} "                                                                # | || [C.1.1] HLT_N1D ||
        "fix=${OMNI_CMAKE_REGISTRY_READER_DAR_RESTORE}")                                                              # | || [C.1.1] HLT_N1E ||
else()                                                                                                                # | || [C.1.1] SW_NL   ||
    set(OMNI_CMAKE_REGISTRY_READER_COMMIT_MODE "refused")                                                             # | || [C.1.1] CMT_NL  ||
    set(OMNI_CMAKE_REGISTRY_READER_CLOSING_STATE "NULL:HALT")                                                         # | || [C.1.1] ST_NL   ||
    set(OMNI_CMAKE_REGISTRY_READER_READY FALSE)                                                                       # | || [C.1.1] RDY_NL  ||
    set(OMNI_CMAKE_REGISTRY_READER_STATUS "FLOOR2_REGISTRY_READER_HALT")                                              # | || [C.1.1] STAT_NL ||
    message(FATAL_ERROR                                                                                               # | || [C.1.1] HLT_NL0 ||
        "[omni-cmake:reg-reader] HALT<--Audit(${OMNI_CMAKE_REGISTRY_READER_T4_VERDICT})"                              # | || [C.1.1] HLT_NLA ||
        "<--Body(${OMNI_REG_READER_BODY_T4}): "                                                                       # | || [C.1.1] HLT_NLB ||
        "${OMNI_CMAKE_REGISTRY_READER_FAULT_MSG}")                                                                    # | || [C.1.1] HLT_NLC ||
endif()                                                                                                               # | || [C.1.1] END_SW  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Safe-Stop 4 Exits & Triple-Rail Diagnostics | Z=0 PROJECT ]-----------------------------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Maps Block 4 proof onto 4 safe-stop exits & Triple-Rail (`Closing<--Audit<--Body`) policy.           | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Routes malformed registry inputs or Floor 0 baton faults cleanly via DAR without blind aborts.       | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Publishes `OMNI_REG_READER_T4_*` variables bound 1:1 to `Closing <-- Audit <-- Body` reverse walk.   | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Registry Reader Exit Positions (OMNI_REG_READER_T4_*) ]--------------------------  | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Quad-State Registry Reader Exit Labels ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
set(OMNI_REG_READER_T4_PROCEED "+1:PROCEED -> TOML reader & CTest label factory clear")                               # | || [C.2.1] POS_1   ||
set(OMNI_REG_READER_T4_AWAIT "0:AWAIT -> Floor 2 reader standing by calmly without mutating parent")                  # | || [C.2.1] POS_2   ||
set(OMNI_REG_READER_T4_ROLLBACK "-1:ROLLBACK -> Closing<--Audit<--Body catches baton or cog fault")                   # | || [C.2.1] POS_3   ||
set(OMNI_REG_READER_T4_HALT "NULL:HALT -> Single->0:AWAIT; Double/Triple HALT locks parent build")                    # | || [C.2.1] POS_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Proof Card & Registry Reader Lifecycle Boundary | Z=0 RECORD ]-----------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Binds Floor 2 reader/factory cogs + `A.5` Proof Sheet into one Proof Card without disk writes.       | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Floor 2 strictly read-only on source files while delegating clean targets to parent root.      | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records Proof Card metadata & binds parent CMake orchestrator ownership of build cleanup.            | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Registry Reader Proof Card Record & Parent Delegation ]--------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Card & Read-Only Clean Rule ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=FLOOR2_REGISTRY_READER_SEALED | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | owner=parent `CMakeLists.txt` orchestrator   | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Registry reader never writes or deletes files; cleanup stays scoped to root Ninja build targets.   | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Exports baton ONLY on pass_on (+1:PROCEED) or settled rest (0:AWAIT); halts -1/NULL back to B1.    : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=cmake_closing.module | archetype=operational | floor=2 | rank=2 | role=registry_reader : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | triple_rail=true | proof_bound=true                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true | audience=tri       : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ schema_tier=standard | subsections=3 | groups=3                                             : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Confirms our shared single-source header reader and Ninja shortcut builder are healthy  : || [C.5] HUMAN     ||
# ||   :   and ready to serve every Track cleanly without duplicating file rosters.                                     : || [C.5] HUMAN+    ||
# ||   : For Intermediate Developers: Connects C.1 4-way baton routing, `OMNI_REG_READER_T4_*` safe-stop diagnostics &  : || [C.5] INTERMED  ||
# ||   :   read-only `CLEAN_RULE` directly to downstream `headers.cmake` and root `CMakeLists.txt` callers.             : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `cmake_closing.module` C.1 `[EXEC]` router, Triple-Rail reverse    : || [C.5] ENGINE    ||
# ||   :   walk, `2/2` track-agnostic cogs & ALGO-02 V2 triadic witness sealing at Floor 2 (`rank=2`).                  : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; releasing Floor 2 registry-reader baton cleanly. : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Floor 2 sits quietly ready on standby when parent orchestrator rests.       : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Triple-Rail reverse walk pinpoints Floor 0 baton or cog fault in DAR_MAP.   : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Leaked project(), file(REMOVE), or bogus domain locks module inclusion.     : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Luke 2:28 (open:WEB) [C102.223[++-+0]]                                                    : || [C.5] 3RD_KEY   ||
# ||   :   "then he received him into his arms, and blessed God, and said,"                                             : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
