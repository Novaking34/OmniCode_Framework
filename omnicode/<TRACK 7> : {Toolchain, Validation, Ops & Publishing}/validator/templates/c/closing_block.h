// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_closing.header | Flight Card, Exec & Guard Pop) | Z=0 T4 OUTPUT PORT ]----------+ || [C.0] INDEX     ||
// || | - [class]  c_closing.header : Polyglot C99..C23 + C++11..23 leaf header port (pure-types mark C.1 [OMITTED]).   | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] 20B Flight Card + is_ready/execute (C.1.1) & [OPT/EXT] TU protos (C.1.2).| || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits + live Double-Rail & Tryte5 projector functions.           | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card binding A.5, OMNI_* seal macros (C.3.1) & extern "C" closure (C.3.2).| || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Executable `can_commit` / `commit_cfg` gate & honest `c_closing.header` rules.  | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices, @scripture_third_key & EOF #endif.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Paired .c Prototypes | Z=0 PLAY ]---------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B stack Flight Card + audited readiness/execute (C.1.1) & optional TU protos (C.1.2). | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect routes execution through Block 4 triad_gate & stamps Macro CPI- / Micro -SI rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 builds atomic 20B Flight Card + execute; C.1.2 locks optional [OPT/EXT: paired_tu] parity.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || | ---[ C.1.1: Audited Inline 20B Flight Card, Readiness & Execution Facade ([STD]) ]----------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Atomic Stack POD Flight Card & Sandwich Execution ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * @brief Return true iff Block 4 A.5 `omni_template_proof_sheet` earns a non-zero baton (`1x`).
 * @return True on valid, non-fault header equilibrium; false on rollback or tripwire halt.
 */                                                                                                                  // | || [C.1.1] DOC_RDY ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool omni_template_is_ready(void) OMNI_NOEXCEPT {                     // | || [C.1.1] FN_RDY  ||
  const omnicode_template_proof_sheet_t ps = omni_template_proof_sheet(OMNI_NULL);                                   // | || [C.1.1] RDY_PS  ||
  return ps.earned_baton != OMNI_U_CONST(0);                                                                       // ==| || [C.1.1] RDY_EDG ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Synthesize zero-padding 20B stack Flight Card once (`1x`) from Block 4 A.5 Proof Sheet.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback ladder).
 * @param[out] out_card Non-null, non-aliasing stack destination receiving the 20B Flight Card.
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_FC  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_template_status                                         // | || [C.1.1] RET_FC  ||
omni_template_flight_card(                                                                                           // | || [C.1.1] FN_FC   ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [C.1.1] P_FCFG  ||
    omnicode_template_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] P_FCRD  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FC_OPEN ||
  omnicode_template_cfg_t norm = OMNI_TEMPLATE_DEFAULT_CFG;                                                          // | || [C.1.1] FC_NORM ||
  omnicode_template_source_t src = OMNI_TMPL_SRC_FALLBACK;                                                           // | || [C.1.1] FC_SRC  ||
  omnicode_template_flight_card_t card;                                                                              // | || [C.1.1] FC_LOC  ||
  omnicode_template_proof_sheet_t ps;                                                                                // | || [C.1.1] FC_PS   ||
  bool ready;                                                                                                        // | || [C.1.1] FC_RDY  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] FC_NCK  ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.1.1] FC_NRT  ||
  }                                                                                                                  // | || [C.1.1] FC_NEN  ||
  ps = omni_template_proof_sheet(cfg);                                                                             // ==| || [C.1.1] FC_GATE ||
  ready = (ps.earned_baton != OMNI_U_CONST(0));                                                                      // | || [C.1.1] FC_RDYB ||
  if (ready && (omni_template_resolve_cfg(cfg, &norm, &src) < OMNI_TMPL_AWAIT)) {                                    // | || [C.1.1] FC_RESI ||
    ready = false;                                                                                                   // | || [C.1.1] FC_RESC ||
  }                                                                                                                  // | || [C.1.1] FC_RESE ||
  card.rev_tag = norm.version_tag;                                                                                   // | || [C.1.1] FC_REV  ||
  card.active_cap = norm.flags;                                                                                      // | || [C.1.1] FC_CAP  ||
  card.baton_mask = ready ? (uint16_t)OMNI_U_CONST(1) : (uint16_t)OMNI_U_CONST(0);                                   // | || [C.1.1] FC_BTN1 ||
  card.last_err = ps.escalation_code;                                                                                // | || [C.1.1] FC_ER1  ||
  card.cpi_rail = (ps.t4_verdict == (int8_t)OMNI_TMPL_PROCEED)                                                       // | || [C.1.1] FC_CP1  ||
      ? (int8_t)OMNI_TMPL_CPI_CLEAR                                                                                  // | || [C.1.1] FC_CP2  ||
      : ((ps.t4_verdict == (int8_t)OMNI_TMPL_AWAIT) ? (int8_t)OMNI_TMPL_CPI_AWAIT                                    // | || [C.1.1] FC_CP3  ||
          : ((ps.t4_verdict <= (int8_t)OMNI_TMPL_HALT)                                                               // | || [C.1.1] FC_CP4A ||
              ? (int8_t)OMNI_TMPL_CPI_TRIP : (int8_t)OMNI_TMPL_CPI_THROW));                                          // | || [C.1.1] FC_CP4B ||
  card.si_rail = ps.t4_verdict;                                                                                      // | || [C.1.1] FC_SI   ||
  card.final_t4 = ps.t4_verdict;                                                                                     // | || [C.1.1] FC_T4   ||
  card.provenance = (uint8_t)src;                                                                                    // | || [C.1.1] FC_PRV  ||
  card.sec1_ok = (ps.sec1_verify > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                         // | || [C.1.1] FC_S1   ||
  card.sec2_ok = (ps.sec2_validate > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                       // | || [C.1.1] FC_S2A  ||
  card.sec3_ok = (ps.sec3_triad >= (int8_t)OMNI_TMPL_AWAIT)                                                          // | || [C.1.1] FC_S3A  ||
      ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                                                         // | || [C.1.1] FC_S3B  ||
  card.sec4_ok = (ps.sec4_emerge > 0) ? (uint8_t)OMNI_U_CONST(1) : (uint8_t)OMNI_U_CONST(0);                         // | || [C.1.1] FC_S4A  ||
  *out_card = card;                                                                                                  // | || [C.1.1] FC_WRT  ||
  return (enum omnicode_template_status)ps.t4_verdict;                                                             // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/**
 * @brief Execute audited header config resolution through Block 4 A.5 Proof Sheet (`1x`).
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback ladder).
 * @param[out] out_cfg Non-null, non-aliasing sink receiving normalized configuration on clear.
 * @param[out] out_src Non-null, non-aliasing sink receiving 4-state provenance tag (0..3).
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_template_status                                         // | || [C.1.1] RET_EX  ||
omni_template_execute(                                                                                               // | || [C.1.1] FN_EX   ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [C.1.1] P_CFG   ||
    omnicode_template_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] P_OUT   ||
    omnicode_template_source_t *OMNI_RESTRICT out_src                                                                // | || [C.1.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] EX_OPEN ||
  omnicode_template_proof_sheet_t ps;                                                                                // | || [C.1.1] ST_VAR  ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [C.1.1] SNK_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.1.1] SNK_BAD ||
  }                                                                                                                  // | || [C.1.1] SNK_END ||
  ps = omni_template_proof_sheet(cfg);                                                                             // ==| || [C.1.1] GATE_IN ||
  if (ps.earned_baton == OMNI_U_CONST(0)) {                                                                          // | || [C.1.1] HLT_CHK ||
    return (enum omnicode_template_status)ps.t4_verdict;                                                             // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  return omni_template_resolve_cfg(cfg, out_cfg, out_src);                                                         // ==| || [C.1.1] EX_RUN  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
// || | ---[ C.1.2: External Paired Translation-Unit Prototypes ([OPT/EXT: paired_tu]) ]------------------------------- | || [C.1.2] TU_EXEC ||
// || | - - [ Group C.1.2.a: Optional Paired .c Unit Execution Declarations ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.2.a   ||
/**
 * @brief Return true when paired `.c` TU self-audit and edge probe return `PROCEED`.
 * @return `true` iff the paired `.c` unit passes Block 4 preflight cleanly; `false` otherwise.
 * @note Invariant: Non-allocating, non-panicking `OMNI_NOEXCEPT` readiness declaration.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` triggers `false` on TU preflight fault.
 */                                                                                                                  // | || [C.1.2] DOC_URD ||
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
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and Double/Triple-Rail reverse-walk rules across B3..B5.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps C.1 verdicts deterministically to T4 exits & bounds reverse walks at the Block 2/1 ruler.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & Macro/Micro Pairing ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed_pos1  : +1:PROCEED   -> triad_gate & resolve_cfg clear with explicit caller Data configuration.       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> healthy fallback equilibrium (OMNI_NULL or degraded tier holds cleanly).      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches null sink, bad rev, or MAX+1. | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks for Operator.   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse-Walk Diagnostics ([STD]) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - - [ Group C.2.2.a: Forward/Reverse Diagnostic Rails ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
// || | - rail_mode     : double_rail + triple_rail -> Macro CPI- <-> Micro -SI & Closing <-- Audit <-- Body walk.      | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] C2_ASM_ON   ||
/**
 * @brief Project a 20B Flight Card onto its Double-Rail `Macro CPI- : Micro -SI` label string.
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL maps safely to `"TRIP:HALT"`).
 * @return Static ASCII posture label (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`,
 *   or `"TRIP:HALT"`).
 */                                                                                                                  // | || [C.2.2] DOC_PRL ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline const char *                                                          // | || [C.2.2] RET_PRL ||
omni_template_project_rail_label(const omnicode_template_flight_card_t *card) OMNI_NOEXCEPT {                        // | || [C.2.2] FN_PRL  ||
  if ((card == OMNI_NULL) || (card->cpi_rail <= (int8_t)OMNI_TMPL_CPI_TRIP)                                          // | || [C.2.2] PRL_H1  ||
      || (card->final_t4 <= (int8_t)OMNI_TMPL_HALT)) {                                                               // | || [C.2.2] PRL_H2  ||
    return "TRIP:HALT";                                                                                              // | || [C.2.2] PRL_HR  ||
  }                                                                                                                  // | || [C.2.2] PRL_HE  ||
  if (card->final_t4 == (int8_t)OMNI_TMPL_ROLLBACK) {                                                                // | || [C.2.2] PRL_R   ||
    return "THROW:ROLLBACK";                                                                                         // | || [C.2.2] PRL_RR  ||
  }                                                                                                                  // | || [C.2.2] PRL_RE  ||
  if (card->final_t4 == (int8_t)OMNI_TMPL_AWAIT) {                                                                   // | || [C.2.2] PRL_A   ||
    return "CLEAR:AWAIT";                                                                                            // | || [C.2.2] PRL_AR  ||
  }                                                                                                                  // | || [C.2.2] PRL_AE  ||
  return "CLEAR:PROCEED";                                                                                          // ==| || [C.2.2] PRL_PR  ||
}                                                                                                                    // | || [C.2.2] END_PRL ||
/**
 * @brief Project a 20B Flight Card onto its Track 0 aligned Tryte5 sentinel octet (`243..249`).
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL maps safely to `243` HALT).
 * @return `246` (PROCEED), `245` (AWAIT), `249` (ROLLBACK), or `243` (HALT).
 */                                                                                                                  // | || [C.2.2] DOC_PT5 ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline uint8_t                                                               // | || [C.2.2] RET_PT5 ||
omni_template_project_tryte5(const omnicode_template_flight_card_t *card) OMNI_NOEXCEPT {                            // | || [C.2.2] FN_PT5  ||
  if ((card == OMNI_NULL) || (card->cpi_rail <= (int8_t)OMNI_TMPL_CPI_TRIP)                                          // | || [C.2.2] PT5_H1  ||
      || (card->final_t4 <= (int8_t)OMNI_TMPL_HALT)) {                                                               // | || [C.2.2] PT5_H2  ||
    return (uint8_t)OMNI_U_CONST(243);                                                                               // | || [C.2.2] PT5_HR  ||
  }                                                                                                                  // | || [C.2.2] PT5_HE  ||
  if (card->final_t4 == (int8_t)OMNI_TMPL_ROLLBACK) {                                                                // | || [C.2.2] PT5_R   ||
    return (uint8_t)OMNI_U_CONST(249);                                                                               // | || [C.2.2] PT5_RR  ||
  }                                                                                                                  // | || [C.2.2] PT5_RE  ||
  if (card->final_t4 == (int8_t)OMNI_TMPL_AWAIT) {                                                                   // | || [C.2.2] PT5_A   ||
    return (uint8_t)OMNI_U_CONST(245);                                                                               // | || [C.2.2] PT5_AR  ||
  }                                                                                                                  // | || [C.2.2] PT5_AE  ||
  return (uint8_t)OMNI_U_CONST(246);                                                                               // ==| || [C.2.2] PT5_PR  ||
}                                                                                                                    // | || [C.2.2] END_PT5 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] C2_ASM_OF   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Canonical Seal Macros & Polyglot Extern-C Closure | Z=0 RECORD ]------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds B.1..B.3 + Block 4 A.5 Proof Sheet into Proof Card, seals header macros & pops extern "C".    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Closes every O.2 linkage envelope deterministically before C.4 commit & EOF header guard closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins Proof Card + OMNI_* seal macros; C.3.2 pops extern "C" under !__ASSEMBLER__ && C++.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Canonical Header Identity Seal Macros ([MIN/REQ]) ]--------------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding & Compile-Time Seal Macros ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
/**
 * @brief Canonical stable module identifier string sealing this Track N polyglot header.
 * @note Value: Exact ASCII mirror of Block 1 `@id`; locked once across all C/C++ dialects.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if empty or out of sync with Block 1.
 */                                                                                                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_TEMPLATE_HEADER_ID "omnicode.trackN.layer.module.h"                                                     // | || [C.3.1] HDR_ID  ||
/**
 * @brief Compile-time marker confirming all 5 Blocks of this header reached Block 5 closure (`1`).
 * @note Value: Fixed at `1`; verified by `C.4` Commit Law before downstream baton handoff.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` blocks promotion whenever unset.
 */                                                                                                                  // | || [C.3.1] DOC_SL  ||
#define OMNI_TEMPLATE_SEALED 1                                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C & Assembler Firewall Closure (Opened in O.2) ([MIN/REQ]) ]----------------------- | || [C.3.2] CPP_ASM ||
// || | - - [ Group C.3.2.a: Balanced Extern-C & Assembler Guard Pop ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.2.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] EX_IF   ||
}                                                                                                                    // | || [C.3.2] EX_CL   ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] EX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `omni_template_can_commit` / `commit_cfg` and declares `@closing_contract`. | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized configs commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - C.4.1 verifies sealed baton, zero Rank-0 error & safe T4 rail before writing caller sink `out_cfg`. | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Config Sink Gate ([STD]) ]------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Emitter ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] C4_ASM_ON   ||
#ifdef __cplusplus                                                                                                   // | || [C.4.1] EX_IF   ||
extern "C" {                                                                                                         // | || [C.4.1] EX_OP   ||
#endif /* __cplusplus */                                                                                             // | || [C.4.1] EX_EN1  ||
/**
 * @brief Pure Commit Law predicate verifying whether `card` may commit its resolved config.
 * @param[in] card Borrowed 20B Flight Card pointer (OMNI_NULL returns false).
 * @return True strictly when `OMNI_TEMPLATE_SEALED == 1`, `baton_mask != 0`, `last_err == 0`,
 *   `cpi_rail >= 0`, `final_t4 >= OMNI_TMPL_AWAIT`, and `sec1_ok..sec4_ok` are all set.
 */                                                                                                                  // | || [C.4.1] DOC_CAN ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline bool                                                                  // | || [C.4.1] RET_CAN ||
omni_template_can_commit(const omnicode_template_flight_card_t *card) OMNI_NOEXCEPT {                                // | || [C.4.1] FN_CAN  ||
  if (card == OMNI_NULL) {                                                                                           // | || [C.4.1] CAN_NCK ||
    return false;                                                                                                    // | || [C.4.1] CAN_NRT ||
  }                                                                                                                  // | || [C.4.1] CAN_NEN ||
  return (OMNI_TEMPLATE_SEALED == 1) && (card->baton_mask != (uint16_t)OMNI_U_CONST(0))                              // | || [C.4.1] CAN_B1  ||
      && (card->last_err == (uint16_t)OMNI_TEMPLATE_ERR_OK)                                                          // | || [C.4.1] CAN_B2  ||
      && (card->cpi_rail >= (int8_t)OMNI_TMPL_CPI_AWAIT)                                                             // | || [C.4.1] CAN_B3  ||
      && (card->final_t4 >= (int8_t)OMNI_TMPL_AWAIT)                                                                 // | || [C.4.1] CAN_B4  ||
      && (card->sec1_ok != (uint8_t)OMNI_U_CONST(0)) && (card->sec2_ok != (uint8_t)OMNI_U_CONST(0))                  // | || [C.4.1] CAN_B5  ||
      && (card->sec3_ok != (uint8_t)OMNI_U_CONST(0)) && (card->sec4_ok != (uint8_t)OMNI_U_CONST(0));               // ==| || [C.4.1] CAN_B6  ||
}                                                                                                                    // | || [C.4.1] END_CAN ||
/**
 * @brief Atomically commit a verified Flight Card config into caller sink `out_cfg`.
 * @param[in] card Borrowed 20B Flight Card produced by `omni_template_flight_card`.
 * @param[out] out_cfg Non-null, non-aliasing destination receiving resolved 8B config.
 * @return OMNI_TMPL_PROCEED (+1) or AWAIT (0) on commit; ROLLBACK (-1) or HALT (-2) on refusal
 *   (`OMNI_TEMPLATE_ERR_NULL_PTR` / `OMNI_TEMPLATE_ERR_TRIPWIRE`).
 */                                                                                                                  // | || [C.4.1] DOC_CMT ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline enum omnicode_template_status                                         // | || [C.4.1] RET_CMT ||
omni_template_commit_cfg(                                                                                            // | || [C.4.1] FN_CMT  ||
    const omnicode_template_flight_card_t *card,                                                                     // | || [C.4.1] P_CCRD  ||
    omnicode_template_cfg_t *OMNI_RESTRICT out_cfg                                                                   // | || [C.4.1] P_COUT  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.4.1] CMT_OPN ||
  if ((card == OMNI_NULL) || (out_cfg == OMNI_NULL)) {                                                               // | || [C.4.1] CMT_NCK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.4.1] CMT_NRT ||
  }                                                                                                                  // | || [C.4.1] CMT_NEN ||
  if (!omni_template_can_commit(card)) {                                                                             // | || [C.4.1] CMT_CHK ||
    return (card->final_t4 <= (int8_t)OMNI_TMPL_HALT) ? OMNI_TMPL_HALT : OMNI_TMPL_ROLLBACK;                         // | || [C.4.1] CMT_REF ||
  }                                                                                                                  // | || [C.4.1] CMT_END ||
  out_cfg->version_tag = card->rev_tag;                                                                              // | || [C.4.1] CMT_REV ||
  out_cfg->flags = card->active_cap;                                                                                 // | || [C.4.1] CMT_CAP ||
  return (enum omnicode_template_status)card->final_t4;                                                            // ==| || [C.4.1] CMT_OK  ||
}                                                                                                                    // | || [C.4.1] END_CMT ||
#ifdef __cplusplus                                                                                                   // | || [C.4.1] EX_IF2  ||
}                                                                                                                    // | || [C.4.1] EX_CL2  ||
#endif /* __cplusplus */                                                                                             // | || [C.4.1] EX_EN2  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] C4_ASM_OF   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=c_closing.header | archetype=c_closing_port | role=header_abi | seal_macro=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | flight_card=true | guard_close=true | extern_c_close=true             | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4            | || [C.4] CONTR_4   ||
// || | @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true | audience=tri               | || [C.4] CONTR_5   ||
// || | @closing_contract+ schema_tier=template_schema | subsections=7 | groups=7                                       | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Routes all running header calls through safety checks first, stamps a 20B Flight Card, : || [C.5] HUMAN     ||
// ||   :   and leaves four plain outcomes so callers always know whether work proceeded, waited, backed off, or froze. : || [C.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs double_rail (Macro CPI- <-> Micro -SI), 20B stack POD Flight Card,         : || [C.5] INTERMED  ||
// ||   :   optional `[OPT/EXT: paired_tu]` hooks, and 4-level Subsection->Group closing contracts at `+1:STANDARD`.    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Polyglot C99..C23 + C++11..C++23 Block 5 port hosting Sandwich-Effect   : || [C.5] ENGINE    ||
// ||   :   flight_card/execute/is_ready, Triple-Rail Proof Card, balanced extern "C" closure & EOF #endif guard pop.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Self-audit, edge probe & triad gate clear; 20B Flight Card commits live.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback ladder holds calmly at rest with zero memory allocation or panic. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad sink/rev/bounds.      : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken invariant or Double HALT locks header execution for Operator check. : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACKN_MODULE_TEMPLATE_H */
