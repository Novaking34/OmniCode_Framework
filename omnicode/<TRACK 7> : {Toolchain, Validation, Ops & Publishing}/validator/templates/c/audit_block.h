// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cell-Level DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.N) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 7 OMNI_STATIC_ASSERT pins locking O.3..O.6 ladder, POD & T4 enum.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : self_audit + bounds_probe verify +1 PROCEED and -1 ROLLBACK paths.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & typed triad_gate (+1/0/-1/-2 T4 status).        | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Edge Probe & Contract : Stack edge probes, A.4..A.N extension seam & @audit_contract truth.  | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Seven Compile-Time ABI, Width & Envelope Pins | Z=0 CALIBERS ]--------------------------------+ || [A.1] PINS      ||
// ||   + - [ DOC: Static Invariants Anchored to Opening O.3..O.6 ] - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Stops builds immediately if minimum limits drift above ceilings, trits desync, or structs change.   : ||                 ||
// ||   : Systems : Zero-cost compile-time calipers pinning Rev 5, 16..64b<=>8..32t, MIN..MAX, POD=8B, and T4 enum.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_STATIC_ASSERT(OMNI_TEMPLATE_INTERFACE_REV == OMNI_U_CONST(5), tmpl_rev_pin, "Rev 5 ABI pin");                 // ==| || [A.1] REV_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] LAD_OPEN  ||
    (OMNI_BITS_TO_TRITS(OMNI_TEMPLATE_WORD_MIN_BITS) == OMNI_TEMPLATE_TRIT_MIN_LANES)                                // | || [A.1] LAD_MIN   ||
        && (OMNI_TRITS_TO_BITS(OMNI_TEMPLATE_TRIT_MAX_LANES) == OMNI_TEMPLATE_WORD_MAX_BITS),                        // | || [A.1] LAD_MAX   ||
    tmpl_width_ladder_pin, "16..64 bit <=> 8..32 trit round-trip bounds must hold"                                   // | || [A.1] LAD_MSG   ||
);                                                                                                                 // ==| || [A.1] LAD_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ENV_OPEN  ||
    (OMNI_TEMPLATE_FALLBACK_MIN_CAP > OMNI_U_CONST(0))                                                               // | || [A.1] ENV_NZ    ||
        && (OMNI_TEMPLATE_FALLBACK_MIN_CAP <= OMNI_TEMPLATE_IDEAL_CAP)                                               // | || [A.1] ENV_MID   ||
        && (OMNI_TEMPLATE_IDEAL_CAP <= OMNI_TEMPLATE_MAX_CAP),                                                       // | || [A.1] ENV_HI    ||
    tmpl_envelope_pin, "MIN <= IDEAL <= MAX fallback envelope must hold"                                             // | || [A.1] ENV_MSG   ||
);                                                                                                                 // ==| || [A.1] ENV_PIN   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] CORR_OPEN ||
    (OMNI_TEMPLATE_BUFFER_CAP >= OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                     // | || [A.1] CORR_MIN  ||
        && (OMNI_TEMPLATE_BUFFER_CAP <= OMNI_TEMPLATE_MAX_CAP),                                                      // | || [A.1] CORR_MAX  ||
    tmpl_buf_corridor, "buffer_cap must sit inside MIN..MAX corridor"                                                // | || [A.1] CORR_MSG  ||
);                                                                                                                 // ==| || [A.1] CORR_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] HOST_OPEN ||
    (OMNI_BITS_TO_TRITS(OMNI_TEMPLATE_HOST_BITS) == OMNI_TEMPLATE_HOST_TRITS)                                        // | || [A.1] HOST_B2T  ||
        && (OMNI_TRITS_TO_BITS(OMNI_TEMPLATE_HOST_TRITS) == OMNI_TEMPLATE_HOST_BITS),                                // | || [A.1] HOST_T2B  ||
    tmpl_host_roundtrip, "host word bits <=> dual-rail trit lanes must match"                                        // | || [A.1] HOST_MSG  ||
);                                                                                                                 // ==| || [A.1] HOST_PIN  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_template_cfg_t) == OMNI_U_CONST(8), tmpl_cfg_sz, "POD cfg = 8B");                 // | || [A.1] SIZE_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] T4_OPEN   ||
    (OMNI_TMPL_PROCEED == 1) && (OMNI_TMPL_AWAIT == 0)                                                               // | || [A.1] T4_POS    ||
        && (OMNI_TMPL_ROLLBACK == -1) && (OMNI_TMPL_HALT == -2),                                                     // | || [A.1] T4_NEG    ||
    tmpl_t4_enum_pin, "T4 enum values (+1/0/-1/-2) must stay pinned"                                                 // | || [A.1] T4_MSG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Pass & Fail Cell Self-Audit | Z=0 RUNTIME PROBE ]---------------------------+ || [A.2] AUDIT     ||
// ||   + - [ DOC: Stack-Only Pass (+1) & Falsification (-1) Sensor ] - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Tests both when the cell works cleanly and when bad inputs should fail safely without crashing.     : ||                 ||
// ||   : Systems : Non-destructive stack-only self-audit (zero heap, zero global mutation, OMNI_NULL only).            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Verify caller capacity lies inside O.4 [FALLBACK_MIN_CAP .. MAX_CAP] corridor.                            // | || [A.2] DOC_BP1   ||
/// @note Everyday: Rejects capacities below safe minimum or above ceiling before use.                               // | || [A.2] DOC_BP2   ||
/// @note Systems: Pure inline range check over O.4 corridor without allocation.                                     // | || [A.2] DOC_BP3   ||
/// @param[in] cap Candidate stack or buffer capacity count to evaluate.                                             // | || [A.2] DOC_BP4   ||
/// @return OMNI_TMPL_PROCEED (+1) inside [MIN..MAX], else OMNI_TMPL_ROLLBACK (-1).                                  // | || [A.2] DOC_BP5   ||
/// @retval OMNI_TMPL_PROCEED (+1): cap rests cleanly inside O.4 MIN..MAX bounds.                                    // | || [A.2] DOC_BP6   ||
/// @retval OMNI_TMPL_ROLLBACK (-1): cap falls below MIN or exceeds MAX ceiling.                                     // | || [A.2] DOC_BP7   ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | ||                 ||
omni_template_bounds_probe(uint32_t cap) OMNI_NOEXCEPT {                                                             // | || [A.2] BOUNDS    ||
  /* Reject out-of-corridor sizes upfront so downstream slab indexing cannot overrun. */                             // | || [A.2] WHY_CORR  ||
  if ((cap < (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP) || (cap > (uint32_t)OMNI_TEMPLATE_MAX_CAP)) {                 // | || [A.2] CORR_CHK  ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | ||                 ||
  }                                                                                                                  // | ||                 ||
  return OMNI_TMPL_PROCEED;                                                                                          // | ||                 ||
}                                                                                                                    // | ||                 ||
/// @brief Execute non-destructive pass/fail cell self-audit across nominal and fault vectors.                       // | || [A.2] DOC_SA1   ||
/// @note Everyday: Tests both nominal fallback and intentionally invalid configs without crashing.                  // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only audit verifying nominal, OMNI_NULL, stale rev & MAX+1 faults.                          // | || [A.2] DOC_SA3   ||
/// @return OMNI_TMPL_PROCEED (+1) when all nominal & fault vectors hold, else ROLLBACK (-1).                        // | || [A.2] DOC_SA4   ||
/// @retval OMNI_TMPL_PROCEED (+1): Default normalization passes and faults reject cleanly.                          // | || [A.2] DOC_SA5   ||
/// @retval OMNI_TMPL_ROLLBACK (-1): Nominal or fault-inversion invariant drifted.                                   // | || [A.2] DOC_SA6   ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | ||                 ||
omni_template_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2] SELF      ||
  const omnicode_template_cfg_t norm = omni_template_normalize_cfg(OMNI_NULL);                                       // | || [A.2] PASS_DEF  ||
  const omnicode_template_cfg_t bad_rev = {                                                                          // | || [A.2] FAIL_REV  ||
    OMNI_U_CONST(0), (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP                                                        // | ||                 ||
  };                                                                                                                 // | ||                 ||
  const omnicode_template_cfg_t over_cap = {                                                                         // | || [A.2] FAIL_CAP  ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV, (uint32_t)OMNI_TEMPLATE_MAX_CAP + OMNI_U_CONST(1)                         // | ||                 ||
  };                                                                                                                 // | ||                 ||
  /* Verify both nominal pass and negative fault vectors behave predictably with zero globals. */                    // | || [A.2] WHY_VECT  ||
  const bool pass_ok = (omni_template_validate_cfg(&norm) == OMNI_TMPL_PROCEED)                                    // ==| || [A.2] ALWAYS_OK ||
      && (omni_template_bounds_probe(norm.flags) == OMNI_TMPL_PROCEED);                                              // | ||                 ||
  const bool fail_null = (omni_template_validate_cfg(OMNI_NULL) == OMNI_TMPL_ROLLBACK);                              // | || [A.2] NEVER_NUL ||
  const bool fail_rev = (omni_template_validate_cfg(&bad_rev) == OMNI_TMPL_ROLLBACK);                                // | || [A.2] NEVER_REV ||
  const bool fail_cap = (omni_template_protocol_status(&over_cap) == OMNI_TMPL_ROLLBACK);                            // | || [A.2] NEVER_CAP ||
  return (pass_ok && fail_null && fail_rev && fail_cap) ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                    // | || [A.2] VERDICT   ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_TEMPLATE_FALLBACK_MIN_CAP > OMNI_U_CONST(0))                                                               // | || [A.3] WIRE_2A   ||
        && (OMNI_TEMPLATE_FALLBACK_MIN_CAP <= OMNI_TEMPLATE_MAX_CAP)                                                 // | || [A.3] WIRE_2B   ||
        && (OMNI_TEMPLATE_BUFFER_CAP <= OMNI_TEMPLATE_MAX_CAP),                                                      // | || [A.3] WIRE_2C   ||
    tmpl_triad_corridor_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: O.4 MIN <= IDEAL/BUFFER <= MAX envelope corridor must hold"                                           // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Run triad gate returning T4 verdict (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT).                          // | || [A.3] DOC_TG1   ||
/// @note Everyday: Grades normal config (+1), safe fallback (0), bad config (-1), or halt (-2).                     // | || [A.3] DOC_TG2   ||
/// @note Systems: Executes OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR interlock cleanly.                  // | || [A.3] DOC_TG3   ||
/// @param[in] cfg Optional borrowed configuration pointer evaluated through Catch/Throw/Tripwire.                   // | || [A.3] DOC_TG4   ||
/// @return Enumerated quad-state omnicode_template_status verdict (+1/0/-1/-2).                                     // | || [A.3] DOC_TG5   ||
/// @retval OMNI_TMPL_PROCEED (+1): Explicit verified input ready at full chassis speed.                             // | || [A.3] DOC_TG6   ||
/// @retval OMNI_TMPL_AWAIT (0): Fallback defaults caught safely via OMNI_CATCH_OR.                                  // | || [A.3] DOC_TG7   ||
/// @retval OMNI_TMPL_ROLLBACK (-1): Invalid revision or capacity caught by OMNI_THROW_IF.                           // | || [A.3] DOC_TG8   ||
/// @retval OMNI_TMPL_HALT (-2): Baseline omni_template_self_audit failed on tripwire gate.                          // | || [A.3] DOC_TG9   ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [A.3] TRIAD_RET ||
omni_template_triad_gate(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                         // | || [A.3] TRIAD_FN  ||
  const bool caller_explicit = (cfg != OMNI_NULL) && (cfg->version_tag != OMNI_U_CONST(0))                           // | || [A.3] EXPLICIT  ||
      && (cfg->flags != OMNI_U_CONST(0));                                                                            // | || [A.3] EXP_FLAG  ||
  omnicode_template_cfg_t norm;                                                                                      // | || [A.3] NORM_DECL ||
  enum omnicode_template_status proto_st;                                                                            // | || [A.3] PROTO_ST  ||
  bool nominal_ok;                                                                                                   // | || [A.3] NOM_DECL  ||
  /* Fail-closed tripwire: abort before inspecting caller input if self-audit health fails. */                       // | || [A.3] WHY_WIRE  ||
  OMNI_TRIPWIRE_GATE(omni_template_self_audit() == OMNI_TMPL_PROCEED, OMNI_TMPL_HALT);                               // | || [A.3] GATE_WIRE ||
  norm = omni_template_normalize_cfg(cfg);                                                                           // | || [A.3] NORM_CALL ||
  OMNI_THROW_IF(omni_template_validate_cfg(&norm) != OMNI_TMPL_PROCEED, OMNI_TMPL_ROLLBACK);                         // | || [A.3] THROW_REV ||
  OMNI_THROW_IF(omni_template_bounds_probe(norm.flags) != OMNI_TMPL_PROCEED, OMNI_TMPL_ROLLBACK);                    // | || [A.3] THROW_BND ||
  proto_st = omni_template_protocol_status(&norm);                                                                   // | || [A.3] PROTO_GET ||
  OMNI_THROW_IF(proto_st == OMNI_TMPL_ROLLBACK || proto_st == OMNI_TMPL_HALT, OMNI_TMPL_ROLLBACK);                   // | || [A.3] THROW_PRO ||
  nominal_ok = caller_explicit && (proto_st == OMNI_TMPL_PROCEED);                                                   // | || [A.3] NOMINAL   ||
  return OMNI_CATCH_OR(nominal_ok, OMNI_TMPL_PROCEED, OMNI_TMPL_AWAIT);                                              // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : OMNI_CATCH_OR yields PROCEED (+1) or AWAIT (0) on fallback/degraded MIN rung.     : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : OMNI_THROW_IF rejects invalid rev or out-of-corridor cap cleanly with -1 return.  : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : OMNI_TRIPWIRE (build) + OMNI_TRIPWIRE_GATE (runtime -2) lock unsafe state.        : || [A.3] TRIPWIRE  ||
// ||   : T4 Gate (+1/0/-1/NULL)    : AUDIT --> CLOSING clears Block 5 only after static pins + self_audit hold.        : || [A.3] T4_GATE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Edge Cases, A.4..A.N Seam, Dual WHY & @audit_contract | Z=0 EMERGENCE ]-----------------------+ || [A.4] EMERGE    ||
// ||   + - [ DOC: Boundary Edge Probe & Extensible A.4..A.N Seam ] - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Checks exact edge boundaries and leaves room A.4..A.N open to add special domain checks later.      : ||                 ||
// ||   : Systems : Stress-probes min-1/min/max corridor limits & wires cell telemetry toward 1:1 tests and DAR loops.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Execute non-destructive edge probe across min, min-1, max, triad gate & self-audit.                       // | || [A.4] DOC_EG1   ||
/// @note Everyday: Checks off-by-one corridor boundaries and triad fallback paths cleanly.                          // | || [A.4] DOC_EG2   ||
/// @note Systems: Probes min-1/min/max/max+1 edges plus +1/0/-1 triad convergence.                                  // | || [A.4] DOC_EG3   ||
/// @return OMNI_TMPL_PROCEED (+1) if edge & triad checks hold, else ROLLBACK (-1).                                  // | || [A.4] DOC_EG4   ||
/// @retval OMNI_TMPL_PROCEED (+1): All corridor boundaries and triad branches behave cleanly.                       // | || [A.4] DOC_EG5   ||
/// @retval OMNI_TMPL_ROLLBACK (-1): One or more boundary edge probes failed.                                        // | || [A.4] DOC_EG6   ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | ||                 ||
omni_template_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4] EDGE      ||
  const omnicode_template_cfg_t min_cfg = {                                                                          // | || [A.4] MIN_CFG_1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV,                                                                           // | || [A.4] MIN_CFG_2 ||
    (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP                                                                         // | || [A.4] MIN_CFG_3 ||
  };                                                                                                                 // | || [A.4] MIN_CFG_4 ||
  const omnicode_template_cfg_t bad_cfg = {                                                                          // | || [A.4] BAD_CFG_1 ||
    (uint32_t)OMNI_TEMPLATE_INTERFACE_REV,                                                                           // | || [A.4] BAD_CFG_2 ||
    (uint32_t)OMNI_TEMPLATE_MAX_CAP + (uint32_t)OMNI_U_CONST(1)                                                      // | || [A.4] BAD_CFG_3 ||
  };                                                                                                                 // | || [A.4] BAD_CFG_4 ||
  const uint32_t min_cap = (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP;                                                 // | || [A.4] MIN_CAP   ||
  const uint32_t max_cap = (uint32_t)OMNI_TEMPLATE_MAX_CAP;                                                          // | || [A.4] MAX_CAP   ||
  const bool at_min = (omni_template_bounds_probe(min_cap) == OMNI_TMPL_PROCEED);                                    // | || [A.4] AT_MIN    ||
  const bool below_min = (omni_template_bounds_probe(min_cap - 1U) != OMNI_TMPL_PROCEED);                            // | || [A.4] SUB_MIN   ||
  const bool at_max = (omni_template_bounds_probe(max_cap) == OMNI_TMPL_PROCEED);                                    // | || [A.4] AT_MAX    ||
  const bool over_max = (omni_template_bounds_probe(max_cap + 1U) == OMNI_TMPL_ROLLBACK);                            // | || [A.4] OVER_MAX  ||
  const bool triad_ok = (omni_template_triad_gate(&min_cfg) >= OMNI_TMPL_AWAIT)                                      // | || [A.4] TRIAD_1   ||
      && (omni_template_triad_gate(OMNI_NULL) == OMNI_TMPL_AWAIT)                                                    // | || [A.4] TRIAD_2   ||
      && (omni_template_triad_gate(&bad_cfg) == OMNI_TMPL_ROLLBACK);                                                 // | || [A.4] TRIAD_3   ||
  const bool self_ok = (omni_template_self_audit() == OMNI_TMPL_PROCEED);                                            // | || [A.4] SELF_OK   ||
  return (at_min && below_min && at_max && over_max && triad_ok && self_ok)                                        // ==| || [A.4] EDGE_GATE ||
      ? OMNI_TMPL_PROCEED : OMNI_TMPL_ROLLBACK;                                                                      // | ||                 ||
}                                                                                                                    // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Runs safe self-checks (good path, bad path, min/max limits, edge checks) right inside  : || [A.4] HUMAN     ||
// ||   :   this file before Block 5 runs anything, and keeps A.4..A.N ready for custom verification or validation rooms: ||                 ||
// ||   : For Systems Programmers & Architects: Cell-level DAR membrane linking O.4 min/max bounds & Body B.1..B.N into : || [A.4] ENGINE    ||
// ||   :   non-destructive A.1..A.N probes without heap, raw NULL, or execution leakage prior to AUDIT --> CLOSING.    : ||                 ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=8             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
