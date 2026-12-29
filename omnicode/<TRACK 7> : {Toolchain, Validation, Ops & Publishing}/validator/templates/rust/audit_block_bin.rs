// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rust CLI Bin 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & CLI Binary 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.bin : Thin Rust CLI binary preflight bench, Signal Triad, DAR map & Proof Sheet.           | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time const assertions pinning Rev 5, exits & 12B/16B POD sizes.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `bin_self_audit` exercising nominal, await, rollback, and halt fault vectors.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `bin_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite (Always Pass/Never Fail/Invariants/Emergence).| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `bin_proof_sheet` (16B POD, 1x eval, earned baton interlock).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (exit 0) | 0:AWAIT (help/0) | -1:ROLLBACK (fault/1) | NULL:HALT (preflight/2).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time CLI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 4 compile-time `const _: () = assert!` calipers across Rev 5, exit codes, T4 & 12B POD size.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent POSIX exit-code drift or ABI regressions before the CLI binary can link.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; evaluated by `rustc` prior to Block 5 `fn main()` compilation.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Exit-Code & Layout Assertions ([MIN/REQ]) ]--------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Four Zero-Cost Compile-Time Binary Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(BIN_INTERFACE_REV == 5);                                                                     // ==| || [A.1] REV_PIN   ||
const _: () = assert!(BIN_EXIT_OK == 0 && BIN_EXIT_ROLLBACK == 1 && BIN_EXIT_HALT == 2);                           // ==| || [A.1] EXIT_PIN  ||
const _: () = assert!(core::mem::size_of::<BinFlightCard>() == 12);                                                // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<BinProofSheet>() == 16);                                                // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (BinStatus::Proceed as i8) == 1 && (BinStatus::Await as i8) == 0                                                 // | || [A.1] T4_POS    ||
        && (BinStatus::Rollback as i8) == -1 && (BinStatus::Halt as i8) == -2                                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Binary Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `bin_self_audit` proving exit mapping and fault classification invert cleanly without I/O.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `main()` never executes when exit-code or preflight classification contracts are broken.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check invoked by Block 4 `bin_triad_gate` and Block 5 `bin_flight_card`.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack-Only CLI Preflight Self-Audit ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Exit-Map & Fault-Inversion Self-Audit ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive CLI binary preflight self-audit across nominal and fault vectors.
 *
 * # Arguments
 * Takes no arguments; verifies exit-code mapping and `--help`/`""`/`--fail-probe` guards.
 *
 * # Returns
 * `Ok(())` when all POSIX exit mappings and argument pre-classifications hold.
 *
 * # Errors
 * Returns `Err(...)` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`) if exit maps or arg guards drift.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation, zero subprocesses, and strictly non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Preflight green -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Preflight fault -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]` (`exit 2`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn bin_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] SELF      ||
    if map_exit_u8(BinStatus::Proceed) != BIN_EXIT_OK                                                                // | || [A.2] SA_OK1    ||
        || map_exit_u8(BinStatus::Await) != BIN_EXIT_OK                                                              // | || [A.2] SA_OK2    ||
        || map_exit_u8(BinStatus::Rollback) != BIN_EXIT_ROLLBACK                                                     // | || [A.2] SA_FAIL1  ||
        || map_exit_u8(BinStatus::Halt) != BIN_EXIT_HALT                                                             // | || [A.2] SA_FAIL2  ||
        || classify_args(&["--help"]) != BinStatus::Await                                                            // | || [A.2] SA_HELP   ||
        || classify_args(&[""]) != BinStatus::Halt                                                                   // | || [A.2] SA_EMPTY  ||
        || classify_args(&["--fail-probe"]) != BinStatus::Rollback                                                   // | || [A.2] SA_FAULT  ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("binary preflight self-audit failed: exit map or arg classifier drifted");                        // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `bin_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `main()` locks fail-closed (`Halt` -> `exit 2`) if preflight self-audit breaks.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `bin_self_audit` + `dispatch_thin` cleanly before Block 5 emits `ExitCode`.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Preflight Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate returning `Proceed`, `Await`, `Rollback`, or `Halt`.
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice evaluated after `bin_self_audit()` clears.
 *
 * # Returns
 * [`BinStatus::Halt`] on self-audit failure, otherwise [`dispatch_thin`] outcome over `args`.
 *
 * # Panics & Invariants
 * Never panics; fails closed to `Halt` (`exit 2`) whenever preflight self-audit fails.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `Halt` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`, `exit 2`).
 * - Dispatch outcomes -> `[T-T7-0000]`, `[I-T7-0000]`, `[E-T7-0001]`, or `[E-T7-0002]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn bin_triad_gate(args: &[&str]) -> BinStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if bin_self_audit().is_err() {                                                                                   // | || [A.3] GATE_WIRE ||
        return BinStatus::Halt;                                                                                      // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    dispatch_thin(args)                                                                                            // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exit_pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=bin_unit_suite@R5              | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies binary preflight, exit mapping, and Flight Card readiness cleanly under `cargo test`.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Binary Unit Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms nominal `"check"` command clears [`bin_triad_gate`] and maps
     * to `BIN_EXIT_OK` (`0`).
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if nominal CLI dispatch or exit `0` mapping regresses.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` (`exit 0`) path.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_bin_sec1_always_pass() {                                                                                 // | || [A.4] SEC1_PASS ||
        assert_eq!(bin_triad_gate(&["check"]), BinStatus::Proceed);                                                  // | || [A.4] T1_CHK    ||
        assert_eq!(map_exit_u8(BinStatus::Proceed), BIN_EXIT_OK);                                                    // | || [A.4] T1_EXIT   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies `"--fail-probe"` rejects to `Rollback` and blank `""` halts
     * fail-closed under [`bin_triad_gate`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if fault probes fail to classify as `Rollback` or `Halt`.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-T7-0001 | Tryte5 244/0xF4 Rollback]` and `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_bin_sec2_never_fail() {                                                                                  // | || [A.4] SEC2_FAIL ||
        assert_eq!(bin_triad_gate(&["--fail-probe"]), BinStatus::Rollback);                                          // | || [A.4] T2_RB     ||
        assert_eq!(bin_triad_gate(&[""]), BinStatus::Halt);                                                          // | || [A.4] T2_HALT   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): certifies `"--help"` routes to `Await` and all four [`BinStatus`]
     * variants map to exact POSIX codes (`0`, `0`, `1`, `2`).
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if `--help` await semantics or POSIX exit mappings drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[I-T7-0000 | Tryte5 245/0xF5 Await]` (`0`), `244` (`1`), and `243` (`2`).
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_bin_sec3_invariants_and_assertions() {                                                                   // | || [A.4] SEC3_INV  ||
        assert_eq!(bin_triad_gate(&["--help"]), BinStatus::Await);                                                   // | || [A.4] T3_HELP   ||
        assert_eq!(map_exit_u8(BinStatus::Await), BIN_EXIT_OK);                                                      // | || [A.4] T3_EX0    ||
        assert_eq!(map_exit_u8(BinStatus::Rollback), BIN_EXIT_ROLLBACK);                                             // | || [A.4] T3_EX1    ||
        assert_eq!(map_exit_u8(BinStatus::Halt), BIN_EXIT_HALT);                                                     // | || [A.4] T3_EX2    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): proves [`bin_proof_sheet`], [`bin_flight_card`], rail labels, and
     * [`commit_bin_exit_u8`] synthesize and gate POSIX exit `0` cleanly end-to-end.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Proof Sheet baton, rail, or exit commit drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` CLI baton synthesis (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]`) and blank-token
     * refusal (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_bin_sec4_emergence_readiness() {                                                                         // | || [A.4] SEC4_EMER ||
        let ps_ok = bin_proof_sheet(&["check"]);                                                                     // | || [A.4] T4_PSOK   ||
        let ps_bad = bin_proof_sheet(&[""]);                                                                         // | || [A.4] T4_PSB    ||
        let card = bin_flight_card(&["check"]);                                                                      // | || [A.4] T4_CARD   ||
        assert!(bin_self_audit().is_ok());                                                                           // | || [A.4] T4_SELF   ||
        assert!(is_bin_ready());                                                                                     // | || [A.4] T4_READY  ||
        assert_eq!(bin_status(), "READY");                                                                           // | || [A.4] T4_STATUS ||
        assert_eq!(card.exit_code, BIN_EXIT_OK);                                                                     // | || [A.4] T4_EXIT   ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PB     ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(project_bin_rail_label(&card), "CLEAR:PROCEED");                                                  // | || [A.4] T4_RL     ||
        assert!(can_commit_bin(&card));                                                                              // | || [A.4] T4_CM     ||
        assert_eq!(commit_bin_exit_u8(&card), Ok(BIN_EXIT_OK));                                                      // | || [A.4] T4_COK    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Binary Proof Sheet Synthesizer (1x Eval & Baton) | Z=0 PROOF SYNTHESIS ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BinProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing earned baton.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `bin_self_audit()` calls in Block 5 `C.1` and gates `main()` atomically.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`bin_flight_card`) & `C.4` (`can_commit_bin`) (`proof_bound=true`).   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Binary Proof Sheet Synthesizer ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `bin_proof_sheet` & Baton Interlock ] - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 CLI criteria once (`1x`) and synthesizes a 16-byte [`BinProofSheet`].
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice evaluated inside Section 3 dispatch checks.
 *
 * # Returns
 * A fixed 16-byte [`BinProofSheet`] carrying section verdicts, `criteria_mask`,
 * `escalation_code` (`0`, `1`, or `2`), and `earned_baton` (non-zero iff valid and `t4 >= 0`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; runs `bin_self_audit()` strictly once (`1x`) with
 * `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Clean pass/await -> `escalation_code = 0` (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `245`).
 * - Validation fault -> `escalation_code = 1` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - Preflight/usage halt -> `escalation_code = 2` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn bin_proof_sheet(args: &[&str]) -> BinProofSheet {                                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if BIN_INTERFACE_REV == 5 && core::mem::size_of::<BinProofSheet>() == 16 {                        // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if bin_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        dispatch_thin(args) as i8                                                                                    // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        BinStatus::Halt as i8                                                                                        // | || [A.5] PS_S3D    ||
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
    } else if sec1 <= 0 || sec2 <= 0 || sec3 <= (BinStatus::Halt as i8) {                                            // | || [A.5] PS_E2     ||
        2                                                                                                            // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1                                                                                                            // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (0x0001u32 << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                            // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    BinProofSheet {                                                                                                  // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Tests exit codes and help/error behavior automatically before the CLI tool ever runs.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 4 const CLI calipers, non-destructive self-audit, Signal Triad, DAR_MAP,   : || [A.6] INTERMED  ||
// ||   :   and a 4-section #[cfg(test)] suite inside Block 4 with zero test leakage into Blocks 2, 3, or 5.            : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap CLI DAR airlock locking 4 static asserts, 4 unit tests,       : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad, and Valid/Sound Proof Sheet ahead of Block 5 `fn main() -> ExitCode`.                        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.bin | archetype=rust_bin_qa | domain=bedrock | subsystems=3                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=template_schema             : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
