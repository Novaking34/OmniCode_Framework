// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 omnitool Stream Runner Leaf    | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/bin/omnitool/runner.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnitool.runner                                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 11B - Unified Toolchain Binary Stream Runner & Exit Mapper Leaf                     | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Unified Toolchain Binary (`omnitool`)                                           | || [M.4] SYSTEM    ||
// || | @role          Execute Buffered `omnitool` Invocations & Map T4 Verdicts Into Deterministic POSIX Exit Codes    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-11B Binary Stream Runner Leaf)               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stream-dispatch wrapper atop `omnicheck::cli::run_toolchain_cli`                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 (Exit 0) | IDEAL=1 (Exit 1) | MAX=2 (Usage Exit 2)                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omnitool/stages.rs + omnicheck::cli | out: omnitool/mod.rs & omnitool.rs | bit: 0x02         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero duplicated CLI flag parsing: routes all execution into `omnicheck::cli` cleanly.         | || [M.6] INVAR 2   ||
// || |                3. Deterministic `ExitCode` mapping (`0` Proceed/Await, `1` Rollback, `2` Usage/Halt).           | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 12:5                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD came down in the pillar of the cloud, and stood in the door of the tabernacle, and called     : || [Z:-1] KJV_TXT  ||
// ||   :   Aaron and Miriam: and they both came forth." [C16.176[+-00+]]                                               : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Proverbs 1:21                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "She calls at the head of noisy places. At the entrance of the city gates, she utters her words:"           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C16.176[+-00+]] (Numbers 12:5) | [C67.140[0+-0+]] (Proverbs 1:21) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Buffered toolchain runners bridge process streams into shared library dispatch cleanly         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2e4464d0aeb5f518dc9282bf:b383a3588178c0199eb0c43dcdb5bbe6c2d03f2903b3e7a9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs `omnitool` commands with clean output buffers and reliable exit codes so scripts: || [M.8] HUMAN     ||
// ||   :     and Makefiles always know whether validation passed, caught an issue, or rejected a bad flag.             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides generic `io::Write` execution plus captured `Vec<u8>` helpers for     : || [M.8] INTERMED  ||
// ||   :     `omnitool` stage plans, `all`, `gate`, `status`, and direct `omnicheck` tool forwarding.                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B runner leaf (`0x02`) binding `DIAG_OMNITOOL_RUNNER_`: || [M.8] ENGINE    ||
// ||   :     / `DIAG_OMNITOOL_BIN_USAGE_HALT` codes, 12B Flight Card, 16B Proof Sheet & C.4 baton commit gate.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | omnitool Stream Runner Axioms     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stream Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-11B `omnitool/runner.rs` intake pins, POD telemetry & exit codes (`O.1..6`). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc  : Closed `/*! ... */` docs pinning stream runner & DAR exit codes.         | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall : Strictly `std::{io, process}`, `super::stages` & `omnicheck::{cli,err}`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins  : Rev 5, leaf bit `0x02`, POSIX exit pins (`0`/`1`/`2`).                   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     POD Telemetry   : `RunnerStatus`, `RunnerCapture`, 12B FlightCard & 16B ProofSheet.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Model & Gate    : Tri-Audience projection + verified `@intake_posture`.                    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Stream Runner Module Documentation | Z=0 THRESHOLD ]---------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents the buffered `omnitool` command runner and its deterministic T4 exit-code mapping.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps stream invocation testable in-memory without spawning child binaries or duplicating CLI logic.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block cleanly inside `O.1.1`.                                          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Documentation ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-11B `omnitool` stream-buffered invocation runner and POSIX exit-code mapper.
 *
 * # For Everyday Builders & Non-Programmers
 * Runs any `omnitool` subcommand (`stages`, `gate`, `all`, `status`, `omnicheck ...`) cleanly
 * into caller-provided output streams with predictable `0/1/2` exit codes.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Thin zero-dep leaf (`0x02`) inside `omnitool_suite` (`0x03`) bridging `super::stages` (`0x01`)
 * and [`omnicheck::cli::run_toolchain_cli`] cleanly without re-implementing flag parsing.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CLI-1101 | Tryte5 246/0xF6 Proceed  | +1:PROCEED | exit 0]`: Clean chain completion.
 * - `[E-CLI-1102 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK| exit 2]`: Bad CLI flag or verb.
 * - `[E-CLI-1103 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK| exit 1]`: Chained audit rollback.
 * - `[E-CLI-1104 | Tryte5 243/0xF3 Halt     | NULL:HALT  | exit 2]`: Preflight or seal halt.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Standard, Sibling & `omnicheck` Library Import Firewall | Z=0 FIREWALL ]----------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::{io, process}`, `super::stages` & curated `omnicheck::{cli, error}` symbols.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`stages` -> `runner` -> `mod.rs` -> `omnitool.rs`) with zero cycles.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - All `use` declarations stay confined inside `O.2.1` with zero leakage into Blocks 3..5.             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard I/O, Sibling Stages & Library Imports ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Zero-Dep `std`, `stages` & `omnicheck` Bindings ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::io;                                                                                                         // | || [O.2] USE_IO    ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EXIT  ||
use super::stages::{OMNITOOL_STAGES_SEALED, is_omnitool_stages_ready};                                               // | || [O.2] USE_STG   ||
use omnicheck::cli::{                                                                                                // | || [O.2] USE_CLI0  ||
    EXIT_PROCEED, EXIT_ROLLBACK, EXIT_USAGE, TOOLCHAIN_BINARY_NAME, is_cli_ready,                                    // | || [O.2] USE_CLI1  ||
    run_toolchain_cli,                                                                                               // | || [O.2] USE_CLI2  ||
};                                                                                                                   // | || [O.2] USE_CLIE  ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_OMNITOOL_BIN_PREFLIGHT_HALT, DIAG_OMNITOOL_BIN_PROCEED, DIAG_OMNITOOL_BIN_ROLLBACK,                         // | || [O.2] USE_ER1   ||
    DIAG_OMNITOOL_BIN_USAGE, Tryte5Trunk,                                                                            // | || [O.2] USE_ER2   ||
};                                                                                                                 // ==| || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Runner Revision, Baton & Exit-Code Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x02`, and deterministic POSIX exit-code pins (`0`/`1`/`2`).                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees 1:1 exit-code parity between `omnitool` and `omnicheck::cli` under Make/CI harnesses.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Const pins verified compile-time inside Block 4 `A.1`.                                              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Leaf Bit & POSIX Exit Pins ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, `0x02` Bit & `0/1/2` Exit Constants ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface ABI revision pin for `omnitool::runner` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNITOOL_RUNNER_INTERFACE_REV: u32 = 5;                                                                  // ==| || [PIN] REV=5     ||
/**
 * Disjoint intra-suite baton bit for `omnitool::runner` (`0x02`).
 *
 * # Value & Invariants
 * Fixed at `0x02`; ORed by `omnitool/mod.rs` with `stages` (`0x01`) into `0x03`.
 *
 * # Diagnostic & DAR Codes
 * Withheld (`0x00`) on `[E-CLI-1103]` or `[E-CLI-1104]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const OMNITOOL_RUNNER_BATON_BIT: u32 = 0x02;                                                                   // ==| || [PIN] BIT=0x02  ||
/**
 * POSIX exit code emitted for clean `+1:PROCEED` and `0:AWAIT` runs (`0`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_PROCEED == 0`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[I-CLI-1101 | Tryte5 246/0xF6 Proceed]`.
 */                                                                                                                  // | || [O.3] DOC_EX0   ||
pub const RUNNER_EXIT_OK: u8 = EXIT_PROCEED;                                                                         // | || [PIN] EXIT_0    ||
/**
 * POSIX exit code emitted for `-1:ROLLBACK` validation faults (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_ROLLBACK == 1`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[E-CLI-1103 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.3] DOC_EX1   ||
pub const RUNNER_EXIT_ROLLBACK: u8 = EXIT_ROLLBACK;                                                                  // | || [PIN] EXIT_1    ||
/**
 * POSIX exit code emitted for `NULL:HALT` preflight or CLI usage errors (`2`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_USAGE == 2`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[E-CLI-1102]` or `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_EX2   ||
pub const RUNNER_EXIT_HALT: u8 = EXIT_USAGE;                                                                         // | || [PIN] EXIT_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Runner Status, Capture Record & 12B/16B PODs | Z=0 ONTOLOGY ]-------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `RunnerStatus`, `RunnerCapture`, `RunnerFlightCard` (12B), and `RunnerProofSheet` (16B).    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies captured stdout/stderr for unit tests and C-ABI POD telemetry for `omnitool/mod.rs`.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `RunnerStatus`, `RunnerCapture` & Stack POD Telemetry ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Enum, Capture Struct & 12B/16B PODs ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `omnitool::runner` stream invocations (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Command completed cleanly (`exit 0`).
 * - `Await (0)`: Read-only help/version/stages preview completed (`exit 0`).
 * - `Rollback (-1)`: Chained validation check reported rollback (`exit 1`).
 * - `Halt (-2)`: Usage syntax error or preflight tripwire (`exit 2`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Maps onto `DIAG_OMNITOOL_BIN_PROCEED..PREFLIGHT_HALT`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum RunnerStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** Nominal `+1:PROCEED` (`exit 0`, `[I-CLI-1101 | Tryte5 246]`). */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Read-only `0:AWAIT` (`exit 0`, `[I-CLI-1101 | Tryte5 245]`). */                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Validation fault `-1:ROLLBACK` (`exit 1`, `[E-CLI-1103 | Tryte5 244]`). */                                   // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Usage or preflight lockout `NULL:HALT` (`exit 2`, `[E-CLI-1104 | Tryte5 243]`). */                           // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Captured in-memory result returned by `run_captured_omnitool` for hermetic testing.
 *
 * # Fields
 * - `exit_code`: Exact POSIX [`ExitCode`] returned by `omnicheck::cli::run_toolchain_cli`.
 * - `stdout`: Captured UTF-8 standard output stream.
 * - `stderr`: Captured UTF-8 standard error stream.
 *
 * # Diagnostic & DAR Codes
 * Preserves all coded DAR output written to `stdout`/`stderr` verbatim.
 */                                                                                                                  // | || [O.4] DOC_CAP   ||
#[derive(Debug)]                                                                                                     // | || [O.4] CAP_DRV   ||
pub struct RunnerCapture {                                                                                           // | || [O.4] CAP_DEF   ||
    /** Deterministic POSIX [`ExitCode`] (`0`, `1`, or `2`). */                                                      // | || [O.4] CAP_F1    ||
    pub exit_code: ExitCode,                                                                                         // | || [O.4] CAP_EC    ||
    /** Captured standard output text. */                                                                            // | || [O.4] CAP_F2    ||
    pub stdout: String,                                                                                              // | || [O.4] CAP_OUT   ||
    /** Captured standard error text. */                                                                             // | || [O.4] CAP_F3    ||
    pub stderr: String,                                                                                              // | || [O.4] CAP_ERR   ||
}                                                                                                                  // ==| || [O.4] CAP_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `omnitool::runner`.
 *
 * # Fields
 * - `rev`, `baton_mask`: Interface rev (`5`) and earned leaf baton (`0x02` or `0x00`).
 * - `macro_cpi`, `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `exit_code`, `reserved`: Mapped POSIX exit (`0`/`1`/`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * Projected via `C.2` onto `DIAG_OMNITOOL_BIN_PROCEED..PREFLIGHT_HALT`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct RunnerFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Interface revision (`OMNITOOL_RUNNER_INTERFACE_REV == 5`). */                                                // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /** Earned leaf baton (`0x02` on ready, `0x00` on fault). */                                                     // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** Macro CPI- self-audit rail (`+1` clear, `-2` halt). */                                                       // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Mapped POSIX exit code (`0`, `1`, or `2`). */                                                                // | || [O.4] FC_F5     ||
    pub exit_code: u8,                                                                                               // | || [POD] EXIT      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: Leaf baton (`0x02`), `0x000F`, subcode.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof tuple.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * `escalation_code == 0` on pass, else `1102`/`1103`/`1104`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct RunnerProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`0x02` when valid and sound, else `0`). */                                                // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` full pass). */                                                // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`1102`, `1103`, or `1104`). */                                            // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live invocation verdict (`+1`, `0`, `-1`, or `-2`). */                                             // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Routes every `omnitool` command cleanly into buffered streams with predictable exits.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `super::stages`, `omnicheck::cli`, `RunnerCapture`, and 12B/16B PODs in     : || [O.5] INTERMED  ||
// ||   :   Block 2 before Block 3 defines stream execution and T4-to-POSIX exit translation.                           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_opening.lib` (`0x02`) locking downward          : || [O.5] ENGINE    ||
// ||   :   `OMNITOOL_STAGES_SEALED == 1` dependency and deterministic `0/1/2` exit parity with `omnicheck::cli`.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stream Runner & Exit Mapper               | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Exit Maps | [B.2] Stream Dispatch | [B.3] Status Eval | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Exit Maps      : `map_runner_exit_u8` & `to_runner_exit_code` (`0`/`1`/`2`).       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Stream Dispatch: `run_omnitool_streams` & `run_captured_omnitool` capture helper.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Eval    : `eval_runner_status` classifying readiness & execution outcomes.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY    : Pure stream wrapper boundary free of duplicate CLI flag parsers.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic T4-to-POSIX Exit Mapper | Z=0 EXIT_MAP ]----------------------------------------+ || [B.1] EXIT_MAP  ||
// || | DOC: WHAT - Converts `RunnerStatus` cleanly into stable POSIX `u8` (`0`/`1`/`2`) and `std::process::ExitCode`.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omnitool` exit status 100% identical to standalone `omnicheck` across scripts & CI gates.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn map_runner_exit_u8` wrapped by `to_runner_exit_code` cleanly inside `B.1.1`.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State Exit Translators ([MIN/REQ]) ]---------------------------------------------------------- | || [B.1.1] MAP_FNS ||
// || | - - [ Group B.1.1.a: `map_runner_exit_u8` & `to_runner_exit_code` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Translates [`RunnerStatus`] into a deterministic POSIX exit code (`0`, `1`, or `2`).
 *
 * # Arguments
 * - `status`: Quad-state [`RunnerStatus`] outcome from preflight or invocation.
 *
 * # Returns
 * `RUNNER_EXIT_OK` (`0`), `RUNNER_EXIT_ROLLBACK` (`1`), or `RUNNER_EXIT_HALT` (`2`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); total match across all four variants.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed`/`Await` -> `0` (`[I-CLI-1101 | 246/245]`).
 * - `Rollback` -> `1` (`[E-CLI-1103 | 244]`) | `Halt` -> `2` (`[E-CLI-1104 | 243]`).
 */                                                                                                                  // | || [B.1] DOC_U8    ||
#[must_use]                                                                                                          // | || [B.1] MU_U8     ||
pub const fn map_runner_exit_u8(status: RunnerStatus) -> u8 {                                                        // | || [B.1] FN_U8     ||
    match status {                                                                                                   // | || [B.1] U8_M      ||
        RunnerStatus::Proceed | RunnerStatus::Await => RUNNER_EXIT_OK,                                             // ==| || [B.1] U8_OK     ||
        RunnerStatus::Rollback => RUNNER_EXIT_ROLLBACK,                                                              // | || [B.1] U8_RB     ||
        RunnerStatus::Halt => RUNNER_EXIT_HALT,                                                                      // | || [B.1] U8_HL     ||
    }                                                                                                                // | || [B.1] U8_ME     ||
}                                                                                                                    // | || [B.1] FN_U8E    ||
/**
 * Wraps [`map_runner_exit_u8`] into a standard [`ExitCode`] without panicking or allocating.
 *
 * # Arguments
 * - `status`: Quad-state [`RunnerStatus`] outcome to wrap.
 *
 * # Returns
 * Standard [`ExitCode`] carrying `0`, `1`, or `2`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Preserves `[I-CLI-1101]` (`0`), `[E-CLI-1103]` (`1`), and `[E-CLI-1102]`/`[E-CLI-1104]` (`2`).
 */                                                                                                                  // | || [B.1] DOC_EC    ||
pub fn to_runner_exit_code(status: RunnerStatus) -> ExitCode {                                                       // | || [B.1] FN_EC     ||
    ExitCode::from(map_runner_exit_u8(status))                                                                     // ==| || [B.1] EC_RET    ||
}                                                                                                                    // | || [B.1] FN_ECE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Buffered Stream Invocation & Capture Driver | Z=0 DISPATCH ]--------------------------------+ || [B.2] DISPATCH  ||
// || | DOC: WHAT - Bridges caller-provided streams into `omnicheck::cli::run_toolchain_cli` & provides capture helper. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps process stdio in `omnitool.rs` while letting unit tests assert exact output without spawning. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `run_omnitool_streams` delegates directly; `run_captured_omnitool` collects UTF-8 `RunnerCapture`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stream Delegation & In-Memory Capture Helpers ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] RUN_FNS ||
// || | - - [ Group B.2.1.a: `run_omnitool_streams` & `run_captured_omnitool` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Executes a unified `omnitool` CLI invocation writing directly into caller-supplied streams.
 *
 * # Arguments
 * - `args`: CLI argument tokens excluding binary name `argv[0]`.
 * - `out`: Writable standard-output sink (locked stdout in production, `Vec<u8>` in tests).
 * - `err`: Writable standard-error sink (locked stderr in production, `Vec<u8>` in tests).
 *
 * # Returns
 * Deterministic POSIX [`ExitCode`] returned verbatim by [`omnicheck::cli::run_toolchain_cli`].
 *
 * # Panics & Invariants
 * Never panics on invalid flags, missing targets, or broken pipes; zero duplicated parsing logic.
 *
 * # Diagnostic & DAR Codes
 * - `ExitCode(0)`: `[I-CLI-1101 | 246/245]` | `ExitCode(1)`: `[E-CLI-1103 | 244]`.
 * - `ExitCode(2)`: `[E-CLI-1102 | 244]` or `[E-CLI-1104 | 243]`.
 */                                                                                                                  // | || [B.2] DOC_STR   ||
pub fn run_omnitool_streams(                                                                                         // | || [B.2] FN_STR0   ||
    args: &[String], out: &mut impl io::Write, err: &mut impl io::Write,                                             // | || [B.2] FN_STR1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_STR    ||
    run_toolchain_cli(args, out, err)                                                                              // ==| || [B.2] STR_RET   ||
}                                                                                                                    // | || [B.2] FN_STRE   ||
/**
 * Runs an `omnitool` command slice in-memory and captures its exit code, stdout, and stderr.
 *
 * # Arguments
 * - `args`: Borrowed string-slice tokens passed to [`run_omnitool_streams`].
 *
 * # Returns
 * [`RunnerCapture`] containing exact [`ExitCode`] plus lossy UTF-8 `stdout` and `stderr`.
 *
 * # Panics & Invariants
 * Never panics; pure in-memory capture with zero process spawning or environment mutation.
 *
 * # Diagnostic & DAR Codes
 * Preserves all `[I/E-CLI-*]` messages emitted by `omnicheck::cli` verbatim in `stdout`/`stderr`.
 */                                                                                                                  // | || [B.2] DOC_CAP   ||
#[must_use]                                                                                                          // | || [B.2] MU_CAP    ||
pub fn run_captured_omnitool(args: &[&str]) -> RunnerCapture {                                                       // | || [B.2] FN_CAP    ||
    let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();                                        // | || [B.2] CAP_OWN   ||
    let mut out = Vec::new();                                                                                        // | || [B.2] CAP_OUT   ||
    let mut err = Vec::new();                                                                                        // | || [B.2] CAP_ERR   ||
    let exit_code = run_omnitool_streams(&owned, &mut out, &mut err);                                                // | || [B.2] CAP_RUN   ||
    RunnerCapture {                                                                                                  // | || [B.2] CAP_LIT   ||
        exit_code,                                                                                                   // | || [B.2] CAP_EC    ||
        stdout: String::from_utf8_lossy(&out).into_owned(),                                                          // | || [B.2] CAP_SO    ||
        stderr: String::from_utf8_lossy(&err).into_owned(),                                                          // | || [B.2] CAP_SE    ||
    }                                                                                                              // ==| || [B.2] CAP_RET   ||
}                                                                                                                    // | || [B.2] FN_CAPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Runner Status Evaluator | Z=0 STATUS ]----------------------------------------+ || [B.3] STATUS    ||
// || | DOC: WHAT - Classifies `(stages_ready, cli_ready, usage_err, rollback, read_only)` into [`RunnerStatus`].       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card deterministically without disk or stdio access.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` prioritizing `Halt` -> `Rollback` -> `Await` -> `Proceed` cleanly inside `B.3.1`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Runner Evaluator ([STD]) ]-------------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: `eval_runner_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies runner dependency readiness and invocation posture into [`RunnerStatus`].
 *
 * # Arguments
 * - `stages_ready`: Whether `omnitool::stages` (`0x01`) passed preflight.
 * - `cli_ready`: Whether `omnicheck::cli` (`0x0800`) passed preflight.
 * - `usage_err`: Whether CLI argument parsing reported a usage syntax fault.
 * - `rollback`: Whether a chained audit returned `-1:ROLLBACK`.
 * - `read_only`: Whether the command was an informational preview (`--help`/`--version`/`stages`).
 *
 * # Returns
 * [`RunnerStatus::Halt`], [`RunnerStatus::Rollback`], [`RunnerStatus::Await`], or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); Halt precedence dominates Rollback and Await.
 *
 * # Diagnostic & DAR Codes
 * - Unready deps or `usage_err` -> `Halt` (`[E-CLI-1102]` / `[E-CLI-1104]`).
 * - `rollback` -> `Rollback` (`[E-CLI-1103]`) | `read_only` -> `Await` | else `Proceed`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_runner_status(                                                                                     // | || [B.3] FN_EV0    ||
    stages_ready: bool, cli_ready: bool, usage_err: bool, rollback: bool, read_only: bool,                           // | || [B.3] FN_EV1    ||
) -> RunnerStatus {                                                                                                  // | || [B.3] FN_EV     ||
    if !stages_ready || !cli_ready || usage_err {                                                                    // | || [B.3] EV_H0     ||
        RunnerStatus::Halt                                                                                           // | || [B.3] EV_H1     ||
    } else if rollback {                                                                                             // | || [B.3] EV_R0     ||
        RunnerStatus::Rollback                                                                                       // | || [B.3] EV_R1     ||
    } else if read_only {                                                                                            // | || [B.3] EV_A0     ||
        RunnerStatus::Await                                                                                          // | || [B.3] EV_A1     ||
    } else {                                                                                                         // | || [B.3] EV_P0     ||
        RunnerStatus::Proceed                                                                                      // ==| || [B.3] EV_P1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Routes every `omnitool` command cleanly with consistent `0/1/2` exit codes.            : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates stream delegation and in-memory UTF-8 capture from OS `stdin`/`stdout` : || [B.4] INTERMED  ||
// ||   :   locking so binary behavior is 100% testable without subprocess flake.                                       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_body.lib` (`0x02`) keeping zero `#[test]` or    : || [B.4] ENGINE    ||
// ||   :   `fn main()` leakage inside Block 3.                                                                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stream Runner 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stream Runner 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-11B `omnitool/runner.rs` 4x4 proof bench, Signal Triad, DAR map & Proof Sheet.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 static assertions locking Rev 5, `0x02`, exits `0/1/2` & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `omnitool_runner_self_audit` verifying stages/CLI readiness & exit maps.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `omnitool_runner_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite testing captured `omnitool` invocations.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `omnitool_runner_proof_sheet` (16B POD, 1x eval, `0x02` baton).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_lib_qa`).              | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (preview) | -1:ROLLBACK (`E-CLI-1103`) | NULL:HALT (`E-CLI-1102`/`1104`).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Runner Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 static `const _: () = assert!` calipers across Rev 5, `0x02`, exits `0/1/2`, `stages` seal. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents exit-code or POD layout drift before `omnitool` can link.                                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; paired with `omnitool_runner_static_proof()` cleanly inside `A.1.1`.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Baton, Exit & Layout Calipers ([MIN/REQ]) ]--------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Calipers & Static Proof Latch ] - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(OMNITOOL_RUNNER_INTERFACE_REV == 5 && OMNITOOL_RUNNER_BATON_BIT == 0x02);                    // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OMNITOOL_STAGES_SEALED == 1);                                                                // ==| || [A.1] STG_SEAL  ||
const _: () = assert!(RUNNER_EXIT_OK == 0 && RUNNER_EXIT_ROLLBACK == 1 && RUNNER_EXIT_HALT == 2);                  // ==| || [A.1] EXIT_PIN  ||
const _: () = assert!(core::mem::size_of::<RunnerFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<RunnerProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (RunnerStatus::Proceed as i8) == 1 && (RunnerStatus::Await as i8) == 0                                           // | || [A.1] T4_POS    ||
        && (RunnerStatus::Rollback as i8) == -1 && (RunnerStatus::Halt as i8) == -2                                  // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Compile-time static proof latch certifying `omnitool::runner` pins & 12B/16B POD layout.
 *
 * # Arguments
 * Takes no arguments (`const fn`).
 *
 * # Returns
 * `true` iff Rev 5, bit `0x02`, `OMNITOOL_STAGES_SEALED == 1`, exits `0/1/2` & POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * `false` trips `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn omnitool_runner_static_proof() -> bool {                                                                // | || [A.1] FN_SP     ||
    OMNITOOL_RUNNER_INTERFACE_REV == 5                                                                               // | || [A.1] SP_1      ||
        && OMNITOOL_RUNNER_BATON_BIT == 0x02                                                                         // | || [A.1] SP_2      ||
        && OMNITOOL_STAGES_SEALED == 1                                                                               // | || [A.1] SP_3      ||
        && RUNNER_EXIT_OK == 0                                                                                       // | || [A.1] SP_4      ||
        && RUNNER_EXIT_ROLLBACK == 1                                                                                 // | || [A.1] SP_5      ||
        && RUNNER_EXIT_HALT == 2                                                                                     // | || [A.1] SP_6      ||
        && core::mem::size_of::<RunnerFlightCard>() == 12                                                            // | || [A.1] SP_7      ||
        && core::mem::size_of::<RunnerProofSheet>() == 16                                                          // ==| || [A.1] SP_8      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Runner Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `stages` & `cli` readiness, binary name, exit maps & fault inversion without disk I/O.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `omnitool/mod.rs` never exposes a broken stream runner to `src/bin/omnitool.rs`.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check inside `omnitool_runner_self_audit()`.                                   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stream Runner Self-Audit Probe ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: `omnitool_runner_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive preflight self-audit for `omnitool::runner`.
 *
 * # Arguments
 * Takes no arguments; checks static proof, `stages` & `cli` readiness, and exit/status polarity.
 *
 * # Returns
 * `Ok(())` when all runner invariants and downward dependencies hold.
 *
 * # Errors
 * Returns `Err("E-CLI-1104")` if static calipers, downward readiness, or exit mappings drifted.
 *
 * # Panics & Invariants
 * Never panics; non-destructive, zero subprocess spawning.
 *
 * # Diagnostic & DAR Codes
 * - Failure -> `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn omnitool_runner_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] SELF      ||
    if !omnitool_runner_static_proof()                                                                               // | || [A.2] SA_SP     ||
        || TOOLCHAIN_BINARY_NAME != "omnitool"                                                                       // | || [A.2] SA_NM     ||
        || !is_omnitool_stages_ready()                                                                               // | || [A.2] SA_STG    ||
        || !is_cli_ready()                                                                                           // | || [A.2] SA_CLI    ||
        || map_runner_exit_u8(RunnerStatus::Proceed) != 0                                                            // | || [A.2] SA_E0     ||
        || map_runner_exit_u8(RunnerStatus::Await) != 0                                                              // | || [A.2] SA_EA     ||
        || map_runner_exit_u8(RunnerStatus::Rollback) != 1                                                           // | || [A.2] SA_E1     ||
        || map_runner_exit_u8(RunnerStatus::Halt) != 2                                                               // | || [A.2] SA_E2     ||
        || eval_runner_status(true, true, false, false, false) != RunnerStatus::Proceed                              // | || [A.2] SA_EV1    ||
        || eval_runner_status(true, true, false, true, false) != RunnerStatus::Rollback                              // | || [A.2] SA_EV2    ||
        || eval_runner_status(true, true, true, false, false) != RunnerStatus::Halt                                  // | || [A.2] SA_EV3    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("E-CLI-1104");                                                                                    // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omnitool_runner_triad_gate` and publishes 4-Signal Quad + `DAR_MAP` fault coordinates.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever runner self-audit regresses before handing off `0x02`.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `omnitool_runner_self_audit` + `eval_runner_status` inside `A.3.1`.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `omnitool_runner_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad interlock gate for `omnitool::runner`.
 *
 * # Arguments
 * - `usage_err`: `true` to simulate a usage syntax failure (`Halt`).
 * - `rollback`: `true` to simulate a chained validation rollback (`Rollback`).
 * - `read_only`: `true` to classify an informational preview (`Await`).
 *
 * # Returns
 * [`RunnerStatus::Halt`], [`RunnerStatus::Rollback`], [`RunnerStatus::Await`], or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`omnitool_runner_self_audit`] before evaluating parameters.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure or `usage_err` -> `Halt` (`[E-CLI-1102]`/`[E-CLI-1104]`).
 * - `rollback` -> `[E-CLI-1103]` | `read_only` -> `0:AWAIT` | else `[I-CLI-1101]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn omnitool_runner_triad_gate(                                                                                   // | || [A.3] TRIAD_0   ||
    usage_err: bool, rollback: bool, read_only: bool,                                                                // | || [A.3] TRIAD_1   ||
) -> RunnerStatus {                                                                                                  // | || [A.3] TRIAD_FN  ||
    if omnitool_runner_self_audit().is_err() {                                                                       // | || [A.3] GATE_WIRE ||
        return RunnerStatus::Halt;                                                                                   // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_runner_status(true, true, usage_err, rollback, read_only)                                                 // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Runner Signal Semantics                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exit_pins@R20 | A.2=runner_self_audit@R10 | A.3=triad_gate@R15 | A.4=runner_unit_suite@R5    | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests over `run_captured_omnitool`, faults, Proof Sheet & commit gate. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies live `omnitool stages`/`--version` capture and bad-flag `exit 2` with zero subprocesses.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Stream Runner Tests ([STD]) ]-------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_omnitool_runner_sec1_always_pass_captured_stages_and_version() {                                         // | || [A.4] SEC1_PASS ||
        let ver = run_captured_omnitool(&["--version"]);                                                             // | || [A.4] T1_VER    ||
        assert_eq!(ver.exit_code, ExitCode::from(0));                                                                // | || [A.4] T1_VEC    ||
        assert!(ver.stdout.contains("omnitool"));                                                                    // | || [A.4] T1_VOUT   ||
        let stg = run_captured_omnitool(&["stages"]);                                                                // | || [A.4] T1_STG    ||
        assert_eq!(stg.exit_code, ExitCode::from(0));                                                                // | || [A.4] T1_SEC    ||
        assert!(stg.stdout.contains("status") && stg.stdout.contains("track"));                                      // | || [A.4] T1_SOUT   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_omnitool_runner_sec2_never_fail_rejects_bad_flag() {                                                     // | || [A.4] SEC2_FAIL ||
        let bad = run_captured_omnitool(&["--bogus-runner-flag"]);                                                   // | || [A.4] T2_BAD    ||
        assert_eq!(bad.exit_code, ExitCode::from(2));                                                                // | || [A.4] T2_EC     ||
        assert!(!bad.stderr.is_empty());                                                                             // | || [A.4] T2_ERR    ||
        assert_eq!(                                                                                                  // | || [A.4] T2_RB0    ||
            omnitool_runner_triad_gate(false, true, false), RunnerStatus::Rollback,                                  // | || [A.4] T2_RB1    ||
        );                                                                                                           // | || [A.4] T2_RB     ||
        assert_eq!(omnitool_runner_triad_gate(true, false, false), RunnerStatus::Halt);                              // | || [A.4] T2_HL     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_omnitool_runner_sec3_invariants_exit_codes_and_await() {                                                 // | || [A.4] SEC3_INV  ||
        assert!(omnitool_runner_static_proof());                                                                     // | || [A.4] T3_SP     ||
        assert_eq!(to_runner_exit_code(RunnerStatus::Proceed), ExitCode::from(0));                                   // | || [A.4] T3_E0     ||
        assert_eq!(to_runner_exit_code(RunnerStatus::Await), ExitCode::from(0));                                     // | || [A.4] T3_EA     ||
        assert_eq!(to_runner_exit_code(RunnerStatus::Rollback), ExitCode::from(1));                                  // | || [A.4] T3_E1     ||
        assert_eq!(to_runner_exit_code(RunnerStatus::Halt), ExitCode::from(2));                                      // | || [A.4] T3_E2     ||
        assert_eq!(omnitool_runner_triad_gate(false, false, true), RunnerStatus::Await);                             // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_omnitool_runner_sec4_emergence_proof_card_and_commit() {                                                 // | || [A.4] SEC4_EMER ||
        let ps = omnitool_runner_proof_sheet(false, false, false);                                                   // | || [A.4] T4_PS     ||
        assert_eq!(ps.earned_baton, OMNITOOL_RUNNER_BATON_BIT);                                                      // | || [A.4] T4_BTN    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        let card = omnitool_runner_flight_card(false, false, false);                                                 // | || [A.4] T4_CRD    ||
        assert_eq!(commit_omnitool_runner_baton(&card), Ok(OMNITOOL_RUNNER_BATON_BIT));                              // | || [A.4] T4_CMT    ||
        assert!(is_omnitool_runner_ready());                                                                         // | || [A.4] T4_RDY    ||
        assert_eq!(omnitool_runner_status(), "READY");                                                               // | || [A.4] T4_STS    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & `0x02` Baton) | Z=0 PROOF SYNTHESIS ]--------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `RunnerProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `0x02`.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 `omnitool_runner_flight_card` and `omnitool/mod.rs` O(1) proof consumption.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, self-audit, status gate & seal constant once inside `A.5.1`.                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omnitool_runner_proof_sheet` (16B POD) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`RunnerProofSheet`].
 *
 * # Arguments
 * - `usage_err`: `true` to simulate a usage syntax error (`E-CLI-1102`).
 * - `rollback`: `true` to simulate a chained audit rollback (`E-CLI-1103`).
 * - `read_only`: `true` for calm read-only preview (`0:AWAIT`).
 *
 * # Returns
 * Exact 16-byte [`RunnerProofSheet`] earning `0x02` strictly when `validity > 0 && t4 >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` synthesis, zero subprocesses.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on pass, `1102` on usage fault, `1103` on rollback, or `1104` on self-audit halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omnitool_runner_proof_sheet(                                                                                  // | || [A.5] FN_PS0    ||
    usage_err: bool, rollback: bool, read_only: bool,                                                                // | || [A.5] FN_PS1    ||
) -> RunnerProofSheet {                                                                                              // | || [A.5] FN_PS     ||
    let s1: i8 = if omnitool_runner_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let s2: i8 = if omnitool_runner_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let st = if s2 > 0 { eval_runner_status(true, true, usage_err, rollback, read_only) }                            // | || [A.5] PS_ST0    ||
        else { RunnerStatus::Halt };                                                                                 // | || [A.5] PS_ST1    ||
    let s3 = st as i8;                                                                                               // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 > 0 && s2 > 0 && s3 >= 0 && OMNITOOL_RUNNER_SEALED == 1 {                                     // | || [A.5] PS_S4A    ||
        s3                                                                                                           // | || [A.5] PS_S4B    ||
    } else { s3.min(-1) };                                                                                           // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 }                                                            // | || [A.5] PS_VAL0   ||
        else if s1 <= 0 || s2 <= 0 { -2 } else { -1 };                                                               // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 }                                                            // | || [A.5] PS_SND0   ||
        else if validity == 1 && t4 == 0 { 0 } else { -1 };                                                          // | || [A.5] PS_SND    ||
    let esc: u16 = if validity > 0 { 0 }                                                                             // | || [A.5] PS_E0     ||
        else if s1 <= 0 || s2 <= 0 { DIAG_OMNITOOL_BIN_PREFLIGHT_HALT.subcode }                                      // | || [A.5] PS_E1     ||
        else if usage_err { DIAG_OMNITOOL_BIN_USAGE.subcode }                                                        // | || [A.5] PS_E2     ||
        else { DIAG_OMNITOOL_BIN_ROLLBACK.subcode };                                                                 // | || [A.5] PS_E3     ||
    let earned: u32 = if validity > 0 && t4 >= 0 { OMNITOOL_RUNNER_BATON_BIT } else { 0 };                           // | || [A.5] PS_BTN    ||
    RunnerProofSheet {                                                                                               // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `omnitool` commands capture clean output and reject bad flags predictably.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs static exit/POD calipers, self-audit & 4 hermetic capture tests cleanly.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_audit.lib` certifying `0x02` via 16B ProofSheet.: || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card   : Sandwich `omnitool_runner_flight_card`, `is_*_ready` & `*_status`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors: Double-Rail, Tryte5 & DAR subcode projectors + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `OMNITOOL_RUNNER_MODULE_ID`, `OMNITOOL_RUNNER_SEALED = 1` & A.5.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_omnitool_runner`, `commit_omnitool_runner_baton` (0x02).| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Runner Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `RunnerFlightCard` from Block 4 `omnitool_runner_proof_sheet` (1x) + status ports.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omnitool/mod.rs` verify stream runner readiness in O(1) without spawning child processes.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap stack POD projection cleanly inside `C.1.1`.                                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Non-Panicking Readiness Handshake ([MIN/REQ]) ]--------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `omnitool_runner_flight_card`, `is_omnitool_runner_ready` & `omnitool_runner_status` ] -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte [`RunnerFlightCard`] from Block 4 `A.5` [`omnitool_runner_proof_sheet`].
 *
 * # Arguments
 * - `usage_err`: `true` to simulate a usage syntax error (`exit 2`).
 * - `rollback`: `true` to simulate a chained audit rollback (`exit 1`).
 * - `read_only`: `true` for calm read-only preview (`0:AWAIT`, `exit 0`).
 *
 * # Returns
 * Exact 12-byte [`RunnerFlightCard`] carrying Rev 5, earned `0x02` baton, Double-Rail & POSIX exit.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; invokes Block 4 Proof Sheet strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `baton_mask = 0x02`, `exit_code = 0` (`[I-CLI-1101]`).
 * - Fault -> `baton_mask = 0x00`, `exit_code = 1` or `2` (`[E-CLI-1102..1104]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn omnitool_runner_flight_card(                                                                                  // | || [C.1] FN_FC0    ||
    usage_err: bool, rollback: bool, read_only: bool,                                                                // | || [C.1] FN_FC1    ||
) -> RunnerFlightCard {                                                                                              // | || [C.1] FN_FC     ||
    let ps = omnitool_runner_proof_sheet(usage_err, rollback, read_only);                                            // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => RUNNER_EXIT_OK,                                                                                     // | || [C.1] FC_EX1    ||
        -1 => RUNNER_EXIT_ROLLBACK,                                                                                  // | || [C.1] FC_EX2    ||
        _ => RUNNER_EXIT_HALT,                                                                                       // | || [C.1] FC_EX3    ||
    };                                                                                                               // | || [C.1] FC_EXE    ||
    RunnerFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        rev: OMNITOOL_RUNNER_INTERFACE_REV,                                                                          // | || [C.1] FC_REV    ||
        baton_mask: ps.earned_baton,                                                                                 // | || [C.1] FC_BTN    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        exit_code,                                                                                                   // | || [C.1] FC_EX     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `omnitool::runner` earns leaf baton `0x02` cleanly (`1x`).
 *
 * # Arguments
 * Takes no arguments; inspects `omnitool_runner_proof_sheet(false, false, false).earned_baton`.
 *
 * # Returns
 * `true` strictly when `earned_baton == OMNITOOL_RUNNER_BATON_BIT` (`0x02`), else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-CLI-1101 | 246]` | `false` -> `[E-CLI-1104 | 243]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omnitool_runner_ready() -> bool {                                                                          // | || [C.1] FN_RDY    ||
    omnitool_runner_proof_sheet(false, false, false).earned_baton == OMNITOOL_RUNNER_BATON_BIT                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-11B runner health probes.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_omnitool_runner_ready`].
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[I-CLI-1101]` | `"UNAVAILABLE"` -> `[E-CLI-1104]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn omnitool_runner_status() -> &'static str {                                                                    // | || [C.1] FN_STS    ||
    if is_omnitool_runner_ready() { "READY" } else { "UNAVAILABLE" }                                                 // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `RunnerFlightCard` onto 4 safe-stop positions, Tryte5 sentinels & DAR subcodes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping preserves deterministic POSIX exits (`0/1/2`) and exact DAR traceability.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors using `Tryte5Trunk` and `DIAG_OMNITOOL_BIN_*` inside `C.2.1`.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail & Tryte5/Subcode Projectors ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Clean stream dispatch (`I-CLI-1101`, `exit 0`); baton `0x02` earned )               | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only `--help`/`--version`/`stages` preview (`exit 0`) )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Chained audit fault (`E-CLI-1103`, `exit 1`) -> Closing <-- Audit localization )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Bad flag (`E-CLI-1102`) or preflight halt (`E-CLI-1104`, `exit 2`) locks closed )   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`RunnerFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RunnerFlightCard`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `1104`/`1102` | `"THROW:ROLLBACK"` -> `1103` | `"CLEAR:*"` -> `1101`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_omnitool_runner_rail_label(card: &RunnerFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (RunnerStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (RunnerStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (RunnerStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`RunnerFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RunnerFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte from [`Tryte5Trunk`] (`243`, `244`, `245`, or `246`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `246`/`245` (`[I-CLI-1101]`) | `244` (`[E-CLI-1103]`) | `243` (`[E-CLI-1104]`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_omnitool_runner_tryte5(card: &RunnerFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (RunnerStatus::Halt as i8) {                                          // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt as u8                                                                                      // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (RunnerStatus::Rollback as i8) {                                                      // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback as u8                                                                                  // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (RunnerStatus::Await as i8) {                                                         // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await as u8                                                                                     // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed as u8                                                                                 // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`RunnerFlightCard`] onto its numeric Rung-11B DAR subcode (`1101..=1104`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RunnerFlightCard`].
 *
 * # Returns
 * `1101` (`Proceed`/`Await`), `1103` (`Rollback`), or `1104` (`Halt`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Binds `DIAG_OMNITOOL_BIN_PROCEED`, `ROLLBACK`, and `PREFLIGHT_HALT` cleanly.
 */                                                                                                                  // | || [C.2] DOC_SUB   ||
#[must_use]                                                                                                          // | || [C.2] MU_SUB    ||
pub const fn project_omnitool_runner_subcode(card: &RunnerFlightCard) -> u16 {                                       // | || [C.2] FN_SUB    ||
    if card.macro_cpi <= 0 || card.micro_si <= (RunnerStatus::Halt as i8) {                                          // | || [C.2] SUB_H     ||
        DIAG_OMNITOOL_BIN_PREFLIGHT_HALT.subcode                                                                     // | || [C.2] SUB_HR    ||
    } else if card.micro_si == (RunnerStatus::Rollback as i8) {                                                      // | || [C.2] SUB_R     ||
        DIAG_OMNITOOL_BIN_ROLLBACK.subcode                                                                           // | || [C.2] SUB_RR    ||
    } else {                                                                                                         // | || [C.2] SUB_P     ||
        DIAG_OMNITOOL_BIN_PROCEED.subcode                                                                          // ==| || [C.2] SUB_PR    ||
    }                                                                                                                // | || [C.2] SUB_END   ||
}                                                                                                                    // | || [C.2] FN_SUBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Leaf Baton | Z=0 RECORD ]--------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `OMNITOOL_RUNNER_MODULE_ID` matching Block 1 `@id` and `OMNITOOL_RUNNER_SEALED = 1`.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnitool/mod.rs` an O(1) compile-time baton check for leaf `0x02`.                           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Sealed Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Earned Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_omnitool_runner`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const OMNITOOL_RUNNER_MODULE_ID: &str = "omnicode.track7.validator.omnitool.runner";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time baton certifying Block 1..5 closure for `omnitool::runner` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `omnitool/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const OMNITOOL_RUNNER_SEALED: u32 = 1;                                                                         // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_omnitool_runner` & `commit_omnitool_runner_*`). | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x02` ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean Flight Card.       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_omnitool_runner` checks POD pins in `const fn`; `commit_*` returns `Result`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RunnerFlightCard`].
 *
 * # Returns
 * `true` strictly when `OMNITOOL_RUNNER_SEALED == 1`, `rev == 5`, `baton_mask == 0x02`,
 * `macro_cpi > 0`, `micro_si >= Await`, `exit_code == 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-CLI-1101]` | `false` -> `[E-CLI-1102..1104]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_omnitool_runner(card: &RunnerFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    OMNITOOL_RUNNER_SEALED == 1                                                                                      // | || [C.4] CAN_SLD   ||
        && !OMNITOOL_RUNNER_MODULE_ID.is_empty()                                                                     // | || [C.4] CAN_ID    ||
        && card.rev == OMNITOOL_RUNNER_INTERFACE_REV                                                                 // | || [C.4] CAN_REV   ||
        && card.baton_mask == OMNITOOL_RUNNER_BATON_BIT                                                              // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (RunnerStatus::Await as i8)                                                              // | || [C.4] CAN_MS    ||
        && card.exit_code == RUNNER_EXIT_OK                                                                          // | || [C.4] CAN_EX    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_omnitool_runner`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`RunnerFlightCard`].
 *
 * # Returns
 * `Ok(OMNITOOL_RUNNER_BATON_BIT)` (`0x02`) strictly when [`can_commit_omnitool_runner`] holds.
 *
 * # Errors
 * Returns `Err(RunnerStatus::Halt)` or `Err(RunnerStatus::Rollback)` on rejected cards.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x02)` -> `[I-CLI-1101]` | `Err(Rollback)` -> `E-CLI-1103` | `Err(Halt)` -> `E-CLI-1104`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omnitool_runner_baton(card: &RunnerFlightCard) -> Result<u32, RunnerStatus> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_omnitool_runner(card) {                                                                           // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (RunnerStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(RunnerStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(RunnerStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(OMNITOOL_RUNNER_BATON_BIT)                                                                                  // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms `omnitool` commands stream cleanly with consistent `0/1/2` exit codes.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `omnitool_runner_flight_card`, `is_omnitool_runner_ready`, ID & seal   : || [C.5] INTERMED  ||
// ||   :   cleanly into `omnitool/mod.rs` (`0x03`) with zero duplicated CLI flag parsing.                              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_closing.lib` port releasing leaf baton `0x02`   : || [C.5] ENGINE    ||
// ||   :   via 12B Flight Card, `commit_omnitool_runner_baton` & derived ALGO-02 V2 3rd key.                           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stream delegation & exit maps pass; 12B card commits `0x02` (`exit 0`).    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only help/version/stages preview rests cleanly (`exit 0`).            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Chained audit rollback surfaces `E-CLI-1103` (`exit 1`) cleanly.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Usage fault (`E-CLI-1102`) or preflight halt (`1104`) locks closed (`2`).  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 48:6 (open:WEB) [C76.156[0++0-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "You have heard it; see all this; and you, will you not declare it? I have shown you new things from        : || [C.5] 3RD_TXT   ||
// ||   :   this time, even hidden things, which you have not known."                                                   : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
