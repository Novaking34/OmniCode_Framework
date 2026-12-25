// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure C99..C23 Protocols Over Static X     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Validate | [B.2] Fallback & Resolve | [B.3] Dispatch & Seam | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_body.header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]---+ || [B.0] ORG CHART ||
// || | - [class]  c_body.header : Freestanding polyglot C99..C23 + C++11..C++23 leaf cogs & optional paired .c seam.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   [MIN/REQ] Validate Cfg      : Pure read-only ABI rev guard over Block 2 POD config (B.1.1).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Normalize/Resolve : Elastic normalizer (B.2.1) & 4-state sink resolver (B.2.2).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Dispatch & TU Seam: Pure T4 selector (B.3.1) & [OPT/EXT: paired_tu] proto (B.3.2). | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY & Gate: Y=Body protocol boundary before Z=(Audit+Closing) verification.| || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// || | DOC: WHAT - Confirms caller POD config matches immutable interface rev before downstream work proceeds.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejecting null or stale ABI tags upfront keeps uncalibrated overrides out of pure Y-Space cogs.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines pure OMNI_NODISCARD static inline guard using OMNI_NULL and Block 2 rev pin only.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Mutating Pointer & ABI Revision Guard ([MIN/REQ]) ]-------------------------------------------- | || [B.1.1] GUARD   ||
// || | - - [ Group B.1.1.a: Read-Only ABI Revision Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * @brief Validate caller POD configuration pointer and immutable Rev 5 ABI pin.
 * @param[in] cfg Borrowed configuration record pointer to verify (non-null required).
 * @return OMNI_TMPL_PROCEED (+1) on match, or OMNI_TMPL_ROLLBACK (-1) on null
 *   (`OMNI_TEMPLATE_ERR_NULL_PTR`) or stale rev (`OMNI_TEMPLATE_ERR_REV_MISMATCH`).
 */                                                                                                                  // | || [B.1.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [B.1.1] RET_VAL ||
omni_template_validate_cfg(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_VAL  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.1] NULL_CK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.1.1] NULL_RT ||
  }                                                                                                                  // | || [B.1.1] NULL_EN ||
  if (cfg->version_tag != OMNI_TEMPLATE_INTERFACE_REV) {                                                           // ==| || [B.1.1] REV_PIN ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.1.1] REV_RT  ||
  }                                                                                                                  // | || [B.1.1] REV_EN  ||
  return OMNI_TMPL_PROCEED;                                                                                          // | || [B.1.1] OK_RET  ||
}                                                                                                                    // | || [B.1.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization & Provenance Resolver | Z=0 FALLBACK FLOOR ]-----------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Applies elastic MIN/IDEAL rungs (B.2.1) and resolves config + 4-state provenance in sinks (B.2.2).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero-heap C uses caller-owned non-aliasing sinks so fallback, config & data stay 100% traceable.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 returns stack POD; B.2.2 validates once before writing sinks & sets 2-bit SRC_CONFIG_DATA.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Owned Elastic Fallback Normalizer (MIN / IDEAL Tier) ([MIN/REQ]) ]--------------------------- | || [B.2.1] NORM    ||
// || | - - [ Group B.2.1.a: Elastic Tier Capacity Normalizer ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * @brief Normalize optional caller config against Block 2 elastic MIN/IDEAL fallback rungs.
 * @param[in] cfg Optional caller config override pointer (OMNI_NULL selects fallback defaults).
 * @return Zero-heap stack `omnicode_template_cfg_t` populated from caller values or O.4 rungs.
 */                                                                                                                  // | || [B.2.1] DOC_NRM ||
OMNI_NODISCARD static inline omnicode_template_cfg_t                                                                 // | || [B.2.1] RET_NRM ||
omni_template_normalize_cfg(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                      // | || [B.2.1] FN_NRM  ||
  omnicode_template_cfg_t out;                                                                                       // | || [B.2.1] OUT_DCL ||
#if (OMNI_TEMPLATE_ELASTIC_TIER > 0)                                                                                 // | || [B.2.1] TIER_HI ||
  const uint32_t target_cap = (uint32_t)OMNI_TEMPLATE_BUFFER_CAP;                                                    // | || [B.2.1] IDL_CAP ||
#else                                                                                                                // | || [B.2.1] TIER_LO ||
  const uint32_t target_cap = (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP;                                              // | || [B.2.1] MIN_CAP ||
#endif                                                                                                               // | || [B.2.1] TIER_EN ||
  out.version_tag = (cfg != OMNI_NULL && cfg->version_tag != OMNI_U_CONST(0))                                        // | || [B.2.1] REV_EXP ||
      ? cfg->version_tag : (uint32_t)OMNI_TEMPLATE_INTERFACE_REV;                                                  // ==| || [B.2.1] REV_DFL ||
  out.flags = (cfg != OMNI_NULL && cfg->flags != OMNI_U_CONST(0)) ? cfg->flags : target_cap;                         // | || [B.2.1] CAP_DFL ||
  return out;                                                                                                        // | || [B.2.1] RET_OUT ||
}                                                                                                                    // | || [B.2.1] FN_END  ||
// || | ---[ B.2.2: Three-Parameter Non-Aliasing Out-Sink Config & 4-State Provenance Resolver ([STD]) ]--------------- | || [B.2.2] RESOLVE ||
// || | - - [ Group B.2.2.a: Atomic Validate-Before-Write Sink & 2-Bit Provenance Latch ] - - - - - - - - - - - - - -   | || [GRP] B.2.2.a   ||
/**
 * @brief Resolve active POD config and 4-state provenance tag into caller-owned stack sinks.
 * @param[in] raw_cfg Optional caller config override pointer (OMNI_NULL selects fallback rung).
 * @param[out] out_cfg Non-null, non-aliasing destination for normalized 8B POD config.
 * @param[out] out_src Non-null, non-aliasing destination for 4-state provenance (0..3).
 * @return OMNI_TMPL_PROCEED (+1) explicit data, AWAIT (0) fallback, or ROLLBACK (-1) on null sink
 *   (`OMNI_TEMPLATE_ERR_NULL_PTR`), bad rev (`0x0F02`), or corridor breach (`0x0F03`).
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [B.2.2] RET_RES ||
omni_template_resolve_cfg(                                                                                           // | || [B.2.2] FN_RES  ||
    const omnicode_template_cfg_t *raw_cfg,                                                                          // | || [B.2.2] P_RAW   ||
    omnicode_template_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.2.2] P_OUT   ||
    omnicode_template_source_t *OMNI_RESTRICT out_src                                                                // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  const bool explicit_cfg = (raw_cfg != OMNI_NULL) && (raw_cfg->version_tag != OMNI_U_CONST(0))                      // | || [B.2.2] EXP_CHK ||
      && (raw_cfg->flags != OMNI_U_CONST(0));                                                                        // | || [B.2.2] EXP_FLG ||
  omnicode_template_cfg_t norm;                                                                                      // | || [B.2.2] NRM_VAR ||
  omnicode_template_source_t src;                                                                                    // | || [B.2.2] SRC_VAR ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [B.2.2] SINK_CK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.2.2] SINK_RT ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  norm = omni_template_normalize_cfg(raw_cfg);                                                                       // | || [B.2.2] NRM_RUN ||
  if (omni_template_validate_cfg(&norm) != OMNI_TMPL_PROCEED) {                                                      // | || [B.2.2] VAL_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.2.2] VAL_BAD ||
  }                                                                                                                  // | || [B.2.2] VAL_EN  ||
  if ((norm.flags < (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                        // | || [B.2.2] MIN_CHK ||
      || (norm.flags > (uint32_t)OMNI_TEMPLATE_MAX_CAP)) {                                                           // | || [B.2.2] MAX_CHK ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | || [B.2.2] COR_BAD ||
  }                                                                                                                  // | || [B.2.2] COR_EN  ||
  if (explicit_cfg) {                                                                                                // | || [B.2.2] SRC_IF  ||
#if (OMNI_TEMPLATE_CFG_INJECTED > 0)                                                                                 // | || [B.2.2] EX_INJ1 ||
    src = OMNI_TMPL_SRC_CONFIG_DATA;                                                                                 // | || [B.2.2] SRC_CD  ||
#else                                                                                                                // | || [B.2.2] EX_INJ0 ||
    src = OMNI_TMPL_SRC_DATA;                                                                                        // | || [B.2.2] SRC_DAT ||
#endif                                                                                                               // | || [B.2.2] EX_INJE ||
  } else {                                                                                                           // | || [B.2.2] SRC_EL  ||
#if (OMNI_TEMPLATE_CFG_INJECTED > 0)                                                                                 // | || [B.2.2] INJ_IF  ||
    src = OMNI_TMPL_SRC_CONFIG;                                                                                      // | || [B.2.2] SRC_CFG ||
#else                                                                                                                // | || [B.2.2] INJ_EL  ||
    src = OMNI_TMPL_SRC_FALLBACK;                                                                                    // | || [B.2.2] SRC_FLB ||
#endif                                                                                                               // | || [B.2.2] INJ_EN  ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  *out_cfg = norm;                                                                                                   // | || [B.2.2] WRT_CFG ||
  *out_src = src;                                                                                                    // | || [B.2.2] WRT_SRC ||
#if (OMNI_TEMPLATE_ELASTIC_TIER > 0)                                                                                 // | || [B.2.2] TIR_CHK ||
  return explicit_cfg ? OMNI_TMPL_PROCEED : OMNI_TMPL_AWAIT;                                                       // ==| || [B.2.2] T4_OUT  ||
#else                                                                                                                // | || [B.2.2] TIR_EL  ||
  return OMNI_TMPL_AWAIT;                                                                                          // ==| || [B.2.2] T4_DEG  ||
#endif                                                                                                               // | || [B.2.2] TIR_EN  ||
}                                                                                                                    // | || [B.2.2] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch & Paired Translation-Unit Prototype | Z=0 PROTOCOL SURFACE ]-----------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Computes quad-state T4 status (B.3.1) and declares optional paired .c batch prototype (B.3.2).      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps O(1) header predicates freestanding while marking paired .c TU prototypes cleanly [OPT/EXT].  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.2.2 cleanly; B.3.2 exposes optional extern prototype for paired body_block.c.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State T4 Protocol Selector ([MIN/REQ]) ]------------------------------------------------------ | || [B.3.1] SELECT  ||
// || | - - [ Group B.3.1.a: Single-Pass Protocol Status Composer ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * @brief Evaluate quad-state T4 protocol status over an optional caller configuration pointer.
 * @param[in] cfg Optional borrowed config pointer (OMNI_NULL selects survival fallback rung).
 * @return OMNI_TMPL_PROCEED (+1), AWAIT (0 fallback), or ROLLBACK (-1) on rev/corridor fault
 *   (`OMNI_TEMPLATE_ERR_REV_MISMATCH` / `OMNI_TEMPLATE_ERR_CORRIDOR`).
 */                                                                                                                  // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | || [B.3.1] RET_PRO ||
omni_template_protocol_status(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [B.3.1] FN_PRO  ||
  omnicode_template_cfg_t resolved;                                                                                  // | || [B.3.1] CFG_LOC ||
  omnicode_template_source_t src;                                                                                    // | || [B.3.1] SRC_LOC ||
  return omni_template_resolve_cfg(cfg, &resolved, &src);                                                          // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] FN_END  ||
// || | ---[ B.3.2: External Paired Translation-Unit Batch Prototype ([OPT/EXT: paired_tu]) ]-------------------------- | || [B.3.2] TU_SEAM ||
// || | - - [ Group B.3.2.a: Optional Paired .c Unit Extern Contract ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.2.a   ||
/**
 * @brief Clamp a batch request against paired config and TU .rodata limits (defined in .c unit).
 * @param[in] cfg Caller-validated configuration record pointer (must not be OMNI_NULL).
 * @param[in] requested_items Caller work-item count (0 selects TU fallback ideal batch).
 * @param[out] out_clamped Non-null, non-aliasing sink receiving the bounded item count.
 * @return OMNI_TMPL_PROCEED (+1) on explicit match, AWAIT (0) on fallback, ROLLBACK (-1) on fault.
 */                                                                                                                  // | || [B.3.2] DOC_STP ||
OMNI_NODISCARD enum omnicode_template_status                                                                         // | || [B.3.2] RET_STP ||
omni_template_step_batch(                                                                                            // | || [B.3.2] FN_STP  ||
    const omnicode_template_cfg_t *cfg,                                                                              // | || [B.3.2] P_CFG   ||
    uint32_t requested_items,                                                                                        // | || [B.3.2] P_REQ   ||
    uint32_t *OMNI_RESTRICT out_clamped                                                                              // | || [B.3.2] P_OUT   ||
) OMNI_NOEXCEPT;                                                                                                     // | || [B.3.2] END_STP ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps fast self-contained checks in the header, writes validated outputs safely into   : || [B.4] HUMAN     ||
// ||   :   caller memory without heap allocation, and leaves heavy implementation code to an optional paired .c file.  : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Uses single-pass validate-before-write sinks, 4-state provenance (0..3), and     : || [B.4] INTERMED  ||
// ||   :   4-level Subsection->Group rooms with `[OPT/EXT: paired_tu]` clearly marked for pure header-only leaves.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure Y-Space over Static X using OMNI_RESTRICT sinks, multi-line /** */ : || [B.4] ENGINE    ||
// ||   :   clangd windows, zero magic literals, and a clean .h -> .c prototype seam before Block 4/5 verification.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_body.header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true   : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=5 | groups=5          : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
