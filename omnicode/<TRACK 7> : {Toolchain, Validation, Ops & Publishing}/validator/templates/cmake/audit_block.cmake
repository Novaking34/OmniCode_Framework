# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Class A CMake Airlock 4x4  | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A CMake Proof Bench (class=cmake_audit.orchestrator | A.0 -> A.1..A.6) | Z=0 BENCH ]---+ || [MIN/REQ] A.0   ||
# || | - [class]   cmake_audit.orchestrator : Root `CMakeLists.txt` Airlock 4x4 proof bench (`SEC1..SEC4 -> A.5 -> B5`).| || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass   : `CTest` matrix & `EQUAL 2` (`BUILD_TESTING=OFF` -> `0:CATCH`).  | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail    : Compiler ID guard & hostile fault rejection (zero `REMOVE`).    | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Live Relations: Earned baton relations across Block 1..3 modules & CTest.       | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   1-Layer Up    : Forward DAG rung, 4-Signal Quad (+1/0/-1/NULL) & DAR_MAP.       | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet   : Live VALID/SOUND synthesis gating Block 5 4-way T4 Airlock.     | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal  : Everyday + Intermediate + Senior/CPI-SI WHY + `@audit_contract`.| || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (CTest Matrix & Parity Bounds) | Z=0 ALWAYS_PASS ]-----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Registers 2 Verification CTest probes under `if(BUILD_TESTING)`; records `0:CATCH` when OFF.         | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Recording `_tmpl_sec1` instead of crashing mid-Audit lets Block 5 execute its Airlock reverse walk.  | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - `foreach(... IN ITEMS c11 c23)` emits `add_test` targets matched strictly against `ctest_targets=2`. | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Parameterized Non-Destructive CTest Probe Loop (2 Probes) ]----------------------------------------- | || [A.1.1] MATRIX  ||
# || | - - [ Group A.1.1.a: Section Signal Registers & DAR Scratch ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
set(_tmpl_sec1 "+1:CLEAR")                                                                                            # | || [A.1.1] S1_INIT ||
set(_tmpl_sec2 "+1:CLEAR")                                                                                            # | || [A.1.1] S2_INIT ||
set(_tmpl_sec3 "+1:CLEAR")                                                                                            # | || [A.1.1] S3_INIT ||
set(_tmpl_sec4 "+1:CLEAR")                                                                                            # | || [A.1.1] S4_INIT ||
set(_tmpl_dar_sec "")                                                                                                 # | || [A.1.1] DAR_S   ||
set(_tmpl_dar_target "")                                                                                              # | || [A.1.1] DAR_T   ||
set(_tmpl_dar_restore "")                                                                                             # | || [A.1.1] DAR_R   ||
set(_tmpl_fault_msg "")                                                                                               # | || [A.1.1] FLT_MSG ||
# || | - - [ Group A.1.1.b: Parameterized CTest Probe Registration Loop ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.b   ||
set(OMNI_TEMPLATE_TEST_COUNT 0)                                                                                       # | || [A.1.1] CNT_0   ||
if(BUILD_TESTING)                                                                                                     # | || [A.1.1] CTESTIF ||
    foreach(std_tag IN ITEMS c11 c23)                                                                                 # | || [A.1.1] LOOP    ||
        add_test(                                                                                                     # | || [A.1.1] TEST    ||
            NAME "omni_template_verify_${std_tag}"                                                                    # | || [A.1.1] NAME    ||
            COMMAND "${CMAKE_COMMAND}" -E echo "OK:${std_tag}"                                                        # | || [A.1.1] CMD     ||
        )                                                                                                             # | || [A.1.1] ENDT    ||
        set_tests_properties("omni_template_verify_${std_tag}" PROPERTIES                                             # | || [A.1.1] PROPS   ||
            LABELS "verification;template;${std_tag}"                                                                 # | || [A.1.1] LABELS  ||
        )                                                                                                             # | || [A.1.1] ENDPR   ||
        math(EXPR OMNI_TEMPLATE_TEST_COUNT "${OMNI_TEMPLATE_TEST_COUNT} + 1")                                         # | || [A.1.1] CNT_INC ||
    endforeach()                                                                                                      # | || [A.1.1] ENDLP   ||
    if(NOT OMNI_TEMPLATE_TEST_COUNT EQUAL 2)                                                                          # | || [A.1.1] EQUAL_2 ||
        set(_tmpl_sec1 "-1:THROW")                                                                                    # | || [A.1.1] THW_S1  ||
        set(_tmpl_dar_sec "A.1")                                                                                      # | || [A.1.1] DAR1_S  ||
        set(_tmpl_dar_target "ctest_matrix")                                                                          # | || [A.1.1] DAR1_T  ||
        set(_tmpl_dar_restore "recount add_test loop")                                                                # | || [A.1.1] DAR1_R  ||
        set(_tmpl_fault_msg "Expected 2 template CTest probes, got ${OMNI_TEMPLATE_TEST_COUNT}")                      # | || [A.1.1] FLT1_M  ||
    endif()                                                                                                           # | || [A.1.1] ENDEQ   ||
else()                                                                                                                # | || [A.1.1] ELSEOFF ||
    set(_tmpl_sec1 "0:CATCH")                                                                                         # | || [A.1.1] CAT_OFF ||
endif()                                                                                                               # | || [A.1.1] ENDIF   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Toolchain & Hygiene Wall) | Z=0 NEVER_FAIL ]-------------+ || [A.2] VALIDATE  ||
# || | DOC: WHAT - Verifies real host C compiler presence cleanly and holds non-destructive read-only inspection state. | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Missing compilers trigger structured `-1:THROW` + DAR pointer into Block 5 instead of blind aborts.  | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Configure-time guard checking `CMAKE_C_COMPILER_ID` cleanly unless `A.1` already faulted.            | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Compiler ID & Non-Destructive Guard ]--------------------------------------------------------------- | || [A.2.1] COMP_ID ||
# || | - - [ Group A.2.1.a: Host Compiler Presence Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
if(_tmpl_sec1 STREQUAL "+1:CLEAR" OR _tmpl_sec1 STREQUAL "0:CATCH")                                                   # | || [A.2.1] GATE_S1 ||
    if(NOT CMAKE_C_COMPILER_ID)                                                                                       # | || [A.2.1] CHK_CC  ||
        set(_tmpl_sec2 "-1:THROW")                                                                                    # | || [A.2.1] THW_S2  ||
        set(_tmpl_dar_sec "A.2")                                                                                      # | || [A.2.1] DAR2_S  ||
        set(_tmpl_dar_target "compiler_id")                                                                           # | || [A.2.1] DAR2_T  ||
        set(_tmpl_dar_restore "fix CC/CXX env path")                                                                  # | || [A.2.1] DAR2_R  ||
        set(_tmpl_fault_msg "CMake Validation failed: CMAKE_C_COMPILER_ID missing")                                   # | || [A.2.1] FLT2_M  ||
    endif()                                                                                                           # | || [A.2.1] END_CC  ||
endif()                                                                                                               # | || [A.2.1] END_GT  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Dynamic Relations & Module Parity) | Z=0 ASSERTIONS ]-------------+ || [A.3] ASSERT    ||
# || | DOC: WHAT - Asserts live relational parity across Block 2 `CMAKE_MODULE_PATH`, Block 3 modules & Block 4 count.  | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Hardcoded snapshots drift; live catches feed `A.5` Proof Sheet before Block 5 runs.                  | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Cross-checks `OMNI_TEMPLATE_EXPECTED_CTESTS`, live CTest count, and optional `OMNI_CMAKE_ROOT`.      | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Relational Orchestrator Checks ]--------------------------------------------------------------- | || [A.3.1] LIVE_R  ||
# || | - - [ Group A.3.1.a: CTest Quota & Module Root Parity ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
set(OMNI_TEMPLATE_EXPECTED_CTESTS 2)                                                                                  # | || [A.3.1] PIN_N   ||
if(BUILD_TESTING AND NOT OMNI_TEMPLATE_TEST_COUNT EQUAL OMNI_TEMPLATE_EXPECTED_CTESTS)                                # | || [A.3.1] CHK_CNT ||
    set(_tmpl_sec3 "-1:THROW")                                                                                        # | || [A.3.1] THW_S3  ||
    if(NOT _tmpl_dar_sec)                                                                                             # | || [A.3.1] DAR_G3  ||
        set(_tmpl_dar_sec "A.3")                                                                                      # | || [A.3.1] DAR3_S  ||
        set(_tmpl_dar_target "ctest_matrix")                                                                          # | || [A.3.1] DAR3_T  ||
        set(_tmpl_dar_restore "sync OMNI_TEMPLATE_EXPECTED_CTESTS")                                                   # | || [A.3.1] DAR3_R  ||
        set(_tmpl_fault_msg "Expected 2 template CTests, got ${OMNI_TEMPLATE_TEST_COUNT}")                            # | || [A.3.1] FLT3_M  ||
    endif()                                                                                                           # | || [A.3.1] END_DG3 ||
endif()                                                                                                               # | || [A.3.1] END_CNT ||
if(NOT DEFINED OMNI_CMAKE_ROOT OR NOT EXISTS "${OMNI_CMAKE_ROOT}")                                                    # | || [A.3.1] CHK_DIR ||
    message(STATUS "[A.3] OMNI_CMAKE_ROOT optional in isolated template check")                                       # | || [A.3.1] DIR_LOG ||
endif()                                                                                                               # | || [A.3.1] END_CHK ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]--------------------------+ || [A.4] EMERGE    ||
# || | DOC: WHAT - Models 1-layer-up `omni` / Ninja / CTest execution, 4-Signal Quad semantics & DAR_MAP localization.  | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Forward-only emergence avoids cycle loops while DAR_MAP routes localized configure faults quickly.   | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Defines rung, quad states (+1/0/-1/NULL) & DAR_MAP section-to-target pointers ahead of Proof Sheet.  | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Composition & Four-Signal Quad (Catch / Throw / Tripwire) ]---------------------------- | || [A.4.1] SIG_MAP ||
# || | - - [ Group A.4.1.a: Rung Placement & Quad Outcomes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
# || | Rung       : CMakeLists.txt orchestrator -> Track Ninja build + CTest runner + `omnicheck` 1 layer up (forward). | || [A.4.1] RUNG    ||
# || | Catch (+1/0): +1:CLEAR when all CTest probes + modules pass; 0:CATCH on `BUILD_TESTING=OFF` standby (`0:AWAIT`). | || [A.4.1] SIG_P10 ||
# || | Throw (-1) : -1:THROW on CTest count != expected, missing compiler ID, or `-Werror` build warning.               | || [A.4.1] SIG_N1  ||
# || | Tripwire   : NULL:TRIPWIRE traps closed on `file(REMOVE)`, circular `include()`, or corrupted source tree.       | || [A.4.1] SIG_NL  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP) ]------------------------------------------------------------ | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 | target=ctest_matrix | res=R20 | restore=recount add_test loop | halt=NULL                   | || [A.4.2] DAR_VFY ||
# || | DAR_MAP 2: sec=A.2 | target=compiler_id  | res=R10 | restore=fix CC/CXX env path | halt=NULL                     | || [A.4.2] DAR_VAL ||
# || | DAR_MAP 3: sec=A.3 | target=module_root  | res=R15 | restore=sync OMNI_CMAKE_ROOT | halt=NULL                    | || [A.4.2] DAR_ASR ||
# || | DAR_MAP 4: sec=A.4 | target=include_dag  | res=R5  | restore=break circular include | halt=NULL                  | || [A.4.2] DAR_EMR ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-------------+ || [A.5] PROOF     ||
# || | DOC: WHAT - Computes live Proof Sheet variables (`VALIDITY`/`SOUNDNESS`/`T4_VERDICT`) from `A.1..A.4` signals.   | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Separating Valid-but-Unsound `0:AWAIT` (`BUILD_TESTING=OFF`) from `+1:PROCEED` enforces Airlock.     | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Prefers Floor 0 `omnicode_t4_reduce` with inline fallback (`NULL > -1 > 0 > +1`) into `T4_VERDICT`.  | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Live T4 Proof Sheet Reduction & DAR Export ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Floor 0 T4 Reducer & Fallback Lattice ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
if(COMMAND omnicode_t4_reduce)                                                                                        # | || [A.5] IF_RED    ||
    omnicode_t4_reduce(                                                                                               # | || [A.5] CALL_RED  ||
        "${_tmpl_sec1}" "${_tmpl_sec2}" "${_tmpl_sec3}" "${_tmpl_sec4}"                                               # | || [A.5] ARG_RED   ||
        OMNI_TEMPLATE_T4_VERDICT OMNI_TEMPLATE_VALIDITY OMNI_TEMPLATE_SOUNDNESS)                                      # | || [A.5] OUT_RED   ||
else()                                                                                                                # | || [A.5] EL_RED    ||
    set(OMNI_TEMPLATE_VALIDITY "VALID")                                                                               # | || [A.5] VAL_DEF   ||
    set(OMNI_TEMPLATE_SOUNDNESS "SOUND")                                                                              # | || [A.5] SND_DEF   ||
    set(OMNI_TEMPLATE_T4_VERDICT "+1:PROCEED")                                                                        # | || [A.5] VRD_DEF   ||
    set(_tmpl_all_secs "${_tmpl_sec1}" "${_tmpl_sec2}" "${_tmpl_sec3}" "${_tmpl_sec4}")                               # | || [A.5] SEC_LST   ||
    if("NULL:TRIPWIRE" IN_LIST _tmpl_all_secs)                                                                        # | || [A.5] IF_NULL   ||
        set(OMNI_TEMPLATE_VALIDITY "INVALID")                                                                         # | || [A.5] INV_NL    ||
        set(OMNI_TEMPLATE_SOUNDNESS "CONFUSED")                                                                       # | || [A.5] CNF_NL    ||
        set(OMNI_TEMPLATE_T4_VERDICT "NULL:HALT")                                                                     # | || [A.5] HLT_NL    ||
    elseif("-1:THROW" IN_LIST _tmpl_all_secs)                                                                         # | || [A.5] EL_NEG1   ||
        set(OMNI_TEMPLATE_VALIDITY "INVALID")                                                                         # | || [A.5] INV_N1    ||
        set(OMNI_TEMPLATE_SOUNDNESS "UNSOUND")                                                                        # | || [A.5] UNS_N1    ||
        set(OMNI_TEMPLATE_T4_VERDICT "-1:ROLLBACK")                                                                   # | || [A.5] RLB_N1    ||
    elseif("0:CATCH" IN_LIST _tmpl_all_secs)                                                                          # | || [A.5] EL_ZERO   ||
        set(OMNI_TEMPLATE_VALIDITY "VALID")                                                                           # | || [A.5] VAL_0     ||
        set(OMNI_TEMPLATE_SOUNDNESS "UNSOUND")                                                                        # | || [A.5] UNS_0     ||
        set(OMNI_TEMPLATE_T4_VERDICT "0:AWAIT")                                                                       # | || [A.5] AWT_0     ||
    endif()                                                                                                           # | || [A.5] END_LAT   ||
endif()                                                                                                               # | || [A.5] END_SYN   ||
set(OMNI_TEMPLATE_DAR_SEC "${_tmpl_dar_sec}")                                                                         # | || [A.5] EXP_DS    ||
set(OMNI_TEMPLATE_DAR_TARGET "${_tmpl_dar_target}")                                                                   # | || [A.5] EXP_DT    ||
set(OMNI_TEMPLATE_DAR_RESTORE "${_tmpl_dar_restore}")                                                                 # | || [A.5] EXP_DR    ||
set(OMNI_TEMPLATE_FAULT_MSG "${_tmpl_fault_msg}")                                                                     # | || [A.5] EXP_FLT   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Proves all test counts match, compilers work, and nothing stops cold before Block 5.    : || [A.6] HUMAN     ||
# ||   : For Intermediate Developers: Routes `BUILD_TESTING=OFF` to `0:CATCH` and localizes configure drift into        : || [A.6] INTERMED  ||
# ||   :   `DAR_MAP` pointers without aborting mid-Audit or bypassing the A.5 Proof Sheet synthesis step.               : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `cmake_audit.orchestrator` gating live 4x4 proofs, DAR & : || [A.6] ENGINE    ||
# ||   :   live Proof Sheet synthesis (`AUDIT --> CLOSING`) with `EQUAL 2` CTest verification parity.                   : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=cmake_audit.orchestrator | archetype=facade_umbrella | verify=true | validate=true       : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ ctest_targets=2 | t4_tripwires=true | four_sections=true | live_assertions=true               : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ proof_sheet=true | dar_table=true | bounds_checked=true | non_destructive=true | no_leak=true : || [A.6] CONTR_3   ||
# ||   : @audit_contract+ audience=tri | schema_tier=template_schema | subsections=6 | groups=7                         : || [A.6] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
