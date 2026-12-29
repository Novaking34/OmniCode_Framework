# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class A Orchestrator 5-Floor Wiring           | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Floors 0..1 (B.1.1) | [B.2] Floor 2 + Body T4 (B.2.1) | [B.3] WHY & Contract     || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Orchestrator Include DAG (class=cmake_body.orchestrator | B.1..B.K-1 -> B.K) | Z=0 ]---+ || [MIN/REQ] B.0   ||
# || | - [class]  cmake_body.orchestrator : Root wiring shared Floors 0..2 & Track Floor 3 (probe matrices in Block 4). | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Shared Floors 0..2   : Includes `toolchain`, `probe_factory`, `registry_reader`. | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Track Floor + Batons : Includes Track headers & verifies earned `(Ladder, Rung)`.| || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud WHY & Seal   : Exports `OMNI_TEMPLATE_BODY_T4` across Body --> Audit.    | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Workspace Shared CMake House (Floors 0..2) | Z=0 SHARED_HOUSE ]----------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Loads Floor 0 (`toolchain`) and Floor 1 (`probe_factory`) cleanly in strict monotonic rank order.    | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Separating Floor 0 axioms from Floor 1 factory keeps shared repo modules clean of Track specifics.   | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Calls `include(...)` sequentially via Block 2 `CMAKE_MODULE_PATH` (`B.1.1`: rank 0 -> rank 1 < 4).   | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Shared Toolchain (Floor 0) & Probe Factory (Floor 1) Includes ]------------------------------------- | || [B.1.1] FL0_INC ||
# || | - - [ Group B.1.1.a: Monotonic Shared Floor Includes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
include(toolchain)                                                                                                    # | || [B.1.1] INC_TC  ||
include(probe_factory)                                                                                                # | || [B.1.1] INC_PF  ||
include(registry_reader)                                                                                              # | || [B.1.1] INC_RR  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Track Interface Leaf & Earned Baton Gate | Z=0 TRACK_HOUSE ]---------------------------+ || [STD] B.2 TRACK ||
# || | DOC: WHAT - Loads Floor 2 `track_N/headers` & reduces Floors 0..2 readiness into `OMNI_TEMPLATE_BODY_T4`.        | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Exposes live Body 3rd-Rail state (`+1:CLEAR` / `0:CATCH` / `-1:THROW`) ahead of Floor 3 Audit mount. | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Includes `track_N/headers` (`B.2.1`) and checks all 3 lower-floor ready batons without `CTest` calls.| || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Floor 2 Header Interface Binding & Lower-Floor Body Gate ]------------------------------------------ | || [B.2.1] FL2_INC ||
# || | - - [ Group B.2.1.a: Track Leaf Mount & Body 3rd-Rail Reduction ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
# DOC: Floor 2 Track leaf mount & lower-floor baton gate reducing into OMNI_TEMPLATE_BODY_T4.                         # | || [B.2.1] DOC_BD1 ||
#   Outputs: OMNI_TEMPLATE_BODY_T4 (+1:CLEAR, 0:CATCH, or -1:THROW).                                                  # | || [B.2.1] DOC_BD2 ||
#   Invariants: Checks earned *_READY batons in O(1) without re-running lower-floor audits.                           # | || [B.2.1] DOC_BD3 ||
#   DAR: [E-LANG-0502 | Rollback] on missing lower-floor baton; [W-LANG-0503] on 0:CATCH.                             # | || [B.2.1] DOC_BD4 ||
include(track_N/headers)                                                                                              # | || [B.2.1] INC_HDR ||
set(OMNI_TEMPLATE_BODY_T4 "+1:CLEAR")                                                                                 # | || [B.2.1] BDY_INIT||
if(NOT OMNI_CMAKE_TOOLCHAIN_READY OR NOT OMNI_CMAKE_PROBE_FACTORY_READY                                               # | || [B.2.1] CHK_BTNA||
    OR NOT OMNI_TRACKN_HEADERS_READY)                                                                                 # | || [B.2.1] CHK_BTNB||
    set(OMNI_TEMPLATE_BODY_T4 "-1:THROW")                                                                             # | || [B.2.1] BDY_THW ||
elseif(OMNI_CMAKE_PROBE_FACTORY_CLOSING_STATE STREQUAL "0:AWAIT")                                                     # | || [B.2.1] CHK_AWT ||
    set(OMNI_TEMPLATE_BODY_T4 "0:CATCH")                                                                              # | || [B.2.1] BDY_CAT ||
endif()                                                                                                               # | || [B.2.1] END_BDY ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Turns the root `CMakeLists.txt` into a clean wiring board calling shared and Track      : || [B.3] HUMAN     ||
# ||   :   floors in monotonic order, leaving test probe matrices cleanly inside Block 4.                               : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Checks earned `*_READY` batons across included floors instead of re-running lower : || [B.3] INTERMED  ||
# ||   :   floor audits, then hands `OMNI_TEMPLATE_BODY_T4` directly to Block 4's Proof Sheet & Block 5 Airlock.        : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Keeps `cmake_body.orchestrator` Y-Space declarative over lower floors    : || [B.3] ENGINE    ||
# ||   :   with live `OMNI_TEMPLATE_BODY_T4` 3rd-Rail synthesis, zero inline functions & zero `BUILD_TESTING` leakage.  : || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_body.orchestrator | archetype=facade_umbrella | subsystems=2 | zero_deps=true       : || [B.3] CONTRACT  ||
# ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=2 | groups=2           : || [B.3] CONTRACT+ ||
# ||   : Orchestrator lower-floor wiring sealed inside 143+1 cols; yielding cleanly to Block 4 verification bench.      : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
