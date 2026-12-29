// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=cpp_closing.unit | TU Exec, Namespace Pop & Global main()) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [class]  cpp_closing.unit : Freestanding C++17..C++23 TU port (OMNI_CPP_TEMPLATE_STANDALONE_PROBE=cpp_probe). | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] Exported unit_is_ready/unit_execute (C.1.1) & [OPT/EXT] main() (C.1.2).  | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits + constexpr Double-Rail & Tryte5 TU projector helpers.     | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card binding A.5, kUnitId seal & [OMITTED] header once-guard note.        | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Constexpr `unit_can_commit` / `unit_commit_batch` & `cpp_closing.unit` rules.   | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices & @scripture_third_key seal.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Exported TU Execution, Namespace Pop & Global Probe Driver | Z=0 PLAY ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Implements paired .hpp TU execution (C.1.1), closes namespace & hosts optional ::main() (C.1.2).    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - ISO C++ [basic.start.main] requires ::main() in global scope; namespace closes cleanly beforehand.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 wires A.4.1 unit_edge_probe + A.3.1 unit_triad_gate; C.1.2 maps Status exits to POSIX 0/1/2.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: External-Linkage Audited TU Execution, Identity Seal & Namespace Closure ([STD]) ]----------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Sandwich-Effect TU Execution & Balanced Namespace Pop ] - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * @brief Return true iff Block 4 A.5 `unit_proof_sheet` earns a non-zero baton (`1x`).
 * @return True on healthy nominal TU equilibrium; false on rollback or tripwire halt.
 */                                                                                                                  // | || [C.1.1] DOC_RDY ||
bool unit_is_ready() noexcept {                                                                                      // | || [C.1.1] FN_RDY  ||
  const Config nom_cfg{kInterfaceRev, kIdealCap};                                                                    // | || [C.1.1] RDY_CFG ||
  return unit_proof_sheet(nom_cfg, 0U).earned_baton != 0U;                                                         // ==| || [C.1.1] RDY_RET ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Execute audited TU batch clamping once (`1x`) through Block 4 A.5 `unit_proof_sheet`.
 * @param[in] cfg Caller-validated configuration record reference.
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Destination reference receiving bounded item count on clear.
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
Status unit_execute(                                                                                                 // | || [C.1.1] FN_EX   ||
    const Config& cfg,                                                                                               // | || [C.1.1] P_CFG   ||
    std::uint32_t requested_items,                                                                                   // | || [C.1.1] P_REQ   ||
    std::uint32_t& out_clamped                                                                                       // | || [C.1.1] P_OUT   ||
) noexcept {                                                                                                         // | || [C.1.1] EX_OPEN ||
  const UnitProofSheet ps = unit_proof_sheet(cfg, requested_items);                                                // ==| || [C.1.1] GATE_IN ||
  if (ps.earned_baton == 0U) {                                                                                       // | || [C.1.1] HLT_CHK ||
    return static_cast<Status>(ps.t4_verdict);                                                                       // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  return step_batch(cfg, requested_items, out_clamped);                                                            // ==| || [C.1.1] EX_RUN  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
namespace {                                                                                                          // | || [C.1.1] ANON_OP ||
/**
 * @brief Canonical TU-private identifier string sealing this Track N ISO C++ translation unit.
 * @note Value: Exact ASCII mirror of Block 1 `@id` scoped inside an anonymous namespace.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on empty or drifted unit identity.
 */                                                                                                                  // | || [C.1.1] DOC_ID  ||
[[maybe_unused]] inline constexpr const char* kUnitId = "omnicode.trackN.layer.module.cpp";                          // | || [C.1.1] UNIT_ID ||
/**
 * @brief Compile-time marker confirming all 5 Blocks of this C++ unit reached Block 5 closure.
 * @note Value: Fixed `true`; paired with `C.4` Commit Law inside standalone probes.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` blocks promotion whenever `false`.
 */                                                                                                                  // | || [C.1.1] DOC_SL  ||
[[maybe_unused]] inline constexpr bool kUnitSealed = true;                                                           // | || [C.1.1] SEALED  ||
} /* anonymous namespace */                                                                                          // | || [C.1.1] ANON_CL ||
} /* namespace omnicode::template_mod */                                                                           // ==| || [C.1.1] NS_CLS  ||
// || | ---[ C.1.2: Global-Scope cpp_probe Driver Entrypoint ([OPT/EXT: standalone_probe]) ]--------------------------- | || [C.1.2] PROBE   ||
// || | - - [ Group C.1.2.a: Optional Standalone C++ Probe Driver ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.2.a   ||
#ifdef OMNI_CPP_TEMPLATE_STANDALONE_PROBE                                                                            // | || [C.1.2] PRB_IF  ||
/**
 * @brief Run global `cpp_probe` header + TU execution and map quad-state `Status` to POSIX exits.
 * @return `0` on `Proceed`/`Await`, `1` on `Rollback`, or `2` on `Halt` tripwire.
 * @note Invariant: Zero-exception, zero-heap probe entrypoint gated behind standalone macro.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` maps tripwires deterministically to exit `2`.
 */                                                                                                                  // | || [C.1.2] DOC_MN  ||
int main() {                                                                                                         // | || [C.1.2] FN_MAIN ||
  using omnicode::template_mod::Config;                                                                              // | || [C.1.2] USE_CFG ||
  using omnicode::template_mod::Source;                                                                              // | || [C.1.2] USE_SRC ||
  using omnicode::template_mod::Status;                                                                              // | || [C.1.2] USE_ST  ||
  Config resolved{omnicode::template_mod::kInterfaceRev, omnicode::template_mod::kBufferCap};                        // | || [C.1.2] CFG_VAR ||
  Source src = Source::kFallback;                                                                                    // | || [C.1.2] SRC_VAR ||
  std::uint32_t clamped = 0U;                                                                                        // | || [C.1.2] CLM_VAR ||
  if (!omnicode::template_mod::is_ready() || !omnicode::template_mod::unit_is_ready()) {                             // | || [C.1.2] RDY_CHK ||
    return 2;                                                                                                        // | || [C.1.2] RDY_HLT ||
  }                                                                                                                  // | || [C.1.2] RDY_END ||
  const Status hdr_st = omnicode::template_mod::execute(nullptr, resolved, src);                                     // | || [C.1.2] HDR_RUN ||
  if ((hdr_st == Status::kRollback) || (hdr_st == Status::kHalt)) {                                                  // | || [C.1.2] HDR_CHK ||
    return (hdr_st == Status::kHalt) ? 2 : 1;                                                                        // | || [C.1.2] HDR_ERR ||
  }                                                                                                                  // | || [C.1.2] HDR_END ||
  const Status tu_st =                                                                                               // | || [C.1.2] TU_DCL  ||
      omnicode::template_mod::unit_execute(resolved, OMNI_CPP_UNIT_IDEAL_BATCH, clamped);                            // | || [C.1.2] TU_RUN  ||
  if ((tu_st == Status::kRollback) || (tu_st == Status::kHalt) || (clamped == 0U)                                    // | || [C.1.2] TU_CHK1 ||
      || (src == Source::kData) || (src == Source::kConfigData)) {                                                   // | || [C.1.2] TU_CHK2 ||
    return (tu_st == Status::kHalt) ? 2 : 1;                                                                         // | || [C.1.2] TU_ERR  ||
  }                                                                                                                  // | || [C.1.2] TU_END  ||
  return 0;                                                                                                        // ==| || [C.1.2] RET_OK  ||
}                                                                                                                    // | || [C.1.2] END_MN  ||
#endif /* OMNI_CPP_TEMPLATE_STANDALONE_PROBE */                                                                      // | || [C.1.2] PRB_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 Status outcomes and Double/Triple-Rail reverse-walk rules across B3..B5.| || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps TU Status verdicts and probe exit codes (0/1/2) & bounds reverse walks at Block 2/1 ruler.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & Macro/Micro Pairing ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed_pos1  : +1:PROCEED   -> TU unit_triad_gate, unit_edge_probe & step_batch clear (kProceed, exit 0).    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> 0-item .rodata fallback holds calmly at rest (Status::kAwait, exit 0).        | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches bad cfg/bounds (exit 1).      | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks TU (exit 2).    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse-Walk Diagnostics ([STD]) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - - [ Group C.2.2.a: Forward/Reverse Diagnostic Rails ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
// || | - rail_mode     : double_rail + triple_rail -> Macro CPI- <-> Micro -SI & Closing <-- Audit <-- Body walk.      | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
namespace omnicode::template_mod {                                                                                   // | || [C.2.2] NS_OPN  ||
namespace {                                                                                                          // | || [C.2.2] ANON_OP ||
/**
 * @brief Project a TU `UnitProofSheet` onto its Double-Rail `Macro CPI- : Micro -SI` label.
 * @param[in] ps Borrowed 16B `UnitProofSheet` produced by `unit_proof_sheet`.
 * @return `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIP:HALT"`.
 */                                                                                                                  // | || [C.2.2] DOC_PRL ||
[[maybe_unused]] [[nodiscard]] constexpr const char* project_unit_rail_label(                                        // | || [C.2.2] FN_PRL  ||
    const UnitProofSheet& ps                                                                                         // | || [C.2.2] P_PRL   ||
) noexcept {                                                                                                         // | || [C.2.2] PRL_OPN ||
  if ((ps.validity <= static_cast<std::int8_t>(Status::kHalt))                                                       // | || [C.2.2] PRL_H1  ||
      || (ps.t4_verdict <= static_cast<std::int8_t>(Status::kHalt))) {                                               // | || [C.2.2] PRL_H2  ||
    return "TRIP:HALT";                                                                                              // | || [C.2.2] PRL_HR  ||
  }                                                                                                                  // | || [C.2.2] PRL_HE  ||
  if (ps.t4_verdict == static_cast<std::int8_t>(Status::kRollback)) {                                                // | || [C.2.2] PRL_R   ||
    return "THROW:ROLLBACK";                                                                                         // | || [C.2.2] PRL_RR  ||
  }                                                                                                                  // | || [C.2.2] PRL_RE  ||
  if (ps.t4_verdict == static_cast<std::int8_t>(Status::kAwait)) {                                                   // | || [C.2.2] PRL_A   ||
    return "CLEAR:AWAIT";                                                                                            // | || [C.2.2] PRL_AR  ||
  }                                                                                                                  // | || [C.2.2] PRL_AE  ||
  return "CLEAR:PROCEED";                                                                                          // ==| || [C.2.2] PRL_PR  ||
}                                                                                                                    // | || [C.2.2] END_PRL ||
/**
 * @brief Project a TU `UnitProofSheet` onto its Track 0 aligned Tryte5 sentinel (`243..249`).
 * @param[in] ps Borrowed 16B `UnitProofSheet` produced by `unit_proof_sheet`.
 * @return `246` (PROCEED), `245` (AWAIT), `249` (ROLLBACK), or `243` (HALT).
 */                                                                                                                  // | || [C.2.2] DOC_PT5 ||
[[maybe_unused]] [[nodiscard]] constexpr std::uint8_t project_unit_tryte5(                                           // | || [C.2.2] FN_PT5  ||
    const UnitProofSheet& ps                                                                                         // | || [C.2.2] P_PT5   ||
) noexcept {                                                                                                         // | || [C.2.2] PT5_OPN ||
  if ((ps.validity <= static_cast<std::int8_t>(Status::kHalt))                                                       // | || [C.2.2] PT5_H1  ||
      || (ps.t4_verdict <= static_cast<std::int8_t>(Status::kHalt))) {                                               // | || [C.2.2] PT5_H2  ||
    return 243U;                                                                                                     // | || [C.2.2] PT5_HR  ||
  }                                                                                                                  // | || [C.2.2] PT5_HE  ||
  if (ps.t4_verdict == static_cast<std::int8_t>(Status::kRollback)) {                                                // | || [C.2.2] PT5_R   ||
    return 249U;                                                                                                     // | || [C.2.2] PT5_RR  ||
  }                                                                                                                  // | || [C.2.2] PT5_RE  ||
  if (ps.t4_verdict == static_cast<std::int8_t>(Status::kAwait)) {                                                   // | || [C.2.2] PT5_A   ||
    return 245U;                                                                                                     // | || [C.2.2] PT5_AR  ||
  }                                                                                                                  // | || [C.2.2] PT5_AE  ||
  return 246U;                                                                                                     // ==| || [C.2.2] PT5_PR  ||
}                                                                                                                    // | || [C.2.2] END_PT5 ||
} /* anonymous namespace */                                                                                          // | || [C.2.2] ANON_CL ||
} /* namespace omnicode::template_mod */                                                                             // | || [C.2.2] NS_CLS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card & Omitted Header Once-Guard Closure | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds TU B.1..B.3 + Block 4 A.5 Proof Sheet into Proof Card and records omitted header guard close. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pure .cpp units close their O.2 namespace before global ::main() and carry no header #ifndef guard. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins Proof Card binding kUnitId & A.5 Proof Sheet while marking header guard_close [OMITTED]. | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Omitted Header Once-Guard Note ([MIN/REQ]) ]---------------------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding & Omitted Guard Documentation ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
// || | NOTE ([OMITTED]): Pure .cpp units open no #ifndef once-guard in O.1 (guard_close=omitted; namespace popped up). | || [C.3.1] OMITTED ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Constexpr TU Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces TU Commit Law via constexpr `unit_can_commit` / `unit_commit_batch` & `@closing_contract`. | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures clamped TU batch values commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.| || [C.4] DOC_WHY   ||
// || | DOC: HOW  - C.4.1 reopens balanced `namespace omnicode::template_mod` for private TU commit gate predicates.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Constexpr TU Commit Law Predicate & Atomic Batch Emitter ([STD]) ]--------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Batch Sink ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
namespace omnicode::template_mod {                                                                                   // | || [C.4.1] NS_OPN  ||
namespace {                                                                                                          // | || [C.4.1] ANON_OP ||
/**
 * @brief Pure `constexpr` TU Commit Law predicate verifying whether `ps` may commit a batch.
 * @param[in] ps Borrowed 16B `UnitProofSheet` produced by `unit_proof_sheet`.
 * @return True strictly when `kUnitSealed`, `earned_baton != 0`, `criteria_mask == 0x000F`,
 *   `escalation_code == kErrOk`, `t4_verdict >= 0`, and `reserved == 0`.
 */                                                                                                                  // | || [C.4.1] DOC_CAN ||
[[maybe_unused]] [[nodiscard]] constexpr bool unit_can_commit(const UnitProofSheet& ps) noexcept {                   // | || [C.4.1] FN_CAN  ||
  return kUnitSealed && (ps.earned_baton != 0U) && (ps.criteria_mask == 0x000FU)                                     // | || [C.4.1] CAN_B1  ||
      && (ps.escalation_code == kErrOk) && (ps.t4_verdict >= 0) && (ps.reserved == 0U);                            // ==| || [C.4.1] CAN_B2  ||
}                                                                                                                    // | || [C.4.1] END_CAN ||
/**
 * @brief Atomically commit a verified clamped batch count into caller reference `out_clamped`.
 * @param[in] ps Borrowed 16B `UnitProofSheet` produced by `unit_proof_sheet`.
 * @param[in] clamped Validated batch item count ready for commit.
 * @param[out] out_clamped Destination reference receiving `clamped` on clear.
 * @return `Status::kProceed` (+1) or `kAwait` (0) on commit; `kRollback` (-1) or `kHalt` (-2).
 */                                                                                                                  // | || [C.4.1] DOC_CMT ||
[[maybe_unused]] [[nodiscard]] constexpr Status unit_commit_batch(                                                   // | || [C.4.1] FN_CMT  ||
    const UnitProofSheet& ps,                                                                                        // | || [C.4.1] P_CPS   ||
    std::uint32_t clamped,                                                                                           // | || [C.4.1] P_CLM   ||
    std::uint32_t& out_clamped                                                                                       // | || [C.4.1] P_COUT  ||
) noexcept {                                                                                                         // | || [C.4.1] CMT_OPN ||
  if (!unit_can_commit(ps)) {                                                                                        // | || [C.4.1] CMT_CHK ||
    return (ps.t4_verdict <= static_cast<std::int8_t>(Status::kHalt))                                                // | || [C.4.1] CMT_RF1 ||
        ? Status::kHalt : Status::kRollback;                                                                         // | || [C.4.1] CMT_REF ||
  }                                                                                                                  // | || [C.4.1] CMT_END ||
  out_clamped = clamped;                                                                                             // | || [C.4.1] CMT_WRT ||
  return static_cast<Status>(ps.t4_verdict);                                                                       // ==| || [C.4.1] CMT_OK  ||
}                                                                                                                    // | || [C.4.1] END_CMT ||
} /* anonymous namespace */                                                                                          // | || [C.4.1] ANON_CL ||
} /* namespace omnicode::template_mod */                                                                             // | || [C.4.1] NS_CLS  ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=cpp_closing.unit | archetype=cpp_closing_port | role=cpp_translation_unit               | || [C.4] CONTRACT  ||
// || | @closing_contract+ module_id=true | readiness_probe=true | namespace_close=true | t4_state=+1:PROCEED           | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_positions=4 | double_rail=true | triple_rail=true | proof_bound=true                      | || [C.4] CONTR_3   ||
// || | @closing_contract+ lifecycle=tu_exec | commit_mode=pass_on | witness_states=4 | third_key=true                  | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=template_schema                   | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=6 | groups=6                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs every compiled C++ unit call through its safety gate first, closes its namespace  : || [C.5] HUMAN     ||
// ||   :   before global probe startup when enabled, and reports four plain exit outcomes without exceptions or heap.  : || [C.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs double_rail (Macro CPI- <-> Micro -SI), optional `[OPT/EXT:                : || [C.5] INTERMED  ||
// ||   :   standalone_probe]` driver hooks, and 4-level Subsection->Group closing contracts at `+1:STANDARD`.          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Freestanding C++17..C++23 TU Block 5 port (-fno-exceptions -fno-rtti)   : || [C.5] ENGINE    ||
// ||   :   wiring A.4.1 unit_edge_probe & A.3.1 unit_triad_gate ahead of step_batch, matching .hpp under -Wmissing.    : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : TU self-audit, edge probe & triad gate clear; step_batch commits cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : 0-item .rodata fallback rests calmly at equilibrium returning kAwait.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates invalid cfg or corridor.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Failed edge probe or Double HALT locks TU execution returning kHalt.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
