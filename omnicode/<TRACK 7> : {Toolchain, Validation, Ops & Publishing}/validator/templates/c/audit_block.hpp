// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C++17..23 Header 4x4 Bench| [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & C++ Header 4x4 Bench (class=cpp_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-+ || [A.0] QA_INDEX  ||
// || | - [class]  cpp_header : Native C++17..C++23 freestanding header airlock (-fno-exceptions -fno-rtti).            | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 5 static_assert + <type_traits> pins locking layout, corridor & T4 enum.  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : constexpr bounds_probe & self_audit proven at compile time (+1 / -1).     | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: static_assert tripwire & constexpr triad_gate checking resolve_config.    | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : constexpr edge_probe (compile-time proven) & DAR_MAP fault pointers.      | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : VALIDITY=VALID | SOUNDNESS=SOUND | T4_VERDICT=+1:PROCEED before Block 5.  | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest @audit_contract (`AUDIT --> CLOSING`).             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Type-Trait & Corridor Calipers) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 5 native static_assert calipers over <type_traits> POD layout, corridor walls, host & T4 enum.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - C++17 type traits prove standard-layout/trivially-copyable FFI safety at t=0 with zero runtime cost.| || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 evaluates all O.3..O.4 inline constexpr constants inside namespace omnicode::template_mod.    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Compile-Time Type-Trait, Corridor Wall & Dual-Rail Symmetry Calipers ]------------------------ | || [A.1.1] PINS    ||
static_assert(                                                                                                       // | || [A.1.1] POD_OPN ||
    std::is_standard_layout_v<Config> && std::is_trivially_copyable_v<Config>,                                       // | || [A.1.1] POD_TRT ||
    "Config must remain standard-layout and trivially copyable for FFI safety"                                       // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
static_assert(                                                                                                       // | || [A.1.1] SZ_OPN  ||
    (sizeof(Config) == 8U) && (alignof(Config) == 4U),                                                               // | || [A.1.1] SZ_EQ   ||
    "Config ABI layout must remain exactly 8 bytes with 4-byte alignment"                                            // | || [A.1.1] SZ_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SZ_PIN  ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Constexpr Bounds & Adversarial Self-Audit) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Defines constexpr bounds_probe & self_audit and proves nominal/fault inversion at compile time.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Evaluating self_audit() inside static_assert catches logic regressions before any object links.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 tests default fallback, stale rev=0, MIN-1 & MAX+1 cleanly using nullptr & zero exceptions.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Constexpr Corridor Bounds Sensor & Compile-Time-Proven Self-Audit ]-------------------------------- | || [A.2.1] AUDIT   ||
/** @brief Check cap sits in [kFallbackMinCap..kMaxCap]. @param[in] cap Count. @return T4 status. */                 // | || [A.2.1] DOC_BP  ||
[[nodiscard]] constexpr Status bounds_probe(std::uint32_t cap) noexcept {                                            // | || [A.2.1] FN_BP   ||
  if ((cap < kFallbackMinCap) || (cap > kMaxCap)) {                                                                  // | || [A.2.1] COR_CHK ||
    return Status::kRollback;                                                                                        // | || [A.2.1] COR_BAD ||
  }                                                                                                                  // | || [A.2.1] COR_END ||
  return Status::kProceed;                                                                                           // | || [A.2.1] COR_OK  ||
}                                                                                                                    // | || [A.2.1] END_BP  ||
/** @brief Run non-destructive constexpr pass/fail header self-audit. @return kProceed/kRollback. */                 // | || [A.2.1] DOC_SA  ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Constexpr Signal Triad | AUDIT --> CLOSING ]----------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time tripwire and runs constexpr triad_gate checking resolve_config provenance.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Native C++ constexpr triad returns typed Status (+1/0/-1/-2) with zero macros or exception tables.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 enforces Tripwire (kHalt) -> Throw (kRollback) -> Catch (kProceed/kAwait) & static_asserts.   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Constexpr Provenance Signal Triad Interlock ]------------------------------ | || [A.3.1] GATE    ||
static_assert(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (kFallbackMinCap > 0U) && (kFallbackMinCap <= kMaxCap) && (kBufferCap <= kMaxCap),                               // | || [A.3.1] WIRE_2  ||
    "Tripwire: O.4 MIN <= IDEAL/BUFFER <= MAX envelope corridor must hold"                                           // | || [A.3.1] WIRE_3  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_4  ||
/**
 * @brief Run live provenance assertion and constexpr Catch/Throw/Tripwire gate returning Status.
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
  const bool prov_ok = explicit_cfg ? (src == Source::kData) : (src != Source::kData);                               // | || [A.3.1] PRV_CHK ||
  if (!prov_ok) {                                                                                                    // | || [A.3.1] THW_PRV ||
    return Status::kRollback;                                                                                        // | || [A.3.1] PRV_RET ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  const bool nominal_ok = explicit_cfg && (proto_st == Status::kProceed);                                            // | || [A.3.1] NOM_CHK ||
  return nominal_ok ? Status::kProceed : Status::kAwait;                                                           // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
static_assert(triad_gate(nullptr) == Status::kAwait, "Fallback triad_gate must yield kAwait");                     // ==| || [A.3.1] TG_PIN  ||
// || | Catch (+1/0): returns kProceed (+1) or kAwait (0 fallback) | Throw (-1): returns kRollback on fault/drift.      | || [A.3.1] SIG_SUM ||
// || | Tripwire (NULL/-2): compile-time static_assert + runtime kHalt (-2) lock unsafe state before AUDIT --> CLOSING. | || [A.3.1] SIG_WR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Constexpr Edge Probe & DAR_MAP | Z=0 EMERGENCE ]------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes MIN-1..MAX+1 edges + triad convergence at compile time and publishes DAR_MAP fault pointers. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time edge_probe eliminates off-by-one corridor bugs before paired .cpp units link 1-up.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 proves edge_probe() via static_assert; A.4.2 maps A.1..A.4 faults to exact restore locations. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Compile-Time-Proven Boundary Corridor & Triad Convergence Edge Probe ]----------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe MIN-1, MIN, MAX, MAX+1 boundaries and triad convergence. @return T4 status. */                      // | || [A.4.1] DOC_EDG ||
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
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Paired .cpp & Consumer Seam) ]------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=opening_block.hpp:O.3..O.4  | res=R20 | restore=sync ABI/corridor walls | halt=NULL | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=body_block.hpp:B.1..B.2     | res=R10 | restore=guard rev/corridor      | halt=NULL | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=body_block.hpp:resolve_cfg  | res=R15 | restore=align provenance triad  | halt=NULL | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=paired_cpp_tu:step_batch    | res=R5  | restore=reconcile .hpp <-> .cpp | halt=NULL | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Distills A.1..A.4 compile-time proofs into VALIDITY, SOUNDNESS, ESCALATIONS & T4_VERDICT posture.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Separates Valid-but-Unsound 0:AWAIT fallback holds cleanly from Sound +1:PROCEED execution.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Gates Block 5 closing execution behind compile-time-verified static_assert, self_audit & triad_gate.| || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs layout, good/bad input, and boundary self-checks directly inside the C++ compiler : || [A.6] HUMAN     ||
// ||   :   so broken assumptions stop at build time instead of sneaking into running software.                         : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Freestanding C++17..C++23 DAR airlock (-fno-exceptions -fno-rtti) with  : || [A.6] ENGINE    ||
// ||   :   9 static_asserts (<type_traits> + constexpr self_audit/triad/edge proofs), DAR_MAP & Proof Sheet.           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=cpp_header | archetype=cpp_header_abi | verify=static_asserts | validate=self_audit     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ static_asserts=9 | self_audit=true | signal_triad=true | t4_tripwires=true                   : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true   : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
