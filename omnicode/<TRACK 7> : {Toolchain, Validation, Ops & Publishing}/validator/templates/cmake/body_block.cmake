# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class A Orchestrator 5-Floor Wiring           | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Floors 0..1 (B.1.1) | [B.2] Floor 2 + Body T4 (B.2.1) | [B.3] WHY & Contract     || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Orchestrator Include DAG (class=cmake_orchestrator | B.1..B.K-1 -> B.K) | Z=0 MAP ]----+ || [B.0] ORG CHART ||
# || | - [class]  cmake_orchestrator : Floor 4 root wiring shared Floors 0..1 & Track Floor 2 (Floor 3 probe in Audit). | || [B.0] HOST_CLS  ||
# || | - [B.1] [Square]   Shared Floors 0..1   : Includes Floor 0 `toolchain` & Floor 1 `probe_factory` (`B.1.1`).      | || [B.0] ITEM_1    ||
# || | - [B.2] <Triangle> Track Floor 2 + Gate : Includes Floor 2 `track_N/headers` & computes `BODY_T4` (`B.2.1`).     | || [B.0] ITEM_2    ||
# || | - [B.3] {Circle}   Dual WHY & Contract  : Exports `OMNI_TEMPLATE_BODY_T4` cleanly across Body --> Audit seam.    | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [Square] Workspace Shared CMake House (Floors 0 & 1) | Z=0 SHARED_HOUSE ]-------------------------------+ || [B.1] SHARED    ||
# || | DOC: WHAT - Loads Floor 0 (`toolchain`) and Floor 1 (`probe_factory`) cleanly in strict monotonic rank order.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Separating Floor 0 axioms from Floor 1 factory keeps shared repo modules clean of Track specifics.   | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Calls `include(...)` sequentially via Block 2 `CMAKE_MODULE_PATH` (`B.1.1`: rank 0 -> rank 1 < 4).   | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Shared Toolchain (Floor 0) & Probe Factory (Floor 1) Includes ]------------------------------------- | || [B.1.1] FL0_INC ||
include(toolchain)                                                                                                    # | || [B.1.1] INC_TC  ||
include(probe_factory)                                                                                                # | || [B.1.1] INC_PF  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: <Triangle> Track Interface Leaf (Floor 2) & Body 3rd-Rail Signal | Z=0 TRACK_HOUSE ]--------------------+ || [B.2] TRACK_MOD ||
# || | DOC: WHAT - Loads Floor 2 `track_N/headers` & reduces Floors 0..2 readiness into `OMNI_TEMPLATE_BODY_T4`.        | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Exposes live Body 3rd-Rail state (`+1:CLEAR` / `0:CATCH` / `-1:THROW`) ahead of Floor 3 Audit mount. | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Includes `track_N/headers` (`B.2.1`) and checks all 3 lower-floor ready batons without `CTest` calls.| || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Floor 2 Header Interface Binding & Lower-Floor Body Gate ]------------------------------------------ | || [B.2.1] FL2_INC ||
include(track_N/headers)                                                                                              # | || [B.2.1] INC_HDR ||
set(OMNI_TEMPLATE_BODY_T4 "+1:CLEAR")                                                                                 # | || [B.2.1] BDY_INIT||
if(NOT OMNI_CMAKE_TOOLCHAIN_READY OR NOT OMNI_CMAKE_PROBE_FACTORY_READY                                               # | || [B.2.1] CHK_BTNA||
    OR NOT OMNI_TRACKN_HEADERS_READY)                                                                                 # | || [B.2.1] CHK_BTNB||
    set(OMNI_TEMPLATE_BODY_T4 "-1:THROW")                                                                             # | || [B.2.1] BDY_THW ||
elseif(OMNI_CMAKE_PROBE_FACTORY_CLOSING_STATE STREQUAL "0:AWAIT")                                                     # | || [B.2.1] CHK_AWT ||
    set(OMNI_TEMPLATE_BODY_T4 "0:CATCH")                                                                              # | || [B.2.1] BDY_CAT ||
endif()                                                                                                               # | || [B.2.1] END_BDY ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
# ||   : For Everyday Builders: Turns the root `CMakeLists.txt` into a clean wiring board calling Floors 0..2 in order, : || [B.3] HUMAN     ||
# ||   :   leaving Floor 3 probe matrices cleanly inside Block 4.                                                       : || [B.3] HUMAN+    ||
# ||   : For Systems Programmers & Architects: Keeps Class A `cmake_orchestrator` (Floor 4) Y-Space declarative over    : || [B.3] ENGINE    ||
# ||   :   Floors 0..2 with live `OMNI_TEMPLATE_BODY_T4` 3rd-Rail synthesis, zero inline functions, zero `BUILD_TESTING`: || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_orchestrator | archetype=facade_umbrella | subsystems=2 | zero_deps=true            : || [B.3] CONTRACT  ||
# ||   : @body_contract+ no_leak=true                                                                                   : || [B.3] CONTRACT+ ||
# ||   : Floor 4 orchestrator Floor 0..2 wiring sealed inside 143+1 cols; yielding cleanly to Block 4 verification.     : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
