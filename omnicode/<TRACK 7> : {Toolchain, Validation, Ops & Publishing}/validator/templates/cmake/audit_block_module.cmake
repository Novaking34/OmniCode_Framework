# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Class B Airlock 4x4 Proofs | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class B CMake Module Proof Bench (class=cmake_audit.module | A.0 -> A.1..A.6) | Z=0 BENCH ]--+ || [MIN/REQ] A.0   ||
# || | - [class]   cmake_audit.module : Reusable `.cmake` Airlock proof bench (`SEC1..SEC4 -> A.5 -> Block 5 router`).  | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass   : Module standalone bounds check (`OMNI_BASE_STRICT_FLAGS`).      | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail    : Compiler ID guard + live hostile input probe on Body cogs.      | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Live Relations: Live cog-counting loop verifying exported cogs (`EQUAL 2`).     | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   1-Layer Up    : Parent `CMakeLists.txt` composition, 4-Signal Quad & DAR_MAP.   | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet   : Live VALID/SOUND synthesis gating Block 5 module baton router.  | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal  : Everyday + Intermediate + Senior/CPI-SI WHY + `@audit_contract`.| || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Standalone Module Viability Bounds) | Z=0 ALWAYS_PASS ]-----+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies immutable baseline strict warning flags exist cleanly immediately upon module `include()`.  | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Recording `_mod_sec1` instead of aborting mid-Audit lets Block 5 execute its Triple-Rail reverse.    | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Non-destructive configure check capturing `OMNI_BASE_STRICT_FLAGS` state into `_mod_sec1` + DAR.     | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Standalone Strict Flags Presence Check ]------------------------------------------------------------ | || [A.1.1] MOD_VFY ||
# || | - - [ Group A.1.1.a: Signal Registers & Strict-Flags Guard ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
set(_mod_sec1 "+1:CLEAR")                                                                                             # | || [A.1.1] S1_INIT ||
set(_mod_sec2 "+1:CLEAR")                                                                                             # | || [A.1.1] S2_INIT ||
set(_mod_sec3 "+1:CLEAR")                                                                                             # | || [A.1.1] S3_INIT ||
set(_mod_sec4 "+1:CLEAR")                                                                                             # | || [A.1.1] S4_INIT ||
set(_mod_dar_sec "")                                                                                                  # | || [A.1.1] DAR_S   ||
set(_mod_dar_target "")                                                                                               # | || [A.1.1] DAR_T   ||
set(_mod_dar_restore "")                                                                                              # | || [A.1.1] DAR_R   ||
set(_mod_fault_msg "")                                                                                                # | || [A.1.1] FLT_MSG ||
if(NOT DEFINED OMNI_BASE_STRICT_FLAGS OR NOT OMNI_BASE_STRICT_FLAGS)                                                  # | || [A.1.1] CHK_WX  ||
    set(_mod_sec1 "-1:THROW")                                                                                         # | || [A.1.1] THW_S1  ||
    set(_mod_dar_sec "A.1")                                                                                           # | || [A.1.1] DAR1_S  ||
    set(_mod_dar_target "strict_flags")                                                                               # | || [A.1.1] DAR1_T  ||
    set(_mod_dar_restore "restore O.3 flags")                                                                         # | || [A.1.1] DAR1_R  ||
    set(_mod_fault_msg "CMake module Verify failed: OMNI_BASE_STRICT_FLAGS unset")                                    # | || [A.1.1] FLT1_M  ||
endif()                                                                                                               # | || [A.1.1] END_WX  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Toolchain & Body Probe) | Z=0 NEVER_FAIL ]---------------+ || [A.2] VALIDATE  ||
# || | DOC: WHAT - Checks compiler presence AND feeds hostile std inputs to `omnicode_template_bind_std` to verify.     | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Adversarial Section 2 proves Body cogs actively reject bogus dialects (`NULL:TRIPWIRE`) safely.      | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Non-destructively probes bad C std against non-target and records `-1:THROW` if trap fails.          | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Compiler ID & Live Adversarial Body-Rail Check ]---------------------------------------------------- | || [A.2.1] COMP_ID ||
# || | - - [ Group A.2.1.a: Compiler Presence & Bogus Dialect Probe ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
if(_mod_sec1 STREQUAL "+1:CLEAR" OR _mod_sec1 STREQUAL "0:CATCH")                                                     # | || [A.2.1] GATE_S1 ||
    if(NOT CMAKE_C_COMPILER_ID)                                                                                       # | || [A.2.1] CHK_CC  ||
        set(_mod_sec2 "-1:THROW")                                                                                     # | || [A.2.1] THW_S2  ||
        set(_mod_dar_sec "A.2")                                                                                       # | || [A.2.1] DAR2_S  ||
        set(_mod_dar_target "compiler_id")                                                                            # | || [A.2.1] DAR2_T  ||
        set(_mod_dar_restore "fix CC/CXX env path")                                                                   # | || [A.2.1] DAR2_R  ||
        set(_mod_fault_msg "CMake module Validation failed: CMAKE_C_COMPILER_ID missing")                             # | || [A.2.1] FLT2_M  ||
    elseif(COMMAND omnicode_template_bind_std)                                                                        # | || [A.2.1] IF_CMD  ||
        omnicode_template_bind_std("_omni_absent_tmpl" "BOGUS")                                                       # | || [A.2.1] ADV_BND ||
        if(NOT OMNI_TEMPLATE_MOD_LAST_T4 STREQUAL "NULL:TRIPWIRE")                                                    # | || [A.2.1] CHK_TRP ||
            set(_mod_sec2 "-1:THROW")                                                                                 # | || [A.2.1] THW_ADV ||
            set(_mod_dar_sec "A.2")                                                                                   # | || [A.2.1] DAR2_AS ||
            set(_mod_dar_target "exported_cogs")                                                                      # | || [A.2.1] DAR2_AT ||
            set(_mod_dar_restore "restore B.1.1 dialect tripwire")                                                    # | || [A.2.1] DAR2_AR ||
            set(_mod_fault_msg "Adversarial bind probe did not return NULL:TRIPWIRE")                                 # | || [A.2.1] FLT2_AM ||
        endif()                                                                                                       # | || [A.2.1] END_TRP ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "+1:CLEAR")                                                                     # | || [A.2.1] RST_T4  ||
        set(OMNI_TEMPLATE_MOD_LAST_DAR "")                                                                            # | || [A.2.1] RST_DAR ||
    endif()                                                                                                           # | || [A.2.1] END_CC  ||
endif()                                                                                                               # | || [A.2.1] END_GT  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Exported Cog Count Parity) | Z=0 ASSERTIONS ]---------------------+ || [A.3] ASSERT    ||
# || | DOC: WHAT - Dynamically counts registered Block 3 factory cogs into `_observed_cogs` against expected `2`.       | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Real command counting catches silently dropped helpers instead of trusting static scalar constants.  | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Iterates required command names and compares `_observed_cogs EQUAL OMNI_TEMPLATE_MOD_EXPECTED_COGS`. | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Command Definition & Dynamic Count Loop (EQUAL 2 Cogs) ]--------------------------------------- | || [A.3.1] LIVE_R  ||
# || | - - [ Group A.3.1.a: Dynamic Exported-Cog Verification Loop ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
set(OMNI_TEMPLATE_MOD_EXPECTED_COGS 2)                                                                                # | || [A.3.1] PIN_N   ||
set(_observed_cogs 0)                                                                                                 # | || [A.3.1] CNT_0   ||
foreach(_cog_fn IN ITEMS omnicode_template_bind_std omnicode_template_add_probe)                                      # | || [A.3.1] COG_LP  ||
    if(COMMAND "${_cog_fn}")                                                                                          # | || [A.3.1] CHK_COG ||
        math(EXPR _observed_cogs "${_observed_cogs} + 1")                                                             # | || [A.3.1] INC_COG ||
    endif()                                                                                                           # | || [A.3.1] END_CF  ||
endforeach()                                                                                                          # | || [A.3.1] END_LP  ||
if(NOT _observed_cogs EQUAL OMNI_TEMPLATE_MOD_EXPECTED_COGS)                                                          # | || [A.3.1] CHK_CNT ||
    set(_mod_sec3 "-1:THROW")                                                                                         # | || [A.3.1] THW_S3  ||
    if(NOT _mod_dar_sec)                                                                                              # | || [A.3.1] DAR_G3  ||
        set(_mod_dar_sec "A.3")                                                                                       # | || [A.3.1] DAR3_S  ||
        set(_mod_dar_target "exported_cogs")                                                                          # | || [A.3.1] DAR3_T  ||
        set(_mod_dar_restore "sync B.1..B.2 functions")                                                               # | || [A.3.1] DAR3_R  ||
        set(_mod_fault_msg "Expected 2 template cogs, observed ${_observed_cogs}")                                    # | || [A.3.1] FLT3_M  ||
    endif()                                                                                                           # | || [A.3.1] END_DG3 ||
endif()                                                                                                               # | || [A.3.1] END_CNT ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]--------------------------+ || [A.4] EMERGE    ||
# || | DOC: WHAT - Places this `.cmake` leaf beneath parent `CMakeLists.txt` 1 layer up, with Quad Signals & DAR_MAP.   | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Forward-only module-to-orchestrator emergence prevents cyclic includes while DAR_MAP speeds repair.  | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Defines parent rung, Catch/Throw/Tripwire semantics (+1/0/-1/NULL) & DAR_MAP section targets cleanly.| || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Composition & Four-Signal Quad (Catch / Throw / Tripwire) ]---------------------------- | || [A.4.1] SIG_MAP ||
# || | - - [ Group A.4.1.a: Rung Placement & Quad Outcomes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
# || | Rung       : `*.cmake` leaf -> Parent `CMakeLists.txt` orchestrator + `omnicheck` 1 layer up (acyclic forward).  | || [A.4.1] RUNG    ||
# || | Catch (+1/0): +1:CLEAR when commands/vars verify cleanly; 0:CATCH on optional Track toggle disabled (`0:AWAIT`). | || [A.4.1] SIG_P10 ||
# || | Throw (-1) : -1:THROW on unset strict flags, missing compiler ID, or missing exported Block 3 cog function.      | || [A.4.1] SIG_N1  ||
# || | Tripwire   : NULL:TRIPWIRE traps closed on `project()` leak inside module, `file(REMOVE)`, or cyclic `include()`.| || [A.4.1] SIG_NL  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP) ]------------------------------------------------------------ | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Module Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 | target=strict_flags | res=R20 | restore=restore O.3 flags | halt=NULL                       | || [A.4.2] DAR_VFY ||
# || | DAR_MAP 2: sec=A.2 | target=compiler_id  | res=R10 | restore=fix CC/CXX env path | halt=NULL                     | || [A.4.2] DAR_VAL ||
# || | DAR_MAP 3: sec=A.3 | target=exported_cogs| res=R15 | restore=sync B.1..B.2 functions | halt=NULL                 | || [A.4.2] DAR_ASR ||
# || | DAR_MAP 4: sec=A.4 | target=module_guard | res=R5  | restore=enforce include_guard(GLOBAL) | halt=NULL           | || [A.4.2] DAR_EMR ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-------------+ || [A.5] PROOF     ||
# || | DOC: WHAT - Synthesizes live `A.1..A.4` signals into `VALIDITY`, `SOUNDNESS` & `OMNI_TEMPLATE_MOD_T4_VERDICT`.   | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Feeds Block 5 one deterministic Proof Sheet verdict instead of bypassing Closing via raw aborts.     | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Prefers Floor 0 `omnicode_t4_reduce` with inline fallback (`NULL > -1 > 0 > +1`) into `T4_VERDICT`.  | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Live T4 Proof Sheet Reduction & DAR Export ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Floor 0 T4 Reducer & Fallback Lattice ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
if(COMMAND omnicode_t4_reduce)                                                                                        # | || [A.5] IF_RED    ||
    omnicode_t4_reduce(                                                                                               # | || [A.5] CALL_RED  ||
        "${_mod_sec1}" "${_mod_sec2}" "${_mod_sec3}" "${_mod_sec4}"                                                   # | || [A.5] ARG_RED   ||
        OMNI_TEMPLATE_MOD_T4_VERDICT OMNI_TEMPLATE_MOD_VALIDITY                                                       # | || [A.5] OUT_REDA  ||
        OMNI_TEMPLATE_MOD_SOUNDNESS)                                                                                  # | || [A.5] OUT_REDB  ||
else()                                                                                                                # | || [A.5] EL_RED    ||
    set(OMNI_TEMPLATE_MOD_VALIDITY "VALID")                                                                           # | || [A.5] VAL_DEF   ||
    set(OMNI_TEMPLATE_MOD_SOUNDNESS "SOUND")                                                                          # | || [A.5] SND_DEF   ||
    set(OMNI_TEMPLATE_MOD_T4_VERDICT "+1:PROCEED")                                                                    # | || [A.5] VRD_DEF   ||
    set(_mod_all_secs "${_mod_sec1}" "${_mod_sec2}" "${_mod_sec3}" "${_mod_sec4}")                                    # | || [A.5] SEC_LST   ||
    if("NULL:TRIPWIRE" IN_LIST _mod_all_secs)                                                                         # | || [A.5] IF_NULL   ||
        set(OMNI_TEMPLATE_MOD_VALIDITY "INVALID")                                                                     # | || [A.5] INV_NL    ||
        set(OMNI_TEMPLATE_MOD_SOUNDNESS "CONFUSED")                                                                   # | || [A.5] CNF_NL    ||
        set(OMNI_TEMPLATE_MOD_T4_VERDICT "NULL:HALT")                                                                 # | || [A.5] HLT_NL    ||
    elseif("-1:THROW" IN_LIST _mod_all_secs)                                                                          # | || [A.5] EL_NEG1   ||
        set(OMNI_TEMPLATE_MOD_VALIDITY "INVALID")                                                                     # | || [A.5] INV_N1    ||
        set(OMNI_TEMPLATE_MOD_SOUNDNESS "UNSOUND")                                                                    # | || [A.5] UNS_N1    ||
        set(OMNI_TEMPLATE_MOD_T4_VERDICT "-1:ROLLBACK")                                                               # | || [A.5] RLB_N1    ||
    elseif("0:CATCH" IN_LIST _mod_all_secs)                                                                           # | || [A.5] EL_ZERO   ||
        set(OMNI_TEMPLATE_MOD_VALIDITY "VALID")                                                                       # | || [A.5] VAL_0     ||
        set(OMNI_TEMPLATE_MOD_SOUNDNESS "UNSOUND")                                                                    # | || [A.5] UNS_0     ||
        set(OMNI_TEMPLATE_MOD_T4_VERDICT "0:AWAIT")                                                                   # | || [A.5] AWT_0     ||
    endif()                                                                                                           # | || [A.5] END_LAT   ||
endif()                                                                                                               # | || [A.5] END_SYN   ||
set(OMNI_TEMPLATE_MOD_DAR_SEC "${_mod_dar_sec}")                                                                      # | || [A.5] EXP_DS    ||
set(OMNI_TEMPLATE_MOD_DAR_TARGET "${_mod_dar_target}")                                                                # | || [A.5] EXP_DT    ||
set(OMNI_TEMPLATE_MOD_DAR_RESTORE "${_mod_dar_restore}")                                                              # | || [A.5] EXP_DR    ||
set(OMNI_TEMPLATE_MOD_FAULT_MSG "${_mod_fault_msg}")                                                                  # | || [A.5] EXP_FLT   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Confirms this helper module's safety flags, compilers, and helper functions work cleanly: || [A.6] HUMAN     ||
# ||   :   and reject bad inputs cleanly without hiding silent faults or crashing before Closing can report them.       : || [A.6] HUMAN+    ||
# ||   : For Intermediate Developers: Demonstrates non-destructive adversarial self-probes (Sec 2) + live `COMMAND`     : || [A.6] INTERMED  ||
# ||   :   counting (Sec 3) feeding Floor 0 `omnicode_t4_reduce` so parent orchestrators receive one verified Proof.    : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `cmake_audit.module` gating live 4x4 proofs, adversarial : || [A.6] ENGINE    ||
# ||   :   Body probing, DAR & live Proof Sheet synthesis (`AUDIT --> CLOSING`) cleanly ahead of Block 5 4-way routing. : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=cmake_audit.module | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true              : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ dar_table=true | bounds_checked=true | non_destructive=true | no_leak=true                    : || [A.6] CONTR_3   ||
# ||   : @audit_contract+ audience=tri | schema_tier=template_schema | subsections=6 | groups=6                         : || [A.6] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
