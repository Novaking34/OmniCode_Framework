// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, T4 SWITCH & 3RD KEY | AUDIT --> CLOSING          | [Z:+1] CLOSE          || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] Seal & T4 | [C.3] Polyglot Close | [C.4] WHY | [C.5] 3rd Key        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Exec Procedures             : omni_template_execute() (main() in .c, or [OMITTED] if pure).      | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_TEMPLATE_HEADER_ID, 4 T4 states (+1/0/-1/NULL) & consumers.   | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Matches opening_block.h O.2 cleanly ([OMITTED] on pure .c units).  | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off, @closing_contract & zero Block 1..4 leakage.    | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Derived @scripture_third_key; final #endif at logical EOF.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Live Audit-Gated Execution Procedure & Entrypoints | Z=0 EXEC ]---------------------------------+ || [C.1] EXEC      ||
// ||   + - [ DOC: Stack-Only Sandwich-Effect Audited Execution Procedure ] - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Checks safety gates first and then writes clean normalized config settings into caller storage.     : ||                 ||
// ||   : Systems : Invokes Block 4 omni_template_triad_gate() before Block 3 omni_template_normalize_cfg() cleanly.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_EXEC1   ||
/// @brief Execute Block 4 triad verification and write normalized Block 3 config to out_cfg.                        // | || [C.1] DOC_EX1   ||
/// @note Everyday: Checks safety gates first and writes clean normalized config settings safely.                    // | || [C.1] DOC_EX2   ||
/// @note Systems: Block 5 [EXEC] Sandwich Effect calling triad_gate & normalize_cfg cleanly.                        // | || [C.1] DOC_EX3   ||
/// @param[in] cfg Optional caller template config pointer (may be OMNI_NULL for fallback).                          // | || [C.1] DOC_EX4   ||
/// @param[out] out_cfg Caller-owned non-null destination receiving normalized config POD.                           // | || [C.1] DOC_EX5   ||
/// @return Quad-state T4 outcome (+1 PROCEED, 0 AWAIT fallback, -1 ROLLBACK, or -2 HALT).                           // | || [C.1] DOC_EX6   ||
/// @retval OMNI_TMPL_PROCEED (+1): Triad passed on explicit input and out_cfg populated.                            // | || [C.1] DOC_EX7   ||
/// @retval OMNI_TMPL_AWAIT (0): Fallback defaults normalized safely into out_cfg.                                   // | || [C.1] DOC_EX8   ||
/// @retval OMNI_TMPL_ROLLBACK (-1): out_cfg is OMNI_NULL or input validation failed.                                // | || [C.1] DOC_EX9   ||
/// @retval OMNI_TMPL_HALT (-2): Runtime tripwire gate failed inside omni_template_self_audit.                       // | || [C.1] DOC_EX10  ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [C.1] FN_EX1    ||
omni_template_execute(const omnicode_template_cfg_t *cfg,                                                            // | || [C.1] FN_EX2    ||
                      omnicode_template_cfg_t *out_cfg) OMNI_NOEXCEPT {                                              // | || [C.1] FN_EX3    ||
  enum omnicode_template_status gate;                                                                                // | || [C.1] EX_VAR    ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1] EX_NULL   ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.1] EX_RB     ||
  }                                                                                                                  // | || [C.1] EX_ENDN   ||
  /* Sandwich Effect: clear Block 4 triad gate before storing normalized Block 3 output. */                          // | || [C.1] WHY_SAND  ||
  gate = omni_template_triad_gate(cfg);                                                                              // | || [C.1] EX_GATE   ||
  if (gate == OMNI_TMPL_ROLLBACK || gate == OMNI_TMPL_HALT) {                                                        // | || [C.1] EX_CHK    ||
    return gate;                                                                                                     // | || [C.1] EX_ERR    ||
  }                                                                                                                  // | || [C.1] EX_ENDC   ||
  *out_cfg = omni_template_normalize_cfg(cfg);                                                                       // | || [C.1] EX_STORE  ||
  return gate;                                                                                                       // | || [C.1] EX_RET    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_EXEC2   ||
// || | NOTE (Drivers & Pure Headers): Drivers place int main(void) here; pure-type headers mark [OMITTED].             | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
// ||   + - [ DOC: Canonical Module Identity & Quad-State Switch Positions ] - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Stamps the final module badge and spells out all four outcomes before any downstream file reads it. : ||                 ||
// ||   : Systems : Pairs OMNI_TEMPLATE_HEADER_ID with all 4 T4 states; zero static_assert/tripwire or alloc leakage.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Canonical dot-separated module identity macro matching Block 1 @id. */                                    // | || [C.2] DOC_ID    ||
#define OMNI_TEMPLATE_HEADER_ID "omnicode.trackN.module.template.h"                                                  // | || [C.2] SEAL_ID   ||
/** @brief Canonical active module seal flag (1U). */                                                                // | || [C.2] DOC_FLG   ||
#define OMNI_TEMPLATE_SEALED OMNI_U_CONST(1)                                                                         // | || [C.2] SEAL_FLAG ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD header: C99..C23 + C++20..23 + ASM clean, self_audit passed )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean skeleton 0:MINIMAL or -1:OUTDATED transition pending downstream uplift )      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing bounds, leaked Block 1..4 checks, or dishonest @closing_contract detected ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupt ABI invariant, missing companion gate, or hardware sentinel fault )         | || [C.2] POS_4     ||
// || | - batons   : metadata_block.h | opening_block.h | body_block.h | audit_block.h | Track 0..7 consumers           | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure (C.3 [OMITTED] on pure .c units) | Z=0 CLOSURE ]--------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3] EXTERN_IF ||
}                                                                                                                    // | || [C.3] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C.3] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || | NOTE ([OMITTED]): Pure .c implementation files without extern "C" mark C.3 [OMITTED] (guard_close=omitted).     | || [C.3] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Runs audited work cleanly, seals the file with clear limits, and states all 4 choices. : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Hosts C.1 [EXEC], closes extern "C" & leaks zero Block 1..4 checks.      : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] THIRD_REF ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACKN_MODULE_TEMPLATE_H */