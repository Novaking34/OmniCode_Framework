# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING            | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=cmake_closing.orchestrator | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 PORT ]--+ || [MIN/REQ] C.0   ||
# || | - [class]   cmake_closing.orchestrator : Root `CMakeLists.txt` closing Airlock (`STATUS`, 3-Rail, Card, 3rdKey). | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY] [EXEC] : Live 4-way T4 Airlock router on `OMNI_TEMPLATE_T4_VERDICT` + 3-Rail Walk.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT]     : Four `OMNI_TEMPLATE_T4_*` safe-stop exits + Double/Triple Rail policy.     | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]      : Proof Card binding Body + `A.5` Proof Sheet (`+1:PROCEED`) & `cmake.slate`.| || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]      : Commit Law gate (`pass_on` | `rest` | `refused`) & `@closing_contract`.    | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS]     : Tri-Audience `WHY`, 4 witness statements & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] [EXEC] Live 4-Way Orchestrator Airlock Router | Z=0 EXEC ]-----------------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Routes live Block 4 `OMNI_TEMPLATE_T4_VERDICT` across `+1:PROCEED`, `0:AWAIT`, `-1:ROLLBACK`, `NULL`.| || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Zero hardcoded `+1:PROCEED`: `BUILD_TESTING=OFF` settles calmly at `0:AWAIT` while faults walk DAR.  | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Evaluates `OMNI_TEMPLATE_T4_VERDICT`, sets `COMMIT_MODE`/`STATE`/`STATUS` & emits verified telemetry.| || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Live 4-State Decision Switch & Triple-Rail Reverse Walk ]------------------------------------------- | || [C.1.1] TELEM   ||
# || | - - [ Group C.1.1.a: Quad-State Airlock Dispatch Router ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
set(OMNI_TEMPLATE_COMPANION_SLATE "cmake.slate")                                                                      # | || [C.1.1] SLATE   ||
if(NOT DEFINED OMNI_TEMPLATE_BODY_T4)                                                                                 # | || [C.1.1] CHK_BDY ||
    set(OMNI_TEMPLATE_BODY_T4 "+1:CLEAR")                                                                             # | || [C.1.1] DEF_BDY ||
endif()                                                                                                               # | || [C.1.1] END_BDY ||
if(OMNI_TEMPLATE_T4_VERDICT STREQUAL "+1:PROCEED")                                                                    # | || [C.1.1] SW_P1   ||
    set(OMNI_TEMPLATE_COMMIT_MODE "pass_on")                                                                          # | || [C.1.1] CMT_P1  ||
    set(OMNI_TEMPLATE_CLOSING_STATE "+1:PROCEED")                                                                     # | || [C.1.1] STATE   ||
    set(OMNI_TEMPLATE_STATUS "TEMPLATE_CMAKE_ORCHESTRATOR_SEALED")                                                    # | || [C.1.1] STATUS  ||
    message(STATUS                                                                                                    # | || [C.1.1] LOG_B   ||
        "[omni-tmpl] ${OMNI_TEMPLATE_CLOSING_STATE} gen=${CMAKE_GENERATOR} "                                          # | || [C.1.1] LOG_T   ||
        "cc=${CMAKE_C_COMPILER_ID}"                                                                                   # | || [C.1.1] LOG_C   ||
    )                                                                                                                 # | || [C.1.1] LOG_E   ||
elseif(OMNI_TEMPLATE_T4_VERDICT STREQUAL "0:AWAIT")                                                                   # | || [C.1.1] SW_0    ||
    set(OMNI_TEMPLATE_COMMIT_MODE "rest")                                                                             # | || [C.1.1] CMT_0   ||
    set(OMNI_TEMPLATE_CLOSING_STATE "0:AWAIT")                                                                        # | || [C.1.1] ST_0    ||
    set(OMNI_TEMPLATE_STATUS "TEMPLATE_CMAKE_ORCHESTRATOR_AWAIT")                                                     # | || [C.1.1] STAT_0  ||
    message(STATUS "[omni-tmpl] 0:AWAIT gen=${CMAKE_GENERATOR} cc=${CMAKE_C_COMPILER_ID} probes=0")                   # | || [C.1.1] LOG_0   ||
elseif(OMNI_TEMPLATE_T4_VERDICT STREQUAL "-1:ROLLBACK")                                                               # | || [C.1.1] SW_N1   ||
    set(OMNI_TEMPLATE_COMMIT_MODE "refused")                                                                          # | || [C.1.1] CMT_N1  ||
    set(OMNI_TEMPLATE_CLOSING_STATE "-1:ROLLBACK")                                                                    # | || [C.1.1] ST_N1   ||
    set(OMNI_TEMPLATE_STATUS "TEMPLATE_CMAKE_ORCHESTRATOR_ROLLBACK")                                                  # | || [C.1.1] STAT_N1 ||
    message(FATAL_ERROR "[omni-tmpl] ROLLBACK Closing<--Audit(${OMNI_TEMPLATE_DAR_SEC}"                               # | || [C.1.1] HLT_N1  ||
        ":${OMNI_TEMPLATE_DAR_TARGET})<--Body(${OMNI_TEMPLATE_BODY_T4}) "                                             # | || [C.1.1] HLT_N1B ||
        "msg=${OMNI_TEMPLATE_FAULT_MSG}")                                                                             # | || [C.1.1] HLT_N1C ||
else()                                                                                                                # | || [C.1.1] SW_NL   ||
    set(OMNI_TEMPLATE_COMMIT_MODE "refused")                                                                          # | || [C.1.1] CMT_NL  ||
    set(OMNI_TEMPLATE_CLOSING_STATE "NULL:HALT")                                                                      # | || [C.1.1] ST_NL   ||
    set(OMNI_TEMPLATE_STATUS "TEMPLATE_CMAKE_ORCHESTRATOR_HALT")                                                      # | || [C.1.1] STAT_NL ||
    message(FATAL_ERROR "[omni-tmpl] HALT<--Audit(${OMNI_TEMPLATE_T4_VERDICT})"                                       # | || [C.1.1] HLT_NL  ||
        "<--Body(${OMNI_TEMPLATE_BODY_T4}): ${OMNI_TEMPLATE_FAULT_MSG}")                                              # | || [C.1.1] HLT_NLB ||
endif()                                                                                                               # | || [C.1.1] END_SW  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double-Rail Diagnostics | Z=0 PROJECT ]-----------------------------------+ || [C.2] PROJECT   ||
# || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 switch exits & bidirectional Double/Triple Rail policy.   | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Safe stopping comes first; Single HALT stays awake via 0:AWAIT while Double HALT locks autonomously. | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Publishes `OMNI_TEMPLATE_T4_*` variables mapped 1:1 to `Closing <-- Audit <-- Body` reverse walk.    | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions (OMNI_TEMPLATE_T4_*) ]--------------------------------------------- | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Quad-State Orchestrator Exit Labels ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: Safe-stop T4 orchestrator exit descriptions bound to Block 4 DAR_MAP coordinates.                              # | || [C.2.1] DOC_EX1 ||
#   Invariants: Single HALT recovers via 0:AWAIT; Double HALT locks configure closed.                                 # | || [C.2.1] DOC_EX2 ||
#   DAR: -1 -> [E-LANG-0501/0502 | Rollback]; NULL -> [E-LANG-0504 | Halt].                                           # | || [C.2.1] DOC_EX3 ||
set(OMNI_TEMPLATE_T4_PROCEED "+1:PROCEED -> 2/2 CTest probes & Audit --> Closing clear")                              # | || [C.2.1] POS_1   ||
set(OMNI_TEMPLATE_T4_AWAIT "0:AWAIT -> BUILD_TESTING=OFF holds build tree calmly on standby")                         # | || [C.2.1] POS_2   ||
set(OMNI_TEMPLATE_T4_ROLLBACK "-1:ROLLBACK -> Closing <-- Audit catches CTest/module drift")                          # | || [C.2.1] POS_3   ||
set(OMNI_TEMPLATE_T4_HALT "NULL:HALT -> Single HALT -> 0:AWAIT; Double/Triple HALT locks")                            # | || [C.2.1] POS_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [RECORD] Proof Card, Companion cmake.slate & Non-Destructive Clean Boundary | Z=0 RECORD ]--------------+ || [C.3] RECORD    ||
# || | DOC: WHAT - Formalizes Body + `A.5` Proof Sheet into one Proof Card & locks clean out-of-source reset guidance.  | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Binds closing status directly to Block 4 proof while keeping `file(REMOVE)` / `rm -rf` banned.       | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Pairs with passive `cmake.slate` & resets via `cmake --build <build_dir> --target clean` only.       | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Closing Proof Card Record & Companion Boundary ]---------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Binding & Out-of-Source Clean Rule ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=TEMPLATE_CMAKE_ORCHESTRATOR_SEALED    | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | companion=cmake.slate (W^X passive)          | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : `cmake --build <build_dir> --target clean` out-of-source only (zero source-tree file removal)      | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Commits ONLY when pass_on (+1:PROCEED) or settled at rest (0:AWAIT); refuses -1/NULL back to B1.   : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=cmake_closing.orchestrator | archetype=facade_umbrella | role=orchestrator             : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | triple_rail=true | proof_bound=true                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true                      : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=3 | groups=3                       : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Confirms live 4-way configure routing, 4 clear safety exits, Proof Card & seal witness. : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Connects Block 4's `T4_VERDICT` to live `pass_on`/`rest`/`refused` branches &     : || [C.5] INTERMED  ||
# ||   :   companion `cmake.slate` parity so configure failures point straight to their DAR coordinate before halting.  : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `cmake_closing.orchestrator` C.1..C.2 Triple-Rail Airlock router   : || [C.5] ENGINE    ||
# ||   :   with zero Block 1..4 leakage and earned baton telemetry released cleanly to Ninja & CTest.                   : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; configure baton released to Ninja & CTest.       : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Build tree sits cleanly at rest when BUILD_TESTING=OFF without drift.       : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Triple-Rail reverse walk pinpoints probe count or module skew into DAR_MAP. : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Destructive file(REMOVE), corrupt seal, or Double HALT locks promotion.     : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
