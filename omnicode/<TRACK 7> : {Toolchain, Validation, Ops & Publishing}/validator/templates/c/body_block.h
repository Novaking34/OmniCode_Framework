// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Protocols Over Opening Context       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Validate Cfg | [B.2] Fallback Floor | [B.3] Dispatch | [B.4] WHY & Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.N) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   validate_cfg   : Structural guard validating Block 2 POD config against O.3/O.4 pins.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> normalize_cfg  : Elastic fallback normalizer applying O.4 IDEAL or MIN degradation rung.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   select_status  : Cohesive pure protocol selector translating state to 4-state T4 verdict.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Y=Body protocol boundary before Z=(Audit+Closing) verification/exec.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// ||   + - [ DOC: Non-Mutating Input & Floor Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Confirms any data-driven config matches our header version before using it.                         : ||                 ||
// ||   : Systems : Pure read-only predicate using OMNI_NULL and O.3 pins; zero magic numbers, zero heap, zero exec.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Validate caller configuration against Block 2 ABI revision and bounds. */                                 // | ||                 ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | ||                 ||
omni_template_validate_cfg(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                       // | ||                 ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1] NULL_CHK  ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | ||                 ||
  }                                                                                                                  // | ||                 ||
  if (cfg->version_tag != OMNI_TEMPLATE_INTERFACE_REV) {                                                           // ==| || [B.1] REV_PIN   ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | ||                 ||
  }                                                                                                                  // | ||                 ||
  return OMNI_TMPL_PROCEED;                                                                                          // | ||                 ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization Protocol | Z=0 FALLBACK FLOOR ]------------------------------+ || [B.2] NORMALIZE ||
// ||   + - [ DOC: Data-Driven Override vs. Elastic MIN/IDEAL Rungs ] - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Fills missing settings using IDEAL capacity normally or degrades to safe MIN capacity on fallback.  : ||                 ||
// ||   : Systems : Copies caller POD config or defaults to BUFFER_CAP (TIER>0) / FALLBACK_MIN_CAP (TIER<=0) safely.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Normalize data-driven template config using elastic MIN/IDEAL rungs cleanly. */                           // | ||                 ||
OMNI_NODISCARD static inline omnicode_template_cfg_t                                                                 // | ||                 ||
omni_template_normalize_cfg(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                      // | ||                 ||
  omnicode_template_cfg_t out;                                                                                       // | ||                 ||
#if (OMNI_TEMPLATE_ELASTIC_TIER > 0)                                                                                 // | || [B.2] TIER_HI   ||
  const uint32_t target_cap = (uint32_t)OMNI_TEMPLATE_BUFFER_CAP;                                                    // | || [B.2] IDEAL_DFL ||
#else                                                                                                                // | || [B.2] TIER_LO   ||
  const uint32_t target_cap = (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP;                                              // | || [B.2] MIN_FLOOR ||
#endif                                                                                                               // | ||                 ||
  out.version_tag = (cfg != OMNI_NULL && cfg->version_tag != OMNI_U_CONST(0))                                        // | ||                 ||
      ? cfg->version_tag : (uint32_t)OMNI_TEMPLATE_INTERFACE_REV;                                                  // ==| || [B.2] REV_DFLT  ||
  out.flags = (cfg != OMNI_NULL && cfg->flags != OMNI_U_CONST(0)) ? cfg->flags : target_cap;                         // | || [B.2] CAP_DFLT  ||
  return out;                                                                                                        // | ||                 ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch Readiness | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// ||   + - [ DOC: Quad-State Protocol Selection Without Entrypoints ] - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Returns PROCEED (+1), AWAIT (0 fallback/degrade), or ROLLBACK (-1) without platform syscalls.       : ||                 ||
// ||   : Systems : Pure Y-Space protocol composition over O.4 MIN..MAX envelope; runtime defers to Z=(4+5).            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Compute pure T4 validation verdict from caller config and O.4 capacity corridor. */                       // | ||                 ||
OMNI_NODISCARD static inline enum omnicode_template_status                                                           // | ||                 ||
omni_template_protocol_status(const omnicode_template_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | ||                 ||
  const bool explicit_cfg = (cfg != OMNI_NULL) && (cfg->version_tag != OMNI_U_CONST(0))                              // | || [B.3] EXPLICIT  ||
      && (cfg->flags != OMNI_U_CONST(0));                                                                            // | || [B.3] EXP_FLAGS ||
  const omnicode_template_cfg_t norm = omni_template_normalize_cfg(cfg);                                             // | || [B.3] COMPOSE   ||
  if (omni_template_validate_cfg(&norm) != OMNI_TMPL_PROCEED) {                                                      // | ||                 ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | ||                 ||
  }                                                                                                                  // | ||                 ||
  if ((norm.flags < (uint32_t)OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                        // | || [B.3] MIN_CHK   ||
      || (norm.flags > (uint32_t)OMNI_TEMPLATE_MAX_CAP)) {                                                           // | || [B.3] MAX_CHK   ||
    return OMNI_TMPL_ROLLBACK;                                                                                       // | ||                 ||
  }                                                                                                                  // | ||                 ||
#if (OMNI_TEMPLATE_ELASTIC_TIER > 0)                                                                                 // | || [B.3] TIER_GATE ||
  return explicit_cfg ? OMNI_TMPL_PROCEED : OMNI_TMPL_AWAIT;                                                       // ==| || [B.3] T4_SELECT ||
#else                                                                                                                // | ||                 ||
  (void)explicit_cfg;                                                                                                // | || [B.3] SILENCE   ||
  return OMNI_TMPL_AWAIT;                                                                                          // ==| || [B.3] T4_DEG    ||
#endif                                                                                                               // | ||                 ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps pure reusable functions cleanly in Block 3 using Opening limits instead of raw   : || [B.4] HUMAN     ||
// ||   :   numbers, while tests stay in Block 4 and startup execution stays in Block 5.                                : ||                 ||
// ||   : For Systems Programmers & Architects: Establishes Y (Body) as pure protocol space consuming Static X          : || [B.4] ENGINE    ||
// ||   :   (Meta+Open) fallback bounds without static_assert verification (Block 4) or execution entrypoints (Block 5).: ||                 ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
