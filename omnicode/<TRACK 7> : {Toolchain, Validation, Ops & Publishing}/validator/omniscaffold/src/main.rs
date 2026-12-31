// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 9A Primary CLI (`main.rs`)| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, thin CLI binary chassis, seams & laws.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Binary Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/main.rs                                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.main                                                      | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9A - Thin Primary CLI Binary Entrypoint (`omniscaffold`)                            | || [M.2] LAYER     ||
// || | @archetype     rust_bin | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Template Stamper (`omniscaffold`)                                    | || [M.4] SYSTEM    ||
// || | @role          Forward OS Process Arguments to `omniscaffold::cli::run_cli` & Return Deterministic ExitCode     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9A Thin CLI Binary)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | forbid_unsafe | thin_facade                                     | || [M.5] PROFILE   ||
// || | @scale         O(1) thin process wrapper delegating 100% of parsing/stamping to `omniscaffold` library          | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 (exit ok) | IDEAL=1 (rollback) | MAX=2 (halt)                             | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.bin schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omniscaffold::{cli, lib} | callers: humans, Make, omni, Era RunOmniscaffold                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero heavy parsing inside `main.rs`; `fn main()` dwells strictly in Block 5 `C.1`.            | || [M.6] INVAR 2   ||
// || |                3. Compiles to `omnicode/target/release/omniscaffold` with zero external crates.                 | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Matthew 13:55                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Is not this the carpenter's son? is not his mother called Mary? and his brethren..."                       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Mark 6:3                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "Isn't this the carpenter, the son of Mary, and brother of James, Joses, Judah, and Simon?"                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C97.23[--+0+]] (Matthew 13:55) | [C100.110[00--+]] (Mark 6:3) dual-witness coordinates        : || [Z:-1] ANCHOR   ||
// ||   : @principle     Honest daily craft meets every builder cleanly at the front-door command prompt                : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b9120e3515642983864c3f31:1c3d9dfba0d9c45182f4bdb292b8d3c682614498116adce4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides the `omniscaffold` executable you invoke from terminal, Make, or Era MCP    : || [M.8] HUMAN     ||
// ||   :     to list, preview, stamp, and verify OmniCode 5-Block files across all 21 families.                        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Thin `rust_*.bin` entrypoint mapping OS args into `omniscaffold::cli::run_cli` : || [M.8] INTERMED  ||
// ||   :     with clean `0/1/2` POSIX exit codes.                                                                      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep `#![forbid(unsafe_code)]` Rung-9A executable verifying       : || [M.8] ENGINE    ||
// ||   :     `LIB_SEALED == 1` preflight before running Block 5 `fn main() -> ExitCode`.                               : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.bin | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Thin Stamper Binary Shell         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Bin Doc | O.2 Lib Import | O.3 Pins | O.4 Card POD | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Main-Binary Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.bin : Thin Rung-9A CLI binary shell delegating strictly to `omniscaffold::cli`.         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Binary Rustdoc       : Closed `/*! ... */` docs with POSIX exit contract (`0`/`1`/`2`).    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Thin Library Import  : Strictly `std::{env, io, process}` + `omniscaffold` library API.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Binary Pins          : Rev 5, exits `0/1/2`, Rung-9A baton `0x01`, `LIB_SEALED`.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof : `MainBinStatus`, 12B `MainBinCard` & 16B `MainBinProofSheet`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Binary Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] BIN_DOC   ||
// || | DOC: WHAT - Documents the thin `omniscaffold` CLI binary (`omnicode/target/release/omniscaffold`).              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all logic inside `omniscaffold` library so Era MCP, `omni`, and tests run identical code.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Binary Documentation ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner `omniscaffold` Binary Documentation ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Thin Rung-9A POSIX binary shell for `omniscaffold`, delegating all CLI parsing, rendering,
 * in-process `omnicheck::fmt` formatting, and `omnicheck::auditors` verification to the library.
 *
 * # Diagnostic & DAR Codes
 * - `exit 0`: `+1:PROCEED` or `0:AWAIT` (`[I-SCAF-0001..0002]`).
 * - `exit 1`: Recoverable `-1:ROLLBACK` CLI/template/order fault.
 * - `exit 2`: Fail-closed `NULL:HALT` quarantine, traversal, or preflight tripwire.
 */                                                                                                                  // | || [O.1] BIN_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Thin Std + Library Import Firewall | Z=0 FIREWALL ]----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `std::{env, io, process::ExitCode}` and `omniscaffold::{LIB_SEALED, cli, lib_proof_sheet}`. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero business logic duplicated inside `main.rs`; strictly thin shell over `omniscaffold` library.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Process & `omniscaffold` Library Imports ([MIN/REQ]) ]------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Thin Shell Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::io;                                                                                                         // | || [O.2] USE_IO    ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EX    ||
use omniscaffold::cli::run_cli_args;                                                                                 // | || [O.2] USE_CLI   ||
use omniscaffold::{LIB_SEALED, lib_proof_sheet};                                                                     // | || [O.2] USE_LIB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Binary Revision & Exit Pins | Z=0 PINS ]-----------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, POSIX exits (`0/1/2`), and Rung-9A baton `0x0200`.                                      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform Track 7 exit semantics matching `omnicheck` and `omni`.                          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & Exit Constants ([MIN/REQ]) ]-------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Rung-9A Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Main-binary interface ABI revision pin (`Rev 5`). */                                                             // | || [O.3] DOC_REV   ||
pub const MAIN_BIN_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/** POSIX exit code for `+1:PROCEED` / `0:AWAIT` (`0`). */                                                           // | || [O.3] DOC_EX0   ||
pub const MAIN_EXIT_OK: u8 = 0;                                                                                      // | || [PIN] EX_0      ||
/** POSIX exit code for `-1:ROLLBACK` (`1`). */                                                                      // | || [O.3] DOC_EX1   ||
pub const MAIN_EXIT_ROLLBACK: u8 = 1;                                                                                // | || [PIN] EX_1      ||
/** POSIX exit code for `NULL:HALT` (`2`). */                                                                        // | || [O.3] DOC_EX2   ||
pub const MAIN_EXIT_HALT: u8 = 2;                                                                                    // | || [PIN] EX_2      ||
/** Rung-9 crate baton bit (`0x0200`). */                                                                            // | || [O.3] DOC_BTN   ||
pub const MAIN_BIN_BATON: u32 = 0x0200;                                                                              // | || [PIN] BTN       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MainBinStatus`, 12B `MainBinCard` & 16B `MainBinProofSheet` PODs.                          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes preflight gating before Block 5 `C.4` `fn main()` dispatches argv.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Binary Status, 12B Card & 16B Proof Sheet ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `MainBinStatus`, `MainBinCard` & `MainBinProofSheet` ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for thin `omniscaffold` binary preflight (`+1/0/-1/-2`). */                                // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MainBinStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** Preflight cleared (`+1`). */                                                                                 // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_1      ||
    /** Calm standby (`0`). */                                                                                       // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [O.4] ST_0      ||
    /** Recoverable rejection (`-1`). */                                                                             // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_N1     ||
    /** Preflight tripwire halt (`-2`). */                                                                           // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HL     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card certifying `main.rs` preflight before CLI dispatch. */                    // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MainBinCard {                                                                                             // | || [O.4] FC_DEF    ||
    /** Interface revision (`5`). */                                                                                 // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [O.4] FC_REV    ||
    /** Earned library baton from `omniscaffold::lib_proof_sheet` (`0x0100`). */                                     // | || [O.4] FC_F2     ||
    pub lib_baton: u32,                                                                                              // | || [O.4] FC_BTN    ||
    /** Macro CPI- posture. */                                                                                       // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [O.4] FC_MAC    ||
    /** Micro -SI posture. */                                                                                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [O.4] FC_MIC    ||
    /** POSIX exit code (`0`/`1`/`2`). */                                                                            // | || [O.4] FC_F5     ||
    pub exit_code: u8,                                                                                               // | || [O.4] FC_EX     ||
    /** Zero padding byte (`0`). */                                                                                  // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [O.4] FC_PAD    ||
}                                                                                                                    // | || [O.4] FC_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `main.rs` Block 4 checks. */                                   // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MainBinProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Rung-9 baton (`0x0200` or `0`). */                                                                    // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit criteria mask (`0x000F`). */                                                                        // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 verdict. */                                                                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 verdict. */                                                                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict. */                                                                                        // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 verdict. */                                                                                        // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity. */                                                                                          // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness. */                                                                                           // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet T4 verdict. */                                                                                 // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                    // | || [O.4] PS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs `omniscaffold` from your terminal with clean exit codes and zero clutter.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Verifies `lib_proof_sheet` before forwarding `env::args()` into `cli`.           : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Thin Rung-9A `rust_opening.bin` holding `fn main()` strictly in B5 C.4. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.bin | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Thin CLI Process Preflight & Dispatch     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Preflight | [B.2] Dispatch | [B.3] Status Gate | [B.4] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Library Preflight: `preflight_lib_baton` verifying `lib_proof_sheet()` pre-exec.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Thin Dispatch    : `dispatch_process_argv` delegating directly to `cli::run_*`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_main_bin_status` grading `MainBinStatus` (+1/0/-1/-2).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Thin Rung-9A body (`fn main()` stays strictly in Block 5 C.1).  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Library Preflight & Baton Gate | Z=0 PREFLIGHT ]----------------------------------------------+ || [B.1] PREFLIGHT ||
// || | DOC: WHAT - Verifies `LIB_SEALED == 1` and `lib_proof_sheet().earned_baton == 0x0100` before running CLI verbs. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents `omniscaffold` from running commands on an unverified library substrate.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `preflight_lib_baton()` returns the earned library baton (`0x0100` or `0`).                         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `preflight_lib_baton` ([MIN/REQ]) ]---------------------------------------------------------------- | || [B.1.1] CHECK   ||
// || | - - [ Group B.1.1.a: `preflight_lib_baton` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/** Runs `omniscaffold::lib_proof_sheet()` once and returns its earned baton (`0x0100` or `0`). */                   // | || [B.1] DOC_PLB   ||
#[must_use]                                                                                                          // | || [B.1] MU_PLB    ||
pub fn preflight_lib_baton() -> u32 {                                                                                // | || [B.1] FN_PLB    ||
    if LIB_SEALED != 1 { return 0; }                                                                                 // | || [B.1] PLB_SL    ||
    lib_proof_sheet().earned_baton                                                                                 // ==| || [B.1] PLB_RET   ||
}                                                                                                                    // | || [B.1] FN_PLBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Thin Process Argv Dispatcher | Z=0 DISPATCH ]-----------------------------------------------+ || [B.2] DISPATCH  ||
// || | DOC: WHAT - Forwards `argv[1..]` to `omniscaffold::cli::run_cli_args` with real stdio streams.                  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/main.rs` a thin shell around `omniscaffold::cli` with zero duplicated logic.             | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Locks stdout/stderr and invokes `run_cli_args` once.                                                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `dispatch_process_argv` ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.2.1] EXEC    ||
// || | - - [ Group B.2.1.a: `dispatch_process_argv` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/** Collects `args` and delegates execution cleanly to `omniscaffold::cli::run_cli_args`. */                         // | || [B.2] DOC_DPA   ||
pub fn dispatch_process_argv(args: &[String]) -> ExitCode {                                                          // | || [B.2] FN_DPA    ||
    let mut out = io::stdout().lock();                                                                               // | || [B.2] DPA_OUT   ||
    let mut err = io::stderr().lock();                                                                               // | || [B.2] DPA_ERR   ||
    run_cli_args(args, &mut out, &mut err)                                                                         // ==| || [B.2] DPA_RET   ||
}                                                                                                                    // | || [B.2] FN_DPAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Main-Binary Status Classifier | Z=0 GATE ]-----------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Maps `(rev, lib_baton)` onto quad-state `MainBinStatus`.                                            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `main_bin_proof_sheet` and Block 5 `fn main()` preflight on one `const fn`.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_main_bin_status`.                                                          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_main_bin_status` ([MIN/REQ]) ]--------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_main_bin_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Classifies Rung-9A binary preflight readiness into quad-state [`MainBinStatus`]. */                              // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_main_bin_status(rev: u32, lib_baton: u32) -> MainBinStatus {                                       // | || [B.3] FN_EV     ||
    if LIB_SEALED != 1 || rev != MAIN_BIN_INTERFACE_REV { MainBinStatus::Halt }                                      // | || [B.3] EV_H      ||
    else if lib_baton == 0x0100 { MainBinStatus::Proceed }                                                           // | || [B.3] EV_P      ||
    else { MainBinStatus::Rollback }                                                                               // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Launches `omniscaffold` cleanly only after checking the library foundation is sound.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates preflight/dispatch (Block 3) from `fn main() -> ExitCode` (Block 5).   : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A `rust_body.bin` interlocked on `LIB_SEALED == 1`.      : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.bin | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9A Main Bin QA      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.bin | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, `0/1/2` exits, PODs), self-audit & triad gate.   | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `main_bin_proof_sheet` (`0x0200`) & contract.      | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, POSIX `0/1/2` exits, `LIB_SEALED == 1`, `MAIN_BIN_BATON == 0x0200` & 12B/16B PODs.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time exit-code or POD layout drift before `main()` runs.                           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Binary Pins & POD Size Assertions ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `main_bin_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(MAIN_BIN_INTERFACE_REV == 5 && LIB_SEALED == 1 && MAIN_BIN_BATON == 0x0200);                   // | || [A.1] CAL_REV   ||
const _: () = assert!(MAIN_EXIT_OK == 0 && MAIN_EXIT_ROLLBACK == 1 && MAIN_EXIT_HALT == 2);                          // | || [A.1] CAL_EX    ||
const _: () = assert!(std::mem::size_of::<MainBinCard>() == 12);                                                     // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<MainBinProofSheet>() == 16);                                               // | || [A.1] CAL_PS    ||
/** Certifies Rung-9A `omniscaffold` binary compile-time invariants cleanly. */                                      // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn main_bin_static_proof() -> bool {                                                                       // | || [A.1] FN_SP     ||
    MAIN_BIN_INTERFACE_REV == 5 && LIB_SEALED == 1 && MAIN_EXIT_OK == 0                                            // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies library baton (`0x0100`) and read-only `--version` dispatch before main execution.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms the binary only executes over a verified Rung-8 library crate.                             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `main_bin_self_audit` calls `preflight_lib_baton() == 0x0100`.                                      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Preflight Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `main_bin_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs preflight self-audit confirming `lib_proof_sheet()` earns `0x0100`. */                                      // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn main_bin_self_audit() -> bool {                                                                               // | || [A.2] FN_SA     ||
    main_bin_static_proof() && preflight_lib_baton() == 0x0100                                                     // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-9A preflight via `eval_main_bin_status`.                                                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `main_bin_proof_sheet` cleanly.                                              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn main_bin_triad_gate`.                                                                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `main_bin_triad_gate` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `main_bin_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-9A binary preflight readiness as a T4 weight (`+1/-1/-2`). */                                        // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn main_bin_triad_gate(lib_baton: u32) -> i8 {                                                             // | || [A.3] FN_TG     ||
    eval_main_bin_status(MAIN_BIN_INTERFACE_REV, lib_baton) as i8                                                  // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-9A Main CLI Binary Signal Semantics            | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exit_codes@R20 | A.2=main_bin_audit@R10 | A.3=main_bin_triad@R15 | A.4=main_bin_tests@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises preflight Proof Sheet (`0x0200`) & Flight Card under `#[cfg(test)]`.                      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any binary preflight regression locally during `cargo test --bins`.                         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `main::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_main_bin_preflight_and_proof_sheet() {                                                           // | || [A.4] T1_FN     ||
        let sheet = main_bin_proof_sheet();                                                                          // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, MAIN_BIN_BATON);                                                              // | || [A.4] T1_A1     ||
        assert_eq!(sheet.t4_verdict, 1);                                                                             // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Binary Proof Sheet Synthesizer | Z=0 PROOF ]------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `MainBinProofSheet` certifying Rung-9A (`0x0200`) in 1x pass.                   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed by Block 5 `C.1` `fn main()` before executing user commands.                               | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, library baton & triad gate once into C-ABI `16B` POD.                       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `main_bin_proof_sheet` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `main_bin_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`MainBinProofSheet`] certifying Rung-9A (`earned_baton == 0x0200` when clean). */                   // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn main_bin_proof_sheet() -> MainBinProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let s1 = if main_bin_static_proof() { 1 } else { -2 };                                                           // | || [A.5] PS_S1     ||
    let lb = preflight_lib_baton();                                                                                  // | || [A.5] PS_LB     ||
    let s2 = if lb == 0x0100 { 1 } else { -2 };                                                                      // | || [A.5] PS_S2     ||
    let s3 = main_bin_triad_gate(lb);                                                                                // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    MainBinProofSheet {                                                                                              // | || [A.5] PS_R0     ||
        earned_baton: if ok { MAIN_BIN_BATON } else { 0 },                                                           // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 901 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `omniscaffold` checks its foundation cleanly before answering commands.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `MainBinProofSheet` gating Block 5 `fn main() -> ExitCode`.      : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A `rust_audit.bin` locking POSIX exit pins (`0/1/2`).    : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.bin | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & `main()` : `main_bin_flight_card`, `is_main_bin_ready` & `fn main()`.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_main_bin_rail_label`, `project_main_bin_tryte5`.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Binary Seal     : `MAIN_BIN_MODULE_ID`, `MAIN_BIN_SEALED` & Block 4 A.5 ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_main_bin`, `commit_main_bin_exit_u8` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Flight Card, Readiness & `fn main() -> ExitCode` | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `main_bin_proof_sheet` first, packs `MainBinCard`, and hosts `fn main() -> ExitCode`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees `omniscaffold` refuses to run if library preflight fails.                | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `main_bin_flight_card`, `is_main_bin_ready`, `main_bin_status` & thin `fn main()`.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card, Readiness Handshake & Process Entrypoint ([MIN/REQ]) ]--------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Thin `fn main()` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`MainBinCard`] from Block 4 `A.5` [`main_bin_proof_sheet`] (`1x`). */                 // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn main_bin_flight_card() -> MainBinCard {                                                                       // | || [C.1] FN_FC     ||
    let ps = main_bin_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => MAIN_EXIT_OK, -1 => MAIN_EXIT_ROLLBACK, _ => MAIN_EXIT_HALT,                                        // | || [C.1] FC_EX1    ||
    };                                                                                                               // | || [C.1] FC_EX     ||
    let lib_baton = if ps.earned_baton == MAIN_BIN_BATON { 0x0100 } else { 0 };                                      // | || [C.1] FC_LB0    ||
    MainBinCard {                                                                                                    // | || [C.1] FC_LIT    ||
        rev: MAIN_BIN_INTERFACE_REV, lib_baton,                                                                      // | || [C.1] FC_LB     ||
        macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict, exit_code, reserved: 0,                                // | || [C.1] FC_TAIL   ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when `omniscaffold` preflight earns `MAIN_BIN_BATON` (`0x0200`). */                               // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_main_bin_ready() -> bool { main_bin_proof_sheet().earned_baton == MAIN_BIN_BATON }                         // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight CLI startup diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn main_bin_status() -> &'static str {                                                                           // | || [C.1] FN_STS0   ||
    if is_main_bin_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] FN_STS1   ||
}                                                                                                                    // | || [C.1] FN_STS    ||
/** Process entrypoint verifying library preflight via Block 4 before dispatching CLI arguments. */                  // | || [C.1] DOC_MAIN  ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    let card = main_bin_flight_card();                                                                               // | || [C.1] MN_CARD   ||
    if commit_main_bin_exit_u8(&card).is_err() { return ExitCode::from(MAIN_EXIT_HALT); }                            // | || [C.1] MN_CHK    ||
    let args: Vec<String> = env::args().skip(1).collect();                                                           // | || [C.1] MN_ARG    ||
    dispatch_process_argv(&args)                                                                                   // ==| || [C.1] MN_RET    ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MainBinCard` onto Double-Rail posture labels and Tryte5 sentinel octets.                  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures CLI callers never receive a false `exit 0` on preflight or audit faults.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_main_bin_rail_label` & `project_main_bin_tryte5`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_main_bin_rail_label` & `project_main_bin_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Preflight + library command cleared cleanly -> POSIX `exit 0` )                     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Help / version / dry-run completed calmly -> POSIX `exit 0` )                       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: bad args or stamp refusal -> POSIX `exit 1` )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Quarantine or preflight tripwire locks binary closed -> POSIX `exit 2` )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`MainBinCard`] onto its Double-Rail posture string. */                                                 // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_main_bin_rail_label(card: &MainBinCard) -> &'static str {                                       // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (MainBinStatus::Halt as i8) { "TRIP:HALT" }                           // | || [C.2] PRL_H     ||
    else if card.micro_si == (MainBinStatus::Rollback as i8) { "THROW:ROLLBACK" }                                    // | || [C.2] PRL_R     ||
    else if card.micro_si == (MainBinStatus::Await as i8) { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }               // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`MainBinCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`). */                                 // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_main_bin_tryte5(card: &MainBinCard) -> u8 {                                                     // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (MainBinStatus::Halt as i8) { 243 }                                   // | || [C.2] PT5_H     ||
    else if card.micro_si == (MainBinStatus::Rollback as i8) { 244 }                                                 // | || [C.2] PT5_R     ||
    else if card.micro_si == (MainBinStatus::Await as i8) { 245 } else { 246 }                                     // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Binary Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `MAIN_BIN_MODULE_ID` matching Block 1 `@id` & `MAIN_BIN_SEALED` baton constant.           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties thin CLI entrypoint directly to crate telemetry and self-audit checks cleanly.                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Binary Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `MAIN_BIN_MODULE_ID` & `MAIN_BIN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated binary identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const MAIN_BIN_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.main";                                  // | || [C.3] SEAL_ID   ||
/** Earned compile-time binary baton interlocked on `LIB_SEALED` (`1`). */                                           // | || [C.3] DOC_SLD   ||
pub const MAIN_BIN_SEALED: u32 = LIB_SEALED;                                                                       // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic CLI Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_main_bin` & `commit_main_bin_exit_u8` + `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees CLI dispatch runs ONLY when library preflight clears `0x0100`.                           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly before `dispatch_process_argv`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic POSIX Exit Gate ([STD]) ]-------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_main_bin` & `commit_main_bin_exit_u8` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may commit a clean `exit 0`. */                       // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_main_bin(card: &MainBinCard) -> bool {                                                       // | || [C.4] FN_CAN    ||
    MAIN_BIN_SEALED == 1 && !MAIN_BIN_MODULE_ID.is_empty() && card.rev == MAIN_BIN_INTERFACE_REV                     // | || [C.4] CAN_1     ||
        && card.lib_baton == 0x0100 && card.macro_cpi > 0                                                            // | || [C.4] CAN_2     ||
        && card.micro_si >= (MainBinStatus::Await as i8) && card.reserved == 0                                     // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically verifies [`can_commit_main_bin`] before releasing POSIX exit `0` or fault `1`/`2`. */                 // | || [C.4] DOC_CMT   ||
pub const fn commit_main_bin_exit_u8(card: &MainBinCard) -> Result<u8, u8> {                                         // | || [C.4] FN_CMT    ||
    if can_commit_main_bin(card) { Ok(card.exit_code) }                                                              // | || [C.4] CMT_OK    ||
    else if card.macro_cpi <= 0 || card.micro_si <= (MainBinStatus::Halt as i8) {                                    // | || [C.4] CMT_HL0   ||
        Err(MAIN_EXIT_HALT)                                                                                          // | || [C.4] CMT_HL    ||
    }                                                                                                                // | || [C.4] CMT_HLE   ||
    else { Err(MAIN_EXIT_ROLLBACK) }                                                                               // ==| || [C.4] CMT_RB    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with POSIX exit 1 or 2.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.bin | archetype=rust_bin_entry | role=cli_entrypoint                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=bin_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs preflight first, executes your command, and exits with clear `0`/`1`/`2` codes.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `fn main() -> ExitCode` cleanly in Block 5 `C.1 [EXEC]` after Block 4.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A `rust_closing.bin` powering Track 7 & Era MCP cleanly. : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Preflight + CLI verb clear; exits `0` cleanly.                             : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help, version & dry-run rest cleanly on `exit 0`.                          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Bad arguments or refusal exits `1` with DAR hints.                         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Secret quarantine or preflight tripwire locks closed on `exit 2`.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 61:8 (open:WEB) [C77.144[0+0--]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "For I, Yahweh, love justice, I hate robbery with iniquity; and I will give them their recompense in        : || [C.5] 3RD_TXT   ||
// ||   :   truth, and I will make an everlasting covenant with them."                                                  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
