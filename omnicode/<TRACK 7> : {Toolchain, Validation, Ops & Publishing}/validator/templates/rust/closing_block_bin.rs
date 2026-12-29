// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & `main()` : `bin_flight_card`, `is_bin_ready` & `fn main() -> ExitCode`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / Tryte5 projectors + 4 POSIX exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Binary Seal     : `BIN_MODULE_ID`, `BIN_SEALED` baton & Block 4 A.5 proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_bin`, `commit_bin_exit_u8` & verified contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Flight Card, Readiness & `fn main() -> ExitCode` | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `bin_triad_gate` first, populates 12B `BinFlightCard`, and hosts `main() -> ExitCode`. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees CLI execution never begins if Block 4 preflight detects a broken contract| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `bin_flight_card`, `is_bin_ready`, `bin_status` & `main()` map `BinStatus` cleanly to POSIX codes.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card, Readiness Handshake & Process Entrypoint ([MIN/REQ]) ]--------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Thin `fn main()` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`BinFlightCard`] from Block 4 `A.5` [`bin_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice forwarded once to [`bin_proof_sheet`].
 *
 * # Returns
 * A fixed 12-byte [`BinFlightCard`] packing `rev = 5`, `baton_mask`, `macro_cpi`, `micro_si`,
 * `exit_code` (`0`, `1`, or `2`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - `exit_code == 0` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `[I-T7-0000 | Tryte5 245]`.
 * - `exit_code == 1` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 * - `exit_code == 2` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn bin_flight_card(args: &[&str]) -> BinFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = bin_proof_sheet(args);                                                                                  // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => BIN_EXIT_OK,                                                                                        // | || [C.1] FC_EX1    ||
        -1 => BIN_EXIT_ROLLBACK,                                                                                     // | || [C.1] FC_EX2    ||
        _ => BIN_EXIT_HALT,                                                                                          // | || [C.1] FC_EX3    ||
    };                                                                                                               // | || [C.1] FC_EXE    ||
    BinFlightCard {                                                                                                  // | || [C.1] FC_LIT    ||
        rev: BIN_INTERFACE_REV,                                                                                      // | || [C.1] FC_REV    ||
        baton_mask: if ps.earned_baton != 0 { 0x01 } else { 0x00 },                                                  // | || [C.1] FC_BATON  ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        exit_code,                                                                                                   // | || [C.1] FC_EXIT   ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this CLI binary earns a non-zero baton via [`bin_proof_sheet`] (`1x`).
 *
 * # Arguments
 * Takes no arguments; runs [`bin_proof_sheet`] against read-only `&["--help"]` once.
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-T7-0000 | Tryte5 245/0xF5 Await]` (`exit 0`).
 * - `false` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]` (`exit 2`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_bin_ready() -> bool {                                                                                      // | || [C.1] FN_RDY    ||
    bin_proof_sheet(&["--help"]).earned_baton != 0                                                                   // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight CLI startup diagnostics.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_bin_ready`].
 *
 * # Returns
 * Static ASCII status label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn bin_status() -> &'static str {                                                                                // | || [C.1] FN_STS    ||
    if is_bin_ready() { "READY" } else { "UNAVAILABLE" }                                                             // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
/**
 * Process entrypoint executing `PLAY -> PROJECT -> RECORD -> COMMIT` via `C.4` gate.
 *
 * # Arguments
 * Takes no arguments; constructs a preflight [`BinFlightCard`] and commits its POSIX exit code.
 *
 * # Returns
 * [`ExitCode`] wrapping `0` (`Proceed`/`Await`), `1` (`Rollback`), or `2` (`Halt`).
 *
 * # Panics & Invariants
 * Never panics; delegates exclusively through [`bin_flight_card`] and [`commit_bin_exit_u8`].
 *
 * # Diagnostic & DAR Codes
 * - `ExitCode(0)` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `[I-T7-0000 | Tryte5 245]`.
 * - `ExitCode(1)` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 * - `ExitCode(2)` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_MAIN  ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    let card = bin_flight_card(&["--help"]);                                                                         // | || [C.1] MAIN_CARD ||
    match commit_bin_exit_u8(&card) {                                                                                // | || [C.1] MAIN_CMT  ||
        Ok(code) => ExitCode::from(code),                                                                          // ==| || [C.1] MAIN_OK   ||
        Err(fault_code) => ExitCode::from(fault_code),                                                               // | || [C.1] MAIN_ERR  ||
    }                                                                                                                // | || [C.1] MAIN_RET  ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 preflight proof onto 4 safe-stop POSIX exits and Double/Triple-Rail traces.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees CLI callers never receive a false `exit 0` on validation or preflight fail.| || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Dispatch` back to exact fault site.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Preflight + library command cleared cleanly -> POSIX `exit 0` & 12B card green )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Help / version / read-only inquiry completed calmly -> POSIX `exit 0` )             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Validation or command fault detected -> POSIX `exit 1` with DAR diagnostics )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Preflight tripwire or malformed usage locks binary closed -> POSIX `exit 2` )       | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`BinFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`BinFlightCard`].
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
pub const fn project_bin_rail_label(card: &BinFlightCard) -> &'static str {                                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (BinStatus::Halt as i8) {                                             // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (BinStatus::Rollback as i8) {                                                         // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (BinStatus::Await as i8) {                                                            // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`BinFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`BinFlightCard`].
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
pub const fn project_bin_tryte5(card: &BinFlightCard) -> u8 {                                                        // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (BinStatus::Halt as i8) {                                             // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (BinStatus::Rollback as i8) {                                                         // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (BinStatus::Await as i8) {                                                            // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Binary Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `BIN_MODULE_ID` matching Block 1 `@id` and `BIN_SEALED` earned compile-time baton.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties thin CLI binaries directly to crate telemetry and self-audit checks with zero guesswork.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Binary Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Binary ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated binary identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII binary identifier verified by [`can_commit_bin`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const BIN_MODULE_ID: &str = "omnicode.trackN.bin.template_cli";                                                  // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time baton certifying Block 1..5 binary closure cleanly (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` and verified at compile time before `main()` commits exit `0`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const BIN_SEALED: u32 = 1;                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic CLI Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_bin` & `commit_bin_exit_u8`) + contract.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees POSIX `exit 0` emits ONLY when Block 4 `A.5` Proof Sheet releases a valid baton.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_bin` verifies 12B POD pins; `commit_bin_exit_u8` returns `Ok(0)` or `Err(1|2)`.         | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic POSIX Exit Gate ([STD]) ]-------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Exit Gate ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit a clean `exit 0`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`BinFlightCard`].
 *
 * # Returns
 * `true` strictly when `BIN_SEALED == 1`, `rev == BIN_INTERFACE_REV`, `baton_mask != 0`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `exit 0` eligible (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`).
 * - `false` -> rejected (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]` or `243/0xF3 Halt`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_bin(card: &BinFlightCard) -> bool {                                                          // | || [C.4] FN_CAN    ||
    BIN_SEALED == 1                                                                                                  // | || [C.4] CAN_SLD   ||
        && !BIN_MODULE_ID.is_empty()                                                                                 // | || [C.4] CAN_ID    ||
        && card.rev == BIN_INTERFACE_REV                                                                             // | || [C.4] CAN_REV   ||
        && card.baton_mask != 0                                                                                      // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (BinStatus::Await as i8)                                                                 // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_bin`] before releasing POSIX exit `0` or fault `1`/`2`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`BinFlightCard`].
 *
 * # Returns
 * `Ok(card.exit_code)` (`0`) when [`can_commit_bin`] holds.
 *
 * # Errors
 * Returns `Err(BIN_EXIT_HALT)` (`2`) on Halt or `Err(BIN_EXIT_ROLLBACK)` (`1`) on Rollback.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject CLI exit gate.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0)` -> `[T-T7-0000 | Tryte5 246/0xF6 Proceed]` or `[I-T7-0000 | Tryte5 245/0xF5 Await]`.
 * - `Err(1)` -> `[E-T7-0001 | Tryte5 244/0xF4 Rollback]`.
 * - `Err(2)` -> `[E-T7-0002 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_bin_exit_u8(card: &BinFlightCard) -> Result<u8, u8> {                                            // | || [C.4] FN_CMT    ||
    if !can_commit_bin(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (BinStatus::Halt as i8) {                                         // | || [C.4] CMT_H     ||
            return Err(BIN_EXIT_HALT);                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(BIN_EXIT_ROLLBACK);                                                                               // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(card.exit_code)                                                                                             // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with POSIX exit 1 or 2.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.bin | archetype=rust_bin_entry | role=cli_entrypoint                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=bin_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=template_schema                   | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Checks that the tool is healthy first, runs the command, and exits with clear codes.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `fn main() -> ExitCode` strictly in Block 5 `C.1 [EXEC]` after Block 4    : || [C.5] INTERMED  ||
// ||   :   preflight (`bin_flight_card`, `is_bin_ready`, `bin_status`) ready for `src/main.rs` and `bin/omnitool.rs`.  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap CLI closing port enforcing Sandwich    : || [C.5] ENGINE    ||
// ||   :   preflight, POSIX `0/1/2` exits, 12B `BinFlightCard` & ALGO-02 V2 3rd key with zero test or logic leakage.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Preflight + dispatch clear; process exits `0` with verified Flight Card.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help/read-only path rests calmly and exits `0` without side effects.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Validation or runtime fault exits `1` and points DAR cleanly to root cause.: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken preflight or usage tripwire locks binary closed and exits `2`.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
