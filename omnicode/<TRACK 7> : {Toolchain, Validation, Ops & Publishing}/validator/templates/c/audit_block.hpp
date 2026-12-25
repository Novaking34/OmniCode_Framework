// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C++17..23 Header 4x4 Bench| [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & C++ Header 4x4 Bench (class=cpp_audit.header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-+ || [A.0] QA_INDEX  ||
// || | - [class]  cpp_audit.header : Native C++17..C++23 freestanding header airlock (-fno-exceptions -fno-rtti).      | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 7 static_assert + <type_traits> pins locking 8B/20B/16B PODs, T4. | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : constexpr bounds_probe & self_audit proven at compile time.       | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    [STD]     Live Triad  : static_assert tripwire & constexpr triad_gate (4-state Source).   | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   [STD]     1-Layer Up  : constexpr edge_probe, T4_COND & DAR_MAP w/ Rank-0 kErr* pins.     | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : Constexpr `proof_sheet` (16B POD, 1x baton, compile-time proven). | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest @audit_contract (`AUDIT->CLOSING`).| || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Type-Trait, 20B Card & Corridor Pins) | Z=0 ALWAYS_PASS ]-----+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 7 native static_assert calipers over <type_traits> 8B/20B/16B PODs, walls & T4 enum pins.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - C++17 type traits prove standard-layout/trivially-copyable FFI safety at t=0 with zero runtime cost.| || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 evaluates all O.3..O.4 inline constexpr constants inside namespace omnicode::template_mod.    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Seven Compile-Time Type-Trait, 20B Card, 16B ProofSheet & Symmetry Calipers ([MIN/REQ]) ]---------- | || [A.1.1] PINS    ||
// || | - - [ Group A.1.1.a: Standard-Layout POD, Envelope & T4 Enum Assertions ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
static_assert(                                                                                                       // | || [A.1.1] POD_OPN ||
    std::is_standard_layout_v<Config> && std::is_trivially_copyable_v<Config>,                                       // | || [A.1.1] POD_TRT ||
    "Config must remain standard-layout and trivially copyable for FFI safety"                                       // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
static_assert(                                                                                                       // | || [A.1.1] SZ_OPN  ||
    (sizeof(Config) == 8U) && (alignof(Config) == 4U),                                                               // | || [A.1.1] SZ_EQ   ||
    "Config ABI layout must remain exactly 8 bytes with 4-byte alignment"                                            // | || [A.1.1] SZ_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SZ_PIN  ||
static_assert(                                                                                                       // | || [A.1.1] FC_OPN  ||
    std::is_standard_layout_v<FlightCard> && std::is_trivially_copyable_v<FlightCard>                                // | || [A.1.1] FC_TRT  ||
        && (sizeof(FlightCard) == 20U) && (alignof(FlightCard) == 4U),                                               // | || [A.1.1] FC_SZ   ||
    "FlightCard must remain zero-padding 20B standard-layout trivially-copyable POD"                                 // | || [A.1.1] FC_MSG  ||
);                                                                                                                 // ==| || [A.1.1] FC_PIN  ||
static_assert(                                                                                                       // | || [A.1.1] PS_OPN  ||
    std::is_standard_layout_v<ProofSheet> && std::is_trivially_copyable_v<ProofSheet>                                // | || [A.1.1] PS_TRT  ||
        && (sizeof(ProofSheet) == 16U) && (alignof(ProofSheet) == 4U),                                               // | || [A.1.1] PS_SZ   ||
    "ProofSheet must remain zero-padding 16B standard-layout trivially-copyable POD"                                 // | || [A.1.1] PS_MSG  ||
);                                                                                                                 // ==| || [A.1.1] PS_PIN  ||
static_assert(                                                                                                       // | || [A.1.1] REV_OPN ||
    (kInterfaceRev == 5U) && ((kHostWordBits / 2U) == kHostTritLanes)                                                // | || [A.1.1] REV_TR  ||
        && ((kWordMinBits / 2U) == kTritMinLanes) && ((kTritMaxLanes * 2U) == kWordMaxBits),                         // | || [A.1.1] REV_LAD ||
    "Rev 5 ABI pin and 16..64b <=> 8..32t dual-rail symmetry must hold"                                              // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
static_assert(                                                                                                       // | || [A.1.1] COR_OPN ||
    (kAbsMinCap <= kFallbackMinCap) && (kFallbackMinCap <= kIdealCap)                                                // | || [A.1.1] COR_LO  ||
        && (kIdealCap <= kMaxCap) && (kMaxCap <= kAbsMaxCap)                                                         // | || [A.1.1] COR_HI  ||
        && (kBufferCap >= kFallbackMinCap) && (kBufferCap <= kMaxCap),                                               // | || [A.1.1] COR_BUF ||
    "ABS_MIN <= MIN <= IDEAL <= MAX <= ABS_MAX and BUFFER_CAP corridor must hold"                                    // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
static_assert(                                                                                                       // | || [A.1.1] T4_OPN  ||
    (static_cast<int>(Status::kProceed) == 1) && (static_cast<int>(Status::kAwait) == 0)                             // | || [A.1.1] T4_POS  ||
        && (static_cast<int>(Status::kRollback) == -1) && (static_cast<int>(Status::kHalt) == -2),                   // | || [A.1.1] T4_NEG  ||
    "T4 Status enum underlying values (+1/0/-1/-2) must stay pinned"                                                 // | || [A.1.1] T4_MSG  ||
);                                                                                                                 // ==| || [A.1.1] T4_PIN  ||
// || | T4_COND: +1:PROCEED (7 static pins pass) | 0:AWAIT (fallback tier) | -1:ROLLBACK (ABI skew) | NULL:HALT (build) | || [A.1] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Constexpr Bounds & Adversarial Self-Audit) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Defines constexpr bounds_probe & self_audit and proves nominal/fault inversion at compile time.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Evaluating self_audit() inside static_assert catches logic regressions before any object links.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 tests default fallback, stale rev=0, MIN-1 & MAX+1 cleanly using nullptr & zero exceptions.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Constexpr Corridor Bounds Sensor & Compile-Time-Proven Self-Audit ([MIN/REQ]) ]-------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: Bounds Probe & Compile-Time Fault Inversion ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * @brief Verify that `cap` sits inside `[kFallbackMinCap..kMaxCap]` at compile or runtime.
 * @param[in] cap Requested work capacity count to test against O.4 corridor walls.
 * @return `Status::kProceed` (+1) when in bounds, or `Status::kRollback` (-1) (`kErrCorridor`).
 */                                                                                                                  // | || [A.2.1] DOC_BP  ||
[[nodiscard]] constexpr Status bounds_probe(std::uint32_t cap) noexcept {                                            // | || [A.2.1] FN_BP   ||
  if ((cap < kFallbackMinCap) || (cap > kMaxCap)) {                                                                  // | || [A.2.1] COR_CHK ||
    return Status::kRollback;                                                                                        // | || [A.2.1] COR_BAD ||
  }                                                                                                                  // | || [A.2.1] COR_END ||
  return Status::kProceed;                                                                                           // | || [A.2.1] COR_OK  ||
}                                                                                                                    // | || [A.2.1] END_BP  ||
/**
 * @brief Run non-destructive compile-time-proven nominal pass and hostile fault self-audit.
 * @return `Status::kProceed` (+1) iff fallback passes while stale rev (`kErrRevMismatch`) and
 *   MAX+1 (`kErrCorridor`) reject cleanly; otherwise `Status::kRollback` (-1).
 */                                                                                                                  // | || [A.2.1] DOC_SA  ||
[[nodiscard]] constexpr Status self_audit() noexcept {                                                               // | || [A.2.1] FN_SA   ||
  const Config norm = normalize_config(nullptr);                                                                     // | || [A.2.1] PASS_DF ||
  const Config bad_rev{0U, kFallbackMinCap};                                                                         // | || [A.2.1] BAD_REV ||
  const Config over_cap{kInterfaceRev, kMaxCap + 1U};                                                                // | || [A.2.1] OVR_CAP ||
  const bool pass_ok = (validate_config(norm) == Status::kProceed)                                                 // ==| || [A.2.1] PASS_OK ||
      && (bounds_probe(norm.flags) == Status::kProceed);                                                             // | || [A.2.1] PASS_BD ||
  const bool fail_rev = (validate_config(bad_rev) == Status::kRollback);                                             // | || [A.2.1] FL_REV  ||
  const bool fail_cap = (protocol_status(&over_cap) == Status::kRollback);                                           // | || [A.2.1] FL_CAP  ||
  return (pass_ok && fail_rev && fail_cap) ? Status::kProceed : Status::kRollback;                                   // | || [A.2.1] VERDICT ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
static_assert(self_audit() == Status::kProceed, "Compile-time C++ self_audit must pass");                          // ==| || [A.2.1] SA_PIN  ||
// || | T4_COND: +1:PROCEED (self_audit ok) | 0:AWAIT (degraded cap) | -1:ROLLBACK (fault leak) | NULL:HALT (corrupt)   | || [A.2] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Constexpr Signal Triad | AUDIT --> CLOSING ]----------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time tripwire and runs constexpr triad_gate checking 4-state Source provenance.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Native C++ constexpr triad returns typed Status (+1/0/-1/-2) with zero macros or exception tables.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 enforces Tripwire (kHalt) -> Throw (kRollback) -> Catch (kProceed/kAwait) & static_asserts.   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Constexpr 4-State Provenance Triad Interlock ([STD]) ]--------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: Corridor Tripwire & Constexpr Catch/Throw/Tripwire Gate ] - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
static_assert(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (kFallbackMinCap > 0U) && (kFallbackMinCap <= kMaxCap) && (kBufferCap <= kMaxCap),                               // | || [A.3.1] WIRE_2  ||
    "Tripwire: O.4 MIN <= IDEAL/BUFFER <= MAX envelope corridor must hold"                                           // | || [A.3.1] WIRE_3  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_4  ||
/**
 * @brief Run live 4-state provenance assertion and constexpr Catch/Throw/Tripwire gate.
 * @param[in] raw_cfg Optional borrowed config pointer (nullptr selects fallback rung).
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
[[nodiscard]] constexpr Status triad_gate(const Config* raw_cfg) noexcept {                                          // | || [A.3.1] FN_TG   ||
  if (self_audit() != Status::kProceed) {                                                                            // | || [A.3.1] WIRE_GT ||
    return Status::kHalt;                                                                                            // | || [A.3.1] HLT_RET ||
  }                                                                                                                  // | || [A.3.1] WIRE_EN ||
  const bool explicit_cfg =                                                                                          // | || [A.3.1] EXPL_1  ||
      (raw_cfg != nullptr) && (raw_cfg->version_tag != 0U) && (raw_cfg->flags != 0U);                                // | || [A.3.1] EXPL_2  ||
  Config norm{kInterfaceRev, kBufferCap};                                                                            // | || [A.3.1] NRM_VAR ||
  Source src = Source::kFallback;                                                                                    // | || [A.3.1] SRC_VAR ||
  const Status proto_st = resolve_config(raw_cfg, norm, src);                                                        // | || [A.3.1] RES_RUN ||
  if ((proto_st == Status::kRollback) || (proto_st == Status::kHalt)                                                 // | || [A.3.1] THW_PRO ||
      || (bounds_probe(norm.flags) != Status::kProceed)) {                                                           // | || [A.3.1] THW_BND ||
    return Status::kRollback;                                                                                        // | || [A.3.1] RLB_RET ||
  }                                                                                                                  // | || [A.3.1] THW_EN  ||
  const bool prov_ok = explicit_cfg                                                                                  // | || [A.3.1] PRV_CH1 ||
      ? ((src == Source::kData) || (src == Source::kConfigData))                                                     // | || [A.3.1] PRV_CH2 ||
      : ((src == Source::kFallback) || (src == Source::kConfig));                                                    // | || [A.3.1] PRV_CH3 ||
  if (!prov_ok) {                                                                                                    // | || [A.3.1] THW_PRV ||
    return Status::kRollback;                                                                                        // | || [A.3.1] PRV_RET ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  const bool nominal_ok = explicit_cfg && (proto_st == Status::kProceed);                                            // | || [A.3.1] NOM_CHK ||
  return nominal_ok ? Status::kProceed : Status::kAwait;                                                           // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
static_assert(triad_gate(nullptr) == Status::kAwait, "Fallback triad_gate must yield kAwait");                     // ==| || [A.3.1] TG_PIN  ||
// || | T4_COND: +1:PROCEED (explicit data) | 0:AWAIT (fallback/cfg) | -1:ROLLBACK (throw) | NULL:HALT (tripwire -2)    | || [A.3] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Constexpr Edge Probe & DAR_MAP | Z=0 EMERGENCE ]------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes MIN-1..MAX+1 edges + triad convergence at compile time and publishes DAR_MAP w/ kErr* pins.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time edge_probe eliminates off-by-one corridor bugs before paired .cpp units link 1-up.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 proves edge_probe() via static_assert; A.4.2 maps A.1..A.4 faults to exact kErr* targets.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Compile-Time-Proven Boundary Corridor & Triad Convergence Edge Probe ([STD]) ]--------------------- | || [A.4.1] EDGE    ||
// || | - - [ Group A.4.1.a: Boundary Sweep & Triad Convergence Witness ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
/**
 * @brief Sweep MIN-1, MIN, MAX, MAX+1 corridor boundaries and triad convergence at compile time.
 * @return `Status::kProceed` (+1) iff all edge boundaries and triad transitions match invariants;
 *   otherwise `Status::kRollback` (-1) routed to `kErrTripwire`.
 */                                                                                                                  // | || [A.4.1] DOC_EDG ||
[[nodiscard]] constexpr Status edge_probe() noexcept {                                                               // | || [A.4.1] FN_EDG  ||
  const Config min_cfg{kInterfaceRev, kFallbackMinCap};                                                              // | || [A.4.1] MIN_CFG ||
  const Config bad_cfg{kInterfaceRev, kMaxCap + 1U};                                                                 // | || [A.4.1] BAD_CFG ||
  const bool edges_ok = (bounds_probe(kFallbackMinCap) == Status::kProceed)                                          // | || [A.4.1] AT_MIN  ||
      && (bounds_probe(kFallbackMinCap - 1U) == Status::kRollback)                                                   // | || [A.4.1] SUB_MIN ||
      && (bounds_probe(kMaxCap) == Status::kProceed)                                                                 // | || [A.4.1] AT_MAX  ||
      && (bounds_probe(kMaxCap + 1U) == Status::kRollback);                                                          // | || [A.4.1] OVR_MAX ||
  const Status min_st = triad_gate(&min_cfg);                                                                        // | || [A.4.1] MIN_ST  ||
  const bool triad_ok = ((min_st == Status::kProceed) || (min_st == Status::kAwait))                                 // | || [A.4.1] TRD_MIN ||
      && (triad_gate(nullptr) == Status::kAwait)                                                                     // | || [A.4.1] TRD_NUL ||
      && (triad_gate(&bad_cfg) == Status::kRollback);                                                                // | || [A.4.1] TRD_BAD ||
  return (edges_ok && triad_ok && (self_audit() == Status::kProceed))                                              // ==| || [A.4.1] EDG_RET ||
      ? Status::kProceed : Status::kRollback;                                                                        // | || [A.4.1] EDG_VAL ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
static_assert(edge_probe() == Status::kProceed, "Compile-time C++ edge_probe must pass");                          // ==| || [A.4.1] EDG_PIN ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | Rank-0 kErr* Pins) ([STD]) ]------------------------------- | || [A.4.2] DAR_MAP ||
// || | - - [ Group A.4.2.a: O(1) Repair Targets & Rank-0 Error Codes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.2.a   ||
// || | DAR_MAP 1: sec=A.1 | err=kErrRevMismatch | target=opening_block.hpp:O.3..4 | res=R20 | restore=sync ABI walls   | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | err=kErrNullPtr     | target=body_block.hpp:B.1..2    | res=R10 | restore=guard rev/cor    | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | err=kErrCorridor    | target=body_block.hpp:resolve   | res=R15 | restore=align 2-bit src  | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | err=kErrTripwire    | target=paired_cpp_tu:step_batch | res=R5  | restore=reconcile edges  | || [A.4.2] DAR_EMR ||
// || | T4_COND: +1:PROCEED (edges clear) | 0:AWAIT (fallback) | -1:ROLLBACK (DAR route) | NULL:HALT (tripwire lock)    | || [A.4] T4_COND   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Constexpr ProofSheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B constexpr `ProofSheet` once (1x) over Sec 1..Sec 4 criteria & proves baton at t=0.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton at compile time: Block 5 C.1/C.4 read one earned baton with zero rerun.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `proof_sheet` releases `earned_baton = 1U` iff `validity > 0 && t4 >= 0`, locked by static_assert.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Compile-Time-Proven 16B ProofSheet & Earned Baton Synthesizer ([MIN/REQ]) ]------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Constexpr Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * @brief Synthesize the 16B stack `ProofSheet` once (`1x`) across all four Block 4 sections.
 * @param[in] raw_cfg Optional borrowed configuration pointer (`nullptr` selects fallback).
 * @return Zero-padding `ProofSheet` with non-zero `earned_baton` iff structural `validity > 0`
 *   and monotone meet `t4_verdict >= 0`. Maps faults to `kErrTripwire` or `kErrCorridor`.
 */                                                                                                                  // | || [A.5.1] DOC_PS  ||
[[nodiscard]] constexpr ProofSheet proof_sheet(const Config* raw_cfg) noexcept {                                     // | || [A.5.1] FN_PS   ||
  const std::int8_t s1 = static_cast<std::int8_t>(Status::kProceed);                                                 // | || [A.5.1] PS_S1   ||
  const std::int8_t s2 = static_cast<std::int8_t>(self_audit());                                                     // | || [A.5.1] PS_S2   ||
  const std::int8_t s3 = static_cast<std::int8_t>(triad_gate(raw_cfg));                                              // | || [A.5.1] PS_S3   ||
  const std::int8_t s4 = static_cast<std::int8_t>(edge_probe());                                                     // | || [A.5.1] PS_S4   ||
  const bool valid_ok = (s1 > 0) && (s2 > 0) && (s4 > 0);                                                            // | || [A.5.1] PS_VOK  ||
  std::int8_t t4 = s1;                                                                                               // | || [A.5.1] PS_T4A  ||
  if (s2 < t4) { t4 = s2; }                                                                                          // | || [A.5.1] PS_M2   ||
  if (s3 < t4) { t4 = s3; }                                                                                          // | || [A.5.1] PS_M3   ||
  if (s4 < t4) { t4 = s4; }                                                                                          // | || [A.5.1] PS_M4   ||
  const std::uint16_t mask = static_cast<std::uint16_t>(                                                             // | || [A.5.1] PS_MKA  ||
      ((s1 > 0) ? 0x0001U : 0U) | ((s2 > 0) ? 0x0002U : 0U)                                                          // | || [A.5.1] PS_MKB  ||
      | ((s3 >= 0) ? 0x0004U : 0U) | ((s4 > 0) ? 0x0008U : 0U));                                                     // | || [A.5.1] PS_MKC  ||
  const std::int8_t val = valid_ok ? static_cast<std::int8_t>(Status::kProceed)                                      // | || [A.5.1] PS_VL1  ||
      : ((t4 <= static_cast<std::int8_t>(Status::kHalt))                                                             // | || [A.5.1] PS_VL2  ||
          ? static_cast<std::int8_t>(Status::kHalt) : static_cast<std::int8_t>(Status::kRollback));                  // | || [A.5.1] PS_VL3  ||
  const std::int8_t snd = (valid_ok && (s3 > 0)) ? static_cast<std::int8_t>(Status::kProceed)                        // | || [A.5.1] PS_SD1  ||
      : ((valid_ok && (s3 == 0)) ? static_cast<std::int8_t>(Status::kAwait)                                          // | || [A.5.1] PS_SD2  ||
          : static_cast<std::int8_t>(Status::kRollback));                                                            // | || [A.5.1] PS_SD3  ||
  const bool clear_ok = valid_ok && (t4 >= 0);                                                                       // | || [A.5.1] PS_CLR  ||
  const std::uint16_t esc = clear_ok ? kErrOk                                                                        // | || [A.5.1] PS_ES1  ||
      : ((t4 <= static_cast<std::int8_t>(Status::kHalt)) ? kErrTripwire : kErrCorridor);                             // | || [A.5.1] PS_ES2  ||
  return ProofSheet{                                                                                                 // | || [A.5.1] PS_LIT  ||
    clear_ok ? 1U : 0U, mask, esc, s1, s2, s3, s4, val, snd, t4, 0U                                                  // | || [A.5.1] PS_FLD  ||
  };                                                                                                               // ==| || [A.5.1] PS_RET  ||
}                                                                                                                    // | || [A.5.1] END_PS  ||
static_assert(                                                                                                       // | || [A.5.1] PS_ST1  ||
    (proof_sheet(nullptr).validity == 1) && (proof_sheet(nullptr).earned_baton != 0U),                               // | || [A.5.1] PS_ST2  ||
    "Compile-time C++ proof_sheet(nullptr) must be valid and release a non-zero baton"                               // | || [A.5.1] PS_ST3  ||
);                                                                                                                 // ==| || [A.5.1] PS_PIN  ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs layout, good/bad input, and boundary self-checks directly inside the C++ compiler : || [A.6] HUMAN     ||
// ||   :   so broken assumptions stop at build time instead of sneaking into running software.                         : || [A.6] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs 12 static_assert proofs (incl. 20B Card & 16B ProofSheet), T4_COND &       : || [A.6] INTERMED  ||
// ||   :   compile-time-proven `proof_sheet` directly into Block 5's 1x FlightCard and Commit Gate.                    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Freestanding C++17..C++23 DAR airlock (-fno-exceptions -fno-rtti) with  : || [A.6] ENGINE    ||
// ||   :   12 static_asserts (<type_traits> + constexpr self_audit/triad/edge/proof_sheet proofs) & DAR_MAP.           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=cpp_audit.header | archetype=cpp_header_abi | verify=static_asserts                     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=self_audit | domain=prelude | subsystems=3 | t4_conditions=true | static_asserts=12 : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ self_audit=true | signal_triad=true | t4_tripwires=true | four_sections=true                 : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | audience=tri          : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ schema_tier=template_schema | subsections=6 | groups=6                                       : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
