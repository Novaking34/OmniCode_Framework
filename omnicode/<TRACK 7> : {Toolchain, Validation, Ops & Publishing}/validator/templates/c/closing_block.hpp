// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=cpp_closing.header | FlightCard, Exec & Guard Pop) | Z=0 T4 OUTPUT PORT ]---------+ || [C.0] INDEX     ||
// || | - [class]  cpp_closing.header : Freestanding C++17..C++23 header port (-fno-exceptions -fno-rtti).              | || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]   [STD]     : [EXEC] 20B FlightCard + is_ready/execute (C.1.1) & [OPT/EXT] TU protos (C.1.2). | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits (+1/0/-1/NULL) & Double/Triple-Rail reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD] [MIN/REQ] : Proof Card binding A.5, inline constexpr kModuleId (3.1) & namespace pop (3.2). | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT] [MIN/REQ] : Commit Law (pass_on | rest only) & honest class=cpp_closing.header contract.    | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices, @scripture_third_key & EOF #endif.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Constexpr FlightCard, Execution & Paired .cpp Prototypes | Z=0 PLAY ]--------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B constexpr FlightCard + is_ready/execute (C.1.1) & optional TU prototypes (C.1.2).   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect gates every execution behind Block 4 triad_gate with non-null references & noexcept.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 builds atomic 20B FlightCard + execute; C.1.2 locks optional [OPT/EXT: paired_tu] parity.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Audited Constexpr 20B FlightCard, Readiness & Execution Facade ([STD]) ]--------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: Atomic Stack POD FlightCard & Sandwich Execution ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** @brief Return true when constexpr self_audit and edge_probe return kProceed. @return Ready. */                   // | || [C.1.1] DOC_RDY ||
[[nodiscard]] constexpr bool is_ready() noexcept {                                                                   // | || [C.1.1] FN_RDY  ||
  return (self_audit() == Status::kProceed) && (edge_probe() == Status::kProceed);                                 // ==| || [C.1.1] RDY_RET ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/**
 * @brief Synthesize zero-padding 20B constexpr FlightCard pairing Macro CPI- & Micro -SI rails.
 * @param[in] raw_cfg Optional borrowed configuration pointer (nullptr selects fallback ladder).
 * @param[out] out_card Caller stack destination reference receiving the 20B FlightCard.
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [C.1.1] DOC_FC  ||
[[nodiscard]] constexpr Status flight_card(                                                                          // | || [C.1.1] FN_FC   ||
    const Config* raw_cfg,                                                                                           // | || [C.1.1] P_FCFG  ||
    FlightCard& out_card                                                                                             // | || [C.1.1] P_FCRD  ||
) noexcept {                                                                                                         // | || [C.1.1] FC_OPEN ||
  Config norm{kInterfaceRev, kBufferCap};                                                                            // | || [C.1.1] FC_NORM ||
  Source src = Source::kFallback;                                                                                    // | || [C.1.1] FC_SRC  ||
  const Status triad_st = triad_gate(raw_cfg);                                                                     // ==| || [C.1.1] FC_GATE ||
  const bool clear_ok = (triad_st == Status::kProceed) || (triad_st == Status::kAwait);                              // | || [C.1.1] FC_CLR  ||
  if (clear_ok) {                                                                                                    // | || [C.1.1] FC_RESI ||
    (void)resolve_config(raw_cfg, norm, src);                                                                        // | || [C.1.1] FC_RESC ||
  }                                                                                                                  // | || [C.1.1] FC_RESE ||
  const std::uint16_t err_pin = clear_ok                                                                             // | || [C.1.1] FC_ER1  ||
      ? kErrOk : ((triad_st == Status::kHalt) ? kErrTripwire : kErrCorridor);                                        // | || [C.1.1] FC_ER2  ||
  const CpiRail cpi_pin = (triad_st == Status::kProceed)                                                             // | || [C.1.1] FC_CP1  ||
      ? CpiRail::kClear                                                                                              // | || [C.1.1] FC_CP2  ||
      : ((triad_st == Status::kAwait) ? CpiRail::kAwait                                                              // | || [C.1.1] FC_CP3  ||
          : ((triad_st == Status::kHalt) ? CpiRail::kTrip : CpiRail::kThrow));                                       // | || [C.1.1] FC_CP4  ||
  const std::uint8_t s2 = (self_audit() == Status::kProceed) ? 1U : 0U;                                              // | || [C.1.1] FC_S2   ||
  const std::uint8_t s3 = clear_ok ? 1U : 0U;                                                                        // | || [C.1.1] FC_S3   ||
  const std::uint8_t s4 = (edge_probe() == Status::kProceed) ? 1U : 0U;                                              // | || [C.1.1] FC_S4   ||
  out_card = FlightCard{                                                                                             // | || [C.1.1] FC_WRT  ||
    norm.version_tag,                                                                                                // | || [C.1.1] FC_REV  ||
    norm.flags,                                                                                                      // | || [C.1.1] FC_CAP  ||
    clear_ok ? static_cast<std::uint16_t>(1U) : static_cast<std::uint16_t>(0U),                                      // | || [C.1.1] FC_BTN  ||
    err_pin,                                                                                                         // | || [C.1.1] FC_ERR  ||
    static_cast<std::int8_t>(cpi_pin),                                                                               // | || [C.1.1] FC_CPI  ||
    static_cast<std::int8_t>(triad_st),                                                                              // | || [C.1.1] FC_SI   ||
    static_cast<std::int8_t>(triad_st),                                                                              // | || [C.1.1] FC_T4   ||
    static_cast<std::uint8_t>(src),                                                                                  // | || [C.1.1] FC_PRV  ||
    1U, s2, s3, s4                                                                                                   // | || [C.1.1] FC_SECS ||
  };                                                                                                                 // | || [C.1.1] FC_ENDW ||
  return triad_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/**
 * @brief Execute audited header config resolution through Block 4 triad_gate into caller refs.
 * @param[in] raw_cfg Optional borrowed configuration pointer (nullptr selects fallback ladder).
 * @param[out] out_cfg Destination reference receiving normalized configuration on clear.
 * @param[out] out_src Destination reference receiving 4-state provenance tag (0..3).
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [C.1.1] DOC_EX  ||
[[nodiscard]] constexpr Status execute(                                                                              // | || [C.1.1] FN_EX   ||
    const Config* raw_cfg,                                                                                           // | || [C.1.1] P_CFG   ||
    Config& out_cfg,                                                                                                 // | || [C.1.1] P_OUT   ||
    Source& out_src                                                                                                  // | || [C.1.1] P_SRC   ||
) noexcept {                                                                                                         // | || [C.1.1] EX_OPEN ||
  const Status triad_st = triad_gate(raw_cfg);                                                                     // ==| || [C.1.1] GATE_IN ||
  if ((triad_st == Status::kRollback) || (triad_st == Status::kHalt)) {                                              // | || [C.1.1] HLT_CHK ||
    return triad_st;                                                                                                 // | || [C.1.1] HLT_RET ||
  }                                                                                                                  // | || [C.1.1] HLT_END ||
  return resolve_config(raw_cfg, out_cfg, out_src);                                                                // ==| || [C.1.1] EX_RUN  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
// || | ---[ C.1.2: External Paired Translation-Unit Execution Prototypes ([OPT/EXT: paired_tu]) ]--------------------- | || [C.1.2] TU_EXEC ||
// || | - - [ Group C.1.2.a: Optional Paired .cpp Unit Execution Declarations ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.2.a   ||
/** @brief Return true when paired .cpp TU self-audit and edge probe pass. @return Ready flag. */                    // | || [C.1.2] DOC_URD ||
[[nodiscard]] bool unit_is_ready() noexcept;                                                                         // | || [C.1.2] FN_URD  ||
/**
 * @brief Execute audited paired .cpp batch clamping through TU triad gate into caller reference.
 * @param[in] cfg Caller-validated configuration record reference.
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Destination reference receiving bounded item count on clear.
 * @return Status::kProceed (+1), kAwait (0 fallback), kRollback (-1 fault), or kHalt (-2 wire).
 */                                                                                                                  // | || [C.1.2] DOC_UEX ||
[[nodiscard]] Status unit_execute(                                                                                   // | || [C.1.2] FN_UEX  ||
    const Config& cfg,                                                                                               // | || [C.1.2] P_UCFG  ||
    std::uint32_t requested_items,                                                                                   // | || [C.1.2] P_UREQ  ||
    std::uint32_t& out_clamped                                                                                       // | || [C.1.2] P_UOUT  ||
) noexcept;                                                                                                          // | || [C.1.2] END_UEX ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 Status outcomes and Double/Triple-Rail reverse-walk rules across B3..B5.| || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Designs around safe stopping first; Single HALT recovers via 0:AWAIT while Double HALT locks safely.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps typed Status values deterministically to T4 exits & bounds reverse walks at Block 2/1 ruler.   | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (T4 Output Switch) ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Switch & Macro/Micro Pairing ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed_pos1  : +1:PROCEED   -> triad_gate & resolve_config clear with explicit caller Data config (kProceed).| || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT      -> healthy fallback equilibrium (nullptr or degraded tier yields Status::kAwait).| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK  -> Closing <-- Audit <-- Body reverse walk catches bad rev/MAX+1 (kRollback).    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT    -> Single HALT recovers via 0:AWAIT; Double HALT <-- + --> locks (Status::kHalt).| || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse-Walk Diagnostics ([STD]) ]------------------------ | || [C.2.2] RAIL_HD ||
// || | - - [ Group C.2.2.a: Forward/Reverse Diagnostic Rails ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
// || | - rail_mode     : double_rail + triple_rail -> Macro CPI- <-> Micro -SI & Closing <-- Audit <-- Body walk.      | || [C.2.2] R_MODE  ||
// || | - stop_wall     : Reverse walk stops at Block 2/1 static X ruler; Single HALT -> 0:AWAIT, Double HALT locks.    | || [C.2.2] R_WALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Constexpr Module Seal & Namespace Closure | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds B.1..B.3 + Block 4 A.5 Proof Sheet into Proof Card, pins kModuleId & closes O.2 namespace.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Inline constexpr seal constants stay ODR-safe across TUs while closing namespace cleanly pre-EOF.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins Proof Card + inline constexpr seals; C.3.2 closes namespace omnicode::template_mod.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Closing Proof Card & Canonical Constexpr Header Seal Constants ([MIN/REQ]) ]----------------------- | || [C.3.1] CARD_HD ||
// || | - - [ Group C.3.1.a: Proof Binding & Compile-Time Seal Constants ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// || | PROOF_CARD: BODY_REF=B.1..B.3 | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND) | T4_STATE=+1:PROCEED                 | || [C.3.1] PROOF   ||
/** @brief Canonical stable module identifier sealing this Track N C++17..C++23 header. */                           // | || [C.3.1] DOC_ID  ||
inline constexpr const char* kModuleId = "omnicode.trackN.layer.module.hpp";                                         // | || [C.3.1] MOD_ID  ||
/** @brief Compile-time marker confirming all 5 Blocks of this C++ header reached Block 5 seal. */                   // | || [C.3.1] DOC_SL  ||
inline constexpr bool kModuleSealed = true;                                                                        // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Scoped Namespace Closure (Opened in O.2) ([MIN/REQ]) ]--------------------------------------------- | || [C.3.2] NS_HDR  ||
// || | - - [ Group C.3.2.a: Balanced Module Namespace Pop ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.2.a   ||
} /* namespace omnicode::template_mod */                                                                           // ==| || [C.3.2] NS_CLS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - + || [C.4] COMMIT    ||
// ||   : Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.    : || [C.4] CMT_LAW   ||
// ||   : @closing_contract class=cpp_closing.header | archetype=cpp_closing_port | role=cpp_header_abi                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ module_id=true | readiness_probe=true | flight_card=true | namespace_close=true            : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ guard_close=true | t4_state=+1:PROCEED | t4_positions=4 | double_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ triple_rail=true | proof_bound=true | lifecycle=constexpr_exec | commit_mode=pass_on       : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri           : || [C.4] CONTR_5   ||
// ||   : @closing_contract+ schema_tier=template_schema | subsections=6 | groups=6                                     : || [C.4] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Routes all C++ header calls through safety checks first, stamps a 20B FlightCard,      : || [C.5] HUMAN     ||
// ||   :   closes its namespace cleanly, and reports four plain exit states without exceptions or heap allocations.    : || [C.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pairs double_rail (Macro CPI- <-> Micro -SI), 20B constexpr FlightCard,          : || [C.5] INTERMED  ||
// ||   :   optional `[OPT/EXT: paired_tu]` hooks, and 4-level Subsection->Group closing contracts at `+1:STANDARD`.    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Freestanding C++17..C++23 Block 5 port (-fno-exceptions -fno-rtti) with : || [C.5] ENGINE    ||
// ||   :   constexpr flight_card/execute/is_ready, paired .cpp prototypes, inline constexpr kModuleId, pop & EOF guard.: || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Constexpr self_audit, edge_probe & triad_gate clear; 20B FlightCard live.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback ladder rests cleanly at equilibrium returning Status::kAwait.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates invalid rev or corridor.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken invariant or Double HALT locks execution returning Status::kHalt.   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACKN_MODULE_TEMPLATE_HPP */
