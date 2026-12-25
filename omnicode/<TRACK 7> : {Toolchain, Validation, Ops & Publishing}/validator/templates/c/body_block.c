// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure C99..C23 TU Protocols Over Static X  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] TU Guard | [B.2] Batch Clamp | [B.3] Exported Contract | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Translation-Unit Cog Map (class=c_body.unit | B.0 -> B.1..B.3 -> B.4) | Z=0 NAV ]-----+ || [B.0] ORG CHART ||
// || | - [class]  c_body.unit : Pure ISO C99..C23 TU owning static internal helpers & exported paired-.h definitions.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   [MIN/REQ] TU State Guard    : Static internal rev & batch-corridor validator over .rodata.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Batch Fallback    : Static C99 restrict 3-param batch normalizer over .rodata.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Exported Contract : External-linkage omni_template_step_batch fulfilling .h seam.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Y=Body TU boundary free of Block 4 tests and Block 5 main().   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] TU-Private State & Corridor Guard | Z=0 INVARIANT GUARD ]-------------------------------------+ || [B.1] TU_GUARD  ||
// || | DOC: WHAT - Verifies TU-private .rodata state rev pin and batch bounds before internal helpers consume it.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Internal static helpers never leak symbols into the linker while catching corrupted state early.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines static predicate over Opening Block TU pins with zero magic literals.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Static Internal TU State Integrity Predicate ([MIN/REQ]) ]----------------------------------------- | || [B.1.1] GUARD   ||
// || | - - [ Group B.1.1.a: Read-Only TU State Validator ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * @brief Validate TU-private `.rodata` state revision pin and batch corridor bounds.
 * @param[in] st Borrowed TU state descriptor pointer (`OMNI_NULL` returns false).
 * @return True when rev matches `OMNI_TMPL_UNIT_REV_PIN` and `batch_cap` sits in `[MIN..MAX]`;
 *   false maps to `OMNI_TEMPLATE_ERR_NULL_PTR` (`0x0F01`) or `OMNI_TEMPLATE_ERR_REV_MISMATCH`.
 */                                                                                                                  // | || [B.1.1] DOC_ST  ||
static bool                                                                                                          // | || [B.1.1] RET_ST  ||
omni_tmpl_unit_state_valid(const omnicode_template_unit_state_t *st) {                                               // | || [B.1.1] FN_ST   ||
  if (st == OMNI_NULL) {                                                                                             // | || [B.1.1] NULL_CK ||
    return false;                                                                                                    // | || [B.1.1] NULL_RT ||
  }                                                                                                                  // | || [B.1.1] NULL_EN ||
  return (st->rev_tag == OMNI_TMPL_UNIT_REV_PIN)                                                                     // | || [B.1.1] REV_CHK ||
      && (st->batch_cap >= OMNI_TMPL_UNIT_MIN_BATCH)                                                                 // | || [B.1.1] MIN_CHK ||
      && (st->batch_cap <= OMNI_TMPL_UNIT_MAX_BATCH);                                                              // ==| || [B.1.1] MAX_CHK ||
}                                                                                                                    // | || [B.1.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> TU-Private C99 Restrict Batch Normalizer | Z=0 FALLBACK FLOOR ]-----------------------------+ || [B.2] CLAMP     ||
// || | DOC: WHAT - Resolves requested item count against TU .rodata fallback and MIN..MAX corridor into caller sink.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Uses native ISO C99 restrict pointers inside pure .c code so non-aliasing contracts are explicit.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 returns PROCEED for explicit valid count, AWAIT when 0 falls back, ROLLBACK on ceiling breach.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Static Three-Parameter C99 Restrict Batch Clamper ([STD]) ]---------------------------------------- | || [B.2.1] CLAMP   ||
// || | - - [ Group B.2.1.a: Non-Aliasing Stack Batch Normalizer ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * @brief Resolve a caller work-item batch against TU-private .rodata fallback and bounds.
 * @param[in] requested_items Caller work-item count (0 selects unit_st->batch_cap fallback).
 * @param[in] unit_st Non-aliasing pointer to TU-private read-only fallback state descriptor.
 * @param[out] out_clamped Non-null, non-aliasing destination for resolved batch item count.
 * @return OMNI_TMPL_PROCEED (+1) explicit, AWAIT (0) fallback, or ROLLBACK (-1) on null sink
 *   (`OMNI_TEMPLATE_ERR_NULL_PTR`) or batch corridor breach (`OMNI_TEMPLATE_ERR_CORRIDOR`).
 */                                                                                                                  // | || [B.2.1] DOC_CLM ||
static enum omnicode_template_status                                                                                 // | || [B.2.1] RET_CLM ||
omni_tmpl_unit_clamp_batch(                                                                                          // | || [B.2.1] FN_CLM  ||
    uint32_t requested_items,                                                                                        // | || [B.2.1] P_REQ   ||
    const omnicode_template_unit_state_t *restrict unit_st,                                                          // | || [B.2.1] P_ST    ||
    uint32_t *restrict out_clamped                                                                                   // | || [B.2.1] P_OUT   ||
) {                                                                                                                  // | || [B.2.1] FN_OPEN ||
  if (!omni_tmpl_unit_state_valid(unit_st) || (out_clamped == OMNI_NULL)) {                                          // | || [B.2.1] ARG_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.2.1] ARG_BAD ||
  }                                                                                                                  // | || [B.2.1] ARG_END ||
  if (requested_items == OMNI_U_CONST(0)) {                                                                          // | || [B.2.1] ZERO_CK ||
    *out_clamped = unit_st->batch_cap;                                                                               // | || [B.2.1] FLB_WRT ||
    return OMNI_TMPL_AWAIT;                                                                                        // ==| || [B.2.1] FLB_RET ||
  }                                                                                                                  // | || [B.2.1] ZERO_EN ||
  if ((requested_items < OMNI_TMPL_UNIT_MIN_BATCH)                                                                   // | || [B.2.1] MIN_CHK ||
      || (requested_items > OMNI_TMPL_UNIT_MAX_BATCH)) {                                                             // | || [B.2.1] MAX_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.2.1] COR_BAD ||
  }                                                                                                                  // | || [B.2.1] COR_END ||
  *out_clamped = requested_items;                                                                                    // | || [B.2.1] EXP_WRT ||
  return OMNI_TMPL_PROCEED;                                                                                        // ==| || [B.2.1] EXP_RET ||
}                                                                                                                    // | || [B.2.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Exported Paired-Header Contract Definition | Z=0 PROTOCOL SURFACE ]---------------------------+ || [B.3] EXPORT    ||
// || | DOC: WHAT - Implements the external-linkage omni_template_step_batch symbol declared in paired body_block.h.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Exports only the header-declared ABI while composing paired .h validation with private TU state.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 validates caller cfg via .h guard, then delegates batch clamping to static B.2.1 cleanly.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: External-Linkage Paired Batch Step Implementation ([STD]) ]---------------------------------------- | || [B.3.1] STEP    ||
// || | - - [ Group B.3.1.a: Exported Paired-Header Contract Function ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * @brief Clamp a batch request against paired header config and TU .rodata survival fallback.
 * @param[in] cfg Caller-validated configuration record pointer (must not be OMNI_NULL).
 * @param[in] requested_items Caller work-item count (0 selects TU .rodata ideal batch fallback).
 * @param[out] out_clamped Non-null, non-aliasing sink receiving the bounded item count.
 * @return OMNI_TMPL_PROCEED (+1) explicit, AWAIT (0) fallback, or ROLLBACK (-1) on null/rev
 *   (`0x0F01`/`0x0F02`) or corridor breach (`OMNI_TEMPLATE_ERR_CORRIDOR`).
 */                                                                                                                  // | || [B.3.1] DOC_STP ||
enum omnicode_template_status                                                                                        // | || [B.3.1] RET_STP ||
omni_template_step_batch(                                                                                            // | || [B.3.1] FN_STP  ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [B.3.1] P_CFG   ||
    uint32_t requested_items,                                                                                        // | || [B.3.1] P_REQ   ||
    uint32_t *OMNI_RESTRICT out_clamped                                                                              // | || [B.3.1] P_OUT   ||
) {                                                                                                                  // | || [B.3.1] FN_OPEN ||
  if (omni_template_validate_cfg(cfg) != OMNI_TMPL_PROCEED) {                                                        // | || [B.3.1] HDR_VAL ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.3.1] HDR_BAD ||
  }                                                                                                                  // | || [B.3.1] HDR_END ||
  return omni_tmpl_unit_clamp_batch(requested_items, &k_omni_tmpl_unit_fallback, out_clamped);                     // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps private helper routines locked inside this C file and publishes only the clean   : || [B.4] HUMAN     ||
// ||   :   contract function promised by its paired header, leaving tests for Block 4 and startup for Block 5.         : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Organizes static TU guards, C99 restrict batch clampers & exported ABI symbols   : || [B.4] INTERMED  ||
// ||   :   into 4-level Subsection->Group rooms under dotted `c_body.unit` classification cleanly.                     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure ISO C99..C23 TU Y-Space using static internal linkage, native      : || [B.4] ENGINE    ||
// ||   :   restrict sinks, .rodata fallback consumption, zero magic literals, and 1:1 ABI lock with paired .h.         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_body.unit | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true     : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3          : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
