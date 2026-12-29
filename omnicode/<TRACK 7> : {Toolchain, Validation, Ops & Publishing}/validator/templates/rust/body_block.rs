// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Core Protocols Over Static X         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] validate_cfg | [B.2] normalize_cfg | [B.3] protocol_status | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] validate_cfg    : Pure const guard verifying Option<&TemplateCfg> revision pin.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] normalize_cfg   : Elastic normalizer returning (TemplateCfg, provenance 0..3).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     protocol_status : Cohesive const selector translating state cleanly to T4 verdict. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Y-Space boundary free of #[cfg(test)] (Block 4) and main() (B5). | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Structural Config Validation Protocol | Z=0 INVARIANT GUARD ]---------------------------------+ || [B.1] VALIDATE  ||
// || | DOC: WHAT - Verifies an optional borrowed `TemplateCfg` against the O.3 `TEMPLATE_INTERFACE_REV` pin.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejecting missing or stale structs upfront prevents corrupted config from propagating downstream.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` returning `TemplateStatus::Proceed` or `Rollback` with zero heap or panics.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Mutating Revision Predicate ([MIN/REQ]) ]------------------------------------------------------ | || [B.1.1] VAL_FN  ||
// || | - - [ Group B.1.1.a: Const Option Revision Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Validates optional configuration against Block 2 ABI revision without allocation or I/O.
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] to verify against `TEMPLATE_INTERFACE_REV`.
 *
 * # Returns
 * [`TemplateStatus::Proceed`] when `cfg` is `Some` with `version_tag == TEMPLATE_INTERFACE_REV`,
 * else [`TemplateStatus::Rollback`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap, pure `core::`).
 *
 * # Diagnostic & DAR Codes
 * - Valid rev -> `TemplateStatus::Proceed` (`[T-T0-0000 | Tryte5 246/0xF6 Proceed]`).
 * - `None` or stale rev -> `TemplateStatus::Rollback`
 *   (`[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`).
 */                                                                                                                  // | || [B.1] DOC_V1    ||
#[must_use]                                                                                                          // | || [B.1] VAL_MU    ||
pub const fn validate_cfg(cfg: Option<&TemplateCfg>) -> TemplateStatus {                                             // | || [B.1] FN_VAL    ||
    match cfg {                                                                                                      // | || [B.1] VAL_M     ||
        Some(c) if c.version_tag == TEMPLATE_INTERFACE_REV => TemplateStatus::Proceed,                             // ==| || [B.1] VAL_OK    ||
        _ => TemplateStatus::Rollback,                                                                               // | || [B.1] VAL_ERR   ||
    }                                                                                                                // | || [B.1] VAL_ME    ||
}                                                                                                                    // | || [B.1] FN_VALE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Elastic Fallback Normalization & Provenance | Z=0 FALLBACK FLOOR ]--------------------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Normalizes optional config via O.4 MIN/IDEAL fallback rungs and reports exact 2-bit provenance.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Callers and Block 5 Flight Cards must know whether values came from fallback (0) or config (1).     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `normalize_cfg_with_prov` computes `(TemplateCfg, u8)`; `normalize_cfg` returns the stack record.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Elastic Fallback Normalizers ([MIN/REQ]) ]--------------------------------------------------------- | || [B.2.1] NRM_FN  ||
// || | - - [ Group B.2.1.a: Provenance-Aware Value Normalizer & Convenience Wrapper ] - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Normalizes optional configuration and returns `(resolved_cfg, provenance_tag)`.
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] whose zero or absent fields fall back to O.4 rungs.
 *
 * # Returns
 * Tuple `(TemplateCfg, u8)` pairing the normalized config record with its 2-bit provenance code
 * (`TEMPLATE_PROV_CONFIG` when caller provided both non-zero fields, else
 * `TEMPLATE_PROV_FALLBACK`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, `ALLOC_ZERO_HEAP`); respects `TEMPLATE_ELASTIC_TIER` selection.
 *
 * # Diagnostic & DAR Codes
 * - Explicit caller config (`TEMPLATE_PROV_CONFIG`) -> eligible for
 *   `[T-T0-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Fallback defaulted config (`TEMPLATE_PROV_FALLBACK`) -> routes to
 *   `[I-T0-0000 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.2] DOC_NP    ||
#[must_use]                                                                                                          // | || [B.2] NP_MU     ||
pub const fn normalize_cfg_with_prov(cfg: Option<&TemplateCfg>) -> (TemplateCfg, u8) {                               // | || [B.2] FN_NP     ||
    let target_cap = if TEMPLATE_ELASTIC_TIER > 0 {                                                                  // | || [B.2] TIER_HI   ||
        TEMPLATE_BUFFER_CAP                                                                                          // | || [B.2] IDEAL_DFL ||
    } else {                                                                                                         // | || [B.2] TIER_LO   ||
        TEMPLATE_FALLBACK_MIN_CAP                                                                                    // | || [B.2] MIN_FLOOR ||
    };                                                                                                               // | || [B.2] TIER_END  ||
    match cfg {                                                                                                      // | || [B.2] NRM_M     ||
        Some(c) => {                                                                                                 // | || [B.2] NRM_SOME  ||
            let rev = if c.version_tag != 0 { c.version_tag } else { TEMPLATE_INTERFACE_REV };                     // ==| || [B.2] REV_DFLT  ||
            let flg = if c.flags != 0 { c.flags } else { target_cap };                                               // | || [B.2] CAP_DFLT  ||
            let prov = if c.version_tag != 0 && c.flags != 0 {                                                       // | || [B.2] PROV_CHK  ||
                TEMPLATE_PROV_CONFIG                                                                                 // | || [B.2] PROV_CFG  ||
            } else {                                                                                                 // | || [B.2] PROV_ELS  ||
                TEMPLATE_PROV_FALLBACK                                                                               // | || [B.2] PROV_FB   ||
            };                                                                                                       // | || [B.2] PROV_END  ||
            (TemplateCfg { version_tag: rev, flags: flg }, prov)                                                     // | || [B.2] NRM_RET   ||
        }                                                                                                            // | || [B.2] NRM_SM_E  ||
        None => (                                                                                                    // | || [B.2] NRM_NONE  ||
            TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: target_cap },                                  // | || [B.2] NRM_NREC  ||
            TEMPLATE_PROV_FALLBACK,                                                                                  // | || [B.2] NRM_NPROV ||
        ),                                                                                                           // | || [B.2] NRM_NN_E  ||
    }                                                                                                                // | || [B.2] NRM_ME    ||
}                                                                                                                    // | || [B.2] FN_NPE    ||
/**
 * Normalizes optional configuration using elastic `MIN` / `IDEAL` capacity rungs cleanly.
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] forwarded directly to [`normalize_cfg_with_prov`].
 *
 * # Returns
 * The resolved [`TemplateCfg`] record without the provenance octet.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); pure projection `.0` over [`normalize_cfg_with_prov`].
 *
 * # Diagnostic & DAR Codes
 * Pure convenience wrapper; callers requiring provenance telemetry use [`normalize_cfg_with_prov`].
 */                                                                                                                  // | || [B.2] DOC_N1    ||
#[must_use]                                                                                                          // | || [B.2] NRM_MU    ||
pub const fn normalize_cfg(cfg: Option<&TemplateCfg>) -> TemplateCfg {                                               // | || [B.2] FN_NRM    ||
    normalize_cfg_with_prov(cfg).0                                                                                   // | || [B.2] NRM_DELEG ||
}                                                                                                                    // | || [B.2] FN_NRME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Protocol Dispatch Readiness | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Evaluates pure T4 status (`Proceed`, `Await`, `Rollback`) across caller config and O.4 corridor.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure Y-Space decision logic from Block 4 self-audit probes and Block 5 Flight Cards.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `normalize_cfg_with_prov` + `validate_cfg` inside `[MIN ..= MAX]` with zero OS syscalls.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Pure Protocol Selector ([STD]) ]-------------------------------------------------------- | || [B.3.1] PRO_FN  ||
// || | - - [ Group B.3.1.a: Corridor Clamp & Explicit vs Fallback Selector ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates pure T4 validation status across caller config and O.4 capacity bounds cleanly.
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] normalized and checked against Rev 5 and corridor.
 *
 * # Returns
 * [`TemplateStatus::Proceed`], [`TemplateStatus::Await`], or [`TemplateStatus::Rollback`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); validates revision and `[MIN ..= MAX]` bounds before
 * choosing `Proceed` vs `Await`.
 *
 * # Diagnostic & DAR Codes
 * - Explicit rev + bounded capacity -> `Proceed` (`[T-T0-0000 | Tryte5 246/0xF6 Proceed]`).
 * - Fallback defaulted or tier-0 config -> `Await` (`[I-T0-0000 | Tryte5 245/0xF5 Await]`).
 * - Out-of-corridor capacity or stale rev -> `Rollback`
 *   (`[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`).
 */                                                                                                                  // | || [B.3] DOC_P1    ||
#[must_use]                                                                                                          // | || [B.3] PRO_MU    ||
pub const fn protocol_status(cfg: Option<&TemplateCfg>) -> TemplateStatus {                                          // | || [B.3] FN_PRO    ||
    let (norm, prov) = normalize_cfg_with_prov(cfg);                                                                 // | || [B.3] COMPOSE   ||
    if !matches!(validate_cfg(Some(&norm)), TemplateStatus::Proceed) {                                               // | || [B.3] REV_CHK   ||
        return TemplateStatus::Rollback;                                                                             // | || [B.3] REV_FAIL  ||
    }                                                                                                                // | || [B.3] REV_END   ||
    if norm.flags < TEMPLATE_FALLBACK_MIN_CAP || norm.flags > TEMPLATE_MAX_CAP {                                     // | || [B.3] CAP_CHK   ||
        return TemplateStatus::Rollback;                                                                             // | || [B.3] CAP_FAIL  ||
    }                                                                                                                // | || [B.3] CAP_END   ||
    if TEMPLATE_ELASTIC_TIER > 0 && prov != TEMPLATE_PROV_FALLBACK {                                                 // | || [B.3] TIER_GATE ||
        TemplateStatus::Proceed                                                                                    // ==| || [B.3] T4_SELECT ||
    } else {                                                                                                         // | || [B.3] TIER_ELSE ||
        TemplateStatus::Await                                                                                      // ==| || [B.3] T4_DEG    ||
    }                                                                                                                // | || [B.3] TIER_END  ||
}                                                                                                                    // | || [B.3] FN_PROE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps reusable validation and fallback defaults clean in Block 3 without mixing tests  : || [B.4] HUMAN     ||
// ||   :   or program entrypoints into core logic.                                                                     : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Composes `[Square]`/`<Triangle>`/`{Circle}` const cogs with 2-bit provenance,    : || [B.4] INTERMED  ||
// ||   :   welded room `DOC:` headers, and 4-level Subsection->Group rooms cleanly before Block 4 proofs.              : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure Y-Space over Static X using `core::` only, zero `unsafe`, zero     : || [B.4] ENGINE    ||
// ||   :   heap, and zero `#[cfg(test)]`/`fn main()` leakage (`+1:STANDARD` template baseline).                        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | no_std=true | zero_heap=true      : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=template_schema                  : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
