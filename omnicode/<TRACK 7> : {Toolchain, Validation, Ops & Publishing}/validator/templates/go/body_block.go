// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Protocols Over Opening Context       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] ValidateCfg | [B.2] NormalizeCfg | [B.3] ProtocolStatus | [B.4] WHY/Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.N) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   ValidateCfg      : Structural guard checking *TemplateCfg against O.3 revision pin.          | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> NormalizeCfg     : Elastic fallback normalizer applying O.4 IDEAL or MIN degradation rung.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   ProtocolStatus   : Cohesive pure selector mapping state cleanly to 4-state T4 status.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Y=Body boundary free of tests (Block 4) and main() entry (Block 5).     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// ||   + - [ DOC: Nil-Safe Input & ABI Revision Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Confirms supplied settings match expected ABI version cleanly before downstream steps rely on them. : ||                 ||
// ||   : Systems : Pure side-effect-free predicate checking nil safety and cfg.VersionTag == TemplateInterfaceRev.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ValidateCfg verifies an optional TemplateCfg against Block 2 ABI revision without I/O.                            // | || [B.1] DOC_V1    ||
//                                                                                                                   // | || [B.1] DOC_V2    ||
// Everyday: Rejects nil or outdated settings with StatusRollback instead of panicking or guessing.                  // | || [B.1] DOC_V3    ||
// Systems : Pure guard returning StatusProceed iff cfg != nil and cfg.VersionTag matches Rev 5.                     // | || [B.1] DOC_V4    ||
func ValidateCfg(cfg *TemplateCfg) TemplateStatus {                                                                  // | || [B.1] FN_VAL    ||
    // Reject nil or mismatched ABI revision upfront so invalid configs never travel downstream.                     // | || [B.1] VAL_WHY   ||
    if cfg == nil || cfg.VersionTag != TemplateInterfaceRev {                                                      // ==| || [B.1] VAL_CHK   ||
        return StatusRollback                                                                                        // | || [B.1] VAL_ERR   ||
    }                                                                                                                // | || [B.1] VAL_END   ||
    return StatusProceed                                                                                             // | || [B.1] VAL_OK    ||
}                                                                                                                    // | || [B.1] FN_VALE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization Protocol | Z=0 FALLBACK FLOOR ]------------------------------+ || [B.2] NORMALIZE ||
// ||   + - [ DOC: Data-Driven Override vs Elastic MIN/IDEAL Rungs ] - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Fills missing settings using IDEAL defaults normally or degrades safely to MIN on pressure.         : ||                 ||
// ||   : Systems : Returns value TemplateCfg replacing zero fields with TemplateBufferCap or TemplateFallbackMinCap.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// NormalizeCfg fills unset fields cleanly using elastic MIN/IDEAL fallback rungs.                                   // | || [B.2] DOC_N1    ||
//                                                                                                                   // | || [B.2] DOC_N2    ||
// Everyday: Supplies safe workstation defaults when external inputs omit version or size fields.                    // | || [B.2] DOC_N3    ||
// Systems : Pure value normalizer honoring TemplateElasticTier without mutating caller memory.                      // | || [B.2] DOC_N4    ||
func NormalizeCfg(cfg *TemplateCfg) TemplateCfg {                                                                    // | || [B.2] FN_NRM    ||
    // Step down to MIN survival capacity automatically when TemplateElasticTier == 0.                               // | || [B.2] NRM_WHY   ||
    targetCap := TemplateFallbackMinCap                                                                              // | || [B.2] CAP_MIN   ||
    if TemplateElasticTier > 0 {                                                                                     // | || [B.2] TIER_CHK  ||
        targetCap = TemplateBufferCap                                                                                // | || [B.2] CAP_IDL   ||
    }                                                                                                                // | || [B.2] TIER_END  ||
    if cfg == nil {                                                                                                  // | || [B.2] NRM_NIL   ||
        return TemplateCfg{VersionTag: TemplateInterfaceRev, Flags: targetCap}                                       // | || [B.2] NRM_NRET  ||
    }                                                                                                                // | || [B.2] NRM_NEND  ||
    out := *cfg                                                                                                      // | || [B.2] NRM_CPY   ||
    if out.VersionTag == 0 {                                                                                         // | || [B.2] REV_CHK   ||
        out.VersionTag = TemplateInterfaceRev                                                                      // ==| || [B.2] REV_DFLT  ||
    }                                                                                                                // | || [B.2] REV_END   ||
    if out.Flags == 0 {                                                                                              // | || [B.2] FLG_CHK   ||
        out.Flags = targetCap                                                                                        // | || [B.2] FLG_DFLT  ||
    }                                                                                                                // | || [B.2] FLG_END   ||
    return out                                                                                                       // | || [B.2] NRM_RET   ||
}                                                                                                                    // | || [B.2] FN_NRME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch Readiness | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// ||   + - [ DOC: Quad-State Protocol Selection Without Entrypoints ] - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Returns Proceed (+1), Await (0 fallback), or Rollback (-1) without touching OS entrypoints.         : ||                 ||
// ||   : Systems : Composes ValidateCfg and NormalizeCfg across [TemplateFallbackMinCap ..= TemplateMaxCap].           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ProtocolStatus evaluates T4 validation state across caller config and O.4 bounds cleanly.                         // | || [B.3] DOC_P1    ||
//                                                                                                                   // | || [B.3] DOC_P2    ||
// Everyday: Reports Proceed for explicit valid config, Await on defaults, Rollback out of bounds.                   // | || [B.3] DOC_P3    ||
// Systems : Pure Y-Space selector keeping Block 3 separate from Block 4 QA and Block 5 main().                      // | || [B.3] DOC_P4    ||
func ProtocolStatus(cfg *TemplateCfg) TemplateStatus {                                                               // | || [B.3] FN_PRO    ||
    explicit := cfg != nil && cfg.VersionTag != 0 && cfg.Flags != 0                                                  // | || [B.3] PRO_EXP   ||
    norm := NormalizeCfg(cfg)                                                                                        // | || [B.3] COMPOSE   ||
    if ValidateCfg(&norm) != StatusProceed {                                                                         // | || [B.3] REV_CHK   ||
        return StatusRollback                                                                                        // | || [B.3] REV_FAIL  ||
    }                                                                                                                // | || [B.3] REV_END   ||
    // Clamp normalized capacity inside [MIN..=MAX] before honoring explicit caller intent.                          // | || [B.3] PRO_WHY   ||
    if norm.Flags < TemplateFallbackMinCap || norm.Flags > TemplateMaxCap {                                          // | || [B.3] CAP_CHK   ||
        return StatusRollback                                                                                        // | || [B.3] CAP_FAIL  ||
    }                                                                                                                // | || [B.3] CAP_END   ||
    if TemplateElasticTier > 0 && explicit {                                                                         // | || [B.3] TIER_GATE ||
        return StatusProceed                                                                                       // ==| || [B.3] T4_SELECT ||
    }                                                                                                                // | || [B.3] TIER_END  ||
    return StatusAwait                                                                                             // ==| || [B.3] T4_DEG    ||
}                                                                                                                    // | || [B.3] FN_PROE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps pure reusable Go functions in Block 3 using Opening bounds, leaving tests in     : || [B.4] HUMAN     ||
// ||   :   Block 4 (and external tests/unit/*_test.go) and main() execution strictly in Block 5.                       : ||                 ||
// ||   : For Systems Programmers & Architects: Establishes Y (Body) as composable pure Go logic consuming Static X     : || [B.4] ENGINE    ||
// ||   :   constants with zero external imports, zero CGO, zero func main(), and zero func Test*() leakage.            : ||                 ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_deps=true|cgo=false                                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
