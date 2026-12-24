// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C++17..23 TU 4x4 DAR Bench| [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & C++ TU 4x4 Bench (class=cpp_audit.unit | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-+ || [A.0] QA_INDEX  ||
// || | - [class]  cpp_audit.unit : Native C++17..C++23 TU DAR bench (-fno-exceptions -fno-rtti, anon-namespace).       | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 4 static_assert pins locking 16B UnitState, .hpp rev & .rodata.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : constexpr clamp self-audit (build-proven) + step_batch faults.    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    [STD]     Live Triad  : static_assert tripwire & 2-param unit_triad_gate over .hpp/.cpp.  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   [STD]     1-Layer Up  : unit_edge_probe (0->kAwait, MIN/MAX), T4_COND & kErr* DAR_MAP.    | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED -> B5.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest @audit_contract (`AUDIT->CLOSING`).| || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (TU State Layout & Paired .hpp Lock) | Z=0 ALWAYS_PASS ]--------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 4 native static_assert pins on UnitState traits, 16B ABI, .hpp rev parity & .rodata state.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies TU-owned layout and fallback validity at compile time without duplicating .hpp checks.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 runs <type_traits> and constexpr unit_state_valid(kUnitFallbackState) inside anon namespace.  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Four Compile-Time TU Layout, Paired-Header Lock & .rodata Calipers ([MIN/REQ]) ]------------------- | || [A.1.1] PINS    ||
// || | - - [ Group A.1.1.a: Standard-Layout UnitState & Paired Revision Assertions ] - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
namespace {                                                                                                          // | || [A.1.1] ANON_OP ||
static_assert(                                                                                                       // | || [A.1.1] POD_OPN ||
    std::is_standard_layout_v<UnitState> && std::is_trivially_copyable_v<UnitState>,                                 // | || [A.1.1] POD_TRT ||
    "UnitState must remain standard-layout and trivially copyable"                                                   // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
static_assert(                                                                                                       // | || [A.1.1] SZ_OPN  ||
    (sizeof(UnitState) == 16U) && (alignof(UnitState) == 4U),                                                        // | || [A.1.1] SZ_EQ   ||
    "UnitState ABI layout must remain exactly 16 bytes with 4-byte alignment"                                        // | || [A.1.1] SZ_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SZ_PIN  ||
static_assert(                                                                                                       // | || [A.1.1] REV_OPN ||
    kUnitRevPin == kInterfaceRev,                                                                                    // | || [A.1.1] REV_EQ  ||
    "Paired .hpp and .cpp interface revisions must match (Rev 5)"                                                    // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
static_assert(                                                                                                       // | || [A.1.1] ROD_OPN ||
    unit_state_valid(kUnitFallbackState),                                                                            // | || [A.1.1] ROD_CHK ||
    "TU .rodata kUnitFallbackState must satisfy unit_state_valid at compile time"                                    // | || [A.1.1] ROD_MSG ||
);                                                                                                                 // ==| || [A.1.1] ROD_PIN ||
} /* anonymous namespace */                                                                                          // | || [A.1.1] ANON_CL ||
// || | T4_COND: +1:PROCEED (4 static pins pass) | 0:AWAIT (fallback .rodata) | -1:ROLLBACK (ABI skew) | NULL:HALT      | || [A.1] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Constexpr Clamp & Paired Seam Self-Audit) | Z=0 NEVER_FAIL ]--------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves internal clamp_unit_batch at compile time and audits out-of-line step_batch fault paths.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Anonymous-namespace helpers keep ELF linkage private while testing nominal & hostile inputs safely. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 locks unit_clamp_self_audit via static_assert and runs unit_self_audit over paired .hpp/TU.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Compile-Time Clamp Self-Audit & Paired Out-of-Line TU Self-Audit ([MIN/REQ]) ]--------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: Constexpr Clamp Proof & Paired TU Adversarial Faults ] - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
namespace {                                                                                                          // | || [A.2.1] ANON_OP ||
/** @brief Prove internal clamp_unit_batch nominal & fault paths at compile time. @return Status. */                 // | || [A.2.1] DOC_CSA ||
[[nodiscard]] constexpr Status unit_clamp_self_audit() noexcept {                                                    // | || [A.2.1] FN_CSA  ||
  const UnitState bad_st{0U, OMNI_CPP_UNIT_IDEAL_BATCH, OMNI_CPP_UNIT_RETRY_CAP, 0U};                                // | || [A.2.1] BAD_ST  ||
  std::uint32_t out = 0U;                                                                                            // | || [A.2.1] OUT_VAR ||
  const bool nom_ok = (clamp_unit_batch(OMNI_CPP_UNIT_IDEAL_BATCH, kUnitFallbackState, out)                        // ==| || [A.2.1] NOM_RUN ||
      == Status::kProceed) && (out == OMNI_CPP_UNIT_IDEAL_BATCH);                                                    // | || [A.2.1] NOM_CHK ||
  const bool fl_over = (clamp_unit_batch(OMNI_CPP_UNIT_MAX_BATCH + 1U, kUnitFallbackState, out)                      // | || [A.2.1] FL_OVR1 ||
      == Status::kRollback);                                                                                         // | || [A.2.1] FL_OVR2 ||
  const bool fl_st = (clamp_unit_batch(OMNI_CPP_UNIT_MIN_BATCH, bad_st, out) == Status::kRollback);                  // | || [A.2.1] FL_ST   ||
  return (nom_ok && fl_over && fl_st) ? Status::kProceed : Status::kRollback;                                        // | || [A.2.1] CSA_RET ||
}                                                                                                                    // | || [A.2.1] END_CSA ||
static_assert(unit_clamp_self_audit() == Status::kProceed, "TU clamp self-audit must pass");                       // ==| || [A.2.1] CSA_PIN ||
/** @brief Run TU self-audit across paired .hpp and exported step_batch. @return Status. */                          // | || [A.2.1] DOC_USA ||
[[nodiscard]] Status unit_self_audit() noexcept {                                                                    // | || [A.2.1] FN_USA  ||
  const Config good_cfg{kInterfaceRev, kIdealCap};                                                                   // | || [A.2.1] GD_CFG  ||
  const Config bad_cfg{0U, kIdealCap};                                                                               // | || [A.2.1] BD_CFG  ||
  std::uint32_t out = 0U;                                                                                            // | || [A.2.1] OUT_U   ||
  const bool hdr_ok = (::omnicode::template_mod::self_audit() == Status::kProceed);                                  // | || [A.2.1] HDR_OK  ||
  const bool clm_ok = (unit_clamp_self_audit() == Status::kProceed);                                                 // | || [A.2.1] CLM_OK  ||
  const bool nom_ok = (step_batch(good_cfg, OMNI_CPP_UNIT_IDEAL_BATCH, out) == Status::kProceed)                   // ==| || [A.2.1] STP_NOM ||
      && (out == OMNI_CPP_UNIT_IDEAL_BATCH);                                                                         // | || [A.2.1] STP_EQ  ||
  const bool fl_cfg = (step_batch(bad_cfg, OMNI_CPP_UNIT_MIN_BATCH, out) == Status::kRollback);                      // | || [A.2.1] FL_CFG  ||
  const bool fl_ovr =                                                                                                // | || [A.2.1] FL_OV1  ||
      (step_batch(good_cfg, OMNI_CPP_UNIT_MAX_BATCH + 1U, out) == Status::kRollback);                                // | || [A.2.1] FL_OV2  ||
  return (hdr_ok && clm_ok && nom_ok && fl_cfg && fl_ovr) ? Status::kProceed : Status::kRollback;                    // | || [A.2.1] USA_RET ||
}                                                                                                                    // | || [A.2.1] END_USA ||
} /* anonymous namespace */                                                                                          // | || [A.2.1] ANON_CL ||
// || | T4_COND: +1:PROCEED (unit_self_audit ok) | 0:AWAIT (fallback) | -1:ROLLBACK (fault leak) | NULL:HALT (corrupt)  | || [A.2] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & TU Signal Triad | AUDIT --> CLOSING ]-----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks TU static_assert tripwire and gates live .hpp <-> .cpp step_batch via Catch/Throw/Tripwire.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms paired header validation and TU batch clamping converge under typed T4 Status semantics.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 enforces Tripwire (kHalt) -> Throw (kRollback) -> Catch (kProceed/kAwait) cleanly.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: TU Compile-Time Tripwire & Two-Parameter Live Signal Triad Interlock ([STD]) ]--------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: TU Corridor Tripwire & Catch/Throw/Tripwire Interlock ] - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
namespace {                                                                                                          // | || [A.3.1] ANON_OP ||
static_assert(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CPP_UNIT_MIN_BATCH >= OMNI_CPP_UNIT_BATCH_ABS_MIN)                                                         // | || [A.3.1] WIRE_2A ||
        && (OMNI_CPP_UNIT_MAX_BATCH <= OMNI_CPP_UNIT_BATCH_ABS_MAX),                                                 // | || [A.3.1] WIRE_2B ||
    "Tripwire: TU batch corridor must remain inside absolute zero-heap walls"                                        // | || [A.3.1] WIRE_3  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_4  ||
/**
 * @brief Run live TU Catch/Throw/Tripwire gate across paired header config and batch request.
 * @param[in] cfg Caller-validated configuration record reference from paired .hpp contract.
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata fallback rung).
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
[[nodiscard]] Status unit_triad_gate(const Config& cfg, std::uint32_t requested_items) noexcept {                    // | || [A.3.1] FN_TG   ||
  if (unit_self_audit() != Status::kProceed) {                                                                       // | || [A.3.1] WIRE_GT ||
    return Status::kHalt;                                                                                            // | || [A.3.1] HLT_RET ||
  }                                                                                                                  // | || [A.3.1] WIRE_EN ||
  std::uint32_t clamped = 0U;                                                                                        // | || [A.3.1] CLM_VAR ||
  const Status st = step_batch(cfg, requested_items, clamped);                                                       // | || [A.3.1] STP_RUN ||
  if ((st == Status::kRollback) || (st == Status::kHalt)                                                             // | || [A.3.1] THW_STP ||
      || (clamped < OMNI_CPP_UNIT_MIN_BATCH) || (clamped > OMNI_CPP_UNIT_MAX_BATCH)) {                               // | || [A.3.1] THW_BND ||
    return Status::kRollback;                                                                                        // | || [A.3.1] RLB_RET ||
  }                                                                                                                  // | || [A.3.1] THW_EN  ||
  return (st == Status::kProceed) ? Status::kProceed : Status::kAwait;                                             // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
} /* anonymous namespace */                                                                                          // | || [A.3.1] ANON_CL ||
// || | T4_COND: +1:PROCEED (explicit batch) | 0:AWAIT (0-item fallback) | -1:ROLLBACK (throw) | NULL:HALT (wire -2)    | || [A.3] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Paired Seam, Edge Probe & DAR_MAP | Z=0 EMERGENCE ]--------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes 0->kAwait fallback, MIN/MAX/MAX+1 batch edges, triad convergence & publishes kErr* DAR_MAP.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guards the 0-item fallback vs MAX+1 rollback boundary explicitly so TU callers never mis-clamp.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 defines [[maybe_unused]] anon-namespace edge_probe; A.4.2 maps A.1..A.4 faults + kErr* pins.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: TU Batch Boundary & Paired Seam Emergence Edge Probe ([STD]) ]------------------------------------- | || [A.4.1] EDGE    ||
// || | - - [ Group A.4.1.a: 0->kAwait Fallback, MIN/MAX Sweep & Triad Convergence ] - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
namespace {                                                                                                          // | || [A.4.1] ANON_OP ||
/** @brief Probe TU 0->kAwait, MIN, MAX, MAX+1 boundaries and triad convergence. @return Status. */                  // | || [A.4.1] DOC_EDG ||
[[maybe_unused]] [[nodiscard]] Status unit_edge_probe() noexcept {                                                   // | || [A.4.1] FN_EDG  ||
  const Config cfg{kInterfaceRev, kIdealCap};                                                                        // | || [A.4.1] CFG_VAR ||
  std::uint32_t out_fb = 0U;                                                                                         // | || [A.4.1] OUT_FB  ||
  std::uint32_t out_mn = 0U;                                                                                         // | || [A.4.1] OUT_MN  ||
  std::uint32_t out_mx = 0U;                                                                                         // | || [A.4.1] OUT_MX  ||
  const bool fb_ok = (step_batch(cfg, 0U, out_fb) == Status::kAwait)                                                 // | || [A.4.1] FB_CHK1 ||
      && (out_fb == OMNI_CPP_UNIT_IDEAL_BATCH);                                                                      // | || [A.4.1] FB_CHK2 ||
  const bool mn_ok = (step_batch(cfg, OMNI_CPP_UNIT_MIN_BATCH, out_mn) == Status::kProceed)                          // | || [A.4.1] MN_CHK1 ||
      && (out_mn == OMNI_CPP_UNIT_MIN_BATCH);                                                                        // | || [A.4.1] MN_CHK2 ||
  const bool mx_ok = (step_batch(cfg, OMNI_CPP_UNIT_MAX_BATCH, out_mx) == Status::kProceed)                          // | || [A.4.1] MX_CHK1 ||
      && (out_mx == OMNI_CPP_UNIT_MAX_BATCH);                                                                        // | || [A.4.1] MX_CHK2 ||
  const bool tr_ok = (unit_triad_gate(cfg, OMNI_CPP_UNIT_MIN_BATCH) == Status::kProceed)                             // | || [A.4.1] TR_POS  ||
      && (unit_triad_gate(cfg, 0U) == Status::kAwait)                                                                // | || [A.4.1] TR_ZERO ||
      && (unit_triad_gate(cfg, OMNI_CPP_UNIT_MAX_BATCH + 1U) == Status::kRollback);                                  // | || [A.4.1] TR_NEG  ||
  return (fb_ok && mn_ok && mx_ok && tr_ok) ? Status::kProceed : Status::kRollback;                                // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
} /* anonymous namespace */                                                                                          // | || [A.4.1] ANON_CL ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | Rank-0 kErr* Pins) ([STD]) ]------------------------------- | || [A.4.2] DAR_MAP ||
// || | - - [ Group A.4.2.a: O(1) Repair Targets & Rank-0 Error Codes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
// || | DAR_MAP 1: sec=A.1 | err=kErrRevMismatch | target=opening_block.cpp:O.3..4 | res=R20 | restore=sync TU walls    | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | err=kErrNullPtr     | target=body_block.cpp:B.1..2    | res=R10 | restore=guard clamp/ovr  | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | err=kErrCorridor    | target=body_block.cpp:step_btch | res=R15 | restore=align .hpp/.cpp  | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | err=kErrTripwire    | target=closing_block.cpp:C.1    | res=R5  | restore=reconcile 0-fb   | || [A.4.2] DAR_EMR ||
// || | T4_COND: +1:PROCEED (edges clear) | 0:AWAIT (0-item fb) | -1:ROLLBACK (DAR route) | NULL:HALT (tripwire lock)   | || [A.4] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Distills TU A.1..A.4 signals into explicit VALIDITY, SOUNDNESS, ESCALATIONS & T4_VERDICT posture.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Valid-but-Unsound 0:AWAIT fallback runs cleanly distinct from Sound +1:PROCEED execution.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Gates Block 5 TU closing/main() behind static_asserts, unit_self_audit, triad_gate & edge_probe.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Summary ([MIN/REQ]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts & T4 Release Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves this C++ file's private read-only settings at compile time and verifies its     : || [A.6] HUMAN     ||
// ||   :   exported batch function matches its paired header before Block 5 runs anything downstream.                  : || [A.6] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs 6 static_assert proofs, per-room T4_COND A.1..A.4, and Rank-0 kErr* DAR    : || [A.6] INTERMED  ||
// ||   :   coordinates inside anonymous-namespace TU isolation matching the paired `.hpp` header contract.             : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure ISO C++17..C++23 TU DAR bench (-fno-exceptions -fno-rtti) with     : || [A.6] ENGINE    ||
// ||   :   anon-namespace linkage, 6 static_asserts (traits + constexpr clamp proof), paired step_batch & Proof Sheet. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=cpp_audit.unit | archetype=cpp_unit_qa | verify=static_asserts | validate=self_audit    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ domain=prelude | subsystems=3 | t4_conditions=true | static_asserts=6 | self_audit=true      : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | four_sections=true | live_assertions=true            : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ proof_sheet=true | dar_table=true | bounds_checked=true | dar_cell=true | zero_heap=true     : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=template_schema             : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=6 | groups=6                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
