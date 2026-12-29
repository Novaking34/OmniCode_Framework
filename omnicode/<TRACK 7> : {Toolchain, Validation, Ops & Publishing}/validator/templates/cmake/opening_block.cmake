# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class A CMake Orchestrator       | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Project | O.2 Firewall | O.3 CMake Root | O.4 Ninja/Slate | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A CMake Orchestrator Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [MIN/REQ] O.0   ||
# || | - [class]  cmake_opening.orchestrator : Root `CMakeLists.txt` owning `project()`, `CTest` & House `MODULE_PATH`. | || [O.0] HOST_CLS  ||
# || | - [ladder] 4-Level Schema: Block -> Section (O.x) -> Subsection (O.x.y) -> Group (- - [ Group O.x.y.a ]).        | || [O.0] HIERARCHY ||
# || | - [O.1]    [MIN/REQ] Project & CTest Floor : Pins `cmake_minimum_required`, `project` & single `include(CTest)`. | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Zero-Dep Firewall     : Bans FetchContent, Python & warnings (`-Werror` / `/WX`) at t = 0.  | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Shared CMake House    : Colon-free `file(REAL_PATH ...)` resolution into `MODULE_PATH`.     | || [O.0] ITEM_3    ||
# || | - [O.4]    [OPT/EXT] Ninja & Slate Seam    : Pins `../target/cmake_trackN` out-of-source & `cmake.slate` twin.   | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.  | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Minimum CMake Floor, Project Identity & CTest Intake | Z=0 THRESHOLD ]------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Pins the minimum CMake tool version, project name, and built-in CTest runner (`CTest`) once.         | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Zero-orphan Block 2 folding ensures `project()` and `CTest` initialize in `O.1`; Floor 0 owns compDB.| || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Keep `cmake_minimum_required` + `project` strictly in `CMakeLists.txt`; modules never call `project`.| || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: CMake Minimum Floor, Project Declaration & CTest ]-------------------------------------------------- | || [O.1.1] PROJ    ||
# || | - - [ Group O.1.1.a: Minimum Version & Project Metadata ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
cmake_minimum_required(VERSION 3.20)                                                                                  # | || [O.1] CMAKE_MIN ||
project(                                                                                                              # | || [O.1] PROJ_BEG  ||
    omnicode_template                                                                                                 # | || [O.1] PROJ_NAME ||
    VERSION 0.2.0                                                                                                     # | || [O.1] VERSION   ||
    DESCRIPTION "OmniCode Option A CMake Orchestrator Build & CTest Reference"                                        # | || [O.1] DESC      ||
    LANGUAGES C                                                                                                       # | || [O.1] LANGS     ||
)                                                                                                                     # | || [O.1] PROJ_END  ||
# || | - - [ Group O.1.1.b: Single Built-In CTest Intake ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.b   ||
include(CTest)                                                                                                        # | || [O.1] CTEST     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Dep Offline, Zero-Python & Strict Warning Firewall | Z=0 FIREWALL ]--------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Bans network package fetchers, Python scripts, and non-strict warnings (`-Werror` / `/WX`) upfront.  | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Supply-chain downloads and sloppy warnings must fail closed at intake t = 0 rather than in Block 3.  | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Locks cache switches before Block 3 loads `OMNI_BASE_STRICT_FLAGS` (`-Wall -Wextra -Werror`).        | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline & Zero-Python Policy Locks ]---------------------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: No-Python & No-Fetch Booleans ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
# DOC: Offline & zero-Python policy pins enforced statically by omnicheck cmake.                                      # | || [O.2] DOC_WL1   ||
#   Invariants: OMNI_TEMPLATE_PYTHON_ALLOWED and ALLOW_FETCH remain strictly FALSE.                                   # | || [O.2] DOC_WL2   ||
#   DAR: [E-LANG-0502 | Tryte5 244/0xF4 Rollback] on FetchContent or Python leak.                                     # | || [O.2] DOC_WL3   ||
set(OMNI_TEMPLATE_PYTHON_ALLOWED FALSE)                                                                               # | || [O.2] NO_PYTHON ||
set(OMNI_TEMPLATE_ALLOW_FETCH FALSE)                                                                                  # | || [O.2] NO_FETCH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Shared CMake House Path Resolution (Colon-Safe Symlink Realpath) | Z=0 MODULE_PATH ]----------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Resolves the shared repo `cmake/` root cleanly even when Ninja runs via colon-free symlink aliases.  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - `${CMAKE_CURRENT_LIST_DIR}` symlinks need `file(REAL_PATH)` + `DIRECTORY` to resolve repo `cmake/`.  | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Resolves real parent directory and prepends `${OMNI_CMAKE_ROOT}` cleanly onto `CMAKE_MODULE_PATH`.   | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Colon-Safe Symlink Realpath & Module Path Prepend ]------------------------------------------------- | || [O.3.1] HOUSE   ||
# || | - - [ Group O.3.1.a: Realpath Resolution & Module Search ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
file(REAL_PATH "${CMAKE_CURRENT_LIST_DIR}" OMNI_ORCH_REAL_DIR)                                                        # | || [O.3] REAL_DIR  ||
get_filename_component(OMNI_WORKSPACE_ROOT "${OMNI_ORCH_REAL_DIR}" DIRECTORY)                                         # | || [O.3] WS_ROOT   ||
set(OMNI_CMAKE_ROOT "${OMNI_WORKSPACE_ROOT}/cmake")                                                                   # | || [O.3] CMAKE_DIR ||
list(PREPEND CMAKE_MODULE_PATH "${OMNI_CMAKE_ROOT}")                                                                  # | || [O.3] MOD_PATH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [OPT/EXT] Out-of-Source Ninja Staging & Companion cmake.slate Law | Z=0 SLATE ]-------------------------+ || [OPT/EXT] O.4   ||
# || | DOC: WHAT - Pins out-of-source Ninja staging path (`../target/<dir>`) and 1:1 `cmake.slate` companion tracking.  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Out-of-source Ninja builds dodge GNU Make `:` path errors while keeping source directories clean.    | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Invoked by `omni` via `target/.aliases/` symlinks (`cmake -G Ninja -S ... -B ../target/<dir>`).      | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Out-of-Source Ninja Staging & Companion Slate Pin ]------------------------------------------------- | || [O.4.1] STAGE   ||
# || | - - [ Group O.4.1.a: Staging Path & Companion Twin ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
set(OMNI_TEMPLATE_STAGING_DIR "../target/cmake_template")                                                             # | || [O.4] STAGE_DIR ||
set(OMNI_TEMPLATE_COMPANION_SLATE "cmake.slate")                                                                      # | || [O.4] SLATE_REF ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Sets minimum tools, offline safety locks, shared module folders, and staging paths      : || [O.5] HUMAN     ||
# ||   :   first so Block 3 reads like a clean wiring board calling specialized `.cmake` leaves.                        : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Separates [MIN/REQ] project/module-path setup from [OPT/EXT] staging metadata so  : || [O.5] INTERMED  ||
# ||   :   Track orchestrators inherit shared Floors cleanly via `file(REAL_PATH)` colon-free symlink aliases.          : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines `project()`, `CTest`, `-Werror` firewall, and colon-safe        : || [O.5] ENGINE    ||
# ||   :   `CMAKE_MODULE_PATH` inside Static Hemisphere X under `cmake_opening.orchestrator` ahead of Block 3 includes. : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=cmake_opening.orchestrator | wx_safe=true | zero_deps=true | strict_warnings=true        : || [O.6] PROMISE   ||
# ||   : @intake_posture+ python=false | read_only=true | width_ceiling=143 | record_bytes=144 | no_leak=true           : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=4 | groups=5                         : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Project floor, strict firewall, and shared module path ready for Block 3 includes.      : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
