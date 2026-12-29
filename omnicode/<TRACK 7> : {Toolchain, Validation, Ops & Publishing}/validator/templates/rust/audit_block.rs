// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rust 4x4 DAR Bench      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Pure core:: Rust library 4x4 proof bench, Signal Triad, DAR map & Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 9 compile-time const assertions pinning Rev 5, ladder, bounds & POD sizes.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `bounds_probe` & `template_self_audit` exercising pass + fault vectors.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `template_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite (Always Pass/Never Fail/Invariants/Emergence).| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `template_proof_sheet` (16B POD, 1x eval, earned baton relay).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (MIN/None fallback) | -1:ROLLBACK (bounds/rev err) | NULL:HALT (-2/pin).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (9 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 8 compile-time `const _: () = assert!` calipers across O.3 axioms, O.4 bounds & POD sizes.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if ABI revision, bit/trit symmetry, or 8B/20B struct sizes drift.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before any code in Block 5 can link or run.               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Corridor & Layout Assertions ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Eight Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(TEMPLATE_INTERFACE_REV == 5);                                                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] LAD_OPEN  ||
    (TEMPLATE_WORD_MIN_BITS / 2) == TEMPLATE_TRIT_MIN_LANES                                                          // | || [A.1] LAD_MIN   ||
        && (TEMPLATE_TRIT_MAX_LANES * 2) == TEMPLATE_WORD_MAX_BITS                                                   // | || [A.1] LAD_MAX   ||
);                                                                                                                 // ==| || [A.1] LAD_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] ENV_OPEN  ||
    TEMPLATE_ABS_MIN_CAP <= TEMPLATE_FALLBACK_MIN_CAP                                                                // | || [A.1] ENV_ABS1  ||
        && TEMPLATE_FALLBACK_MIN_CAP <= TEMPLATE_IDEAL_CAP                                                           // | || [A.1] ENV_MID   ||
        && TEMPLATE_IDEAL_CAP <= TEMPLATE_MAX_CAP                                                                    // | || [A.1] ENV_HI    ||
        && TEMPLATE_MAX_CAP <= TEMPLATE_ABS_MAX_CAP                                                                  // | || [A.1] ENV_ABS2  ||
);                                                                                                                 // ==| || [A.1] ENV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] CORR_OPEN ||
    TEMPLATE_BUFFER_CAP >= TEMPLATE_FALLBACK_MIN_CAP                                                                 // | || [A.1] CORR_MIN  ||
        && TEMPLATE_BUFFER_CAP <= TEMPLATE_MAX_CAP                                                                   // | || [A.1] CORR_MAX  ||
);                                                                                                                 // ==| || [A.1] CORR_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] HOST_OPEN ||
    (TEMPLATE_HOST_BITS / 2) == TEMPLATE_HOST_TRITS                                                                  // | || [A.1] HOST_B2T  ||
        && (TEMPLATE_HOST_TRITS * 2) == TEMPLATE_HOST_BITS                                                           // | || [A.1] HOST_T2B  ||
);                                                                                                                 // ==| || [A.1] HOST_PIN  ||
const _: () = assert!(core::mem::size_of::<TemplateCfg>() == 8);                                                     // | || [A.1] CFG_SIZE  ||
const _: () = assert!(core::mem::size_of::<TemplateFlightCard>() == 20);                                             // | || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<TemplateProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (TemplateStatus::Proceed as i8) == 1 && (TemplateStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (TemplateStatus::Rollback as i8) == -1 && (TemplateStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs stack-only `bounds_probe` and `template_self_audit` across pass and adversarial fault vectors. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves nominal defaults pass AND bad revisions/over-ceiling bounds invert cleanly to `Rollback`.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure functions safe to invoke from Block 4 Triad gates and Block 5 readiness probes.| || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack-Only Corridor Probe & Self-Audit ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Corridor Bounds & Adversarial Self-Audit ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies caller capacity lies inside `[TEMPLATE_FALLBACK_MIN_CAP ..= TEMPLATE_MAX_CAP]`.
 *
 * # Arguments
 * - `cap`: Requested stack buffer capacity to bounds-check.
 *
 * # Returns
 * [`TemplateStatus::Proceed`] when `cap` lies within `[16 ..= 256]`, else
 * [`TemplateStatus::Rollback`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap, pure `core::`).
 *
 * # Diagnostic & DAR Codes
 * - In bounds -> `[T-T0-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Out of bounds -> `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [A.2] DOC_BP    ||
#[must_use]                                                                                                          // | || [A.2] BP_MU     ||
pub const fn bounds_probe(cap: u32) -> TemplateStatus {                                                              // | || [A.2] BOUNDS    ||
    if cap < TEMPLATE_FALLBACK_MIN_CAP || cap > TEMPLATE_MAX_CAP {                                                   // | || [A.2] CORR_CHK  ||
        return TemplateStatus::Rollback;                                                                             // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    TemplateStatus::Proceed                                                                                          // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
/**
 * Executes non-destructive pass/fail self-audit across nominal and fault vectors.
 *
 * # Arguments
 * Takes no arguments; runs stack-only default, stale-revision, and over-ceiling probes.
 *
 * # Returns
 * `Ok(())` when nominal validation passes and all negative vectors invert cleanly to `Rollback`.
 *
 * # Errors
 * Returns `Err(...)` (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`) if nominal or fault vectors drift.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation, zero I/O, and strictly non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit green -> `[T-T0-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Self-audit failure -> `[E-T0-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn template_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    let norm = normalize_cfg(None);                                                                                  // | || [A.2] PASS_DEF  ||
    let bad_rev = TemplateCfg { version_tag: 0, flags: TEMPLATE_FALLBACK_MIN_CAP };                                  // | || [A.2] FAIL_REV  ||
    let over_cap = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_MAX_CAP + 1 };                 // | || [A.2] FAIL_CAP  ||
    if !matches!(validate_cfg(Some(&norm)), TemplateStatus::Proceed)                                                 // | || [A.2] SA_OK1    ||
        || !matches!(bounds_probe(norm.flags), TemplateStatus::Proceed)                                              // | || [A.2] SA_OK2    ||
        || !matches!(validate_cfg(None), TemplateStatus::Rollback)                                                   // | || [A.2] SA_FAIL1  ||
        || !matches!(validate_cfg(Some(&bad_rev)), TemplateStatus::Rollback)                                         // | || [A.2] SA_FAIL2  ||
        || !matches!(protocol_status(Some(&over_cap)), TemplateStatus::Rollback)                                     // | || [A.2] SA_FAIL3  ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("template self-audit failed: nominal or fault-inversion invariant drifted");                      // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `template_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Halts fail-closed on broken self-audit before Block 5 Flight Cards execute downstream actions.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `template_triad_gate` composes `template_self_audit`, `validate_cfg`, `bounds_probe` & `protocol`.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate returning `Proceed`, `Await`, `Rollback`, or `Halt`.
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] evaluated after `template_self_audit()` clears.
 *
 * # Returns
 * [`TemplateStatus::Halt`] on self-audit failure, [`TemplateStatus::Rollback`] on rev/bounds
 * faults, [`TemplateStatus::Proceed`] on explicit valid config, or [`TemplateStatus::Await`] on
 * fallback defaults.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; fails closed on self-audit regression.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `Halt` (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 * - Bad rev or bounds -> `Rollback` (`[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`).
 * - Fallback -> `Await` (`[I-T0-0000 | Tryte5 245/0xF5 Await]`) | explicit -> `Proceed` (`246`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn template_triad_gate(cfg: Option<&TemplateCfg>) -> TemplateStatus {                                            // | || [A.3] TRIAD_FN  ||
    if template_self_audit().is_err() {                                                                              // | || [A.3] GATE_WIRE ||
        return TemplateStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let (norm, prov) = normalize_cfg_with_prov(cfg);                                                                 // | || [A.3] NORM_CALL ||
    if !matches!(validate_cfg(Some(&norm)), TemplateStatus::Proceed)                                                 // | || [A.3] THROW_REV ||
        || !matches!(bounds_probe(norm.flags), TemplateStatus::Proceed)                                              // | || [A.3] THROW_BND ||
    {                                                                                                                // | || [A.3] THROW_CB  ||
        return TemplateStatus::Rollback;                                                                             // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    let proto = protocol_status(Some(&norm));                                                                        // | || [A.3] PROTO_GET ||
    if matches!(proto, TemplateStatus::Rollback | TemplateStatus::Halt) {                                            // | || [A.3] PROTO_CHK ||
        return TemplateStatus::Rollback;                                                                             // | || [A.3] PROTO_BAD ||
    }                                                                                                                // | || [A.3] PROTO_END ||
    if prov != TEMPLATE_PROV_FALLBACK && matches!(proto, TemplateStatus::Proceed) {                                  // | || [A.3] CATCH_CHK ||
        TemplateStatus::Proceed                                                                                      // | || [A.3] CATCH_OK  ||
    } else {                                                                                                         // | || [A.3] CATCH_ELS ||
        TemplateStatus::Await                                                                                      // ==| || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_END ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=body_bounds@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                      | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Mirrors the 4-tier external test layout right inside the cell while staying stripped from no_std.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms nominal `TEMPLATE_INTERFACE_REV` + `TEMPLATE_IDEAL_CAP`
     * passes both [`validate_cfg`] and [`template_triad_gate`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if nominal validation or triad gate regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` happy path.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_template_sec1_always_pass() {                                                                            // | || [A.4] SEC1_PASS ||
        let ok = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_IDEAL_CAP };                     // | || [A.4] T1_CFG    ||
        assert_eq!(validate_cfg(Some(&ok)), TemplateStatus::Proceed);                                                // | || [A.4] T1_VAL    ||
        assert_eq!(template_triad_gate(Some(&ok)), TemplateStatus::Proceed);                                         // | || [A.4] T1_TRIAD  ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies `None` and over-ceiling capacity (`TEMPLATE_MAX_CAP + 1`)
     * invert deterministically to [`TemplateStatus::Rollback`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if negative fault vectors fail to reject cleanly.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]` fault containment.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_template_sec2_never_fail() {                                                                             // | || [A.4] SEC2_FAIL ||
        let bad = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_MAX_CAP + 1 };                  // | || [A.4] T2_CFG    ||
        assert_eq!(validate_cfg(None), TemplateStatus::Rollback);                                                    // | || [A.4] T2_NONE   ||
        assert_eq!(template_triad_gate(Some(&bad)), TemplateStatus::Rollback);                                       // | || [A.4] T2_TRIAD  ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): certifies corridor edges (`MIN`, `MAX`) pass [`bounds_probe`] and
     * absent caller config rests calmly at [`TemplateStatus::Await`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if inclusive bounds or `Await` fallback semantics drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[T-T0-0000 | Tryte5 246/0xF6 Proceed]` edges and
     * `[I-T0-0000 | Tryte5 245/0xF5 Await]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_template_sec3_invariants_and_assertions() {                                                              // | || [A.4] SEC3_INV  ||
        assert_eq!(bounds_probe(TEMPLATE_FALLBACK_MIN_CAP), TemplateStatus::Proceed);                                // | || [A.4] T3_MIN    ||
        assert_eq!(bounds_probe(TEMPLATE_MAX_CAP), TemplateStatus::Proceed);                                         // | || [A.4] T3_MAX    ||
        assert_eq!(template_triad_gate(None), TemplateStatus::Await);                                                // | || [A.4] T3_AWAIT  ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): proves [`template_proof_sheet`], [`template_flight_card`], rail labels,
     * and [`commit_template_cfg`] integrate end-to-end across good and faulty configs.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Proof Sheet baton, rail, or Commit Law regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` baton synthesis (`[T-T0-0000 | Tryte5 246/0xF6 Proceed]`) and fault withholding
     * (`[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_template_sec4_emergence_readiness() {                                                                    // | || [A.4] SEC4_EMER ||
        let ok = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_IDEAL_CAP };                     // | || [A.4] T4_OK     ||
        let bad = TemplateCfg { version_tag: TEMPLATE_INTERFACE_REV, flags: TEMPLATE_MAX_CAP + 1 };                  // | || [A.4] T4_BAD    ||
        let ps_ok = template_proof_sheet(Some(&ok));                                                                 // | || [A.4] T4_PSOK   ||
        let ps_bad = template_proof_sheet(Some(&bad));                                                               // | || [A.4] T4_PSB    ||
        let card = template_flight_card(Some(&ok));                                                                  // | || [A.4] T4_CARD   ||
        assert!(template_self_audit().is_ok());                                                                      // | || [A.4] T4_SELF   ||
        assert!(is_template_ready());                                                                                // | || [A.4] T4_READY  ||
        assert_eq!(template_status(), "READY");                                                                      // | || [A.4] T4_STATUS ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PB     ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(project_template_rail_label(&card), "CLEAR:PROCEED");                                             // | || [A.4] T4_RL     ||
        assert!(can_commit_template(&card));                                                                         // | || [A.4] T4_CM     ||
        assert_eq!(commit_template_cfg(&card), Ok(ok));                                                              // | || [A.4] T4_COK    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TemplateProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing baton.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `template_self_audit()` re-runs in Block 5 and withholds baton on any fault.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`template_flight_card`) & `C.4` (`can_commit_template`).              | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `template_proof_sheet` & Baton Interlock ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`TemplateProofSheet`].
 *
 * # Arguments
 * - `cfg`: Optional borrowed [`TemplateCfg`] evaluated inside Section 3 protocol checks.
 *
 * # Returns
 * A fixed 16-byte [`TemplateProofSheet`] carrying section verdicts, `criteria_mask`,
 * `escalation_code` (`0`, `1`, or `2`), and `earned_baton` (non-zero iff valid and `t4 >= 0`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; runs `template_self_audit()` strictly once (`1x`) with
 * `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Clean pass/await -> `escalation_code = 0` (`[T-T0-0000 | Tryte5 246/0xF6 Proceed]` or `245`).
 * - Bounds/rev fault -> `escalation_code = 1` (`[E-T0-0001 | Tryte5 249/0xF9 TrapBounds]`).
 * - Caliper or self-audit halt -> `escalation_code = 2` (`[E-T0-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn template_proof_sheet(cfg: Option<&TemplateCfg>) -> TemplateProofSheet {                                       // | || [A.5] FN_PS     ||
    let sec1: i8 = if TEMPLATE_INTERFACE_REV == 5                                                                    // | || [A.5] PS_S1A    ||
        && core::mem::size_of::<TemplateProofSheet>() == 16                                                          // | || [A.5] PS_S1B    ||
    {                                                                                                                // | || [A.5] PS_S1C    ||
        1                                                                                                            // | || [A.5] PS_S1D    ||
    } else {                                                                                                         // | || [A.5] PS_S1E    ||
        -2                                                                                                           // | || [A.5] PS_S1F    ||
    };                                                                                                               // | || [A.5] PS_S1G    ||
    let sec2: i8 = if template_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        let (norm, prov) = normalize_cfg_with_prov(cfg);                                                             // | || [A.5] PS_S3B    ||
        if !matches!(validate_cfg(Some(&norm)), TemplateStatus::Proceed)                                             // | || [A.5] PS_S3C    ||
            || !matches!(bounds_probe(norm.flags), TemplateStatus::Proceed)                                          // | || [A.5] PS_S3D    ||
        {                                                                                                            // | || [A.5] PS_S3E    ||
            TemplateStatus::Rollback as i8                                                                           // | || [A.5] PS_S3F    ||
        } else if prov != TEMPLATE_PROV_FALLBACK                                                                     // | || [A.5] PS_S3G    ||
            && matches!(protocol_status(Some(&norm)), TemplateStatus::Proceed)                                       // | || [A.5] PS_S3H    ||
        {                                                                                                            // | || [A.5] PS_S3I    ||
            TemplateStatus::Proceed as i8                                                                            // | || [A.5] PS_S3J    ||
        } else {                                                                                                     // | || [A.5] PS_S3K    ||
            TemplateStatus::Await as i8                                                                              // | || [A.5] PS_S3L    ||
        }                                                                                                            // | || [A.5] PS_S3M    ||
    } else {                                                                                                         // | || [A.5] PS_S3N    ||
        TemplateStatus::Halt as i8                                                                                   // | || [A.5] PS_S3O    ||
    };                                                                                                               // | || [A.5] PS_S3P    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 {                                                                // | || [A.5] PS_V1     ||
        1                                                                                                            // | || [A.5] PS_V2     ||
    } else if mask == 0x000F {                                                                                       // | || [A.5] PS_V3     ||
        -2                                                                                                           // | || [A.5] PS_V4     ||
    } else {                                                                                                         // | || [A.5] PS_V5     ||
        -1                                                                                                           // | || [A.5] PS_V6     ||
    };                                                                                                               // | || [A.5] PS_VE     ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_NE     ||
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        2                                                                                                            // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1                                                                                                            // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (0x0001u32 << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                            // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    TemplateProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
        earned_baton,                                                                                                // | || [A.5] PS_LB     ||
        criteria_mask: mask,                                                                                         // | || [A.5] PS_LM     ||
        escalation_code,                                                                                             // | || [A.5] PS_LE     ||
        sec1_verify: sec1,                                                                                           // | || [A.5] PS_L1     ||
        sec2_validate: sec2,                                                                                         // | || [A.5] PS_L2     ||
        sec3_triad: sec3,                                                                                            // | || [A.5] PS_L3     ||
        sec4_emerge: sec4,                                                                                           // | || [A.5] PS_L4     ||
        validity,                                                                                                    // | || [A.5] PS_LV     ||
        soundness,                                                                                                   // | || [A.5] PS_LS     ||
        t4_verdict: t4,                                                                                              // | || [A.5] PS_LT     ||
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies sizes, safe limits, and bad inputs automatically before running anything.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 8 const ABI assertions, non-destructive self-audit, Signal Triad, DAR_MAP, : || [A.6] INTERMED  ||
// ||   :   and a 4-section #[cfg(test)] suite inside Block 4 with zero test leakage into Blocks 2, 3, or 5.            : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap pure core:: DAR airlock locking 8 static asserts, 4 unit      : || [A.6] ENGINE    ||
// ||   :   tests, 4-Signal Quad, and Valid/Sound Proof Sheet ahead of Block 5 Sandwich-Effect execution.               : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=bedrock | subsystems=3                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=9 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=template_schema             : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
