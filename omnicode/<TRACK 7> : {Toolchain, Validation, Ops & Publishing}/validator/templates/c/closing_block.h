// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | Sandwich Exec, Proof Card & Guard Pop) | Z=0 T4 OUTPUT PORT ]----------+ || [C.0] INDEX     ||
// || | - [class]  c_header : Polyglot C99..C23 + C++17..23 header port (pure-type headers mark C.1 [EXEC] [OMITTED]).  | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   : [EXEC] Sandwich-Effect is_ready/execute (C.1.1) & paired .c TU exec prototypes (C.1.2).   | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]: Safe-Stop 4 T4 Exits (+1/0/-1/NULL) & Triple-Rail reverse walk (Closing<--Audit<--Body).  | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] : Proof Card binding A.5, OMNI_* seal macros (C.3.1) & extern "C"/ASM closure (C.3.2).      | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] : Commit Law (pass_on | rest only) & honest class=c_header @closing_contract.               | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]: Dual-Audience WHY, 4 state witness statements, @scripture_third_key & EOF #endif pop.     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Header Execution & Paired .c Prototypes | Z=0 PLAY ]---------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Exposes audited header readiness/execute (C.1.1) and paired .c TU execution prototypes (C.1.2).     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect routes all execution through Block 4 triad_gate before committing Block 3 output.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 validates sinks & gates resolve_cfg; C.1.2 locks -Wmissing-prototypes parity with .c units.   | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || | ---[ C.1.1: Audited Inline Header Readiness & Sandwich-Effect Execution Facade ]------------------------------- | || [C.1.1] EXEC    ||
/** @brief Return true when header self-audit and edge probe both return PROCEED. @return Ready. */                  // | || [C.1.1] DOC_RDY ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool omni_template_is_ready(void) OMNI_NOEXCEPT {                     // | || [C.1.1] FN_RDY  ||
  return (omni_template_self_audit() == OMNI_TMPL_PROCEED)                                                           // | || [C.1.1] RDY_SA  ||
      && (omni_template_edge_probe() == OMNI_TMPL_PROCEED);                                                        // ==| || [C.1.1] RDY_EDG ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Execute audited header config resolution through Block 4 triad gate into caller sinks.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback ladder).
 * @param[out] out_cfg Non-null, non-aliasing sink receiving normalized configuration on clear.
 * @param[out] out_src Non-null, non-aliasing sink receiving Data/Config/Fallback provenance tag.
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_template_status                                         // | || [C.1.1] RET_EX  ||
omni_template_execute(                                                                                               // | || [C.1.1] FN_EX   ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [C.1.1] P_CFG   ||
    omnicode_template_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] P_OUT   ||
    omnicode_template_source_t *OMNI_RESTRICT out_src                                                                // | || [C.1.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] EX_OPEN ||
  enum omnicode_template_status triad_st;                                                                            // | || [C.1.1] ST_VAR  ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [C.1.1] SNK_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.1.1] SNK_BAD ||
  }                                                                                                                  // | || [C.1.1] SNK_END ||
  triad_st = omni_template_triad_gate(cfg);                                                                        // ==| || [C.1.1] GATE_IN ||
  if (triad_st < OMNI_TMPL_AWAIT) {                                                                                  // | || [C.1.1] HLT_CHK ||
    return triad_st;                                                                                                 // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  return omni_template_resolve_cfg(cfg, out_cfg, out_src);                                                         // ==| || [C.1.1] EX_RUN  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
// || | ---[ C.1.2: External Paired Translation-Unit Execution & Readiness Prototypes (Defined in .c) ]---------------- | || [C.1.2] TU_EXEC ||
/** @brief Return true when paired .c TU self-audit and edge probe return PROCEED. @return Ready. */                 // | || [C.1.2] DOC_URD ||
OMNI_NODISCARD bool omni_template_unit_is_ready(void) OMNI_NOEXCEPT;                                                 // | || [C.1.2] FN_URD  ||
/**
 * @brief Execute audited paired .c batch clamping through TU triad gate into caller sink.
 * @param[in] cfg Caller-validated configuration record pointer (must not be OMNI_NULL).
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Non-null, non-aliasing sink receiving bounded item count on clear.
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.2] DOC_UEX ||
OMNI_NODISCARD enum omnicode_template_status                                                                         // | || [C.1.2] RET_UEX ||
omni_template_unit_execute(                                                                                          // | || [C.1.2] FN_UEX  ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [C.1.2] P_UCFG  ||
    uint32_t requested_items,                                                                                        // | || [C.1.2] P_UREQ  ||
    uint32_t *OMNI_RESTRICT out_clamped                                                                              // | || [C.1.2] P_UOUT  ||
) OMNI_NOEXCEPT;                                                                                                     // | || [C.1.2] END_UEX ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Triple-Rail Diagnostics | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and Triple-Rail reverse-walk rules across Closing/Audit/Body.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps C.1 verdicts deterministically to T4 exits & bounds reverse walks at the Block 2/1 ruler.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ]------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - proceed_pos1  : +1:PROCEED   -> triad_gate & resolve_cfg clear with explicit caller Data configuration.       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> healthy fallback equilibrium (OMNI_NULL or degraded tier holds cleanly).      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches null sink, bad rev, or MAX+1. | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks for Operator.   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Top-Down / Bottom-Up Triple-Rail Diagnostics (Closing <-- Audit <-- Body) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - rail_mode     : triple_rail  -> Forward: Body --> Audit --> Closing | Reverse: Closing <-- Audit <-- Body.    | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Canonical Seal Macros & Polyglot Extern-C Closure | Z=0 RECORD ]------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds B.1..B.3 + Block 4 A.5 Proof Sheet into Proof Card, seals header macros & pops extern "C".    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Closes every O.2 linkage envelope deterministically before C.4 commit & EOF header guard closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins Proof Card + OMNI_* seal macros; C.3.2 pops extern "C" under !__ASSEMBLER__ && C++.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Canonical Header Identity Seal Macros ]--------------------------------------- | || [C.3.1] CARD_HD ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
/** @brief Canonical stable module identifier string sealing this Track N polyglot header. */                        // | || [C.3.1] DOC_ID  ||
#define OMNI_TEMPLATE_HEADER_ID "omnicode.trackN.layer.module.h"                                                     // | || [C.3.1] HDR_ID  ||
/** @brief Compile-time marker confirming all 5 Blocks of this header reached Block 5 closure. */                    // | || [C.3.1] DOC_SL  ||
#define OMNI_TEMPLATE_SEALED 1                                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C & Assembler Firewall Closure (Opened in O.2) ]----------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] EX_IF   ||
}                                                                                                                    // | || [C.3.2] EX_CL   ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] EX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - + || [C.4] COMMIT    ||
// ||   : Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.    : || [C.4] CMT_LAW   ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | guard_close=true | extern_c_close=true | t4_state=+1:PROCEED        : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_positions=4 | triple_rail=true | proof_bound=true | lifecycle=inline_exec               : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | zero_heap=true                   : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ omni_null=true | no_leak=true                                                              : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Routes all running header calls through safety checks first, closes linkage cleanly,   : || [C.5] HUMAN     ||
// ||   :   and leaves four plain outcomes so callers always know whether work proceeded, waited, backed off, or froze. : || [C.5] HUMAN+    ||
// ||   : For Systems Programmers & Consumers: Polyglot C99..C23 + C++17..C++23 Block 5 port hosting Sandwich-Effect    : || [C.5] ENGINE    ||
// ||   :   inline execute/is_ready, paired .c TU prototypes, Triple-Rail Proof Card, extern "C" pop & EOF #endif.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Self-audit, edge probe & triad gate clear; caller sinks commit live.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback ladder holds calmly at rest with zero memory allocation or panic. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad sink/rev/bounds.      : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken invariant or Double HALT locks header execution for Operator check. : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACKN_MODULE_TEMPLATE_H */
