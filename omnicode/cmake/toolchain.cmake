# +=======================================================================================================================+===================+
# || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | SHARED WORKSPACE FLOOR 0 | FLOOR 0 TC   | [Z:+1] METADATA || [Z:+1] METADATA ||
# || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]------------------+ || [M.0] OPEN      ||
# || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates. | || [M.0] ITEM_1    ||
# || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
# || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.         | || [M.0] ITEM_3    ||
# || | - [M.8]      Tri-Audience Purpose  : Everyday Builder + Intermediate Dev + Senior/CPI-SI Floor 0 T4 summary.     | || [M.0] ITEM_4    ||
# || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).      | || [M.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
# || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]-----------------+ || [M.1] OPEN      ||
# || | ---[ M.1.1: Project & File Lineage ]---------------------------------------------------------------------------- | || [M.1.1] LINEAGE ||
# || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
# || | @file          cmake/toolchain.cmake                                                                             | || [M.1] FILE      ||
# || | ---[ M.2.1: Identity, Strata & Build Ontology ]----------------------------------------------------------------- | || [M.2.1] IDENT   ||
# || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.a   ||
# || | @id            omnicode.cmake.toolchain                                                                          | || [M.2] ID        ||
# || | @group         workspace.cmake.floor0_toolchain                                                                  | || [M.2] GROUP     ||
# || | @layer         Workspace Floor 0 - Shared Polyglot CMake Toolchain, T4 Axioms & Strict Warning Wall              | || [M.2] LAYER     ||
# || | - - [ Group M.2.1.b: Archetype & Active Cog Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
# || | @archetype     operational | cmake_module                                                                        | || [M.2] KIND      ||
# || | @ontology      ACTIVE build_cog [ cmake_module ] | Floor 0 Shared T4 Axioms | Option A 143+1 LF = 144 B          | || [M.2] ONTOLOGY  ||
# || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ]-------------------------------------------------------- | || [M.3.1] LIFE    ||
# || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.a   ||
# || | @version       0.2.0-dev                                                                                         | || [M.3] VERSION   ||
# || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
# || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
# || | - - [ Group M.3.1.b: Authorship, Dates & Repository Origin ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.b   ||
# || | @created       2026-11-29                                                                                        | || [M.3] CREATED   ||
# || | @updated       2026-12-30                                                                                        | || [M.3] UPDATED   ||
# || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
# || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]--------------------+ || [M.4] OPEN      ||
# || | ---[ M.4.1: System Ownership & Maturity Posture ]--------------------------------------------------------------- | || [M.4.1] ROLE    ||
# || | @system        OmniCode Shared CMake House (Floor 0 Toolchain & T4 Axiom Provider)                               | || [M.4] SYSTEM    ||
# || | @role          Configure CheckLinkerFlag, sccache/mold, T4 Axioms, Reducer, Baton, Std & Linker-Script Binders   | || [M.4] ROLE      ||
# || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Shared Module Sealed)                                  | || [M.4] MATURITY  ||
# || | ---[ M.5.1: Chassis Profile, Scale & Optional Build Drawers ]--------------------------------------------------- | || [M.5.1] CHASSIS ||
# || | - - [ Group M.5.1.a: Core Chassis, Scale & W^X Passivity ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.5.1.a   ||
# || | @chassis       zero-deps | CMake >=3.20 + Ninja out-of-source | strict -Werror | Triple-Rail T4 | wx_safe        | || [M.5] PROFILE   ||
# || | @scale         O(1) shared setup + O(T) `omnicode_bind_polyglot_std` & `omnicode_t4_reduce` across Tracks        | || [M.5] SCALE     ||
# || | @wx_safe       true                                                                                              | || [M.5] WX_SAFE   ||
# || | - - [ Group M.5.1.b: Optional Format, Generator & Custom Tags ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.5.1.b   ||
# || | @format        cmake_module | floor0_shared_toolchain                                                            | || [EXT] FORMAT    ||
# || | @generator     Ninja out-of-source (`../target/cmake_trackN`) via parent `CMakeLists.txt`                        | || [EXT] GENERATOR ||
# || | @envelope      NULL:HALT | MIN=C99+ASM | IDEAL=C99..C23+C++11..23 | MAX=C+CXX+ASM+mold+sccache                   | || [EXT] ENVELOPE  ||
# || | @tags          domain:build class:cmake_module floor:0 rank:0 strict:werror t4:triple_rail                       | || [EXT] CUSTOM    ||
# || | ---[ M.6.1: Directional Seams & Hard Invariants ]--------------------------------------------------------------- | || [M.6.1] SEAMS   ||
# || | @seams         in: CheckLinkerFlag | out: probe_factory, registry_reader | orch: <TRACK N>/CMakeLists.txt        | || [M.6] WIRING    ||
# || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active CMake; 80 banner).  | || [M.6] INVAR 1   ||
# || |                2. Root `CMakeLists.txt` owns `project()` and `include(CTest)`; Floor 0 locks `include_guard`.    | || [M.6] INVAR 2   ||
# || |                3. Enabled-language `mold` guards; domain-guarded `omnicode_bind_polyglot_std` (`NULL:TRIPWIRE`). | || [M.6] INVAR 3   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
# ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [M.7] OPEN      ||
# ||   : @scripture_kjv Proverbs 17:27                                                                                  : || [Z:-1] KJV (0)  ||
# ||   :   "He that hath knowledge spareth his words: and a man of understanding is of an excellent spirit." [C69.133]  : || [Z:-1] ANCHOR   ||
# ||   : @scripture_web Proverbs 14:27                                                                                  : || [Z:-1] WEB (+1) ||
# ||   :   "The fear of Yahweh is a fountain of life, turning people from the snares of death." [C69.36]                : || [Z:-1] LIGHT    ||
# ||   : @principle     Strict zero-warning compiler flags spare noise while turning every build away from UB snares    : || [M.7] BRIDGE    ||
# ||   : @scripture_seal OMNI-SEAL-V2:O:de87d46f1aa769f5e89387a8:34cecdc5e68a23fb5aa336e24f93056bfa91e6b8f3003f54       : || [Z:-1] CIPHER   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -  + || [M.8] OPEN      ||
# ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [M.8] PURPOSE   ||
# ||   :   For Everyday Builders: Sets shared compiler safety switches, compile DB export, T4 verdict rules, and local  : || [M.8] HUMAN     ||
# ||   :     accelerators (`sccache`, `mold`) once so every Track inherits clean defaults without config drift.         : || [M.8] HUMAN+    ||
# ||   :   For Intermediate Developers: Exports `omnicode_t4_reduce`, `omnicode_bind_polyglot_std`,                     : || [M.8] INTERMED  ||
# ||   :     `omnicode_verify_ready_baton` & `omnicode_bind_linker_script` at Floor 0 (`rank=0`) for Floors 0..9.       : || [M.8] INTERMED+ ||
# ||   :   For Senior Engineers & CPI-SI Agents: Centralizes `CheckLinkerFlag` (guarded on `ENABLED_LANGUAGES`), T4     : || [M.8] ENGINE    ||
# ||   :     axioms, `OMNI_BASE_STRICT_FLAGS`, and 4-state `omnicode_bind_polyglot_std()` at Logical Floor 0 inside     : || [M.8] ENGINE+   ||
# ||   :     `include_guard(GLOBAL)` without stealing `project()` or `include(CTest)`.                                  : || [M.8] ENGINE2   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - -+ || [M.9] OPEN      ||
# ||   : @metadata_contract archetype=cmake_module | floor=0 | rank=0 | deps=0 | seal=V2 | wx_safe=true | no_leak=true  : || [M.9] CONTRACT  ||
# ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                             : || [M.9] CONTRACT+ ||
# ||   : Identity, Floor 0 zero-dependency purity, W^X passivity & ALGO-02 V2 witness locked; yielding to Block 2.      : || [M.9] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B CMake Module (Floor 0)    | [Z:+1] OPENING  || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Wall+T4 | O.4 Seam | O.5 Model | O.6 Intake           || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Floor 0 Toolchain Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
# || | - [O.1] Guard+Ld   : Locks `include_guard(GLOBAL)` + `CheckLinkerFlag` + `CMAKE_EXPORT_COMPILE_COMMANDS`.        | || [O.0] ITEM_1    ||
# || | - [O.2] Firewall   : Zero-Python / Zero-Fetch lock + guarded `sccache` & `ENABLED_LANGUAGES` `mold` auto-detect. | || [O.0] ITEM_2    ||
# || | - [O.3] Wall + T4  : Defines canonical `OMNI_T4_*` lattice tokens + `OMNI_BASE_STRICT_FLAGS` + compat alias.     | || [O.0] ITEM_3    ||
# || | - [O.4] Parent Seam: Captures caller source root & records elastic `OMNI_TOOLCHAIN_ACCEL_MODE` posture.          | || [O.0] ITEM_4    ||
# || | - [O.5] Projection : Everyday Builder + Systems Architect intake lens for Floor 0 toolchain intake.              | || [O.0] ITEM_5    ||
# || | - [O.6] Intake Gate: Exports `@intake_posture` contract and hands baton cleanly to Block 3 Body.                 | || [O.0] ITEM_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: Global Idempotent Include Guard (Zero `project()` / Zero Duplicate `CTest`) | Z=0 THRESHOLD ]-----------+ || [REQ] O.1 GUARD ||
# || | DOC: WHAT - Locks global single-load guard, `CheckLinkerFlag`, and compile database export cleanly.              | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Floor 0 idempotent while letting parent root `CMakeLists.txt` own `project()` and `CTest`.     | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Invokes `include_guard(GLOBAL)` first, followed by `CheckLinkerFlag` and `COMPILE_COMMANDS`.         | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Global Include Guard & Compile Database Export ]---------------------------------------------------- | || [O.1.1] GUARD   ||
# || | - - [ Group O.1.1.a: Idempotent Guard & Linker-Probe Module ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
include_guard(GLOBAL)                                                                                                 # | || [O.1] INC_GUARD ||
include(CheckLinkerFlag)                                                                                              # | || [O.1] CHK_LD    ||
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)                                                                                 # | || [O.1] COMPDB    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: Zero-Dep Offline & Language-Guarded Accelerator Firewall | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
# || | DOC: WHAT - Enforces zero-Python/zero-Fetch posture and probes optional `sccache` and `mold` when enabled.       | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Absent optional tools (`MIN` degradation) must never trip `0:AWAIT` or probe disabled CXX linkers.   | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Inspects `ENABLED_LANGUAGES` before running `check_linker_flag(C|CXX "-fuse-ld=mold" ...)`.          | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline Policy & Language-Guarded Host Accelerators ]----------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: Zero-Python, Zero-Fetch & Accelerator Switches ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
set(OMNI_TOOLCHAIN_PYTHON_ALLOWED FALSE)                                                                              # | || [O.2] NO_PYTHON ||
set(OMNI_TOOLCHAIN_ALLOW_FETCH FALSE)                                                                                 # | || [O.2] NO_FETCH  ||
option(OMNI_USE_SCCACHE "Use sccache compiler launcher when installed" ON)                                            # | || [O.2] OPT_SC    ||
option(OMNI_USE_FAST_LINKER "Use mold linker when supported by compiler" ON)                                          # | || [O.2] OPT_MOLD  ||
get_property(_omni_tc_langs GLOBAL PROPERTY ENABLED_LANGUAGES)                                                        # | || [O.2] GET_LANGS ||
set(OMNI_SCCACHE_ACTIVE FALSE)                                                                                        # | || [O.2] SC_INIT   ||
if(OMNI_USE_SCCACHE)                                                                                                  # | || [O.2] IF_SC     ||
    find_program(OMNI_SCCACHE_BIN sccache)                                                                            # | || [O.2] FIND_SC   ||
    if(OMNI_SCCACHE_BIN)                                                                                              # | || [O.2] HAVE_SC   ||
        if(NOT CMAKE_C_COMPILER_LAUNCHER AND "C" IN_LIST _omni_tc_langs)                                              # | || [O.2] CHK_CSC   ||
            set(CMAKE_C_COMPILER_LAUNCHER "${OMNI_SCCACHE_BIN}")                                                      # | || [O.2] SET_CSC   ||
        endif()                                                                                                       # | || [O.2] END_CSC   ||
        if(NOT CMAKE_CXX_COMPILER_LAUNCHER AND "CXX" IN_LIST _omni_tc_langs)                                          # | || [O.2] CHK_XSC   ||
            set(CMAKE_CXX_COMPILER_LAUNCHER "${OMNI_SCCACHE_BIN}")                                                    # | || [O.2] SET_XSC   ||
        endif()                                                                                                       # | || [O.2] END_XSC   ||
        set(OMNI_SCCACHE_ACTIVE TRUE)                                                                                 # | || [O.2] SC_TRUE   ||
    endif()                                                                                                           # | || [O.2] END_HSC   ||
endif()                                                                                                               # | || [O.2] ENDIF_SC  ||
set(OMNI_HAS_C_LD_MOLD FALSE)                                                                                         # | || [O.2] MOLD_CI   ||
set(OMNI_HAS_CXX_LD_MOLD FALSE)                                                                                       # | || [O.2] MOLD_XI   ||
if(OMNI_USE_FAST_LINKER)                                                                                              # | || [O.2] IF_MOLD   ||
    find_program(OMNI_MOLD_BIN mold)                                                                                  # | || [O.2] FIND_MOLD ||
    if(OMNI_MOLD_BIN)                                                                                                 # | || [O.2] HAVE_MOLD ||
        if("C" IN_LIST _omni_tc_langs)                                                                                # | || [O.2] IF_CLD    ||
            check_linker_flag(C "-fuse-ld=mold" OMNI_HAS_C_LD_MOLD)                                                   # | || [O.2] CHK_CLD   ||
        endif()                                                                                                       # | || [O.2] END_CLD   ||
        if("CXX" IN_LIST _omni_tc_langs)                                                                              # | || [O.2] IF_XLD    ||
            check_linker_flag(CXX "-fuse-ld=mold" OMNI_HAS_CXX_LD_MOLD)                                               # | || [O.2] CHK_XLD   ||
        endif()                                                                                                       # | || [O.2] END_XLD   ||
    endif()                                                                                                           # | || [O.2] END_HMOLD ||
endif()                                                                                                               # | || [O.2] END_MOLD  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: Strict Warning Wall & Canonical T4 Axiom Tokens | Z=0 STRICT_WALL ]-------------------------------------+ || [REQ] O.3 WALL  ||
# || | DOC: WHAT - Publishes workspace-neutral `OMNI_BASE_STRICT_FLAGS` + `OMNI_T4_*` lattice tokens (`-1/0/+1/NULL`).  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Every Floor 0..7 module evaluates the exact same T4 state tokens and strict `-Werror` baseline wall. | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Sets `OMNI_BASE_STRICT_FLAGS`, keeps `OMNI_BEDROCK_STRICT_FLAGS` compat alias, and locks T4 tokens.  | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Strict Compiler Warning Wall & Quad-State T4 Axioms ]----------------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Baseline Strict Warning Flags ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
if(MSVC)                                                                                                              # | || [O.3] IF_MSVC   ||
    set(OMNI_BASE_STRICT_FLAGS /W4 /WX)                                                                               # | || [O.3] MSVC_WX   ||
else()                                                                                                                # | || [O.3] ELSE_UNIX ||
    set(OMNI_BASE_STRICT_FLAGS -Wall -Wextra -Wpedantic -Werror)                                                      # | || [O.3] GCC_WX    ||
endif()                                                                                                               # | || [O.3] END_WALL  ||
set(OMNI_BEDROCK_STRICT_FLAGS ${OMNI_BASE_STRICT_FLAGS})                                                              # | || [O.3] ALIAS_WX  ||
# || | - - [ Group O.3.1.b: Canonical T4 Quad-State Lattice Tokens ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
set(OMNI_T4_CLEAR "+1:CLEAR")                                                                                         # | || [O.3] AX_CLEAR  ||
set(OMNI_T4_CATCH "0:CATCH")                                                                                          # | || [O.3] AX_CATCH  ||
set(OMNI_T4_THROW "-1:THROW")                                                                                         # | || [O.3] AX_THROW  ||
set(OMNI_T4_TRIPWIRE "NULL:TRIPWIRE")                                                                                 # | || [O.3] AX_TRIP   ||
set(OMNI_T4_PROCEED "+1:PROCEED")                                                                                     # | || [O.3] AX_PROC   ||
set(OMNI_T4_AWAIT "0:AWAIT")                                                                                          # | || [O.3] AX_AWAIT  ||
set(OMNI_T4_ROLLBACK "-1:ROLLBACK")                                                                                   # | || [O.3] AX_ROLL   ||
set(OMNI_T4_HALT "NULL:HALT")                                                                                         # | || [O.3] AX_HALT   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: Parent Orchestrator Seam & Elastic Accelerator Posture | Z=0 SEAM ]-------------------------------------+ || [O.4] SEAM      ||
# || | DOC: WHAT - Captures caller source root & classifies elastic accelerator mode (`IDEAL` vs `MIN`, not `0:CATCH`). | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps missing `sccache`/`mold` strictly elastic (`+1:CLEAR`) so builds only enter `0:AWAIT` calmly.  | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Evaluates `OMNI_SCCACHE_ACTIVE` + mold availability into `OMNI_TOOLCHAIN_ACCEL_MODE`.                | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Caller Source Seam, Build Type & Accelerator Mode ]------------------------------------------------- | || [O.4.1] SEAM    ||
# || | - - [ Group O.4.1.a: Source Root & Elastic Accelerator Posture ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
set(OMNI_TOOLCHAIN_CALLER_SOURCE_DIR "${CMAKE_CURRENT_SOURCE_DIR}")                                                   # | || [O.4] SRC_ROOT  ||
if(NOT CMAKE_CONFIGURATION_TYPES AND NOT CMAKE_BUILD_TYPE)                                                            # | || [O.4] CHK_BTYP  ||
    set(CMAKE_BUILD_TYPE "Debug" CACHE STRING "Default single-config build type" FORCE)                               # | || [O.4] DEF_DBG   ||
endif()                                                                                                               # | || [O.4] END_BTYP  ||
if(OMNI_SCCACHE_ACTIVE AND (OMNI_HAS_C_LD_MOLD OR OMNI_HAS_CXX_LD_MOLD))                                              # | || [O.4] ACC_IF    ||
    set(OMNI_TOOLCHAIN_ACCEL_MODE "IDEAL:sccache+mold")                                                               # | || [O.4] ACC_BOTH  ||
elseif(OMNI_SCCACHE_ACTIVE)                                                                                           # | || [O.4] ACC_SC    ||
    set(OMNI_TOOLCHAIN_ACCEL_MODE "ELASTIC:sccache_only")                                                             # | || [O.4] ACC_SCV   ||
elseif(OMNI_HAS_C_LD_MOLD OR OMNI_HAS_CXX_LD_MOLD)                                                                    # | || [O.4] ACC_MLD   ||
    set(OMNI_TOOLCHAIN_ACCEL_MODE "ELASTIC:mold_only")                                                                # | || [O.4] ACC_MLDV  ||
else()                                                                                                                # | || [O.4] ACC_MIN   ||
    set(OMNI_TOOLCHAIN_ACCEL_MODE "MIN:no_accel")                                                                     # | || [O.4] ACC_MINV  ||
endif()                                                                                                               # | || [O.4] ACC_END   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - - + || [O.5] Z=-1 BOX  ||
# ||   : For Everyday Builders: Prepares shared compiler protections, compile DB JSON, and T4 status tokens once when   : || [O.5] HUMAN     ||
# ||   :   any Track root `CMakeLists.txt` loads `include(toolchain)`.                                                  : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Guards `sccache` and `mold` probes against `ENABLED_LANGUAGES` and locks          : || [O.5] INTERMED  ||
# ||   :   `OMNI_BASE_STRICT_FLAGS` + `OMNI_T4_*` lattice tokens before Floors 1..7 depend on them.                     : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Establishes Floor 0 (`rank=0`) global guards, strict `-Werror` sets,     : || [O.5] ENGINE    ||
# ||   :   T4 axiom strings, and language-checked linker probes in V-Space ahead of Body function definitions.          : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.6] Z=-1 BOX  ||
# ||   : @intake_posture class=cmake_opening.module | deps=0 | floor=0 | rank=0 | zero_python=true | no_fetch=true      : || [O.6] POSTURE   ||
# ||   : @intake_posture+ wx_safe=true | t4_axioms=locked | audience=tri | schema_tier=standard                         : || [O.6] POSTURE+  ||
# ||   : @intake_posture+ subsections=4 | groups=5                                                                      : || [O.6] POSTURE++ ||
# ||   : Zero-orphan intake verified; yielding baton from Block 2 Opening cleanly into Block 3 Body.                    : || [O.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Floor 0 Strict Flags, Reducer & Std Binder | [Z:+1] BODY    || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Chart | [B.1] Strict Flags + T4 Reducer | [B.2] Guarded Std Binder | [B.3] Dual WHY          || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Floor 0 Cog Map (class=cmake_body.module | B.1..B.2 -> B.3) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
# || | B.0 Internal Flow (Y-Space):                                                                                     | || [B.0] FLOW      ||
# || |   [O.6] -> [B.1] Flags + omnicode_t4_reduce() -> [B.2] bind_std + verify_baton + bind_ld -> [B.3]                | || [B.0] PIPELINE  ||
# || | - [B.1] [Square] Flags & Reducer    : Composes strict flags (`B.1.1`) and 4-state `omnicode_t4_reduce` (`B.1.2`).| || [B.0] ITEM_1    ||
# || | - [B.2] <Triangle> Binders & Baton  : `bind_polyglot_std` (B.2.1), `verify_ready_baton` (B.2.2), `bind_ld` (2.3).| || [B.0] ITEM_2    ||
# || | - [B.3] {Circle} Dual WHY           : Everyday + Architect contract locking `exported_cogs=4` & `t4_rails` seam. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] Strict Warning Flag Sets & Shared T4 Reducer | Z=0 FLAGS_REDUCE ]------------------------------+ || [B.1] FLAG_RED  ||
# || | DOC: WHAT - Builds `OMNI_STRICT_*` flag lists & defines `omnicode_t4_reduce(s1 s2 s3 s4 out_v out_val out_snd)`. | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Shared reducer avoids duplicating Airlock `NULL > -1 > 0 > +1` synthesis across Floors 0..7.         | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Defines compiler flag lists in `B.1.1` and validates+reduces 4 section states in `B.1.2`.            | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Strict Polyglot Flag Lists (C + CXX + ASM, Exceptions & RTTI Off) ]--------------------------------- | || [B.1.1] FLAGS   ||
# || | - - [ Group B.1.1.a: Host Compiler Strict Warning & Dialect Flags ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
if(MSVC)                                                                                                              # | || [B.1.1] MSVC_IF ||
    set(OMNI_STRICT_WARNING_FLAGS ${OMNI_BASE_STRICT_FLAGS})                                                          # | || [B.1.1] MSVC_W  ||
    set(OMNI_STRICT_C_FLAGS "")                                                                                       # | || [B.1.1] MSVC_C  ||
    set(OMNI_STRICT_CXX_FLAGS /EHs-c- /GR-)                                                                           # | || [B.1.1] MSVC_X  ||
else()                                                                                                                # | || [B.1.1] UNX_EL  ||
    set(OMNI_STRICT_WARNING_FLAGS                                                                                     # | || [B.1.1] UNX_W_B ||
        ${OMNI_BASE_STRICT_FLAGS} -Wshadow -Wconversion -Wsign-conversion -Wundef)                                    # | || [B.1.1] UNX_W_E ||
    set(OMNI_STRICT_C_FLAGS -Wstrict-prototypes -fno-common)                                                          # | || [B.1.1] UNX_C   ||
    set(OMNI_STRICT_CXX_FLAGS -fno-exceptions -fno-rtti)                                                              # | || [B.1.1] UNX_X   ||
endif()                                                                                                               # | || [B.1.1] END_FLG ||
# || | ---[ B.1.2: Authoritative 4-State Lattice Reducer (`omnicode_t4_reduce`) ]-------------------------------------- | || [B.1.2] REDUCE  ||
# || | - - [ Group B.1.2.a: Quad-Section T4 Dominance Reduction ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.2.a   ||
function(omnicode_t4_reduce sec1 sec2 sec3 sec4 out_verdict out_validity out_soundness)                               # | || [B.1.2] FN_RED  ||
    set(_all_secs "${sec1}" "${sec2}" "${sec3}" "${sec4}")                                                            # | || [B.1.2] LST_SEC ||
    foreach(_sec_tok IN LISTS _all_secs)                                                                              # | || [B.1.2] LP_DOM  ||
        if(NOT _sec_tok MATCHES "^(\\+1:CLEAR|0:CATCH|-1:THROW|NULL:TRIPWIRE)$")                                      # | || [B.1.2] CHK_DOM ||
            set("${out_verdict}" "NULL:HALT" PARENT_SCOPE)                                                            # | || [B.1.2] DOM_V   ||
            set("${out_validity}" "INVALID" PARENT_SCOPE)                                                             # | || [B.1.2] DOM_VAL ||
            set("${out_soundness}" "CONFUSED" PARENT_SCOPE)                                                           # | || [B.1.2] DOM_SND ||
            return()                                                                                                  # | || [B.1.2] DOM_RET ||
        endif()                                                                                                       # | || [B.1.2] END_DOM ||
    endforeach()                                                                                                      # | || [B.1.2] END_LP  ||
    if("NULL:TRIPWIRE" IN_LIST _all_secs)                                                                             # | || [B.1.2] LAT_NL  ||
        set("${out_verdict}" "NULL:HALT" PARENT_SCOPE)                                                                # | || [B.1.2] NL_V    ||
        set("${out_validity}" "INVALID" PARENT_SCOPE)                                                                 # | || [B.1.2] NL_VAL  ||
        set("${out_soundness}" "CONFUSED" PARENT_SCOPE)                                                               # | || [B.1.2] NL_SND  ||
    elseif("-1:THROW" IN_LIST _all_secs)                                                                              # | || [B.1.2] LAT_N1  ||
        set("${out_verdict}" "-1:ROLLBACK" PARENT_SCOPE)                                                              # | || [B.1.2] N1_V    ||
        set("${out_validity}" "INVALID" PARENT_SCOPE)                                                                 # | || [B.1.2] N1_VAL  ||
        set("${out_soundness}" "UNSOUND" PARENT_SCOPE)                                                                # | || [B.1.2] N1_SND  ||
    elseif("0:CATCH" IN_LIST _all_secs)                                                                               # | || [B.1.2] LAT_0   ||
        set("${out_verdict}" "0:AWAIT" PARENT_SCOPE)                                                                  # | || [B.1.2] Z_V     ||
        set("${out_validity}" "VALID" PARENT_SCOPE)                                                                   # | || [B.1.2] Z_VAL   ||
        set("${out_soundness}" "UNSOUND" PARENT_SCOPE)                                                                # | || [B.1.2] Z_SND   ||
    else()                                                                                                            # | || [B.1.2] LAT_P1  ||
        set("${out_verdict}" "+1:PROCEED" PARENT_SCOPE)                                                               # | || [B.1.2] P1_V    ||
        set("${out_validity}" "VALID" PARENT_SCOPE)                                                                   # | || [B.1.2] P1_VAL  ||
        set("${out_soundness}" "SOUND" PARENT_SCOPE)                                                                  # | || [B.1.2] P1_SND  ||
    endif()                                                                                                           # | || [B.1.2] END_LAT ||
endfunction()                                                                                                         # | || [B.1.2] END_RED ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: <Triangle> Domain-Guarded Std, Baton & Linker-Script Binders (4-State) | Z=0 BINDER_COG ]---------------+ || [B.2] BINDER    ||
# || | DOC: WHAT - Locks C/CXX/ASM/NASM stds (`B.2.1`), verifies batons (`B.2.2`), & binds linker scripts (`B.2.3`).    | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Eliminates copy-pasted baton regex checks across Floors 1..9 & guards dialects/LD via `TRIPWIRE`.    | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Checks `lang_kind`/std/`TARGET` (`B.2.1`), `ready` (`B.2.2`), & `ld.bfd -T` + `LINK_DEPENDS` (2.3).  | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Guarded Language Dialect & Linker Binder (`omnicode_bind_polyglot_std`) ]--------------------------- | || [B.2.1] FN_BND  ||
# || | - - [ Group B.2.1.a: Domain-Guarded Standard, Flags & Fast Linker ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
function(omnicode_bind_polyglot_std target_name lang_kind std_ver)                                                    # | || [B.2.1] SIG_BND ||
    if(NOT lang_kind MATCHES "^(C|CXX|ASM|ASM_NASM)$")                                                                # | || [B.2.1] CHK_LNG ||
        set(OMNI_TOOLCHAIN_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                      # | || [B.2.1] TRP_LNG ||
        set(OMNI_TOOLCHAIN_LAST_DAR "B.2.1:invalid_lang:${lang_kind}" PARENT_SCOPE)                                   # | || [B.2.1] DAR_LNG ||
        return()                                                                                                      # | || [B.2.1] RET_LNG ||
    endif()                                                                                                           # | || [B.2.1] END_LNG ||
    if(lang_kind STREQUAL "CXX")                                                                                      # | || [B.2.1] IF_CXX  ||
        if(NOT std_ver MATCHES "^(11|14|17|20|23)$")                                                                  # | || [B.2.1] CHK_XST ||
            set(OMNI_TOOLCHAIN_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                       # | || [B.2.1] THW_XST ||
            set(OMNI_TOOLCHAIN_LAST_DAR "B.2.1:invalid_std:CXX:${std_ver}" PARENT_SCOPE)                              # | || [B.2.1] DAR_XST ||
            return()                                                                                                  # | || [B.2.1] RET_XST ||
        endif()                                                                                                       # | || [B.2.1] END_XST ||
        set(std_prop CXX_STANDARD)                                                                                    # | || [B.2.1] PROP_X1 ||
        set(req_prop CXX_STANDARD_REQUIRED)                                                                           # | || [B.2.1] PROP_X2 ||
        set(ext_prop CXX_EXTENSIONS)                                                                                  # | || [B.2.1] PROP_X3 ||
    else()                                                                                                            # | || [B.2.1] EL_CASM ||
        if(NOT std_ver MATCHES "^(99|11|17|23)$")                                                                     # | || [B.2.1] CHK_CST ||
            set(OMNI_TOOLCHAIN_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                       # | || [B.2.1] THW_CST ||
            set(OMNI_TOOLCHAIN_LAST_DAR "B.2.1:invalid_std:${lang_kind}:${std_ver}" PARENT_SCOPE)                     # | || [B.2.1] DAR_CST ||
            return()                                                                                                  # | || [B.2.1] RET_CST ||
        endif()                                                                                                       # | || [B.2.1] END_CST ||
        set(std_prop C_STANDARD)                                                                                      # | || [B.2.1] PROP_C1 ||
        set(req_prop C_STANDARD_REQUIRED)                                                                             # | || [B.2.1] PROP_C2 ||
        set(ext_prop C_EXTENSIONS)                                                                                    # | || [B.2.1] PROP_C3 ||
    endif()                                                                                                           # | || [B.2.1] END_DIF ||
    if(NOT TARGET "${target_name}")                                                                                   # | || [B.2.1] CHK_TGT ||
        set(OMNI_TOOLCHAIN_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                      # | || [B.2.1] TRP_TGT ||
        set(OMNI_TOOLCHAIN_LAST_DAR "B.2.1:missing_target:${target_name}" PARENT_SCOPE)                               # | || [B.2.1] DAR_TGT ||
        return()                                                                                                      # | || [B.2.1] RET_TGT ||
    endif()                                                                                                           # | || [B.2.1] END_TGT ||
    set_target_properties("${target_name}" PROPERTIES                                                                 # | || [B.2.1] PROPS_A ||
        "${std_prop}" "${std_ver}" "${req_prop}" ON "${ext_prop}" OFF)                                                # | || [B.2.1] PROPS_B ||
    if(lang_kind STREQUAL "ASM" OR lang_kind STREQUAL "ASM_NASM")                                                     # | || [B.2.1] OPT_ASM ||
        target_compile_options("${target_name}" PRIVATE                                                               # | || [B.2.1] CMP_AB  ||
            $<$<COMPILE_LANGUAGE:C>:${OMNI_STRICT_WARNING_FLAGS} ${OMNI_STRICT_C_FLAGS}>)                             # | || [B.2.1] CMP_AE  ||
    elseif(lang_kind STREQUAL "CXX")                                                                                  # | || [B.2.1] OPT_CXX ||
        target_compile_options("${target_name}" PRIVATE                                                               # | || [B.2.1] CMP_XB  ||
            ${OMNI_STRICT_WARNING_FLAGS} ${OMNI_STRICT_CXX_FLAGS})                                                    # | || [B.2.1] CMP_XE  ||
    else()                                                                                                            # | || [B.2.1] OPT_C   ||
        target_compile_options("${target_name}" PRIVATE                                                               # | || [B.2.1] CMP_CB  ||
            ${OMNI_STRICT_WARNING_FLAGS} ${OMNI_STRICT_C_FLAGS})                                                      # | || [B.2.1] CMP_CE  ||
    endif()                                                                                                           # | || [B.2.1] END_OPT ||
    get_target_property(_omni_custom_ld "${target_name}" OMNI_CUSTOM_LINKER_SCRIPT)                                   # | || [B.2.1] GET_LD  ||
    if(OMNI_USE_FAST_LINKER AND NOT _omni_custom_ld)                                                                  # | || [B.2.1] LNK_IF  ||
        if(lang_kind STREQUAL "CXX" AND OMNI_HAS_CXX_LD_MOLD)                                                         # | || [B.2.1] LNK_X   ||
            target_link_options("${target_name}" PRIVATE -fuse-ld=mold)                                               # | || [B.2.1] MOLD_X  ||
        elseif(NOT lang_kind STREQUAL "CXX" AND OMNI_HAS_C_LD_MOLD)                                                   # | || [B.2.1] LNK_C   ||
            target_link_options("${target_name}" PRIVATE -fuse-ld=mold)                                               # | || [B.2.1] MOLD_C  ||
        endif()                                                                                                       # | || [B.2.1] END_LNK ||
    endif()                                                                                                           # | || [B.2.1] END_MIF ||
    set(OMNI_TOOLCHAIN_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                               # | || [B.2.1] CLR_BND ||
    set(OMNI_TOOLCHAIN_LAST_DAR "" PARENT_SCOPE)                                                                      # | || [B.2.1] DAR_CLR ||
endfunction()                                                                                                         # | || [B.2.1] END_FN  ||
# || | ---[ B.2.2: Shared Upstream Readiness Baton Verifier (`omnicode_verify_ready_baton`) ]-------------------------- | || [B.2.2] FN_BTN  ||
# || | - - [ Group B.2.2.a: Upstream Ready Flag & Closing-State Gate ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.2.a   ||
function(omnicode_verify_ready_baton ready_val state_val out_ok_var)                                                  # | || [B.2.2] SIG_BTN ||
    if(NOT out_ok_var)                                                                                                # | || [B.2.2] CHK_OUT ||
        set(OMNI_TOOLCHAIN_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                      # | || [B.2.2] TRP_OUT ||
        set(OMNI_TOOLCHAIN_LAST_DAR "B.2.2:empty_out_ok_var" PARENT_SCOPE)                                            # | || [B.2.2] DAR_OUT ||
        return()                                                                                                      # | || [B.2.2] RET_OUT ||
    endif()                                                                                                           # | || [B.2.2] END_OUT ||
    if(ready_val AND state_val MATCHES "^(\\+1:PROCEED|0:AWAIT)$")                                                    # | || [B.2.2] CHK_OK  ||
        set("${out_ok_var}" TRUE PARENT_SCOPE)                                                                        # | || [B.2.2] SET_T   ||
        set(OMNI_TOOLCHAIN_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                           # | || [B.2.2] CLR_OK  ||
    else()                                                                                                            # | || [B.2.2] EL_NO   ||
        set("${out_ok_var}" FALSE PARENT_SCOPE)                                                                       # | || [B.2.2] SET_F   ||
        set(OMNI_TOOLCHAIN_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                           # | || [B.2.2] THW_NO  ||
    endif()                                                                                                           # | || [B.2.2] END_OK  ||
endfunction()                                                                                                         # | || [B.2.2] END_BTN ||
# || | ---[ B.2.3: Guarded GNU ld.bfd Linker-Script Binder (`omnicode_bind_linker_script`) ]--------------------------- | || [B.2.3] FN_LD   ||
# || | - - [ Group B.2.3.a: Domain-Guarded Custom Linker-Script Attachment ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.3.a   ||
function(omnicode_bind_linker_script target_name ld_script_abs)                                                       # | || [B.2.3] SIG_LD  ||
    if(NOT TARGET "${target_name}")                                                                                   # | || [B.2.3] CHK_TGT ||
        set(OMNI_TOOLCHAIN_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                      # | || [B.2.3] TRP_TGT ||
        set(OMNI_TOOLCHAIN_LAST_DAR "B.2.3:missing_target:${target_name}" PARENT_SCOPE)                               # | || [B.2.3] DAR_TGT ||
        return()                                                                                                      # | || [B.2.3] RET_TGT ||
    endif()                                                                                                           # | || [B.2.3] END_TGT ||
    if(NOT ld_script_abs OR NOT EXISTS "${ld_script_abs}")                                                            # | || [B.2.3] CHK_SCR ||
        set(OMNI_TOOLCHAIN_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                           # | || [B.2.3] THW_SCR ||
        set(OMNI_TOOLCHAIN_LAST_DAR "B.2.3:missing_ld_script:${ld_script_abs}" PARENT_SCOPE)                          # | || [B.2.3] DAR_SCR ||
        return()                                                                                                      # | || [B.2.3] RET_SCR ||
    endif()                                                                                                           # | || [B.2.3] END_SCR ||
    set_target_properties("${target_name}" PROPERTIES OMNI_CUSTOM_LINKER_SCRIPT TRUE)                                 # | || [B.2.3] SET_LDP ||
    if(NOT WIN32 AND NOT APPLE)                                                                                       # | || [B.2.3] IF_ELF  ||
        target_link_options("${target_name}" PRIVATE                                                                  # | || [B.2.3] LNK_OPT ||
            "-fuse-ld=bfd" "-Wl,-T,${ld_script_abs}" "-Wl,-z,noexecstack")                                            # | || [B.2.3] LNK_BFD ||
        set_property(TARGET "${target_name}" APPEND PROPERTY LINK_DEPENDS "${ld_script_abs}")                         # | || [B.2.3] LNK_DEP ||
    endif()                                                                                                           # | || [B.2.3] END_ELF ||
    set(OMNI_TOOLCHAIN_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                               # | || [B.2.3] CLR_LD  ||
    set(OMNI_TOOLCHAIN_LAST_DAR "" PARENT_SCOPE)                                                                      # | || [B.2.3] DAR_CLR ||
endfunction()                                                                                                         # | || [B.2.3] END_LD  ||
set(OMNI_TOOLCHAIN_BODY_T4 "+1:CLEAR")                                                                                # | || [B.2.3] BDY_ST  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [B.3] Z=-1 BOX  ||
# ||   : For Everyday Builders: Applies strict warnings, C/C++/ASM/NASM standards, and safe linker scripts via shared   : || [B.3] HUMAN     ||
# ||   :   Floor 0 binders instead of copy-pasting compiler or linker flags into every Track.                           : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Centralizes `OMNI_STRICT_*` flags, `omnicode_t4_reduce`, `bind_polyglot_std`,     : || [B.3] INTERMED  ||
# ||   :   `verify_ready_baton` & `bind_linker_script` (`ld.bfd` + `LINK_DEPENDS`) across Floors 1..9 cleanly.          : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Keeps Floor 0 compiler flags, shared 4-state `omnicode_t4_reduce()`,     : || [B.3] ENGINE    ||
# ||   :   `omnicode_bind_polyglot_std()` (`ASM_NASM` safe) & `omnicode_bind_linker_script()` pure inside Y-Space.      : || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_body.module | archetype=operational | exported_cogs=4 | strict_flags=true           : || [B.3] CONTRACT  ||
# ||   : @body_contract+ t4_rails=3 | cxx_rtti_off=true | cxx_exceptions_off=true | no_leak=true                        : || [B.3] CONTRACT+ ||
# ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                                 : || [B.3] CONTR_2   ||
# ||   : Floor 0 strict warning cogs, reducer, dialect & linker binders sealed; yielding baton to Block 4 Airlock.      : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 0 Airlock 4x4 Proof  | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Floor 0 Toolchain Proof Bench (class=cmake_audit.module | A.0 -> A.1..A.6 | AUDIT->CLOSE) ]--+ || [A.0] QA_INDEX  ||
# || | - [A.1] [VERIFY]     : Verifies `OMNI_BASE_STRICT_FLAGS`, warning flags >= 2, T4 axioms & firewall bounds.       | || [A.0] ITEM_1    ||
# || | - [A.2] [VALIDATE]   : Live adversarial probes on `omnicode_bind_polyglot_std` & `omnicode_t4_reduce` domain.    | || [A.0] ITEM_2    ||
# || | - [A.3] [ASSERT]     : Counts exported Floor 0 cogs (`4/4`) via live `COMMAND` inspection loop.                  | || [A.0] ITEM_3    ||
# || | - [A.4] [EMERGE]     : Verifies 1-layer-up `ENABLED_LANGUAGES` alignment & elastic accelerator posture.          | || [A.0] ITEM_4    ||
# || | - [A.5] [PROOF]      : Synthesizes `SEC1..SEC4` via `omnicode_t4_reduce` -> `OMNI_CMAKE_TOOLCHAIN_T4_VERDICT`.   | || [A.0] ITEM_5    ||
# || | - [A.6] [WHY]        : Everyday + Verifier contract sealing Audit Airlock cleanly ahead of Block 5 Closing.      | || [A.0] ITEM_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [VERIFY] Section 1 - Always Pass (Floor 0 Warning Wall & Firewall Bounds) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
# || | DOC: WHAT - Validates warning wall variables, T4 axioms, and zero-Python / zero-Fetch intake invariants.         | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Stops downstream Audit checks cleanly if Floor 0 foundation constants were altered or unset.         | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Evaluates non-aborting Airlock `_tc_sec1` with DAR localization ahead of `A.2..A.5`.                 | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Strict Warning Wall, T4 Axiom & Firewall Calipers ]------------------------------------------------- | || [A.1.1] WALL_CK ||
# || | - - [ Group A.1.1.a: Signal Registers & Baseline Flag Checks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
set(_tc_sec1 "+1:CLEAR")                                                                                              # | || [A.1.1] S1_INIT ||
set(_tc_sec2 "+1:CLEAR")                                                                                              # | || [A.1] S2_INIT   ||
set(_tc_sec3 "+1:CLEAR")                                                                                              # | || [A.1] S3_INIT   ||
set(_tc_sec4 "+1:CLEAR")                                                                                              # | || [A.1] S4_INIT   ||
set(_tc_dar_sec "")                                                                                                   # | || [A.1] DS_INIT   ||
set(_tc_dar_target "")                                                                                                # | || [A.1] DT_INIT   ||
set(_tc_dar_restore "")                                                                                               # | || [A.1] DR_INIT   ||
set(_tc_fault_msg "")                                                                                                 # | || [A.1] MSG_INIT  ||
list(LENGTH OMNI_STRICT_WARNING_FLAGS _tc_wcnt)                                                                       # | || [A.1] W_LEN     ||
if(NOT OMNI_BASE_STRICT_FLAGS OR NOT OMNI_STRICT_WARNING_FLAGS OR _tc_wcnt LESS 2)                                    # | || [A.1] CHK_FLG   ||
    set(_tc_sec1 "-1:THROW")                                                                                          # | || [A.1] S1_FLG    ||
    set(_tc_dar_sec "A.1")                                                                                            # | || [A.1] DS_FLG    ||
    set(_tc_dar_target "strict_flags")                                                                                # | || [A.1] DT_FLG    ||
    set(_tc_dar_restore "restore O.3 and B.1.1 flag lists")                                                           # | || [A.1] DR_FLG    ||
    set(_tc_fault_msg "Toolchain Verify failed: strict warning wall unset or <2 flags")                               # | || [A.1] MSG_FLG   ||
elseif(OMNI_TOOLCHAIN_PYTHON_ALLOWED OR OMNI_TOOLCHAIN_ALLOW_FETCH OR NOT OMNI_T4_PROCEED)                            # | || [A.1] CHK_FWL   ||
    set(_tc_sec1 "-1:THROW")                                                                                          # | || [A.1] S1_FWL    ||
    set(_tc_dar_sec "A.1")                                                                                            # | || [A.1] DS_FWL    ||
    set(_tc_dar_target "firewall_axioms")                                                                             # | || [A.1] DT_FWL    ||
    set(_tc_dar_restore "lock zero-Python/zero-Fetch and T4 axioms")                                                  # | || [A.1] DR_FWL    ||
    set(_tc_fault_msg "Toolchain Verify failed: firewall or T4 axiom invariant violated")                             # | || [A.1] MSG_FWL   ||
endif()                                                                                                               # | || [A.1] END_S1    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live Adversarial Binder & Reducer Probes) | Z=0 NEVER_FAIL ]---------+ || [A.2] VALIDATE  ||
# || | DOC: WHAT - Checks `CMAKE_C_COMPILER_ID` and executes 8 live negative domain probes against Body helpers.        | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Domain guards that silently accept bogus dialects/targets violate T4 `NULL:TRIPWIRE` soundness.      | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Calls `omnicode_bind_polyglot_std` & `omnicode_t4_reduce` with malformed inputs and asserts rejects. | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Compiler ID & Live Adversarial Binder/Reducer Probes ]---------------------------------------------- | || [A.2.1] ADV_RUN ||
# || | - - [ Group A.2.1.a: Compiler Guard & 8 Negative Domain Probes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
if(_tc_sec1 STREQUAL "+1:CLEAR" OR _tc_sec1 STREQUAL "0:CATCH")                                                       # | || [A.2.1] GATE_S1 ||
    if(NOT CMAKE_C_COMPILER_ID)                                                                                       # | || [A.2] CHK_CC    ||
        set(_tc_sec2 "-1:THROW")                                                                                      # | || [A.2] S2_CC     ||
        set(_tc_dar_sec "A.2")                                                                                        # | || [A.2] DS_CC     ||
        set(_tc_dar_target "c_compiler")                                                                              # | || [A.2] DT_CC     ||
        set(_tc_dar_restore "verify active C toolchain")                                                              # | || [A.2] DR_CC     ||
        set(_tc_fault_msg "Toolchain Validation failed: CMAKE_C_COMPILER_ID missing")                                 # | || [A.2] MSG_CC    ||
    elseif(COMMAND omnicode_bind_polyglot_std AND COMMAND omnicode_t4_reduce)                                         # | || [A.2] ADV_DO    ||
        omnicode_bind_polyglot_std("_omni_tc_absent" "BOGUS_LANG" "11")                                               # | || [A.2] ADV_1     ||
        if(NOT OMNI_TOOLCHAIN_LAST_T4 STREQUAL "NULL:TRIPWIRE")                                                       # | || [A.2] ADV_1C    ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2] ADV_1F    ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2] DS_A1     ||
            set(_tc_dar_target "binder_lang_guard")                                                                   # | || [A.2] DT_A1     ||
            set(_tc_dar_restore "enforce B.2.1 lang_kind tripwire")                                                   # | || [A.2] DR_A1     ||
            set(_tc_fault_msg "Adversarial BOGUS_LANG probe did not return NULL:TRIPWIRE")                            # | || [A.2] MSG_A1    ||
        endif()                                                                                                       # | || [A.2] END_A1    ||
        omnicode_bind_polyglot_std("_omni_tc_absent" "C" "999")                                                       # | || [A.2] ADV_2     ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_TOOLCHAIN_LAST_T4 STREQUAL "-1:THROW")                           # | || [A.2] ADV_2C    ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2] ADV_2F    ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2] DS_A2     ||
            set(_tc_dar_target "binder_std_guard")                                                                    # | || [A.2] DT_A2     ||
            set(_tc_dar_restore "enforce B.2.1 C std domain check")                                                   # | || [A.2] DR_A2     ||
            set(_tc_fault_msg "Adversarial std=999 probe did not return -1:THROW")                                    # | || [A.2] MSG_A2    ||
        endif()                                                                                                       # | || [A.2] END_A2    ||
        omnicode_bind_polyglot_std("_omni_tc_absent" "CXX" "98")                                                      # | || [A.2.1] ADV_2X  ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_TOOLCHAIN_LAST_T4 STREQUAL "-1:THROW")                           # | || [A.2.1] ADV_2XC ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_2XF ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A2X  ||
            set(_tc_dar_target "binder_cxx_std_guard")                                                                # | || [A.2.1] DT_A2X  ||
            set(_tc_dar_restore "enforce B.2.1 CXX 11..23 std check")                                                 # | || [A.2.1] DR_A2X  ||
            set(_tc_fault_msg "Adversarial CXX std=98 probe did not return -1:THROW")                                 # | || [A.2.1] MSG_A2X ||
        endif()                                                                                                       # | || [A.2.1] END_A2X ||
        omnicode_bind_polyglot_std("_omni_tc_absent" "C" "11")                                                        # | || [A.2] ADV_3     ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_TOOLCHAIN_LAST_T4 STREQUAL "NULL:TRIPWIRE")                      # | || [A.2] ADV_3C    ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2] ADV_3F    ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2] DS_A3     ||
            set(_tc_dar_target "binder_target_guard")                                                                 # | || [A.2] DT_A3     ||
            set(_tc_dar_restore "enforce B.2.1 missing_target tripwire")                                              # | || [A.2] DR_A3     ||
            set(_tc_fault_msg "Adversarial absent target probe did not return NULL:TRIPWIRE")                         # | || [A.2] MSG_A3    ||
        endif()                                                                                                       # | || [A.2] END_A3    ||
        omnicode_t4_reduce("0:CATCH" "+1:CLEAR" "+1:CLEAR" "+1:CLEAR" _tc_pv _tc_pva _tc_psn)                         # | || [A.2] ADV_4     ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND NOT _tc_pv STREQUAL "0:AWAIT")                                            # | || [A.2] ADV_4C    ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2] ADV_4F    ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2] DS_A4     ||
            set(_tc_dar_target "t4_reducer")                                                                          # | || [A.2] DT_A4     ||
            set(_tc_dar_restore "restore B.1.2 0:CATCH -> 0:AWAIT mapping")                                           # | || [A.2] DR_A4     ||
            set(_tc_fault_msg "Adversarial reducer 0:CATCH probe did not return 0:AWAIT")                             # | || [A.2] MSG_A4    ||
        endif()                                                                                                       # | || [A.2] END_A4    ||
        omnicode_t4_reduce("-1:THROW" "+1:CLEAR" "+1:CLEAR" "+1:CLEAR" _tc_rv _tc_rva _tc_rsn)                        # | || [A.2.1] ADV_4B  ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND (NOT _tc_rv STREQUAL "-1:ROLLBACK"                                        # | || [A.2.1] ADV_4B1 ||
            OR NOT _tc_rva STREQUAL "INVALID" OR NOT _tc_rsn STREQUAL "UNSOUND"))                                     # | || [A.2.1] ADV_4B2 ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_4BF ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A4B  ||
            set(_tc_dar_target "t4_reducer_throw")                                                                    # | || [A.2.1] DT_A4B  ||
            set(_tc_dar_restore "restore B.1.2 -1:THROW -> -1:ROLLBACK mapping")                                      # | || [A.2.1] DR_A4B  ||
            set(_tc_fault_msg "Adversarial reducer -1:THROW probe did not return -1:ROLLBACK")                        # | || [A.2.1] MG_A4B  ||
        endif()                                                                                                       # | || [A.2.1] END_A4B ||
        omnicode_t4_reduce("NULL:TRIPWIRE" "-1:THROW" "0:CATCH" "+1:CLEAR" _tc_nv _tc_nva _tc_nsn)                    # | || [A.2.1] ADV_4C  ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND (NOT _tc_nv STREQUAL "NULL:HALT"                                          # | || [A.2.1] ADV_4C1 ||
            OR NOT _tc_nva STREQUAL "INVALID" OR NOT _tc_nsn STREQUAL "CONFUSED"))                                    # | || [A.2.1] ADV_4C2 ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_4CF ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A4C  ||
            set(_tc_dar_target "t4_reducer_null")                                                                     # | || [A.2.1] DT_A4C  ||
            set(_tc_dar_restore "restore B.1.2 NULL:TRIPWIRE -> NULL:HALT dominance")                                 # | || [A.2.1] DR_A4C  ||
            set(_tc_fault_msg "Adversarial reducer NULL:TRIPWIRE probe did not return NULL:HALT")                     # | || [A.2.1] MG_A4C  ||
        endif()                                                                                                       # | || [A.2.1] END_A4C ||
        omnicode_t4_reduce("BOGUS_TOKEN" "+1:CLEAR" "+1:CLEAR" "+1:CLEAR" _tc_bv _tc_bva _tc_bsn)                     # | || [A.2.1] ADV_4D  ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND (NOT _tc_bv STREQUAL "NULL:HALT"                                          # | || [A.2.1] ADV_4D1 ||
            OR NOT _tc_bva STREQUAL "INVALID" OR NOT _tc_bsn STREQUAL "CONFUSED"))                                    # | || [A.2.1] ADV_4D2 ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_4DF ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A4D  ||
            set(_tc_dar_target "t4_reducer_corrupt")                                                                  # | || [A.2.1] DT_A4D  ||
            set(_tc_dar_restore "restore B.1.2 corrupt-token NULL:HALT domain gate")                                  # | || [A.2.1] DR_A4D  ||
            set(_tc_fault_msg "Adversarial reducer corrupt-token probe did not return NULL:HALT")                     # | || [A.2.1] MG_A4D  ||
        endif()                                                                                                       # | || [A.2.1] END_A4D ||
        omnicode_verify_ready_baton(TRUE "+1:PROCEED" _tc_btn_ok)                                                     # | || [A.2.1] ADV_5A  ||
        omnicode_verify_ready_baton(TRUE "-1:ROLLBACK" _tc_btn_bad)                                                   # | || [A.2.1] ADV_5B  ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND (NOT _tc_btn_ok OR _tc_btn_bad))                                          # | || [A.2.1] ADV_5C  ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_5F  ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A5   ||
            set(_tc_dar_target "baton_verifier")                                                                      # | || [A.2.1] DT_A5   ||
            set(_tc_dar_restore "restore B.2.2 omnicode_verify_ready_baton guard")                                    # | || [A.2.1] DR_A5   ||
            set(_tc_fault_msg "Adversarial baton verifier probe failed")                                              # | || [A.2.1] MSG_A5  ||
        endif()                                                                                                       # | || [A.2.1] END_A5  ||
        omnicode_bind_linker_script("_omni_tc_absent" "__missing__.ld")                                               # | || [A.2.1] ADV_6   ||
        if(_tc_sec2 STREQUAL "+1:CLEAR" AND NOT OMNI_TOOLCHAIN_LAST_T4 STREQUAL "NULL:TRIPWIRE")                      # | || [A.2.1] ADV_6C  ||
            set(_tc_sec2 "-1:THROW")                                                                                  # | || [A.2.1] ADV_6F  ||
            set(_tc_dar_sec "A.2")                                                                                    # | || [A.2.1] DS_A6   ||
            set(_tc_dar_target "ld_binder_guard")                                                                     # | || [A.2.1] DT_A6   ||
            set(_tc_dar_restore "restore B.2.3 omnicode_bind_linker_script tripwire")                                 # | || [A.2.1] DR_A6   ||
            set(_tc_fault_msg                                                                                         # | || [A.2.1] MSG_A6A ||
                "Adversarial ld binder absent-target probe escaped NULL:TRIPWIRE")                                    # | || [A.2.1] MSG_A6B ||
        endif()                                                                                                       # | || [A.2.1] END_A6  ||
        set(OMNI_TOOLCHAIN_LAST_T4 "+1:CLEAR")                                                                        # | || [A.2] CLR_PRB   ||
        set(OMNI_TOOLCHAIN_LAST_DAR "")                                                                               # | || [A.2] CLR_DAR   ||
    endif()                                                                                                           # | || [A.2] END_CC    ||
endif()                                                                                                               # | || [A.2] END_S2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Exported Floor 0 Cog Parity) | Z=0 ASSERTIONS ]-------------------+ || [A.3] ASSERT    ||
# || | DOC: WHAT - Verifies all 4 exported Floor 0 cogs (`t4_reduce`, `bind_std`, `verify_baton`, `bind_linker_script`).| || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Downstream Floors 1..9 invoke all 4 helpers unconditionally once `OMNI_CMAKE_TOOLCHAIN_READY` clears.| || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Loops over canonical cog names counting live `COMMAND` symbols against `OMNI_TOOLCHAIN_EXPECTED`.    | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Exported Floor 0 Command Count Loop (EQUAL 4 Cogs) ]------------------------------------------- | || [A.3.1] LIVE_R  ||
# || | - - [ Group A.3.1.a: Dynamic Exported-Cog Verification Loop ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
set(OMNI_TOOLCHAIN_EXPECTED_COGS 4)                                                                                   # | || [A.3.1] EXP_N   ||
set(_tc_observed_cogs 0)                                                                                              # | || [A.3] OBS_0     ||
foreach(_tc_fn IN ITEMS omnicode_t4_reduce omnicode_bind_polyglot_std                                                 # | || [A.3] LP_FNA    ||
    omnicode_verify_ready_baton omnicode_bind_linker_script)                                                          # | || [A.3] LP_FNB    ||
    if(COMMAND "${_tc_fn}")                                                                                           # | || [A.3] IF_FN     ||
        math(EXPR _tc_observed_cogs "${_tc_observed_cogs} + 1")                                                       # | || [A.3] INC_FN    ||
    endif()                                                                                                           # | || [A.3] END_IF    ||
endforeach()                                                                                                          # | || [A.3] END_LP    ||
if(NOT _tc_observed_cogs EQUAL OMNI_TOOLCHAIN_EXPECTED_COGS)                                                          # | || [A.3] CHK_FN    ||
    set(_tc_sec3 "-1:THROW")                                                                                          # | || [A.3] S3_FN     ||
    if(NOT _tc_dar_sec)                                                                                               # | || [A.3] DAR_G3    ||
        set(_tc_dar_sec "A.3")                                                                                        # | || [A.3] DS_FN     ||
        set(_tc_dar_target "exported_cogs")                                                                           # | || [A.3] DT_FN     ||
        set(_tc_dar_restore "restore B.1.2 and B.2.1..B.2.3 toolchain functions")                                     # | || [A.3] DR_FN     ||
        set(_tc_fault_msg                                                                                             # | || [A.3] MSG_FN1   ||
            "Toolchain cogs=${_tc_observed_cogs}/${OMNI_TOOLCHAIN_EXPECTED_COGS}")                                    # | || [A.3] MSG_FN2   ||
    endif()                                                                                                           # | || [A.3] END_D3    ||
endif()                                                                                                               # | || [A.3] END_S3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]--------------------------+ || [A.4] EMERGE    ||
# || | DOC: WHAT - Verifies `ENABLED_LANGUAGES` contains `C` cleanly while keeping optional accelerators elastic.       | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Ensures upstream caller activated `C` dialect via `project(...)` without forcing host `sccache`.     | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Checks `"C" IN_LIST _omni_tc_langs`, logs `DAR_MAP 1..4` recovery coordinates for Block 5 walk.      | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Enabled-Languages Check & Four-Signal Quad ]------------------------------------------- | || [A.4.1] SIG_MAP ||
# || | - - [ Group A.4.1.a: Parent C-Language Activation Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
if(NOT "C" IN_LIST _omni_tc_langs)                                                                                    # | || [A.4.1] CHK_CLN ||
    set(_tc_sec4 "-1:THROW")                                                                                          # | || [A.4.1] S4_CLNG ||
    if(NOT _tc_dar_sec)                                                                                               # | || [A.4.1] DAR_G4  ||
        set(_tc_dar_sec "A.4")                                                                                        # | || [A.4.1] DS_CLNG ||
        set(_tc_dar_target "enabled_languages")                                                                       # | || [A.4.1] DT_CLNG ||
        set(_tc_dar_restore "ensure parent project() enables C language")                                             # | || [A.4.1] DR_CLNG ||
        set(_tc_fault_msg "Parent project did not enable C language before toolchain include")                        # | || [A.4.1] MSG_CLN ||
    endif()                                                                                                           # | || [A.4.1] END_D4  ||
endif()                                                                                                               # | || [A.4.1] END_S4  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------- | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Floor 0 Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 -> target=strict_flags | fix=restore O.3/B.1.1 flags and T4 axioms in Block 2/3               | || [A.4.2] DAR_1   ||
# || | DAR_MAP 2: sec=A.2 -> target=binder_guards | fix=repair B.2.1 domain guards or B.1.2 reducer lattice             | || [A.4.2] DAR_2   ||
# || | DAR_MAP 3: sec=A.3 -> target=exported_cogs | fix=sync B.1.2 + B.2.1..B.2.3 function exports (`4/4`)              | || [A.4.2] DAR_3   ||
# || | DAR_MAP 4: sec=A.4 -> target=enabled_languages | fix=ensure parent root calls project(... C ...) first           | || [A.4.2] DAR_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-------------+ || [A.5] PROOF     ||
# || | DOC: WHAT - Synthesizes `A.1..A.4` into `OMNI_CMAKE_TOOLCHAIN_VALIDITY`, `_SOUNDNESS` & `_T4_VERDICT`.           | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Hands Block 5 one deterministic Proof Sheet instead of aborting blindly inside Block 4.              | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Calls `omnicode_t4_reduce` (or local fallback) and exports DAR strings cleanly into Block 5.         | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Live T4 Proof Sheet Reduction & DAR Export ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Floor 0 T4 Synthesis & DAR Exports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
if(COMMAND omnicode_t4_reduce)                                                                                        # | || [A.5] IF_RED    ||
    omnicode_t4_reduce(                                                                                               # | || [A.5] CALL_RED  ||
        "${_tc_sec1}" "${_tc_sec2}" "${_tc_sec3}" "${_tc_sec4}"                                                       # | || [A.5] ARG_RED   ||
        OMNI_CMAKE_TOOLCHAIN_T4_VERDICT OMNI_CMAKE_TOOLCHAIN_VALIDITY OMNI_CMAKE_TOOLCHAIN_SOUNDNESS                  # | || [A.5] OUT_RED   ||
    )                                                                                                                 # | || [A.5] END_CRED  ||
else()                                                                                                                # | || [A.5] EL_RED    ||
    set(OMNI_CMAKE_TOOLCHAIN_VALIDITY "INVALID")                                                                      # | || [A.5] FB_VAL    ||
    set(OMNI_CMAKE_TOOLCHAIN_SOUNDNESS "CONFUSED")                                                                    # | || [A.5] FB_SND    ||
    set(OMNI_CMAKE_TOOLCHAIN_T4_VERDICT "NULL:HALT")                                                                  # | || [A.5] FB_VRD    ||
endif()                                                                                                               # | || [A.5] END_SYN   ||
set(OMNI_CMAKE_TOOLCHAIN_DAR_SEC "${_tc_dar_sec}")                                                                    # | || [A.5] EXP_DS    ||
set(OMNI_CMAKE_TOOLCHAIN_DAR_TARGET "${_tc_dar_target}")                                                              # | || [A.5] EXP_DT    ||
set(OMNI_CMAKE_TOOLCHAIN_DAR_RESTORE "${_tc_dar_restore}")                                                            # | || [A.5] EXP_DR    ||
set(OMNI_CMAKE_TOOLCHAIN_FAULT_MSG "${_tc_fault_msg}")                                                                # | || [A.5] EXP_MSG   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [A.6] WHY       ||
# ||   : For Everyday Builders: Tests compiler flags, T4 rules, and target binders with invalid inputs before any test  : || [A.6] HUMAN     ||
# ||   :   or build target compiles, while letting optional tools like `sccache` stay absent gracefully.                : || [A.6] HUMAN+    ||
# ||   : For Intermediate Developers: Exercises 9 live adversarial calls against `bind_polyglot_std`, `t4_reduce`,      : || [A.6] INTERMED  ||
# ||   :   `verify_ready_baton` & `bind_linker_script`, verifying `4/4` exported `COMMAND` symbols before baton pass.   : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-aborting Floor 0 Airlock proving adversarial `NULL:TRIPWIRE`/`-1`    : || [A.6] ENGINE    ||
# ||   :   Body rejection, 4/4 cog presence, and `C` language intake before handing verdict + DAR to Block 5 Closing.   : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=cmake_audit.module | floor=0 | rank=0 | verify=true | validate=true | t4_tripwires=true  : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ four_sections=true | never_fail_asserted=true | airlock_only=true | no_leak=true              : || [A.6] CONTR_2   ||
# ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=6                                : || [A.6] CONTR_3   ||
# ||   : Floor 0 Airlock Proof Sheet locked; handing verdict baton cleanly across Audit --> Closing seam.               : || [A.6] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | FLOOR 0 | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | C.1 Baton Router | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Witness+Key        || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=cmake_closing.module | floor=0 | PLAY..WITNESS) | Z=0 T4 PORT ]--------------------+ || [C.0] INDEX     ||
# || | - [C.1] [PLAY]     : Live 4-way T4 baton router + Triple-Rail reverse walk (`Closing <-- Audit <-- Body`).       | || [C.0] ITEM_1    ||
# || | - [C.2] [PROJECT]  : 4 safe-stop exit positions (`[C.2.1] POS_1..POS_4`) aligned with Triple-Rail T4 policy.     | || [C.0] ITEM_2    ||
# || | - [C.3] [RECORD]   : Floor 0 Proof Card + root cleanup delegation boundary.                                      | || [C.0] ITEM_3    ||
# || | - [C.4] [COMMIT]   : `@closing_contract` commit gate locking `pass_on` / `rest` / `refused`.                     | || [C.0] ITEM_4    ||
# || | - [C.5] [WITNESS]  : Dual-Audience WHY, 4 witness clauses & 3rd Scripture key (`1 Chronicles 2:36`).             | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [PLAY] [EXEC] Live 4-Way Floor 0 Baton Router & Triple-Rail Airlock | Z=0 EXEC ]------------------------+ || [C.1] EXEC      ||
# || | DOC: WHAT - Routes Block 4 `OMNI_CMAKE_TOOLCHAIN_T4_VERDICT` across `+1`, `0`, `-1`, `NULL` Closing branches.    | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Exports `OMNI_CMAKE_TOOLCHAIN_READY` only when Floor 0 clears (`+1:PROCEED` or calm `0:AWAIT`).      | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Executes `if/elseif` 4-way router with Triple-Rail reverse walk + DAR output on failure.             | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Parent Baton Export & Live 4-Way Verdict Switch ]--------------------------------------------------- | || [C.1.1] BATON   ||
# || | - - [ Group C.1.1.a: Quad-State Floor 0 Baton Router ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
if(OMNI_CMAKE_TOOLCHAIN_T4_VERDICT STREQUAL "+1:PROCEED")                                                             # | || [C.1.1] SW_P1   ||
    set(OMNI_CMAKE_TOOLCHAIN_COMMIT_MODE "pass_on")                                                                   # | || [C.1.1] CMT_P1  ||
    set(OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE "+1:PROCEED")                                                              # | || [C.1.1] ST_P1   ||
    set(OMNI_CMAKE_TOOLCHAIN_READY TRUE)                                                                              # | || [C.1.1] RDY_P1  ||
    set(OMNI_CMAKE_TOOLCHAIN_STATUS "FLOOR0_TOOLCHAIN_SEALED")                                                        # | || [C.1.1] STAT_P1 ||
    message(STATUS                                                                                                    # | || [C.1.1] LOG_P1A ||
        "[omni-cmake:toolchain] +1:PROCEED cc=${CMAKE_C_COMPILER_ID} "                                                # | || [C.1.1] LOG_P1B ||
        "accel=${OMNI_TOOLCHAIN_ACCEL_MODE}")                                                                         # | || [C.1.1] LOG_P1C ||
elseif(OMNI_CMAKE_TOOLCHAIN_T4_VERDICT STREQUAL "0:AWAIT")                                                            # | || [C.1.1] SW_0    ||
    set(OMNI_CMAKE_TOOLCHAIN_COMMIT_MODE "rest")                                                                      # | || [C.1.1] CMT_0   ||
    set(OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE "0:AWAIT")                                                                 # | || [C.1.1] ST_0    ||
    set(OMNI_CMAKE_TOOLCHAIN_READY TRUE)                                                                              # | || [C.1.1] RDY_0   ||
    set(OMNI_CMAKE_TOOLCHAIN_STATUS "FLOOR0_TOOLCHAIN_AWAIT")                                                         # | || [C.1.1] STAT_0  ||
    message(STATUS "[omni-cmake:toolchain] 0:AWAIT -> Floor 0 standing by calmly")                                    # | || [C.1.1] LOG_0   ||
elseif(OMNI_CMAKE_TOOLCHAIN_T4_VERDICT STREQUAL "-1:ROLLBACK")                                                        # | || [C.1.1] SW_N1   ||
    set(OMNI_CMAKE_TOOLCHAIN_COMMIT_MODE "refused")                                                                   # | || [C.1.1] CMT_N1  ||
    set(OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE "-1:ROLLBACK")                                                             # | || [C.1.1] ST_N1   ||
    set(OMNI_CMAKE_TOOLCHAIN_READY FALSE)                                                                             # | || [C.1.1] RDY_N1  ||
    set(OMNI_CMAKE_TOOLCHAIN_STATUS "FLOOR0_TOOLCHAIN_ROLLBACK")                                                      # | || [C.1.1] STAT_N1 ||
    message(FATAL_ERROR                                                                                               # | || [C.1.1] HLT_N1A ||
        "[omni-cmake:toolchain] ROLLBACK Closing<--Audit(${OMNI_CMAKE_TOOLCHAIN_DAR_SEC}"                             # | || [C.1.1] HLT_N1B ||
        ":${OMNI_CMAKE_TOOLCHAIN_DAR_TARGET})<--Body(${OMNI_TOOLCHAIN_BODY_T4}) "                                     # | || [C.1.1] HLT_N1C ||
        "msg=${OMNI_CMAKE_TOOLCHAIN_FAULT_MSG} fix=${OMNI_CMAKE_TOOLCHAIN_DAR_RESTORE}")                              # | || [C.1.1] HLT_N1D ||
else()                                                                                                                # | || [C.1.1] SW_NL   ||
    set(OMNI_CMAKE_TOOLCHAIN_COMMIT_MODE "refused")                                                                   # | || [C.1.1] CMT_NL  ||
    set(OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE "NULL:HALT")                                                               # | || [C.1.1] ST_NL   ||
    set(OMNI_CMAKE_TOOLCHAIN_READY FALSE)                                                                             # | || [C.1.1] RDY_NL  ||
    set(OMNI_CMAKE_TOOLCHAIN_STATUS "FLOOR0_TOOLCHAIN_HALT")                                                          # | || [C.1.1] STAT_NL ||
    message(FATAL_ERROR "[omni-cmake:toolchain] HALT<--Audit(${OMNI_CMAKE_TOOLCHAIN_T4_VERDICT})"                     # | || [C.1.1] HLT_NL  ||
        "<--Body(${OMNI_TOOLCHAIN_BODY_T4}): ${OMNI_CMAKE_TOOLCHAIN_FAULT_MSG}")                                      # | || [C.1.1] HLT_NLB ||
endif()                                                                                                               # | || [C.1.1] END_SW  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Triple-Rail Diagnostics | Z=0 PROJECT ]-----------------------------------+ || [C.2] PROJECT   ||
# || | DOC: WHAT - Maps Block 4 proof onto 4 safe-stop toolchain exits & Triple-Rail (`Closing<--Audit<--Body`) policy. | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Distinguishes elastic accelerator absence (`MIN` stays `+1:PROCEED`) from real unproved `0:AWAIT`.   | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Publishes `OMNI_TOOLCHAIN_T4_*` variables bound 1:1 to `Closing <-- Audit <-- Body` reverse walk.    | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Toolchain Exit Positions (OMNI_TOOLCHAIN_T4_*) ]---------------------------------- | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Quad-State Toolchain Exit Labels ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
set(OMNI_TOOLCHAIN_T4_PROCEED "+1:PROCEED -> strict flags, T4 reducer & guarded binder clear")                        # | || [C.2.1] POS_1   ||
set(OMNI_TOOLCHAIN_T4_AWAIT "0:AWAIT -> Floor 0 calm standby without mutating downstream Floors")                     # | || [C.2.1] POS_2   ||
set(OMNI_TOOLCHAIN_T4_ROLLBACK "-1:ROLLBACK -> Closing<--Audit<--Body catches flag or cog skew")                      # | || [C.2.1] POS_3   ||
set(OMNI_TOOLCHAIN_T4_HALT "NULL:HALT -> Single->0:AWAIT; Double/Triple HALT locks parent build")                     # | || [C.2.1] POS_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [RECORD] Proof Card & Toolchain Lifecycle Boundary | Z=0 RECORD ]---------------------------------------+ || [C.3] RECORD    ||
# || | DOC: WHAT - Binds Block 3 cogs + `A.5` Proof Sheet into one Proof Card & forbids parent cache/dir deletion.      | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Floor 0 helpers stateless-pure: root `CMakeLists.txt` owns clean targets, never modules.       | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records Proof Card metadata & delegates build-tree cleanup strictly to root orchestrator targets.    | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Toolchain Proof Card Record & Parent Delegation ]--------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Card & Stateless Clean Rule ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=FLOOR0_TOOLCHAIN_SEALED       | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | owner=parent `CMakeLists.txt` orchestrator   | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Toolchain module never invokes file removal; cleanup stays scoped to root Ninja build targets.     | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
# ||   : Commit Law: Exports baton ONLY on pass_on (+1:PROCEED) or settled rest (0:AWAIT); halts -1/NULL back to B1.    : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=cmake_closing.module | floor=0 | rank=0 | role=floor0_toolchain | t4_state=+1:PROCEED  : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_positions=4 | triple_rail=true | proof_bound=true | commit_mode=pass_on                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ witness_states=4 | third_key=true | no_leak=true | audience=tri | schema_tier=standard      : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ subsections=3 | groups=3                                                                    : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
# ||   : For Everyday Builders: Confirms live 4-way routing, 4 safe-stop outcomes, Proof Card & 1 Chronicles 2:36 key.  : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Publishes `OMNI_CMAKE_TOOLCHAIN_READY` & `_CLOSING_STATE` to Floors 1..7 cleanly  : || [C.5] INTERMED  ||
# ||   :   and logs exact accelerator mode (`sccache`/`mold`/`MIN`) without ever mutating source files.                 : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `cmake_closing.module` C.1 `[EXEC]` router, Triple-Rail walk & T4. : || [C.5] ENGINE    ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; releasing Floor 0 toolchain baton cleanly.       : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Floor 0 sits quietly ready on standby when parent rests.                    : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Triple-Rail reverse walk pinpoints flag, guard or cog fault into DAR_MAP.   : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Leaked project(), file(REMOVE), or bogus domain locks module inclusion.     : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key 1 Chronicles 2:36 (open:WEB) [C42.138[0+-0-]]                                             : || [C.5] 3RD_KEY   ||
# ||   :   "Attai became the father of Nathan, and Nathan became the father of Zabad,"                                  : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
