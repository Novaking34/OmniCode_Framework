// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Unified Binary (`omnitool`)    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/bin/omnitool.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnitool.bin                                                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 11B - Unified Automated Toolchain Binary (`omnitool`)                               | || [M.2] LAYER     ||
// || | @archetype     rust_bin | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Unified Automated Toolchain (`omnitool`)                                        | || [M.4] SYSTEM    ||
// || | @role          Thin Unified Toolchain Entrypoint Mounting `omnitool/` Suite & `omnicheck::cli` (`0x2000`)       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-11B Parallel RustBin Shell)                  | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) CLI entrypoint overhead atop `omnitool_suite` (`0x03`) & `omnicheck::cli` (`0x0800`)        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 (Exit 0) | IDEAL=1 (Exit 1) | MAX=2 (Usage/Halt Exit 2)                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.bin schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: CLI argv + omnitool_suite (0x03) | out: stdout/stderr + ExitCode | delegates: omnicheck::cli | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero duplicated validation or flag-parsing logic: delegates 100% through `omnitool_suite`.    | || [M.6] INVAR 2   ||
// || |                3. Preserves Cargo `[[bin]] name = "omnitool"` seam & Sandwich preflight before `fn main()`.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 31:15                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD appeared in the tabernacle in a pillar of a cloud: and the pillar of the cloud stood over     : || [Z:-1] KJV_TXT  ||
// ||   :   the door of the tabernacle." [C23.154[0++-0]]                                                               : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Psalms 24:7                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Lift up your heads, you gates! Be lifted up, you everlasting doors, and the King of glory will come in."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C23.154[0++-0]] (Deuteronomy 31:15) | [C58.154[0++-0]] (Psalms 24:7) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Thin unified omnitool binary passes every argument through verified suite preflight cleanly    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a4326a94abfe0433c6e37303:9d3e2071a9c407867a9271e6492822bd6685a4ed46debd1a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives you one unified Track 7 command (`omnitool`) that chains validator stages      : || [M.8] HUMAN     ||
// ||   :     (`stages`, `gate`, `all`, `status`) or forwards straight to `omnicheck` in one predictable command.       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `src/bin/omnitool/{stages,runner,mod}.rs` via `#[path = ...]` while     : || [M.8] INTERMED  ||
// ||   :     keeping `Cargo.toml` binary paths unchanged and binding locked stdio directly into shared library logic.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_bin` shell (`0x2000`) enforcing Sandwich      : || [M.8] ENGINE    ||
// ||   :     preflight, 12B Flight Card, 16B Proof Sheet, `DIAG_OMNITOOL_BIN_*` projectors & C.4 exit commit gate.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.bin | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | omnitool CLI Bin Intake & Pins    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Bin Doc | O.2 Std+Suite | O.3 Exit Pins | O.4 Card POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Unified Chain Binary Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.bin : Thin Rung-11B `omnitool` binary entrypoint mounting `omnitool_suite` (`O.1..6`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Binary Module Rustdoc  : Closed `/*! ... */` docs with DAR codes (`I/E-CLI-1101..1104`).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Thin Std+Suite Firewall: `std::{env, io, process}`, `omnitool_suite`, & `omnicheck::cli`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Exit Pins    : Rev 5, Rung-11B baton (`0x2000`) & POSIX exit codes (`0`/`1`/`2`).| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Card & Proof Sheet     : `OmnitoolBinStatus`, 12B FlightCard & 16B ProofSheet PODs.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Posture : Everyday/Intermediate/Systems model + verified `@intake_posture`. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Thin Unified Toolchain Binary Documentation | Z=0 THRESHOLD ]------------------------------------------+ || [O.1] BIN_DOC   ||
// || | DOC: WHAT - Documents the Track 7 `omnitool` unified chain binary and its DAR exit contract.                    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/bin/omnitool.rs` a thin zero-logic shell over `omnitool_suite` & `omnicheck::cli`.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block cleanly inside `O.1.1`.                                          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Binary Documentation ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Binary Crate Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Thin Track 7 unified toolchain CLI entrypoint (`omnitool`) mounting `omnitool_suite` (`0x03`)
 * and dispatching straight into [`omnicheck::cli`].
 *
 * # For Everyday Builders & Non-Programmers
 * Runs `omnitool stages`, `omnitool gate`, `omnitool all`, `omnitool status`, or direct
 * `omnitool omnicheck ...` commands safely with clear `0/1/2` exit codes.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Rung-11B parallel `rust_bin` shell (`0x2000`) keeping `[[bin]] name = "omnitool"` intact while
 * orchestrating `src/bin/omnitool/{stages,runner,mod}.rs` via Sandwich preflight and Block 5
 * `C.4` commit gating.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CLI-1101 | Tryte5 246/0xF6 Proceed  | +1:PROCEED | exit 0]`: Command cleared cleanly.
 * - `[E-CLI-1102 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK| exit 2]`: Unknown flag or bad usage.
 * - `[E-CLI-1103 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK| exit 1]`: Chained validation fault.
 * - `[E-CLI-1104 | Tryte5 243/0xF3 Halt     | NULL:HALT  | exit 2]`: Preflight or suite halt.
 */                                                                                                                  // | || [O.1] BIN_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Thin Std-Only, `omnitool_suite` & Library Import Firewall | Z=0 FIREWALL ]-----------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `#[path = "omnitool/mod.rs"] mod omnitool_suite;` and imports `std` + `omnicheck::{cli,err}`.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero third-party crates and strict downward delegation keep CLI execution deterministic offline.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - All `mod` and `use` declarations stay confined inside `O.2.1` with zero leakage into Blocks 3..5.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Process, Suite Module & Library Facade Imports ([MIN/REQ]) ]------------------------------ | || [O.2.1] STD_FW  ||
// || | - - [ Group O.2.1.a: `omnitool_suite` Mount, `std` Process & `omnicheck` Bindings ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
#[path = "omnitool/mod.rs"]                                                                                          // | || [O.2] MOD_ATTR  ||
pub mod omnitool_suite;                                                                                              // | || [O.2] MOD_DEF   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::io;                                                                                                         // | || [O.2] USE_IO    ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EXIT  ||
use omnitool_suite::{                                                                                                // | || [O.2] USE_ST0   ||
    OMNITOOL_SUITE_SEALED, is_omnitool_suite_ready, run_omnitool_streams,                                            // | || [O.2] USE_ST1   ||
};                                                                                                                   // | || [O.2] USE_STE   ||
use omnicheck::cli::{                                                                                                // | || [O.2] USE_CL0   ||
    BINARY_VERSION, EXIT_PROCEED, EXIT_ROLLBACK, EXIT_USAGE, TOOLCHAIN_BINARY_NAME, cli_status,                      // | || [O.2] USE_CL1   ||
    is_cli_ready,                                                                                                    // | || [O.2] USE_CL2   ||
};                                                                                                                   // | || [O.2] USE_CLE   ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_OMNITOOL_BIN_PREFLIGHT_HALT, DIAG_OMNITOOL_BIN_PROCEED, DIAG_OMNITOOL_BIN_ROLLBACK,                         // | || [O.2] USE_ER1   ||
    DIAG_OMNITOOL_BIN_USAGE, Tryte5Trunk,                                                                            // | || [O.2] USE_ER2   ||
};                                                                                                                 // ==| || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Binary Interface, Baton & POSIX Exit-Code Pins | Z=0 PINS ]----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Rung-11B baton (`0x2000`), module ID & POSIX exit codes (`0`/`1`/`2`).                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Make, `omni`, and CI harnesses depend on stable exit semantics across both Track 7 binaries.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const calipers before Block 5 `fn main()` links.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton & POSIX Exit-Code Contract ([MIN/REQ]) ]--------------------------------- | || [O.3.1] EXIT_PN ||
// || | - - [ Group O.3.1.a: Rev 5, `0x2000` Baton & Deterministic Process Exit Constants ] - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Binary interface ABI revision pin for `omnitool` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; asserted statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-1104 | Tryte5 243/0xF3 Halt]` (`exit 2`).
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNITOOL_BIN_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Rung-11 crate baton bit matching `src/registry.toml` (`0x2000`).
 *
 * # Value & Invariants
 * Fixed at `0x2000`; earned strictly when `omnitool_suite` (`0x03`) & `omnicheck::cli` are ready.
 *
 * # Diagnostic & DAR Codes
 * Withheld (`0x0000`) on `[E-CLI-1103]` or `[E-CLI-1104]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OMNITOOL_BIN_BATON_RUNG11: u32 = 0x2000;                                                                 // ==| || [PIN] BTN=2000  ||
/**
 * POSIX exit code for `+1:PROCEED` and `0:AWAIT` clean exits (`0`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_PROCEED == 0`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[I-CLI-1101 | Tryte5 246/0xF6 Proceed]`.
 */                                                                                                                  // | || [O.3] DOC_EX0   ||
pub const OMNITOOL_EXIT_OK: u8 = EXIT_PROCEED;                                                                       // | || [PIN] EXIT_0    ||
/**
 * POSIX exit code for `-1:ROLLBACK` recoverable validation faults (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_ROLLBACK == 1`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[E-CLI-1103 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.3] DOC_EX1   ||
pub const OMNITOOL_EXIT_ROLLBACK: u8 = EXIT_ROLLBACK;                                                                // | || [PIN] EXIT_1    ||
/**
 * POSIX exit code for `NULL:HALT` preflight tripwire or CLI usage hard stops (`2`).
 *
 * # Value & Invariants
 * Pinned strictly to `EXIT_USAGE == 2`.
 *
 * # Diagnostic & DAR Codes
 * Emitted on `[E-CLI-1102]` or `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_EX2   ||
pub const OMNITOOL_EXIT_HALT: u8 = EXIT_USAGE;                                                                       // | || [PIN] EXIT_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Binary Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `OmnitoolBinStatus`, `OmnitoolBinFlightCard` (12B) & `OmnitoolBinProofSheet` (16B).         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `fn main()` a stack-only preflight receipt proving readiness prior to process dispatch.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Binary T4 Enum & 12B/16B Stack POD Telemetry ([STD]) ]--------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `OmnitoolBinStatus`, `OmnitoolBinFlightCard` & `OmnitoolBinProofSheet` ] - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `omnitool` binary preflight and dispatch (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Preflight and chain dispatch succeeded (`exit 0`).
 * - `Await (0)`: Read-only help/version/stages preview completed (`exit 0`).
 * - `Rollback (-1)`: Chained validation fault caught (`exit 1`).
 * - `Halt (-2)`: Usage syntax error or preflight tripwire (`exit 2`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Maps onto `DIAG_OMNITOOL_BIN_PROCEED..PREFLIGHT_HALT`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum OmnitoolBinStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /** Nominal `+1:PROCEED` (`exit 0`, `[I-CLI-1101 | Tryte5 246]`). */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Read-only `0:AWAIT` (`exit 0`, `[I-CLI-1101 | Tryte5 245]`). */                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Recoverable fault `-1:ROLLBACK` (`exit 1`, `[E-CLI-1103 | Tryte5 244]`). */                                  // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Usage or preflight lockout `NULL:HALT` (`exit 2`, `[E-CLI-1104 | Tryte5 243]`). */                           // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `omnitool` binary preflight.
 *
 * # Fields
 * - `rev`, `baton_mask`: Interface rev (`5`) and earned Rung-11 baton (`0x2000` or `0x0000`).
 * - `macro_cpi`, `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `exit_code`, `reserved`: Deterministic POSIX exit (`0`/`1`/`2`) and zero tail pad (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * Projected via `C.2` onto `DIAG_OMNITOOL_BIN_PROCEED..PREFLIGHT_HALT`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OmnitoolBinFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /** Interface revision (`OMNITOOL_BIN_INTERFACE_REV == 5`). */                                                   // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /** Earned Rung-11 baton (`0x2000` on ready, `0x0000` on fault). */                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** Macro CPI- self-audit rail (`+1` clear, `-2` halt). */                                                       // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI command verdict (`+1`, `0`, `-1`, `-2`). */                                                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Deterministic POSIX exit code (`0`, `1`, or `2`). */                                                         // | || [O.4] FC_F5     ||
    pub exit_code: u8,                                                                                               // | || [POD] EXIT      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: Rung-11 baton (`0x2000`), `0x000F`, code.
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
pub struct OmnitoolBinProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /** Earned Rung-11 baton (`0x2000` when valid and sound, else `0`). */                                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` full pass). */                                                // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`1102`, `1103`, or `1104`). */                                            // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live classification verdict (`+1`, `0`, `-1`, or `-2`). */                                         // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent binary readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                   // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Keeps the `omnitool` executable tiny, safe, and 100% consistent with `omnicheck`.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `omnitool_suite` (`0x03`) and pins `0/1/2` POSIX exits plus 12B/16B PODs  : || [O.5] INTERMED  ||
// ||   :   cleanly in Block 2 before Block 3 defines stream delegation and argument classification.                    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_opening.bin` (`0x2000`) isolating process       : || [O.5] ENGINE    ||
// ||   :   intake cleanly while reserving `fn main() -> ExitCode` strictly for Block 5 `C.1 [EXEC]`.                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.bin | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | omnitool Exit Map & Thin Dispatch         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] map_exit_u8 | [B.2] classify_args | [B.3] execute_args | [B.4] WHY/Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] map_exit_u8   : Deterministic const mapper from `OmnitoolBinStatus` to POSIX `u8`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] classify_args : Pure argument-slice pre-classifier (`Proceed/Await/Rollback/Halt`).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     execute_args  : Thin `omnitool_suite` stream bridge (zero business logic, no main).| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY   : Strict zero-`main()` / zero-`#[cfg(test)]` Body contract lock.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic T4-to-POSIX Exit Mapper | Z=0 EXIT_MAP ]----------------------------------------+ || [B.1] EXIT_MAP  ||
// || | DOC: WHAT - Converts Quad-State `OmnitoolBinStatus` into stable POSIX `u8` (`0`/`1`/`2`) and `ExitCode`.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Make, `omni`, and CI harnesses depend on uniform exit codes across `omnitool` and `omnicheck`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `map_omnitool_exit_u8` is pure `const fn`; `to_omnitool_exit_code` wraps it cleanly in `ExitCode`.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State Exit Code Translators ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] MAP_FNS ||
// || | - - [ Group B.1.1.a: Const u8 Mapper & ExitCode Adapter ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Translates [`OmnitoolBinStatus`] into a deterministic POSIX exit code (`0`, `1`, or `2`).
 *
 * # Arguments
 * - `status`: Quad-state [`OmnitoolBinStatus`] outcome from preflight or classification.
 *
 * # Returns
 * `OMNITOOL_EXIT_OK` (`0`), `OMNITOOL_EXIT_ROLLBACK` (`1`), or `OMNITOOL_EXIT_HALT` (`2`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); total match across all four variants.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed`/`Await` -> `0` (`[I-CLI-1101 | 246/245]`).
 * - `Rollback` -> `1` (`[E-CLI-1103 | 244]`) | `Halt` -> `2` (`[E-CLI-1102]`/`[E-CLI-1104]`).
 */                                                                                                                  // | || [B.1] DOC_U8    ||
#[must_use]                                                                                                          // | || [B.1] MU_U8     ||
pub const fn map_omnitool_exit_u8(status: OmnitoolBinStatus) -> u8 {                                                 // | || [B.1] FN_U8     ||
    match status {                                                                                                   // | || [B.1] U8_M      ||
        OmnitoolBinStatus::Proceed | OmnitoolBinStatus::Await => OMNITOOL_EXIT_OK,                                 // ==| || [B.1] U8_OK     ||
        OmnitoolBinStatus::Rollback => OMNITOOL_EXIT_ROLLBACK,                                                       // | || [B.1] U8_RB     ||
        OmnitoolBinStatus::Halt => OMNITOOL_EXIT_HALT,                                                               // | || [B.1] U8_HL     ||
    }                                                                                                                // | || [B.1] U8_ME     ||
}                                                                                                                    // | || [B.1] FN_U8E    ||
/**
 * Wraps [`map_omnitool_exit_u8`] into a standard [`ExitCode`] without panicking or allocating.
 *
 * # Arguments
 * - `status`: Quad-state [`OmnitoolBinStatus`] outcome to wrap.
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
pub fn to_omnitool_exit_code(status: OmnitoolBinStatus) -> ExitCode {                                                // | || [B.1] FN_EC     ||
    ExitCode::from(map_omnitool_exit_u8(status))                                                                   // ==| || [B.1] EC_RET    ||
}                                                                                                                    // | || [B.1] FN_ECE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure CLI Argument Pre-Classifier | Z=0 ARG_CLASS ]------------------------------------------+ || [B.2] ARG_CLASS ||
// || | DOC: WHAT - Classifies raw argument slice cleanly into proceed, read-only await, rollback, or halt.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 Proof Sheets test usage & preflight paths deterministically with zero OS side effects. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure slice inspection returning `OmnitoolBinStatus` inside `B.2.1`.                                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only CLI Arg Slice Classifier ([MIN/REQ]) ]-------------------------------------------------- | || [B.2.1] CLS_FN  ||
// || | - - [ Group B.2.1.a: `classify_omnitool_args` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Classifies an `omnitool` argument slice into `Proceed`, `Await`, `Rollback`, or `Halt`.
 *
 * # Arguments
 * - `args`: Borrowed slice of CLI tokens (excluding binary name `argv[0]`).
 *
 * # Returns
 * `Await` on empty/help/version/stages, `Halt` on blank `""`, `Rollback` on `"--fail-probe"`,
 * or `Proceed` otherwise.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and zero filesystem/process side effects.
 *
 * # Diagnostic & DAR Codes
 * - Empty / `--help` / `-h` / `help` / `--version` / `-V` / `version` / `stages` -> `Await`.
 * - `""` -> `Halt` (`[E-CLI-1102]`) | `"--fail-probe"` -> `Rollback` (`[E-CLI-1103]`).
 * - Active verb -> `Proceed` (`[I-CLI-1101]`).
 */                                                                                                                  // | || [B.2] DOC_CLS   ||
#[must_use]                                                                                                          // | || [B.2] MU_CLS    ||
pub fn classify_omnitool_args(args: &[&str]) -> OmnitoolBinStatus {                                                  // | || [B.2] FN_CLS    ||
    match args.first().copied() {                                                                                    // | || [B.2] CLS_M     ||
        None | Some("--help" | "-h" | "help" | "--version" | "-V" | "version" | "stages") => {                       // | || [B.2] CLS_AW0   ||
            OmnitoolBinStatus::Await                                                                                 // | || [B.2] CLS_AW1   ||
        }                                                                                                            // | || [B.2] CLS_AWE   ||
        Some("") => OmnitoolBinStatus::Halt,                                                                         // | || [B.2] CLS_BAD   ||
        Some("--fail-probe") => OmnitoolBinStatus::Rollback,                                                         // | || [B.2] CLS_FAIL  ||
        Some(_) => OmnitoolBinStatus::Proceed,                                                                     // ==| || [B.2] CLS_OK    ||
    }                                                                                                                // | || [B.2] CLS_ME    ||
}                                                                                                                    // | || [B.2] FN_CLSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Thin `omnitool_suite` Stream Dispatch Seam | Z=0 DISPATCH ]-----------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Bridges process argument slices and I/O streams directly into `omnitool_suite::run_omnitool_streams`| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/bin/omnitool.rs` strictly thin with zero duplicated parsing or stage logic.              | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `execute_process_args` forwards directly into `omnitool_suite` cleanly inside `B.3.1`.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Thin Binary Stream Execution Bridge ([STD]) ]------------------------------------------------------ | || [B.3.1] DSP_FN  ||
// || | - - [ Group B.3.1.a: `execute_process_args` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Executes the unified Track 7 binary with caller-supplied arguments and writable streams.
 *
 * # Arguments
 * - `args`: CLI argument tokens excluding binary name `argv[0]`.
 * - `out`: Writable standard-output stream.
 * - `err`: Writable standard-error stream.
 *
 * # Returns
 * Deterministic POSIX [`ExitCode`] forwarded from [`omnitool_suite::run_omnitool_streams`].
 *
 * # Panics & Invariants
 * Never panics; delegates 100% of parsing & execution through `omnitool_suite` & `omnicheck::cli`.
 *
 * # Diagnostic & DAR Codes
 * Preserves `[I-CLI-1101]` (`0`), `[E-CLI-1103]` (`1`), and `[E-CLI-1102]`/`[E-CLI-1104]` (`2`).
 */                                                                                                                  // | || [B.3] DOC_DSP   ||
pub fn execute_process_args(                                                                                         // | || [B.3] FN_DSP0   ||
    args: &[String], out: &mut impl io::Write, err: &mut impl io::Write,                                             // | || [B.3] FN_DSP1   ||
) -> ExitCode {                                                                                                      // | || [B.3] FN_DSP    ||
    run_omnitool_streams(args, out, err)                                                                           // ==| || [B.3] DSP_DELEG ||
}                                                                                                                    // | || [B.3] FN_DSPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps exit translation and stream forwarding clean and separate from `fn main()`.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Houses exit mapping, pure arg classification, and `omnitool_suite` delegation    : || [B.4] INTERMED  ||
// ||   :   inside Block 3 so every helper is unit-testable in Block 4 without spawning child processes.                : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_body.bin` (`0x2000`) upholding strict           : || [B.4] ENGINE    ||
// ||   :   `no_leak=true` separation (`fn main()` dwells strictly in Block 5 `C.1 [EXEC]`, tests in Block 4 `A.4`).    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.bin | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | omnitool Bin 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Unified Chain Binary 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.bin : Rung-11B `src/bin/omnitool.rs` preflight bench, Signal Triad, DAR map & Proof Sheet. | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 static assertions pinning Rev 5, `0x2000`, `suite` seal & 12B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `bin_self_audit` exercising `omnitool_suite`, `cli` & exit-code inversions.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `omnitool_bin_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite testing `--version`, `stages`, faults & card. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `omnitool_bin_proof_sheet` (16B POD, 1x eval, `0x2000` baton).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_bin_qa`).              | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0) | 0:AWAIT (help/stages/0) | -1:ROLLBACK (1) | NULL:HALT (usage/preflight/2).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Binary Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions across Rev 5, `0x2000`, exits `0/1/2`, `suite` seal & 12B/16B PODs. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent POSIX exit or ABI drift before `omnitool` links.                                    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; paired with `omnitool_bin_static_proof()` inside `A.1.1`.                        | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Baton, Exit & Layout Assertions ([MIN/REQ]) ]------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Binary Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(OMNITOOL_BIN_INTERFACE_REV == 5 && OMNITOOL_BIN_BATON_RUNG11 == 0x2000);                     // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OMNITOOL_SUITE_SEALED == 1);                                                                 // ==| || [A.1] STE_SEAL  ||
const _: () = assert!(                                                                                               // | || [A.1] EXIT_0    ||
    OMNITOOL_EXIT_OK == 0 && OMNITOOL_EXIT_ROLLBACK == 1 && OMNITOOL_EXIT_HALT == 2,                                 // | || [A.1] EXIT_1    ||
);                                                                                                                 // ==| || [A.1] EXIT_PIN  ||
const _: () = assert!(core::mem::size_of::<OmnitoolBinFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<OmnitoolBinProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (OmnitoolBinStatus::Proceed as i8) == 1 && (OmnitoolBinStatus::Await as i8) == 0                                 // | || [A.1] T4_POS    ||
        && (OmnitoolBinStatus::Rollback as i8) == -1 && (OmnitoolBinStatus::Halt as i8) == -2                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Compile-time static proof latch certifying `omnitool` binary pins & 12B/16B POD layout.
 *
 * # Arguments
 * Takes no arguments (`const fn`).
 *
 * # Returns
 * `true` iff Rev 5, baton `0x2000`, `OMNITOOL_SUITE_SEALED == 1`, exits `0/1/2` & POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * `false` trips `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn omnitool_bin_static_proof() -> bool {                                                                   // | || [A.1] FN_SP     ||
    OMNITOOL_BIN_INTERFACE_REV == 5                                                                                  // | || [A.1] SP_1      ||
        && OMNITOOL_BIN_BATON_RUNG11 == 0x2000                                                                       // | || [A.1] SP_2      ||
        && OMNITOOL_SUITE_SEALED == 1                                                                                // | || [A.1] SP_3      ||
        && OMNITOOL_EXIT_OK == 0                                                                                     // | || [A.1] SP_4      ||
        && OMNITOOL_EXIT_ROLLBACK == 1                                                                               // | || [A.1] SP_5      ||
        && OMNITOOL_EXIT_HALT == 2                                                                                   // | || [A.1] SP_6      ||
        && core::mem::size_of::<OmnitoolBinFlightCard>() == 12                                                       // | || [A.1] SP_7      ||
        && core::mem::size_of::<OmnitoolBinProofSheet>() == 16                                                     // ==| || [A.1] SP_8      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Binary Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `bin_self_audit` proving suite readiness, CLI readiness, exit maps & fault classification.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `fn main()` never executes if `omnitool_suite` or `omnicheck::cli` preflight fails.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check inside `bin_self_audit()`.                                               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Unified Chain Binary Self-Audit Probe ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `bin_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies unified chain binary identity constants, `omnitool_suite` (`0x03`), and CLI readiness.
 *
 * # Arguments
 * Takes no arguments; verifies static proof, suite/CLI readiness, exit maps & arg classification.
 *
 * # Returns
 * `Ok(())` when all binary preflight invariants hold cleanly.
 *
 * # Errors
 * Returns `Err("E-CLI-1104")` if identity constants, `omnitool_suite`, `omnicheck::cli`, or
 * arg/exit mappings drifted.
 *
 * # Panics & Invariants
 * Never panics; non-destructive and zero subprocesses.
 *
 * # Diagnostic & DAR Codes
 * - Failure -> `[E-CLI-1104 | Tryte5 243/0xF3 Halt]` (`exit 2`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn bin_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] SELF      ||
    if !omnitool_bin_static_proof()                                                                                  // | || [A.2] SA_SP     ||
        || OMNITOOL_BIN_ID != "omnicode.track7.validator.omnitool.bin"                                               // | || [A.2] SA_ID     ||
        || TOOLCHAIN_BINARY_NAME != "omnitool"                                                                       // | || [A.2] SA_NM     ||
        || BINARY_VERSION.is_empty()                                                                                 // | || [A.2] SA_VER    ||
        || !is_omnitool_suite_ready()                                                                                // | || [A.2] SA_STE    ||
        || !is_cli_ready()                                                                                           // | || [A.2] SA_CLI    ||
        || map_omnitool_exit_u8(OmnitoolBinStatus::Proceed) != 0                                                     // | || [A.2] SA_E0     ||
        || map_omnitool_exit_u8(OmnitoolBinStatus::Rollback) != 1                                                    // | || [A.2] SA_E1     ||
        || map_omnitool_exit_u8(OmnitoolBinStatus::Halt) != 2                                                        // | || [A.2] SA_E2     ||
        || classify_omnitool_args(&["stages"]) != OmnitoolBinStatus::Await                                           // | || [A.2] SA_STG    ||
        || classify_omnitool_args(&[""]) != OmnitoolBinStatus::Halt                                                  // | || [A.2] SA_EMP    ||
        || classify_omnitool_args(&["--fail-probe"]) != OmnitoolBinStatus::Rollback                                  // | || [A.2] SA_RB     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("E-CLI-1104");                                                                                    // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omnitool_bin_triad_gate` (`Catch`/`Throw`/`Tripwire`) + 4-Signal Quad & `DAR_MAP`.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `fn main()` locks fail-closed (`exit 2`) if preflight self-audit breaks.                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `bin_self_audit` + `classify_omnitool_args` cleanly inside `A.3.1`.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `omnitool_bin_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate returning `Proceed`, `Await`, `Rollback`, or `Halt`.
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice evaluated after `bin_self_audit()` clears.
 *
 * # Returns
 * [`OmnitoolBinStatus::Halt`] on self-audit failure, otherwise [`classify_omnitool_args`].
 *
 * # Panics & Invariants
 * Never panics; fails closed to `Halt` (`exit 2`) whenever preflight self-audit fails.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-CLI-1104 | 243]` | empty token -> `[E-CLI-1102]`.
 * - `--fail-probe` -> `[E-CLI-1103]` | nominal/preview -> `[I-CLI-1101]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn omnitool_bin_triad_gate(args: &[&str]) -> OmnitoolBinStatus {                                                 // | || [A.3] TRIAD_FN  ||
    if bin_self_audit().is_err() {                                                                                   // | || [A.3] GATE_WIRE ||
        return OmnitoolBinStatus::Halt;                                                                              // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    classify_omnitool_args(args)                                                                                   // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Binary Signal Semantics                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exit_pins@R20 | A.2=bin_self_audit@R10 | A.3=triad_gate@R15 | A.4=omnitool_unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests over `--version`, `stages`, bad flags, identity & Proof Sheet.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies thin chain binary wiring cleanly under `cargo test --bins` with zero subprocess flake.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Binary Unit Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_omnitool_bin_sec1_always_pass_version_and_stages() {                                                     // | || [A.4] SEC1_PASS ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_OUT    ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T1_ERR    ||
        let args = vec!["--version".to_string()];                                                                    // | || [A.4] T1_ARG    ||
        assert_eq!(execute_process_args(&args, &mut out, &mut err), ExitCode::from(0));                              // | || [A.4] T1_EC     ||
        assert!(String::from_utf8_lossy(&out).contains("omnitool"));                                                 // | || [A.4] T1_CHK    ||
        out.clear();                                                                                                 // | || [A.4] T1_CLR    ||
        let stg = vec!["stages".to_string()];                                                                        // | || [A.4] T1_STG    ||
        assert_eq!(execute_process_args(&stg, &mut out, &mut err), ExitCode::from(0));                               // | || [A.4] T1_SEC    ||
        assert!(String::from_utf8_lossy(&out).contains("auditors"));                                                 // | || [A.4] T1_SCHK   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_omnitool_bin_sec2_never_fail_rejects_bad_flag() {                                                        // | || [A.4] SEC2_FAIL ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T2_OUT    ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T2_ERR    ||
        let args = vec!["--unknown-chain-flag".to_string()];                                                         // | || [A.4] T2_ARG    ||
        assert_eq!(execute_process_args(&args, &mut out, &mut err), ExitCode::from(2));                              // | || [A.4] T2_EC     ||
        assert!(!err.is_empty());                                                                                    // | || [A.4] T2_CHK    ||
        assert_eq!(omnitool_bin_triad_gate(&["--fail-probe"]), OmnitoolBinStatus::Rollback);                         // | || [A.4] T2_RB     ||
        assert_eq!(omnitool_bin_triad_gate(&[""]), OmnitoolBinStatus::Halt);                                         // | || [A.4] T2_HL     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_omnitool_bin_sec3_invariants_identity_and_exit_map() {                                                   // | || [A.4] SEC3_INV  ||
        assert_eq!(TOOLCHAIN_BINARY_NAME, "omnitool");                                                               // | || [A.4] T3_NM     ||
        assert_eq!(BINARY_VERSION, "0.2.0");                                                                         // | || [A.4] T3_VER    ||
        assert_eq!(OMNITOOL_BIN_ID, "omnicode.track7.validator.omnitool.bin");                                       // | || [A.4] T3_ID     ||
        assert_eq!(to_omnitool_exit_code(OmnitoolBinStatus::Proceed), ExitCode::from(0));                            // | || [A.4] T3_E0     ||
        assert_eq!(to_omnitool_exit_code(OmnitoolBinStatus::Rollback), ExitCode::from(1));                           // | || [A.4] T3_E1     ||
        assert_eq!(to_omnitool_exit_code(OmnitoolBinStatus::Halt), ExitCode::from(2));                               // | || [A.4] T3_E2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_omnitool_bin_sec4_emergence_readiness_proof_and_commit() {                                               // | || [A.4] SEC4_EMER ||
        let ps = omnitool_bin_proof_sheet(&["stages"]);                                                              // | || [A.4] T4_PS     ||
        assert_eq!(ps.earned_baton, OMNITOOL_BIN_BATON_RUNG11);                                                      // | || [A.4] T4_BTN    ||
        let card = omnitool_bin_flight_card(&["stages"]);                                                            // | || [A.4] T4_CRD    ||
        assert_eq!(commit_omnitool_exit_u8(&card), Ok(OMNITOOL_EXIT_OK));                                            // | || [A.4] T4_CMT    ||
        assert!(bin_self_audit().is_ok());                                                                           // | || [A.4] T4_SA     ||
        assert!(is_omnitool_bin_ready());                                                                            // | || [A.4] T4_RDY    ||
        assert_eq!(omnitool_bin_status(), "READY");                                                                  // | || [A.4] T4_STS    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & `0x2000` Baton) | Z=0 PROOF SYNTHESIS ]------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OmnitoolBinProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `0x2000`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed 1x by Block 5 `omnitool_bin_flight_card` and `C.4` commit gate prior to `fn main()`.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, self-audit, arg classification & seal constant once inside `A.5.1`.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Binary Proof Sheet Synthesizer ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omnitool_bin_proof_sheet` (16B POD) ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`OmnitoolBinProofSheet`].
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice classified cleanly once preflight passes.
 *
 * # Returns
 * Exact 16-byte [`OmnitoolBinProofSheet`] earning `0x2000` strictly when `validity > 0 && t4 >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` synthesis with zero subprocesses.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on pass, `1102` on blank arg, `1103` on rollback, or `1104` on preflight halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omnitool_bin_proof_sheet(args: &[&str]) -> OmnitoolBinProofSheet {                                            // | || [A.5] FN_PS     ||
    let s1: i8 = if omnitool_bin_static_proof() { 1 } else { -2 };                                                   // | || [A.5] PS_S1     ||
    let s2: i8 = if bin_self_audit().is_ok() { 1 } else { -2 };                                                      // | || [A.5] PS_S2     ||
    let st = if s2 > 0 { classify_omnitool_args(args) } else { OmnitoolBinStatus::Halt };                            // | || [A.5] PS_ST     ||
    let s3 = st as i8;                                                                                               // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 > 0 && s2 > 0 && s3 >= 0 && OMNITOOL_BIN_SEALED == 1 {                                        // | || [A.5] PS_S4A    ||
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
        else if st == OmnitoolBinStatus::Rollback { DIAG_OMNITOOL_BIN_ROLLBACK.subcode }                             // | || [A.5] PS_E2     ||
        else { DIAG_OMNITOOL_BIN_USAGE.subcode };                                                                    // | || [A.5] PS_E3     ||
    let earned: u32 = if validity > 0 && t4 >= 0 { OMNITOOL_BIN_BATON_RUNG11 } else { 0 };                           // | || [A.5] PS_BTN    ||
    OmnitoolBinProofSheet {                                                                                          // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `omnitool` works cleanly on `--version`, `stages`, and invalid-flag errors.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs static exit/POD calipers, suite self-audit & 4 inline binary unit tests.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_audit.bin` certifying `0x2000` in 1x pass.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.bin | archetype=rust_bin_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & `main()` : `omnitool_bin_flight_card`, `is_*_ready` & `fn main() -> ExitCode`| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Exits & DAR Map : Live Double-Rail / Tryte5 / Subcode projectors + 4 T4 positions.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Binary Seal     : `OMNITOOL_BIN_ID`, `OMNITOOL_BIN_SEALED = 1` & Block 4 A.5 ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_omnitool_bin`, `commit_omnitool_exit_u8` & contract.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Flight Card, Readiness & `fn main() -> ExitCode` | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `OmnitoolBinFlightCard` (1x), readiness probes, and thin OS process `fn main()`.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect ensures `omnitool` never dispatches process stdio when suite/CLI preflight fails.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `main()` verifies `is_omnitool_bin_ready()`, locks stdio & routes to `execute_process_args`.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card, Readiness Handshake & Unified Toolchain Entrypoint ([MIN/REQ]) ]----------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Thin `fn main()` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte [`OmnitoolBinFlightCard`] from Block 4 `A.5` [`omnitool_bin_proof_sheet`].
 *
 * # Arguments
 * - `args`: Borrowed CLI argument slice classified cleanly once preflight passes.
 *
 * # Returns
 * Exact 12-byte [`OmnitoolBinFlightCard`] carrying Rev 5, baton `0x2000`, Double-Rail & POSIX exit.
 *
 * # Panics & Invariants
 * Never panics; invokes Block 4 Proof Sheet strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `baton_mask = 0x2000`, `exit_code = 0` (`[I-CLI-1101]`).
 * - Fault -> `baton_mask = 0x0000`, `exit_code = 1` or `2` (`[E-CLI-1102..1104]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn omnitool_bin_flight_card(args: &[&str]) -> OmnitoolBinFlightCard {                                            // | || [C.1] FN_FC     ||
    let ps = omnitool_bin_proof_sheet(args);                                                                         // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => OMNITOOL_EXIT_OK,                                                                                   // | || [C.1] FC_EX1    ||
        -1 => OMNITOOL_EXIT_ROLLBACK,                                                                                // | || [C.1] FC_EX2    ||
        _ => OMNITOOL_EXIT_HALT,                                                                                     // | || [C.1] FC_EX3    ||
    };                                                                                                               // | || [C.1] FC_EXE    ||
    OmnitoolBinFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        rev: OMNITOOL_BIN_INTERFACE_REV,                                                                             // | || [C.1] FC_REV    ||
        baton_mask: ps.earned_baton,                                                                                 // | || [C.1] FC_BTN    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        exit_code,                                                                                                   // | || [C.1] FC_EX     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `omnitool`, `omnitool_suite` (`0x03`), and `omnicheck::cli` are ready.
 *
 * # Arguments
 * Takes no arguments; inspects `omnitool_bin_proof_sheet(&["stages"]).earned_baton`.
 *
 * # Returns
 * `true` strictly when `earned_baton == OMNITOOL_BIN_BATON_RUNG11` (`0x2000`), else `false`.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-CLI-1101 | 246]` | `false` -> `[E-CLI-1104 | 243]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omnitool_bin_ready() -> bool {                                                                             // | || [C.1] FN_RDY    ||
    omnitool_bin_proof_sheet(&["stages"]).earned_baton == OMNITOOL_BIN_BATON_RUNG11                                  // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for binary shim status probes.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_omnitool_bin_ready`] and delegates nominal label.
 *
 * # Returns
 * Static ASCII readiness label (`"READY"` or `"UNAVAILABLE"`).
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[I-CLI-1101]` | `"UNAVAILABLE"` -> `[E-CLI-1104]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn omnitool_bin_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_omnitool_bin_ready() { cli_status() } else { "UNAVAILABLE" }                                               // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
/**
 * Process entrypoint executing Sandwich preflight then forwarding `argv[1..]` to `omnitool_suite`.
 *
 * # Arguments
 * Reads OS process arguments via `std::env::args().skip(1)` and locks `stdout`/`stderr`.
 *
 * # Returns
 * Deterministic POSIX [`ExitCode`] (`0` Proceed/Await, `1` Rollback, `2` Usage/Halt).
 *
 * # Panics & Invariants
 * Never panics; refuses execution cleanly if [`is_omnitool_bin_ready`] fails.
 *
 * # Diagnostic & DAR Codes
 * - `0` (`[I-CLI-1101]`), `1` (`[E-CLI-1103]`), `2` (`[E-CLI-1102]` / `[E-CLI-1104]`).
 */                                                                                                                  // | || [C.1] DOC_MAIN  ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    if !is_omnitool_bin_ready() {                                                                                    // | || [C.1] M_CHK     ||
        eprintln!(                                                                                                   // | || [C.1] M_EP0     ||
            "[ERR ] {TOOLCHAIN_BINARY_NAME} preflight failed (status={})",                                           // | || [C.1] M_EP1     ||
            omnitool_bin_status(),                                                                                   // | || [C.1] M_EP2     ||
        );                                                                                                           // | || [C.1] M_EP3     ||
        return ExitCode::from(OMNITOOL_EXIT_HALT);                                                                   // | || [C.1] M_RET2    ||
    }                                                                                                                // | || [C.1] M_END     ||
    let args: Vec<String> = env::args().skip(1).collect();                                                           // | || [C.1] M_ARGS    ||
    let stdout = io::stdout();                                                                                       // | || [C.1] M_OUT     ||
    let stderr = io::stderr();                                                                                       // | || [C.1] M_ERR     ||
    let mut out_lock = stdout.lock();                                                                                // | || [C.1] M_OLK     ||
    let mut err_lock = stderr.lock();                                                                                // | || [C.1] M_ELK     ||
    execute_process_args(&args, &mut out_lock, &mut err_lock)                                                      // ==| || [C.1] M_DISP    ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OmnitoolBinFlightCard` onto 4 safe-stop exits, Tryte5 sentinels & DAR subcodes.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees uniform POSIX `0/1/2` exits across Makefiles, `omni` & CI gates.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors using `Tryte5Trunk` and `DIAG_OMNITOOL_BIN_*` inside `C.2.1`.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail & Tryte5/Subcode Projectors ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Chain command passed (`I-CLI-1101`, `exit 0`); baton `0x2000` earned )              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only help/version/stages preview (`exit 0`) )                                  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Chained audit fault (`E-CLI-1103`, `exit 1`) -> Closing <-- Audit localization )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Bad flag (`E-CLI-1102`) or preflight halt (`E-CLI-1104`, `exit 2`) locks closed )   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`OmnitoolBinFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmnitoolBinFlightCard`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `1104`/`1102` | `"THROW:ROLLBACK"` -> `1103` | `"CLEAR:*"` -> `1101`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_omnitool_bin_rail_label(card: &OmnitoolBinFlightCard) -> &'static str {                         // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (OmnitoolBinStatus::Halt as i8) {                                     // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (OmnitoolBinStatus::Rollback as i8) {                                                 // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (OmnitoolBinStatus::Await as i8) {                                                    // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`OmnitoolBinFlightCard`] onto its Track 0 aligned Tryte5 sentinel (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmnitoolBinFlightCard`].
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
pub const fn project_omnitool_bin_tryte5(card: &OmnitoolBinFlightCard) -> u8 {                                       // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (OmnitoolBinStatus::Halt as i8) {                                     // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt as u8                                                                                      // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (OmnitoolBinStatus::Rollback as i8) {                                                 // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback as u8                                                                                  // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (OmnitoolBinStatus::Await as i8) {                                                    // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await as u8                                                                                     // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed as u8                                                                                 // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects an [`OmnitoolBinFlightCard`] onto its numeric Rung-11B DAR subcode (`1101..=1104`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmnitoolBinFlightCard`].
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
pub const fn project_omnitool_bin_subcode(card: &OmnitoolBinFlightCard) -> u16 {                                     // | || [C.2] FN_SUB    ||
    if card.macro_cpi <= 0 || card.micro_si <= (OmnitoolBinStatus::Halt as i8) {                                     // | || [C.2] SUB_H     ||
        DIAG_OMNITOOL_BIN_PREFLIGHT_HALT.subcode                                                                     // | || [C.2] SUB_HR    ||
    } else if card.micro_si == (OmnitoolBinStatus::Rollback as i8) {                                                 // | || [C.2] SUB_R     ||
        DIAG_OMNITOOL_BIN_ROLLBACK.subcode                                                                           // | || [C.2] SUB_RR    ||
    } else {                                                                                                         // | || [C.2] SUB_P     ||
        DIAG_OMNITOOL_BIN_PROCEED.subcode                                                                          // ==| || [C.2] SUB_PR    ||
    }                                                                                                                // | || [C.2] SUB_END   ||
}                                                                                                                    // | || [C.2] FN_SUBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Binary Identity Seal & Earned Rung-11 Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `OMNITOOL_BIN_ID` matching Block 1 `@id` and `OMNITOOL_BIN_SEALED = 1` earned baton.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties `src/bin/omnitool.rs` cleanly to `src/registry.toml` Rung 11 (`0x2000`).                       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Binary Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Binary ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated binary identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnitool.bin"`; verified in `bin_self_audit()`.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const OMNITOOL_BIN_ID: &str = "omnicode.track7.validator.omnitool.bin";                                          // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time baton certifying Block 1..5 closure for `src/bin/omnitool.rs` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1`; verified inside [`can_commit_omnitool_bin`].
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const OMNITOOL_BIN_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Exit Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_omnitool_bin` & `commit_omnitool_exit_u8`).     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Commits POSIX `exit 0` ONLY when `omnitool_suite` (`0x03`) and Rung-11 baton `0x2000` hold cleanly. | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_omnitool_bin` checks POD pins in `const fn`; `commit_omnitool_exit_u8` returns `Result`.| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic POSIX Exit Emitter ([STD]) ]----------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Exit Gate ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit POSIX `exit 0`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmnitoolBinFlightCard`].
 *
 * # Returns
 * `true` strictly when `OMNITOOL_BIN_SEALED == 1`, `rev == 5`, `baton_mask == 0x2000`,
 * `macro_cpi > 0`, `micro_si >= Await`, `exit_code == 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-CLI-1101]` | `false` -> `[E-CLI-1102..1104]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_omnitool_bin(card: &OmnitoolBinFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    OMNITOOL_BIN_SEALED == 1                                                                                         // | || [C.4] CAN_SLD   ||
        && !OMNITOOL_BIN_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == OMNITOOL_BIN_INTERFACE_REV                                                                    // | || [C.4] CAN_REV   ||
        && card.baton_mask == OMNITOOL_BIN_BATON_RUNG11                                                              // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (OmnitoolBinStatus::Await as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.exit_code == OMNITOOL_EXIT_OK                                                                        // | || [C.4] CAN_EX    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_omnitool_bin`] before releasing `OMNITOOL_EXIT_OK` (`0`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmnitoolBinFlightCard`].
 *
 * # Returns
 * `Ok(OMNITOOL_EXIT_OK)` (`0`) strictly when [`can_commit_omnitool_bin`] holds.
 *
 * # Errors
 * Returns `Err(OmnitoolBinStatus::Halt)` or `Err(OmnitoolBinStatus::Rollback)` on rejected cards.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0)` -> `[I-CLI-1101]` | `Err(Rollback)` -> `E-CLI-1103` | `Err(Halt)` -> `E-CLI-1104`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omnitool_exit_u8(                                                                                // | || [C.4] FN_CMT0   ||
    card: &OmnitoolBinFlightCard,                                                                                    // | || [C.4] FN_CMT1   ||
) -> Result<u8, OmnitoolBinStatus> {                                                                                 // | || [C.4] FN_CMT    ||
    if !can_commit_omnitool_bin(card) {                                                                              // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (OmnitoolBinStatus::Halt as i8) {                                 // | || [C.4] CMT_H     ||
            return Err(OmnitoolBinStatus::Halt);                                                                     // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(OmnitoolBinStatus::Rollback);                                                                     // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(OMNITOOL_EXIT_OK)                                                                                           // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with POSIX exit 1 or 2.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.bin | archetype=rust_bin_entry | role=cli_entrypoint                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=bin_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=false | no_leak=true | audience=tri | schema_tier=standard                         | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Keeps `omnitool` safe, predictable, and 100% consistent with `omnicheck` offline.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `fn main() -> ExitCode` in `C.1`, DAR projectors in `C.2`, identity in    : || [C.5] INTERMED  ||
// ||   :   `C.3`, and `commit_omnitool_exit_u8` in `C.4` mounting `omnitool_suite` (`0x03`) without Cargo path breaks. : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-11B `rust_closing.bin` port enforcing Sandwich preflight, : || [C.5] ENGINE    ||
// ||   :   12B `OmnitoolBinFlightCard`, `0x2000` baton & derived ALGO-02 V2 3rd key with zero test leakage.            : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Suite & CLI preflight pass; unified toolchain runs cleanly (`exit 0`).     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help, version, or `stages` preview rests cleanly (`exit 0`).               : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Chained validation fault emits `E-CLI-1103` and exits `1` cleanly.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Usage fault (`E-CLI-1102`) or preflight trip (`1104`) halts (`exit 2`).    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 2:10 (open:WEB) [C57.107[0-+++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Now therefore be wise, you kings. Be instructed, you judges of the earth."                                 : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
