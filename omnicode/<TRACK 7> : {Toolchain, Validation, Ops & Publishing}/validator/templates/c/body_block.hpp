// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure C++17..23 Protocols Over Static X    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Validate | [B.2] Fallback & Resolve | [B.3] Dispatch & Seam | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=cpp_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]------+ || [B.0] ORG CHART ||
// || | - [class]  cpp_header : Native C++17..C++23 freestanding header cogs (-fno-exceptions -fno-rtti) & .cpp seam.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Validate Config    : Pure constexpr reference ABI & corridor guard over POD config (B.1.1).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Normalize/Resolve  : Elastic normalizer (B.2.1) & 3-param if-constexpr resolver (B.2.2).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Dispatch & TU Seam : Pure T4 status selector (B.3.1) & paired .cpp batch prototype (B.3.2).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Y=Body protocol boundary before Z=(Audit+Closing) verification/exec.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// || | DOC: WHAT - Confirms caller POD config reference matches immutable ABI rev and Block 2 corridor bounds.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Non-null C++ references eliminate null branches while rejecting stale revisions at compile/runtime. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines pure [[nodiscard]] constexpr noexcept guard over Block 2 inline constexpr constants.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Null Reference ABI Revision & Corridor Guard ]------------------------------------------------- | || [B.1.1] GUARD   ||
/** @brief Validate config ref rev and bounds. @param[in] cfg Config ref. @return T4 status. */                      // | || [B.1.1] DOC_VAL ||
[[nodiscard]] constexpr Status validate_config(const Config& cfg) noexcept {                                         // | || [B.1.1] FN_VAL  ||
  if (cfg.version_tag != kInterfaceRev) {                                                                          // ==| || [B.1.1] REV_PIN ||
    return Status::kRollback;                                                                                        // | || [B.1.1] REV_RT  ||
  }                                                                                                                  // | || [B.1.1] REV_EN  ||
  if ((cfg.flags < kFallbackMinCap) || (cfg.flags > kMaxCap)) {                                                      // | || [B.1.1] COR_CK  ||
    return Status::kRollback;                                                                                        // | || [B.1.1] COR_RT  ||
  }                                                                                                                  // | || [B.1.1] COR_EN  ||
  return Status::kProceed;                                                                                           // | || [B.1.1] OK_RET  ||
}                                                                                                                    // | || [B.1.1] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization & Provenance Resolver | Z=0 FALLBACK FLOOR ]-----------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Applies elastic MIN/IDEAL rungs (B.2.1) and resolves config + provenance via references (B.2.2).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero-heap C++ uses non-null output references and if constexpr so provenance stays compile-trace.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 returns stack POD; B.2.2 takes 3 params (const ptr + 2 refs) with multi-line clangd doc win.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Owned Constexpr Elastic Fallback Normalizer (MIN / IDEAL Tier) ]----------------------------- | || [B.2.1] NORM    ||
/** @brief Normalize config with elastic tier. @param[in] raw_cfg Optional ptr. @return Config. */                   // | || [B.2.1] DOC_NRM ||
[[nodiscard]] constexpr Config normalize_config(const Config* raw_cfg) noexcept {                                    // | || [B.2.1] FN_NRM  ||
  constexpr std::uint32_t kTargetCap = (kElasticTier > 0U) ? kBufferCap : kFallbackMinCap;                           // | || [B.2.1] TRG_CAP ||
  const bool has_rev = (raw_cfg != nullptr) && (raw_cfg->version_tag != 0U);                                         // | || [B.2.1] HAS_REV ||
  const bool has_cap = (raw_cfg != nullptr) && (raw_cfg->flags != 0U);                                               // | || [B.2.1] HAS_CAP ||
  const std::uint32_t rev = has_rev ? raw_cfg->version_tag : kInterfaceRev;                                        // ==| || [B.2.1] REV_DFL ||
  const std::uint32_t cap = has_cap ? raw_cfg->flags : kTargetCap;                                                   // | || [B.2.1] CAP_DFL ||
  return Config{rev, cap};                                                                                           // | || [B.2.1] RET_OUT ||
}                                                                                                                    // | || [B.2.1] FN_END  ||
// || | ---[ B.2.2: Three-Parameter Reference Out-Sink Config & Provenance Resolver ]---------------------------------- | || [B.2.2] RESOLVE ||
/**
 * @brief Resolve active POD config and provenance tag into caller-owned stack references.
 * @param[in] raw_cfg Optional caller config override pointer (nullptr selects fallback rung).
 * @param[out] out_cfg Destination reference receiving the normalized 8B POD config.
 * @param[out] out_src Destination reference receiving fallback/config/data provenance.
 * @return Status::kProceed (+1) for valid explicit data, kAwait (0) fallback, kRollback (-1).
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
[[nodiscard]] constexpr Status resolve_config(                                                                       // | || [B.2.2] FN_RES  ||
    const Config* raw_cfg,                                                                                           // | || [B.2.2] P_RAW   ||
    Config& out_cfg,                                                                                                 // | || [B.2.2] P_OUT   ||
    Source& out_src                                                                                                  // | || [B.2.2] P_SRC   ||
) noexcept {                                                                                                         // | || [B.2.2] FN_BODY ||
  const bool explicit_cfg =                                                                                          // | || [B.2.2] EXP_DCL ||
      (raw_cfg != nullptr) && (raw_cfg->version_tag != 0U) && (raw_cfg->flags != 0U);                                // | || [B.2.2] EXP_CHK ||
  const Config norm = normalize_config(raw_cfg);                                                                     // | || [B.2.2] NRM_RUN ||
  out_cfg = norm;                                                                                                    // | || [B.2.2] WRT_CFG ||
  if (explicit_cfg) {                                                                                                // | || [B.2.2] SRC_IF  ||
    out_src = Source::kData;                                                                                         // | || [B.2.2] SRC_DAT ||
  } else if constexpr (kCfgInjected) {                                                                               // | || [B.2.2] SRC_EL1 ||
    out_src = Source::kConfig;                                                                                       // | || [B.2.2] SRC_CFG ||
  } else {                                                                                                           // | || [B.2.2] SRC_EL2 ||
    out_src = Source::kFallback;                                                                                     // | || [B.2.2] SRC_FLB ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (validate_config(norm) != Status::kProceed) {                                                                   // | || [B.2.2] VAL_CHK ||
    return Status::kRollback;                                                                                        // | || [B.2.2] VAL_BAD ||
  }                                                                                                                  // | || [B.2.2] VAL_EN  ||
  if constexpr (kElasticTier > 0U) {                                                                                 // | || [B.2.2] TIR_CHK ||
    return explicit_cfg ? Status::kProceed : Status::kAwait;                                                       // ==| || [B.2.2] T4_OUT  ||
  } else {                                                                                                           // | || [B.2.2] TIR_EL  ||
    return Status::kAwait;                                                                                         // ==| || [B.2.2] T4_DEG  ||
  }                                                                                                                  // | || [B.2.2] TIR_EN  ||
}                                                                                                                    // | || [B.2.2] FN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch & Paired Translation-Unit Prototype | Z=0 PROTOCOL SURFACE ]-----------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Computes quad-state T4 status (B.3.1) and declares the paired .cpp batch prototype (B.3.2).         | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps O(1) constexpr checks inline while isolating out-of-line TU work inside paired body_block.cpp.| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.2.2 cleanly; B.3.2 declares noexcept step_batch defined in paired .cpp unit.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State T4 Protocol Selector ]------------------------------------------------------------------ | || [B.3.1] SELECT  ||
/** @brief Evaluate T4 verdict over config. @param[in] raw_cfg Optional ptr. @return T4 status. */                   // | || [B.3.1] DOC_PRO ||
[[nodiscard]] constexpr Status protocol_status(const Config* raw_cfg) noexcept {                                     // | || [B.3.1] FN_PRO  ||
  Config resolved{kInterfaceRev, kBufferCap};                                                                        // | || [B.3.1] CFG_LOC ||
  Source src = Source::kFallback;                                                                                    // | || [B.3.1] SRC_LOC ||
  return resolve_config(raw_cfg, resolved, src);                                                                   // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] FN_END  ||
// || | ---[ B.3.2: External Paired Translation-Unit Batch Prototype (Implemented in .cpp) ]--------------------------- | || [B.3.2] TU_SEAM ||
/**
 * @brief Clamp a batch request against paired config and TU .rodata limits (defined in .cpp).
 * @param[in] cfg Caller-validated configuration record reference.
 * @param[in] requested_items Caller work-item count (0 selects TU fallback ideal batch).
 * @param[out] out_clamped Destination reference receiving the bounded item count.
 * @return Status::kProceed (+1) on explicit match, kAwait (0) fallback, kRollback (-1) fault.
 */                                                                                                                  // | || [B.3.2] DOC_STP ||
[[nodiscard]] Status step_batch(                                                                                     // | || [B.3.2] FN_STP  ||
    const Config& cfg,                                                                                               // | || [B.3.2] P_CFG   ||
    std::uint32_t requested_items,                                                                                   // | || [B.3.2] P_REQ   ||
    std::uint32_t& out_clamped                                                                                       // | || [B.3.2] P_OUT   ||
) noexcept;                                                                                                          // | || [B.3.2] END_STP ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Runs fast compile-time checks in the header with non-null references so bad pointers   : || [B.4] HUMAN     ||
// ||   :   cannot sneak in, and hands heavier batch work off cleanly to the paired .cpp implementation file.           : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure C++17..C++23 Y-Space over Static X under -fno-exceptions -fno-rtti : || [B.4] ENGINE    ||
// ||   :   using if constexpr, multi-line /** */ clangd windows, zero magic literals & 1:1 .hpp -> .cpp seam parity.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=cpp_header | archetype=operational | subsystems=3 | zero_heap=true | no_leak=true        : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
