// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_closing.sub_orchestrator | 20B Card, Re-Entrant Seal & Pop) | Z=0 T4 PORT ]-----+ || [C.0] INDEX     ||
// || | - [class]  c_closing.sub_orchestrator : Split-guard subfolder closing port (CLOSE_H + re-entrant SEALED macro). | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] Once-guarded CLOSE_H 20B Flight Card, is_ready & execute facade (C.1.1). | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits (+1/0/-1/NULL) & Double/Triple-Rail reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card, re-entrant SEALED refresh (C.3.1) & balanced extern "C" pop (C.3.2).| || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Commit Law (pass_on | rest only) & honest c_closing.sub_orchestrator contract.  | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices & @scripture_third_key seal.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Once-Guarded 20B Flight Card, Readiness & Execution Facade | Z=0 PLAY ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B stack Flight Card carrying uint16_t baton_mask, is_ready & audited execute facade.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Wrapping C.1 inside CLOSE_H prevents redefinition on re-entry while keeping Block 4 gates mandatory.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 builds atomic 20B Flight Card + is_ready + execute; baton_mask earns active uint16_t bits.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_CLOSE_H                                                                             // | || [C.1] CLS_IF    ||
/** @brief Once-guard locking sub-orchestrator Flight Card, readiness & execute funcs. */                            // | || [C.1] DOC_CLS   ||
#define OMNICODE_TRACKN_SUB_ORCH_CLOSE_H                                                                           // ==| || [PIN] CLOSE_GRD ||
// || | ---[ C.1.1: Audited Inline 20B Flight Card, Readiness & Execution Facade ([STD]) ]----------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Atomic Stack POD Flight Card & Sandwich Execution ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** @brief Return true when sub-orchestrator self-audit & edge probe pass. @return Ok. */                            // | || [C.1.1] DOC_RDY ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool omni_sub_orch_is_ready(void) OMNI_NOEXCEPT {                     // | || [C.1.1] FN_RDY  ||
  return (omni_sub_orch_self_audit() == OMNI_SO_PROCEED)                                                             // | || [C.1.1] RDY_SA  ||
      && (omni_sub_orch_edge_probe() == OMNI_SO_PROCEED);                                                          // ==| || [C.1.1] RDY_EDG ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Synthesize zero-padding 20B stack Flight Card with uint16_t earned leaf baton mask.
 * @param[in] mask Active or requested uint16_t leaf bitmask to witness for DAG coherence.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback ladder).
 * @param[out] out_card Non-null, non-aliasing stack destination receiving the 20B Flight Card.
 * @return OMNI_SO_PROCEED (+1), AWAIT (0 subset/fallback), ROLLBACK (-1), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_FC  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                         // | || [C.1.1] RET_FC  ||
omni_sub_orch_flight_card(                                                                                           // | || [C.1.1] FN_FC   ||
    uint16_t mask,                                                                                                   // | || [C.1.1] P_FMSK  ||
    const omnicode_sub_orch_cfg_t *cfg,                                                                              // | || [C.1.1] P_FCFG  ||
    omnicode_sub_orch_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] P_FCRD  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FC_OPEN ||
  omnicode_sub_orch_cfg_t norm = OMNI_SUB_ORCH_DEFAULT_CFG;                                                          // | || [C.1.1] FC_NORM ||
  omnicode_sub_orch_source_t src = OMNI_SO_SRC_FALLBACK;                                                             // | || [C.1.1] FC_SRC  ||
  omnicode_sub_orch_flight_card_t card;                                                                              // | || [C.1.1] FC_LOC  ||
  enum omnicode_sub_orch_status triad_st;                                                                            // | || [C.1.1] FC_TST  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] FC_NCK  ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.1.1] FC_NRT  ||
  }                                                                                                                  // | || [C.1.1] FC_NEN  ||
  triad_st = omni_sub_orch_triad_gate(mask, cfg);                                                                  // ==| || [C.1.1] FC_GATE ||
  if (triad_st >= OMNI_SO_AWAIT) {                                                                                   // | || [C.1.1] FC_RESI ||
    (void)omni_sub_orch_resolve_cfg(cfg, &norm, &src);                                                               // | || [C.1.1] FC_RESC ||
  }                                                                                                                  // | || [C.1.1] FC_RESE ||
  card.rev_tag = norm.version_tag;                                                                                   // | || [C.1.1] FC_REV  ||
  card.active_cap = norm.target_cap;                                                                                 // | || [C.1.1] FC_CAP  ||
  card.baton_mask = (triad_st >= OMNI_SO_AWAIT) ? mask : (uint16_t)OMNI_U_CONST(0);                                  // | || [C.1.1] FC_BTN  ||
  card.last_err = (triad_st >= OMNI_SO_AWAIT)                                                                        // | || [C.1.1] FC_ER1  ||
      ? (uint16_t)OMNI_SUB_ORCH_ERR_OK                                                                               // | || [C.1.1] FC_ER2  ||
      : ((triad_st == OMNI_SO_HALT) ? (uint16_t)OMNI_SUB_ORCH_ERR_TRIPWIRE                                           // | || [C.1.1] FC_ER3  ||
          : (omni_sub_orch_mask_coherent(mask) ? (uint16_t)OMNI_SUB_ORCH_ERR_CORRIDOR                                // | || [C.1.1] FC_ER4  ||
              : (uint16_t)OMNI_SUB_ORCH_ERR_DAG_MASK));                                                              // | || [C.1.1] FC_ER5  ||
  card.cpi_rail = (triad_st == OMNI_SO_PROCEED)                                                                      // | || [C.1.1] FC_CP1  ||
      ? (int8_t)OMNI_SO_CPI_CLEAR                                                                                    // | || [C.1.1] FC_CP2  ||
      : ((triad_st == OMNI_SO_AWAIT) ? (int8_t)OMNI_SO_CPI_AWAIT                                                     // | || [C.1.1] FC_CP3  ||
          : ((triad_st == OMNI_SO_HALT) ? (int8_t)OMNI_SO_CPI_TRIP : (int8_t)OMNI_SO_CPI_THROW));                    // | || [C.1.1] FC_CP4  ||
  card.si_rail = (int8_t)triad_st;                                                                                   // | || [C.1.1] FC_SI   ||
  card.final_t4 = (int8_t)triad_st;                                                                                  // | || [C.1.1] FC_T4   ||
  card.provenance = (uint8_t)src;                                                                                    // | || [C.1.1] FC_PRV  ||
  card.sec1_ok = (uint8_t)OMNI_U_CONST(1);                                                                           // | || [C.1.1] FC_S1   ||
  card.sec2_ok = (omni_sub_orch_self_audit() == OMNI_SO_PROCEED)                                                     // | || [C.1.1] FC_S2A  ||
      ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                                                         // | || [C.1.1] FC_S2B  ||
  card.sec3_ok = (triad_st >= OMNI_SO_AWAIT) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                  // | || [C.1.1] FC_S3   ||
  card.sec4_ok = (omni_sub_orch_edge_probe() == OMNI_SO_PROCEED)                                                     // | || [C.1.1] FC_S4A  ||
      ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                                                         // | || [C.1.1] FC_S4B  ||
  *out_card = card;                                                                                                  // | || [C.1.1] FC_WRT  ||
  return triad_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/**
 * @brief Execute audited sub-orchestrator config resolution through Block 4 triad gate.
 * @param[in] mask Active or requested uint16_t leaf bitmask to verify for DAG coherence.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback ladder).
 * @param[out] out_cfg Non-null, non-aliasing sink receiving normalized 8B configuration.
 * @param[out] out_src Non-null, non-aliasing sink receiving 4-state provenance tag (0..3).
 * @return OMNI_SO_PROCEED (+1), AWAIT (0 subset/fallback), ROLLBACK (-1), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                         // | || [C.1.1] RET_EX  ||
omni_sub_orch_execute(                                                                                               // | || [C.1.1] FN_EX   ||
    uint16_t mask,                                                                                                   // | || [C.1.1] P_MSK   ||
    const omnicode_sub_orch_cfg_t *cfg,                                                                              // | || [C.1.1] P_CFG   ||
    omnicode_sub_orch_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] P_OUT   ||
    omnicode_sub_orch_source_t *OMNI_RESTRICT out_src                                                                // | || [C.1.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] EX_OPEN ||
  enum omnicode_sub_orch_status triad_st;                                                                            // | || [C.1.1] ST_VAR  ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [C.1.1] SNK_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.1.1] SNK_BAD ||
  }                                                                                                                  // | || [C.1.1] SNK_END ||
  triad_st = omni_sub_orch_triad_gate(mask, cfg);                                                                  // ==| || [C.1.1] GATE_IN ||
  if (triad_st < OMNI_SO_AWAIT) {                                                                                    // | || [C.1.1] HLT_CHK ||
    return triad_st;                                                                                                 // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  (void)omni_sub_orch_resolve_cfg(cfg, out_cfg, out_src);                                                            // | || [C.1.1] EX_RUN  ||
  return triad_st;                                                                                                 // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_CLOSE_H */                                                                      // ==| || [C.1] CLS_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and Double/Triple-Rail reverse-walk rules across B3..B5.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps C.1 verdicts deterministically to T4 exits & bounds reverse walks at the Block 2/1 ruler.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & Macro/Micro Pairing ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed_pos1  : +1:PROCEED   -> full uint16_t leaf mask + explicit Data cfg verified cleanly through triad.   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> coherent selective subset or survival fallback holds calmly in equilibrium.   | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches incoherent DAG or bad cfg.    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks for Operator.   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse-Walk Diagnostics ([STD]) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - - [ Group C.2.2.a: Forward/Reverse Diagnostic Rails ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
// || | - rail_mode     : double_rail + triple_rail -> Macro CPI- <-> Micro -SI & Closing <-- Audit <-- Body walk.      | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Re-Entrant Seal Refresh & Extern-C Closure | Z=0 RECORD ]-------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds A.5 Proof Sheet, refreshes re-entrant OMNI_SUB_ORCH_SEALED & pops per-entry extern "C".       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Re-entrant #undef/#define SEALED tracks the latest active mask while balancing O.2 extern "C" 1:1.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 seals HEADER_ID once and refreshes SEALED; C.3.2 closes extern "C" on every include pass.     | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Re-Entrant Sub-Orchestrator Seal Macros ([MIN/REQ]) ]------------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding, Header ID & Re-Entrant Seal Refresh ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
#ifndef OMNI_SUB_ORCH_HEADER_ID                                                                                      // | || [C.3.1] IF_ID   ||
/** @brief Canonical stable identifier string sealing this Track N split-guard sub-orchestrator. */                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SUB_ORCH_HEADER_ID "omnicode.trackN.layer.sub_orch.h"                                                   // | || [C.3.1] HDR_ID  ||
#endif /* OMNI_SUB_ORCH_HEADER_ID */                                                                                 // | || [C.3.1] EIF_ID  ||
#ifdef OMNI_SUB_ORCH_SEALED                                                                                          // | || [C.3.1] IF_SL   ||
#undef OMNI_SUB_ORCH_SEALED                                                                                          // | || [C.3.1] UND_SL  ||
#endif /* OMNI_SUB_ORCH_SEALED */                                                                                    // | || [C.3.1] EIF_SL  ||
/** @brief Re-entrant compile-time seal confirming latest pass reached Block 5 closure. */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_SUB_ORCH_SEALED 1                                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Balanced Polyglot Extern-C & Assembler Closure (Opened in O.2) ([MIN/REQ]) ]----------------------- | || [C.3.2] CPP_ASM ||
// || | - - [ Group C.3.2.a: Per-Entry Extern-C & Assembler Guard Pop ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.2.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] EX_IF   ||
}                                                                                                                    // | || [C.3.2] EX_CL   ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] EX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - + || [C.4] COMMIT    ||
// ||   : Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.    : || [C.4] CMT_LAW   ||
// ||   : @closing_contract class=c_closing.sub_orchestrator | archetype=split_orchestrator | role=sub_orchestrator     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ seal_macro=true | readiness_probe=true | flight_card=true | guard_close=true               : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ extern_c_close=true | t4_state=+1:PROCEED | t4_positions=4 | double_rail=true              : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ triple_rail=true | proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=5 | groups=5                      : || [C.4] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Routes subfolder calls through safety checks, records active leaves on a 20B Card,     : || [C.5] HUMAN     ||
// ||   :   and lets repeated includes add more leaves cleanly without collisions or wasted compile work.               : || [C.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs once-guarded CLOSE_H execution with re-entrant OMNI_SUB_ORCH_SEALED and    : || [C.5] INTERMED  ||
// ||   :   balanced per-entry extern "C" closure across 4-level Subsection->Group rooms at `+1:STANDARD`.              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Class B split-guard Block 5 port emitting uint16_t earned baton masks   : || [C.5] ENGINE    ||
// ||   :   in 20B stack Flight Cards for O(1) cross-ladder handoff to parent floor trunks and downstream consumers.    : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Full uint16_t mask, self-audit & triad clear; 20B Flight Card commits.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Coherent selective leaf subset or fallback ladder rests calmly at 0:AWAIT. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates incoherent DAG or cfg.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken invariant or Double HALT locks sub-orchestrator for Operator check. : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
