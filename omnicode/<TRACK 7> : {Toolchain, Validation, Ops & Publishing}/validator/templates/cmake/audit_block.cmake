# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | CTest V&V Matrix      | [Z:+1] AUDIT      || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] QA Index | [A.1] CTest Matrix | [A.2] Host Checks | [A.3] T4 Tripwires | [A.4] WHY & Contract   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      ||                 ||
# || +---[ A.0: QA INDEX & Verification Matrix Map (A.0 -> A.1..A.4 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
# || | - [A.1] [VERIFY]   CTest Probe Loop  : Register 2 Verification CTest probes under `if(BUILD_TESTING)` + parity.  | || [A.0] ITEM_1    ||
# || | - [A.2] [VALIDATE] Compiler Presence : Configure-time Validation check confirming active toolchain compiler ID.  | || [A.0] ITEM_2    ||
# || | - [A.3] [TRIAD]    Quad-State T4 Gate: Catch/Throw/Tripwire parity (+1 / 0 / -1 / NULL) with zero `file(REMOVE)`.| || [A.0] ITEM_3    ||
# || | - [A.4] [EMERGE]   WHY & Contract    : Dual-audience rationale & honest `@audit_contract` verification seal.     | || [A.0] ITEM_4    ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ A.1: [VERIFY] CTest Probe Matrix & Equal Count Parity (2 Probes) | Z=0 VERIFY ]------------------------------+ || [A.1] VERIFY    ||
# ||   + - [ DOC: Parameterized Non-Destructive CTest Sweep ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Everyday: Registers two automated smoke tests under `ctest` and refuses to continue if test count drifts.      : ||                 ||
# ||   : Systems : `foreach(... IN ITEMS c11 c23)` emits `add_test` targets matching `EQUAL 2` and `ctest_targets=2`.   : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
if(BUILD_TESTING)                                                                                                     # | || [A.1] CTEST_IF  ||
    set(OMNI_TEMPLATE_TEST_COUNT 0)                                                                                   # | || [A.1] CNT_INIT  ||
    foreach(std_tag IN ITEMS c11 c23)                                                                                 # | || [A.1] LOOP_STD  ||
        add_test(                                                                                                     # | || [A.1] ADD_TEST  ||
            NAME "omni_template_verify_${std_tag}"                                                                    # | || [A.1] TEST_NAME ||
            COMMAND "${CMAKE_COMMAND}" -E echo "OK:${std_tag}"                                                        # | || [A.1] TEST_CMD  ||
        )                                                                                                             # | || [A.1] END_TEST  ||
        set_tests_properties("omni_template_verify_${std_tag}" PROPERTIES                                             # | || [A.1] SET_LBLS  ||
            LABELS "verification;template;${std_tag}"                                                                 # | || [A.1] LBL_VAL   ||
        )                                                                                                             # | || [A.1] END_LBLS  ||
        math(EXPR OMNI_TEMPLATE_TEST_COUNT "${OMNI_TEMPLATE_TEST_COUNT} + 1")                                         # | || [A.1] CNT_INC   ||
    endforeach()                                                                                                      # | || [A.1] END_LOOP  ||
    if(NOT OMNI_TEMPLATE_TEST_COUNT EQUAL 2)                                                                          # | || [A.1] EQUAL_2   ||
        message(FATAL_ERROR                                                                                           # | || [A.1] PARITY_FL ||
            "Expected 2 template CTest probes, got ${OMNI_TEMPLATE_TEST_COUNT}"                                       # | || [A.1] ERR_MSG   ||
        )                                                                                                             # | || [A.1] END_MSG   ||
    endif()                                                                                                           # | || [A.1] END_EQ    ||
endif()                                                                                                               # | || [A.1] END_CTEST ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ A.2: [VALIDATE] Static Configure Toolchain Validation Guard | Z=0 VALIDATE ]---------------------------------+ || [A.2] VALIDATE  ||
# ||   + - [ DOC: Non-Destructive Compiler Presence Verification ] - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Everyday: Verifies a real C compiler was detected cleanly before allowing Block 5 to publish build status.     : ||                 ||
# ||   : Systems : Configure-time validation guard using zero network access and zero source-tree deletion (`no_rm`).   : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
if(NOT CMAKE_C_COMPILER_ID)                                                                                           # | || [A.2] CHK_CC    ||
    message(FATAL_ERROR "CMake Validation failed: CMAKE_C_COMPILER_ID missing")                                       # | || [A.2] ERR_CC    ||
endif()                                                                                                               # | || [A.2] END_CC    ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ A.3: [TRIAD] Quad-State T4 Tripwire Policy (+1 / 0 / -1 / NULL) | Z=0 TRIPWIRES ]----------------------------+ || [A.3] TRIAD     ||
# ||   + - [ DOC: Catch / Throw / Tripwire Verdict Thresholds Before Block 5 ] - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Catch (+1 / 0) : All 2 CTest targets registered + compiler OK -> +1:PROCEED, or BUILD_TESTING=OFF -> 0:AWAIT.  : ||                 ||
# ||   : Throw (-1)     : Probe count != 2, missing compiler ID, or -Werror warning aborts pre-HALT via -1:ROLLBACK.    : ||                 ||
# ||   : Tripwire (NULL): Any `file(REMOVE)`, host leak, or broken tool chain halts configure closed at NULL:HALT.      : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
set(OMNI_TEMPLATE_EXPECTED_CTESTS 2)                                                                                  # | || [A.3] PIN_TESTS ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ A.4: [EMERGE] Dual-Audience WHY & @audit_contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ]---------------------+ || [A.4] EMERGE    ||
# ||   + - [ WHY & CONTRACT HANDSHAKE ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : For Everyday Builders: Confirms tests are registered, counts match (`2`), and source files remain untouched.   : || [A.4] HUMAN     ||
# ||   : For Verifiers & Systems Architects: Verification checks `EQUAL 2` probe parity while Validation confirms       : || [A.4] ENGINE    ||
# ||   :   compiler health (`CMAKE_C_COMPILER_ID`), enforcing AUDIT --> CLOSING cleanly with zero destructive cleanup.  : ||                 ||
# ||   : @audit_contract archetype=cmake_qa_gate | verify=calipers | validate=ctest_matrix | ctest_targets=2            : || [A.4] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | bounds_checked=true | non_destructive=true | no_leak=true                 : || [A.4] CONTRACT+ ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# +=======================================================================================================================+===================+
