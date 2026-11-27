# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, T4 GATE & 3RD KEY | AUDIT --> CLOSING           | [Z:+1] CLOSE            || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] T4 Positions | [C.3] Slate & Clean | [C.4] WHY | [C.5] 3rd Key       || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      ||                 ||
# || +---[ C.0: CLOSING INDEX & Configure Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]------------------------------------+ || [C.0] INDEX     ||
# || | - [C.1] [EXEC] Configure Port : Live `message(STATUS ...)` reporting generator, C compiler & staging coordinates.| || [C.0] ITEM_1    ||
# || | - [C.2] Quad-State T4 Switch  : Explicit `OMNI_TEMPLATE_T4_*` (+1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT).  | || [C.0] ITEM_2    ||
# || | - [C.3] Companion Slate Guard : Pairs `cmake.slate` 1:1 & needs out-of-source `cmake --build ... --target clean` | || [C.0] ITEM_3    ||
# || | - [C.4] Dual WHY & Contract   : Human + architect closing sign-off & `@closing_contract` zero-leak attestation.  | || [C.0] ITEM_4    ||
# || | - [C.5] Outward 3rd Key       : Derived Block 5 `@scripture_third_key` witness at SANCTUARY bottom (logical EOF).| || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ C.1: [EXEC] Live Audit-Gated Configure Output Port | Z=0 EXEC ]----------------------------------------------+ || [C.1] EXEC      ||
# ||   + - [ DOC: Post-Audit Configure Telemetry Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Everyday: Prints clear build summary status once Block 4 finishes registering and verifying all test targets.  : ||                 ||
# ||   : Systems : Executes configure-time `message(STATUS ...)` port strictly after Block 4 `EQUAL 2` parity holds.    : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
set(OMNI_TEMPLATE_CLOSING_STATE "+1:PROCEED")                                                                         # | || [C.1] STATE     ||
set(OMNI_TEMPLATE_COMPANION_SLATE "cmake.slate")                                                                      # | || [C.1] SLATE_REF ||
set(OMNI_TEMPLATE_STATUS "TEMPLATE_CMAKE_CLOSING_SEALED")                                                             # | || [C.1] STATUS    ||
message(STATUS                                                                                                        # | || [C.1] LOG_BEG   ||
    "[omni-tmpl] ${OMNI_TEMPLATE_CLOSING_STATE} gen=${CMAKE_GENERATOR} cc=${CMAKE_C_COMPILER_ID}"                     # | || [C.1] LOG_TXT   ||
)                                                                                                                     # | || [C.1] LOG_END   ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ C.2: Quad-State T4 Operational Switch Positions (OMNI_TEMPLATE_T4_*) | Z=0 T4 ]------------------------------+ || [C.2] T4_SWITCH ||
# ||   + - [ DOC: Explicit T4 Governance Variables ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Everyday: Exports all four build switch states so automation knows when a build passed, paused, or stopped.    : ||                 ||
# ||   : Systems : Publishes 4 `OMNI_TEMPLATE_T4_*` variables mapped 1:1 to Block 4 CTest parity and compiler checks.   : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
set(OMNI_TEMPLATE_T4_PROCEED "+1:PROCEED -> 2/2 CTest template probes + compiler checks clean")                       # | || [C.2] POS_1     ||
set(OMNI_TEMPLATE_T4_AWAIT "0:AWAIT -> BUILD_TESTING=OFF holds build tree cleanly on standby")                        # | || [C.2] POS_2     ||
set(OMNI_TEMPLATE_T4_ROLLBACK "-1:ROLLBACK -> probe count != 2 or -Werror warning stops configure")                   # | || [C.2] POS_3     ||
set(OMNI_TEMPLATE_T4_HALT "NULL:HALT -> destructive file(REMOVE) or dependency leak locks inspect")                   # | || [C.2] POS_4     ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ C.3: Companion cmake.slate & Non-Destructive Cleanup Boundary | Z=0 SLATE ]----------------------------------+ || [C.3] SLATE     ||
# ||   + - [ COMPANION: cmake.slate | OUT-OF-SOURCE STAGING | ZERO RM ] - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Companion Roster : `cmake.slate` mirrors this build graph as pure W^X <inert> data (`5/5 +1:STANDARD`).        : || [C.3] SLATE_L1  ||
# ||   : Clean Boundary   : Reset via `cmake --build <build_dir> --target clean` with zero source-tree file removal.    : || [C.3] NO_RM     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] WHY_SEAL  ||
# ||   : For Everyday Builders: Confirms configure output, prints all four switch outcomes, and keeps trees spotless.   : || [C.4] HUMAN     ||
# ||   : For Systems Programmers & Consumers: Hosts `C.1 [EXEC]`, exports 4 `T4` variables, and leaks zero Block 1..4.  : || [C.4] ENGINE    ||
# ||   : @closing_contract archetype=cmake_closing | t4_positions=4 | third_key=true | no_leak=true                     : || [C.4] CONTRACT  ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||                                                                                                                      ||                 ||
# ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - + || [C.5] THIRD_KEY ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] THIRD_REF ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] THIRD_TXT ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# +=======================================================================================================================+===================+
