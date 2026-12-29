// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `suite_flight_card`, `is_suite_ready` (`main()` [OMITTED]).       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `SUITE_MODULE_ID`, `SUITE_SEALED` baton & Block 4 Proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_suite`, `commit_suite_verdict` & closing contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `suite_flight_card()`, `is_suite_ready()`, and `suite_status()` while delegating `main()`.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Test binaries use `rustc --test` / `cargo test` as entrypoint (`[OMITTED]`), never a custom `main`. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Non-panicking stack probes callable from Section 4 Emergence without leaking `#[test]` here.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Harness Readiness Handshake ([MIN/REQ]) ]-------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Suite Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`SuiteFlightCard`] from Block 4 `A.5` [`suite_proof_sheet`] (`1x`).
 *
 * # Arguments
 * Takes no arguments; evaluates [`suite_proof_sheet`] against [`fixture_nominal`] once (`1x`).
 *
 * # Returns
 * A fixed 12-byte [`SuiteFlightCard`] packing `static_asserts = 5`, `unit_tests = 4`,
 * `macro_cpi`, `micro_si`, `sections = 4`, and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - All 4 sections green -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - Rollback -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]` | Halt -> `243/0xF3 Halt`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn suite_flight_card() -> SuiteFlightCard {                                                                      // | || [C.1] FN_FC     ||
    let ps = suite_proof_sheet(fixture_nominal());                                                                   // | || [C.1] FC_PS     ||
    SuiteFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this unit suite earns a non-zero baton via [`suite_proof_sheet`] (`1x`).
 *
 * # Arguments
 * Takes no arguments; inspects `suite_proof_sheet(fixture_nominal()).earned_baton`.
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - `false` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_suite_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    suite_proof_sheet(fixture_nominal()).earned_baton != 0                                                           // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight test-harness diagnostics.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_suite_ready`].
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn suite_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_suite_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 test-bench verdicts onto 4 safe-stop T4 positions and Double/Triple-Rail traces.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - A red test triggers DAR `HALT:ROLLBACK` instead of silently eroding assertions or skipping vectors. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Subject` to isolate the exact fault.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 proof sections green under `cargo test`; 12B SuiteFlightCard commits clean )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional/quarantined test vector paused cleanly at rest pending partner review )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion or regression caught -> Single HALT DAR triage without erosion )  | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or vacuous self-audit locks suite closed for inspection )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`SuiteFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`SuiteFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 * - `"THROW:ROLLBACK"` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 * - `"CLEAR:AWAIT"` -> `[I-T7-0000 | Tryte5 245/0xF5 Await]` | `"CLEAR:PROCEED"` -> `246`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_suite_rail_label(card: &SuiteFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SuiteStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (SuiteStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (SuiteStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`SuiteFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`SuiteFlightCard`].
 *
 * # Returns
 * Raw Track 0 Tryte5 byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`
 * (`Proceed`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); return value is strictly bounded in `243..=246`.
 *
 * # Diagnostic & DAR Codes
 * - `246` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` | `245` -> `[I-T7-0000 | Tryte5 245]`.
 * - `244` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]` | `243` -> `[E-T7-0002 | Tryte5 243]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_suite_tryte5(card: &SuiteFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SuiteStatus::Halt as i8) {                                           // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (SuiteStatus::Rollback as i8) {                                                       // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (SuiteStatus::Await as i8) {                                                          // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SUITE_MODULE_ID` matching Block 1 `@id` and `SUITE_SEALED` earned verification baton.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties 1:1 external unit-test files cleanly to their paired source modules in Track 0..7 telemetry.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of final commit lock.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Verification Baton ([MIN/REQ]) ]----------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Baton Constant ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated unit-suite identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII suite identifier verified by [`can_commit_suite`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const SUITE_MODULE_ID: &str = "omnicode.trackN.tests.unit.template_unit";                                        // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time baton certifying Block 1..5 suite closure cleanly (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` and returned by [`commit_suite_verdict`] when all 4 sections hold.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const SUITE_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_suite` & `commit_suite_verdict`) + contract.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures a unit suite certifies its verification baton ONLY when all 4 sections hold cleanly.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_suite` checks POD pins in `const fn`; `commit_suite_verdict` returns `Ok(SUITE_SEALED)`.| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Suite Baton Gate ([STD]) ]------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Verification Baton Emitter ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release `SUITE_SEALED`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`SuiteFlightCard`].
 *
 * # Returns
 * `true` strictly when `SUITE_SEALED == 1`, `static_asserts >= 5`, `unit_tests >= 4`,
 * `sections == 4`, `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` suite cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `SUITE_SEALED` eligible (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `245`).
 * - `false` -> rejected (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]` or `243/0xF3 Halt`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_suite(card: &SuiteFlightCard) -> bool {                                                      // | || [C.4] FN_CAN    ||
    SUITE_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && !SUITE_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.static_asserts >= 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests >= 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (SuiteStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_suite`] before releasing `SUITE_SEALED`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`SuiteFlightCard`].
 *
 * # Returns
 * `Ok(SUITE_SEALED)` (`1`) when [`can_commit_suite`] holds.
 *
 * # Errors
 * Returns `Err(SuiteStatus::Halt)` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`) or
 * `Err(SuiteStatus::Rollback)` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject verification baton gate.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(1)` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `[I-T7-0000 | Tryte5 245/0xF5 Await]`.
 * - `Err(Rollback)` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 * - `Err(Halt)` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_suite_verdict(card: &SuiteFlightCard) -> Result<u32, SuiteStatus> {                              // | || [C.4] FN_CMT    ||
    if !can_commit_suite(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (SuiteStatus::Halt as i8) {                                       // | || [C.4] CMT_H     ||
            return Err(SuiteStatus::Halt);                                                                           // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(SuiteStatus::Rollback);                                                                           // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(SUITE_SEALED)                                                                                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=template_schema                   | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all four test groups ran cleanly and stamps one clear readiness badge.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates test-runner delegation (`[OMITTED]`), suite flight card, readiness     : || [C.5] INTERMED  ||
// ||   :   probes, and `SUITE_MODULE_ID` cleanly from Block 4 `#[test]` definitions (`no_leak=true`).                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap 1:1 external Rust 2024 unit-suite closing port ready for      : || [C.5] ENGINE    ||
// ||   :   Stage III missing unit suites (`common_unit.rs`, `cmake_unit.rs`, `md_unit.rs`, `makefile_unit.rs`).        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 4 sections green; 12B SuiteFlightCard & baton certify module parity.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Staged suite holds calmly without skipping assertions or hiding gaps.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Red test isolates regression cleanly via DAR without weakening checks.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken suite caliper or self-audit halts harness for partner diagnosis.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
