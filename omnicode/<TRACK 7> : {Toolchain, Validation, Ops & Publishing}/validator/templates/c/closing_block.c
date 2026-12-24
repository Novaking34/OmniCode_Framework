// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_closing.unit | TU Audited Exec & c_probe main() Seam) | Z=0 T4 OUTPUT PORT ]----+ || [C.0] INDEX     ||
// || | - [class]  c_closing.unit : ISO C99..C23 TU port exporting audited exec (c_closing.probe enables main()).       | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] Exported unit_is_ready/unit_execute (C.1.1) & [OPT/EXT] main() (C.1.2).  | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits (+1/0/-1/NULL) & Double/Triple-Rail reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card binding A.5, OMNI_TEMPLATE_UNIT_* seal macros & omitted guard pop.   | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Commit Law (pass_on | rest only) & honest class=c_closing.unit contract.        | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices & @scripture_third_key seal.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Exported TU Audited Execution & Standalone Probe Entrypoint | Z=0 PLAY ]-----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Implements paired .h TU execution symbols (C.1.1) and houses the gated c_probe main() driver (C.1.2)| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all runtime execution and driver entrypoints exclusively in Block 5 behind Block 4 triad gates| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 wires A.4.1 unit_edge_probe + A.3.1 triad_gate; C.1.2 maps T4 exits to POSIX 0/1/2 on probes. | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: External-Linkage Audited TU Readiness & Sandwich-Effect Batch Execution ([STD]) ]------------------ | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Exported TU Readiness & Triad-Gated Execution ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** @brief Return true when TU self-audit and edge probe both return PROCEED. @return Ready. */                      // | || [C.1.1] DOC_RDY ||
bool omni_template_unit_is_ready(void) {                                                                             // | || [C.1.1] FN_RDY  ||
  return (omni_tmpl_unit_self_audit() == OMNI_TMPL_PROCEED)                                                          // | || [C.1.1] RDY_SA  ||
      && (omni_tmpl_unit_edge_probe() == OMNI_TMPL_PROCEED);                                                       // ==| || [C.1.1] RDY_EDG ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Execute audited TU batch clamping through Block 4 triad gate and edge probe into sink.
 * @param[in] cfg Caller-validated configuration record pointer (must not be OMNI_NULL).
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Non-null, non-aliasing sink receiving bounded item count on clear.
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
enum omnicode_template_status                                                                                        // | || [C.1.1] RET_EX  ||
omni_template_unit_execute(                                                                                          // | || [C.1.1] FN_EX   ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [C.1.1] P_CFG   ||
    uint32_t requested_items,                                                                                        // | || [C.1.1] P_REQ   ||
    uint32_t *OMNI_RESTRICT out_clamped                                                                              // | || [C.1.1] P_OUT   ||
) {                                                                                                                  // | || [C.1.1] EX_OPEN ||
  enum omnicode_template_status triad_st;                                                                            // | || [C.1.1] ST_VAR  ||
  if (out_clamped == OMNI_NULL) {                                                                                    // | || [C.1.1] SNK_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [C.1.1] SNK_BAD ||
  }                                                                                                                  // | || [C.1.1] SNK_END ||
  if (omni_tmpl_unit_edge_probe() != OMNI_TMPL_PROCEED) {                                                            // | || [C.1.1] EDG_CHK ||
    return OMNI_TMPL_HALT;                                                                                           // | || [C.1.1] EDG_HLT ||
  }                                                                                                                  // | || [C.1.1] EDG_END ||
  triad_st = omni_tmpl_unit_triad_gate(cfg, requested_items);                                                      // ==| || [C.1.1] GATE_IN ||
  if (triad_st < OMNI_TMPL_AWAIT) {                                                                                  // | || [C.1.1] HLT_CHK ||
    return triad_st;                                                                                                 // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  return omni_template_step_batch(cfg, requested_items, out_clamped);                                              // ==| || [C.1.1] EX_RUN  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
// || | ---[ C.1.2: Standalone c_probe Driver Entrypoint ([OPT/EXT: standalone_probe]) ]------------------------------- | || [C.1.2] PROBE   ||
// || | - - [ Group C.1.2.a: Optional CTest Probe main() Harness ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.2.a   ||
#ifdef OMNI_TEMPLATE_STANDALONE_PROBE                                                                                // | || [C.1.2] PRB_IF  ||
/** @brief Run standalone c_probe header + TU execution and map T4 states. @return 0/1/2. */                         // | || [C.1.2] DOC_MN  ||
int main(void) {                                                                                                     // | || [C.1.2] FN_MAIN ||
  omnicode_template_cfg_t resolved;                                                                                  // | || [C.1.2] CFG_VAR ||
  omnicode_template_source_t src = OMNI_TMPL_SRC_FALLBACK;                                                           // | || [C.1.2] SRC_VAR ||
  uint32_t clamped = OMNI_U_CONST(0);                                                                                // | || [C.1.2] CLM_VAR ||
  enum omnicode_template_status hdr_st;                                                                              // | || [C.1.2] HST_VAR ||
  enum omnicode_template_status tu_st;                                                                               // | || [C.1.2] TST_VAR ||
  if (!omni_template_is_ready() || !omni_template_unit_is_ready()) {                                                 // | || [C.1.2] RDY_CHK ||
    return (int)(-OMNI_TMPL_HALT);                                                                                   // | || [C.1.2] RDY_HLT ||
  }                                                                                                                  // | || [C.1.2] RDY_END ||
  hdr_st = omni_template_execute(OMNI_NULL, &resolved, &src);                                                        // | || [C.1.2] HDR_RUN ||
  if (hdr_st < OMNI_TMPL_AWAIT) {                                                                                    // | || [C.1.2] HDR_CHK ||
    return (hdr_st == OMNI_TMPL_HALT) ? (int)(-OMNI_TMPL_HALT) : (int)(-OMNI_TMPL_ROLLBACK);                         // | || [C.1.2] HDR_ERR ||
  }                                                                                                                  // | || [C.1.2] HDR_END ||
  tu_st = omni_template_unit_execute(&resolved, OMNI_TMPL_UNIT_IDEAL_BATCH, &clamped);                               // | || [C.1.2] TU_RUN  ||
  if ((tu_st < OMNI_TMPL_AWAIT) || (clamped == OMNI_U_CONST(0))                                                      // | || [C.1.2] TU_CHK1 ||
      || (src == OMNI_TMPL_SRC_DATA) || (src == OMNI_TMPL_SRC_CONFIG_DATA)) {                                        // | || [C.1.2] TU_CHK2 ||
    return (tu_st == OMNI_TMPL_HALT) ? (int)(-OMNI_TMPL_HALT) : (int)(-OMNI_TMPL_ROLLBACK);                          // | || [C.1.2] TU_ERR  ||
  }                                                                                                                  // | || [C.1.2] TU_END  ||
  return (int)OMNI_TMPL_AWAIT;                                                                                     // ==| || [C.1.2] RET_OK  ||
}                                                                                                                    // | || [C.1.2] END_MN  ||
#endif /* OMNI_TEMPLATE_STANDALONE_PROBE */                                                                          // | || [C.1.2] PRB_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and Double/Triple-Rail reverse-walk rules across B3..B5.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps TU verdicts and probe exit codes (0/1/2) cleanly & bounds reverse walks at Block 2/1 ruler.    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & POSIX Probe Exit Mapping ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
// || | - proceed_pos1  : +1:PROCEED   -> TU triad_gate, edge_probe & step_batch clear cleanly (probe exit 0).          | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> 0-item .rodata fallback holds calmly at rest (probe exit 0).                  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches null sink/bad cfg (exit 1).   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks TU (exit 2).    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse-Walk Diagnostics ([STD]) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - - [ Group C.2.2.a: Forward/Reverse Diagnostic Rails ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
// || | - rail_mode     : double_rail + triple_rail -> Macro CPI- <-> Micro -SI & Closing <-- Audit <-- Body walk.      | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Canonical TU Seal Macros & Omitted Header Pop | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds TU B.1..B.3 + Block 4 A.5 Proof Sheet into Proof Card and seals TU identity macros.           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pure .c translation units carry no header once-guard or file-wide extern "C", marking closure omit. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins Proof Card + OMNI_TEMPLATE_UNIT_* macros; notes [OMITTED] guard_close on pure .c units.  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Canonical TU Identity Seal Macros ([MIN/REQ]) ]------------------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding & TU Compile-Time Seals ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
/** @brief Canonical stable module identifier string sealing this Track N ISO C translation unit. */                 // | || [C.3.1] DOC_ID  ||
#define OMNI_TEMPLATE_UNIT_ID "omnicode.trackN.layer.module.c"                                                       // | || [C.3.1] UNIT_ID ||
/** @brief Compile-time marker confirming all 5 Blocks of this C unit reached Block 5 closure. */                    // | || [C.3.1] DOC_SL  ||
#define OMNI_TEMPLATE_UNIT_SEALED 1                                                                                // ==| || [C.3.1] SEALED  ||
// || | NOTE ([OMITTED]): Pure .c units open no #ifndef guard or file-wide extern "C" in O.1..O.2 (guard_close=omitted).| || [C.3.1] OMITTED ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - + || [C.4] COMMIT    ||
// ||   : Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.    : || [C.4] CMT_LAW   ||
// ||   : @closing_contract class=c_closing.unit | archetype=c_closing_port | role=translation_unit | seal_macro=true   : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | t4_state=+1:PROCEED | t4_positions=4 | double_rail=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ triple_rail=true | proof_bound=true | lifecycle=tu_exec | commit_mode=pass_on              : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=5 | groups=5                      : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs every compiled C unit call through its safety gate first, hosts probe startup     : || [C.5] HUMAN     ||
// ||   :   only in Block 5 when enabled, and closes cleanly with four plain status witnesses and zero hidden globals.  : || [C.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs double_rail (Macro CPI- <-> Micro -SI), optional `[OPT/EXT]` probe main(), : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts under dotted `c_closing.unit` class (`+1:STANDARD`).        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure ISO C99..C23 TU Block 5 port wiring A.4.1 edge_probe & A.3.1 triad : || [C.5] ENGINE    ||
// ||   :   ahead of step_batch, matching paired .h prototypes under -Wmissing-prototypes with zero heap or raw NULL.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : TU self-audit, edge probe & triad gate clear; step_batch commits cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : 0-item .rodata fallback rests calmly at equilibrium without fault.         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad cfg/sink/corridor.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Failed edge probe or Double HALT locks TU execution for Operator review.   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
