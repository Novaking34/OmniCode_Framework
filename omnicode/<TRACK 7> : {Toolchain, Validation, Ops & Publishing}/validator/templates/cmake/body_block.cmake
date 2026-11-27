# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Composable CMake Factory Cogs | [Z:+1] BODY                 || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] bind_std | [B.2] add_probe | [B.3] Dual WHY & Body Contract                      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      ||                 ||
# || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]---------------------------+ || [B.0] ORG CHART ||
# || | - [B.1] [Square]   omnicode_template_bind_std  : Locks exact C dialect (`Extensions OFF`), links lib & `-Werror`.| || [B.0] ITEM_1    ||
# || | - [B.2] <Triangle> omnicode_template_add_probe : Composes executable target, binds [B.1] & registers `add_test`. | || [B.0] ITEM_2    ||
# || | - [B.3] {Circle}   Dual WHY & Contract         : Y=Body factory boundary before Z=(Audit+Closing) execution.     | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ B.1: [Square] Standard Lock & Strict Warning Cog | Z=0 BIND COG ]--------------------------------------------+ || [B.1] BIND_STD  ||
# ||   + - [ DOC: Pure Reusable Target Dialect & Strict Flag Binder ] - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Everyday: Applies strict compiler standards (`Extensions OFF`) and `-Werror` uniformly to any target.          : ||                 ||
# ||   : Systems : `function(omnicode_template_bind_std target_name std_val)` binding `${OMNI_BEDROCK_STRICT_FLAGS}`.   : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
function(omnicode_template_bind_std target_name std_val)                                                              # | || [B.1] FN_BIND   ||
    set_target_properties(                                                                                            # | || [B.1] SET_PROPS ||
        "${target_name}"                                                                                              # | || [B.1] TGT_PROP  ||
        PROPERTIES                                                                                                    # | || [B.1] PROPS_KW  ||
            C_STANDARD "${std_val}"                                                                                   # | || [B.1] C_STD     ||
            C_STANDARD_REQUIRED ON                                                                                    # | || [B.1] C_REQ     ||
            C_EXTENSIONS OFF                                                                                          # | || [B.1] C_EXT_OFF ||
    )                                                                                                                 # | || [B.1] PROPS_END ||
    target_link_libraries("${target_name}" PRIVATE omnicode_template)                                                 # | || [B.1] LINK_IF   ||
    target_compile_options("${target_name}" PRIVATE ${OMNI_BEDROCK_STRICT_FLAGS})                                     # | || [B.1] STRICT_OP ||
endfunction()                                                                                                         # | || [B.1] END_BIND  ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ B.2: <Triangle> Composable Executable Probe Factory Cog | Z=0 FACTORY COG ]----------------------------------+ || [B.2] ADD_PROBE ||
# ||   + - [ DOC: Target Assembly + Test Harness Composition ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Everyday: Builds a single test executable and registers it with CTest without repeating boilerplate flags.     : ||                 ||
# ||   : Systems : Calls `add_executable` + `omnicode_template_bind_std` + `add_test`; no top-level `BUILD_TESTING`.    : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
function(omnicode_template_add_probe probe_name probe_src std_val)                                                    # | || [B.2] FN_PROBE  ||
    add_executable("${probe_name}" "${CMAKE_CURRENT_SOURCE_DIR}/${probe_src}")                                        # | || [B.2] ADD_EXEC  ||
    omnicode_template_bind_std("${probe_name}" "${std_val}")                                                          # | || [B.2] BIND_CALL ||
    add_test(NAME "${probe_name}" COMMAND "${probe_name}" ${ARGN})                                                    # | || [B.2] ADD_TEST  ||
endfunction()                                                                                                         # | || [B.2] END_PROBE ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
# ||   : For Everyday Builders: Keeps reusable CMake gears cleanly separated here in Block 3 so Block 4's test loops    : || [B.3] HUMAN     ||
# ||   :   only invoke concise factory calls rather than repeating compiler settings.                                   : ||                 ||
# ||   : For Systems Programmers & Architects: Isolates `[PROTO] SYNTYNE` function cogs (`bind_std -> add_probe`) in    : || [B.3] ENGINE    ||
# ||   :   Y-Space with zero `if(BUILD_TESTING)` leakage and full `${OMNI_BEDROCK_STRICT_FLAGS}` link discipline.       : ||                 ||
# ||   : @body_contract archetype=operational | factory=omnicode_template_bind_std | strict_link=true | no_leak=true    : || [B.3] CONTRACT  ||
# ||   : CMake factory cogs sealed inside 143+1 cols; yielding cleanly to Block 4 CTest verification matrix.            : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# +=======================================================================================================================+===================+
