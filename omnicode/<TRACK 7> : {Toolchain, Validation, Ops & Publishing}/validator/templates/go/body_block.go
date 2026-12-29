// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Go Protocols Over Opening Context    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] ValidateCfg | [B.2] NormalizeCfg | [B.3] ProtocolStatus | [B.4] WHY/Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Pure side-effect-free Go package protocols (zero tests, zero `main()`, zero I/O).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   ValidateCfg          : Nil-safe structural guard checking `*TemplateCfg` against Rev 5.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> NormalizeCfgWithProv : Elastic MIN/IDEAL normalizer emitting explicit 2-bit provenance tag.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   ProtocolStatus       : Pure selector mapping normalized config cleanly to Quad-State T4.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY     : Body boundary free of tests (Block 4) and execution (Block 5).        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// || | DOC: WHAT - Verifies an optional `*TemplateCfg` is non-nil and matches `TemplateInterfaceRev` (`5`).            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects nil pointers or outdated ABI revisions upfront instead of panicking or guessing silently.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure side-effect-free predicate returning `StatusProceed` or `StatusRollback` with zero I/O.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nil-Safe ABI Revision Guard ([MIN/REQ]) ]---------------------------------------------------------- | || [B.1.1] VAL_FN  ||
// || | - - [ Group B.1.1.a: Structural Config Validation Predicate ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// ValidateCfg verifies an optional TemplateCfg against Block 2 ABI revision without I/O.                            // | || [B.1] DOC_V1    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg (nil rejected cleanly).                                // | || [B.1] DOC_V2    ||
//   Returns: StatusProceed (+1) on Rev 5 match, or StatusRollback (-1) on nil/stale rev.                            // | || [B.1] DOC_V3    ||
//   Invariants: Pure side-effect-free predicate; never mutates caller memory or panics.                             // | || [B.1] DOC_V4    ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on nil or ABI revision mismatch.                                  // | || [B.1] DOC_V5    ||
func ValidateCfg(cfg *TemplateCfg) TemplateStatus {                                                                  // | || [B.1] FN_VAL    ||
    if cfg == nil || cfg.VersionTag != TemplateInterfaceRev {                                                      // ==| || [B.1] VAL_CHK   ||
        return StatusRollback                                                                                        // | || [B.1] VAL_ERR   ||
    }                                                                                                                // | || [B.1] VAL_END   ||
    return StatusProceed                                                                                             // | || [B.1] VAL_OK    ||
}                                                                                                                    // | || [B.1] FN_VALE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization & Provenance Protocol | Z=0 FALLBACK FLOOR ]-----------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Fills zero/missing fields using elastic MIN/IDEAL defaults while returning 2-bit provenance tags.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Tracks whether caller input was explicit or defaulted so fallback never masquerades as explicit.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure value normalizers (`NormalizeCfgWithProv`, `NormalizeCfg`) that never mutate caller memory.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Provenance-Tagged Elastic Normalizer ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] NORM_FN ||
// || | - - [ Group B.2.1.a: Elastic MIN/IDEAL Fallback & Value Wrapper ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// NormalizeCfgWithProv fills unset fields and reports 2-bit provenance (Fallback vs Explicit).                      // | || [B.2] DOC_NP    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg (nil yields elastic fallback).                         // | || [B.2] DOC_NP2   ||
//   Returns: (TemplateCfg, uint8) pairing normalized copy with TemplateProvFallback/Explicit.                       // | || [B.2] DOC_NP3   ||
//   Invariants: Never mutates caller memory; nil or zero fields resolve to O.3 defaults.                            // | || [B.2] DOC_NP4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] distinguishes fallback vs explicit origin.                           // | || [B.2] DOC_NP5   ||
func NormalizeCfgWithProv(cfg *TemplateCfg) (TemplateCfg, uint8) {                                                   // | || [B.2] FN_NP     ||
    targetCap := TemplateFallbackMinCap                                                                              // | || [B.2] CAP_MIN   ||
    if TemplateElasticTier > 0 {                                                                                     // | || [B.2] TIER_CHK  ||
        targetCap = TemplateBufferCap                                                                                // | || [B.2] CAP_IDL   ||
    }                                                                                                                // | || [B.2] TIER_END  ||
    if cfg == nil {                                                                                                  // | || [B.2] NRM_NIL   ||
        return TemplateCfg{VersionTag: TemplateInterfaceRev, Flags: targetCap}, TemplateProvFallback                 // | || [B.2] NRM_NRET  ||
    }                                                                                                                // | || [B.2] NRM_NEND  ||
    out := *cfg                                                                                                      // | || [B.2] NRM_CPY   ||
    prov := TemplateProvExplicit                                                                                     // | || [B.2] PRV_EXP   ||
    if out.VersionTag == 0 {                                                                                         // | || [B.2] REV_CHK   ||
        out.VersionTag = TemplateInterfaceRev                                                                      // ==| || [B.2] REV_DFLT  ||
        prov = TemplateProvFallback                                                                                  // | || [B.2] PRV_FB1   ||
    }                                                                                                                // | || [B.2] REV_END   ||
    if out.Flags == 0 {                                                                                              // | || [B.2] FLG_CHK   ||
        out.Flags = targetCap                                                                                        // | || [B.2] FLG_DFLT  ||
        prov = TemplateProvFallback                                                                                  // | || [B.2] PRV_FB2   ||
    }                                                                                                                // | || [B.2] FLG_END   ||
    return out, prov                                                                                                 // | || [B.2] NRM_RET   ||
}                                                                                                                    // | || [B.2] FN_NPE    ||
// NormalizeCfg returns a normalized TemplateCfg value using elastic MIN/IDEAL fallback rungs.                       // | || [B.2] DOC_N1    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg.                                                       // | || [B.2] DOC_N2    ||
//   Returns: Normalized TemplateCfg (provenance discarded; use NormalizeCfgWithProv for tags).                      // | || [B.2] DOC_N3    ||
//   Invariants: Pure value wrapper over NormalizeCfgWithProv; zero I/O or mutation.                                 // | || [B.2] DOC_N4    ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] checked downstream by ProtocolStatus.                             // | || [B.2] DOC_N5    ||
func NormalizeCfg(cfg *TemplateCfg) TemplateCfg {                                                                    // | || [B.2] FN_NRM    ||
    out, _ := NormalizeCfgWithProv(cfg)                                                                              // | || [B.2] NRM_CALL  ||
    return out                                                                                                       // | || [B.2] NRM_OUT   ||
}                                                                                                                    // | || [B.2] FN_NRME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch Readiness | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Evaluates caller config across revision and corridor limits into Quad-State `TemplateStatus`.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure Y-Space decision logic decoupled from Block 4 self-audit and Block 5 Flight Cards.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `NormalizeCfgWithProv` and `ValidateCfg` across `[TemplateFallbackMinCap..TemplateMaxCap]`.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Protocol Verdict Selector ([MIN/REQ]) ]------------------------------------------------- | || [B.3.1] PRO_FN  ||
// || | - - [ Group B.3.1.a: Corridor-Checked T4 Dispatch Predicate ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// ProtocolStatus evaluates T4 validation state across caller config and corridor bounds cleanly.                    // | || [B.3] DOC_P1    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg.                                                       // | || [B.3] DOC_P2    ||
//   Returns: StatusProceed (+1 explicit), StatusAwait (0 fallback), or StatusRollback (-1 fault).                   // | || [B.3] DOC_P3    ||
//   Invariants: Composes NormalizeCfgWithProv and ValidateCfg with zero global mutation.                            // | || [B.3] DOC_P4    ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on stale rev or corridor breach.                                  // | || [B.3] DOC_P5    ||
func ProtocolStatus(cfg *TemplateCfg) TemplateStatus {                                                               // | || [B.3] FN_PRO    ||
    norm, prov := NormalizeCfgWithProv(cfg)                                                                          // | || [B.3] COMPOSE   ||
    if ValidateCfg(&norm) != StatusProceed {                                                                         // | || [B.3] REV_CHK   ||
        return StatusRollback                                                                                        // | || [B.3] REV_FAIL  ||
    }                                                                                                                // | || [B.3] REV_END   ||
    if norm.Flags < TemplateFallbackMinCap || norm.Flags > TemplateMaxCap {                                          // | || [B.3] CAP_CHK   ||
        return StatusRollback                                                                                        // | || [B.3] CAP_FAIL  ||
    }                                                                                                                // | || [B.3] CAP_END   ||
    if TemplateElasticTier > 0 && prov != TemplateProvFallback {                                                     // | || [B.3] TIER_GATE ||
        return StatusProceed                                                                                       // ==| || [B.3] T4_SELECT ||
    }                                                                                                                // | || [B.3] TIER_END  ||
    return StatusAwait                                                                                             // ==| || [B.3] T4_DEG    ||
}                                                                                                                    // | || [B.3] FN_PROE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps pure reusable Go functions in Block 3 using Opening bounds, leaving checks in    : || [B.4] HUMAN     ||
// ||   :   Block 4 and execution/readiness entrypoints strictly in Block 5.                                            : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Combines nil-safe validation, 2-bit provenance normalization, and corridor       : || [B.4] INTERMED  ||
// ||   :   selection under `class=go_body.pkg` (`archetype=operational`) with zero hidden mutation or I/O.             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure Go 1.26 Y-Space logic consuming Static X constants with zero       : || [B.4] ENGINE    ||
// ||   :   external imports, zero CGO, zero `func main()`, and zero `func Test*()` leakage across blocks.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3          : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
