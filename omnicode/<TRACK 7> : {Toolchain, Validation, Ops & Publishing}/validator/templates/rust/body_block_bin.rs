// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rust CLI Exit Mapping & Thin Dispatch     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] map_exit_code | [B.2] classify_args | [B.3] dispatch_thin | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] map_exit_code : Deterministic const mapper translating `BinStatus` to POSIX `u8`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] classify_args : Pure argument-count & flag pre-classifier (`Proceed/Await/Halt`).  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     dispatch_thin : Thin library-delegating runner returning `BinStatus` (no `main`).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY   : Strict zero-`main()` / zero-`#[cfg(test)]` Body contract lock.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic T4-to-POSIX Exit Mapper | Z=0 EXIT_MAP ]----------------------------------------+ || [B.1] EXIT_MAP  ||
// || | DOC: WHAT - Converts Quad-State `BinStatus` into stable POSIX `u8` and `std::process::ExitCode` values.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Every Track 7 binary must agree on exit codes (`0=OK/AWAIT`, `1=ROLLBACK`, `2=HALT`) for Make/CI.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `map_exit_u8` is pure `const fn`; `to_exit_code` wraps it in `ExitCode::from` with zero allocation. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State Exit Code Translators ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] MAP_FNS ||
// || | - - [ Group B.1.1.a: Const u8 Mapper & ExitCode Adapter ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Translates [`BinStatus`] into a deterministic POSIX exit code (`0`, `1`, or `2`).
 *
 * # Arguments
 * - `status`: Quad-state [`BinStatus`] outcome from preflight or dispatch.
 *
 * # Returns
 * `BIN_EXIT_OK` (`0`), `BIN_EXIT_ROLLBACK` (`1`), or `BIN_EXIT_HALT` (`2`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); total match over [`BinStatus`].
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `0` (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]`).
 * - `Await` -> `0` (`[I-T7-0000 | Tryte5 245/0xF5 Await]`).
 * - `Rollback` -> `1` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - `Halt` -> `2` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [B.1] DOC_U8    ||
#[must_use]                                                                                                          // | || [B.1] MU_U8     ||
pub const fn map_exit_u8(status: BinStatus) -> u8 {                                                                  // | || [B.1] FN_U8     ||
    match status {                                                                                                   // | || [B.1] U8_M      ||
        BinStatus::Proceed | BinStatus::Await => BIN_EXIT_OK,                                                      // ==| || [B.1] U8_OK     ||
        BinStatus::Rollback => BIN_EXIT_ROLLBACK,                                                                    // | || [B.1] U8_RB     ||
        BinStatus::Halt => BIN_EXIT_HALT,                                                                            // | || [B.1] U8_HL     ||
    }                                                                                                                // | || [B.1] U8_ME     ||
}                                                                                                                    // | || [B.1] FN_U8E    ||
/**
 * Wraps [`map_exit_u8`] into a standard [`ExitCode`] without panicking or allocating.
 *
 * # Arguments
 * - `status`: Quad-state [`BinStatus`] outcome to convert into a process exit status.
 *
 * # Returns
 * A standard [`ExitCode`] constructed from `map_exit_u8(status)` (`0`, `1`, or `2`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; thin adapter over [`map_exit_u8`].
 *
 * # Diagnostic & DAR Codes
 * Preserves exact `[T-T7-0000]` / `[I-T7-0000]` (`0`), `[E-T7-0001]` (`1`), and `[E-T7-0002]`
 * (`2`) exit semantics.
 */                                                                                                                  // | || [B.1] DOC_EC    ||
#[must_use]                                                                                                          // | || [B.1] MU_EC     ||
pub fn to_exit_code(status: BinStatus) -> ExitCode {                                                                 // | || [B.1] FN_EC     ||
    ExitCode::from(map_exit_u8(status))                                                                              // | || [B.1] EC_RET    ||
}                                                                                                                    // | || [B.1] FN_ECE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure CLI Argument Pre-Classifier | Z=0 ARG_CLASS ]------------------------------------------+ || [B.2] ARG_CLASS ||
// || | DOC: WHAT - Classifies raw argument slice cleanly into nominal proceed, read-only help await, or fault halt.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets binary tests verify usage handling without spawning subprocesses or mutating environment state.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure slice inspection returning `BinStatus` with zero heap allocation or I/O side effects.          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only CLI Arg Slice Classifier ([MIN/REQ]) ]-------------------------------------------------- | || [B.2.1] CLS_FN  ||
// || | - - [ Group B.2.1.a: Empty, Help & Command-Token Classifier ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Classifies CLI argument slice into `Proceed`, `Await` (`--help`), `Rollback`, or `Halt`.
 *
 * # Arguments
 * - `args`: Borrowed slice of CLI command arguments (excluding binary name `argv[0]`).
 *
 * # Returns
 * [`BinStatus::Await`] on empty/help, [`BinStatus::Halt`] on blank token `""`,
 * [`BinStatus::Rollback`] on `"--fail-probe"`, or [`BinStatus::Proceed`] otherwise.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and zero process/environment side effects.
 *
 * # Diagnostic & DAR Codes
 * - `None` or `--help`/`-h`/`help` -> `Await` (`[I-T7-0000 | Tryte5 245/0xF5 Await]`).
 * - `""` -> `Halt` (`[E-T7-0002 | Tryte5 243/0xF3 Halt]`).
 * - `--fail-probe` -> `Rollback` (`[E-T7-0001 | Tryte5 244/0xF4 Rollback]`).
 * - Valid command -> `Proceed` (`[T-T7-0000 | Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.2] DOC_CLS   ||
#[must_use]                                                                                                          // | || [B.2] MU_CLS    ||
pub fn classify_args(args: &[&str]) -> BinStatus {                                                                   // | || [B.2] FN_CLS    ||
    match args.first().copied() {                                                                                    // | || [B.2] CLS_M     ||
        None => BinStatus::Await,                                                                                    // | || [B.2] CLS_NONE  ||
        Some("--help" | "-h" | "help") => BinStatus::Await,                                                          // | || [B.2] CLS_HELP  ||
        Some("") => BinStatus::Halt,                                                                                 // | || [B.2] CLS_BAD   ||
        Some("--fail-probe") => BinStatus::Rollback,                                                                 // | || [B.2] CLS_FAIL  ||
        Some(_) => BinStatus::Proceed,                                                                             // ==| || [B.2] CLS_OK    ||
    }                                                                                                                // | || [B.2] CLS_ME    ||
}                                                                                                                    // | || [B.2] FN_CLSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Thin Library-Delegating Dispatch Seam | Z=0 DISPATCH ]----------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Bridges argument classification into the library crate's command dispatcher cleanly.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps binary crates thin facades over the shared library crate (`omnicheck::cli::*`).               | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `classify_args` and maps clean outcomes without owning heavy parser logic inside `bin`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Thin Binary Dispatch Entry ([STD]) ]--------------------------------------------------------------- | || [B.3.1] DSP_FN  ||
// || | - - [ Group B.3.1.a: Library-Facade Command Runner ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Dispatches CLI arguments through the thin binary seam returning [`BinStatus`].
 *
 * # Arguments
 * - `args`: Borrowed slice of CLI command tokens forwarded to [`classify_args`].
 *
 * # Returns
 * Quad-state [`BinStatus`] outcome mapped downstream to POSIX exit `0`, `1`, or `2`.
 *
 * # Panics & Invariants
 * Never panics; thin facade keeping heavy CLI command parsing inside the library crate.
 *
 * # Diagnostic & DAR Codes
 * Inherits exact `[T-T7-0000]`..`[E-T7-0002]` verdicts from [`classify_args`].
 */                                                                                                                  // | || [B.3] DOC_DSP   ||
#[must_use]                                                                                                          // | || [B.3] MU_DSP    ||
pub fn dispatch_thin(args: &[&str]) -> BinStatus {                                                                   // | || [B.3] FN_DSP    ||
    classify_args(args)                                                                                              // | || [B.3] DSP_DELEG ||
}                                                                                                                    // | || [B.3] FN_DSPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps exit-code translation and basic help checks tidy and separate from `main()`.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Houses exit mapping, pure argument classification, and thin library dispatch     : || [B.4] INTERMED  ||
// ||   :   cleanly inside Block 3 so every helper is unit-testable in Block 4 without spawning child processes.        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap thin binary body upholding strict      : || [B.4] ENGINE    ||
// ||   :   `no_leak=true` separation (`fn main()` dwells strictly in Block 5 `C.1 [EXEC]`, tests in Block 4 `A.4`).    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.bin | archetype=operational | subsystems=3 | zero_deps=true | zero_heap=true   : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=template_schema                  : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
