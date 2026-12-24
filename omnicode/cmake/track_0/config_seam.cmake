# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 0 FLOOR 4 CONFIG SEAM | FLOOR 4   | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Tri-Aud | M.9 Contract    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]------------------+ || [M.0] OPEN      ||
# || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates. | || [M.0] ITEM_1    ||
# || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
# || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.         | || [M.0] ITEM_3    ||
# || | - [M.8]      Tri-Audience Purpose  : Everyday Builder + Intermediate Dev + Senior/CPI-SI Floor 4 Config Seam.    | || [M.0] ITEM_4    ||
# || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).      | || [M.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [M.1] OPEN      ||
# || | ---[ M.1.1: Project & File Lineage ]---------------------------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          cmake/track_0/config_seam.cmake                                                                   | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Build Ontology ]----------------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.cmake.track0.config_seam                                                                 | || [M.2] ID        ||
# || | @group         track0.cmake.floor3_config_seam                                                                   | || [M.2] GROUP     ||
# || | @layer         Track 0 Floor 4 - Pure-CMake Bedrock Policy Config Seam & Generated Header Stager                 | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Active Cog Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     operational | cmake_module                                                                        | || [M.2] KIND      ||
# || | @ontology      ACTIVE build_cog [ cmake_module ] | Floor 4 Track 0 Config Seam | Option A 143+1 LF = 144 B       | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ]-------------------------------------------------------- | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-12-12                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-23                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [M.4] OPEN      ||
# || | ---[ M.4.1: System Ownership & Maturity Posture ]--------------------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Track 0 Silicon & Hardware Foundation (Floor 4 Config-to-Header Seam)                    | || [M.4] SYSTEM    ||
# || | @role          Parse 21-Table / 328-Valve bedrock_config.toml Into Out-of-Source bedrock_config.gen.h & Probe    | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B; 21 Policy Tables / 328 Valves Staged Out-of-Source)            | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Build Drawers ]--------------------------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Chassis, Scale & W^X Passivity ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       zero-deps | pure CMake >=3.20 | out-of-source generated_config | Triple-Rail T4 | wx_safe         | || [M.5] PROFILE   ||
# || | @scale         O(L) single-pass parser over bedrock_config.toml (21 policy tables, 328 bounded compile valves)   | || [M.5] SCALE     ||
# || | @wx_safe       true                                                                                              | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Generator & Custom Tags ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.5.1.b   ||
# || | @format        cmake_module | track0_config_seam                                                                 | || [EXT] FORMAT    ||
# || | @generator     Ninja out-of-source (`../target/cmake_track0`) via `<TRACK 0>/CMakeLists.txt`                     | || [EXT] GENERATOR ||
# || | @envelope      NULL:HALT | MIN=SRC_FALLBACK(0) | IDEAL=SRC_CONFIG(328) | MAX=C11+CXX20_DUAL_SEAM_PROBES          | || [EXT] ENVELOPE  ||
# || | @tags          domain:build class:cmake_module floor:4 rank:4 track:0 valves:328 t4:triple_rail                  | || [EXT] CUSTOM    ||
# || | ---[ M.6.1: Directional Seams & Hard Invariants ]--------------------------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: toolchain, probe_factory, headers, bedrock_config.toml | out: probe_matrix, CMakeLists.txt    | || [M.6] WIRING    ||
# || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active CMake; 80 banner).  | || [M.6] INVAR 1   ||
# || |                2. Zero Python; writes strictly inside CMAKE_BINARY_DIR via Floor 1 omnicode_write_if_changed.    | || [M.6] INVAR 2   ||
# || |                3. Every generated #define is #ifndef-guarded so CLI -D overrides keep precedence over config.    | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [M.7] OPEN      ||
# ||   : @scripture_kjv Acts 17:26                                                                                      : || [Z:-1] KJV (0)  ||
# ||   :   "And hath made of one blood all nations of men for to dwell on all the face of the earth, and hath           : || [Z:-1] ANCHOR   ||
# ||   :    determined the times before appointed, and the bounds of their habitation;" [C113.90[0-0--]]                : || [Z:-1] ANCHOR+  ||
# ||   : @scripture_web Hebrews 6:18                                                                                    : || [Z:-1] WEB (+1) ||
# ||   :   "that by two immutable things, in which it is impossible for God to lie, we may have a strong encouragement, : || [Z:-1] LIGHT    ||
# ||   :    who have fled for refuge to take hold of the hope set before us." [C123.184[+-+00]]                         : || [Z:-1] LIGHT+   ||
# ||   : @principle     Bounded compile-time configuration valves stay clamped strictly inside immutable bedrock axioms : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:b667a46c4d48bda9c7631fc9:50bda4ae882e8ec78266f7863e49cfaf90b43fe879ed5250       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -  + || [M.8] OPEN      ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Reads Track 0's `bedrock_config.toml` dials directly inside CMake and generates the   : || [M.8] HUMAN     ||
# ||   :     optional `bedrock_config.gen.h` header in the build folder without Python or touching source files.        : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Translates 21 policy tables (328 valves) into `#ifndef`-guarded macros via      : || [M.8] INTERMED  ||
# ||   :     Floor 1 `omnicode_write_if_changed` and exposes the isolated `omnicode_track0_bedrock_gen_config` target.  : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Implements Floor 4 (`rank=4`, `deps=[0,1,3]`), verifying 103/103       : || [M.8] ENGINE    ||
# ||   :     bedrock headers, `HAS_GEN_CONFIG == 1`, and full-hub Twin-Rail `0:CATCH` across C11 and C++20 seam probes. : || [M.8] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [M.9] OPEN      ||
# ||   : @metadata_contract archetype=cmake_module | floor=4 | rank=4 | deps=3 | seal=V2 | wx_safe=true | no_leak=true  : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, 21-table / 328-valve config seam contract, W^X passivity & V2 witness locked; yielding to Block 2.   : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B CMake Module (Floor 4)    | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Guard+Deps | O.2 Firewall | O.3 Quotas | O.4 Seam | O.5 Tri-Aud | O.6 Gate       || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Floor 4 Config Seam Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
# || | - [O.1] Guard+Deps : Locks `include_guard(GLOBAL)` and climbs strictly from Floors 0, 1 & 3 (`0,1,3 < 4`).       | || [O.0] ITEM_1    ||
# || | - [O.2] Firewall   : Zero-Python / Zero-Fetch lock + opt-in `OMNI_TRACK0_USE_GEN_CONFIG` (default OFF).          | || [O.0] ITEM_2    ||
# || | - [O.3] Quotas     : Pins 21 policy tables, 328 valves & out-of-source `generated_config/bedrock` stage paths.   | || [O.0] ITEM_3    ||
# || | - [O.4] Baton Seam : Snapshots Floors 0, 1 & 3 readiness batons and `bedrock_config.toml` source path upfront.   | || [O.0] ITEM_4    ||
# || | - [O.5] Projection : Tri-Audience intake lens for Floor 4 Config Seam module.                                    | || [O.0] ITEM_5    ||
# || | - [O.6] Intake Gate: Exports `@intake_posture` contract and hands baton cleanly into Block 3 Body.               | || [O.0] ITEM_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: Global Idempotent Include Guard & Monotonic Floor 0/1/3 Imports | Z=0 THRESHOLD ]-----------------------+ || [REQ] O.1 GUARD ||
# || | DOC: WHAT - Locks `include_guard(GLOBAL)` and imports Floors 0 (`toolchain`), 1 (`probe_factory`), 3 (`headers`).| || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees T4 reducer, out-of-source writer & `omnicode_track0_bedrock` target exist before Floor 4. | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Calls `include_guard(GLOBAL)` followed by strictly lower-rank module includes (`0, 1, 3 < 4`).       | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Global Include Guard & Lower-Floor Mounts ]--------------------------------------------------------- | || [O.1.1] GUARD   ||
# || | - - [ Group O.1.1.a: Idempotent Guard & Floors 0/1/3 Imports ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
include_guard(GLOBAL)                                                                                                 # | || [O.1] INC_GUARD ||
include(toolchain)                                                                                                    # | || [O.1] INC_TC    ||
include(probe_factory)                                                                                                # | || [O.1] INC_PF    ||
include(track_0/headers)                                                                                              # | || [O.1] INC_HDR   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: Zero-Dep Offline Firewall & Optional Default-Target Mount Switch | Z=0 FIREWALL ]-----------------------+ || [O.2] FIREWALL  ||
# || | DOC: WHAT - Locks zero-Python/zero-Fetch rules and exposes `OMNI_TRACK0_USE_GEN_CONFIG` (default OFF).           | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps base `omnicode_track0_bedrock` testing `SRC_FALLBACK (0)` while `gen_config` proves `1`.       | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Sets immutable `FALSE` firewall flags and optional `OMNI_TRACK0_USE_GEN_CONFIG` CMake switch.        | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline Policy & Opt-In Generated Config Mount ]---------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: No-Python, No-Fetch & Default-Off Option ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
set(OMNI_T0_CFG_SEAM_PYTHON_ALLOWED FALSE)                                                                            # | || [O.2] NO_PYTHON ||
set(OMNI_T0_CFG_SEAM_ALLOW_FETCH FALSE)                                                                               # | || [O.2] NO_FETCH  ||
option(OMNI_TRACK0_USE_GEN_CONFIG "Mount bedrock_config.gen.h onto omnicode_track0_bedrock" OFF)                      # | || [O.2] OPT_MOUNT ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: Canonical Policy Table Roster, Valve Quota & Stage Subdir | Z=0 QUOTAS ]--------------------------------+ || [O.3] QUOTAS    ||
# || | DOC: WHAT - Locks 21 policy table names, 328 total valve quota & out-of-source `generated_config` staging paths. | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Catches any added/dropped knob in `bedrock_config.toml` before mismatched valves reach C headers.    | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Declares expected counts, policy table allowlist & `CMAKE_CURRENT_BINARY_DIR` generated root.        | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Policy Table Allowlist, 328-Valve Quota & Stage Root ]---------------------------------------------- | || [O.3.1] QUOTAS  ||
# || | - - [ Group O.3.1.a: 21 Tables, 328 Valves & Out-of-Source Paths ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
set(OMNI_T0_CFG_EXPECTED_TABLES 21)                                                                                   # | || [O.3] EXP_TBL   ||
set(OMNI_T0_CFG_EXPECTED_VALVES 328)                                                                                  # | || [O.3] EXP_VLV   ||
set(OMNI_T0_CFG_POLICY_TABLES                                                                                         # | || [O.3] TBL_BEG   ||
    prelude_policy chassis_policy stack_budgets sentinels_policy scanner_policy                                       # | || [O.3] TBL_L1    ||
    trit_policy integrity_policy time_policy std_policy vault_policy registers_policy                                 # | || [O.3] TBL_L2    ||
    isa_policy capabilities_policy fs_policy landmarks_policy embodiment_policy                                       # | || [O.3] TBL_L3    ||
    sabbath_policy quarantine_policy readers_policy bedrock_policy limb_routing)                                      # | || [O.3] TBL_L4    ||
set(OMNI_T0_GEN_CONFIG_ROOT "${CMAKE_CURRENT_BINARY_DIR}/generated_config")                                           # | || [O.3] GEN_ROOT  ||
set(OMNI_T0_GEN_CONFIG_HDR "${OMNI_T0_GEN_CONFIG_ROOT}/bedrock/bedrock_config.gen.h")                                 # | || [O.3] GEN_HDR   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: Upstream Floors 0, 1 & 3 Baton Intake & Source Config Anchor | Z=0 SEAM ]-------------------------------+ || [O.4] SEAM      ||
# || | DOC: WHAT - Captures Floors 0, 1 & 3 readiness batons and default `bedrock_config.toml` source path upfront.     | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Lets Block 4 Airlock fail closed into DAR if any lower floor aborted or config file vanished.        | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Snapshots `_cs_f0..f2_ready` and `OMNI_T0_BEDROCK_CONFIG_TOML` without touching source tree.         | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Upstream Floor Batons & Config SSOT Anchor ]-------------------------------------------------------- | || [O.4.1] SEAM    ||
# || | - - [ Group O.4.1.a: Floors 0/1/3 Batons & Source TOML Path ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
set(_cs_f0_ready "${OMNI_CMAKE_TOOLCHAIN_READY}")                                                                     # | || [O.4] F0_RDY    ||
set(_cs_f0_state "${OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE}")                                                             # | || [O.4] F0_ST     ||
set(_cs_f1_ready "${OMNI_CMAKE_PROBE_FACTORY_READY}")                                                                 # | || [O.4] F1_RDY    ||
set(_cs_f1_state "${OMNI_CMAKE_PROBE_FACTORY_CLOSING_STATE}")                                                         # | || [O.4] F1_ST     ||
set(_cs_f2_ready "${OMNI_TRACK0_HEADERS_READY}")                                                                      # | || [O.4] F2_RDY    ||
set(_cs_f2_state "${OMNI_TRACK0_HEADERS_CLOSING_STATE}")                                                              # | || [O.4] F2_ST     ||
set(OMNI_T0_BEDROCK_CONFIG_TOML                                                                                       # | || [O.4] CFG_SRC1  ||
    "${CMAKE_CURRENT_SOURCE_DIR}/config/bedrock_config/bedrock_config.toml")                                          # | || [O.4] CFG_SRC2  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - - + || [O.5] Z=-1 BOX  ||
# ||   : For Everyday Builders: Connects `bedrock_config.toml` to CMake safely so compile switches match TOML 1:1.      : || [O.5] HUMAN     ||
# ||   : For Intermediate Developers: Pins all 21 policy tables (`328` valves) and `generated_config/` staging paths    : || [O.5] INTERMED  ||
# ||   :   ahead of Body parser and probe-source stager functions without modifying source directories.                 : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Establishes Floor 4 (`rank=4`, `deps=[0,1,3]`) quotas and stage roots    : || [O.5] ENGINE    ||
# ||   :   under `cmake_opening.module` (`OMNI_TRACK0_USE_GEN_CONFIG=OFF` default preserving `SRC_FALLBACK`).           : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.6] Z=-1 BOX  ||
# ||   : @intake_posture class=cmake_opening.module | deps=3 | floor=4 | rank=4 | tables=21 | valves=328                : || [O.6] POSTURE   ||
# ||   : @intake_posture+ zero_python=true | wx_safe=true | audience=tri | schema_tier=standard                         : || [O.6] POSTURE+  ||
# ||   : @intake_posture+ subsections=4 | groups=4                                                                      : || [O.6] POSTURE++ ||
# ||   : Floors 0, 1 & 3 batons snapped; yielding cleanly from Block 2 Opening into Block 3 Body.                       : || [O.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure-CMake Config Parser & Probe Stager    | [Z:+1] BODY    || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Chart | [B.1] TOML -> bedrock_config.gen.h | [B.2] Gen-Config Probe Stager | [B.3] Dual WHY  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Floor 4 Config Seam Cog Map (class=cmake_body.module | B.1..B.2 -> B.3) | Z=0 MAP ]----+ || [B.0] ORG CHART ||
# || | B.0 Internal Flow (Y-Space):                                                                                     | || [B.0] FLOW      ||
# || |   [O.6] -> [B.1] omnicode_stage_track0_bedrock_config() -> [B.2] omnicode_stage_track0_gen_config_probe() -> B.3 | || [B.0] PIPELINE  ||
# || | - [B.1] [Square] Config Seam Stager  : Parses 21 tables / 328 valves & publishes `..._bedrock_gen_config` target.| || [B.0] ITEM_1    ||
# || | - [B.2] <Triangle> Seam Probe Stager : Stages polyglot C11/C++20 `track0_gen_config_probe.c` via Floor 1 writer. | || [B.0] ITEM_2    ||
# || | - [B.3] {Circle} Tri-Aud WHY         : Locks 2 exported Floor 4 cogs & `#ifndef` precedence before Block 4.      | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] Pure-CMake `bedrock_config.toml` Parser & Out-of-Source Header Stager | Z=0 CFG_PARSER ]-------+ || [B.1] CFG_STG   ||
# || | DOC: WHAT - Parses all 21 policy tables (328 valves), writes `bedrock_config.gen.h` & exports INTERFACE target.  | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Translates TOML keys cleanly into exact header O.4.2 macros without colliding with hub B.1.1 flags.  | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Streams lines via `file(READ)` O(V), maps keys deterministically & writes via `write_if_changed`.    | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Key-to-Macro Translator Helper (`_omnicode_t0_cfg_append_valve`) ]---------------------------------- | || [B.1.1] MAP_FN  ||
# || | - - [ Group B.1.1.a: Deterministic TOML-Key to #ifndef Macro Mapper ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
function(_omnicode_t0_cfg_append_valve key_name raw_val out_snip_var)                                                 # | || [B.1.1] SIG_MAP ||
    set(_cval "${raw_val}")                                                                                           # | || [B.1.1] VAL_0   ||
    if(_cval MATCHES "^\"(0[xX][0-9A-Fa-f]+)\"$")                                                                     # | || [B.1.1] IF_HEX  ||
        set(_cval "${CMAKE_MATCH_1}")                                                                                 # | || [B.1.1] UNQ_HEX ||
    elseif(_cval MATCHES "^-[0-9]+$")                                                                                 # | || [B.1.1] IF_NEG  ||
        set(_cval "(${_cval})")                                                                                       # | || [B.1.1] PAR_NEG ||
    endif()                                                                                                           # | || [B.1.1] END_VAL ||
    set(_macros "")                                                                                                   # | || [B.1.1] MAC_0   ||
    if(key_name STREQUAL "default_direct_include")                                                                    # | || [B.1.1] K_DDI   ||
        set(_macros "OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE")                                                            # | || [B.1.1] M_DDI   ||
        set(_ddi_all 0)                                                                                               # | || [B.1.1] DDI_0   ||
        if(_cval STREQUAL "\"ALL\"")                                                                                  # | || [B.1.1] DDI_IF  ||
            set(_ddi_all 1)                                                                                           # | || [B.1.1] DDI_1   ||
        endif()                                                                                                       # | || [B.1.1] DDI_END ||
        string(CONCAT _snip "#ifndef OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE\n"                                           # | || [B.1.1] DDI_A1  ||
            "#define OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE ${_cval}\n#endif\n"                                          # | || [B.1.1] DDI_A2  ||
            "#ifndef OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE_ALL\n"                                                       # | || [B.1.1] DDI_A3  ||
            "#define OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE_ALL ${_ddi_all}\n#endif\n")                                  # | || [B.1.1] DDI_A4  ||
        set("${out_snip_var}" "${_snip}" PARENT_SCOPE)                                                                # | || [B.1.1] DDI_ST  ||
        return()                                                                                                      # | || [B.1.1] DDI_RET ||
    elseif(key_name STREQUAL "stage_explicit_default")                                                                # | || [B.1.1] K_SED   ||
        set(_macros "OMNI_BEDROCK_STAGE_EXPLICIT_DEFAULT")                                                            # | || [B.1.1] M_SED   ||
    elseif(key_name STREQUAL "default_bedrock_mask_hex")                                                              # | || [B.1.1] K_BDM   ||
        set(_macros "OMNI_BEDROCK_DEFAULT_MASK_HEX")                                                                  # | || [B.1.1] M_BDM   ||
    elseif(key_name STREQUAL "pass1_compat_mask_hex")                                                                 # | || [B.1.1] K_P1M   ||
        set(_macros "OMNI_BEDROCK_PASS1_COMPAT_MASK_HEX")                                                             # | || [B.1.1] M_P1M   ||
    elseif(key_name STREQUAL "omni_readers_require_all")                                                              # | || [B.1.1] K_RDR   ||
        set(_macros "OMNI_READERS_REQUIRE_ALL" "OMNI_READERS_REQUIRE_ALL_DEFAULT")                                    # | || [B.1.1] M_RDR   ||
    elseif(key_name STREQUAL "omni_bedrock_require_all")                                                              # | || [B.1.1] K_BDR   ||
        set(_macros "OMNI_BEDROCK_REQUIRE_ALL" "OMNI_BEDROCK_REQUIRE_ALL_DEFAULT")                                    # | || [B.1.1] M_BDR   ||
    elseif(key_name STREQUAL "omni_capabilities_require_all")                                                         # | || [B.1.1] K_CRA   ||
        set(_macros "OMNI_CAPABILITIES_REQUIRE_ALL" "OMNI_CAPABILITIES_REQUIRE_ALL_DEFAULT")                          # | || [B.1.1] M_CRA   ||
    elseif(key_name STREQUAL "omni_landmarks_require_all")                                                            # | || [B.1.1] K_LRA   ||
        set(_macros "OMNI_LANDMARKS_REQUIRE_ALL" "OMNI_LANDMARKS_REQUIRE_ALL_DEFAULT")                                # | || [B.1.1] M_LRA   ||
    elseif(key_name STREQUAL "omni_registers_def_mask_hex")                                                           # | || [B.1.1] K_RDM   ||
        set(_macros "OMNI_REGISTERS_DEF_MASK_HEX" "OMNI_REG_DEF_MASK")                                                # | || [B.1.1] M_RDM   ||
    elseif(key_name STREQUAL "omni_registers_stage_explicit")                                                         # | || [B.1.1] K_RSE   ||
        set(_macros "OMNI_REGISTERS_STAGE_EXPLICIT" "OMNI_REG_STAGE_EXPLICIT_DEFAULT")                                # | || [B.1.1] M_RSE   ||
    elseif(key_name STREQUAL "omni_registers_require_all")                                                            # | || [B.1.1] K_RRA   ||
        set(_macros "OMNI_REGISTERS_REQUIRE_ALL" "OMNI_REG_REQUIRE_ALL_DEFAULT")                                      # | || [B.1.1] M_RRA   ||
    elseif(key_name MATCHES "^omni_([a-z]+)_stage_explicit$")                                                         # | || [B.1.1] K_HSE   ||
        string(TOUPPER "OMNI_${CMAKE_MATCH_1}_STAGE_EXPLICIT_DEFAULT" _m_one)                                         # | || [B.1.1] M_HSE   ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_HSE   ||
    elseif(key_name MATCHES "^omni_([a-z]+)_def_mask_hex$")                                                           # | || [B.1.1] K_HDM   ||
        string(TOUPPER "OMNI_${CMAKE_MATCH_1}_DEF_MASK" _m_one)                                                       # | || [B.1.1] M_HDM   ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_HDM   ||
    elseif(key_name MATCHES "^omni_(order|bits|bytes|trit_lift)_def_mode_hex$"                                        # | || [B.1.1] K_P0M   ||
        OR key_name STREQUAL "omni_triad_def_quad_hex"                                                                # | || [B.1.1] K_P0Q   ||
        OR key_name STREQUAL "omni_dispatch_def_band_mask_hex"                                                        # | || [B.1.1] K_DSM   ||
        OR key_name STREQUAL "omni_table_def_verify_mask_hex")                                                        # | || [B.1.1] K_TBM   ||
        string(REGEX REPLACE "_hex$" "" _stem "${key_name}")                                                          # | || [B.1.1] STR_HX  ||
        string(TOUPPER "${_stem}" _m_one)                                                                             # | || [B.1.1] UP_HX   ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_HX    ||
    elseif(key_name MATCHES "_def_mode_hex$")                                                                         # | || [B.1.1] K_DMH   ||
        string(REGEX REPLACE "_def_mode_hex$" "_def_mode_mask" _stem "${key_name}")                                   # | || [B.1.1] STR_DM  ||
        string(TOUPPER "${_stem}" _m_one)                                                                             # | || [B.1.1] UP_DM   ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_DM    ||
    elseif(key_name MATCHES "^omni_generic_")                                                                         # | || [B.1.1] K_GEN   ||
        string(TOUPPER "${key_name}" _m_one)                                                                          # | || [B.1.1] UP_GEN  ||
        set(_cval "${_cval}U")                                                                                        # | || [B.1.1] U_GEN   ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_GEN   ||
    else()                                                                                                            # | || [B.1.1] K_DEF   ||
        string(TOUPPER "${key_name}" _m_one)                                                                          # | || [B.1.1] UP_DEF  ||
        set(_macros "${_m_one}")                                                                                      # | || [B.1.1] S_DEF   ||
    endif()                                                                                                           # | || [B.1.1] END_K   ||
    set(_snip "")                                                                                                     # | || [B.1.1] LD_BUF  ||
    foreach(_mac IN LISTS _macros)                                                                                    # | || [B.1.1] LP_MAC  ||
        string(APPEND _snip "#ifndef ${_mac}\n#define ${_mac} ${_cval}\n#endif\n")                                    # | || [B.1.1] APP_MC  ||
    endforeach()                                                                                                      # | || [B.1.1] END_LP  ||
    set("${out_snip_var}" "${_snip}" PARENT_SCOPE)                                                                    # | || [B.1.1] ST_BUF  ||
endfunction()                                                                                                         # | || [B.1.1] END_MAP ||
# || | ---[ B.1.2: Bedrock Config Stager (`omnicode_stage_track0_bedrock_config`) ]------------------------------------ | || [B.1.2] STG_FN  ||
# || | - - [ Group B.1.2.a: Single-Pass TOML Parser & Out-of-Source Target ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.2.a   ||
function(omnicode_stage_track0_bedrock_config track0_root_dir out_target_var out_count_var)                           # | || [B.1.2] SIG_STG ||
    if(NOT track0_root_dir OR NOT out_target_var OR NOT out_count_var)                                                # | || [B.1.2] CHK_ARG ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                    # | || [B.1.2] TRP_ARG ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "B.1.2:empty_stage_args" PARENT_SCOPE)                                          # | || [B.1.2] DAR_ARG ||
        return()                                                                                                      # | || [B.1.2] RET_ARG ||
    endif()                                                                                                           # | || [B.1.2] END_ARG ||
    set(_cfg_toml "${track0_root_dir}/config/bedrock_config/bedrock_config.toml")                                     # | || [B.1.2] TOML_P  ||
    if(NOT EXISTS "${_cfg_toml}")                                                                                     # | || [B.1.2] CHK_EX  ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                         # | || [B.1.2] THW_EX  ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "B.1.2:missing_bedrock_config:${_cfg_toml}" PARENT_SCOPE)                       # | || [B.1.2] DAR_EX  ||
        set("${out_count_var}" 0 PARENT_SCOPE)                                                                        # | || [B.1.2] CNT_0   ||
        return()                                                                                                      # | || [B.1.2] RET_EX  ||
    endif()                                                                                                           # | || [B.1.2] END_EX  ||
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_cfg_toml}")                                    # | || [B.1.2] CFG_DEP ||
    file(READ "${_cfg_toml}" _raw_txt)                                                                                # | || [B.1.2] RD_TOML ||
    string(REPLACE "\r\n" "\n" _raw_txt "${_raw_txt}")                                                                # | || [B.1.2] NORM_LF ||
    string(REGEX REPLACE "#[^\n]*" "" _raw_txt "${_raw_txt}")                                                         # | || [B.1.2] STR_CMT ||
    string(REPLACE ";" "__SC__" _raw_txt "${_raw_txt}")                                                               # | || [B.1.2] ESC_SC  ||
    string(REPLACE "[" "__LB__" _raw_txt "${_raw_txt}")                                                               # | || [B.1.2] ESC_LB  ||
    string(REPLACE "]" "__RB__" _raw_txt "${_raw_txt}")                                                               # | || [B.1.2] ESC_RB  ||
    string(REPLACE "\n" ";" _cfg_lines "${_raw_txt}")                                                                 # | || [B.1.2] SPL_LN  ||
    set(_cur_sec "")                                                                                                  # | || [B.1.2] SEC_0   ||
    set(_seen_tbls "")                                                                                                # | || [B.1.2] TBL_0   ||
    set(_valve_cnt 0)                                                                                                 # | || [B.1.2] VLV_0   ||
    string(CONCAT _hdr_txt                                                                                            # | || [B.1.2] HDR_BEG ||
        "/* AUTO-GENERATED OUT-OF-SOURCE BY cmake/track_0/config_seam.cmake */\n"                                     # | || [B.1.2] HDR_L1  ||
        "/* Source: config/bedrock_config/bedrock_config.toml ("                                                      # | || [B.1.2] HDR_L2A ||
        "${OMNI_T0_CFG_EXPECTED_TABLES} tables, ${OMNI_T0_CFG_EXPECTED_VALVES} valves) */\n"                          # | || [B.1.2] HDR_L2B ||
        "#ifndef OMNICODE_BEDROCK_CONFIG_GEN_H\n"                                                                     # | || [B.1.2] HDR_G1  ||
        "#define OMNICODE_BEDROCK_CONFIG_GEN_H 1\n"                                                                   # | || [B.1.2] HDR_G2  ||
        "#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG\n"                                                                       # | || [B.1.2] HDR_H1  ||
        "#define OMNI_BEDROCK_HAS_GEN_CONFIG 1\n"                                                                     # | || [B.1.2] HDR_H2  ||
        "#endif\n"                                                                                                    # | || [B.1.2] HDR_H3  ||
        "#ifndef OMNI_BEDROCK_GEN_CONFIG_VALVES\n"                                                                    # | || [B.1.2] HDR_V1  ||
        "#define OMNI_BEDROCK_GEN_CONFIG_VALVES ${OMNI_T0_CFG_EXPECTED_VALVES}\n"                                     # | || [B.1.2] HDR_V2  ||
        "#endif\n")                                                                                                   # | || [B.1.2] HDR_V3  ||
    foreach(_raw_line IN LISTS _cfg_lines)                                                                            # | || [B.1.2] LP_LN   ||
        string(STRIP "${_raw_line}" _clean)                                                                           # | || [B.1.2] STR_WS  ||
        if(_clean STREQUAL "")                                                                                        # | || [B.1.2] IF_EMP  ||
            continue()                                                                                                # | || [B.1.2] SKP_EMP ||
        endif()                                                                                                       # | || [B.1.2] END_EMP ||
        if(_clean MATCHES "^__LB__([A-Za-z0-9_.]+)__RB__$")                                                           # | || [B.1.2] IF_SEC  ||
            set(_cur_sec "${CMAKE_MATCH_1}")                                                                          # | || [B.1.2] SET_SEC ||
            if("${_cur_sec}" IN_LIST OMNI_T0_CFG_POLICY_TABLES)                                                       # | || [B.1.2] IN_POL  ||
                if(NOT "${_cur_sec}" IN_LIST _seen_tbls)                                                              # | || [B.1.2] NEW_TBL ||
                    list(APPEND _seen_tbls "${_cur_sec}")                                                             # | || [B.1.2] ADD_TBL ||
                endif()                                                                                               # | || [B.1.2] END_NTB ||
                string(APPEND _hdr_txt "/* [${_cur_sec}] */\n")                                                       # | || [B.1.2] SEC_CMT ||
            endif()                                                                                                   # | || [B.1.2] END_POL ||
        elseif("${_cur_sec}" IN_LIST OMNI_T0_CFG_POLICY_TABLES)                                                       # | || [B.1.2] IF_KVA  ||
            if(_clean MATCHES "^([a-z0-9_]+)[ \t]*=[ \t]*(.+)$")                                                      # | || [B.1.2] IF_KVB  ||
                set(_k "${CMAKE_MATCH_1}")                                                                            # | || [B.1.2] GET_K   ||
                string(STRIP "${CMAKE_MATCH_2}" _v)                                                                   # | || [B.1.2] GET_V   ||
                math(EXPR _valve_cnt "${_valve_cnt} + 1")                                                             # | || [B.1.2] INC_VLV ||
                _omnicode_t0_cfg_append_valve("${_k}" "${_v}" _vlv_snip)                                              # | || [B.1.2] APP_VLV ||
                string(APPEND _hdr_txt "${_vlv_snip}")                                                                # | || [B.1.2] CAT_VLV ||
            endif()                                                                                                   # | || [B.1.2] END_KVB ||
        endif()                                                                                                       # | || [B.1.2] END_KV  ||
    endforeach()                                                                                                      # | || [B.1.2] END_LP  ||
    string(APPEND _hdr_txt "#endif /* OMNICODE_BEDROCK_CONFIG_GEN_H */\n")                                            # | || [B.1.2] HDR_END ||
    list(LENGTH _seen_tbls _tbl_cnt)                                                                                  # | || [B.1.2] LEN_TBL ||
    if(NOT _tbl_cnt EQUAL OMNI_T0_CFG_EXPECTED_TABLES                                                                 # | || [B.1.2] CHK_QT1 ||
        OR NOT _valve_cnt EQUAL OMNI_T0_CFG_EXPECTED_VALVES)                                                          # | || [B.1.2] CHK_QT2 ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                         # | || [B.1.2] THW_QTA ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR                                                                                 # | || [B.1.2] DAR_Q1  ||
            "B.1.2:quota_drift:tables=${_tbl_cnt}:valves=${_valve_cnt}" PARENT_SCOPE)                                 # | || [B.1.2] DAR_Q2  ||
        set("${out_count_var}" "${_valve_cnt}" PARENT_SCOPE)                                                          # | || [B.1.2] OUT_QTA ||
        return()                                                                                                      # | || [B.1.2] RET_QTA ||
    endif()                                                                                                           # | || [B.1.2] END_QTA ||
    omnicode_write_if_changed("${OMNI_T0_GEN_CONFIG_HDR}" "${_hdr_txt}" _cfg_wrote)                                   # | || [B.1.2] WR_HDR  ||
    if(NOT OMNI_FACTORY_LAST_T4 STREQUAL "+1:CLEAR")                                                                  # | || [B.1.2] CHK_WR  ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "${OMNI_FACTORY_LAST_T4}" PARENT_SCOPE)                                          # | || [B.1.2] PRG_WT4 ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "${OMNI_FACTORY_LAST_DAR}" PARENT_SCOPE)                                        # | || [B.1.2] PRG_WDR ||
        return()                                                                                                      # | || [B.1.2] RET_WR  ||
    endif()                                                                                                           # | || [B.1.2] END_WR  ||
    if(NOT TARGET omnicode_track0_bedrock_gen_config)                                                                 # | || [B.1.2] IF_TGT  ||
        add_library(omnicode_track0_bedrock_gen_config INTERFACE)                                                     # | || [B.1.2] ADD_TGT ||
        target_link_libraries(omnicode_track0_bedrock_gen_config INTERFACE omnicode_track0_bedrock)                   # | || [B.1.2] LNK_BDK ||
        target_include_directories(                                                                                   # | || [B.1.2] INC_G1  ||
            omnicode_track0_bedrock_gen_config INTERFACE "${OMNI_T0_GEN_CONFIG_ROOT}")                                # | || [B.1.2] INC_G2  ||
    endif()                                                                                                           # | || [B.1.2] END_TGT ||
    if(OMNI_TRACK0_USE_GEN_CONFIG)                                                                                    # | || [B.1.2] IF_MNT  ||
        target_include_directories(omnicode_track0_bedrock INTERFACE "${OMNI_T0_GEN_CONFIG_ROOT}")                    # | || [B.1.2] DO_MNT  ||
    endif()                                                                                                           # | || [B.1.2] END_MNT ||
    set("${out_target_var}" "omnicode_track0_bedrock_gen_config" PARENT_SCOPE)                                        # | || [B.1.2] OUT_TGT ||
    set("${out_count_var}" "${_valve_cnt}" PARENT_SCOPE)                                                              # | || [B.1.2] OUT_CNT ||
    set(OMNI_T0_CFG_SEAM_TABLES_SEEN "${_tbl_cnt}" PARENT_SCOPE)                                                      # | || [B.1.2] OUT_TBL ||
    set(OMNI_T0_CFG_SEAM_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                             # | || [B.1.2] CLR_STG ||
    set(OMNI_T0_CFG_SEAM_LAST_DAR "" PARENT_SCOPE)                                                                    # | || [B.1.2] CLR_DAR ||
endfunction()                                                                                                         # | || [B.1.2] END_STG ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: <Triangle> Generated-Config Polyglot Probe Source Stager | Z=0 PROBE_STG ]------------------------------+ || [B.2] PROBE_STG ||
# || | DOC: WHAT - Stages `generated_probes/track0_gen_config_probe.c` proving 57/57 Floor 0..4A headers & 11-hub T4.   | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Compiles & runs both C11 and C++20 against `bedrock_config.gen.h` to catch macro/clamp/CATCH skew.   | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Loops 57 header specs + 11 hub specs to emit freestanding C/C++ via Floor 1 writer (zero `src/` io). | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Polyglot Seam Probe Generator (`omnicode_stage_track0_gen_config_probe`) ]-------------------------- | || [B.2.1] FN_PRB  ||
# || | - - [ Group B.2.1.a: Generated C11/C++20 Dual-Seam Probe Emitter ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
function(omnicode_stage_track0_gen_config_probe out_c_src_var)                                                        # | || [B.2.1] SIG_PRB ||
    if(NOT out_c_src_var)                                                                                             # | || [B.2.1] CHK_ARG ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                    # | || [B.2.1] TRP_ARG ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "B.2.1:empty_out_var" PARENT_SCOPE)                                             # | || [B.2.1] DAR_ARG ||
        return()                                                                                                      # | || [B.2.1] RET_ARG ||
    endif()                                                                                                           # | || [B.2.1] END_ARG ||
    set(_prb_path "${OMNI_FACTORY_BINARY_STAGE}/track0_gen_config_probe.c")                                           # | || [B.2.1] PRB_PTH ||
    set(_g_hdr_specs                                                                                                  # | || [B.2.1] H36_BEG ||
        "DIALECT:dialect:dia" "ATTRS:attrs:atr" "TRIAD:triad:trd" "WIDTH:width:wdt"                                   # | || [B.2.1] H36_F0A ||
        "ORDER:order:ord" "BITS:bits:bit" "BYTES:bytes:byt" "TRIT_LIFT:trit_lift:tlf"                                 # | || [B.2.1] H36_F0B ||
        "PRELUDE:prelude:pre" "TARGET:target:tgt" "VIEW:view:vew" "CELLS:cells:cel"                                   # | || [B.2.1] H36_F1A ||
        "PROBE:probe:prb" "CHASSIS:chassis:chs" "CODES:codes:cod" "DISPATCH:dispatch:dsp"                             # | || [B.2.1] H36_F2A ||
        "TABLE:table:tbl" "SENTINELS:sentinels:snt" "SCAN_TYPES:scan_types:sty"                                       # | || [B.2.1] H36_F2B ||
        "SCAN_PARSE:scan_parse:spr" "SCAN_VAULT:scan_vault:svl"                                                       # | || [B.2.1] H36_F2C ||
        "SCAN_IDENTITY:scan_identity:sid" "SCAN_PATH:scan_path:spt" "SCAN:scan:scn"                                   # | || [B.2.1] H36_F2D ||
        "TRIT_TYPES:trit_types:tty" "TRIT_CODEC:trit_codec:tcd" "TRIT_ARITH:trit_arith:tar"                           # | || [B.2.1] H36_F2E ||
        "TRIT_CUBE:trit_cube:tcb" "TRIT:trit:trt"                                                                     # | || [B.2.1] H36_F2F ||
        "FNV:fnv:fnv" "CRC:crc:crc" "SEAL:seal:sel" "INTEGRITY:integrity:int"                                         # | || [B.2.1] H36_F2G ||
        "TICKS:ticks:tck" "CALENDAR:calendar:cal" "PACER:pacer:pcr" "TIME:time:tim"                                   # | || [B.2.1] H36_F2H ||
        "ARENA:arena:arn" "RING_BITSET:ring_bitset:rbs" "ALGO_FMT:algo_fmt:afm" "STD:std:std"                         # | || [B.2.1] H36_F2I ||
        "VAULT_TYPES:vault_types:vtp" "VAULT_BLOCK:vault_block:vbk"                                                   # | || [B.2.1] H36_F2J ||
        "VAULT_SIGNET:vault_signet:vsg" "VAULT_COVENANT:vault_covenant:vcv"                                           # | || [B.2.1] H36_F2K ||
        "VAULT_SCRIPTURE:vault_scripture:vsc" "VAULT_WIRE:vault_wire:vwr"                                             # | || [B.2.1] H36_F2L ||
        "VAULT:vault:vlt"                                                                                             # | || [B.2.1] H36_F2M ||
        "REG_TYPES:reg_types:rty" "REG_BANK:reg_bank:rbk" "REG_TABLE:reg_table:rtb"                                   # | || [B.2.1] H36_F3A ||
        "REG:registers:reg"                                                                                           # | || [B.2.1] H36_F3B ||
        "ISA_OPCODES:isa_opcodes:iop" "ISA_SYNDROME:isa_syndrome:isy" "ISA_DAR:isa_dar:idr"                           # | || [B.2.1] H36_F3C ||
        "ISA_FRAME:isa_frame:ifr" "ISA:isa:isa"                                                                       # | || [B.2.1] H36_F3D ||
        "CAP_TYPES:cap_types:cty" "CAP_ENVELOPE:cap_envelope:cev"                                                     # | || [B.2.1] H36_F4A ||
        "CAP_BUS:cap_bus:cbs" "CAP_PROBE:cap_probe:cpb" "CAPABILITIES:capabilities:cph"                               # | || [B.2.1] H36_F4B ||
        "FS_TYPES:fs_types:ftp" "FS_SECTOR:fs_sector:fsc" "FS_OFD:fs_ofd:fod"                                         # | || [B.2.1] H36_F4C ||
        "FS_ZONE:fs_zone:fzn" "FS:fs:fsb"                                                                             # | || [B.2.1] H36_F4D ||
        "LMK_TYPES:lmk_types:lty" "LMK_ADDRESSES:lmk_addr:lad" "LMK_FIRMWARE:lmk_firm:lfr"                            # | || [B.2.1] H36_F4I ||
        "LMK_TOPOLOGY:lmk_topo:ltp" "LMK_MODULES:lmk_modules:lmd" "LMK_RECORDER:lmk_recorder:lrc"                     # | || [B.2.1] H36_F4J ||
        "LMK_HANDOFF:lmk_handoff:lhn" "LANDMARKS:landmarks:lmk"                                                       # | || [B.2.1] H36_F4K ||
        "SENSE_BRIDGE:sense_bridge:sbr" "PRESENCE:presence:prs" "EMBODIMENT:embodiment:emb"                           # | || [B.2.1] H36_F4E ||
        "SABBATH_LIFECYCLE:sabbath_lifecycle:slc" "SABBATH_QUIESCE:sabbath_quiesce:sqc"                               # | || [B.2.1] H36_F4F ||
        "SABBATH:sabbath:sab" "CATCH_ALL:catch_all:cat" "CHOICE:choice:chc"                                           # | || [B.2.1] H36_F4G ||
        "QUARANTINE:quarantine:qrn")                                                                                  # | || [B.2.1] H36_F4H ||
    set(_g_hub_specs                                                                                                  # | || [B.2.1] HB8_BEG ||
        "prelude:PRELUDE:PRELUDE:omnicode_prelude_source_t"                                                           # | || [B.2.1] HB8_0   ||
        "chassis:CHASSIS:CHASSIS_HUB:omnicode_chassis_hub_source_t"                                                   # | || [B.2.1] HB8_1   ||
        "sentinels:SENTINELS:SENTINELS_HUB:omnicode_sentinels_hub_source_t"                                           # | || [B.2.1] HB8_2A  ||
        "scan:SCAN:SCAN_HUB:omnicode_scan_hub_source_t"                                                               # | || [B.2.1] HB8_2B  ||
        "trit:TRIT:TRIT_HUB:omnicode_trit_hub_source_t"                                                               # | || [B.2.1] HB8_2C  ||
        "integrity:INTEGRITY:INTEGRITY_HUB:omnicode_integrity_hub_source_t"                                           # | || [B.2.1] HB8_2D  ||
        "time:TIME:TIME_HUB:omnicode_time_hub_source_t"                                                               # | || [B.2.1] HB8_2E  ||
        "std:STD:STD_HUB:omnicode_std_hub_source_t"                                                                   # | || [B.2.1] HB8_2F  ||
        "vault:VAULT:VAULT_HUB:omnicode_vault_hub_source_t"                                                           # | || [B.2.1] HB8_2G  ||
        "registers:REG:REG_HUB:omnicode_registers_hub_source_t"                                                       # | || [B.2.1] HB8_3A  ||
        "isa:ISA:ISA_HUB:omnicode_isa_hub_source_t"                                                                   # | || [B.2.1] HB8_3B  ||
        "capabilities:CAPABILITIES:CAPABILITIES_HUB:omnicode_capabilities_hub_source_t"                               # | || [B.2.1] HB8_4A  ||
        "fs:FS:FS_HUB:omnicode_fs_hub_source_t"                                                                       # | || [B.2.1] HB8_4B  ||
        "landmarks:LANDMARKS:LANDMARKS_HUB:omnicode_landmarks_hub_source_t"                                           # | || [B.2.1] HB8_4C  ||
        "embodiment:EMBODIMENT:EMBODIMENT_HUB:omnicode_embodiment_hub_source_t"                                       # | || [B.2.1] HB8_4D  ||
        "sabbath:SABBATH:SABBATH_HUB:omnicode_sabbath_hub_source_t"                                                   # | || [B.2.1] HB8_4E  ||
        "quarantine:QUARANTINE:QUARANTINE_HUB:omnicode_quarantine_hub_source_t")                                      # | || [B.2.1] HB8_4F  ||
    string(CONCAT _prb_txt                                                                                            # | || [B.2.1] PRB_CAT ||
        "/* AUTO-GENERATED OUT-OF-SOURCE BY cmake/track_0/config_seam.cmake */\n"                                     # | || [B.2.1] PRB_H1  ||
        "#define OMNI_BEDROCK_NEED_SENTINELS 1\n"                                                                     # | || [B.2.1] PRB_D1  ||
        "#define OMNI_BEDROCK_NEED_SCAN 1\n"                                                                          # | || [B.2.1] PRB_D2  ||
        "#define OMNI_BEDROCK_NEED_TRIT 1\n"                                                                          # | || [B.2.1] PRB_D3  ||
        "#define OMNI_BEDROCK_NEED_REGISTERS 1\n"                                                                     # | || [B.2.1] PRB_D4  ||
        "#define OMNI_BEDROCK_NEED_READERS 1\n"                                                                       # | || [B.2.1] PRB_D5  ||
        "#include \"bedrock/bedrock.h\"\n"                                                                            # | || [B.2.1] PRB_INC ||
        "#include \"bedrock/capabilities/types.h\"\n"                                                                 # | || [B.2.1] PRB_IC4 ||
        "#include \"bedrock/capabilities/envelope.h\"\n"                                                              # | || [B.2.1] PRB_I4B ||
        "#include \"bedrock/capabilities/bus.h\"\n"                                                                   # | || [B.2.1] PRB_I4C ||
        "#include \"bedrock/capabilities/probe.h\"\n"                                                                 # | || [B.2.1] PRB_I4D ||
        "#include \"bedrock/capabilities/capabilities.h\"\n"                                                          # | || [B.2.1] PRB_I4E ||
        "#include \"bedrock/integrity/integrity.h\"\n"                                                                # | || [B.2.1] PRB_I2D ||
        "#include \"bedrock/time/time.h\"\n"                                                                          # | || [B.2.1] PRB_I2E ||
        "#include \"bedrock/std/std.h\"\n"                                                                            # | || [B.2.1] PRB_I2F ||
        "#include \"bedrock/vault/vault.h\"\n"                                                                        # | || [B.2.1] PRB_I2G ||
        "#include \"bedrock/isa/isa.h\"\n"                                                                            # | || [B.2.1] PRB_I3B ||
        "#include \"bedrock/fs/fs.h\"\n"                                                                              # | || [B.2.1] PRB_I4F ||
        "#include \"bedrock/landmarks/landmarks.h\"\n"                                                                # | || [B.2.1] PRB_I4C2||
        "#include \"bedrock/embodiment/embodiment.h\"\n"                                                              # | || [B.2.1] PRB_I4D2||
        "#include \"bedrock/sabbath/sabbath.h\"\n"                                                                    # | || [B.2.1] PRB_I4E2||
        "#include \"bedrock/quarantine/quarantine.h\"\n"                                                              # | || [B.2.1] PRB_I4F2||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_HAS_GEN_CONFIG == 1, cfg_on, \"cfg\");\n"                                    # | || [B.2.1] PRB_A01 ||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_GEN_CONFIG_VALVES == "                                                       # | || [B.2.1] PRB_A02 ||
        "${OMNI_T0_CFG_EXPECTED_VALVES}, cfg_n, \"n\");\n"                                                            # | || [B.2.1] PRB_A2B ||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_DEFAULT_DIRECT_INCLUDE_ALL == 1, ddi, \"d\");\n"                             # | || [B.2.1] PRB_A2C ||
        "OMNI_STATIC_ASSERT(OMNI_CHASSIS_REQUIRE_ALL_DEFAULT == 1, chs_req, \"cr\");\n"                               # | || [B.2.1] PRB_A7B ||
        "OMNI_STATIC_ASSERT(OMNI_SENTINELS_REQUIRE_ALL_DEFAULT == 1, snt_req, \"sr\");\n"                             # | || [B.2.1] PRB_A7C ||
        "OMNI_STATIC_ASSERT(OMNI_SCAN_REQUIRE_ALL_DEFAULT == 1, scn_req, \"scr\");\n"                                 # | || [B.2.1] PRB_A7D ||
        "OMNI_STATIC_ASSERT(OMNI_TRIT_REQUIRE_ALL_DEFAULT == 1, trt_req, \"tr\");\n"                                  # | || [B.2.1] PRB_A7E ||
        "OMNI_STATIC_ASSERT(OMNI_INTEGRITY_REQUIRE_ALL_DEFAULT == 1, int_req, \"ir\");\n"                             # | || [B.2.1] PRB_A7I ||
        "OMNI_STATIC_ASSERT(OMNI_SHA256_CTX_MAGIC == 0x5348U, sha_mag, \"sm\");\n"                                    # | || [B.2.1] PRB_A7M ||
        "OMNI_STATIC_ASSERT(OMNI_INTEGRITY_SPEC_TABLE_BYTES == 128U, ispec, \"sp\");\n"                               # | || [B.2.1] PRB_A7S ||
        "OMNI_STATIC_ASSERT(OMNI_TIME_REQUIRE_ALL_DEFAULT == 1, tim_req, \"tr2\");\n"                                 # | || [B.2.1] PRB_A7T ||
        "OMNI_STATIC_ASSERT(OMNI_TIME_SPEC_TABLE_BYTES == 128U, tspec, \"tsp\");\n"                                   # | || [B.2.1] PRB_A7U ||
        "OMNI_STATIC_ASSERT(OMNI_STD_REQUIRE_ALL_DEFAULT == 1, std_req, \"sr2\");\n"                                  # | || [B.2.1] PRB_A7V ||
        "OMNI_STATIC_ASSERT(OMNI_STD_SPEC_TABLE_BYTES == 128U, sspec, \"ssp\");\n"                                    # | || [B.2.1] PRB_A7W ||
        "OMNI_STATIC_ASSERT(OMNI_VAULT_REQUIRE_ALL_DEFAULT == 1, vlt_req, \"vr\");\n"                                 # | || [B.2.1] PRB_A7X ||
        "OMNI_STATIC_ASSERT(OMNI_VAULT_SPEC_TABLE_BYTES == 128U, vspec, \"vsp\");\n"                                  # | || [B.2.1] PRB_A7Y ||
        "OMNI_STATIC_ASSERT(OMNI_REG_REQUIRE_ALL_DEFAULT == 1, reg_req, \"rr\");\n"                                   # | || [B.2.1] PRB_A7F ||
        "OMNI_STATIC_ASSERT(OMNI_ISA_REQUIRE_ALL_DEFAULT == 1, isa_req, \"ir2\");\n"                                  # | || [B.2.1] PRB_A7G ||
        "OMNI_STATIC_ASSERT(OMNI_ISA_SPEC_TABLE_BYTES == 128U, isaspc, \"isp\");\n"                                   # | || [B.2.1] PRB_A7H ||
        "OMNI_STATIC_ASSERT(OMNI_FS_REQUIRE_ALL_DEFAULT == 1, fs_req, \"fr\");\n"                                     # | || [B.2.1] PRB_A7J ||
        "OMNI_STATIC_ASSERT(OMNI_FS_SPEC_TABLE_BYTES == 128U, fsspc, \"fsp\");\n"                                     # | || [B.2.1] PRB_A7K ||
        "OMNI_STATIC_ASSERT(OMNI_LANDMARKS_REQUIRE_ALL_DEFAULT == 1, lm_req, \"lmr\");\n"                             # | || [B.2.1] PRB_A7LA||
        "OMNI_STATIC_ASSERT(OMNI_LMK_SPEC_TABLE_BYTES == 104U, lmspc, \"lmsp\");\n"                                   # | || [B.2.1] PRB_A7LB||
        "OMNI_STATIC_ASSERT(OMNI_EMBODIMENT_REQUIRE_ALL_DEFAULT == 1, em_req, \"er2\");\n"                            # | || [B.2.1] PRB_A7L ||
        "OMNI_STATIC_ASSERT(OMNI_EMBODIMENT_SPEC_TABLE_BYTES == 128U, emspc, \"esp\");\n"                             # | || [B.2.1] PRB_A7N ||
        "OMNI_STATIC_ASSERT(OMNI_SABBATH_REQUIRE_ALL_DEFAULT == 1, sb_req, \"sr3\");\n"                               # | || [B.2.1] PRB_A7O ||
        "OMNI_STATIC_ASSERT(OMNI_SABBATH_SPEC_TABLE_BYTES == 128U, sbspc, \"sbp\");\n"                                # | || [B.2.1] PRB_A7P ||
        "OMNI_STATIC_ASSERT(OMNI_QUARANTINE_REQUIRE_ALL_DEFAULT == 1, qr_req, \"qr2\");\n"                            # | || [B.2.1] PRB_A7Q ||
        "OMNI_STATIC_ASSERT(OMNI_QUARANTINE_SPEC_TABLE_BYTES == 128U, qrspc, \"qrp\");\n"                             # | || [B.2.1] PRB_A7R ||
        "OMNI_STATIC_ASSERT(OMNI_READERS_HAS_GEN_CONFIG == 1\n"                                                       # | || [B.2.1] PRB_A7Z1||
        "    && OMNI_READERS_CFG_INJECTED == 1, rd_cf, \"rc\");\n"                                                    # | || [B.2.1] PRB_A7Z2||
        "OMNI_STATIC_ASSERT(OMNI_READERS_REQUIRE_ALL_DEFAULT == 1, rd_req, \"rdr\");\n"                               # | || [B.2.1] PRB_A7ZA||
        "OMNI_STATIC_ASSERT(OMNI_READERS_SPEC_TABLE_BYTES == 128U, rdspc, \"rsp\");\n"                                # | || [B.2.1] PRB_A7ZB||
        "OMNI_STATIC_ASSERT(OMNI_READER_TABLET_DEF_MODE_MASK == 0x0F, rd_tb, \"rtm\");\n"                             # | || [B.2.1] PRB_A7ZE||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_REQUIRE_ALL_DEFAULT == 1, bk_req, \"bkr\");\n"                               # | || [B.2.1] PRB_A7ZC||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_SPEC_TABLE_BYTES == 128U, bkspc, \"bsp\");\n"                                # | || [B.2.1] PRB_A7ZD||
        "OMNI_STATIC_ASSERT(OMNI_BEDROCK_DEF_MODE_MASK == 0x0F, bk_dm, \"bdm\");\n"                                   # | || [B.2.1] PRB_A7ZF||
        "OMNI_STATIC_ASSERT(OMNI_CAPABILITIES_REQUIRE_ALL_DEFAULT == 1, cph_r, \"chr\");\n"                           # | || [B.2.1] PRB_A8R ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB == 3072, er, \"r\");\n"                                 # | || [B.2.1] PRB_A8F ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB == 350, ev, \"v\");\n"                                 # | || [B.2.1] PRB_A8G ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_BUS_OFFLINE_MAX_RUNG == 3, bus_r, \"br\");\n"                                    # | || [B.2.1] PRB_A8J ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_BUS_PACER_MAX_DELTA_MS == 100, bus_d, \"bd\");\n"                                # | || [B.2.1] PRB_A8K ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT == 55, prb_h, \"ph\");\n"                             # | || [B.2.1] PRB_A8N ||
        "OMNI_STATIC_ASSERT(OMNI_CAP_PROBE_FALLBACK_RAM_MIB == 4096, prb_r, \"pr\");\n"                               # | || [B.2.1] PRB_A8O ||
        "OMNI_STATIC_ASSERT(OMNI_REG_CAP_RIGHTS_SLOT == -8, cap8_slot, \"cap\");\n"                                   # | || [B.2.1] PRB_A09 ||
        "OMNI_STATIC_ASSERT(OMNI_REG_HAL_BUS_PTR_SLOT == -7, bus7_slot, \"bus\");\n"                                  # | || [B.2.1] PRB_A10 ||
        "OMNI_STATIC_ASSERT((((unsigned)OMNI_PRELUDE_SRC_CONFIG\n"                                                    # | || [B.2.1] PRB_A12 ||
        "    | (unsigned)OMNI_PRELUDE_SRC_DATA) == (unsigned)OMNI_PRELUDE_SRC_CONFIG_DATA),\n"                        # | || [B.2.1] PRB_A13 ||
        "    pre_or, \"or\");\n")                                                                                     # | || [B.2.1] PRB_A1C ||
    foreach(_hs IN LISTS _g_hdr_specs)                                                                                # | || [B.2.1] LP_H36A ||
        string(REPLACE ":" ";" _hk "${_hs}")                                                                          # | || [B.2.1] SP_H36A ||
        list(GET _hk 0 _hp)                                                                                           # | || [B.2.1] GP_H36A ||
        list(GET _hk 2 _ht)                                                                                           # | || [B.2.1] GT_H36A ||
        string(APPEND _prb_txt                                                                                        # | || [B.2.1] AP_H36A ||
            "OMNI_STATIC_ASSERT(OMNI_${_hp}_HAS_GEN_CONFIG == 1 && OMNI_${_hp}_CFG_INJECTED == 1\n"                   # | || [B.2.1] AP_H36B ||
            "    && OMNI_${_hp}_SRC_CONFIG_DATA == 3, g_${_ht}, \"${_ht}\");\n")                                      # | || [B.2.1] AP_H36C ||
    endforeach()                                                                                                      # | || [B.2.1] EN_H36A ||
    string(APPEND _prb_txt                                                                                            # | || [B.2.1] PRB_MN0 ||
        "int main(void) {\n"                                                                                          # | || [B.2.1] PRB_MN  ||
        "  omnicode_prelude_flight_card_t pcard;\n"                                                                   # | || [B.2.1] PRB_PC  ||
        "  const omnicode_prelude_cfg_t pcfg = OMNI_PRELUDE_DEFAULT_CFG;\n"                                           # | || [B.2.1] PRB_PF  ||
        "  omnicode_prelude_cfg_t rcfg = OMNI_PRELUDE_FALLBACK_CFG;\n"                                                # | || [B.2.1] PRB_RC  ||
        "  omnicode_prelude_source_t rsrc = OMNI_PRELUDE_SRC_FALLBACK;\n"                                             # | || [B.2.1] PRB_RS  ||
        "  if (omni_prelude_flight_card(&pcfg, &pcard) < OMNI_PRELUDE_AWAIT) { return 1; }\n"                         # | || [B.2.1] PRB_R01 ||
        "  if (pcard.cfg_injected != 1U) { return 2; }\n"                                                             # | || [B.2.1] PRB_R02 ||
        "  if (!OMNI_BEDROCK_PREFLIGHT_OK()) { return 3; }\n"                                                         # | || [B.2.1] PRB_R09 ||
        "  if (omni_prelude_fallback_cfg().version_tag != 5U) { return 4; }\n"                                        # | || [B.2.1] PRB_R12 ||
        "  if (omni_prelude_resolve_cfg_from(&pcfg, OMNI_PRELUDE_SRC_CONFIG, &rcfg, &rsrc)\n"                         # | || [B.2.1] PRB_R13 ||
        "      != OMNI_PRELUDE_AWAIT) { return 5; }\n"                                                                # | || [B.2.1] PRB_R14 ||
        "  if (rsrc != OMNI_PRELUDE_SRC_CONFIG) { return 6; }\n"                                                      # | || [B.2.1] PRB_R15 ||
        "  if (omni_prelude_resolve_cfg_from(&pcfg, OMNI_PRELUDE_SRC_CONFIG_DATA, &rcfg, &rsrc)\n"                    # | || [B.2.1] PRB_R16 ||
        "      != OMNI_PRELUDE_AWAIT) { return 7; }\n"                                                                # | || [B.2.1] PRB_R17 ||
        "  if (!omni_prelude_source_has_config(rsrc)\n"                                                               # | || [B.2.1] PRB_R18 ||
        "      || !omni_prelude_source_has_data(rsrc)) { return 8; }\n"                                               # | || [B.2.1] PRB_R19 ||
        "  {\n    omnicode_integrity_spec_table_t itbl;\n"                                                            # | || [B.2.1] PRB_I01 ||
        "    if (omni_integrity_table_fallback(&itbl) != OMNI_INTEGRITY_HUB_PROCEED\n"                                # | || [B.2.1] PRB_I02 ||
        "        || omni_integrity_table_validate(&itbl) != OMNI_INTEGRITY_HUB_PROCEED) {\n"                          # | || [B.2.1] PRB_I03 ||
        "      return 9;\n    }\n  }\n"                                                                               # | || [B.2.1] PRB_I04 ||
        "  {\n    omnicode_time_spec_table_t ttbl;\n"                                                                 # | || [B.2.1] PRB_T01 ||
        "    if (omni_time_table_fallback(&ttbl) != OMNI_TIME_HUB_PROCEED\n"                                          # | || [B.2.1] PRB_T02 ||
        "        || omni_time_table_validate(&ttbl) != OMNI_TIME_HUB_PROCEED) {\n"                                    # | || [B.2.1] PRB_T03 ||
        "      return 10;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_T04 ||
        "  {\n    omnicode_std_spec_table_t stbl;\n"                                                                  # | || [B.2.1] PRB_S01 ||
        "    if (omni_std_table_fallback(&stbl) != OMNI_STD_HUB_PROCEED\n"                                            # | || [B.2.1] PRB_S02 ||
        "        || omni_std_table_validate(&stbl) != OMNI_STD_HUB_PROCEED) {\n"                                      # | || [B.2.1] PRB_S03 ||
        "      return 11;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_S04 ||
        "  {\n    omnicode_vault_spec_table_t vtbl;\n"                                                                # | || [B.2.1] PRB_V01 ||
        "    if (omni_vault_table_fallback(&vtbl) != OMNI_VAULT_HUB_PROCEED\n"                                        # | || [B.2.1] PRB_V02 ||
        "        || omni_vault_table_validate(&vtbl) != OMNI_VAULT_HUB_PROCEED) {\n"                                  # | || [B.2.1] PRB_V03 ||
        "      return 12;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_V04 ||
        "  {\n    omnicode_isa_spec_table_t itbl3;\n"                                                                 # | || [B.2.1] PRB_IS1 ||
        "    if (omni_isa_table_fallback(&itbl3) != OMNI_ISA_HUB_PROCEED\n"                                           # | || [B.2.1] PRB_IS2 ||
        "        || omni_isa_table_validate(&itbl3) != OMNI_ISA_HUB_PROCEED) {\n"                                     # | || [B.2.1] PRB_IS3 ||
        "      return 13;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_IS4 ||
        "  {\n    omnicode_fs_spec_table_t ftbl;\n"                                                                   # | || [B.2.1] PRB_FS1 ||
        "    if (omni_fs_table_fallback(&ftbl) != OMNI_FS_HUB_PROCEED\n"                                              # | || [B.2.1] PRB_FS2 ||
        "        || omni_fs_table_validate(&ftbl) != OMNI_FS_HUB_PROCEED) {\n"                                        # | || [B.2.1] PRB_FS3 ||
        "      return 14;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_FS4 ||
        "  {\n    omnicode_embodiment_spec_table_t etbl;\n"                                                           # | || [B.2.1] PRB_EM1 ||
        "    if (omni_embodiment_table_fallback(&etbl) != OMNI_EMBODIMENT_HUB_PROCEED\n"                              # | || [B.2.1] PRB_EM2 ||
        "        || omni_embodiment_table_validate(&etbl) != OMNI_EMBODIMENT_HUB_PROCEED) {\n"                        # | || [B.2.1] PRB_EM3 ||
        "      return 15;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_EM4 ||
        "  {\n    omnicode_sabbath_spec_table_t sbtbl;\n"                                                             # | || [B.2.1] PRB_SB1 ||
        "    if (omni_sabbath_table_fallback(&sbtbl) != OMNI_SABBATH_HUB_PROCEED\n"                                   # | || [B.2.1] PRB_SB2 ||
        "        || omni_sabbath_table_validate(&sbtbl) != OMNI_SABBATH_HUB_PROCEED) {\n"                             # | || [B.2.1] PRB_SB3 ||
        "      return 16;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_SB4 ||
        "  {\n    omnicode_quarantine_spec_table_t qtbl;\n"                                                           # | || [B.2.1] PRB_QR1 ||
        "    if (omni_quarantine_table_fallback(&qtbl) != OMNI_QUARANTINE_HUB_PROCEED\n"                              # | || [B.2.1] PRB_QR2 ||
        "        || omni_quarantine_table_validate(&qtbl) != OMNI_QUARANTINE_HUB_PROCEED) {\n"                        # | || [B.2.1] PRB_QR3 ||
        "      return 17;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_QR4 ||
        "  {\n    omnicode_lmk_region_spec_table_t ltbl;\n"                                                           # | || [B.2.1] PRB_LM1 ||
        "    if (omni_lmk_region_spec_table_seed(&ltbl, (uint16_t *)OMNI_NULL)\n"                                     # | || [B.2.1] PRB_LM2 ||
        "            != OMNI_LMK_TYPES_PROCEED\n"                                                                     # | || [B.2.1] PRB_LM3 ||
        "        || omni_lmk_region_spec_table_validate(&ltbl, (uint16_t *)OMNI_NULL)\n"                              # | || [B.2.1] PRB_LM4 ||
        "            != OMNI_LMK_TYPES_PROCEED) {\n"                                                                  # | || [B.2.1] PRB_LM5 ||
        "      return 18;\n    }\n  }\n"                                                                              # | || [B.2.1] PRB_LM6 ||
        "  {\n    omnicode_readers_spec_table_t rtbl;\n"                                                              # | || [B.2.1] PRB_RD1 ||
        "    omnicode_bedrock_spec_table_t btbl;\n"                                                                   # | || [B.2.1] PRB_BK1 ||
        "    if (omni_readers_table_fallback(&rtbl) != OMNI_READERS_HUB_PROCEED\n"                                    # | || [B.2.1] PRB_RD2 ||
        "        || omni_readers_table_validate(&rtbl) != OMNI_READERS_HUB_PROCEED) {\n"                              # | || [B.2.1] PRB_RD3 ||
        "      return 19;\n    }\n"                                                                                   # | || [B.2.1] PRB_RD4 ||
        "    if (omni_bedrock_table_fallback(&btbl) != OMNI_BEDROCK_HUB_PROCEED\n"                                    # | || [B.2.1] PRB_BK2 ||
        "        || omni_bedrock_table_validate(&btbl) != OMNI_BEDROCK_HUB_PROCEED) {\n"                              # | || [B.2.1] PRB_BK3 ||
        "      return 19;\n    }\n  }\n")                                                                             # | || [B.2.1] PRB_BK4 ||
    set(_g_rc 20)                                                                                                     # | || [B.2.1] RC_INIT ||
    foreach(_hs IN LISTS _g_hdr_specs)                                                                                # | || [B.2.1] LP_H36R ||
        string(REPLACE ":" ";" _hk "${_hs}")                                                                          # | || [B.2.1] SP_H36R ||
        list(GET _hk 1 _hfn)                                                                                          # | || [B.2.1] GF_H36R ||
        string(APPEND _prb_txt "  if (!omni_${_hfn}_is_ready()) { return ${_g_rc}; }\n")                              # | || [B.2.1] AP_H36R ||
        math(EXPR _g_rc "${_g_rc} + 1")                                                                               # | || [B.2.1] IN_H36R ||
    endforeach()                                                                                                      # | || [B.2.1] EN_H36R ||
    foreach(_hb IN LISTS _g_hub_specs)                                                                                # | || [B.2.1] LP_HB7  ||
        string(REPLACE ":" ";" _bk "${_hb}")                                                                          # | || [B.2.1] SP_HB7  ||
        list(GET _bk 0 _hn)                                                                                           # | || [B.2.1] GN_HB7  ||
        list(GET _bk 1 _hp)                                                                                           # | || [B.2.1] GP_HB7  ||
        list(GET _bk 2 _hs)                                                                                           # | || [B.2.1] GS_HB7  ||
        list(GET _bk 3 _ht)                                                                                           # | || [B.2.1] GT_HB7  ||
        string(APPEND _prb_txt                                                                                        # | || [B.2.1] AP_HB7A ||
            "  if (omni_${_hn}_macro_clarity() != OMNI_${_hp}_CPI_CATCH) { return ${_g_rc}; }\n")                     # | || [B.2.1] AP_HB7B ||
        math(EXPR _g_rc "${_g_rc} + 1")                                                                               # | || [B.2.1] IN_HB7A ||
        string(APPEND _prb_txt                                                                                        # | || [B.2.1] AP_HB7C ||
            "  if (omni_${_hn}_hub_sec1_always_pass(false) != OMNI_${_hs}_AWAIT) {\n"                                 # | || [B.2.1] AP_HB7D ||
            "    return ${_g_rc};\n  }\n")                                                                            # | || [B.2.1] AP_HB72 ||
        math(EXPR _g_rc "${_g_rc} + 1")                                                                               # | || [B.2.1] IN_HB7B ||
        string(APPEND _prb_txt                                                                                        # | || [B.2.1] AP_HB7E ||
            "  if (omni_${_hn}_hub_sec1_always_pass(true) != OMNI_${_hs}_PROCEED) {\n"                                # | || [B.2.1] AP_HB7F ||
            "    return ${_g_rc};\n  }\n")                                                                            # | || [B.2.1] AP_HB73 ||
        math(EXPR _g_rc "${_g_rc} + 1")                                                                               # | || [B.2.1] IN_HB7C ||
        string(APPEND _prb_txt                                                                                        # | || [B.2.1] AP_HB7G ||
            "  {\n    omnicode_${_hn}_cfg_t hcfg;\n"                                                                  # | || [B.2.1] AP_HB7H ||
            "    ${_ht} hsrc = OMNI_${_hp}_SRC_FALLBACK;\n"                                                           # | || [B.2.1] AP_HB74 ||
            "    if (omni_${_hn}_resolve_cfg_from(OMNI_NULL,\n"                                                       # | || [B.2.1] AP_HB7I ||
            "        OMNI_${_hp}_SRC_FALLBACK, &hcfg, &hsrc) != OMNI_${_hs}_AWAIT\n"                                  # | || [B.2.1] AP_HB75 ||
            "        || hsrc != OMNI_${_hp}_SRC_CONFIG) { return ${_g_rc}; }\n  }\n")                                 # | || [B.2.1] AP_HB7J ||
        math(EXPR _g_rc "${_g_rc} + 1")                                                                               # | || [B.2.1] IN_HB7D ||
    endforeach()                                                                                                      # | || [B.2.1] EN_HB7  ||
    string(APPEND _prb_txt "  return 0;\n}\n")                                                                        # | || [B.2.1] PRB_END ||
    omnicode_write_if_changed("${_prb_path}" "${_prb_txt}" _prb_wrote)                                                # | || [B.2.1] WR_PRB  ||
    if(NOT OMNI_FACTORY_LAST_T4 STREQUAL "+1:CLEAR")                                                                  # | || [B.2.1] CHK_WR  ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "${OMNI_FACTORY_LAST_T4}" PARENT_SCOPE)                                          # | || [B.2.1] PRG_WT4 ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "${OMNI_FACTORY_LAST_DAR}" PARENT_SCOPE)                                        # | || [B.2.1] PRG_WDR ||
        return()                                                                                                      # | || [B.2.1] RET_WR  ||
    endif()                                                                                                           # | || [B.2.1] END_WR  ||
    set("${out_c_src_var}" "${_prb_path}" PARENT_SCOPE)                                                               # | || [B.2.1] OUT_SRC ||
    set(OMNI_T0_CFG_SEAM_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                             # | || [B.2.1] CLR_PRB ||
    set(OMNI_T0_CFG_SEAM_LAST_DAR "" PARENT_SCOPE)                                                                    # | || [B.2.1] CLR_DAR ||
endfunction()                                                                                                         # | || [B.2.1] END_PRB ||
set(OMNI_T0_CFG_SEAM_BODY_T4 "+1:CLEAR")                                                                              # | || [B.2.1] BDY_ST  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [B.3] Z=-1 BOX  ||
# ||   : For Everyday Builders: Generates `bedrock_config.gen.h` from TOML inside the build directory and creates a     : || [B.3] HUMAN     ||
# ||   :   ready-made C/C++ test source proving all 328 switches compile cleanly across every bedrock floor.            : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Translates 21 policy tables into `#ifndef`-guarded macros via Floor 1             : || [B.3] INTERMED  ||
# ||   :   `omnicode_write_if_changed` so CLI `-D` overrides win and re-configures never churn Ninja build timestamps.  : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Keeps TOML->C translation pure-CMake (`cmake_body.module`, Floor 4) and  : || [B.3] ENGINE    ||
# ||   :   isolated on `omnicode_track0_bedrock_gen_config` ahead of Block 4 Airlock.                                   : || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_body.module | archetype=operational | exported_cogs=2 | valves=328 | tables=21      : || [B.3] CONTRACT  ||
# ||   : @body_contract+ out_of_source=true | ifndef_guarded=true | t4_rails=3 | no_leak=true                           : || [B.3] CONTRACT+ ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                 : || [B.3] CONTR_2   ||
# ||   : Floor 4 Config Seam parser & probe stager sealed; yielding baton to Block 4 Audit Airlock.                     : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 4 Config Airlock     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 Tri-Aud+WHY      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Floor 4 Config Seam Bench (class=cmake_audit.module | A.0 -> A.1..A.6 | AUDIT->CLOSE) ]------+ || [A.0] QA_INDEX  ||
# || | - [A.1] [VERIFY]     : Verifies Floors 0, 1 & 3 batons, firewall flags & `bedrock_config.toml` source existence. | || [A.0] ITEM_1    ||
# || | - [A.2] [VALIDATE]   : Adversarial probes on `omnicode_stage_track0_bedrock_config` (empty args & missing root). | || [A.0] ITEM_2    ||
# || | - [A.3] [ASSERT]     : Counts `2/2` exported cogs, stages `bedrock_config.gen.h`, enforces 21 tables / 328 vlv.  | || [A.0] ITEM_3    ||
# || | - [A.4] [EMERGE]     : Confirms `omnicode_track0_bedrock_gen_config` target & records `DAR_MAP 1..4` pointers.   | || [A.0] ITEM_4    ||
# || | - [A.5] [PROOF]      : Synthesizes `SEC1..SEC4` via Floor 0 `omnicode_t4_reduce` -> `OMNI_T0_CONFIG_SEAM_*`.     | || [A.0] ITEM_5    ||
# || | - [A.6] [WHY]        : Tri-Audience contract locking 328-valve config seam parity into Block 5 Closing.          | || [A.0] ITEM_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [VERIFY] Section 1 - Always Pass (Floors 0/1/3 Batons & Config TOML Presence) | Z=0 ALWAYS_PASS ]-------+ || [A.1] VERIFY    ||
# || | DOC: WHAT - Verifies Floors 0, 1 & 3 batons, O.2 firewall flags & `bedrock_config.toml` existence on disk.       | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops broken upstream batons or missing config SSOT cleanly before parsing starts.                   | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Evaluates `_cs_sec1` (`-1:THROW`) with DAR localization ahead of `A.2..A.5`.                         | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Upstream Batons, Firewall & Config TOML Presence Check ]-------------------------------------------- | || [A.1.1] VFY_CK  ||
# || | - - [ Group A.1.1.a: Signal Registers, Batons & SSOT TOML Guard ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
set(_cs_sec1 "+1:CLEAR")                                                                                              # | || [A.1.1] S1_INIT ||
set(_cs_sec2 "+1:CLEAR")                                                                                              # | || [A.1.1] S2_INIT ||
set(_cs_sec3 "+1:CLEAR")                                                                                              # | || [A.1.1] S3_INIT ||
set(_cs_sec4 "+1:CLEAR")                                                                                              # | || [A.1.1] S4_INIT ||
set(_cs_dar_sec "")                                                                                                   # | || [A.1.1] DS_INIT ||
set(_cs_dar_target "")                                                                                                # | || [A.1.1] DT_INIT ||
set(_cs_dar_restore "")                                                                                               # | || [A.1.1] DR_INIT ||
set(_cs_fault_msg "")                                                                                                 # | || [A.1.1] MG_INIT ||
omnicode_verify_ready_baton("${_cs_f0_ready}" "${_cs_f0_state}" _cs_b0_ok)                                            # | || [A.1.1] BTN_F0  ||
omnicode_verify_ready_baton("${_cs_f1_ready}" "${_cs_f1_state}" _cs_b1_ok)                                            # | || [A.1.1] BTN_F1  ||
omnicode_verify_ready_baton("${_cs_f2_ready}" "${_cs_f2_state}" _cs_b2_ok)                                            # | || [A.1.1] BTN_F2  ||
if(NOT _cs_b0_ok OR NOT _cs_b1_ok OR NOT _cs_b2_ok)                                                                   # | || [A.1.1] CHK_BTN ||
    set(_cs_sec1 "-1:THROW")                                                                                          # | || [A.1.1] S1_BTN  ||
    set(_cs_dar_sec "A.1")                                                                                            # | || [A.1.1] DS_BTN  ||
    set(_cs_dar_target "floor0_2_batons")                                                                             # | || [A.1.1] DT_BTN  ||
    set(_cs_dar_restore "repair Floors 0..2 toolchain/factory/headers batons first")                                  # | || [A.1.1] DR_BTN  ||
    set(_cs_fault_msg                                                                                                 # | || [A.1.1] MG_BTN1 ||
        "Config Seam Floors 0..2 invalid: f0=${_cs_f0_ready} f1=${_cs_f1_ready} f2=${_cs_f2_ready}")                  # | || [A.1.1] MG_BTN2 ||
elseif(OMNI_T0_CFG_SEAM_PYTHON_ALLOWED OR OMNI_T0_CFG_SEAM_ALLOW_FETCH)                                               # | || [A.1.1] CHK_FWL ||
    set(_cs_sec1 "-1:THROW")                                                                                          # | || [A.1.1] S1_FWL  ||
    set(_cs_dar_sec "A.1")                                                                                            # | || [A.1.1] DS_FWL  ||
    set(_cs_dar_target "firewall")                                                                                    # | || [A.1.1] DT_FWL  ||
    set(_cs_dar_restore "lock O.2 zero-Python/zero-Fetch switches")                                                   # | || [A.1.1] DR_FWL  ||
    set(_cs_fault_msg "Config Seam Verify failed: O.2 firewall mutated")                                              # | || [A.1.1] MG_FWL  ||
elseif(NOT EXISTS "${OMNI_T0_BEDROCK_CONFIG_TOML}")                                                                   # | || [A.1.1] CHK_CFG ||
    set(_cs_sec1 "-1:THROW")                                                                                          # | || [A.1.1] S1_CFG  ||
    set(_cs_dar_sec "A.1")                                                                                            # | || [A.1.1] DS_CFG  ||
    set(_cs_dar_target "bedrock_config_toml")                                                                         # | || [A.1.1] DT_CFG  ||
    set(_cs_dar_restore "restore Track 0 config/bedrock_config/bedrock_config.toml")                                  # | || [A.1.1] DR_CFG  ||
    set(_cs_fault_msg "Missing Track 0 config SSOT: ${OMNI_T0_BEDROCK_CONFIG_TOML}")                                  # | || [A.1.1] MG_CFG  ||
endif()                                                                                                               # | || [A.1.1] END_S1  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Config Stager Probes) | Z=0 NEVER_FAIL ]-----------------+ || [A.2] VALIDATE  ||
# || | DOC: WHAT - Probes `omnicode_stage_track0_bedrock_config` with empty args (`NULL:TRIPWIRE`) & bad root (`-1`).   | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Confirms negative domain guards reject malformed calls without touching disk or mutating targets.    | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Invokes B.1.2 with empty & nonexistent paths and resets `OMNI_T0_CFG_SEAM_LAST_*` afterward.         | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Live Adversarial Empty-Arg & Missing-Root Probes ]-------------------------------------------------- | || [A.2.1] ADV_RUN ||
# || | - - [ Group A.2.1.a: Negative Config-Stager Domain Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
if(_cs_sec1 STREQUAL "+1:CLEAR" OR _cs_sec1 STREQUAL "0:CATCH")                                                       # | || [A.2.1] GATE_S1 ||
    if(COMMAND omnicode_stage_track0_bedrock_config)                                                                  # | || [A.2.1] ADV_DO  ||
        omnicode_stage_track0_bedrock_config("" _cs_adv_t _cs_adv_c)                                                  # | || [A.2.1] ADV_1   ||
        if(NOT OMNI_T0_CFG_SEAM_LAST_T4 STREQUAL "NULL:TRIPWIRE")                                                     # | || [A.2.1] ADV_1C  ||
            set(_cs_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A1   ||
            set(_cs_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A1   ||
            set(_cs_dar_target "cfg_empty_guard")                                                                     # | || [A.2.1] DT_A1   ||
            set(_cs_dar_restore "restore B.1.2 empty-arg NULL:TRIPWIRE guard")                                        # | || [A.2.1] DR_A1   ||
            set(_cs_fault_msg "Empty root config probe did not trip NULL:TRIPWIRE")                                   # | || [A.2.1] MG_A1   ||
        endif()                                                                                                       # | || [A.2.1] END_A1  ||
        omnicode_stage_track0_bedrock_config("__nonexistent_t0_root__" _cs_adv_t _cs_adv_c)                           # | || [A.2.1] ADV_2   ||
        if(_cs_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_T0_CFG_SEAM_LAST_T4 STREQUAL "-1:THROW")                         # | || [A.2.1] ADV_2C  ||
            set(_cs_sec2 "-1:THROW")                                                                                  # | || [A.2.1] S2_A2   ||
            set(_cs_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A2   ||
            set(_cs_dar_target "cfg_missing_guard")                                                                   # | || [A.2.1] DT_A2   ||
            set(_cs_dar_restore "restore B.1.2 missing-file -1:THROW guard")                                          # | || [A.2.1] DR_A2   ||
            set(_cs_fault_msg "Missing config root probe did not return -1:THROW")                                    # | || [A.2.1] MG_A2   ||
        endif()                                                                                                       # | || [A.2.1] END_A2  ||
        set(OMNI_T0_CFG_SEAM_LAST_T4 "+1:CLEAR")                                                                      # | || [A.2.1] RST_T4  ||
        set(OMNI_T0_CFG_SEAM_LAST_DAR "")                                                                             # | || [A.2.1] RST_DAR ||
    endif()                                                                                                           # | || [A.2.1] END_ADV ||
endif()                                                                                                               # | || [A.2.1] END_S2  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [ASSERT] Section 3 - Live Assertions (2/2 Cogs, 21 Tables & 328 Staged Valves) | Z=0 ASSERTIONS ]-------+ || [A.3] ASSERT    ||
# || | DOC: WHAT - Verifies 2 exported Floor 4 cogs exist, stages `bedrock_config.gen.h`, and checks 21/328 parity.     | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees live generated-config parity immediately when Floor 4 loads into Track 0.                 | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Counts live `COMMAND` symbols (`2/2`), runs `B.1.2`, and checks output target + `328` valve count.   | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Exported Cog Count & 328-Valve Staging Assertion ]--------------------------------------------- | || [A.3.1] LIVE_R  ||
# || | - - [ Group A.3.1.a: Exported Cog Loop & Live 21/328 Staging Check ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
set(OMNI_T0_CFG_SEAM_EXPECTED_COGS 2)                                                                                 # | || [A.3.1] EXP_N   ||
set(_cs_observed_cogs 0)                                                                                              # | || [A.3.1] OBS_0   ||
foreach(_cs_fn IN ITEMS omnicode_stage_track0_bedrock_config omnicode_stage_track0_gen_config_probe)                  # | || [A.3.1] LP_FN   ||
    if(COMMAND "${_cs_fn}")                                                                                           # | || [A.3.1] IF_FN   ||
        math(EXPR _cs_observed_cogs "${_cs_observed_cogs} + 1")                                                       # | || [A.3.1] INC_FN  ||
    endif()                                                                                                           # | || [A.3.1] END_IF  ||
endforeach()                                                                                                          # | || [A.3.1] END_LP  ||
set(OMNI_T0_GEN_CFG_TARGET "")                                                                                        # | || [A.3.1] TGT_0   ||
set(OMNI_T0_CONFIG_VALVE_COUNT 0)                                                                                     # | || [A.3.1] VLV_0   ||
if(NOT _cs_observed_cogs EQUAL OMNI_T0_CFG_SEAM_EXPECTED_COGS)                                                        # | || [A.3.1] CHK_N   ||
    set(_cs_sec3 "-1:THROW")                                                                                          # | || [A.3.1] S3_N    ||
    if(NOT _cs_dar_sec)                                                                                               # | || [A.3.1] DAR_G3  ||
        set(_cs_dar_sec "A.3")                                                                                        # | || [A.3.1] DS_N    ||
        set(_cs_dar_target "exported_cogs")                                                                           # | || [A.3.1] DT_N    ||
        set(_cs_dar_restore "restore B.1.2 and B.2.1 config seam functions")                                          # | || [A.3.1] DR_N    ||
        set(_cs_fault_msg "Config Seam expected 2 cogs, observed ${_cs_observed_cogs}")                               # | || [A.3.1] MG_N    ||
    endif()                                                                                                           # | || [A.3.1] END_D3  ||
elseif(_cs_sec1 STREQUAL "+1:CLEAR" AND _cs_sec2 STREQUAL "+1:CLEAR")                                                 # | || [A.3.1] DO_STG  ||
    omnicode_stage_track0_bedrock_config(                                                                             # | || [A.3.1] CALL_S1 ||
        "${CMAKE_CURRENT_SOURCE_DIR}" OMNI_T0_GEN_CFG_TARGET OMNI_T0_CONFIG_VALVE_COUNT)                              # | || [A.3.1] CALL_S2 ||
    if(NOT OMNI_T0_CFG_SEAM_LAST_T4 STREQUAL "+1:CLEAR"                                                               # | || [A.3.1] CHK_S1  ||
        OR NOT OMNI_T0_CONFIG_VALVE_COUNT EQUAL OMNI_T0_CFG_EXPECTED_VALVES)                                          # | || [A.3.1] CHK_S2  ||
        set(_cs_sec3 "-1:THROW")                                                                                      # | || [A.3.1] S3_STG  ||
        if(NOT _cs_dar_sec)                                                                                           # | || [A.3.1] DAR_SG  ||
            set(_cs_dar_sec "A.3")                                                                                    # | || [A.3.1] DS_STG  ||
            set(_cs_dar_target "valve_quota")                                                                         # | || [A.3.1] DT_STG  ||
            set(_cs_dar_restore "sync bedrock_config.toml (21 tables / 328 valves) with O.3")                         # | || [A.3.1] DR_STG  ||
            set(_cs_fault_msg                                                                                         # | || [A.3.1] MG_SG1  ||
                "Config valves=${OMNI_T0_CONFIG_VALVE_COUNT}/"                                                        # | || [A.3.1] MG_SG2  ||
                "${OMNI_T0_CFG_EXPECTED_VALVES} dar=${OMNI_T0_CFG_SEAM_LAST_DAR}")                                    # | || [A.3.1] MG_SG3  ||
        endif()                                                                                                       # | || [A.3.1] END_DSG ||
    endif()                                                                                                           # | || [A.3.1] END_SC  ||
endif()                                                                                                               # | || [A.3.1] END_S3  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Target Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------+ || [A.4] EMERGE    ||
# || | DOC: WHAT - Verifies `omnicode_track0_bedrock_gen_config` target + staged `.gen.h` file & records `DAR_MAP 1..4`.| || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Ensures Floor 6 (`probe_matrix`) & Floor 7 (`CMakeLists.txt`) receive a live out-of-source target.   | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Checks `TARGET omnicode_track0_bedrock_gen_config` and `EXISTS OMNI_T0_GEN_CONFIG_HDR`.              | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Target & Generated Header Verification ]----------------------------------------------- | || [A.4.1] SIG_MAP ||
# || | - - [ Group A.4.1.a: Generated Target & Out-of-Source Header Guard ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
if(_cs_sec3 STREQUAL "+1:CLEAR"                                                                                       # | || [A.4.1] CHK_EM1 ||
    AND (NOT TARGET omnicode_track0_bedrock_gen_config OR NOT EXISTS "${OMNI_T0_GEN_CONFIG_HDR}"))                    # | || [A.4.1] CHK_EM2 ||
    set(_cs_sec4 "-1:THROW")                                                                                          # | || [A.4.1] S4_EM   ||
    if(NOT _cs_dar_sec)                                                                                               # | || [A.4.1] DAR_G4  ||
        set(_cs_dar_sec "A.4")                                                                                        # | || [A.4.1] DS_EM   ||
        set(_cs_dar_target "gen_config_target")                                                                       # | || [A.4.1] DT_EM   ||
        set(_cs_dar_restore "restore B.1.2 target creation & out-of-source header emission")                          # | || [A.4.1] DR_EM   ||
        set(_cs_fault_msg "Generated config target or bedrock_config.gen.h missing")                                  # | || [A.4.1] MG_EM   ||
    endif()                                                                                                           # | || [A.4.1] END_D4  ||
endif()                                                                                                               # | || [A.4.1] END_S4  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------- | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Floor 4 Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 -> target=floor0_1_3+toml | fix=repair Floors 0/1/3 batons or restore bedrock_config.toml     | || [A.4.2] DAR_1   ||
# || | DAR_MAP 2: sec=A.2 -> target=cfg_guards | fix=restore B.1.2 NULL:TRIPWIRE / -1:THROW input guards                | || [A.4.2] DAR_2   ||
# || | DAR_MAP 3: sec=A.3 -> target=valve_quota | fix=sync bedrock_config.toml 21 policy tables / 328 valves            | || [A.4.2] DAR_3   ||
# || | DAR_MAP 4: sec=A.4 -> target=gen_config_target | fix=ensure generated_config/bedrock/bedrock_config.gen.h exists | || [A.4.2] DAR_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-------------+ || [A.5] PROOF     ||
# || | DOC: WHAT - Reduces `A.1..A.4` via Floor 0 `omnicode_t4_reduce` into `OMNI_T0_CONFIG_SEAM_T4_VERDICT`.           | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Preserves Block 5 as the sole commit/halt judge across `+1`, `0`, `-1`, and `NULL` outcomes.         | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Calls `omnicode_t4_reduce` and exports DAR coordinates cleanly to Block 5 Closing.                   | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Live T4 Proof Sheet Reduction & DAR Export ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Floor 4 T4 Synthesis & DAR Exports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
if(COMMAND omnicode_t4_reduce)                                                                                        # | || [A.5] IF_RED    ||
    omnicode_t4_reduce(                                                                                               # | || [A.5] CALL_RED  ||
        "${_cs_sec1}" "${_cs_sec2}" "${_cs_sec3}" "${_cs_sec4}"                                                       # | || [A.5] ARG_RED   ||
        OMNI_T0_CONFIG_SEAM_T4_VERDICT OMNI_T0_CONFIG_SEAM_VALIDITY OMNI_T0_CONFIG_SEAM_SOUNDNESS                     # | || [A.5] OUT_RED   ||
    )                                                                                                                 # | || [A.5] END_CRED  ||
else()                                                                                                                # | || [A.5] EL_RED    ||
    set(OMNI_T0_CONFIG_SEAM_VALIDITY "INVALID")                                                                       # | || [A.5] FB_VAL    ||
    set(OMNI_T0_CONFIG_SEAM_SOUNDNESS "CONFUSED")                                                                     # | || [A.5] FB_SND    ||
    set(OMNI_T0_CONFIG_SEAM_T4_VERDICT "NULL:HALT")                                                                   # | || [A.5] FB_VRD    ||
endif()                                                                                                               # | || [A.5] END_SYN   ||
set(OMNI_T0_CONFIG_SEAM_DAR_SEC "${_cs_dar_sec}")                                                                     # | || [A.5] EXP_DS    ||
set(OMNI_T0_CONFIG_SEAM_DAR_TARGET "${_cs_dar_target}")                                                               # | || [A.5] EXP_DT    ||
set(OMNI_T0_CONFIG_SEAM_DAR_RESTORE "${_cs_dar_restore}")                                                             # | || [A.5] EXP_DR    ||
set(OMNI_T0_CONFIG_SEAM_FAULT_MSG "${_cs_fault_msg}")                                                                 # | || [A.5] EXP_MSG   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [A.6] WHY       ||
# ||   : For Everyday Builders: Confirms all 328 settings were read from TOML and staged out-of-source without error.   : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Checks Floors 0, 1 & 3 batons, runs negative guard probes on the config stager,   : || [A.6] INTERMED  ||
# ||   :   and proves `21` policy tables / `328` valves emitted cleanly into `generated_config/bedrock_config.gen.h`.   : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-aborting Floor 4 `cmake_audit.module` verifying `2/2` exported cogs, : || [A.6] ENGINE    ||
# ||   :   valve parity, and `omnicode_track0_bedrock_gen_config` target emergence ahead of Block 5 Closing.            : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=cmake_audit.module | floor=4 | rank=4 | verify=true | validate=true | t4_tripwires=true  : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ four_sections=true | never_fail_asserted=true | airlock_only=true | no_leak=true              : || [A.6] CONTR_2   ||
# ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                                : || [A.6] CONTR_3   ||
# ||   : Floor 4 Config Seam Airlock locked; handing verdict baton cleanly across Audit --> Closing seam.               : || [A.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | FLOOR 4 | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | C.1 Baton Router | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Tri-Aud+Key        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=cmake_closing.module | floor=4 | PLAY..WITNESS) | Z=0 T4 PORT ]--------------------+ || [C.0] INDEX     ||
# || | - [C.1] [PLAY]     : Live 4-way T4 baton router exporting `OMNI_T0_CONFIG_SEAM_READY` & valve telemetry.         | || [C.0] ITEM_1    ||
# || | - [C.2] [PROJECT]  : 4 safe-stop exit positions (`[C.2.1] POS_1..POS_4`) aligned with Triple-Rail T4 policy.     | || [C.0] ITEM_2    ||
# || | - [C.3] [RECORD]   : Floor 4 Proof Card + root cleanup delegation boundary.                                      | || [C.0] ITEM_3    ||
# || | - [C.4] [COMMIT]   : `@closing_contract` commit gate locking `pass_on` / `rest` / `refused`.                     | || [C.0] ITEM_4    ||
# || | - [C.5] [WITNESS]  : Tri-Audience WHY, 4 witness clauses & 3rd Scripture key (`Exodus 20:1`).                    | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [PLAY] [EXEC] Live 4-Way Floor 4 Baton Router & Triple-Rail Airlock | Z=0 EXEC ]------------------------+ || [C.1] EXEC      ||
# || | DOC: WHAT - Routes Block 4 `OMNI_T0_CONFIG_SEAM_T4_VERDICT` across `+1`, `0`, `-1`, `NULL` Closing branches.     | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Exports `OMNI_T0_CONFIG_SEAM_READY` only when 21 tables / 328 valves staged cleanly out-of-source.   | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Executes `if/elseif` 4-way router with Triple-Rail reverse walk + DAR output on failure.             | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Parent Baton Export & Live 4-Way Verdict Switch ]--------------------------------------------------- | || [C.1.1] BATON   ||
# || | - - [ Group C.1.1.a: Quad-State Floor 4 Baton Router ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
if(OMNI_T0_CONFIG_SEAM_T4_VERDICT STREQUAL "+1:PROCEED")                                                              # | || [C.1.1] SW_P1   ||
    set(OMNI_T0_CONFIG_SEAM_COMMIT_MODE "pass_on")                                                                    # | || [C.1.1] CMT_P1  ||
    set(OMNI_T0_CONFIG_SEAM_CLOSING_STATE "+1:PROCEED")                                                               # | || [C.1.1] ST_P1   ||
    set(OMNI_T0_CONFIG_SEAM_READY TRUE)                                                                               # | || [C.1.1] RDY_P1  ||
    set(OMNI_T0_CONFIG_SEAM_STATUS "FLOOR4_TRACK0_CONFIG_SEAM_SEALED")                                                # | || [C.1.1] STAT_P1 ||
    message(STATUS                                                                                                    # | || [C.1.1] LOG_P1A ||
        "[omni-cmake:t0-cfg] +1:PROCEED tables=${OMNI_T0_CFG_SEAM_TABLES_SEEN}/"                                      # | || [C.1.1] LOG_P1B ||
        "${OMNI_T0_CFG_EXPECTED_TABLES} valves=${OMNI_T0_CONFIG_VALVE_COUNT}/"                                        # | || [C.1.1] LOG_P1C ||
        "${OMNI_T0_CFG_EXPECTED_VALVES}")                                                                             # | || [C.1.1] LOG_P1D ||
elseif(OMNI_T0_CONFIG_SEAM_T4_VERDICT STREQUAL "0:AWAIT")                                                             # | || [C.1.1] SW_0    ||
    set(OMNI_T0_CONFIG_SEAM_COMMIT_MODE "rest")                                                                       # | || [C.1.1] CMT_0   ||
    set(OMNI_T0_CONFIG_SEAM_CLOSING_STATE "0:AWAIT")                                                                  # | || [C.1.1] ST_0    ||
    set(OMNI_T0_CONFIG_SEAM_READY TRUE)                                                                               # | || [C.1.1] RDY_0   ||
    set(OMNI_T0_CONFIG_SEAM_STATUS "FLOOR4_TRACK0_CONFIG_SEAM_AWAIT")                                                 # | || [C.1.1] STAT_0  ||
    message(STATUS "[omni-cmake:t0-cfg] 0:AWAIT -> generated config standing by cleanly")                             # | || [C.1.1] LOG_0   ||
elseif(OMNI_T0_CONFIG_SEAM_T4_VERDICT STREQUAL "-1:ROLLBACK")                                                         # | || [C.1.1] SW_N1   ||
    set(OMNI_T0_CONFIG_SEAM_COMMIT_MODE "refused")                                                                    # | || [C.1.1] CMT_N1  ||
    set(OMNI_T0_CONFIG_SEAM_CLOSING_STATE "-1:ROLLBACK")                                                              # | || [C.1.1] ST_N1   ||
    set(OMNI_T0_CONFIG_SEAM_READY FALSE)                                                                              # | || [C.1.1] RDY_N1  ||
    set(OMNI_T0_CONFIG_SEAM_STATUS "FLOOR4_TRACK0_CONFIG_SEAM_ROLLBACK")                                              # | || [C.1.1] STAT_N1 ||
    message(FATAL_ERROR                                                                                               # | || [C.1.1] HLT_N1A ||
        "[omni-cmake:t0-cfg] ROLLBACK Closing<--Audit(${OMNI_T0_CONFIG_SEAM_DAR_SEC}"                                 # | || [C.1.1] HLT_N1B ||
        ":${OMNI_T0_CONFIG_SEAM_DAR_TARGET})<--Body(${OMNI_T0_CFG_SEAM_BODY_T4}) "                                    # | || [C.1.1] HLT_N1C ||
        "msg=${OMNI_T0_CONFIG_SEAM_FAULT_MSG} fix=${OMNI_T0_CONFIG_SEAM_DAR_RESTORE}")                                # | || [C.1.1] HLT_N1D ||
else()                                                                                                                # | || [C.1.1] SW_NL   ||
    set(OMNI_T0_CONFIG_SEAM_COMMIT_MODE "refused")                                                                    # | || [C.1.1] CMT_NL  ||
    set(OMNI_T0_CONFIG_SEAM_CLOSING_STATE "NULL:HALT")                                                                # | || [C.1.1] ST_NL   ||
    set(OMNI_T0_CONFIG_SEAM_READY FALSE)                                                                              # | || [C.1.1] RDY_NL  ||
    set(OMNI_T0_CONFIG_SEAM_STATUS "FLOOR4_TRACK0_CONFIG_SEAM_HALT")                                                  # | || [C.1.1] STAT_NL ||
    message(FATAL_ERROR "[omni-cmake:t0-cfg] HALT<--Audit(${OMNI_T0_CONFIG_SEAM_T4_VERDICT})"                         # | || [C.1.1] HLT_NLA ||
        "<--Body(${OMNI_T0_CFG_SEAM_BODY_T4}): ${OMNI_T0_CONFIG_SEAM_FAULT_MSG}")                                     # | || [C.1.1] HLT_NLB ||
endif()                                                                                                               # | || [C.1.1] END_SW  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Triple-Rail Diagnostics | Z=0 PROJECT ]-----------------------------------+ || [C.2] PROJECT   ||
# || | DOC: WHAT - Maps Block 4 proof onto 4 safe-stop config seam exits & Triple-Rail reverse-walk policy.             | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Prevents partial or drifted valve tables from reaching C/C++ probes silently.                        | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Publishes `OMNI_T0_CFG_SEAM_T4_*` variables bound 1:1 to `Closing <-- Audit <-- Body`.               | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Config Seam Exit Positions (OMNI_T0_CFG_SEAM_T4_*) ]------------------------------ | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Quad-State Config Seam Exit Labels ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
set(OMNI_T0_CFG_SEAM_T4_PROCEED "+1:PROCEED -> 21 tables / 328 valves staged")                                        # | || [C.2.1] POS_1   ||
set(OMNI_T0_CFG_SEAM_T4_AWAIT "0:AWAIT -> generated config ready on standby")                                         # | || [C.2.1] POS_2   ||
set(OMNI_T0_CFG_SEAM_T4_ROLLBACK "-1:ROLLBACK -> Closing<--Audit catches TOML drift")                                 # | || [C.2.1] POS_3   ||
set(OMNI_T0_CFG_SEAM_T4_HALT "NULL:HALT -> Single->0:AWAIT; Double/Triple HALT locks parent build")                   # | || [C.2.1] POS_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [RECORD] Proof Card & Config Seam Lifecycle Boundary | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
# || | DOC: WHAT - Binds Floor 4 parser/stager + `A.5` Proof Sheet into one Proof Card without touching source dirs.    | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps generated headers strictly out-of-source: root `CMakeLists.txt` owns clean targets.            | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records Proof Card metadata & delegates build-tree cleanup strictly to root Ninja build targets.     | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Config Seam Proof Card Record & Parent Delegation ]------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Card & Out-of-Source Clean Rule ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=FLOOR4_CONFIG_SEAM_SEALED     | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | owner=parent `CMakeLists.txt` orchestrator   | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Config Seam writes strictly inside CMAKE_BINARY_DIR; cleanup stays scoped to root Ninja targets.   | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
# ||   : Commit Law: Exports baton ONLY on pass_on (+1:PROCEED) or settled rest (0:AWAIT); halts -1/NULL back to B1.    : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=cmake_closing.module | floor=4 | rank=4 | role=track0_config_seam | t4_state=+1:PROCEED: || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_positions=4 | triple_rail=true | proof_bound=true | commit_mode=pass_on                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ witness_states=4 | third_key=true | no_leak=true | audience=tri | schema_tier=standard      : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ subsections=3 | groups=3                                                                    : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
# ||   : For Everyday Builders: Confirms live 4-way routing, 21 tables / 328 valves, Proof Card & Exodus 20:1 key.      : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Publishes `OMNI_T0_CONFIG_SEAM_READY` & `omnicode_track0_bedrock_gen_config` for  : || [C.5] INTERMED  ||
# ||   :   Floor 6 `probe_matrix` and Floor 7 `CMakeLists.txt` without polluting Track 0 source directories.            : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `cmake_closing.module` C.1 `[EXEC]` router, Triple-Rail & T4 lock. : || [C.5] ENGINE    ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; releasing 328-valve Floor 4 config seam baton.   : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Generated header waits cleanly while default target verifies fallback mode. : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Triple-Rail reverse walk pinpoints Floor 0/1/3 baton or valve quota drift.  : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Leaked project(), source-tree write attempt, or corrupt seal locks module.  : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key Exodus 20:1 (open:WEB) [C8.108[00---]]                                                    : || [C.5] 3RD_KEY   ||
# ||   :   "God spoke all these words, saying,"                                                                         : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
