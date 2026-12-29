# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING            | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=cmake_closing.module | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 PORT ]--------+ || [MIN/REQ] C.0   ||
# || | - [class]   cmake_closing.module : Reusable `.cmake` leaf export baton (`STATUS`, 3-Rail Reverse Walk & 3rd Key).| || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY] [EXEC] : Live 4-way T4 baton router on `OMNI_TEMPLATE_MOD_T4_VERDICT` + 3-Rail.     | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT]     : Four `OMNI_TEMPLATE_MOD_T4_*` safe-stop exits + Triple-Rail Reverse Walk.  | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]      : Proof Card binding Body cogs + `A.5` Proof Sheet & no-clean-leak law.      | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]      : Commit Law gate (`pass_on` | `rest` | `refused`) & `@closing_contract`.    | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS]     : Tri-Audience `WHY`, 4 witness statements & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] [EXEC] Live 4-Way Module Baton Router & Triple-Rail Airlock | Z=0 EXEC ]---------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Routes live Block 4 `OMNI_TEMPLATE_MOD_T4_VERDICT` across all 4 exits & Triple-Rail Reverse Walk.    | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Never hardcodes `+1:PROCEED`: only `pass_on` or `rest` export `_READY=TRUE`; `-1`/`NULL` walk DAR.   | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Evaluates `if/elseif` over `OMNI_TEMPLATE_MOD_T4_VERDICT`, updating state, commit mode & telemetry.  | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Live 4-State Decision Switch & Triple-Rail Reverse Walk ]------------------------------------------- | || [C.1.1] ROUTER  ||
# || | - - [ Group C.1.1.a: Quad-State Module Baton Router ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
if(NOT DEFINED OMNI_TEMPLATE_MOD_BODY_T4)                                                                             # | || [C.1.1] CHK_BDY ||
    set(OMNI_TEMPLATE_MOD_BODY_T4 "+1:CLEAR")                                                                         # | || [C.1.1] DEF_BDY ||
endif()                                                                                                               # | || [C.1.1] END_BDY ||
if(OMNI_TEMPLATE_MOD_T4_VERDICT STREQUAL "+1:PROCEED")                                                                # | || [C.1.1] SW_P1   ||
    set(OMNI_TEMPLATE_MOD_COMMIT_MODE "pass_on")                                                                      # | || [C.1.1] CMT_P1  ||
    set(OMNI_TEMPLATE_MOD_CLOSING_STATE "+1:PROCEED")                                                                 # | || [C.1.1] ST_P1   ||
    set(OMNI_TEMPLATE_MOD_READY TRUE)                                                                                 # | || [C.1.1] RDY_P1  ||
    set(OMNI_TEMPLATE_MOD_STATUS "TEMPLATE_CMAKE_MODULE_SEALED")                                                      # | || [C.1.1] STAT_P1 ||
    message(STATUS "[omni-mod] ${OMNI_TEMPLATE_MOD_CLOSING_STATE} cc=${CMAKE_C_COMPILER_ID}")                         # | || [C.1.1] LOG_P1  ||
elseif(OMNI_TEMPLATE_MOD_T4_VERDICT STREQUAL "0:AWAIT")                                                               # | || [C.1.1] SW_0    ||
    set(OMNI_TEMPLATE_MOD_COMMIT_MODE "rest")                                                                         # | || [C.1.1] CMT_0   ||
    set(OMNI_TEMPLATE_MOD_CLOSING_STATE "0:AWAIT")                                                                    # | || [C.1.1] ST_0    ||
    set(OMNI_TEMPLATE_MOD_READY TRUE)                                                                                 # | || [C.1.1] RDY_0   ||
    set(OMNI_TEMPLATE_MOD_STATUS "TEMPLATE_CMAKE_MODULE_AWAIT")                                                       # | || [C.1.1] STAT_0  ||
    message(STATUS "[omni-mod] 0:AWAIT -> optional Track feature disabled cleanly")                                   # | || [C.1.1] LOG_0   ||
elseif(OMNI_TEMPLATE_MOD_T4_VERDICT STREQUAL "-1:ROLLBACK")                                                           # | || [C.1.1] SW_N1   ||
    set(OMNI_TEMPLATE_MOD_COMMIT_MODE "refused")                                                                      # | || [C.1.1] CMT_N1  ||
    set(OMNI_TEMPLATE_MOD_CLOSING_STATE "-1:ROLLBACK")                                                                # | || [C.1.1] ST_N1   ||
    set(OMNI_TEMPLATE_MOD_READY FALSE)                                                                                # | || [C.1.1] RDY_N1  ||
    set(OMNI_TEMPLATE_MOD_STATUS "TEMPLATE_CMAKE_MODULE_ROLLBACK")                                                    # | || [C.1.1] STAT_N1 ||
    message(FATAL_ERROR "[omni-mod] ROLLBACK Closing<--Audit(${OMNI_TEMPLATE_MOD_DAR_SEC}"                            # | || [C.1.1] HLT_N1  ||
        ":${OMNI_TEMPLATE_MOD_DAR_TARGET})<--Body(${OMNI_TEMPLATE_MOD_BODY_T4}) "                                     # | || [C.1.1] HLT_N1B ||
        "msg=${OMNI_TEMPLATE_MOD_FAULT_MSG}")                                                                         # | || [C.1.1] HLT_N1C ||
else()                                                                                                                # | || [C.1.1] SW_NL   ||
    set(OMNI_TEMPLATE_MOD_COMMIT_MODE "refused")                                                                      # | || [C.1.1] CMT_NL  ||
    set(OMNI_TEMPLATE_MOD_CLOSING_STATE "NULL:HALT")                                                                  # | || [C.1.1] ST_NL   ||
    set(OMNI_TEMPLATE_MOD_READY FALSE)                                                                                # | || [C.1.1] RDY_NL  ||
    set(OMNI_TEMPLATE_MOD_STATUS "TEMPLATE_CMAKE_MODULE_HALT")                                                        # | || [C.1.1] STAT_NL ||
    message(FATAL_ERROR "[omni-mod] HALT<--Audit(${OMNI_TEMPLATE_MOD_T4_VERDICT})"                                    # | || [C.1.1] HLT_NL  ||
        "<--Body(${OMNI_TEMPLATE_MOD_BODY_T4}): ${OMNI_TEMPLATE_MOD_FAULT_MSG}")                                      # | || [C.1.1] HLT_NLB ||
endif()                                                                                                               # | || [C.1.1] END_SW  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Triple-Rail Diagnostics | Z=0 PROJECT ]-----------------------------------+ || [C.2] PROJECT   ||
# || | DOC: WHAT - Maps Block 4 proof onto 4 safe-stop module exits & Triple-Rail (`Closing <-- Audit <-- Body`) policy.| || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Safe stopping comes first; Single HALT shifts cleanly to 0:AWAIT while Double HALT locks parent gate.| || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Publishes `OMNI_TEMPLATE_MOD_T4_*` variables bound 1:1 to `Closing <-- Audit <-- Body` reverse walk. | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Safe-Stop-First 4 Module Exit Positions (OMNI_TEMPLATE_MOD_T4_*) ]---------------------------------- | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Quad-State Module Exit Labels ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: Safe-stop T4 module exit descriptions bound to Block 4 DAR_MAP coordinates.                                    # | || [C.2.1] DOC_EX1 ||
#   Invariants: Exports *_READY=TRUE strictly on +1:PROCEED or 0:AWAIT; refuses -1/NULL.                              # | || [C.2.1] DOC_EX2 ||
#   DAR: -1 -> [E-LANG-0501/0502 | Rollback]; NULL -> [E-LANG-0504 | Halt].                                           # | || [C.2.1] DOC_EX3 ||
set(OMNI_TEMPLATE_MOD_T4_PROCEED "+1:PROCEED -> module guards + cogs + Triple Rails clear")                           # | || [C.2.1] POS_1   ||
set(OMNI_TEMPLATE_MOD_T4_AWAIT "0:AWAIT -> optional Track feature disabled cleanly")                                  # | || [C.2.1] POS_2   ||
set(OMNI_TEMPLATE_MOD_T4_ROLLBACK "-1:ROLLBACK -> Closing <-- Audit catches flag/cog drift")                          # | || [C.2.1] POS_3   ||
set(OMNI_TEMPLATE_MOD_T4_HALT "NULL:HALT -> Single->0:AWAIT; Double/Triple HALT locks")                               # | || [C.2.1] POS_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [RECORD] Proof Card & Module Lifecycle Boundary | Z=0 RECORD ]------------------------------------------+ || [C.3] RECORD    ||
# || | DOC: WHAT - Binds Block 3 cogs + `A.5` Proof Sheet into one Proof Card & forbids parent cache/dir deletion.      | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps modules stateless-pure after load: root `CMakeLists.txt` owns clean targets, never modules.    | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records Proof Card metadata & delegates build-tree cleanup strictly to root orchestrator targets.    | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Module Proof Card Record & Parent Delegation ]------------------------------------------------------ | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Binding & Stateless Clean Law ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=TEMPLATE_CMAKE_MODULE_SEALED  | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | owner=parent `CMakeLists.txt` orchestrator   | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Modules never invoke file removal; build cleanup stays scoped to root `CMakeLists.txt` builds.     | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Exports baton ONLY on pass_on (+1:PROCEED) or settled rest (0:AWAIT); halts -1/NULL back to B1.    : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=cmake_closing.module | archetype=operational | role=module_leaf | t4_state=+1:PROCEED  : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_positions=4 | triple_rail=true | proof_bound=true | commit_mode=pass_on                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ witness_states=4 | third_key=true | no_leak=true | audience=tri                             : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ schema_tier=template_schema | subsections=3 | groups=3                                      : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Confirms live 4-way routing, 4 safe-stop outcomes, Proof Card, and matching 3rd key.    : || [C.5] HUMAN     ||
# ||   : For Intermediate Developers: Exports `*_READY=TRUE` + `*_CLOSING_STATE` earned batons ONLY on `pass_on`/`rest` : || [C.5] INTERMED  ||
# ||   :   so higher floors verify this leaf in O(1) without re-executing its configure-time audits.                    : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `cmake_closing.module` C.1..C.2 Triple-Rail Airlock router with    : || [C.5] ENGINE    ||
# ||   :   zero Block 1..4 leakage and clean stateless parent delegation across monotonic CMake House floors.           : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : Proof Card verified Sound; releasing module baton up to parent CMakeLists.  : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Optional module sits quietly on standby without mutating parent globals.    : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Triple-Rail reverse walk pinpoints missing flag or cog fault into DAR_MAP.  : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Leaked project(), file(REMOVE), or corrupt seal locks module inclusion.     : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
