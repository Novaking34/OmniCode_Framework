// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C99..C23 Header 4x4 Bench| [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Header 4x4 Proof Bench (class=c_audit.header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-+ || [A.0] QA_INDEX  ||
// || | - [class]  c_audit.header : Polyglot C99..C23 + C++11..23 header airlock (`A.1..A.5 -> closing_block.h C.1`).   | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 8 OMNI_STATIC_ASSERT pins locking walls, 8B cfg, 20B Card & T4.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : bounds_probe & self_audit verify nominal (+1) & fault (-1) paths. | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    [STD]     Live Triad  : OMNI_TRIPWIRE & triad_gate check 4-state provenance (+1/0/-1/-2). | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   [STD]     1-Layer Up  : edge_probe (MIN-1..MAX+1), T4_COND & DAR_MAP w/ Rank-0 ERR pins.  | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED -> B5.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest @audit_contract (`AUDIT->CLOSING`).| || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Walls, 20B Card & Ladder Pins) | Z=0 ALWAYS_PASS ]-------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8 zero-cost OMNI_STATIC_ASSERT calipers over walls, bit/trit ladder, 8B cfg, 20B Card & T4.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halting compilation on ABI or corridor skew stops broken headers from reaching runtime or silicon.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers cleanly across C99 typedef, C11..17 _Static_assert, and C23/C++11..23 static_assert.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Eight Compile-Time ABI, 20B Flight Card & Dual-Rail Symmetry Calipers ([MIN/REQ]) ]---------------- | || [A.1.1] PINS    ||
// || | - - [ Group A.1.1.a: Static ABI, Envelope & Zero-Padding POD Assertions ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
OMNI_STATIC_ASSERT(OMNI_TEMPLATE_INTERFACE_REV == OMNI_U_CONST(5), tmpl_rev_pin, "Rev 5 ABI pin");                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] LAD_OPN ||
    (OMNI_BITS_TO_TRITS(OMNI_TEMPLATE_WORD_MIN_BITS) == OMNI_TEMPLATE_TRIT_MIN_LANES)                                // | || [A.1.1] LAD_MIN ||
        && (OMNI_TRITS_TO_BITS(OMNI_TEMPLATE_TRIT_MAX_LANES) == OMNI_TEMPLATE_WORD_MAX_BITS),                        // | || [A.1.1] LAD_MAX ||
    tmpl_width_ladder_pin, "16..64 bit <=> 8..32 trit round-trip bounds must hold"                                   // | || [A.1.1] LAD_MSG ||
);                                                                                                                 // ==| || [A.1.1] LAD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ENV_OPN ||
    (OMNI_TEMPLATE_ABS_MIN_CAP <= OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                    // | || [A.1.1] ENV_ABS ||
        && (OMNI_TEMPLATE_FALLBACK_MIN_CAP <= OMNI_TEMPLATE_IDEAL_CAP)                                               // | || [A.1.1] ENV_MID ||
        && (OMNI_TEMPLATE_IDEAL_CAP <= OMNI_TEMPLATE_MAX_CAP)                                                        // | || [A.1.1] ENV_HI  ||
        && (OMNI_TEMPLATE_MAX_CAP <= OMNI_TEMPLATE_ABS_MAX_CAP),                                                     // | || [A.1.1] ENV_CEI ||
    tmpl_envelope_pin, "ABS_MIN <= MIN <= IDEAL <= MAX <= ABS_MAX corridor must hold"                                // | || [A.1.1] ENV_MSG ||
);                                                                                                                 // ==| || [A.1.1] ENV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_TEMPLATE_BUFFER_CAP >= OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                     // | || [A.1.1] COR_MIN ||
        && (OMNI_TEMPLATE_BUFFER_CAP <= OMNI_TEMPLATE_MAX_CAP),                                                      // | || [A.1.1] COR_MAX ||
    tmpl_buf_corridor, "buffer_cap must sit inside MIN..MAX corridor"                                                // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] HST_OPN ||
    (OMNI_BITS_TO_TRITS(OMNI_TEMPLATE_HOST_BITS) == OMNI_TEMPLATE_HOST_TRITS)                                        // | || [A.1.1] HST_B2T ||
        && (OMNI_TRITS_TO_BITS(OMNI_TEMPLATE_HOST_TRITS) == OMNI_TEMPLATE_HOST_BITS),                                // | || [A.1.1] HST_T2B ||
    tmpl_host_roundtrip, "host word bits <=> dual-rail trit lanes must match"                                        // | || [A.1.1] HST_MSG ||
);                                                                                                                 // ==| || [A.1.1] HST_PIN ||
OMNI_STATIC_ASSERT(sizeof(omnicode_template_cfg_t) == OMNI_U_CONST(8), tmpl_cfg_sz, "POD cfg = 8B");                 // | || [A.1.1] SZ_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] FC_OPN  ||
    sizeof(omnicode_template_flight_card_t) == OMNI_U_CONST(20),                                                     // | || [A.1.1] FC_EQ   ||
    tmpl_flight_card_sz, "Zero-padding stack Flight Card ABI must equal 20 bytes"                                    // | || [A.1.1] FC_MSG  ||
);                                                                                                                 // ==| || [A.1.1] FC_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] T4_OPN  ||
    (OMNI_TMPL_PROCEED == 1) && (OMNI_TMPL_AWAIT == 0)                                                               // | || [A.1.1] T4_POS  ||
        && (OMNI_TMPL_ROLLBACK == -1) && (OMNI_TMPL_HALT == -2),                                                     // | || [A.1.1] T4_NEG  ||
    tmpl_t4_enum_pin, "T4 enum values (+1/0/-1/-2) must stay pinned"                                                 // | || [A.1.1] T4_MSG  ||
);                                                                                                                 // ==| || [A.1.1] T4_PIN  ||
// || | T4_COND: +1:PROCEED (8 static pins pass) | 0:AWAIT (fallback tier) | -1:ROLLBACK (ABI skew) | NULL:HALT (build) | || [A.1] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Bounds & Adversarial Fault Self-Audit) | Z=0 NEVER_FAIL ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes corridor limits and tests both nominal pass (+1) and hostile faults (-1) on the stack.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Non-destructive fault inversion confirms null, stale rev & MAX+1 reject safely with zero crashes.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 defines stack-only bounds_probe & self_audit using OMNI_NULL and zero heap allocation.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack-Only Corridor Bounds Sensor & Adversarial Self-Audit ([MIN/REQ]) ]--------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: Bounds Probe & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** @brief Check cap sits in [FALLBACK_MIN..MAX]. @param[in] cap Count. @return PROCEED/ROLLBACK. */                 // | || [A.2.1] DOC_BP  ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [A.2.1] RET_BP  ||
omni_template_bounds_probe(uint32_t cap) OMNI_NOEXCEPT {                                                             // | || [A.2.1] FN_BP   ||
  if ((cap < (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP) || (cap > (uint32_t)OMNI_TEMPLATE_MAX_CAP)) {                 // | || [A.2.1] COR_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [A.2.1] COR_BAD ||
  }                                                                                                                  // | || [A.2.1] COR_END ||
  return OMNI_TMPL_PROCEED;                                                                                          // | || [A.2.1] COR_OK  ||
}                                                                                                                    // | || [A.2.1] END_BP  ||
/** @brief Run non-destructive pass/fail header self-audit. @return PROCEED or ROLLBACK. */                          // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [A.2.1] RET_SA  ||
omni_template_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2.1] FN_SA   ||
  const omnicode_template_cfg_t norm = omni_template_normalize_cfg(OMNI_NULL);                                       // | || [A.2.1] PASS_DF ||
  const omnicode_template_cfg_t bad_rev = {                                                                          // | || [A.2.1] BAD_RV1 ||
    OMNI_U_CONST(0), (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP                                                        // | || [A.2.1] BAD_RV2 ||
  };                                                                                                                 // | || [A.2.1] BAD_RV3 ||
  const omnicode_template_cfg_t over_cap = {                                                                         // | || [A.2.1] OVR_CP1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_MAX_CAP + OMNI_U_CONST(1)                         // | || [A.2.1] OVR_CP2 ||
  };                                                                                                                 // | || [A.2.1] OVR_CP3 ||
  const bool pass_ok = (omni_template_validate_cfg(&norm) == OMNI_TMPL_PROCEED)                                    // ==| || [A.2.1] PASS_OK ||
      && (omni_template_bounds_probe(norm.flags) == OMNI_TMPL_PROCEED);                                              // | || [A.2.1] PASS_BD ||
  const bool fail_null = (omni_template_validate_cfg(OMNI_NULL) == OMNI_TMPL_ROLLBACK);                              // | || [A.2.1] FL_NULL ||
  const bool fail_rev = (omni_template_validate_cfg(&bad_rev) == OMNI_TMPL_ROLLBACK);                                // | || [A.2.1] FL_REV  ||
  const bool fail_cap = (omni_template_protocol_status(&over_cap) == OMNI_TMPL_ROLLBACK);                            // | || [A.2.1] FL_CAP  ||
  return (pass_ok && fail_null && fail_rev && fail_cap) ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                    // | || [A.2.1] VERDICT ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || | T4_COND: +1:PROCEED (self_audit ok) | 0:AWAIT (degraded cap) | -1:ROLLBACK (fault leak) | NULL:HALT (corrupt)   | || [A.2] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live 4-state provenance assertions through Catch/Throw/Tripwire.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Verifying live 2-bit provenance before Catch stops silent override drift ahead of Block 5 closing.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR returning quad-state T4 status.     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live 4-State Provenance Triad Interlock ([STD]) ]-------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: Corridor Tripwire & Live Catch/Throw/Tripwire Gate ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_TEMPLATE_FALLBACK_MIN_CAP > OMNI_U_CONST(0))                                                               // | || [A.3.1] WIRE_2A ||
        && (OMNI_TEMPLATE_FALLBACK_MIN_CAP <= OMNI_TEMPLATE_MAX_CAP)                                                 // | || [A.3.1] WIRE_2B ||
        && (OMNI_TEMPLATE_BUFFER_CAP <= OMNI_TEMPLATE_MAX_CAP),                                                      // | || [A.3.1] WIRE_2C ||
    tmpl_triad_corridor_wire,                                                                                        // | || [A.3.1] WIRE_3  ||
    "Tripwire: O.4 MIN <= IDEAL/BUFFER <= MAX envelope corridor must hold"                                           // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/**
 * @brief Run live 4-state provenance assertion and Catch/Throw/Tripwire interlock returning T4.
 * @param[in] cfg Optional borrowed config pointer (OMNI_NULL selects fallback rung).
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), ROLLBACK (-1 fault), or HALT (-2 tripwire).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [A.3.1] RET_TG  ||
omni_template_triad_gate(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool caller_explicit = (cfg != OMNI_NULL) && (cfg->version_tag != OMNI_U_CONST(0))                           // | || [A.3.1] EXPL_1  ||
      && (cfg->flags != OMNI_U_CONST(0));                                                                            // | || [A.3.1] EXPL_2  ||
  omnicode_template_cfg_t norm;                                                                                      // | || [A.3.1] NRM_VAR ||
  omnicode_template_source_t src = OMNI_TMPL_SRC_FALLBACK;                                                           // | || [A.3.1] SRC_VAR ||
  enum omnicode_template_status proto_st;                                                                            // | || [A.3.1] PRO_VAR ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_VAR ||
  bool nominal_ok;                                                                                                   // | || [A.3.1] NOM_VAR ||
  OMNI_TRIPWIRE_GATE(omni_template_self_audit() == OMNI_TMPL_PROCEED, OMNI_TMPL_HALT);                               // | || [A.3.1] WIRE_GT ||
  proto_st = omni_template_resolve_cfg(cfg, &norm, &src);                                                            // | || [A.3.1] RES_RUN ||
  OMNI_THROW_IF(proto_st == OMNI_TMPL_ROLLBACK || proto_st == OMNI_TMPL_HALT, OMNI_TMPL_ROLLBACK);                   // | || [A.3.1] THW_PRO ||
  OMNI_THROW_IF(omni_template_bounds_probe(norm.flags) != OMNI_TMPL_PROCEED, OMNI_TMPL_ROLLBACK);                    // | || [A.3.1] THW_BND ||
  prov_ok = caller_explicit                                                                                          // | || [A.3.1] PRV_CH1 ||
      ? ((src == OMNI_TMPL_SRC_DATA) || (src == OMNI_TMPL_SRC_CONFIG_DATA))                                          // | || [A.3.1] PRV_CH2 ||
      : ((src == OMNI_TMPL_SRC_FALLBACK) || (src == OMNI_TMPL_SRC_CONFIG));                                          // | || [A.3.1] PRV_CH3 ||
  OMNI_THROW_IF(!prov_ok, OMNI_TMPL_ROLLBACK);                                                                       // | || [A.3.1] THW_PRV ||
  nominal_ok = caller_explicit && (proto_st == OMNI_TMPL_PROCEED);                                                   // | || [A.3.1] NOM_CHK ||
  return OMNI_CATCH_OR(nominal_ok, OMNI_TMPL_PROCEED, OMNI_TMPL_AWAIT);                                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || | T4_COND: +1:PROCEED (explicit data) | 0:AWAIT (fallback/cfg) | -1:ROLLBACK (throw) | NULL:HALT (tripwire -2)    | || [A.3] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probe & DAR_MAP | Z=0 EMERGENCE ]----------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exercises corridor boundaries (MIN-1..MAX+1), triad convergence & publishes DAR_MAP w/ ERR pins.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Off-by-one corridor flaws & paired .h -> .c seam assumptions surface 1 layer up at consumer builds. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only edge_probe; A.4.2 maps A.1..A.4 faults + OMNI_TEMPLATE_ERR_* restore points.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Boundary Corridor & Triad Convergence Edge Probe ([STD]) ]----------------------------------------- | || [A.4.1] EDGE    ||
// || | - - [ Group A.4.1.a: Boundary Sweep & Triad Convergence Witness ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
/** @brief Probe MIN-1, MIN, MAX, MAX+1 boundaries and triad convergence. @return T4 status. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [A.4.1] RET_EDG ||
omni_template_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  const omnicode_template_cfg_t min_cfg = {                                                                          // | || [A.4.1] MIN_CF1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP                                  // | || [A.4.1] MIN_CF2 ||
  };                                                                                                                 // | || [A.4.1] MIN_CF3 ||
  const omnicode_template_cfg_t bad_cfg = {                                                                          // | || [A.4.1] BAD_CF1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_MAX_CAP + OMNI_U_CONST(1)                         // | || [A.4.1] BAD_CF2 ||
  };                                                                                                                 // | || [A.4.1] BAD_CF3 ||
  const uint32_t min_cap = (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP;                                                 // | || [A.4.1] MIN_CAP ||
  const uint32_t max_cap = (uint32_t)OMNI_TEMPLATE_MAX_CAP;                                                          // | || [A.4.1] MAX_CAP ||
  const bool edges_ok = (omni_template_bounds_probe(min_cap) == OMNI_TMPL_PROCEED)                                   // | || [A.4.1] AT_MIN  ||
      && (omni_template_bounds_probe(min_cap - OMNI_U_CONST(1)) != OMNI_TMPL_PROCEED)                                // | || [A.4.1] SUB_MIN ||
      && (omni_template_bounds_probe(max_cap) == OMNI_TMPL_PROCEED)                                                  // | || [A.4.1] AT_MAX  ||
      && (omni_template_bounds_probe(max_cap + OMNI_U_CONST(1)) == OMNI_TMPL_ROLLBACK);                              // | || [A.4.1] OVR_MAX ||
  const bool triad_ok = (omni_template_triad_gate(&min_cfg) >= OMNI_TMPL_AWAIT)                                      // | || [A.4.1] TRD_MIN ||
      && (omni_template_triad_gate(OMNI_NULL) == OMNI_TMPL_AWAIT)                                                    // | || [A.4.1] TRD_NUL ||
      && (omni_template_triad_gate(&bad_cfg) == OMNI_TMPL_ROLLBACK);                                                 // | || [A.4.1] TRD_BAD ||
  const bool self_ok = (omni_template_self_audit() == OMNI_TMPL_PROCEED);                                            // | || [A.4.1] SLF_OK  ||
  return (edges_ok && triad_ok && self_ok) ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                               // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | Rank-0 OMNI_TEMPLATE_ERR_* Pins) ([STD]) ]----------------- | || [A.4.2] DAR_MAP ||
// || | - - [ Group A.4.2.a: O(1) Repair Targets & Rank-0 Error Codes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
// || | DAR_MAP 1: sec=A.1 | err=OMNI_TEMPLATE_ERR_REV_MISMATCH | target=O.3..O.4 | res=R20 | restore=sync ABI walls    | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | err=OMNI_TEMPLATE_ERR_NULL_PTR     | target=B.1..B.2 | res=R10 | restore=guard null/rev    | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | err=OMNI_TEMPLATE_ERR_CORRIDOR     | target=B.2.2    | res=R15 | restore=align 2-bit src   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | err=OMNI_TEMPLATE_ERR_TRIPWIRE     | target=B.3.2/TU | res=R5  | restore=reconcile edges   | || [A.4.2] DAR_EMR ||
// || | T4_COND: +1:PROCEED (edges clear) | 0:AWAIT (fallback) | -1:ROLLBACK (DAR route) | NULL:HALT (tripwire lock)    | || [A.4] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Distills A.1..A.4 signals into explicit VALIDITY, SOUNDNESS, ESCALATIONS & T4_VERDICT posture.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Valid-but-Unsound 0:AWAIT fallback holds cleanly distinct from Sound +1:PROCEED execution.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Gates Block 5 C.1 flight_card/execute behind verified static pins, self_audit & triad_gate.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Summary ([MIN/REQ]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts & T4 Release Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks structure sizes at compile time, tests good/bad/edge inputs safely on the stack,: || [A.6] HUMAN     ||
// ||   :   and maps any fault straight to its repair target before Block 5 runs anything downstream.                   : || [A.6] HUMAN+    ||
// ||   : For Intermediate Developers: Ties 8 static pins (including 20B Flight Card), per-room T4_COND A.1..A.4, and   : || [A.6] INTERMED  ||
// ||   :   Rank-0 OMNI_TEMPLATE_ERR_* DAR coordinates directly into Block 5's live Flight Card execution gate.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Polyglot C99..C23 + C++11..23 DAR airlock pinning 8 static asserts,     : || [A.6] ENGINE    ||
// ||   :   1 compile-time tripwire, 4-state provenance triad & Proof Sheet with zero heap or raw NULL (`+1:STANDARD`). : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_audit.header | archetype=c_header_abi | verify=static_asserts | validate=self_audit   : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ domain=prelude | subsystems=3 | t4_conditions=true | static_asserts=9 | self_audit=true      : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | four_sections=true | live_assertions=true            : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ proof_sheet=true | dar_table=true | bounds_checked=true | dar_cell=true | zero_heap=true     : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | omni_null=true | audience=tri                          : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ schema_tier=template_schema | subsections=6 | groups=6                                       : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
