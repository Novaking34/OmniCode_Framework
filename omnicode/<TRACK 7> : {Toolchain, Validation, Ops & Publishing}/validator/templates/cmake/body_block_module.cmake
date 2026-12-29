# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class B CMake Module Cogs (3-Rail)            | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] bind_std (B.1.1..2) | [B.2] add_probe (B.2.1) | [B.3] WHY & Contract             || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Composable Module Cog Map (class=cmake_body.module | B.1..B.K-1 -> B.K) | Z=0 MAP ]----+ || [MIN/REQ] B.0   ||
# || | - [class]  cmake_body.module : Reusable CMake `function(...)` cogs emitting explicit 4-state Body 3rd-rail flags.| || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   omnicode_template_bind_std  : Guards dialect/target & binds `C_EXTENSIONS OFF`.  | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> omnicode_template_add_probe : Guards source path, binds [B.1] & registers CTest. | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud WHY & Contract      : Exports `OMNI_TEMPLATE_MOD_BODY_T4` -> Block 4.    | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Standard Lock & Strict Warning Cog (4-State Guarded) | Z=0 BIND_COG ]----------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Validates target & dialect domain (`99;11;17;23`), binds `C_EXTENSIONS OFF` & applies `-Werror`.     | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Rejecting out-of-domain dialects (`NULL:TRIPWIRE`) & missing targets (`-1:THROW`) builds Body 3rdRail| || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Defines `omnicode_template_bind_std(target_name std_val)` emitting `OMNI_TEMPLATE_MOD_LAST_T4`.      | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Domain Guard, Language Standard & Extensions-OFF Lock ]--------------------------------------------- | || [B.1.1] DIALECT ||
# || | - - [ Group B.1.1.a: Standard Guard & Target Properties ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: omnicode_template_bind_std locks ISO C standard (99|11|17|23) & strict -Werror wall.                           # | || [B.1] DOC_FN1   ||
#   Parameters: target_name - existing CMake target; std_val - ISO C standard (99|11|17|23).                          # | || [B.1] DOC_FN2   ||
#   Outputs: PARENT_SCOPE OMNI_TEMPLATE_MOD_LAST_T4 & OMNI_TEMPLATE_MOD_LAST_DAR.                                     # | || [B.1] DOC_FN3   ||
#   Invariants: Never calls FATAL_ERROR directly; sets C_EXTENSIONS OFF & links interface.                            # | || [B.1] DOC_FN4   ||
#   DAR: [E-LANG-0504 | Halt] on bogus dialect; [E-LANG-0502 | Rollback] on missing target.                           # | || [B.1] DOC_FN5   ||
function(omnicode_template_bind_std target_name std_val)                                                              # | || [B.1] FN_BIND   ||
    if(NOT "${std_val}" MATCHES "^(99|11|17|23)$")                                                                    # | || [B.1.1] CHK_STD ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                   # | || [B.1.1] TRP_STD ||
        set(OMNI_TEMPLATE_MOD_LAST_DAR "B.1.1:invalid_c_std" PARENT_SCOPE)                                            # | || [B.1.1] DAR_STD ||
        return()                                                                                                      # | || [B.1.1] RET_STD ||
    endif()                                                                                                           # | || [B.1.1] END_STD ||
    if(NOT TARGET "${target_name}")                                                                                   # | || [B.1.1] CHK_TGT ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                        # | || [B.1.1] THW_TGT ||
        set(OMNI_TEMPLATE_MOD_LAST_DAR "B.1.1:missing_target" PARENT_SCOPE)                                           # | || [B.1.1] DAR_TGT ||
        return()                                                                                                      # | || [B.1.1] RET_TGT ||
    endif()                                                                                                           # | || [B.1.1] END_TGT ||
    set_target_properties(                                                                                            # | || [B.1.1] SETPROP ||
        "${target_name}"                                                                                              # | || [B.1.1] TGT_P   ||
        PROPERTIES                                                                                                    # | || [B.1.1] PROPS   ||
            C_STANDARD "${std_val}"                                                                                   # | || [B.1.1] C_STD   ||
            C_STANDARD_REQUIRED ON                                                                                    # | || [B.1.1] C_REQ   ||
            C_EXTENSIONS OFF                                                                                          # | || [B.1.1] NO_EXT  ||
    )                                                                                                                 # | || [B.1.1] END_P   ||
# || | ---[ B.1.2: Interface Target Linkage & Physical `-Werror` Wall ]------------------------------------------------ | || [B.1.2] WALL    ||
# || | - - [ Group B.1.2.a: Target Linking & Strict Flag Wall ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.2.a   ||
    if(TARGET omnicode_template)                                                                                      # | || [B.1.2] IF_IF   ||
        target_link_libraries("${target_name}" PRIVATE omnicode_template)                                             # | || [B.1.2] LINK_IF ||
    endif()                                                                                                           # | || [B.1.2] END_IF  ||
    target_compile_options("${target_name}" PRIVATE ${OMNI_BASE_STRICT_FLAGS})                                        # | || [B.1.2] STRICT  ||
    set(OMNI_TEMPLATE_MOD_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                            # | || [B.1.2] OK_BIND ||
    set(OMNI_TEMPLATE_MOD_LAST_DAR "" PARENT_SCOPE)                                                                   # | || [B.1.2] CLR_DAR ||
endfunction()                                                                                                         # | || [B.1.2] END_FN  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Composable Executable Probe Factory Cog (4-State) | Z=0 FACTORY_COG ]------------------+ || [STD] B.2 PROBE ||
# || | DOC: WHAT - Checks source file existence, builds probe executable, invokes `[B.1]` & registers CTest entry.      | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Returning `-1:THROW` on missing sources lets Block 4/5 localize broken probes without abrupt aborts. | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Validates source path & `[B.1]` signal inside `B.2.1`, keeping `OMNI_TEMPLATE_MOD_BODY_T4` current.  | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Source Check, Target Assembly & CTest Binding ]----------------------------------------------------- | || [B.2.1] ASSEMBLE||
# || | - - [ Group B.2.1.a: Probe Executable & CTest Registration ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: omnicode_template_add_probe creates a C probe executable, binds std, and adds CTest.                           # | || [B.2.1] DOC_PR1 ||
#   Parameters: probe_name - target/test name; probe_src - rel source path; std_val - ISO C std.                      # | || [B.2.1] DOC_PR2 ||
#   Outputs: PARENT_SCOPE OMNI_TEMPLATE_MOD_LAST_T4 & OMNI_TEMPLATE_MOD_LAST_DAR.                                     # | || [B.2.1] DOC_PR3 ||
#   Invariants: Guards empty args & missing source paths before calling add_executable/add_test.                      # | || [B.2.1] DOC_PR4 ||
#   DAR: [E-LANG-0504 | Halt] on empty args; [E-LANG-0502 | Rollback] on missing probe source.                        # | || [B.2.1] DOC_PR5 ||
function(omnicode_template_add_probe probe_name probe_src std_val)                                                    # | || [B.2.1] FN_PRB  ||
    if(NOT probe_name OR NOT probe_src)                                                                               # | || [B.2.1] CHK_ARG ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "NULL:TRIPWIRE" PARENT_SCOPE)                                                   # | || [B.2.1] TRP_ARG ||
        return()                                                                                                      # | || [B.2.1] RET_ARG ||
    endif()                                                                                                           # | || [B.2.1] END_ARG ||
    set(_src_abs "${CMAKE_CURRENT_SOURCE_DIR}/${probe_src}")                                                          # | || [B.2.1] SRC_ABS ||
    if(NOT EXISTS "${_src_abs}")                                                                                      # | || [B.2.1] CHK_EX  ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "-1:THROW" PARENT_SCOPE)                                                        # | || [B.2.1] THW_EX  ||
        set(OMNI_TEMPLATE_MOD_LAST_DAR "B.2.1:missing_source" PARENT_SCOPE)                                           # | || [B.2.1] DAR_EX  ||
        return()                                                                                                      # | || [B.2.1] RET_EX  ||
    endif()                                                                                                           # | || [B.2.1] END_EX  ||
    add_executable("${probe_name}" "${_src_abs}")                                                                     # | || [B.2.1] ADD_EX  ||
    omnicode_template_bind_std("${probe_name}" "${std_val}")                                                          # | || [B.2.1] BIND    ||
    if(NOT OMNI_TEMPLATE_MOD_LAST_T4 STREQUAL "+1:CLEAR")                                                             # | || [B.2.1] CHK_BND ||
        set(OMNI_TEMPLATE_MOD_LAST_T4 "${OMNI_TEMPLATE_MOD_LAST_T4}" PARENT_SCOPE)                                    # | || [B.2.1] FWD_T4  ||
        return()                                                                                                      # | || [B.2.1] RET_BND ||
    endif()                                                                                                           # | || [B.2.1] END_BND ||
    add_test(NAME "${probe_name}" COMMAND "${probe_name}" ${ARGN})                                                    # | || [B.2.1] ADD_TST ||
    set(OMNI_TEMPLATE_MOD_LAST_T4 "+1:CLEAR" PARENT_SCOPE)                                                            # | || [B.2.1] OK_PRB  ||
endfunction()                                                                                                         # | || [B.2.1] END_PRB ||
set(OMNI_TEMPLATE_MOD_BODY_T4 "+1:CLEAR")                                                                             # | || [B.2.1] BODY_T4 ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Turns helper functions into safe building blocks that reject bad dialects or missing    : || [B.3] HUMAN     ||
# ||   :   files cleanly instead of crashing cryptically inside Ninja build rules.                                      : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Shows how `[MIN/REQ]` target-binding cogs and `[STD]` probe factories return      : || [B.3] INTERMED  ||
# ||   :   structured `*_LAST_T4` / `*_LAST_DAR` states to parent callers instead of leaking raw `FATAL_ERROR` exits.   : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Activates `cmake_body.module` Body 3rd-Rail (`OMNI_TEMPLATE_MOD_BODY_T4`): || [B.3] ENGINE    ||
# ||   :   with domain tripwires, `-Werror` enforcement & zero `BUILD_TESTING` leakage ahead of Block 4 QA checks.      : || [B.3] ENGINE+   ||
# ||   : @body_contract class=cmake_body.module | archetype=operational | factory=omnicode_template_bind_std            : || [B.3] CONTRACT  ||
# ||   : @body_contract+ subsystems=2 | strict_link=true | no_leak=true | audience=tri | schema_tier=template_schema    : || [B.3] CONTRACT+ ||
# ||   : @body_contract+ subsections=3 | groups=3                                                                       : || [B.3] CONTR_3   ||
# ||   : Module CMake cogs & Body T4 rail sealed inside 143+1 cols; yielding baton to Block 4 configure QA verification.: || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
