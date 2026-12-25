// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure C++17..23 TU Protocols Over Static X | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] TU Guard | [B.2] Batch Clamp | [B.3] Exported Contract | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Translation-Unit Cog Map (class=cpp_body.unit | B.0 -> B.1..B.3 -> B.4) | Z=0 NAV ]---+ || [B.0] ORG CHART ||
// || | - [class]  cpp_body.unit : Native C++17..C++23 TU owning anonymous-namespace helpers & exported .hpp symbols.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   [MIN/REQ] TU State Guard    : Anonymous-namespace constexpr rev & batch validator (B.1.1).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Batch Fallback    : Anonymous-namespace validate-before-write clamper (B.2.1).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Exported Contract : External-linkage step_batch fulfilling paired .hpp (B.3.1).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Y=Body TU boundary free of Block 4 tests, RTTI & main().       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] TU-Private Anonymous-Namespace State Guard | Z=0 INVARIANT GUARD ]----------------------------+ || [B.1] TU_GUARD  ||
// || | DOC: WHAT - Verifies TU-private .rodata state rev pin and batch bounds before internal helpers consume it.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Anonymous namespace gives strict internal linkage in C++17..23 so helper symbols never collide.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines [[nodiscard]] constexpr noexcept reference predicate with zero magic literals.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Internal-Linkage Constexpr TU State Integrity Predicate ([MIN/REQ]) ]------------------------------ | || [B.1.1] GUARD   ||
// || | - - [ Group B.1.1.a: TU .rodata Revision & Batch Corridor Predicate ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
namespace {                                                                                                          // | || [B.1.1] ANON_OP ||
/**
 * @brief Validate TU-private `.rodata` state revision pin and batch corridor bounds.
 * @param[in] st Borrowed `UnitState` descriptor reference to verify.
 * @return True iff `rev_tag == kUnitRevPin` and `batch_cap` sits inside `[MIN..MAX]`;
 *   false maps to `kErrRevMismatch` or `kErrCorridor`.
 */                                                                                                                  // | || [B.1.1] DOC_ST  ||
[[nodiscard]] constexpr bool unit_state_valid(const UnitState& st) noexcept {                                        // | || [B.1.1] FN_ST   ||
  return (st.rev_tag == kUnitRevPin)                                                                                 // | || [B.1.1] REV_CHK ||
      && (st.batch_cap >= OMNI_CPP_UNIT_MIN_BATCH)                                                                   // | || [B.1.1] MIN_CHK ||
      && (st.batch_cap <= OMNI_CPP_UNIT_MAX_BATCH);                                                                // ==| || [B.1.1] MAX_CHK ||
}                                                                                                                    // | || [B.1.1] FN_END  ||
} /* anonymous namespace */                                                                                          // | || [B.1.1] ANON_CL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> TU-Private Reference Batch Normalizer | Z=0 FALLBACK FLOOR ]--------------------------------+ || [B.2] CLAMP     ||
// || | DOC: WHAT - Resolves requested item count against TU .rodata fallback and MIN..MAX corridor into caller ref.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Non-null C++ references + validate-before-write keep caller outputs untouched on rollback.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 returns kProceed on explicit count, kAwait when 0 falls back, kRollback on corridor breach.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Internal-Linkage Three-Parameter Constexpr Batch Clamper ([MIN/REQ]) ]----------------------------- | || [B.2.1] CLAMP   ||
// || | - - [ Group B.2.1.a: Validate-Before-Write Reference Sink Batch Normalization ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
namespace {                                                                                                          // | || [B.2.1] ANON_OP ||
/**
 * @brief Resolve a caller work-item batch against TU-private .rodata fallback and bounds.
 * @param[in] requested_items Caller work-item count (0 selects unit_st.batch_cap fallback).
 * @param[in] unit_st Reference to TU-private read-only fallback state descriptor.
 * @param[out] out_clamped Destination reference receiving the bounded batch item count.
 * @return `Status::kProceed` (+1) explicit, `kAwait` (0) fallback, or `kRollback` (-1) on
 *   corrupted state (`kErrRevMismatch`) or batch corridor breach (`kErrCorridor`).
 */                                                                                                                  // | || [B.2.1] DOC_CLM ||
[[nodiscard]] constexpr Status clamp_unit_batch(                                                                     // | || [B.2.1] FN_CLM  ||
    std::uint32_t requested_items,                                                                                   // | || [B.2.1] P_REQ   ||
    const UnitState& unit_st,                                                                                        // | || [B.2.1] P_ST    ||
    std::uint32_t& out_clamped                                                                                       // | || [B.2.1] P_OUT   ||
) noexcept {                                                                                                         // | || [B.2.1] FN_OPEN ||
  if (!unit_state_valid(unit_st)) {                                                                                  // | || [B.2.1] ARG_CHK ||
    return Status::kRollback;                                                                                        // | || [B.2.1] ARG_BAD ||
  }                                                                                                                  // | || [B.2.1] ARG_END ||
  if (requested_items == 0U) {                                                                                       // | || [B.2.1] ZERO_CK ||
    out_clamped = unit_st.batch_cap;                                                                                 // | || [B.2.1] FLB_WRT ||
    return Status::kAwait;                                                                                         // ==| || [B.2.1] FLB_RET ||
  }                                                                                                                  // | || [B.2.1] ZERO_EN ||
  if ((requested_items < OMNI_CPP_UNIT_MIN_BATCH)                                                                    // | || [B.2.1] MIN_CHK ||
      || (requested_items > OMNI_CPP_UNIT_MAX_BATCH)) {                                                              // | || [B.2.1] MAX_CHK ||
    return Status::kRollback;                                                                                        // | || [B.2.1] COR_BAD ||
  }                                                                                                                  // | || [B.2.1] COR_END ||
  out_clamped = requested_items;                                                                                     // | || [B.2.1] EXP_WRT ||
  return Status::kProceed;                                                                                         // ==| || [B.2.1] EXP_RET ||
}                                                                                                                    // | || [B.2.1] FN_END  ||
} /* anonymous namespace */                                                                                          // | || [B.2.1] ANON_CL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Exported Paired-Header Contract Definition | Z=0 PROTOCOL SURFACE ]---------------------------+ || [B.3] EXPORT    ||
// || | DOC: WHAT - Implements the external-linkage step_batch symbol declared inside paired body_block.hpp.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Exports only the header-declared namespace ABI while composing .hpp validation with private state.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 validates caller cfg via paired .hpp validate_config, then delegates clamping to B.2.1.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: External-Linkage Paired Batch Step Implementation ([STD]) ]---------------------------------------- | || [B.3.1] STEP    ||
// || | - - [ Group B.3.1.a: Paired Header ABI Fulfillment ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * @brief Clamp a batch request against paired header config and TU .rodata survival fallback.
 * @param[in] cfg Caller-validated configuration record reference.
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Destination reference receiving the bounded item count.
 * @return `Status::kProceed` (+1) explicit, `kAwait` (0) fallback, or `kRollback` (-1) on stale
 *   rev (`kErrRevMismatch`) or corridor breach (`kErrCorridor`).
 */                                                                                                                  // | || [B.3.1] DOC_STP ||
Status step_batch(                                                                                                   // | || [B.3.1] FN_STP  ||
    const Config& cfg,                                                                                               // | || [B.3.1] P_CFG   ||
    std::uint32_t requested_items,                                                                                   // | || [B.3.1] P_REQ   ||
    std::uint32_t& out_clamped                                                                                       // | || [B.3.1] P_OUT   ||
) noexcept {                                                                                                         // | || [B.3.1] FN_OPEN ||
  if (validate_config(cfg) != Status::kProceed) {                                                                    // | || [B.3.1] HDR_VAL ||
    return Status::kRollback;                                                                                        // | || [B.3.1] HDR_BAD ||
  }                                                                                                                  // | || [B.3.1] HDR_END ||
  return clamp_unit_batch(requested_items, kUnitFallbackState, out_clamped);                                       // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps private helper routines locked inside this C++ file and publishes only the clean : || [B.4] HUMAN     ||
// ||   :   contract function promised by its paired header, leaving tests for Block 4 and startup for Block 5.         : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Separates [Square] TU state guard, <Triangle> validate-before-write batch        : || [B.4] INTERMED  ||
// ||   :   clamping, and {Circle} exported `.hpp` symbol fulfillment inside 4-level Subsection->Group chambers.        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure ISO C++17..C++23 TU Y-Space under -fno-exceptions -fno-rtti using  : || [B.4] ENGINE    ||
// ||   :   anonymous-namespace internal linkage, reference sinks, .rodata fallbacks, zero literals & 1:1 .hpp lock.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=cpp_body.unit | archetype=operational | subsystems=3 | zero_heap=true | no_leak=true     : || [B.4] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=template_schema | subsections=3 | groups=3                         : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
