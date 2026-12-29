// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Split-Guard Leaf Routing & DAG Protocols  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Re-Entrant Router | [B.2] DAG & Config | [B.3] Selector | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Sub-Orchestrator Map (class=c_body.sub_orchestrator | B.0 -> B.1..B.4) | Z=0 NAV ]----+ || [B.0] ORG CHART ||
// || | - [class]  c_body.sub_orchestrator : Re-entrant leaf router + once-guarded DAG & config protocols (B.1..B.3).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   [MIN/REQ] Re-Entrant Router : Selective #include routing (B.1.1) & ACTIVE_MASK (B.1.2).      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     DAG & Resolver    : Coherent DAG mask validator (B.2.1) & 4-state sink (B.2.2).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Protocol Selector : Pure T4 status selector over active mask & config (B.3.1).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY & Gate: Y=Body facade boundary before Block 4 O(frontier) audit bench. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Re-Entrant Selective Leaf Routing & Active Mask Synthesis | Z=0 ROUTER ]----------------------+ || [B.1] ROUTER    ||
// || | DOC: WHAT - Routes requested leaf headers via __has_include, updates ACTIVE_MASK & resets caller NEED_MASK.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Remains intentionally unguarded by BODY_H so later includes can add more leaves into the same TU.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 probes requested leaf headers; B.1.2 rebuilds OMNI_SUB_ORCH_ACTIVE_MASK & undefs NEED_MASK.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Selective Re-Entrant Leaf Include Dispatch ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] DISPTCH ||
// || | - - [ Group B.1.1.a: Bitmask-Gated Leaf Inclusion & Presence Latches ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
#if ((OMNI_SUB_ORCH_NEED_MASK & OMNI_SUB_ORCH_BIT_LEAF0) != OMNI_U_CONST(0))                                         // | || [B.1.1] NEED_0  ||
#if defined(__has_include)                                                                                           // | || [B.1.1] HINC_0  ||
#if __has_include("omni_sub_orch_leaf0.h")                                                                           // | || [B.1.1] PRB_0   ||
#include "omni_sub_orch_leaf0.h"                                                                                     // | || [B.1.1] INC_0   ||
#endif                                                                                                               // | || [B.1.1] EPRB_0  ||
#endif                                                                                                               // | || [B.1.1] EHIN_0  ||
#ifndef OMNI_SUB_ORCH_HAVE_LEAF0                                                                                     // | || [B.1.1] IF_HV0  ||
/**
 * @brief Compile-time latch confirming concrete leaf 0 was routed into this translation unit.
 * @note Invariant: Set strictly to `OMNI_SUB_ORCH_BIT_LEAF0` once leaf 0 is included.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` tracks missing leaf latch bits.
 */                                                                                                                  // | || [B.1.1] DOC_HV0 ||
#define OMNI_SUB_ORCH_HAVE_LEAF0 OMNI_SUB_ORCH_BIT_LEAF0                                                             // | || [B.1.1] HV_0    ||
#endif /* OMNI_SUB_ORCH_HAVE_LEAF0 */                                                                                // | || [B.1.1] EHV_0   ||
#endif /* LEAF0 requested */                                                                                         // | || [B.1.1] ENEED_0 ||
#if ((OMNI_SUB_ORCH_NEED_MASK & OMNI_SUB_ORCH_BIT_LEAF1) != OMNI_U_CONST(0))                                         // | || [B.1.1] NEED_1  ||
#if defined(__has_include)                                                                                           // | || [B.1.1] HINC_1  ||
#if __has_include("omni_sub_orch_leaf1.h")                                                                           // | || [B.1.1] PRB_1   ||
#include "omni_sub_orch_leaf1.h"                                                                                     // | || [B.1.1] INC_1   ||
#endif                                                                                                               // | || [B.1.1] EPRB_1  ||
#endif                                                                                                               // | || [B.1.1] EHIN_1  ||
#ifndef OMNI_SUB_ORCH_HAVE_LEAF1                                                                                     // | || [B.1.1] IF_HV1  ||
/**
 * @brief Compile-time latch confirming concrete leaf 1 was routed into this translation unit.
 * @note Invariant: Set strictly to `OMNI_SUB_ORCH_BIT_LEAF1` once leaf 1 is included.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` tracks missing leaf latch bits.
 */                                                                                                                  // | || [B.1.1] DOC_HV1 ||
#define OMNI_SUB_ORCH_HAVE_LEAF1 OMNI_SUB_ORCH_BIT_LEAF1                                                             // | || [B.1.1] HV_1    ||
#endif /* OMNI_SUB_ORCH_HAVE_LEAF1 */                                                                                // | || [B.1.1] EHV_1   ||
#endif /* LEAF1 requested */                                                                                         // | || [B.1.1] ENEED_1 ||
// || | ---[ B.1.2: Active uint16_t Mask Synthesis & Re-Entrant Need-Mask Reset ([MIN/REQ]) ]-------------------------- | || [B.1.2] SYNTH   ||
// || | - - [ Group B.1.2.a: Cumulative Active Mask & Caller Request Cleanup ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.2.a   ||
#ifdef OMNI_SUB_ORCH_ACTIVE_MASK                                                                                     // | || [B.1.2] IF_ACT  ||
#undef OMNI_SUB_ORCH_ACTIVE_MASK                                                                                     // | || [B.1.2] UND_ACT ||
#endif /* OMNI_SUB_ORCH_ACTIVE_MASK */                                                                               // | || [B.1.2] EIF_ACT ||
#if defined(OMNI_SUB_ORCH_HAVE_LEAF0) && defined(OMNI_SUB_ORCH_HAVE_LEAF1)                                           // | || [B.1.2] BOTH_HV ||
/**
 * @brief Cumulative `uint16_t` mask of all leaves active in this TU (`LEAF0 | LEAF1`).
 * @note Invariant: Recomputed re-entrantly on every include pass; zero alien high bits.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on mask divergence from `MASK_ALL`.
 */                                                                                                                  // | || [B.1.2] DOC_A11 ||
#define OMNI_SUB_ORCH_ACTIVE_MASK (OMNI_SUB_ORCH_BIT_LEAF0 | OMNI_SUB_ORCH_BIT_LEAF1)                              // ==| || [PIN] ACT_ALL   ||
#elif defined(OMNI_SUB_ORCH_HAVE_LEAF0)                                                                              // | || [B.1.2] ONLY_0  ||
/**
 * @brief Cumulative `uint16_t` mask of leaves active in this TU (`LEAF0` only).
 * @note Invariant: Valid downward-DAG selective subset resting cleanly at `0:AWAIT`.
 * @note DAR: `[I-LANG-0104 | Tryte5 245/0xF5 Await]` on coherent partial-leaf activation.
 */                                                                                                                  // | || [B.1.2] DOC_A01 ||
#define OMNI_SUB_ORCH_ACTIVE_MASK OMNI_SUB_ORCH_BIT_LEAF0                                                            // | || [PIN] ACT_0     ||
#elif defined(OMNI_SUB_ORCH_HAVE_LEAF1)                                                                              // | || [B.1.2] ONLY_1  ||
/**
 * @brief Cumulative `uint16_t` mask of leaves active in this TU (`LEAF1` only).
 * @note Invariant: Rejected by `omni_sub_orch_mask_coherent` unless `LEAF0` is active.
 * @note DAR: `[E-LANG-0104 | Tryte5 249/0xF9 TrapBounds]` flags orphan leaf dependency.
 */                                                                                                                  // | || [B.1.2] DOC_A10 ||
#define OMNI_SUB_ORCH_ACTIVE_MASK OMNI_SUB_ORCH_BIT_LEAF1                                                            // | || [PIN] ACT_1     ||
#else                                                                                                                // | || [B.1.2] NONE_HV ||
/**
 * @brief Cumulative `uint16_t` mask of leaves active in this TU (empty subset `0`).
 * @note Invariant: Zero leaves activated; fails closed when callers demand active leaves.
 * @note DAR: `[E-LANG-0104 | Tryte5 244/0xF4 Rollback]` on unexpected empty mask.
 */                                                                                                                  // | || [B.1.2] DOC_A00 ||
#define OMNI_SUB_ORCH_ACTIVE_MASK OMNI_U_CONST(0)                                                                    // | || [PIN] ACT_00    ||
#endif /* active mask synthesis */                                                                                   // | || [B.1.2] EACT    ||
#undef OMNI_SUB_ORCH_NEED_MASK                                                                                       // | || [B.1.2] RST_ND  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_BODY_H                                                                              // | || [B.2] BODY_IF   ||
/**
 * @brief Once-guard locking sub-orchestrator inline DAG validator & resolver definitions.
 * @note Invariant: Prevents duplicate inline definitions across re-entrant `#include` passes.
 * @note DAR: `[E-LANG-0101 | Tryte5 249/0xF9 TrapBounds]` guards header inclusion hygiene.
 */                                                                                                                  // | || [B.2] DOC_BDY   ||
#define OMNICODE_TRACKN_SUB_ORCH_BODY_H                                                                            // ==| || [PIN] BODY_GRD  ||
// || +---[ B.2: <Triangle> Coherent DAG Mask Validator & 4-State Config Resolver | Z=0 FALLBACK FLOOR ]----------------+ || [B.2] DAG_CFG   ||
// || | DOC: WHAT - Verifies downward DAG mask closure (B.2.1) and resolves config + 4-state provenance safely (B.2.2). | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejecting out-of-range bits or missing prerequisites prevents half-wired subfolder state at runtime.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks mask subset + dependency edge; B.2.2 validates before writing non-aliasing stack sinks.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Coherent Downward-DAG Mask & ABI Revision Validators ([MIN/REQ]) ]--------------------------------- | || [B.2.1] GUARD   ||
// || | - - [ Group B.2.1.a: uint16_t DAG Closure & Revision Predicates ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * @brief Verify that a `uint16_t` leaf bitmask has no alien bits and honors `leaf1 -> leaf0` DAG.
 * @param[in] mask Active or requested `uint16_t` subfolder leaf mask to validate.
 * @return True iff coherent; false signals `OMNI_SUB_ORCH_ERR_DAG_MASK` (`0x0F12`).
 */                                                                                                                  // | || [B.2.1] DOC_DAG ||
OMNI_NODISCARD static inline bool omni_sub_orch_mask_coherent(uint16_t mask) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_DAG  ||
  const uint16_t unknown = (uint16_t)(mask & (uint16_t)(~((uint16_t)OMNI_SUB_ORCH_MASK_ALL)));                       // | || [B.2.1] UNK_MSK ||
  const bool leaf1_on = ((mask & (uint16_t)OMNI_SUB_ORCH_BIT_LEAF1) != (uint16_t)OMNI_U_CONST(0));                   // | || [B.2.1] L1_ON   ||
  const bool leaf0_on = ((mask & (uint16_t)OMNI_SUB_ORCH_BIT_LEAF0) != (uint16_t)OMNI_U_CONST(0));                   // | || [B.2.1] L0_ON   ||
  if (unknown != (uint16_t)OMNI_U_CONST(0)) {                                                                        // | || [B.2.1] UNK_CHK ||
    return false;                                                                                                    // | || [B.2.1] UNK_RT  ||
  }                                                                                                                  // | || [B.2.1] UNK_EN  ||
  if (leaf1_on && !leaf0_on) {                                                                                       // | || [B.2.1] DEP_CHK ||
    return false;                                                                                                    // | || [B.2.1] DEP_RT  ||
  }                                                                                                                  // | || [B.2.1] DEP_EN  ||
  return true;                                                                                                     // ==| || [B.2.1] DAG_OK  ||
}                                                                                                                    // | || [B.2.1] END_DAG ||
/**
 * @brief Validate sub-orchestrator POD config pointer and immutable Rev 5 ABI revision pin.
 * @param[in] cfg Borrowed sub-orchestrator configuration record pointer (non-null required).
 * @return OMNI_SO_PROCEED (+1) on match, or OMNI_SO_ROLLBACK (-1) on null
 *   (`OMNI_SUB_ORCH_ERR_NULL_PTR`) or stale rev (`OMNI_SUB_ORCH_ERR_DAG_MASK`).
 */                                                                                                                  // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [B.2.1] RET_VAL ||
omni_sub_orch_validate_cfg(const omnicode_sub_orch_cfg_t *cfg) OMNI_NOEXCEPT {                                       // | || [B.2.1] FN_VAL  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] NULL_CK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.2.1] NULL_RT ||
  }                                                                                                                  // | || [B.2.1] NULL_EN ||
  if (cfg->version_tag != OMNI_SUB_ORCH_INTERFACE_REV) {                                                           // ==| || [B.2.1] REV_PIN ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.2.1] REV_RT  ||
  }                                                                                                                  // | || [B.2.1] REV_EN  ||
  return OMNI_SO_PROCEED;                                                                                            // | || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Stack Normalizer & Four-State Provenance Out-Sink Resolver ([STD]) ]------------------------------- | || [B.2.2] RESOLVE ||
// || | - - [ Group B.2.2.a: Atomic Validate-Before-Write Resolver & 2-Bit Provenance ] - - - - - - - - - - - - - - -   | || [GRP] B.2.2.a   ||
/**
 * @brief Normalize optional sub-orchestrator config against Block 2 ideal fallback defaults.
 * @param[in] cfg Optional caller configuration override pointer (OMNI_NULL selects defaults).
 * @return Zero-heap stack `omnicode_sub_orch_cfg_t` populated from caller values or O.4 rungs.
 */                                                                                                                  // | || [B.2.2] DOC_NRM ||
OMNI_NODISCARD static inline omnicode_sub_orch_cfg_t                                                                 // | || [B.2.2] RET_NRM ||
omni_sub_orch_normalize_cfg(const omnicode_sub_orch_cfg_t *cfg) OMNI_NOEXCEPT {                                      // | || [B.2.2] FN_NRM  ||
  omnicode_sub_orch_cfg_t out;                                                                                       // | || [B.2.2] OUT_DCL ||
  out.version_tag = (cfg != OMNI_NULL && cfg->version_tag != OMNI_U_CONST(0))                                        // | || [B.2.2] REV_EXP ||
      ? cfg->version_tag : (uint32_t)OMNI_SUB_ORCH_INTERFACE_REV;                                                    // | || [B.2.2] REV_DFL ||
  out.target_cap = (cfg != OMNI_NULL && cfg->target_cap != OMNI_U_CONST(0))                                          // | || [B.2.2] CAP_EXP ||
      ? cfg->target_cap : (uint32_t)OMNI_SUB_ORCH_IDEAL_CAP;                                                         // | || [B.2.2] CAP_DFL ||
  return out;                                                                                                        // | || [B.2.2] RET_OUT ||
}                                                                                                                    // | || [B.2.2] END_NRM ||
/**
 * @brief Resolve sub-orchestrator config and 4-state provenance into caller stack sinks.
 * @param[in] raw_cfg Optional caller config override pointer (OMNI_NULL selects fallback).
 * @param[out] out_cfg Non-null, non-aliasing destination receiving normalized 8B POD config.
 * @param[out] out_src Non-null, non-aliasing destination receiving 4-state provenance (0..3).
 * @return OMNI_SO_PROCEED (+1) explicit data, AWAIT (0) fallback, or ROLLBACK (-1) on null sink
 *   (`OMNI_SUB_ORCH_ERR_NULL_PTR`) or corridor breach (`OMNI_SUB_ORCH_ERR_CORRIDOR`).
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [B.2.2] RET_RES ||
omni_sub_orch_resolve_cfg(                                                                                           // | || [B.2.2] FN_RES  ||
    const omnicode_sub_orch_cfg_t *raw_cfg,                                                                          // | || [B.2.2] P_RAW   ||
    omnicode_sub_orch_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.2.2] P_OUT   ||
    omnicode_sub_orch_source_t *OMNI_RESTRICT out_src                                                                // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] RES_OPN ||
  const bool explicit_cfg = (raw_cfg != OMNI_NULL) && (raw_cfg->version_tag != OMNI_U_CONST(0))                      // | || [B.2.2] EXP_CHK ||
      && (raw_cfg->target_cap != OMNI_U_CONST(0));                                                                   // | || [B.2.2] EXP_CAP ||
  omnicode_sub_orch_cfg_t norm;                                                                                      // | || [B.2.2] NRM_VAR ||
  omnicode_sub_orch_source_t src;                                                                                    // | || [B.2.2] SRC_VAR ||
  if ((out_cfg == OMNI_NULL) || (out_src == OMNI_NULL)) {                                                            // | || [B.2.2] SNK_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.2.2] SNK_BAD ||
  }                                                                                                                  // | || [B.2.2] SNK_END ||
  norm = omni_sub_orch_normalize_cfg(raw_cfg);                                                                       // | || [B.2.2] NRM_RUN ||
  if (omni_sub_orch_validate_cfg(&norm) != OMNI_SO_PROCEED) {                                                        // | || [B.2.2] VAL_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.2.2] VAL_BAD ||
  }                                                                                                                  // | || [B.2.2] VAL_END ||
  if ((norm.target_cap < (uint32_t)OMNI_SUB_ORCH_MIN_CAP)                                                            // | || [B.2.2] MIN_CHK ||
      || (norm.target_cap > (uint32_t)OMNI_SUB_ORCH_MAX_CAP)) {                                                      // | || [B.2.2] MAX_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.2.2] COR_BAD ||
  }                                                                                                                  // | || [B.2.2] COR_END ||
  if (explicit_cfg) {                                                                                                // | || [B.2.2] SRC_IF  ||
#if (OMNI_SUB_ORCH_CFG_INJECTED > 0)                                                                                 // | || [B.2.2] EX_INJ1 ||
    src = OMNI_SO_SRC_CONFIG_DATA;                                                                                   // | || [B.2.2] SRC_CD  ||
#else                                                                                                                // | || [B.2.2] EX_INJ0 ||
    src = OMNI_SO_SRC_DATA;                                                                                          // | || [B.2.2] SRC_DAT ||
#endif                                                                                                               // | || [B.2.2] EX_INJE ||
  } else {                                                                                                           // | || [B.2.2] SRC_EL  ||
#if (OMNI_SUB_ORCH_CFG_INJECTED > 0)                                                                                 // | || [B.2.2] INJ_IF  ||
    src = OMNI_SO_SRC_CONFIG;                                                                                        // | || [B.2.2] SRC_CFG ||
#else                                                                                                                // | || [B.2.2] INJ_EL  ||
    src = OMNI_SO_SRC_FALLBACK;                                                                                      // | || [B.2.2] SRC_FLB ||
#endif                                                                                                               // | || [B.2.2] INJ_EN  ||
  }                                                                                                                  // | || [B.2.2] SRC_END ||
  *out_cfg = norm;                                                                                                   // | || [B.2.2] WRT_CFG ||
  *out_src = src;                                                                                                    // | || [B.2.2] WRT_SRC ||
  return explicit_cfg ? OMNI_SO_PROCEED : OMNI_SO_AWAIT;                                                           // ==| || [B.2.2] T4_OUT  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Protocol Status Selector & BODY_H Guard Pop | Z=0 PROTOCOL SURFACE ]---------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Evaluates quad-state T4 status across config and active DAG mask, then closes BODY_H once-guard.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps O(1) sub-orchestrator status queries pure and non-mutating ahead of Block 4 O(frontier) QA.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 validates mask coherence first, then delegates to B.2.2 cleanly inside BODY_H.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Sub-Orchestrator Protocol Selector ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] SELECT  ||
// || | - - [ Group B.3.1.a: Coherent Mask + Config Composer ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * @brief Evaluate quad-state T4 status over a `uint16_t` leaf mask and optional caller config.
 * @param[in] mask Active or requested `uint16_t` subfolder leaf mask.
 * @param[in] cfg Optional borrowed configuration pointer (OMNI_NULL selects fallback rung).
 * @return OMNI_SO_PROCEED (+1), AWAIT (0 fallback), or ROLLBACK (-1) on incoherent DAG
 *   (`OMNI_SUB_ORCH_ERR_DAG_MASK`) or corridor breach (`OMNI_SUB_ORCH_ERR_CORRIDOR`).
 */                                                                                                                  // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_sub_orch_status                                                           // | || [B.3.1] RET_PRO ||
omni_sub_orch_protocol_status(uint16_t mask, const omnicode_sub_orch_cfg_t *cfg) OMNI_NOEXCEPT {                     // | || [B.3.1] FN_PRO  ||
  omnicode_sub_orch_cfg_t resolved;                                                                                  // | || [B.3.1] CFG_LOC ||
  omnicode_sub_orch_source_t src;                                                                                    // | || [B.3.1] SRC_LOC ||
  if (!omni_sub_orch_mask_coherent(mask)) {                                                                          // | || [B.3.1] DAG_CHK ||
    return OMNI_SO_ROLLBACK;                                                                                         // | || [B.3.1] DAG_BAD ||
  }                                                                                                                  // | || [B.3.1] DAG_END ||
  return omni_sub_orch_resolve_cfg(cfg, &resolved, &src);                                                          // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_BODY_H */                                                                       // ==| || [B.3] BODY_CL   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Routes only the requested leaves into the build, tracks what is active in one mask,    : || [B.4] HUMAN     ||
// ||   :   and rejects broken dependency order before any downstream code runs.                                        : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Keeps B.1 unguarded for re-entrant #include dispatch while locking B.2..B.3      : || [B.4] INTERMED  ||
// ||   :   under BODY_H so inline DAG validators and 4-state resolvers compile once cleanly across repeated includes.  : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Implements Class B sub_orchestrator Y-Space over uint16_t leaf masks    : || [B.4] ENGINE    ||
// ||   :   with validate-before-write OMNI_RESTRICT sinks, zero magic literals & strict downward DAG enforcement.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_body.sub_orchestrator | archetype=split_orchestrator | subsystems=3 | zero_heap=true   : || [B.4] CONTRACT  ||
// ||   : @body_contract+ omni_null=true | no_leak=true | audience=tri | schema_tier=template_schema                    : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=5 | groups=5                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
