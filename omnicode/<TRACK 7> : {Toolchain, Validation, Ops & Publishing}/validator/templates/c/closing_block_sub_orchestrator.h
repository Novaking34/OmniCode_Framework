// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_closing.sub_orchestrator | 20B Card, Re-Entrant Seal & Pop) | Z=0 T4 PORT ]-----+ || [C.0] INDEX     ||
// || | - [class]  c_closing.sub_orchestrator : Split-guard subfolder closing port (CLOSE_H + re-entrant SEALED macro). | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] Once-guarded CLOSE_H 20B Flight Card, is_ready & execute facade (C.1.1). | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits + once-guarded Double-Rail & Tryte5 projector functions.   | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card, re-entrant SEALED refresh (C.3.1) & balanced extern "C" pop (C.3.2).| || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Executable `can_commit` / `commit_cfg` gate & c_closing.sub_orchestrator rules. | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices & @scripture_third_key seal.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Once-Guarded 20B Flight Card, Readiness & Execution Facade | Z=0 PLAY ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B stack Flight Card carrying uint16_t baton_mask, is_ready & audited execute facade.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Wrapping C.1 inside CLOSE_H prevents redefinition on re-entry while keeping Block 4 gates mandatory.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 builds atomic 20B Flight Card + is_ready + execute; baton_mask earns active uint16_t bits.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_CLOSE_H                                                                             // | || [C.1] CLS_IF    ||
/**
 * @brief Once-guard locking sub-orchestrator Flight Card, readiness & execute functions.
 * @note Invariant: Ensures inline Block 5 `C.1` definitions emit once per translation unit.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` guards Block 5 re-entry.
 */                                                                                                                  // | || [C.1] DOC_CLS   ||
#define OMNICODE_TRACKN_SUB_ORCH_CLOSE_H                                                                           // ==| || [PIN] CLOSE_GRD ||
// || | ---[ C.1.1: Audited Inline 20B Flight Card, Readiness & Execution Facade ([STD]) ]----------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Atomic Stack POD Flight Card & Sandwich Execution ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * @brief Return true iff Block 4 A.5 `omni_sub_orch_proof_sheet` earns a non-zero baton (`1x`).
 * @return True on coherent full-mask equilibrium; false on DAG or tripwire fault.
 */                                                                                                                  // | || [C.1.1] DOC_RDY ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool omni_sub_orch_is_ready(void) OMNI_NOEXCEPT {                     // | || [C.1.1] FN_RDY  ||
  const omnicode_sub_orch_proof_sheet_t ps =                                                                         // | || [C.1.1] RDY_SA  ||
      omni_sub_orch_proof_sheet((uint16_t)OMNI_SUB_ORCH_MASK_ALL, OMNI_NULL);                                        // | || [C.1.1] RDY_PS  ||
  return ps.earned_baton != OMNI_U_CONST(0);                                                                       // ==| || [C.1.1] RDY_EDG ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Synthesize zero-padding 20B stack Flight Card once (`1x`) from Block 4 A.5 Proof Sheet.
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
  omnicode_sub_orch_proof_sheet_t ps;                                                                                // | || [C.1.1] FC_PS   ||
  bool ready;                                                                                                        // | || [C.1.1] FC_RDY  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] FC_NCK  ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.1.1] FC_NRT  ||
  }                                                                                                                  // | || [C.1.1] FC_NEN  ||
  ps = omni_sub_orch_proof_sheet(mask, cfg);                                                                       // ==| || [C.1.1] FC_GATE ||
  ready = (ps.earned_baton != OMNI_U_CONST(0));                                                                      // | || [C.1.1] FC_RDYB ||
  if (ready && (omni_sub_orch_resolve_cfg(cfg, &norm, &src) < OMNI_SO_AWAIT)) {                                      // | || [C.1.1] FC_RESI ||
    ready = false;                                                                                                   // | || [C.1.1] FC_RESC ||
  }                                                                                                                  // | || [C.1.1] FC_RESE ||
  card.rev_tag = norm.version_tag;                                                                                   // | || [C.1.1] FC_REV  ||
  card.active_cap = norm.target_cap;                                                                                 // | || [C.1.1] FC_CAP  ||
  card.baton_mask = ready ? mask : (uint16_t)OMNI_U_CONST(0);                                                        // | || [C.1.1] FC_BTN  ||
  card.last_err = ps.escalation_code;                                                                                // | || [C.1.1] FC_ER1  ||
  card.cpi_rail = (ps.t4_verdict == (int8_t)OMNI_SO_PROCEED)                                                         // | || [C.1.1] FC_CP1  ||
      ? (int8_t)OMNI_SO_CPI_CLEAR                                                                                    // | || [C.1.1] FC_CP2  ||
      : ((ps.t4_verdict == (int8_t)OMNI_SO_AWAIT) ? (int8_t)OMNI_SO_CPI_AWAIT                                        // | || [C.1.1] FC_CP3  ||
          : ((ps.t4_verdict <= (int8_t)OMNI_SO_HALT)                                                                 // | || [C.1.1] FC_CP4A ||
              ? (int8_t)OMNI_SO_CPI_TRIP : (int8_t)OMNI_SO_CPI_THROW));                                              // | || [C.1.1] FC_CP4  ||
  card.si_rail = ps.t4_verdict;                                                                                      // | || [C.1.1] FC_SI   ||
  card.final_t4 = ps.t4_verdict;                                                                                     // | || [C.1.1] FC_T4   ||
  card.provenance = (uint8_t)src;                                                                                    // | || [C.1.1] FC_PRV  ||
  card.sec1_ok = (ps.sec1_verify > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                         // | || [C.1.1] FC_S1   ||
  card.sec2_ok = (ps.sec2_validate > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                       // | || [C.1.1] FC_S2A  ||
  card.sec3_ok = (ps.sec3_triad >= (int8_t)OMNI_SO_AWAIT)                                                            // | || [C.1.1] FC_S3A  ||
      ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                                                         // | || [C.1.1] FC_S3   ||
  card.sec4_ok = (ps.sec4_emerge > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                         // | || [C.1.1] FC_S4A  ||
  *out_card = card;                                                                                                  // | || [C.1.1] FC_WRT  ||
  return (enum omnicode_sub_orch_status)ps.t4_verdict;                                                             // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/**
 * @brief Execute audited sub-orchestrator config resolution via Block 4 A.5 Proof Sheet (`1x`).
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
  omnicode_sub_orch_proof_sheet_t ps;                                                                                // | || [C.1.1] ST_VAR  ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [C.1.1] SNK_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.1.1] SNK_BAD ||
  }                                                                                                                  // | || [C.1.1] SNK_END ||
  ps = omni_sub_orch_proof_sheet(mask, cfg);                                                                       // ==| || [C.1.1] GATE_IN ||
  if (ps.earned_baton == OMNI_U_CONST(0)) {                                                                          // | || [C.1.1] HLT_CHK ||
    return (enum omnicode_sub_orch_status)ps.t4_verdict;                                                             // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  if (omni_sub_orch_resolve_cfg(cfg, out_cfg, out_src) < OMNI_SO_AWAIT) {                                            // | || [C.1.1] EX_RUN  ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.1.1] EX_RB   ||
  }                                                                                                                  // | || [C.1.1] EX_REND ||
  return (enum omnicode_sub_orch_status)ps.t4_verdict;                                                             // ==| || [C.1.1] EX_RET  ||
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
#ifndef __ASSEMBLER__                                                                                                // | || [!] C2_ASM_ON   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_CLOSE_PROJ_H                                                                        // | || [C.2.2] PRJ_IF  ||
/**
 * @brief Once-guard locking sub-orchestrator `C.2` Double-Rail & Tryte5 projector helpers.
 * @note Invariant: Ensures safe-stop projector helpers compile once per translation unit.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` guards `C.2` projector re-entry.
 */                                                                                                                  // | || [C.2.2] DOC_PRJ ||
#define OMNICODE_TRACKN_SUB_ORCH_CLOSE_PROJ_H                                                                      // ==| || [PIN] PROJ_GRD  ||
/**
 * @brief Project a 20B sub-orchestrator Flight Card onto its Double-Rail posture label string.
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL maps safely to `"TRIP:HALT"`).
 * @return `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIP:HALT"`.
 */                                                                                                                  // | || [C.2.2] DOC_PRL ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline const char *                                                          // | || [C.2.2] RET_PRL ||
omni_sub_orch_project_rail_label(const omnicode_sub_orch_flight_card_t *card) OMNI_NOEXCEPT {                        // | || [C.2.2] FN_PRL  ||
  if ((card == OMNI_NULL) || (card->cpi_rail <= (int8_t)OMNI_SO_CPI_TRIP)                                            // | || [C.2.2] PRL_H1  ||
      || (card->final_t4 <= (int8_t)OMNI_SO_HALT)) {                                                                 // | || [C.2.2] PRL_H2  ||
    return "TRIP:HALT";                                                                                              // | || [C.2.2] PRL_HR  ||
  }                                                                                                                  // | || [C.2.2] PRL_HE  ||
  if (card->final_t4 == (int8_t)OMNI_SO_ROLLBACK) {                                                                  // | || [C.2.2] PRL_R   ||
    return "THROW:ROLLBACK";                                                                                         // | || [C.2.2] PRL_RR  ||
  }                                                                                                                  // | || [C.2.2] PRL_RE  ||
  if (card->final_t4 == (int8_t)OMNI_SO_AWAIT) {                                                                     // | || [C.2.2] PRL_A   ||
    return "CLEAR:AWAIT";                                                                                            // | || [C.2.2] PRL_AR  ||
  }                                                                                                                  // | || [C.2.2] PRL_AE  ||
  return "CLEAR:PROCEED";                                                                                          // ==| || [C.2.2] PRL_PR  ||
}                                                                                                                    // | || [C.2.2] END_PRL ||
/**
 * @brief Project a 20B sub-orchestrator Flight Card onto its Tryte5 sentinel octet (`243..249`).
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL maps safely to `243` HALT).
 * @return `246` (PROCEED), `245` (AWAIT), `249` (ROLLBACK), or `243` (HALT).
 */                                                                                                                  // | || [C.2.2] DOC_PT5 ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline uint8_t                                                               // | || [C.2.2] RET_PT5 ||
omni_sub_orch_project_tryte5(const omnicode_sub_orch_flight_card_t *card) OMNI_NOEXCEPT {                            // | || [C.2.2] FN_PT5  ||
  if ((card == OMNI_NULL) || (card->cpi_rail <= (int8_t)OMNI_SO_CPI_TRIP)                                            // | || [C.2.2] PT5_H1  ||
      || (card->final_t4 <= (int8_t)OMNI_SO_HALT)) {                                                                 // | || [C.2.2] PT5_H2  ||
    return (uint8_t)OMNI_U_CONST(243);                                                                               // | || [C.2.2] PT5_HR  ||
  }                                                                                                                  // | || [C.2.2] PT5_HE  ||
  if (card->final_t4 == (int8_t)OMNI_SO_ROLLBACK) {                                                                  // | || [C.2.2] PT5_R   ||
    return (uint8_t)OMNI_U_CONST(249);                                                                               // | || [C.2.2] PT5_RR  ||
  }                                                                                                                  // | || [C.2.2] PT5_RE  ||
  if (card->final_t4 == (int8_t)OMNI_SO_AWAIT) {                                                                     // | || [C.2.2] PT5_A   ||
    return (uint8_t)OMNI_U_CONST(245);                                                                               // | || [C.2.2] PT5_AR  ||
  }                                                                                                                  // | || [C.2.2] PT5_AE  ||
  return (uint8_t)OMNI_U_CONST(246);                                                                               // ==| || [C.2.2] PT5_PR  ||
}                                                                                                                    // | || [C.2.2] END_PT5 ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_CLOSE_PROJ_H */                                                                 // ==| || [C.2.2] PRJ_CL  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] C2_ASM_OF   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Re-Entrant Seal Refresh & Extern-C Closure | Z=0 RECORD ]-------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds A.5 Proof Sheet, refreshes re-entrant OMNI_SUB_ORCH_SEALED & pops per-entry extern "C".       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Re-entrant #undef/#define SEALED tracks the latest active mask while balancing O.2 extern "C" 1:1.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 seals HEADER_ID once and refreshes SEALED; C.3.2 closes extern "C" on every include pass.     | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Re-Entrant Sub-Orchestrator Seal Macros ([MIN/REQ]) ]------------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding, Header ID & Re-Entrant Seal Refresh ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
#ifndef OMNI_SUB_ORCH_HEADER_ID                                                                                      // | || [C.3.1] IF_ID   ||
/**
 * @brief Canonical stable identifier string sealing this Track N split-guard sub-orchestrator.
 * @note Value: Exact ASCII mirror of Block 1 `@id`; checked non-empty before baton handoff.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on empty or mismatched header identity.
 */                                                                                                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SUB_ORCH_HEADER_ID "omnicode.trackN.layer.sub_orch.h"                                                   // | || [C.3.1] HDR_ID  ||
#endif /* OMNI_SUB_ORCH_HEADER_ID */                                                                                 // | || [C.3.1] EIF_ID  ||
#ifdef OMNI_SUB_ORCH_SEALED                                                                                          // | || [C.3.1] IF_SL   ||
#undef OMNI_SUB_ORCH_SEALED                                                                                          // | || [C.3.1] UND_SL  ||
#endif /* OMNI_SUB_ORCH_SEALED */                                                                                    // | || [C.3.1] EIF_SL  ||
/**
 * @brief Re-entrant compile-time seal confirming latest pass reached Block 5 closure (`1`).
 * @note Value: Fixed at `1`; required by `omni_sub_orch_can_commit` before baton release.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` blocks commit whenever unset.
 */                                                                                                                  // | || [C.3.1] DOC_SL  ||
#define OMNI_SUB_ORCH_SEALED 1                                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Balanced Polyglot Extern-C & Assembler Closure (Opened in O.2) ([MIN/REQ]) ]----------------------- | || [C.3.2] CPP_ASM ||
// || | - - [ Group C.3.2.a: Per-Entry Extern-C & Assembler Guard Pop ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.2.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] EX_IF   ||
}                                                                                                                    // | || [C.3.2] EX_CL   ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] EX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via once-guarded `omni_sub_orch_can_commit` / `commit_cfg` + `@closing_contract`| || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized subfolder configs commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with baton.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - C.4.1 wraps commit predicates in CLOSE_COMMIT_H + extern "C" so repeated includes stay warning-0.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Once-Guarded Commit Law Predicate & Atomic Config Sink Gate ([STD]) ]------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Emitter ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] C4_ASM_ON   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_CLOSE_COMMIT_H                                                                      // | || [C.4.1] CMT_IF  ||
/**
 * @brief Once-guard locking sub-orchestrator `C.4` Commit Law predicate & sink emitter.
 * @note Invariant: Guards atomic `omni_sub_orch_can_commit` & `omni_sub_orch_commit_cfg`.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` guards `C.4` commit re-entry.
 */                                                                                                                  // | || [C.4.1] DOC_GRD ||
#define OMNICODE_TRACKN_SUB_ORCH_CLOSE_COMMIT_H                                                                    // ==| || [PIN] CMT_GRD   ||
#ifdef __cplusplus                                                                                                   // | || [C.4.1] EX_IF   ||
extern "C" {                                                                                                         // | || [C.4.1] EX_OP   ||
#endif /* __cplusplus */                                                                                             // | || [C.4.1] EX_EN1  ||
/**
 * @brief Pure Commit Law predicate verifying whether `card` may commit its resolved config.
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL returns false).
 * @return True strictly when `OMNI_SUB_ORCH_SEALED == 1`, `last_err == 0`, `cpi_rail >= 0`,
 *   `final_t4 >= OMNI_SO_AWAIT`, `omni_sub_orch_mask_coherent(baton_mask)` & `sec1..sec4` hold.
 */                                                                                                                  // | || [C.4.1] DOC_CAN ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool                                                                  // | || [C.4.1] RET_CAN ||
omni_sub_orch_can_commit(const omnicode_sub_orch_flight_card_t *card) OMNI_NOEXCEPT {                                // | || [C.4.1] FN_CAN  ||
  if (card == OMNI_NULL) {                                                                                           // | || [C.4.1] CAN_NCK ||
    return false;                                                                                                    // | || [C.4.1] CAN_NRT ||
  }                                                                                                                  // | || [C.4.1] CAN_NEN ||
  return (OMNI_SUB_ORCH_SEALED == 1) && omni_sub_orch_mask_coherent(card->baton_mask)                                // | || [C.4.1] CAN_B1  ||
      && (card->last_err == (uint16_t)OMNI_SUB_ORCH_ERR_OK)                                                          // | || [C.4.1] CAN_B2  ||
      && (card->cpi_rail >= (int8_t)OMNI_SO_CPI_AWAIT)                                                               // | || [C.4.1] CAN_B3  ||
      && (card->final_t4 >= (int8_t)OMNI_SO_AWAIT)                                                                   // | || [C.4.1] CAN_B4  ||
      && (card->sec1_ok != (uint8_t)OMNI_U_CONST(0)) && (card->sec2_ok != (uint8_t)OMNI_U_CONST(0))                  // | || [C.4.1] CAN_B5  ||
      && (card->sec3_ok != (uint8_t)OMNI_U_CONST(0)) && (card->sec4_ok != (uint8_t)OMNI_U_CONST(0));               // ==| || [C.4.1] CAN_B6  ||
}                                                                                                                    // | || [C.4.1] END_CAN ||
/**
 * @brief Atomically commit a verified sub-orchestrator Flight Card config into `out_cfg`.
 * @param[in] card Borrowed 20B Flight Card produced by `omni_sub_orch_flight_card`.
 * @param[out] out_cfg Non-null, non-aliasing destination receiving resolved 8B config.
 * @return OMNI_SO_PROCEED (+1) or AWAIT (0) on commit; ROLLBACK (-1) or HALT (-2) on refusal
 *   (`OMNI_SUB_ORCH_ERR_NULL_PTR` / `OMNI_SUB_ORCH_ERR_TRIPWIRE`).
 */                                                                                                                  // | || [C.4.1] DOC_CMT ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                         // | || [C.4.1] RET_CMT ||
omni_sub_orch_commit_cfg(                                                                                            // | || [C.4.1] FN_CMT  ||
    const omnicode_sub_orch_flight_card_t *card,                                                                     // | || [C.4.1] P_CCRD  ||
    omnicode_sub_orch_cfg_t *OMNI_RESTRICT out_cfg                                                                   // | || [C.4.1] P_COUT  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.4.1] CMT_OPN ||
  if ((card == OMNI_NULL) || (out_cfg == OMNI_NULL)) {                                                               // | || [C.4.1] CMT_NCK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [C.4.1] CMT_NRT ||
  }                                                                                                                  // | || [C.4.1] CMT_NEN ||
  if (!omni_sub_orch_can_commit(card)) {                                                                             // | || [C.4.1] CMT_CHK ||
    return (card->final_t4 <= (int8_t)OMNI_SO_HALT) ? OMNI_SO_HALT : OMNI_SO_ROLLBACK;                               // | || [C.4.1] CMT_REF ||
  }                                                                                                                  // | || [C.4.1] CMT_END ||
  out_cfg->version_tag = card->rev_tag;                                                                              // | || [C.4.1] CMT_REV ||
  out_cfg->target_cap = card->active_cap;                                                                            // | || [C.4.1] CMT_CAP ||
  return (enum omnicode_sub_orch_status)card->final_t4;                                                            // ==| || [C.4.1] CMT_OK  ||
}                                                                                                                    // | || [C.4.1] END_CMT ||
#ifdef __cplusplus                                                                                                   // | || [C.4.1] EX_IF2  ||
}                                                                                                                    // | || [C.4.1] EX_CL2  ||
#endif /* __cplusplus */                                                                                             // | || [C.4.1] EX_EN2  ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_CLOSE_COMMIT_H */                                                               // ==| || [C.4.1] CMT_CL  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] C4_ASM_OF   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=c_closing.sub_orchestrator | archetype=split_orchestrator | role=sub_orchestrator       | || [C.4] CONTRACT  ||
// || | @closing_contract+ seal_macro=true | readiness_probe=true | flight_card=true | guard_close=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ extern_c_close=true | t4_state=+1:PROCEED | t4_positions=4 | double_rail=true                | || [C.4] CONTR_3   ||
// || | @closing_contract+ triple_rail=true | proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on            | || [C.4] CONTR_4   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true           | || [C.4] CONTR_5   ||
// || | @closing_contract+ audience=tri | schema_tier=template_schema | subsections=6 | groups=6                        | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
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
