// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Hub Baton DAR Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Module-Hub 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Downward-DAG folder hub 4x4 proof bench, baton mask pins & DAR map.              | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time const assertions locking Rev 5, disjoint bits & POD sizes.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `hub_self_audit` verifying full pass, partial await, empty rollback & halt.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `hub_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` fault pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite (Always Pass/Never Fail/Invariants/Emergence).| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `hub_proof_sheet` (16B POD, 1x eval, earned baton rollup).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_mod_hub_qa`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (partial mask) | -1:ROLLBACK (zero mask) | NULL:HALT (broken expected/audit).| || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Hub Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 zero-cost compile-time assertions for Rev 5, disjoint leaf bits, full mask & 12B POD size.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Overlapping child baton bits would silently mask a broken sibling module at runtime.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` before any hub execution or downstream re-export can compile.                  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Bitmask Disjointness & Layout Calipers ([MIN/REQ]) ]---------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Hub Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(HUB_INTERFACE_REV == 5);                                                                     // ==| || [A.1] REV_PIN   ||
const _: () = assert!((HUB_BIT_LEAF_A & HUB_BIT_LEAF_B) == 0);                                                     // ==| || [A.1] DISJOINT  ||
const _: () = assert!(HUB_FULL_MASK == 0x03 && leaf_a::SEALED == 1 && leaf_b::SEALED == 1);                        // ==| || [A.1] FULL_PIN  ||
const _: () = assert!(core::mem::size_of::<HubFlightCard>() == 12);                                                  // | || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<HubProofSheet>() == 16);                                                // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (HubStatus::Proceed as i8) == 1 && (HubStatus::Await as i8) == 0                                                 // | || [A.1] T4_POS    ||
        && (HubStatus::Rollback as i8) == -1 && (HubStatus::Halt as i8) == -2                                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Hub Self-Audit) | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies live child rollup hits `HUB_FULL_MASK` while partial/empty/zero-expected paths behave true.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves the hub reports faults honestly rather than masking broken leaves behind a fake `+1`.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check shared by `hub_triad_gate` and Block 5 `is_hub_ready()`.                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Hub Rollup Self-Audit Probe ([MIN/REQ]) ]---------------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Nominal & Adversarial Mask Verification ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive hub rollup self-audit across nominal and fault masks.
 *
 * # Arguments
 * Takes no arguments; probes live `hub_active_mask()` alongside partial, zero, and halt masks.
 *
 * # Returns
 * `Ok(())` when live rollup yields `Proceed` and fault masks classify cleanly.
 *
 * # Errors
 * Returns `Err(...)` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`) if rollup or fault mapping drifts.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and strictly non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Hub self-audit green -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Hub self-audit fault -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn hub_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] SELF      ||
    let active = hub_active_mask();                                                                                  // | || [A.2] ACT_MASK  ||
    if !matches!(hub_eval_status(active, HUB_FULL_MASK), HubStatus::Proceed)                                         // | || [A.2] SA_OK     ||
        || !matches!(hub_eval_status(HUB_BIT_LEAF_A, HUB_FULL_MASK), HubStatus::Await)                               // | || [A.2] SA_PART   ||
        || !matches!(hub_eval_status(0, HUB_FULL_MASK), HubStatus::Rollback)                                         // | || [A.2] SA_ZERO   ||
        || !matches!(hub_eval_status(active, 0), HubStatus::Halt)                                                    // | || [A.2] SA_HALT   ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("hub self-audit failed: child baton rollup or fault mapping drifted");                            // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `hub_triad_gate` over `expected_mask` and pins 4-Signal Quad + O(1) `DAR_MAP` coordinates.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when hub self-audit breaks before releasing earned baton masks upward.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `hub_self_audit()` then evaluates live `hub_active_mask()` against caller `expected_mask`.    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Hub Signal Triad Gate & DAR Coordinates ([STD]) ]-------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the hub Signal Triad gate against `expected_mask` returning [`HubStatus`].
 *
 * # Arguments
 * - `expected_mask`: Required non-zero child baton bitmask (normally `HUB_FULL_MASK`).
 *
 * # Returns
 * [`HubStatus::Halt`] on self-audit failure or zero mask, otherwise [`hub_eval_status`] over live
 * [`hub_active_mask`].
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; fails closed on hub self-audit regression.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure or `expected_mask == 0` -> `Halt` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 * - Zero active leaves -> `Rollback` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - Partial mask -> `Await` (`245`) | full `HUB_FULL_MASK` -> `Proceed` (`246`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn hub_triad_gate(expected_mask: u32) -> HubStatus {                                                             // | || [A.3] TRIAD_FN  ||
    if hub_self_audit().is_err() {                                                                                   // | || [A.3] GATE_WIRE ||
        return HubStatus::Halt;                                                                                      // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    hub_eval_status(hub_active_mask(), expected_mask)                                                              // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Hub Signal Semantics                                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_masks@R20 | A.2=child_leaves@R10 | A.3=hub_triad_gate@R15 | A.4=hub_unit_suite@R5            | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Hub Unit Suite | Z=0 UNIT_TESTS ]------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying full rollup, fault masks, disjointness & readiness.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms folder-level orchestration stays sound whenever any child leaf changes underneath.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak outside Block 4.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Hub Unit Tests ([STD]) ]-------------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms [`hub_active_mask`] equals `HUB_FULL_MASK` and
     * [`hub_triad_gate`] resolves to [`HubStatus::Proceed`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if full child baton aggregation regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` full-hub path.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_hub_sec1_always_pass() {                                                                                 // | || [A.4] SEC1_PASS ||
        assert_eq!(hub_active_mask(), HUB_FULL_MASK);                                                                // | || [A.4] T1_MASK   ||
        assert_eq!(hub_triad_gate(HUB_FULL_MASK), HubStatus::Proceed);                                               // | || [A.4] T1_TRIAD  ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies zero active mask routes to `Rollback` and zero expected mask
     * trips `Halt` fail-closed.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if zero-active or zero-expected fault containment drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-T7-0001 | Tryte5 244/0xF4 Rollback]` and `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_hub_sec2_never_fail() {                                                                                  // | || [A.4] SEC2_FAIL ||
        assert_eq!(hub_eval_status(0, HUB_FULL_MASK), HubStatus::Rollback);                                          // | || [A.4] T2_RB     ||
        assert_eq!(hub_triad_gate(0), HubStatus::Halt);                                                              // | || [A.4] T2_HALT   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): certifies partial leaf bitmask yields `Await` and curated re-exports
     * [`is_leaf_a_ready`] / [`is_leaf_b_ready`] report ready.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if partial-mask await or leaf re-exports drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[I-T7-0000 | Tryte5 245/0xF5 Await]` partial-rollout invariant.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_hub_sec3_invariants_and_assertions() {                                                                   // | || [A.4] SEC3_INV  ||
        assert_eq!(hub_eval_status(HUB_BIT_LEAF_A, HUB_FULL_MASK), HubStatus::Await);                                // | || [A.4] T3_PART   ||
        assert!(is_leaf_a_ready() && is_leaf_b_ready());                                                             // | || [A.4] T3_LEAVES ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): proves [`hub_proof_sheet`], [`hub_flight_card`], rail labels, and
     * [`commit_hub_baton`] synthesize and release `HUB_FULL_MASK` end-to-end.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Proof Sheet baton, zero-mask refusal, or commit
     * drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` baton synthesis (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]`) and zero-mask halt
     * (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_hub_sec4_emergence_readiness() {                                                                         // | || [A.4] SEC4_EMER ||
        let ps_ok = hub_proof_sheet(HUB_FULL_MASK);                                                                  // | || [A.4] T4_PSOK   ||
        let ps_zero = hub_proof_sheet(0);                                                                            // | || [A.4] T4_PSZ    ||
        let card = hub_flight_card();                                                                                // | || [A.4] T4_CARD   ||
        assert!(hub_self_audit().is_ok());                                                                           // | || [A.4] T4_SELF   ||
        assert!(is_hub_ready());                                                                                     // | || [A.4] T4_READY  ||
        assert_eq!(hub_status(), "READY");                                                                           // | || [A.4] T4_STATUS ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PB     ||
        assert_eq!(ps_zero.validity, -1);                                                                            // | || [A.4] T4_ZV     ||
        assert_eq!(ps_zero.earned_baton, 0);                                                                         // | || [A.4] T4_ZB     ||
        assert_eq!(project_hub_rail_label(&card), "CLEAR:PROCEED");                                                  // | || [A.4] T4_RL     ||
        assert!(can_commit_hub(&card));                                                                              // | || [A.4] T4_CM     ||
        assert_eq!(commit_hub_baton(&card), Ok(HUB_FULL_MASK));                                                      // | || [A.4] T4_COK    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Hub Proof Sheet Synthesizer (1x Eval & Baton Rollup) | Z=0 PROOF SYNTHESIS ]--------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `HubProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing earned baton.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `hub_self_audit()` re-runs in Block 5 and withholds baton on partial/fault.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`hub_flight_card`) & `C.4` (`can_commit_hub`).                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Hub Proof Sheet Synthesizer ([STD]) ]------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `hub_proof_sheet` & Baton Interlock ] - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 hub criteria once (`1x`) and synthesizes a 16-byte [`HubProofSheet`].
 *
 * # Arguments
 * - `expected_mask`: Required non-zero child baton bitmask evaluated in Section 3.
 *
 * # Returns
 * A fixed 16-byte [`HubProofSheet`] carrying section verdicts, `criteria_mask`,
 * `escalation_code` (`0`, `1`, or `2`), and `earned_baton` (`HUB_FULL_MASK << 16` when clear).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; runs `hub_self_audit()` strictly once (`1x`) with
 * `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Clean pass/await -> `escalation_code = 0` (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `245`).
 * - Zero active leaves -> `escalation_code = 1` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - Zero mask or self-audit halt -> `escalation_code = 2` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn hub_proof_sheet(expected_mask: u32) -> HubProofSheet {                                                        // | || [A.5] FN_PS     ||
    let sec1: i8 = if HUB_INTERFACE_REV == 5 && leaf_a::SEALED == 1 && leaf_b::SEALED == 1 {                         // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if hub_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        hub_eval_status(hub_active_mask(), expected_mask) as i8                                                      // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        HubStatus::Halt as i8                                                                                        // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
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
    } else if sec1 <= 0 || sec2 <= 0 || expected_mask == 0 {                                                         // | || [A.5] PS_E2     ||
        2                                                                                                            // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1                                                                                                            // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (HUB_FULL_MASK << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                        // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    HubProofSheet {                                                                                                  // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every small module inside the folder is wired and ready before handing off.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks disjoint child baton bits, hub self-audit, Signal Triad, DAR_MAP & 4-sec   : || [A.6] INTERMED  ||
// ||   :   unit tests cleanly under `class=rust_audit.mod_hub` (`archetype=rust_mod_hub_qa`).                          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap downward-DAG verification bench guaranteeing O(1) earned      : || [A.6] ENGINE    ||
// ||   :   batons across split Track 0..7 Rust folder hubs with zero re-climb avalanches.                              : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=toolchain | subsystems=3        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=template_schema             : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
