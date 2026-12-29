// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Sub-Orch O(frontier) QA  | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Sub-Orch 4x4 Bench (class=c_audit.sub_orchestrator | A.0->A.1..A.6 | AUDIT->CLOSING) | Z=0 ]+ || [A.0] QA_INDEX  ||
// || | - [class]  c_audit.sub_orchestrator : Once-guarded AUDIT_H O(frontier) bench verifying DAG mask & 20B Card ABI. | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 9 OMNI_STATIC_ASSERT pins locking masks, 8B/20B/16B PODs & T4.    | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : O(frontier) self_audit rejects bad DAG masks, null & MAX+1.       | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    [STD]     Live Triad  : OMNI_TRIPWIRE & triad_gate check DAG coherence & 4-state source.  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   [STD]     1-Layer Up  : edge_probe (all 4 mask permutations) & DAR_MAP w/ Rank-0 ERR pins.| || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : Executable `omni_sub_orch_proof_sheet` (16B POD, 1x baton) -> B5. | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest @audit_contract (`AUDIT->CLOSING`).| || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_AUDIT_H                                                                             // | || [A.1] AUD_IF    ||
/**
 * @brief Once-guard locking sub-orchestrator static assertions and O(frontier) audit routines.
 * @note Invariant: Prevents duplicate `OMNI_STATIC_ASSERT` evaluation on re-entrant `#include`.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]` on missing guard.
 */                                                                                                                  // | || [A.1] DOC_AUD   ||
#define OMNICODE_TRACKN_SUB_ORCH_AUDIT_H                                                                           // ==| || [PIN] AUDIT_GRD ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (uint16_t Mask, 8B Cfg & 20B Card Pins) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers over uint16_t masks, walls, 8B/20B/16B PODs & T4.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ghost bits or silent struct padding can cross into runtime when Block 4 pins halt compilation. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 runs once inside AUDIT_H across C99..C23 and C++11..23 with zero runtime overhead.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Nine Compile-Time uint16_t Mask, ABI, 20B Card & 16B Proof Sheet Calipers ([MIN/REQ]) ]------------ | || [A.1.1] PINS    ||
// || | - - [ Group A.1.1.a: Bitmask Disjointness, Envelope & POD Layout Pins ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
OMNI_STATIC_ASSERT(OMNI_SUB_ORCH_INTERFACE_REV == OMNI_U_CONST(5), so_rev_pin, "Rev 5 ABI pin");                   // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] DIS_OPN ||
    (OMNI_SUB_ORCH_BIT_LEAF0 & OMNI_SUB_ORCH_BIT_LEAF1) == OMNI_U_CONST(0),                                          // | || [A.1.1] DIS_AND ||
    so_leaf_bits_disjoint, "Concrete leaf bitmask positions must be strictly disjoint"                               // | || [A.1.1] DIS_MSG ||
);                                                                                                                 // ==| || [A.1.1] DIS_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ALL_OPN ||
    OMNI_SUB_ORCH_MASK_ALL == OMNI_U_CONST(0x0003),                                                                  // | || [A.1.1] ALL_EQ  ||
    so_mask_all_exact, "Sub-orchestrator MASK_ALL must equal exact concrete leaf union"                              // | || [A.1.1] ALL_MSG ||
);                                                                                                                 // ==| || [A.1.1] ALL_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ENV_OPN ||
    (OMNI_SUB_ORCH_ABS_MIN_CAP <= OMNI_SUB_ORCH_MIN_CAP)                                                             // | || [A.1.1] ENV_LO  ||
        && (OMNI_SUB_ORCH_MIN_CAP <= OMNI_SUB_ORCH_IDEAL_CAP)                                                        // | || [A.1.1] ENV_MID ||
        && (OMNI_SUB_ORCH_IDEAL_CAP <= OMNI_SUB_ORCH_MAX_CAP)                                                        // | || [A.1.1] ENV_HI  ||
        && (OMNI_SUB_ORCH_MAX_CAP <= OMNI_SUB_ORCH_ABS_MAX_CAP),                                                     // | || [A.1.1] ENV_CEI ||
    so_envelope_pin, "ABS_MIN <= MIN <= IDEAL <= MAX <= ABS_MAX corridor must hold"                                  // | || [A.1.1] ENV_MSG ||
);                                                                                                                 // ==| || [A.1.1] ENV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] HST_OPN ||
    (OMNI_BITS_TO_TRITS(OMNI_SUB_ORCH_HOST_BITS) == OMNI_SUB_ORCH_HOST_TRITS)                                        // | || [A.1.1] HST_B2T ||
        && (OMNI_TRITS_TO_BITS(OMNI_SUB_ORCH_HOST_TRITS) == OMNI_SUB_ORCH_HOST_BITS),                                // | || [A.1.1] HST_T2B ||
    so_host_roundtrip, "host word bits <=> dual-rail trit lanes must match"                                          // | || [A.1.1] HST_MSG ||
);                                                                                                                 // ==| || [A.1.1] HST_PIN ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sub_orch_cfg_t) == OMNI_U_CONST(8), so_cfg_sz, "POD cfg = 8B");                   // | || [A.1.1] SZ_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] FC_OPN  ||
    sizeof(omnicode_sub_orch_flight_card_t) == OMNI_U_CONST(20),                                                     // | || [A.1.1] FC_EQ   ||
    so_flight_card_sz, "Zero-padding stack Flight Card ABI must equal 20 bytes"                                      // | || [A.1.1] FC_MSG  ||
);                                                                                                                 // ==| || [A.1.1] FC_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PS_OPN  ||
    sizeof(omnicode_sub_orch_proof_sheet_t) == OMNI_U_CONST(16),                                                     // | || [A.1.1] PS_EQ   ||
    so_proof_sheet_sz, "Zero-padding stack Proof Sheet ABI must equal 16 bytes"                                      // | || [A.1.1] PS_MSG  ||
);                                                                                                                 // ==| || [A.1.1] PS_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] T4_OPN  ||
    (OMNI_SO_PROCEED == 1) && (OMNI_SO_AWAIT == 0)                                                                   // | || [A.1.1] T4_POS  ||
        && (OMNI_SO_ROLLBACK == -1) && (OMNI_SO_HALT == -2),                                                         // | || [A.1.1] T4_NEG  ||
    so_t4_enum_pin, "T4 enum values (+1/0/-1/-2) must stay pinned"                                                   // | || [A.1.1] T4_MSG  ||
);                                                                                                                 // ==| || [A.1.1] T4_PIN  ||
// || | T4_COND: +1:PROCEED (9 static pins pass) | 0:AWAIT (subset active) | -1:ROLLBACK (mask skew) | NULL:HALT (err)  | || [A.1] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (O(frontier) DAG & Fault Self-Audit) | Z=0 NEVER_FAIL ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs O(frontier) checks proving coherent masks pass while orphan/unknown bits & bad cfgs roll back. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Trusts upstream sealed batons in O(1) instead of re-climbing lower ladders exponentially.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 tests nominal mask + bad orphan bit + unknown high bit + null/rev/over-cap faults on stack.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack-Only O(frontier) DAG & Adversarial Fault Self-Audit ([MIN/REQ]) ]---------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: Coherent Mask Acceptance & Hostile Fault Rejection ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * @brief Run non-destructive O(frontier) sub-orchestrator self-audit across DAG & config faults.
 * @return OMNI_SO_PROCEED (+1) iff coherent masks pass while orphan/alien bits (`0x0F12`), null
 *   (`0x0F11`), stale rev, and MAX+1 (`0x0F13`) reject cleanly; otherwise OMNI_SO_ROLLBACK (-1).
 */                                                                                                                  // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [A.2.1] RET_SA  ||
omni_sub_orch_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2.1] FN_SA   ||
  const omnicode_sub_orch_cfg_t norm = omni_sub_orch_normalize_cfg(OMNI_NULL);                                       // | || [A.2.1] PASS_DF ||
  const omnicode_sub_orch_cfg_t bad_rev = {                                                                          // | || [A.2.1] BAD_RV1 ||
    OMNI_U_CONST(0), (uint32_t)OMNI_SUB_ORCH_MIN_CAP                                                                 // | || [A.2.1] BAD_RV2 ||
  };                                                                                                                 // | || [A.2.1] BAD_RV3 ||
  const omnicode_sub_orch_cfg_t over_cap = {                                                                         // | || [A.2.1] OVR_CP1 ||
    (uint32_t)OMNI_SUB_ORCH_INTERFACE_REV, (uint32_t)OMNI_SUB_ORCH_MAX_CAP + OMNI_U_CONST(1)                         // | || [A.2.1] OVR_CP2 ||
  };                                                                                                                 // | || [A.2.1] OVR_CP3 ||
  const uint16_t orphan_mask = (uint16_t)OMNI_SUB_ORCH_BIT_LEAF1;                                                    // | || [A.2.1] ORP_MSK ||
  const uint16_t alien_mask = (uint16_t)(OMNI_SUB_ORCH_MASK_ALL + OMNI_U_CONST(1));                                  // | || [A.2.1] ALN_MSK ||
  const bool dag_ok = omni_sub_orch_mask_coherent((uint16_t)OMNI_SUB_ORCH_MASK_ALL)                                  // | || [A.2.1] DAG_ALL ||
      && omni_sub_orch_mask_coherent((uint16_t)OMNI_SUB_ORCH_BIT_LEAF0)                                              // | || [A.2.1] DAG_L0  ||
      && !omni_sub_orch_mask_coherent(orphan_mask) && !omni_sub_orch_mask_coherent(alien_mask);                      // | || [A.2.1] DAG_BAD ||
  const bool cfg_ok = (omni_sub_orch_validate_cfg(&norm) == OMNI_SO_PROCEED)                                       // ==| || [A.2.1] PASS_OK ||
      && (omni_sub_orch_validate_cfg(OMNI_NULL) == OMNI_SO_ROLLBACK)                                                 // | || [A.2.1] FL_NULL ||
      && (omni_sub_orch_validate_cfg(&bad_rev) == OMNI_SO_ROLLBACK)                                                  // | || [A.2.1] FL_REV  ||
      && (omni_sub_orch_protocol_status((uint16_t)OMNI_SUB_ORCH_MASK_ALL, &over_cap)                                 // | || [A.2.1] FL_CAP1 ||
          == OMNI_SO_ROLLBACK);                                                                                      // | || [A.2.1] FL_CAP2 ||
  return (dag_ok && cfg_ok) ? OMNI_SO_PROCEED : OMNI_SO_ROLLBACK;                                                    // | || [A.2.1] VERDICT ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || | T4_COND: +1:PROCEED (self_audit ok) | 0:AWAIT (selective mask) | -1:ROLLBACK (DAG/cfg) | NULL:HALT (corrupt)    | || [A.2] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and gates live DAG mask + 4-state provenance via Catch/Throw/Tripwire order.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents incoherent leaf subsets or silent override drift from entering Block 5 Flight Cards.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 executes OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR over mask and config.           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live DAG/Provenance Triad Interlock ([STD]) ]------------------------------ | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: Corridor Tripwire & Live Sub-Orchestrator Triad Gate ] - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_SUB_ORCH_MASK_ALL != OMNI_U_CONST(0))                                                                      // | || [A.3.1] WIRE_2A ||
        && (OMNI_SUB_ORCH_MIN_CAP > OMNI_U_CONST(0))                                                                 // | || [A.3.1] WIRE_2B ||
        && (OMNI_SUB_ORCH_MIN_CAP <= OMNI_SUB_ORCH_MAX_CAP),                                                         // | || [A.3.1] WIRE_2C ||
    so_triad_corridor_wire,                                                                                          // | || [A.3.1] WIRE_3  ||
    "Tripwire: sub-orchestrator leaf mask and MIN..MAX corridor must hold"                                           // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/**
 * @brief Run live DAG coherence and 4-state provenance triad gate returning T4 verdict.
 * @param[in] mask Active or requested uint16_t leaf bitmask to verify for DAG coherence.
 * @param[in] cfg Optional borrowed config pointer (OMNI_NULL selects fallback rung).
 * @return OMNI_SO_PROCEED (+1), AWAIT (0 fallback/subset), ROLLBACK (-1), or HALT (-2 tripwire).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [A.3.1] RET_TG  ||
omni_sub_orch_triad_gate(uint16_t mask, const omnicode_sub_orch_cfg_t *cfg) OMNI_NOEXCEPT {                          // | || [A.3.1] FN_TG   ||
  omnicode_sub_orch_cfg_t norm;                                                                                      // | || [A.3.1] NRM_VAR ||
  omnicode_sub_orch_source_t src = OMNI_SO_SRC_FALLBACK;                                                             // | || [A.3.1] SRC_VAR ||
  enum omnicode_sub_orch_status proto_st;                                                                            // | || [A.3.1] PRO_VAR ||
  bool full_and_explicit;                                                                                            // | || [A.3.1] FUL_VAR ||
  OMNI_TRIPWIRE_GATE(omni_sub_orch_self_audit() == OMNI_SO_PROCEED, OMNI_SO_HALT);                                   // | || [A.3.1] WIRE_GT ||
  OMNI_THROW_IF(!omni_sub_orch_mask_coherent(mask), OMNI_SO_ROLLBACK);                                               // | || [A.3.1] THW_DAG ||
  proto_st = omni_sub_orch_resolve_cfg(cfg, &norm, &src);                                                            // | || [A.3.1] RES_RUN ||
  OMNI_THROW_IF(proto_st == OMNI_SO_ROLLBACK || proto_st == OMNI_SO_HALT, OMNI_SO_ROLLBACK);                         // | || [A.3.1] THW_PRO ||
  full_and_explicit = (mask == (uint16_t)OMNI_SUB_ORCH_MASK_ALL)                                                     // | || [A.3.1] FUL_1   ||
      && (proto_st == OMNI_SO_PROCEED)                                                                               // | || [A.3.1] FUL_2   ||
      && ((src == OMNI_SO_SRC_DATA) || (src == OMNI_SO_SRC_CONFIG_DATA));                                            // | || [A.3.1] FUL_3   ||
  return OMNI_CATCH_OR(full_and_explicit, OMNI_SO_PROCEED, OMNI_SO_AWAIT);                                         // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || | T4_COND: +1:PROCEED (full mask+data) | 0:AWAIT (subset/fb) | -1:ROLLBACK (throw) | NULL:HALT (tripwire -2)      | || [A.3] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probe & DAR_MAP | Z=0 EMERGENCE ]----------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps all coherent/incoherent leaf mask states, triad convergence & publishes Rank-0 DAR_MAP.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms parent floor trunks can rely on O(1) earned sub-orchestrator batons without re-climbing.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 sweeps 0x0000..0x0003 + bad mask; A.4.2 maps A.1..A.4 faults + OMNI_SUB_ORCH_ERR_* pointers.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Leaf-Mask Permutation & Triad Convergence Edge Probe ([STD]) ]------------------------------------- | || [A.4.1] EDGE    ||
// || | - - [ Group A.4.1.a: Coherent/Incoherent Mask Sweep & Convergence ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
/**
 * @brief Sweep `0x0000..0x0003` leaf mask permutations and triad convergence on the stack.
 * @return OMNI_SO_PROCEED (+1) iff full, selective, fallback, and orphan mask transitions all
 *   match invariants; otherwise OMNI_SO_ROLLBACK (-1) routed to `OMNI_SUB_ORCH_ERR_TRIPWIRE`.
 */                                                                                                                  // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [A.4.1] RET_EDG ||
omni_sub_orch_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  const omnicode_sub_orch_cfg_t min_cfg = {                                                                          // | || [A.4.1] MIN_CF1 ||
    (uint32_t)OMNI_SUB_ORCH_INTERFACE_REV, (uint32_t)OMNI_SUB_ORCH_MIN_CAP                                           // | || [A.4.1] MIN_CF2 ||
  };                                                                                                                 // | || [A.4.1] MIN_CF3 ||
  const uint16_t all_m = (uint16_t)OMNI_SUB_ORCH_MASK_ALL;                                                           // | || [A.4.1] ALL_M   ||
  const uint16_t l0_m = (uint16_t)OMNI_SUB_ORCH_BIT_LEAF0;                                                           // | || [A.4.1] L0_M    ||
  const uint16_t l1_m = (uint16_t)OMNI_SUB_ORCH_BIT_LEAF1;                                                           // | || [A.4.1] L1_M    ||
  const bool triad_ok = (omni_sub_orch_triad_gate(all_m, &min_cfg) == OMNI_SO_PROCEED)                               // | || [A.4.1] TRD_ALL ||
      && (omni_sub_orch_triad_gate(l0_m, &min_cfg) == OMNI_SO_AWAIT)                                                 // | || [A.4.1] TRD_SUB ||
      && (omni_sub_orch_triad_gate(all_m, OMNI_NULL) == OMNI_SO_AWAIT)                                               // | || [A.4.1] TRD_NUL ||
      && (omni_sub_orch_triad_gate(l1_m, &min_cfg) == OMNI_SO_ROLLBACK);                                             // | || [A.4.1] TRD_BAD ||
  const bool self_ok = (omni_sub_orch_self_audit() == OMNI_SO_PROCEED);                                              // | || [A.4.1] SLF_OK  ||
  return (triad_ok && self_ok) ? OMNI_SO_PROCEED : OMNI_SO_ROLLBACK;                                               // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | Rank-0 OMNI_SUB_ORCH_ERR_* Pins) ([STD]) ]----------------- | || [A.4.2] DAR_MAP ||
// || | - - [ Group A.4.2.a: O(1) Repair Targets & Rank-0 Error Codes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
// || | DAR_MAP 1: sec=A.1 | err=OMNI_SUB_ORCH_ERR_DAG_MASK | target=O.3.1    | res=R20 | restore=sync uint16_t masks   | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | err=OMNI_SUB_ORCH_ERR_NULL_PTR | target=B.2.1    | res=R10 | restore=guard DAG/null/rev    | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | err=OMNI_SUB_ORCH_ERR_CORRIDOR | target=B.2.2    | res=R15 | restore=align 2-bit src/cap   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | err=OMNI_SUB_ORCH_ERR_TRIPWIRE | target=B.1/leaf | res=R5  | restore=reconcile leaf route  | || [A.4.2] DAR_EMR ||
// || | T4_COND: +1:PROCEED (all edges ok) | 0:AWAIT (subset) | -1:ROLLBACK (DAR route) | NULL:HALT (tripwire lock)     | || [A.4] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `omnicode_sub_orch_proof_sheet_t` once (1x) over Sec 1..Sec 4 criteria & DAG baton. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 read one earned baton instead of re-auditing.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `omni_sub_orch_proof_sheet` releases `0x10000 | mask` strictly when `validity > 0 && t4 >= 0`.      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned DAG Baton Synthesizer ([MIN/REQ]) ]---------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned DAG Baton Release ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * @brief Synthesize the 16B sub-orchestrator Proof Sheet once (`1x`) across all four sections.
 * @param[in] mask Active or requested `uint16_t` leaf bitmask to witness for DAG coherence.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback equilibrium).
 * @return Zero-padding `omnicode_sub_orch_proof_sheet_t` with `earned_baton = 0x10000 | mask`
 *   iff `validity > 0` and `t4_verdict >= OMNI_SO_AWAIT`. Routes faults to `0x0F12`/`0x0F13`/`14`.
 */                                                                                                                  // | || [A.5.1] DOC_PS  ||
OMNI_MAYBE_UNUSED OMNI_NODISCARD static inline omnicode_sub_orch_proof_sheet_t                                       // | || [A.5.1] RET_PS  ||
omni_sub_orch_proof_sheet(uint16_t mask, const omnicode_sub_orch_cfg_t *cfg) OMNI_NOEXCEPT {                         // | || [A.5.1] FN_PS   ||
  const int8_t s1 = (int8_t)OMNI_SO_PROCEED;                                                                         // | || [A.5.1] PS_S1   ||
  const int8_t s2 = (int8_t)omni_sub_orch_self_audit();                                                              // | || [A.5.1] PS_S2   ||
  const int8_t s3 = (int8_t)omni_sub_orch_triad_gate(mask, cfg);                                                     // | || [A.5.1] PS_S3   ||
  const int8_t s4 = (int8_t)omni_sub_orch_edge_probe();                                                              // | || [A.5.1] PS_S4   ||
  const bool valid_ok = (s1 > 0) && (s2 > 0) && (s4 > 0);                                                            // | || [A.5.1] PS_VOK  ||
  int8_t t4 = s1;                                                                                                    // | || [A.5.1] PS_T4A  ||
  uint16_t cmask = (uint16_t)OMNI_U_CONST(0);                                                                        // | || [A.5.1] PS_MSK  ||
  omnicode_sub_orch_proof_sheet_t out;                                                                               // | || [A.5.1] PS_OUT  ||
  if (s2 < t4) { t4 = s2; }                                                                                          // | || [A.5.1] PS_M2   ||
  if (s3 < t4) { t4 = s3; }                                                                                          // | || [A.5.1] PS_M3   ||
  if (s4 < t4) { t4 = s4; }                                                                                          // | || [A.5.1] PS_M4   ||
  if (s1 > 0) { cmask = (uint16_t)(cmask | (uint16_t)OMNI_U_CONST(0x0001)); }                                        // | || [A.5.1] PS_B1   ||
  if (s2 > 0) { cmask = (uint16_t)(cmask | (uint16_t)OMNI_U_CONST(0x0002)); }                                        // | || [A.5.1] PS_B2   ||
  if (s3 >= (int8_t)OMNI_SO_AWAIT) { cmask = (uint16_t)(cmask | (uint16_t)OMNI_U_CONST(0x0004)); }                   // | || [A.5.1] PS_B3   ||
  if (s4 > 0) { cmask = (uint16_t)(cmask | (uint16_t)OMNI_U_CONST(0x0008)); }                                        // | || [A.5.1] PS_B4   ||
  out.sec1_verify = s1;                                                                                              // | || [A.5.1] OUT_S1  ||
  out.sec2_validate = s2;                                                                                            // | || [A.5.1] OUT_S2  ||
  out.sec3_triad = s3;                                                                                               // | || [A.5.1] OUT_S3  ||
  out.sec4_emerge = s4;                                                                                              // | || [A.5.1] OUT_S4  ||
  out.validity = valid_ok                                                                                            // | || [A.5.1] OUT_VL1 ||
      ? (int8_t)OMNI_SO_PROCEED                                                                                      // | || [A.5.1] OUT_VL2 ||
      : ((t4 <= (int8_t)OMNI_SO_HALT) ? (int8_t)OMNI_SO_HALT : (int8_t)OMNI_SO_ROLLBACK);                            // | || [A.5.1] OUT_VL3 ||
  out.soundness = (valid_ok && (s3 > 0))                                                                             // | || [A.5.1] OUT_SD1 ||
      ? (int8_t)OMNI_SO_PROCEED                                                                                      // | || [A.5.1] OUT_SD2 ||
      : ((valid_ok && (s3 == (int8_t)OMNI_SO_AWAIT))                                                                 // | || [A.5.1] OUT_SD3 ||
          ? (int8_t)OMNI_SO_AWAIT : (int8_t)OMNI_SO_ROLLBACK);                                                       // | || [A.5.1] OUT_SD4 ||
  out.t4_verdict = t4;                                                                                               // | || [A.5.1] OUT_T4  ||
  out.criteria_mask = cmask;                                                                                         // | || [A.5.1] OUT_MK  ||
  out.escalation_code = (valid_ok && (t4 >= (int8_t)OMNI_SO_AWAIT))                                                  // | || [A.5.1] OUT_ES1 ||
      ? (uint16_t)OMNI_SUB_ORCH_ERR_OK                                                                               // | || [A.5.1] OUT_ES2 ||
      : ((t4 <= (int8_t)OMNI_SO_HALT) ? (uint16_t)OMNI_SUB_ORCH_ERR_TRIPWIRE                                         // | || [A.5.1] OUT_ES3 ||
          : (omni_sub_orch_mask_coherent(mask) ? (uint16_t)OMNI_SUB_ORCH_ERR_CORRIDOR                                // | || [A.5.1] OUT_ES4 ||
              : (uint16_t)OMNI_SUB_ORCH_ERR_DAG_MASK));                                                              // | || [A.5.1] OUT_ES5 ||
  out.earned_baton = (valid_ok && (t4 >= (int8_t)OMNI_SO_AWAIT))                                                     // | || [A.5.1] OUT_BT1 ||
      ? ((uint32_t)OMNI_U_CONST(0x00010000) | (uint32_t)mask) : (uint32_t)OMNI_U_CONST(0);                           // | || [A.5.1] OUT_BT2 ||
  out.reserved = (uint8_t)OMNI_U_CONST(0);                                                                           // | || [A.5.1] OUT_PAD ||
  return out;                                                                                                      // ==| || [A.5.1] OUT_RET ||
}                                                                                                                    // | || [A.5.1] END_PS  ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_AUDIT_H */                                                                      // ==| || [A.5] AUD_CL    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every leaf bit fits cleanly, rejects broken dependency order on the stack,    : || [A.6] HUMAN     ||
// ||   :   and maps any fault straight to its repair target before Block 5 issues a Flight Card.                       : || [A.6] HUMAN+    ||
// ||   : For Intermediate Developers: Wraps Block 4 in AUDIT_H so re-entrant #include passes never re-emit assertions  : || [A.6] INTERMED  ||
// ||   :   while pairing 9 static pins, Rank-0 DAR_MAP & executable A.5 `omni_sub_orch_proof_sheet` (16B POD, 1x).     : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Class B split-guard DAR airlock pinning 9 static asserts, 1 tripwire,   : || [A.6] ENGINE    ||
// ||   :   uint16_t DAG closure, 4-state provenance triad & executable 16B Proof Sheet (`+1:STANDARD`).                : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_audit.sub_orchestrator | archetype=c_sub_orchestrator_qa | verify=static_asserts      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=self_audit | domain=prelude | subsystems=3 | t4_conditions=true | static_asserts=10 : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ self_audit=true | signal_triad=true | t4_tripwires=true | four_sections=true                 : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ audience=tri | schema_tier=template_schema | subsections=6 | groups=6                        : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
