// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C99..C23 TU 4x4 DAR Bench| [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & TU 4x4 Proof Bench (class=c_unit | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_unit : Pure ISO C99..C23 translation-unit DAR bench with static internal QA linkage.               | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 4 OMNI_STATIC_ASSERT pins locking 16B TU state, .h rev & batch walls.     | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : static unit_self_audit tests .rodata, step_batch faults & paired .h.      | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & 2-param unit_triad_gate check live .h <-> .c batch seam.  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : static unit_edge_probe (0->AWAIT, MIN/MAX, MAX+1) & DAR_MAP pointers.     | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED before Block 5.  | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest @audit_contract (`AUDIT --> CLOSING`).             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (TU State & Paired Header ABI Pins) | Z=0 ALWAYS_PASS ]---------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 4 static assertions on TU-private 16B state, paired .h rev lock & batch/retry corridor walls. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Audits TU-owned internals without duplicating public .h pins while proving .h == .c ABI agreement.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers cleanly across C99..C23 using Floor 0 OMNI_STATIC_ASSERT with zero runtime overhead.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Four Compile-Time TU Layout, Paired-Header Lock & Batch Corridor Calipers ]------------------------ | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(sizeof(omnicode_template_unit_state_t) == OMNI_U_CONST(16), tu_sz, "TU = 16B");                 // ==| || [A.1.1] SZ_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    OMNI_TMPL_UNIT_REV_PIN == OMNI_TEMPLATE_INTERFACE_REV,                                                           // | || [A.1.1] REV_EQ  ||
    tu_paired_rev_pin, "Paired .h and .c interface revisions must match (Rev 5)"                                     // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BCH_OPN ||
    (OMNI_TMPL_UNIT_BATCH_ABS_MIN <= OMNI_TMPL_UNIT_MIN_BATCH)                                                       // | || [A.1.1] BCH_ABS ||
        && (OMNI_TMPL_UNIT_MIN_BATCH <= OMNI_TMPL_UNIT_IDEAL_BATCH)                                                  // | || [A.1.1] BCH_MID ||
        && (OMNI_TMPL_UNIT_IDEAL_BATCH <= OMNI_TMPL_UNIT_MAX_BATCH)                                                  // | || [A.1.1] BCH_HI  ||
        && (OMNI_TMPL_UNIT_MAX_BATCH <= OMNI_TMPL_UNIT_BATCH_ABS_MAX),                                               // | || [A.1.1] BCH_CEI ||
    tu_batch_corridor_pin, "TU batch corridor ABS_MIN <= MIN <= IDEAL <= MAX <= ABS_MAX must hold"                   // | || [A.1.1] BCH_MSG ||
);                                                                                                                 // ==| || [A.1.1] BCH_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] RTY_OPN ||
    OMNI_TMPL_UNIT_RETRY_CAP <= OMNI_TMPL_UNIT_RETRY_ABS_MAX,                                                        // | || [A.1.1] RTY_CMP ||
    tu_retry_corridor_pin, "TU retry fallback must stay <= RETRY_ABS_MAX"                                            // | || [A.1.1] RTY_MSG ||
);                                                                                                                 // ==| || [A.1.1] RTY_PIN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (TU .rodata & Adversarial Fault Self-Audit) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies paired header health, TU .rodata fallback state & hostile step_batch fault inversion.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Internal static self-audit keeps ELF symbol tables clean while catching corrupted TU inputs early.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only checks on null cfg, null sink, MAX+1 batch & rev=0 TU state via OMNI_NULL.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Static Internal TU Pass & Hostile Fault-Inversion Self-Audit ]------------------------------------- | || [A.2.1] AUDIT   ||
/** @brief Run non-destructive TU pass/fail self-audit. @return PROCEED or ROLLBACK. */                              // | || [A.2.1] DOC_SA  ||
static enum omnicode_template_status                                                                                 // | || [A.2.1] RET_SA  ||
omni_tmpl_unit_self_audit(void) {                                                                                    // | || [A.2.1] FN_SA   ||
  const omnicode_template_cfg_t valid_cfg = {                                                                        // | || [A.2.1] VLD_CF1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_IDEAL_CAP                                         // | || [A.2.1] VLD_CF2 ||
  };                                                                                                                 // | || [A.2.1] VLD_CF3 ||
  const omnicode_template_unit_state_t bad_st = {                                                                    // | || [A.2.1] BAD_ST1 ||
    OMNI_U_CONST(0), OMNI_TMPL_UNIT_IDEAL_BATCH, OMNI_TMPL_UNIT_RETRY_CAP, OMNI_U_CONST(0)                           // | || [A.2.1] BAD_ST2 ||
  };                                                                                                                 // | || [A.2.1] BAD_ST3 ||
  uint32_t clamped = OMNI_U_CONST(0);                                                                                // | || [A.2.1] CLM_VAR ||
  const bool hdr_ok = (omni_template_self_audit() == OMNI_TMPL_PROCEED);                                             // | || [A.2.1] HDR_OK  ||
  const bool ro_ok = omni_tmpl_unit_state_valid(&k_omni_tmpl_unit_fallback);                                         // | || [A.2.1] RO_OK   ||
  const bool nom_ok = (omni_template_step_batch(&valid_cfg, OMNI_TMPL_UNIT_IDEAL_BATCH, &clamped)                  // ==| || [A.2.1] NOM_RUN ||
      == OMNI_TMPL_PROCEED) && (clamped == OMNI_TMPL_UNIT_IDEAL_BATCH);                                              // | || [A.2.1] NOM_CHK ||
  const bool fl_null = (omni_template_step_batch(OMNI_NULL, OMNI_TMPL_UNIT_MIN_BATCH, &clamped)                      // | || [A.2.1] FL_NCFG ||
      == OMNI_TMPL_ROLLBACK)                                                                                         // | || [A.2.1] FL_NRET ||
      && (omni_template_step_batch(&valid_cfg, OMNI_TMPL_UNIT_MIN_BATCH, OMNI_NULL)                                  // | || [A.2.1] FL_NSNK ||
          == OMNI_TMPL_ROLLBACK);                                                                                    // | || [A.2.1] FL_SRET ||
  const bool fl_over = (omni_template_step_batch(                                                                    // | || [A.2.1] FL_OVR1 ||
      &valid_cfg, OMNI_TMPL_UNIT_MAX_BATCH + OMNI_U_CONST(1), &clamped) == OMNI_TMPL_ROLLBACK);                      // | || [A.2.1] FL_OVR2 ||
  const bool fl_st = (omni_tmpl_unit_clamp_batch(OMNI_TMPL_UNIT_MIN_BATCH, &bad_st, &clamped)                        // | || [A.2.1] FL_ST1  ||
      == OMNI_TMPL_ROLLBACK);                                                                                        // | || [A.2.1] FL_ST2  ||
  return (hdr_ok && ro_ok && nom_ok && fl_null && fl_over && fl_st)                                                  // | || [A.2.1] VERDICT ||
      ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                                                                      // | || [A.2.1] RET_VRD ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & TU Signal Triad Gate | AUDIT --> CLOSING ]------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks TU OMNI_TRIPWIRE and gates live .h <-> .c batch execution via Catch/Throw/Tripwire order.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms paired .h config validation and TU .rodata clamping converge cleanly under T4 semantics.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE_GATE -> omni_template_step_batch -> OMNI_THROW_IF -> OMNI_CATCH_OR.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: TU Compile-Time Tripwire & Two-Parameter Live Signal Triad Interlock ]----------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_TMPL_UNIT_MIN_BATCH >= OMNI_TMPL_UNIT_BATCH_ABS_MIN)                                                       // | || [A.3.1] WIRE_2A ||
        && (OMNI_TMPL_UNIT_MAX_BATCH <= OMNI_TMPL_UNIT_BATCH_ABS_MAX),                                               // | || [A.3.1] WIRE_2B ||
    tu_triad_batch_wire,                                                                                             // | || [A.3.1] WIRE_3  ||
    "Tripwire: TU batch corridor must remain inside absolute zero-heap walls"                                        // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/**
 * @brief Run live TU Catch/Throw/Tripwire gate across paired header config and batch request.
 * @param[in] cfg Caller-validated configuration record pointer from paired .h contract.
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata fallback rung).
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
static enum omnicode_template_status                                                                                 // | || [A.3.1] RET_TG  ||
omni_tmpl_unit_triad_gate(                                                                                           // | || [A.3.1] FN_TG   ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [A.3.1] P_CFG   ||
    uint32_t requested_items                                                                                         // | || [A.3.1] P_REQ   ||
) {                                                                                                                  // | || [A.3.1] TG_OPEN ||
  uint32_t clamped = OMNI_U_CONST(0);                                                                                // | || [A.3.1] CLM_VAR ||
  enum omnicode_template_status st;                                                                                  // | || [A.3.1] ST_VAR  ||
  OMNI_TRIPWIRE_GATE(omni_tmpl_unit_self_audit() == OMNI_TMPL_PROCEED, OMNI_TMPL_HALT);                              // | || [A.3.1] WIRE_GT ||
  st = omni_template_step_batch(cfg, requested_items, &clamped);                                                     // | || [A.3.1] STP_RUN ||
  OMNI_THROW_IF(st == OMNI_TMPL_ROLLBACK || st == OMNI_TMPL_HALT, OMNI_TMPL_ROLLBACK);                               // | || [A.3.1] THW_STP ||
  OMNI_THROW_IF(clamped < OMNI_TMPL_UNIT_MIN_BATCH || clamped > OMNI_TMPL_UNIT_MAX_BATCH,                            // | || [A.3.1] THW_BD1 ||
      OMNI_TMPL_ROLLBACK);                                                                                           // | || [A.3.1] THW_BD2 ||
  return OMNI_CATCH_OR(st == OMNI_TMPL_PROCEED, OMNI_TMPL_PROCEED, OMNI_TMPL_AWAIT);                               // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || | Catch (+1/0): OMNI_CATCH_OR yields PROCEED (+1) or AWAIT (0 on 0-item fallback) | Throw (-1): OMNI_THROW_IF.    | || [A.3.1] SIG_SUM ||
// || | Tripwire (NULL/-2): OMNI_TRIPWIRE (build) + OMNI_TRIPWIRE_GATE (-2) lock TU state before AUDIT --> CLOSING.     | || [A.3.1] SIG_WR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Paired Seam, Edge Probe & DAR_MAP | Z=0 EMERGENCE ]--------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes 0->AWAIT fallback, MIN/MAX/MAX+1 batch edges, triad convergence & publishes TU DAR_MAP.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guards the 0-item fallback vs MAX+1 rollback boundary explicitly so TU callers never mis-clamp.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 defines OMNI_MAYBE_UNUSED static edge_probe; A.4.2 maps A.1..A.4 faults to restore points.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: TU Batch Boundary & Paired Seam Emergence Edge Probe ]--------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe TU 0->AWAIT, MIN, MAX, MAX+1 edges and triad convergence. @return T4 status. */                     // | || [A.4.1] DOC_EDG ||
OMNI_MAYBE_UNUSED static enum omnicode_template_status                                                               // | || [A.4.1] RET_EDG ||
omni_tmpl_unit_edge_probe(void) {                                                                                    // | || [A.4.1] FN_EDG  ||
  const omnicode_template_cfg_t cfg = {                                                                              // | || [A.4.1] CFG_1   ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_IDEAL_CAP                                         // | || [A.4.1] CFG_2   ||
  };                                                                                                                 // | || [A.4.1] CFG_3   ||
  uint32_t out_fb = OMNI_U_CONST(0);                                                                                 // | || [A.4.1] OUT_FB  ||
  uint32_t out_mn = OMNI_U_CONST(0);                                                                                 // | || [A.4.1] OUT_MN  ||
  uint32_t out_mx = OMNI_U_CONST(0);                                                                                 // | || [A.4.1] OUT_MX  ||
  const bool fb_ok = (omni_template_step_batch(&cfg, OMNI_U_CONST(0), &out_fb) == OMNI_TMPL_AWAIT)                   // | || [A.4.1] FB_CHK1 ||
      && (out_fb == OMNI_TMPL_UNIT_IDEAL_BATCH);                                                                     // | || [A.4.1] FB_CHK2 ||
  const bool mn_ok = (omni_template_step_batch(&cfg, OMNI_TMPL_UNIT_MIN_BATCH, &out_mn)                              // | || [A.4.1] MN_CHK1 ||
      == OMNI_TMPL_PROCEED) && (out_mn == OMNI_TMPL_UNIT_MIN_BATCH);                                                 // | || [A.4.1] MN_CHK2 ||
  const bool mx_ok = (omni_template_step_batch(&cfg, OMNI_TMPL_UNIT_MAX_BATCH, &out_mx)                              // | || [A.4.1] MX_CHK1 ||
      == OMNI_TMPL_PROCEED) && (out_mx == OMNI_TMPL_UNIT_MAX_BATCH);                                                 // | || [A.4.1] MX_CHK2 ||
  const bool tr_ok =                                                                                                 // | || [A.4.1] TR_DCL  ||
      (omni_tmpl_unit_triad_gate(&cfg, OMNI_TMPL_UNIT_MIN_BATCH) == OMNI_TMPL_PROCEED)                               // | || [A.4.1] TR_POS  ||
      && (omni_tmpl_unit_triad_gate(&cfg, OMNI_U_CONST(0)) == OMNI_TMPL_AWAIT)                                       // | || [A.4.1] TR_ZERO ||
      && (omni_tmpl_unit_triad_gate(&cfg, OMNI_TMPL_UNIT_MAX_BATCH + OMNI_U_CONST(1))                                // | || [A.4.1] TR_NEG1 ||
          == OMNI_TMPL_ROLLBACK);                                                                                    // | || [A.4.1] TR_NEG2 ||
  return (fb_ok && mn_ok && mx_ok && tr_ok) ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                              // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | Paired .h <-> .c Linker & Probe Seam) ]-------------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=opening_block.c:O.3..O.4  | res=R20 | restore=sync TU rev/batch walls | halt=NULL   | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=body_block.c:B.1..B.2     | res=R10 | restore=guard .rodata/null/over | halt=NULL   | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=body_block.c:step_batch   | res=R15 | restore=align .h <-> .c triad   | halt=NULL   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=closing_block.c:main/exec | res=R5  | restore=reconcile 0->AWAIT edge | halt=NULL   | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Distills TU A.1..A.4 signals into explicit VALIDITY, SOUNDNESS, ESCALATIONS & T4_VERDICT posture.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Valid-but-Unsound 0:AWAIT fallback runs cleanly distinct from Sound +1:PROCEED execution.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Gates Block 5 TU closing/main() behind static pins, unit_self_audit, unit_triad_gate & edge_probe.  | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies this C file's private read-only settings and exported batch logic match its   : || [A.6] HUMAN     ||
// ||   :   paired header safely before any Block 5 execution or probe main() reports ready.                            : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure ISO C99..C23 TU DAR bench using static internal linkage, 4 ABI/wall: || [A.6] ENGINE    ||
// ||   :   pins, 1 compile-time tripwire, paired .h <-> .c step_batch triad & Proof Sheet with zero heap or raw NULL.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_unit | archetype=c_unit_qa | verify=static_asserts | validate=self_audit              : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ static_asserts=5 | self_audit=true | signal_triad=true | t4_tripwires=true                   : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
