// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Protocols Over Opening Context       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] validate_cfg | [B.2] normalize_cfg | [B.3] protocol_status | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.N) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   validate_cfg     : Structural guard checking Option<&TemplateCfg> against O.3 revision pin.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> normalize_cfg    : Elastic fallback normalizer applying O.4 IDEAL or MIN degradation rung.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   protocol_status  : Cohesive pure selector translating state cleanly to 4-state T4 verdict.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Y=Body protocol boundary before Z=(Audit+Closing) verification/exec.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// ||   + - [ DOC: Non-Mutating Input & ABI Revision Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Confirms a supplied config matches our expected ABI version before downstream logic uses it.        : ||                 ||
// ||   : Systems : Pure const Option<&TemplateCfg> predicate with zero heap, zero unsafe, and zero panics.             : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** Validates optional configuration against Block 2 ABI revision without allocation or I/O. */                      // | || [B.1] DOC_V1    ||
/** */                                                                                                               // | || [B.1] DOC_V2    ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [B.1] DOC_V3    ||
/** Rejects missing or outdated settings safely with `Rollback` instead of crashing or guessing. */                  // | || [B.1] DOC_V4    ||
/** */                                                                                                               // | || [B.1] DOC_V5    ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [B.1] DOC_V6    ||
/** Pure `const fn` guard enforcing `Some(c)` with `c.version_tag == TEMPLATE_INTERFACE_REV`. */                     // | || [B.1] DOC_V7    ||
/** */                                                                                                               // | || [B.1] DOC_V8    ||
/** # Arguments */                                                                                                   // | || [B.1] DOC_V9    ||
/** * `cfg` - Optional borrowed [`TemplateCfg`] record passed from caller or external config. */                     // | || [B.1] DOC_V10   ||
/** */                                                                                                               // | || [B.1] DOC_V11   ||
/** # Returns */                                                                                                     // | || [B.1] DOC_V12   ||
/** `TemplateStatus::Proceed` when valid, otherwise `TemplateStatus::Rollback`. */                                   // | || [B.1] DOC_V13   ||
/** */                                                                                                               // | || [B.1] DOC_V14   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_V15   ||
/** ``` */                                                                                                           // | || [B.1] DOC_V16   ||
/** use omni_template::{TEMPLATE_IDEAL_CAP, TEMPLATE_INTERFACE_REV, TemplateCfg, TemplateStatus}; */                 // | || [B.1] DOC_V17   ||
/** use omni_template::validate_cfg; */                                                                              // | || [B.1] DOC_V18   ||
/** let ok = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_IDEAL_CAP }; */                      // | || [B.1] DOC_V19   ||
/** assert_eq!(validate_cfg(Some(&ok)), TemplateStatus::Proceed); */                                                 // | || [B.1] DOC_V20   ||
/** assert_eq!(validate_cfg(None), TemplateStatus::Rollback); */                                                     // | || [B.1] DOC_V21   ||
/** ``` */                                                                                                           // | || [B.1] DOC_V22   ||
#[must_use]                                                                                                          // | || [B.1] VAL_MU    ||
pub const fn validate_cfg(cfg: Option<&TemplateCfg>) -> TemplateStatus {                                             // | || [B.1] FN_VAL    ||
    // Reject None or mismatched ABI revision upfront so invalid structs never propagate downstream.                 // | || [B.1] VAL_WHY   ||
    match cfg {                                                                                                      // | || [B.1] VAL_M     ||
        Some(c) if c.version_tag == TEMPLATE_INTERFACE_REV => TemplateStatus::Proceed,                             // ==| || [B.1] VAL_OK    ||
        _ => TemplateStatus::Rollback,                                                                               // | || [B.1] VAL_ERR   ||
    }                                                                                                                // | || [B.1] VAL_ME    ||
}                                                                                                                    // | || [B.1] FN_VALE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization Protocol | Z=0 FALLBACK FLOOR ]------------------------------+ || [B.2] NORMALIZE ||
// ||   + - [ DOC: Data-Driven Override vs. Elastic MIN/IDEAL Rungs ] - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Fills missing settings using IDEAL capacity normally or degrades to safe MIN capacity on fallback.  : ||                 ||
// ||   : Systems : Returns normalized TemplateCfg defaulting 0 fields from BUFFER_CAP (TIER>0) or FALLBACK_MIN_CAP.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** Normalizes optional configuration using elastic `MIN` / `IDEAL` capacity rungs cleanly. */                       // | || [B.2] DOC_N1    ||
/** */                                                                                                               // | || [B.2] DOC_N2    ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [B.2] DOC_N3    ||
/** Supplies safe defaults automatically when external data or flags are absent (`None` or `0`). */                  // | || [B.2] DOC_N4    ||
/** */                                                                                                               // | || [B.2] DOC_N5    ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [B.2] DOC_N6    ||
/** Preserves non-zero caller `version_tag` / `flags` while degrading cleanly via `ELASTIC_TIER`. */                 // | || [B.2] DOC_N7    ||
/** */                                                                                                               // | || [B.2] DOC_N8    ||
/** # Arguments */                                                                                                   // | || [B.2] DOC_N9    ||
/** * `cfg` - Optional borrowed [`TemplateCfg`] override supplied by caller or data layer. */                        // | || [B.2] DOC_N10   ||
/** */                                                                                                               // | || [B.2] DOC_N11   ||
/** # Returns */                                                                                                     // | || [B.2] DOC_N12   ||
/** Stack-owned [`TemplateCfg`] populated with caller overrides or safe O.4 fallback defaults. */                    // | || [B.2] DOC_N13   ||
/** */                                                                                                               // | || [B.2] DOC_N14   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_N15   ||
/** ``` */                                                                                                           // | || [B.2] DOC_N16   ||
/** use omni_template::{TEMPLATE_BUFFER_CAP, TEMPLATE_INTERFACE_REV, TemplateCfg, normalize_cfg}; */                 // | || [B.2] DOC_N17   ||
/** let def = normalize_cfg(None); */                                                                                // | || [B.2] DOC_N18   ||
/** assert_eq!((def.version_tag, def.flags), (TEMPLATE_INTERFACE_REV, TEMPLATE_BUFFER_CAP)); */                      // | || [B.2] DOC_N19   ||
/** let custom = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: 128 }; */                                 // | || [B.2] DOC_N20   ||
/** assert_eq!(normalize_cfg(Some(&custom)).flags, 128); */                                                          // | || [B.2] DOC_N21   ||
/** ``` */                                                                                                           // | || [B.2] DOC_N22   ||
#[must_use]                                                                                                          // | || [B.2] NRM_MU    ||
pub const fn normalize_cfg(cfg: Option<&TemplateCfg>) -> TemplateCfg {                                               // | || [B.2] FN_NRM    ||
    // Step down to MIN survival capacity automatically when TEMPLATE_ELASTIC_TIER == 0.                             // | || [B.2] NRM_WHY   ||
    let target_cap = if TEMPLATE_ELASTIC_TIER > 0 {                                                                  // | || [B.2] TIER_HI   ||
        TEMPLATE_BUFFER_CAP                                                                                          // | || [B.2] IDEAL_DFL ||
    } else {                                                                                                         // | || [B.2] TIER_LO   ||
        TEMPLATE_FALLBACK_MIN_CAP                                                                                    // | || [B.2] MIN_FLOOR ||
    };                                                                                                               // | || [B.2] TIER_END  ||
    match cfg {                                                                                                      // | || [B.2] NRM_M     ||
        Some(c) => TemplateCfg {                                                                                     // | || [B.2] NRM_SOME  ||
            version_tag: if c.version_tag != 0 { c.version_tag } else { TEMPLATE_INTERFACE_REV },                  // ==| || [B.2] REV_DFLT  ||
            flags: if c.flags != 0 { c.flags } else { target_cap },                                                  // | || [B.2] CAP_DFLT  ||
        },                                                                                                           // | || [B.2] NRM_SM_E  ||
        None => TemplateCfg {                                                                                        // | || [B.2] NRM_NONE  ||
            version_tag: TEMPLATE_INTERFACE_REV,                                                                     // | || [B.2] NRM_NREV  ||
            flags: target_cap,                                                                                       // | || [B.2] NRM_NCAP  ||
        },                                                                                                           // | || [B.2] NRM_NN_E  ||
    }                                                                                                                // | || [B.2] NRM_ME    ||
}                                                                                                                    // | || [B.2] FN_NRME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch Readiness | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// ||   + - [ DOC: Quad-State Protocol Selection Without Entrypoints ] - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Returns PROCEED (+1), AWAIT (0 fallback/degrade), or ROLLBACK (-1) with zero OS syscalls.           : ||                 ||
// ||   : Systems : Composes validate_cfg + normalize_cfg over O.4 MIN..MAX corridor inside pure const core:: logic.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** Evaluates pure T4 validation status across caller config and O.4 capacity bounds cleanly. */                     // | || [B.3] DOC_P1    ||
/** */                                                                                                               // | || [B.3] DOC_P2    ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [B.3] DOC_P3    ||
/** Reports `Proceed` for full explicit settings, `Await` on fallback, and `Rollback` if invalid. */                 // | || [B.3] DOC_P4    ||
/** */                                                                                                               // | || [B.3] DOC_P5    ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [B.3] DOC_P6    ||
/** Pure Y-Space protocol composer enforcing `[TEMPLATE_FALLBACK_MIN_CAP ..= TEMPLATE_MAX_CAP]`. */                  // | || [B.3] DOC_P7    ||
/** */                                                                                                               // | || [B.3] DOC_P8    ||
/** # Arguments */                                                                                                   // | || [B.3] DOC_P9    ||
/** * `cfg` - Optional borrowed [`TemplateCfg`] record passed from caller or fallback seam. */                       // | || [B.3] DOC_P10   ||
/** */                                                                                                               // | || [B.3] DOC_P11   ||
/** # Returns */                                                                                                     // | || [B.3] DOC_P12   ||
/** `Proceed` on explicit valid config, `Await` on fallback, or `Rollback` on corridor breach. */                    // | || [B.3] DOC_P13   ||
/** */                                                                                                               // | || [B.3] DOC_P14   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_P15   ||
/** ``` */                                                                                                           // | || [B.3] DOC_P16   ||
/** use omni_template::{TEMPLATE_IDEAL_CAP, TEMPLATE_INTERFACE_REV, TEMPLATE_MAX_CAP}; */                            // | || [B.3] DOC_P17   ||
/** use omni_template::{TemplateCfg, TemplateStatus, protocol_status}; */                                            // | || [B.3] DOC_P18   ||
/** let ok = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_IDEAL_CAP }; */                      // | || [B.3] DOC_P19   ||
/** assert_eq!(protocol_status(Some(&ok)), TemplateStatus::Proceed); */                                              // | || [B.3] DOC_P20   ||
/** assert_eq!(protocol_status(None), TemplateStatus::Await); */                                                     // | || [B.3] DOC_P21   ||
/** let over = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_MAX_CAP + 1 }; */                  // | || [B.3] DOC_P22   ||
/** assert_eq!(protocol_status(Some(&over)), TemplateStatus::Rollback); */                                           // | || [B.3] DOC_P23   ||
/** ``` */                                                                                                           // | || [B.3] DOC_P24   ||
#[must_use]                                                                                                          // | || [B.3] PRO_MU    ||
pub const fn protocol_status(cfg: Option<&TemplateCfg>) -> TemplateStatus {                                          // | || [B.3] FN_PRO    ||
    let explicit_cfg = match cfg {                                                                                   // | || [B.3] PRO_EXP   ||
        Some(c) => c.version_tag != 0 && c.flags != 0,                                                               // | || [B.3] PRO_EXP_S ||
        None => false,                                                                                               // | || [B.3] PRO_EXP_N ||
    };                                                                                                               // | || [B.3] PRO_EXP_E ||
    let norm = normalize_cfg(cfg);                                                                                   // | || [B.3] COMPOSE   ||
    if !matches!(validate_cfg(Some(&norm)), TemplateStatus::Proceed) {                                               // | || [B.3] REV_CHK   ||
        return TemplateStatus::Rollback;                                                                             // | || [B.3] REV_FAIL  ||
    }                                                                                                                // | || [B.3] REV_END   ||
    // Clamp normalized flags within O.4 MIN..=MAX corridor before honoring explicit caller intent.                  // | || [B.3] PRO_WHY   ||
    if norm.flags < TEMPLATE_FALLBACK_MIN_CAP || norm.flags > TEMPLATE_MAX_CAP {                                     // | || [B.3] CAP_CHK   ||
        return TemplateStatus::Rollback;                                                                             // | || [B.3] CAP_FAIL  ||
    }                                                                                                                // | || [B.3] CAP_END   ||
    if TEMPLATE_ELASTIC_TIER > 0 && explicit_cfg {                                                                   // | || [B.3] TIER_GATE ||
        TemplateStatus::Proceed                                                                                    // ==| || [B.3] T4_SELECT ||
    } else {                                                                                                         // | || [B.3] TIER_ELS  ||
        TemplateStatus::Await                                                                                      // ==| || [B.3] T4_DEG    ||
    }                                                                                                                // | || [B.3] TIER_END  ||
}                                                                                                                    // | || [B.3] FN_PROE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps pure reusable functions in Block 3 using Opening bounds instead of raw literals, : || [B.4] HUMAN     ||
// ||   :   while tests remain in Block 4 and readiness/module identity probes remain in Block 5.                       : ||                 ||
// ||   : For Systems Programmers & Architects: Establishes Y (Body) as pure protocol space consuming Static X          : || [B.4] ENGINE    ||
// ||   :   (Meta+Open) fallback bounds without static assertions (Block 4) or readiness gates (Block 5).               : ||                 ||
// ||   : @body_contract archetype=operational|subsystems=4|no_std=true|zero_heap=true                                  : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
