// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9E CLI Seal & Study Command Leaf    | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Leaf Ontology ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/cli/seal_cmd.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.seal_cmd                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9E - CLI Scripture Study, Pre-Mint Gate & ALGO-02 V2 Seal Executor (`0x10`)         | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::cli`)                                         | || [M.4] SYSTEM    ||
// || | @role          Execute `omnicheck seal` (--study, --ground, --mint, --remint, --verify) Mode A/B Safely (`0x10`)| || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9E CLI Seal Command Leaf)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F) over target files or O(V) over Track 3 KJV/WEB study corpus                                 | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Mode B Study/Verify | IDEAL=Mode A Mint/Remint | MAX=16 File Families       | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | below: scripture, auditors, fmt, rules, error (`0401..0404`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Mode A/B safe routing through `crate::scripture::cipher_seam` (never exposes cipher secret).  | || [M.6] INVAR 2   ||
// || |                3. Evaluates all 16 file families (incl. Option A `.sh`/`.omni`/`.tape`) prior to mint/remint.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 8:58                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "That he may incline our hearts unto him, to walk in all his ways, and to keep his commandments, and his    : || [Z:-1] KJV_TXT  ||
// ||   :    statutes, and his judgments, which he commanded our fathers."                                              : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Proverbs 13:18                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Poverty and shame come to him who refuses discipline, but he who heeds correction shall be honored."       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C37.52[-0++0]] (1 Kings 8:58) | [C68.241[++++0]] (Proverbs 13:18) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Public Scripture study and Mode A/B triadic sealing keep every witness verified and uncorrupted: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c6e6f605a8a3faec0a8b1d7a:3ccc02df4a8f61315eb79a7f2680c62a71141b49830fccea      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs public Track 3 Scripture study searches anywhere and guards local ALGO-02       : || [M.8] HUMAN     ||
// ||   :     sealing so unaligned or unfinished files are caught before any seal enters the ledger.                    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Isolates `--study`, `--ground`, `--mint`, `--remint`, `--verify`, pre-mint     : || [M.8] INTERMED  ||
// ||   :     Rev 5 checks, and width-preserving `@scripture_seal` replacement cleanly from general CLI dispatch.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9E leaf (`0x10`, `DIAG_CLI_SEAL_0401..0404`) enforcing  : || [M.8] ENGINE    ||
// ||   :     Mode A/B parity (`can_mint_local_seals`), 12B FlightCard, 16B ProofSheet & C.4 commit gate.               : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9E seal-command ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.            : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9E CLI Seal Command & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Triad & PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9E Seal Command Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Mode A/B safe Scripture study, pre-mint gate & ALGO-02 V2 seal leaf (`0x10`).     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` seal doc + `E-CLI-0401..0404` DAR codes.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : `std` + `args`, `bundles`, `core`, `fmt`, `rules` & `error`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, `CLI_SEAL_CMD_REV = 5` & baton bit `0x10`.                   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Triad & PODs         : `MintWitnessTriad`, `CliSealStatus`, 12B Card & 16B ProofSheet.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9E Seal Anchor | Z=0 THRESHOLD ]-------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9E `seal` execution to `E-CLI-0401..0404`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates public Track 3 study/verify from sovereign Mode A mint/remint cleanly in one CLI leaf.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Seal Command Rustdoc ([MIN/REQ]) ]------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9E `omnicheck seal` Scripture study, grounding, pre-mint evaluation & V2 seal leaf (`0x10`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0401 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK]`: Track 3 Scripture store not found.
 * - `[E-CLI-0402 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Pre-mint Rev 5 alignment gate fail.
 * - `[E-CLI-0403 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Ledger I/O or seal token mismatch.
 * - `[E-CLI-0404 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: `cli::seal_cmd` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Runs public Scripture study anywhere and verifies files before local ALGO-02 sealing runs.
 *
 * # For Systems Programmers & Engine Architects
 * Enforces Mode A/B parity via `crate::scripture::cipher_seam` across all 16 file families.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::{fs, io, path}`, `args`, `bundles`, `core`, `fmt`, `rules` & `error` only.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero upward imports from `dispatch.rs` or `toolchain.rs` keep the Rung-9 CLI DAG acyclic.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports `DIAG_CLI_SEAL_*`, `RuleSet`, `FmtTemplateSet`, and `BundleKind` cleanly inside `O.2.1`.    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Downward Crate Imports ([MIN/REQ]) ]-------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Filesystem, Peer CLI, Rules, Fmt & Error Seams ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] IMP_FS    ||
use std::io::Write;                                                                                                  // | || [O.2] IMP_IO    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] IMP_PATH  ||
use super::args::{GlobalOpts, OutputFormat, SealCmd};                                                                // | || [O.2] IMP_ARG   ||
use super::bundles::{BundleKind, expand_path_bundles};                                                               // | || [O.2] IMP_BND   ||
use crate::core::CheckReport;                                                                                        // | || [O.2] IMP_REP   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_SEAL_LEDGER_OR_TOKEN, DIAG_CLI_SEAL_MISSING_STORE, DIAG_CLI_SEAL_PREMINT_REJECT,                        // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_SEAL_SELF_AUDIT_HALT,                                                                                   // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
use crate::fmt::{DEFAULT_FMT_TOLERANCE, FmtTemplateSet};                                                             // | || [O.2] IMP_FMT   ||
use crate::rules::{RuleSet, discover_default_rules_dir};                                                             // | || [O.2] IMP_RUL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9E ABI & Baton Pins | Z=0 PINS ]--------------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, legacy alias `CLI_SEAL_CMD_REV = 5` & earned baton bit `0x10`.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time calipers in Block 4 `A.1` verify seal command ABI before executing any witness write.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exposes `CLI_SEAL_CMD_INTERFACE_REV`, `CLI_SEAL_CMD_REV`, and `CLI_SEAL_CMD_BATON_BIT`.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Seal Command Revision & Baton Bit ([MIN/REQ]) ]---------------------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5 & Leaf Baton `0x10` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9E CLI seal-command ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_IREV  ||
pub const CLI_SEAL_CMD_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Legacy compatibility alias for [`CLI_SEAL_CMD_INTERFACE_REV`] (`Rev 5`).
 *
 * # Value & Invariants
 * Strictly equal to `CLI_SEAL_CMD_INTERFACE_REV` (`5`).
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_SEAL_CMD_REV: u32 = CLI_SEAL_CMD_INTERFACE_REV;                                                      // ==| || [PIN] SREV=5    ||
/**
 * Rung-9E earned leaf baton bit assigned to `cli::seal_cmd` (`0x10`).
 *
 * # Value & Invariants
 * Disjoint bit `4` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_SEAL_CMD_BATON_BIT: u32 = 0x10;                                                                      // ==| || [PIN] BIT=0x10  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Loaded Triad Record, Quad-State Status & 12B/16B C-ABI PODs | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines internal `MintWitnessTriad`, `CliSealStatus`, 12B FlightCard & 16B ProofSheet PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Separates loaded Track 3 witness state and Mode A/B readiness cards cleanly from execution logic.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 defines internal `MintWitnessTriad`; O.4.2 defines Status, 12B Card & 16B ProofSheet PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Internal Loaded Witness Triad Carrier ([MIN/REQ]) ]-----------------------------------------------  | || [O.4.1] TRIAD   ||
// || | - - [ Group O.4.1.a: `MintWitnessTriad` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
struct MintWitnessTriad<'a> {                                                                                        // | || [O.4] MT_DEF    ||
    kjv: crate::scripture::LoadedWitness,                                                                            // | || [O.4] MT_KJV    ||
    web: crate::scripture::LoadedWitness,                                                                            // | || [O.4] MT_WEB    ||
    third: crate::scripture::ThirdKeyWitness,                                                                        // | || [O.4] MT_3RD    ||
    third_text: String,                                                                                              // | || [O.4] MT_TXT    ||
    _marker: std::marker::PhantomData<&'a ()>,                                                                       // | || [O.4] MT_MRK    ||
}                                                                                                                  // ==| || [O.4] MT_END    ||
// || | ---[ O.4.2: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: `CliSealStatus`, `CliSealFlightCard` & `CliSealProofSheet` ] - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-9E `cli::seal_cmd` readiness (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Mode A sovereign local cipher active and self-audit cleared.
 * - `Await (0)`: Mode B public study/verify active calmly without local cipher.
 * - `Rollback (-1)`: Missing store, pre-mint rejection, or ledger I/O fault caught.
 * - `Halt (-2)`: Mode A/B parity or `seal_cmd_self_audit()` tripwire tripped.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0401..0403]` | `Halt` -> `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliSealStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** Mode A sovereign sealing + public study/verify cleared cleanly. */                                           // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Mode B public study/verify resting calmly without local cipher. */                                           // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Missing store, pre-mint misalignment, or ledger error rejected. */                                           // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Mode A/B parity or `seal_cmd_self_audit()` tripwire halted fail-closed. */                                   // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::seal_cmd` readiness.
 *
 * # Fields
 * - `mode_flags`: Bit `0x01` when local Mode A cipher is compiled in, else `0x00` (Mode B).
 * - `dar_subcode`: Zero when clean, else `DIAG_CLI_SEAL_*` subcode (`401..=404`).
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI seal posture (`+1` Mode A, `0` Mode B, `-1`/`-2` on fault).
 * - `leaf_bit`: Earned Rung-9E leaf bit (`0x10` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_seal_cmd_rail_label` and `project_seal_cmd_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliSealFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /** Active mode bitflags (`0x01` Mode A local cipher, `0x00` Mode B public). */                                  // | || [O.4] FC_F1     ||
    pub mode_flags: u32,                                                                                             // | || [POD] MODE_FLG  ||
    /** Zero when clean, else `DIAG_CLI_SEAL_*` subcode (`401..=404`). */                                            // | || [O.4] FC_F2     ||
    pub dar_subcode: u32,                                                                                            // | || [POD] DAR_SUB   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9E leaf bit (`CLI_SEAL_CMD_BATON_BIT as u8 == 0x10`). */                                         // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::seal_cmd` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x10 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `401..=404`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `401..=404` matching `[E-CLI-0401..0404]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliSealProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Rung-9E baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else seal-command DAR subcode (`401..=404`). */                                             // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 Mode A/B readiness probe verdict (`+1`, `0`, `-1`, `-2`). */                                       // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares safe Scripture study and pre-mint alignment checks before modifying any seal. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `MintWitnessTriad` and Mode A/B readiness cards cleanly from Block 3    : || [O.5] INTERMED  ||
// ||   :   pre-mint evaluators, in-place seal token rewriters, and `--study`/`--mint`/`--remint`/`--verify` handlers.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9E `rust_opening.lib` (`0x10`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_SEAL_0401..0404` across Mode A (`+1:PROCEED`) and Mode B (`0:AWAIT`) cleanly.                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9E Seal Pre-Mint & Mode A/B Runner   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Seal Helpers | [B.2] Seal Executor | [B.3] Status Gate | [B.4] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Mode & Token     : `can_mint_local_seals`, target resolver & in-place seal writer. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Pre-Mint & Exec  : 16-family pre-mint evaluator, triad loader & `execute_seal_*`.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_seal_cmd_status` (`Proceed` Mode A / `Await` Mode B).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Mode A/B Probe, Path Resolver & In-Place Seal Token Writer | Z=0 HELPERS ]--------------------+ || [B.1] HELPERS   ||
// || | DOC: WHAT - Probes Mode A local cipher availability, resolves workspace paths & rewrites `@scripture_seal`.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact 143-col Sovereign Vault wall alignment and split `:seal-head:`/`:seal-body:` pairs. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `can_mint_local_seals`, `resolve_mint_target_path`, and `replace_scripture_seal_in_place`.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Mode A/B Capability, Target Resolver & Width-Preserving Rewriter ([MIN/REQ]) ]--------------------  | || [B.1.1] SEALS   ||
// || | - - [ Group B.1.1.a: `can_mint_local_seals`, `resolve_mint_target_path`, `replace_scripture_seal_in_place` ]    | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when the active build supports local ALGO-02 cryptographic minting (Mode A).
 *
 * # Arguments
 * None (queries compile-time `crate::scripture::cipher_seam::is_local_cipher_available`).
 *
 * # Returns
 * `true` in Mode A local workstation builds; `false` in Mode B cloud/public builds.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Parity against `cfg!(omni_has_local_cipher)` verified in `seal_cmd_self_audit()` (`E-CLI-0404`).
 */                                                                                                                  // | || [B.1] DOC_MNT   ||
#[must_use]                                                                                                          // | || [B.1] MU_MNT    ||
pub const fn can_mint_local_seals() -> bool {                                                                        // | || [B.1] FN_MNT    ||
    crate::scripture::cipher_seam::is_local_cipher_available()                                                       // | || [B.1] MNT_RET   ||
}                                                                                                                    // | || [B.1] FN_MNTE   ||
fn resolve_mint_target_path(file_path: &str, ledger_path: &Path) -> Option<PathBuf> {                                // | || [B.1] FN_RSLV   ||
    let raw = Path::new(file_path);                                                                                  // | || [B.1] RS_RAW    ||
    if raw.is_file() { return Some(raw.to_path_buf()); }                                                             // | || [B.1] RS_DIR    ||
    let abs_lp = if ledger_path.is_absolute() {                                                                      // | || [B.1] RS_LP0    ||
        ledger_path.to_path_buf()                                                                                    // | || [B.1] RS_LP1    ||
    } else if let Ok(cwd) = std::env::current_dir() {                                                                // | || [B.1] RS_LP2    ||
        cwd.join(ledger_path)                                                                                        // | || [B.1] RS_LP3    ||
    } else {                                                                                                         // | || [B.1] RS_LP4    ||
        ledger_path.to_path_buf()                                                                                    // | || [B.1] RS_LP5    ||
    };                                                                                                               // | || [B.1] RS_LPE    ||
    let mut starts: Vec<PathBuf> = vec![abs_lp];                                                                     // | || [B.1] RS_ST0    ||
    if let Ok(cwd) = std::env::current_dir() { starts.push(cwd); }                                                   // | || [B.1] RS_ST1    ||
    let stripped_repo = file_path.strip_prefix("omnicode/");                                                         // | || [B.1] RS_STRP   ||
    for start in &starts {                                                                                           // | || [B.1] RS_LP     ||
        for anc in start.ancestors().take(7) {                                                                       // | || [B.1] RS_ANC    ||
            let direct = anc.join(file_path);                                                                        // | || [B.1] RS_D1     ||
            if direct.is_file() { return Some(direct); }                                                             // | || [B.1] RS_D2     ||
            let nested = anc.join("omnicode").join(file_path);                                                       // | || [B.1] RS_N1     ||
            if nested.is_file() { return Some(nested); }                                                             // | || [B.1] RS_N2     ||
            if let Some(rel) = stripped_repo {                                                                       // | || [B.1] RS_T0     ||
                let trimmed = anc.join(rel);                                                                         // | || [B.1] RS_T1     ||
                if trimmed.is_file() { return Some(trimmed); }                                                       // | || [B.1] RS_T2     ||
            }                                                                                                        // | || [B.1] RS_TE     ||
        }                                                                                                            // | || [B.1] RS_ANCE   ||
    }                                                                                                                // | || [B.1] RS_LPE2   ||
    None                                                                                                             // | || [B.1] RS_NONE   ||
}                                                                                                                    // | || [B.1] FN_RSLVE  ||
fn replace_scripture_seal_token(line: &str, new_seal: &str) -> Option<String> {                                      // | || [B.1] FN_RST    ||
    if line.trim_start().starts_with("\"scripture_seal\":")                                                          // | || [B.1] RST_JS0   ||
        && let Some(q1) = line.find("\"OMNI-SEAL-V")                                                                 // | || [B.1] RST_JS1   ||
        && let Some(q2_rel) = line[q1 + 1..].find('"')                                                               // | || [B.1] RST_JS2   ||
    {                                                                                                                // | || [B.1] RST_JS3   ||
        let tok_end = q1 + 1 + q2_rel;                                                                               // | || [B.1] RST_JS4   ||
        let mut out = String::with_capacity(line.len() + new_seal.len());                                            // | || [B.1] RST_JS5   ||
        out.push_str(&line[..q1 + 1]);                                                                               // | || [B.1] RST_JS6   ||
        out.push_str(new_seal);                                                                                      // | || [B.1] RST_JS7   ||
        out.push_str(&line[tok_end..]);                                                                              // | || [B.1] RST_JS8   ||
        return Some(out);                                                                                            // | || [B.1] RST_JS9   ||
    }                                                                                                                // | || [B.1] RST_JSE   ||
    let idx = line.find("@scripture_seal ")?;                                                                        // | || [B.1] RST_IDX   ||
    let after_tag = &line[idx + "@scripture_seal ".len()..];                                                         // | || [B.1] RST_AFT   ||
    let ws_skip = after_tag.len() - after_tag.trim_start().len();                                                    // | || [B.1] RST_WS    ||
    let tok_start = idx + "@scripture_seal ".len() + ws_skip;                                                        // | || [B.1] RST_TS    ||
    let rest = &line[tok_start..];                                                                                   // | || [B.1] RST_RS    ||
    if !rest.starts_with("OMNI-SEAL-V") { return None; }                                                             // | || [B.1] RST_PFX   ||
    let tok_len = rest.find(|c: char| c.is_ascii_whitespace()).unwrap_or(rest.len());                                // | || [B.1] RST_TL    ||
    let old_tok = &rest[..tok_len];                                                                                  // | || [B.1] RST_OLD   ||
    let mut rebuilt = String::with_capacity(line.len() + new_seal.len());                                            // | || [B.1] RST_RB    ||
    rebuilt.push_str(&line[..tok_start]);                                                                            // | || [B.1] RST_P1    ||
    rebuilt.push_str(new_seal);                                                                                      // | || [B.1] RST_P2    ||
    let tail = &rest[tok_len..];                                                                                     // | || [B.1] RST_TAIL  ||
    if let Some(col) = tail.find(": ||") && old_tok.len() != new_seal.len() {                                        // | || [B.1] RST_W0    ||
        let diff = new_seal.len() as isize - old_tok.len() as isize;                                                 // | || [B.1] RST_W1    ||
        let spaces = col.saturating_sub(usize::try_from(diff.max(0)).unwrap_or(0));                                  // | || [B.1] RST_W2    ||
        let extra = usize::try_from((-diff).max(0)).unwrap_or(0);                                                    // | || [B.1] RST_W3    ||
        rebuilt.push_str(&" ".repeat(spaces + extra));                                                               // | || [B.1] RST_W4    ||
        rebuilt.push_str(&tail[col..]);                                                                              // | || [B.1] RST_W5    ||
    } else {                                                                                                         // | || [B.1] RST_WE0   ||
        rebuilt.push_str(tail);                                                                                      // | || [B.1] RST_WE1   ||
    }                                                                                                                // | || [B.1] RST_WE    ||
    Some(rebuilt)                                                                                                  // ==| || [B.1] RST_RET   ||
}                                                                                                                    // | || [B.1] FN_RSTE   ||
/**
 * Rewrites Block 1 `@scripture_seal` (or split `:seal-head:`/`:seal-body:`) in-place cleanly.
 *
 * # Arguments
 * - `text`: Full UTF-8 file text containing an existing `OMNI-SEAL-V*` or split AsciiDoc seal.
 * - `new_seal`: Freshly minted `OMNI-SEAL-V2:*` token string.
 *
 * # Returns
 * `Some(String)` updated file contents preserving exact wall geometry, or `None` if no token found.
 *
 * # Panics & Invariants
 * Never panics; modifies at most the first Block 1 seal token while preserving all other bytes.
 *
 * # Diagnostic & DAR Codes
 * - `None` triggers `[E-CLI-0403 | Tryte5 251/0xFB TrapParityCrc]` during `--remint`.
 */                                                                                                                  // | || [B.1] DOC_RIP   ||
pub(crate) fn replace_scripture_seal_in_place(text: &str, new_seal: &str) -> Option<String> {                        // | || [B.1] FN_RIP    ||
    if text.lines().any(|l| l.trim_start().starts_with(":seal-head:"))                                               // | || [B.1] RIP_AD0   ||
        && text.lines().any(|l| l.trim_start().starts_with(":seal-body:"))                                           // | || [B.1] RIP_AD1   ||
        && let Some((head, body)) = new_seal.rsplit_once(':')                                                        // | || [B.1] RIP_AD2   ||
    {                                                                                                                // | || [B.1] RIP_AD3   ||
        let mut saw_head = false;                                                                                    // | || [B.1] RIP_H0    ||
        let mut saw_body = false;                                                                                    // | || [B.1] RIP_B0    ||
        let mut lines: Vec<String> = Vec::new();                                                                     // | || [B.1] RIP_LNS   ||
        for line in text.split('\n') {                                                                               // | || [B.1] RIP_LP1   ||
            if !saw_head && line.trim_start().starts_with(":seal-head:") {                                           // | || [B.1] RIP_SH    ||
                lines.push(format!(":seal-head: {head}"));                                                           // | || [B.1] RIP_SH1   ||
                saw_head = true;                                                                                     // | || [B.1] RIP_SH2   ||
            } else if !saw_body && line.trim_start().starts_with(":seal-body:") {                                    // | || [B.1] RIP_SB    ||
                lines.push(format!(":seal-body: {body}"));                                                           // | || [B.1] RIP_SB1   ||
                saw_body = true;                                                                                     // | || [B.1] RIP_SB2   ||
            } else {                                                                                                 // | || [B.1] RIP_SO    ||
                lines.push(line.to_string());                                                                        // | || [B.1] RIP_SO1   ||
            }                                                                                                        // | || [B.1] RIP_SE    ||
        }                                                                                                            // | || [B.1] RIP_LP1E  ||
        return (saw_head && saw_body).then(|| lines.join("\n"));                                                     // | || [B.1] RIP_ADR   ||
    }                                                                                                                // | || [B.1] RIP_ADE   ||
    let mut replaced = false;                                                                                        // | || [B.1] RIP_FLG   ||
    let mut lines: Vec<String> = Vec::new();                                                                         // | || [B.1] RIP_OUT   ||
    for line in text.split('\n') {                                                                                   // | || [B.1] RIP_LP2   ||
        if !replaced && let Some(next_line) = replace_scripture_seal_token(line, new_seal) {                         // | || [B.1] RIP_R0    ||
            lines.push(next_line);                                                                                   // | || [B.1] RIP_R1    ||
            replaced = true;                                                                                         // | || [B.1] RIP_R2    ||
        } else {                                                                                                     // | || [B.1] RIP_R3    ||
            lines.push(line.to_string());                                                                            // | || [B.1] RIP_R4    ||
        }                                                                                                            // | || [B.1] RIP_RE    ||
    }                                                                                                                // | || [B.1] RIP_LP2E  ||
    replaced.then(|| lines.join("\n"))                                                                             // ==| || [B.1] RIP_RET   ||
}                                                                                                                    // | || [B.1] FN_RIPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 16-Family Pre-Mint Gate, Triad Loader & Seal Command Executor | Z=0 EXECUTOR ]--------------+ || [B.2] EXECUTOR  ||
// || | DOC: WHAT - Evaluates Rev 5 Block 1..5 & Option A framing before mint/remint and executes all 4 `seal` modes.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures no unaligned file enters the hash ledger and Mode B stays 100% safe for public study/verify.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `evaluate_file_before_mint` (incl. `Shell`/`OmniTape`), `load_mint_witness_triad`, `execute_seal_*`.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pre-Mint Alignment Gate, Witness Triad Loader & Executor ([MIN/REQ]) ]----------------------------  | || [B.2.1] EXEC    ||
// || | - - [ Group B.2.1.a: `evaluate_file_before_mint`, `load_mint_witness_triad` & `execute_seal_command` ] - - - -  | || [GRP] B.2.1.a   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] EF_ALW    ||
fn evaluate_file_before_mint(                                                                                        // | || [B.2] FN_EF0    ||
    target: &Path, kind: crate::auditors::metadata::MetadataFileKind, raw: &[u8],                                    // | || [B.2] FN_EF1    ||
    file_id: &str, group_tag: &str, kjv_ref: &str, web_ref: &str, principle: &str,                                   // | || [B.2] FN_EF2    ||
    rules: &RuleSet, report: &mut CheckReport,                                                                       // | || [B.2] FN_EF3    ||
) -> Result<String, ()> {                                                                                            // | || [B.2] FN_EF4    ||
    use crate::auditors::audit::audit_audit_with_rules;                                                              // | || [B.2] EF_U1     ||
    use crate::auditors::body::audit_body_with_rules;                                                                // | || [B.2] EF_U2     ||
    use crate::auditors::closing::audit_closing_with_rules;                                                          // | || [B.2] EF_U3     ||
    use crate::auditors::metadata::{MetadataFileKind, extract_metadata_with_rules};                                  // | || [B.2] EF_U4     ||
    use crate::auditors::opening::audit_opening_with_rules;                                                          // | || [B.2] EF_U5     ||
    use crate::core::{                                                                                               // | || [B.2] EF_U6A    ||
        OpeningTier, audit_common_hygiene_with_rules, is_open_border_beam, is_sovereign_vault_line,                  // | || [B.2] EF_U6B    ||
    };                                                                                                               // | || [B.2] EF_U6E    ||
    use crate::fmt::{FmtTier, TemplatePosture, format_option_a_content_for_path};                                    // | || [B.2] EF_U7     ||
    use crate::{AuditTier, BodyTier, ClosingTier};                                                                   // | || [B.2] EF_U8     ||
    let mut eval_rep = CheckReport::default();                                                                       // | || [B.2] EF_REP    ||
    let check_100_col = kind != MetadataFileKind::Adoc;                                                              // | || [B.2] EF_C100   ||
    let mut hygiene_rules = rules.clone();                                                                           // | || [B.2] EF_HR0    ||
    if kind == MetadataFileKind::Json { hygiene_rules.require_5block = false; }                                      // | || [B.2] EF_HR1    ||
    let Some(text) =                                                                                                 // | || [B.2] EF_TX0    ||
        audit_common_hygiene_with_rules(target, raw, check_100_col, &hygiene_rules, &mut eval_rep)                   // | || [B.2] EF_TX1    ||
    else {                                                                                                           // | || [B.2] EF_TX2    ||
        for iss in eval_rep.issues {                                                                                 // | || [B.2] EF_TX3    ||
            report.push_coded_error(target, iss.line, DIAG_CLI_SEAL_PREMINT_REJECT, iss.message);                    // | || [B.2] EF_TX4    ||
        }                                                                                                            // | || [B.2] EF_TX5    ||
        return Err(());                                                                                              // | || [B.2] EF_TX6    ||
    };                                                                                                               // | || [B.2] EF_TXE    ||
    let meta = extract_metadata_with_rules(&text, kind, rules);                                                      // | || [B.2] EF_META   ||
    for (lno, msg) in &meta.vault_geometry_errors {                                                                  // | || [B.2] EF_VG     ||
        eval_rep.push_coded_error(target, Some(*lno), DIAG_CLI_SEAL_PREMINT_REJECT, msg.clone());                    // | || [B.2] EF_VG1    ||
    }                                                                                                                // | || [B.2] EF_VGE    ||
    for (lno, tag) in &meta.empty_tags {                                                                             // | || [B.2] EF_ET     ||
        let msg = format!("Empty metadata tag '@{tag}'");                                                            // | || [B.2] EF_ET0    ||
        eval_rep.push_coded_error(target, Some(*lno), DIAG_CLI_SEAL_PREMINT_REJECT, msg);                            // | || [B.2] EF_ET1    ||
    }                                                                                                                // | || [B.2] EF_ETE    ||
    if !meta.has_block1_banner || !meta.has_block5_banner {                                                          // | || [B.2] EF_BN0    ||
        eval_rep.push_coded_error(                                                                                   // | || [B.2] EF_BN1    ||
            target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                              // | || [B.2] EF_BN2    ||
            "Mint evaluation requires BLOCK 1 and BLOCK 5 banners",                                                  // | || [B.2] EF_BN3    ||
        );                                                                                                           // | || [B.2] EF_BN4    ||
    }                                                                                                                // | || [B.2] EF_BNE    ||
    let norm_eq = |a: &str, b: &str| -> bool {                                                                       // | || [B.2] EF_NEQ    ||
        a.split_whitespace().collect::<Vec<_>>() == b.split_whitespace().collect::<Vec<_>>()                         // | || [B.2] EF_NEQ1   ||
    };                                                                                                               // | || [B.2] EF_NEQE   ||
    for (tag, expected) in [                                                                                         // | || [B.2] EF_TG0    ||
        ("id", file_id), ("scripture_kjv", kjv_ref),                                                                 // | || [B.2] EF_TG1    ||
        ("scripture_web", web_ref), ("principle", principle),                                                        // | || [B.2] EF_TG2    ||
    ] {                                                                                                              // | || [B.2] EF_TG3    ||
        if let Some(found) = meta.tags.get(tag)                                                                      // | || [B.2] EF_TG4A   ||
            && !found.starts_with('<') && !norm_eq(found, expected)                                                  // | || [B.2] EF_TG4B   ||
        {                                                                                                            // | || [B.2] EF_TG4C   ||
            eval_rep.push_coded_error(                                                                               // | || [B.2] EF_TG5    ||
                target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                          // | || [B.2] EF_TG6    ||
                format!("Block 1 @{tag} '{found}' mismatches mint flag '{expected}'"),                               // | || [B.2] EF_TG7    ||
            );                                                                                                       // | || [B.2] EF_TG8    ||
        }                                                                                                            // | || [B.2] EF_TG9    ||
    }                                                                                                                // | || [B.2] EF_TGE    ||
    if let Some(ref f_grp) = meta.group && !f_grp.starts_with('<') && !norm_eq(f_grp, group_tag) {                   // | || [B.2] EF_GP0    ||
        eval_rep.push_coded_error(                                                                                   // | || [B.2] EF_GP1    ||
            target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                              // | || [B.2] EF_GP2    ||
            format!("Block 1 @group '{f_grp}' mismatches mint --group '{group_tag}'"),                               // | || [B.2] EF_GP3    ||
        );                                                                                                           // | || [B.2] EF_GP4    ||
    }                                                                                                                // | || [B.2] EF_GPE    ||
    let o = audit_opening_with_rules(target, &text, kind, rules, &mut eval_rep);                                     // | || [B.2] EF_B2     ||
    let b = audit_body_with_rules(target, &text, kind, rules, &mut eval_rep);                                        // | || [B.2] EF_B3     ||
    let q = audit_audit_with_rules(target, &text, kind, rules, &mut eval_rep);                                       // | || [B.2] EF_B4     ||
    let cl = audit_closing_with_rules(target, &text, kind, rules, &mut eval_rep);                                    // | || [B.2] EF_B5     ||
    if matches!(o.tier, OpeningTier::Misaligned)                                                                     // | || [B.2] EF_M1     ||
        || matches!(b.tier, BodyTier::Misaligned)                                                                    // | || [B.2] EF_M2     ||
        || matches!(q.tier, AuditTier::Misaligned)                                                                   // | || [B.2] EF_M3     ||
        || matches!(cl.tier, ClosingTier::Misaligned)                                                                // | || [B.2] EF_M4     ||
    {                                                                                                                // | || [B.2] EF_M5     ||
        eval_rep.push_coded_error(                                                                                   // | || [B.2] EF_M6     ||
            target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                              // | || [B.2] EF_M7     ||
            "Block 2..5 evaluation reported NULL:ERROR / Misaligned state",                                          // | || [B.2] EF_M8     ||
        );                                                                                                           // | || [B.2] EF_M9     ||
    }                                                                                                                // | || [B.2] EF_ME     ||
    let mut template_summary = String::new();                                                                        // | || [B.2] EF_TS     ||
    match kind {                                                                                                     // | || [B.2] EF_KM     ||
        MetadataFileKind::Rust                                                                                       // | || [B.2] EF_K01    ||
        | MetadataFileKind::C                                                                                        // | || [B.2] EF_K02    ||
        | MetadataFileKind::Go                                                                                       // | || [B.2] EF_K03    ||
        | MetadataFileKind::Toml                                                                                     // | || [B.2] EF_K04    ||
        | MetadataFileKind::Cmake                                                                                    // | || [B.2] EF_K05    ||
        | MetadataFileKind::Makefile                                                                                 // | || [B.2] EF_K06    ||
        | MetadataFileKind::Shell                                                                                    // | || [B.2] EF_K07    ||
        | MetadataFileKind::Slate                                                                                    // | || [B.2] EF_K08    ||
        | MetadataFileKind::Frame                                                                                    // | || [B.2] EF_K09    ||
        | MetadataFileKind::Tablet                                                                                   // | || [B.2] EF_K10    ||
        | MetadataFileKind::Asm                                                                                      // | || [B.2] EF_K10A   ||
        | MetadataFileKind::Ld                                                                                       // | || [B.2] EF_K10B   ||
        | MetadataFileKind::Systemd                                                                                  // | || [B.2] EF_K10C   ||
        | MetadataFileKind::OmniTape => match FmtTemplateSet::load_default() {                                       // | || [B.2] EF_K11    ||
            Ok(tpls) => {                                                                                            // | || [B.2] EF_TP0    ||
                let profile = tpls.profile_for_path_and_text(target, &text);                                         // | || [B.2] EF_TP1    ||
                let res = format_option_a_content_for_path(                                                          // | || [B.2] EF_TP2    ||
                    target, &text, DEFAULT_FMT_TOLERANCE, profile,                                                   // | || [B.2] EF_TP3    ||
                );                                                                                                   // | || [B.2] EF_TP4    ||
                let lines: Vec<&str> = text.lines().collect();                                                       // | || [B.2] EF_LNS    ||
                if matches!(res.alignment.posture, TemplatePosture::UntemplatedRaw) {                                // | || [B.2] EF_RAW0   ||
                    eval_rep.push_coded_error(                                                                       // | || [B.2] EF_RAW1   ||
                        target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                  // | || [B.2] EF_RAW2   ||
                        "Template alignment UntemplatedRaw: frame file before minting",                              // | || [B.2] EF_RAW3   ||
                    );                                                                                               // | || [B.2] EF_RAW4   ||
                }                                                                                                    // | || [B.2] EF_RAWE   ||
                if res.crlf_normalized > 0 {                                                                         // | || [B.2] EF_CR0    ||
                    let crlf = res.crlf_normalized;                                                                  // | || [B.2] EF_CR1    ||
                    eval_rep.push_coded_error(                                                                       // | || [B.2] EF_CR2    ||
                        target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                  // | || [B.2] EF_CR3    ||
                        format!("{crlf} CRLF line ending(s) must be LF before mint"),                                // | || [B.2] EF_CR4    ||
                    );                                                                                               // | || [B.2] EF_CR5    ||
                }                                                                                                    // | || [B.2] EF_CRE    ||
                for d in &res.diffs {                                                                                // | || [B.2] EF_DF0    ||
                    eval_rep.push_coded_error(                                                                       // | || [B.2] EF_DF1    ||
                        target, Some(d.line), DIAG_CLI_SEAL_PREMINT_REJECT,                                          // | || [B.2] EF_DF2    ||
                        format!(                                                                                     // | || [B.2] EF_DF3    ||
                            "Option A spacing drift ({} -> {} cols); run fmt --write first",                         // | || [B.2] EF_DF4    ||
                            d.before.len(), d.after.len(),                                                           // | || [B.2] EF_DF5    ||
                        ),                                                                                           // | || [B.2] EF_DF6    ||
                    );                                                                                               // | || [B.2] EF_DF7    ||
                }                                                                                                    // | || [B.2] EF_DFE    ||
                for diag in &res.diagnostics {                                                                       // | || [B.2] EF_DG0    ||
                    let on_migratable = diag.tier == FmtTier::Tier3Locked                                            // | || [B.2] EF_DG1    ||
                        && lines.get(diag.line.saturating_sub(1)).is_some_and(|l| {                                  // | || [B.2] EF_DG2    ||
                            l.is_ascii()                                                                             // | || [B.2] EF_DG3    ||
                                && (l.contains("@scripture_seal")                                                    // | || [B.2] EF_DG4    ||
                                    || l.contains("@scripture_web_echo")                                             // | || [B.2] EF_DG5    ||
                                    || l.contains("@scripture_third_key"))                                           // | || [B.2] EF_DG6    ||
                        });                                                                                          // | || [B.2] EF_DG7    ||
                    if diag.tier == FmtTier::Tier2ReportOnly                                                         // | || [B.2] EF_DG8    ||
                        || (diag.tier == FmtTier::Tier3Locked && !on_migratable)                                     // | || [B.2] EF_DG9    ||
                    {                                                                                                // | || [B.2] EF_DG10   ||
                        eval_rep.push_coded_error(                                                                   // | || [B.2] EF_DG11   ||
                            target, Some(diag.line), DIAG_CLI_SEAL_PREMINT_REJECT,                                   // | || [B.2] EF_DG12   ||
                            format!("{}: {}", diag.tier, diag.message),                                              // | || [B.2] EF_DG13   ||
                        );                                                                                           // | || [B.2] EF_DG14   ||
                    }                                                                                                // | || [B.2] EF_DG15   ||
                }                                                                                                    // | || [B.2] EF_DGE    ||
                template_summary = format!(                                                                          // | || [B.2] EF_SM0    ||
                    "posture={} align={}% geom={}%",                                                                 // | || [B.2] EF_SM1    ||
                    res.alignment.posture.as_str(),                                                                  // | || [B.2] EF_SM2    ||
                    res.alignment.alignment_pct,                                                                     // | || [B.2] EF_SM3    ||
                    res.alignment.geometry_pct,                                                                      // | || [B.2] EF_SM4    ||
                );                                                                                                   // | || [B.2] EF_SME    ||
            }                                                                                                        // | || [B.2] EF_TPE    ||
            Err(e) => eval_rep.push_coded_error(                                                                     // | || [B.2] EF_TE0    ||
                target, None, DIAG_CLI_SEAL_PREMINT_REJECT, format!("Template load error: {e}"),                     // | || [B.2] EF_TE1    ||
            ),                                                                                                       // | || [B.2] EF_TEE    ||
        },                                                                                                           // | || [B.2] EF_K11E   ||
        MetadataFileKind::Adoc => {                                                                                  // | || [B.2] EF_AD0    ||
            let eff_max = crate::core::effective_adoc_max_line_cols(&text, rules);                                   // | || [B.2] EF_AD1    ||
            let mut in_cmt = false;                                                                                  // | || [B.2] EF_AD2    ||
            let mut in_lst = false;                                                                                  // | || [B.2] EF_AD3    ||
            for (idx, line) in text.lines().enumerate() {                                                            // | || [B.2] EF_ADLP   ||
                let tr = line.trim();                                                                                // | || [B.2] EF_AD4    ||
                if tr == "////" && !in_lst { in_cmt = !in_cmt; continue; }                                           // | || [B.2] EF_AD5    ||
                if tr == "----" && !in_cmt { in_lst = !in_lst; continue; }                                           // | || [B.2] EF_AD6    ||
                let ok_framed = is_sovereign_vault_line(line, rules.vault_cols)                                      // | || [B.2] EF_AD7    ||
                    || is_open_border_beam(line, rules.adoc_ceiling_cols);                                           // | || [B.2] EF_AD8    ||
                if !in_lst && !ok_framed && line.len() > eff_max {                                                   // | || [B.2] EF_AD9    ||
                    eval_rep.push_coded_error(                                                                       // | || [B.2] EF_AD10   ||
                        target, Some(idx + 1), DIAG_CLI_SEAL_PREMINT_REJECT,                                         // | || [B.2] EF_AD11   ||
                        format!("AsciiDoc line {} > {eff_max} cols", line.len()),                                    // | || [B.2] EF_AD12   ||
                    );                                                                                               // | || [B.2] EF_AD13   ||
                }                                                                                                    // | || [B.2] EF_AD14   ||
            }                                                                                                        // | || [B.2] EF_ADLPE  ||
            if in_cmt || in_lst {                                                                                    // | || [B.2] EF_ADU0   ||
                eval_rep.push_coded_error(                                                                           // | || [B.2] EF_ADU1   ||
                    target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                                      // | || [B.2] EF_ADU2   ||
                    "Unclosed AsciiDoc //// or ---- delimiter",                                                      // | || [B.2] EF_ADU3   ||
                );                                                                                                   // | || [B.2] EF_ADU4   ||
            }                                                                                                        // | || [B.2] EF_ADUE   ||
            template_summary = format!(                                                                              // | || [B.2] EF_ADS0   ||
                "adoc open={} body={} audit={} closing={}",                                                          // | || [B.2] EF_ADS1   ||
                o.tier.as_token(), b.tier.as_token(), q.tier.as_token(), cl.tier.as_token(),                         // | || [B.2] EF_ADS2   ||
            );                                                                                                       // | || [B.2] EF_ADSE   ||
        }                                                                                                            // | || [B.2] EF_ADE    ||
        MetadataFileKind::Md                                                                                         // | || [B.2] EF_OT0    ||
        | MetadataFileKind::Json                                                                                     // | || [B.2] EF_OT1    ||
        | MetadataFileKind::Jsonc                                                                                    // | || [B.2] EF_OT2    ||
        | MetadataFileKind::Yaml                                                                                     // | || [B.2] EF_OT2B   ||
        | MetadataFileKind::Modelfile                                                                                // | || [B.2] EF_OT2C   ||
        | MetadataFileKind::Generic => {                                                                             // | || [B.2] EF_OT3    ||
            template_summary = format!(                                                                              // | || [B.2] EF_OT4    ||
                "blocks open={} body={} audit={} closing={}",                                                        // | || [B.2] EF_OT5    ||
                o.tier.as_token(), b.tier.as_token(), q.tier.as_token(), cl.tier.as_token(),                         // | || [B.2] EF_OT6    ||
            );                                                                                                       // | || [B.2] EF_OT7    ||
        }                                                                                                            // | || [B.2] EF_OTE    ||
    }                                                                                                                // | || [B.2] EF_KME    ||
    if eval_rep.error_count() > 0 {                                                                                  // | || [B.2] EF_ER0    ||
        for iss in eval_rep.issues {                                                                                 // | || [B.2] EF_ER1    ||
            let code = iss.diag_code.unwrap_or(DIAG_CLI_SEAL_PREMINT_REJECT);                                        // | || [B.2] EF_ER2    ||
            report.push_coded_error(target, iss.line, code, iss.message);                                            // | || [B.2] EF_ER3    ||
        }                                                                                                            // | || [B.2] EF_ER4    ||
        return Err(());                                                                                              // | || [B.2] EF_ER5    ||
    }                                                                                                                // | || [B.2] EF_ERE    ||
    Ok(template_summary)                                                                                           // ==| || [B.2] EF_RET    ||
}                                                                                                                    // | || [B.2] FN_EFE    ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] LT_ALW    ||
fn load_mint_witness_triad<'a>(                                                                                      // | || [B.2] FN_LT0    ||
    sc_root: &Path, kjv_ref: &str, web_ref: &str, file_id: &str, group_tag: &str, principle: &str,                   // | || [B.2] FN_LT1    ||
    seal_mode: crate::scripture::SealMode, ledger: Option<&crate::scripture::ScriptureLedger>,                       // | || [B.2] FN_LT2    ||
    explicit_third: Option<&str>, report: &mut CheckReport,                                                          // | || [B.2] FN_LT3    ||
) -> Option<MintWitnessTriad<'a>> {                                                                                  // | || [B.2] FN_LT4    ||
    use crate::scripture::{                                                                                          // | || [B.2] LT_U0     ||
        derive_third_key_for_ledger, load_third_key_text, load_witness_from_store,                                   // | || [B.2] LT_U1     ||
        validate_distinct_witness_refs,                                                                              // | || [B.2] LT_U2     ||
    };                                                                                                               // | || [B.2] LT_UE     ||
    if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {                                               // | || [B.2] LT_DV0    ||
        report.push_coded_error(Path::new("scripture"), None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, e);                     // | || [B.2] LT_DV1    ||
        return None;                                                                                                 // | || [B.2] LT_DV2    ||
    }                                                                                                                // | || [B.2] LT_DVE    ||
    let kjv = match load_witness_from_store(sc_root, "KJV", kjv_ref) {                                               // | || [B.2] LT_K0     ||
        Ok(w) => w,                                                                                                  // | || [B.2] LT_K1     ||
        Err(e) => {                                                                                                  // | || [B.2] LT_K2     ||
            report.push_coded_error(                                                                                 // | || [B.2] LT_K3A    ||
                Path::new("scripture/KJV"), None, DIAG_CLI_SEAL_MISSING_STORE, e,                                    // | || [B.2] LT_K3B    ||
            );                                                                                                       // | || [B.2] LT_K3C    ||
            return None;                                                                                             // | || [B.2] LT_K4     ||
        }                                                                                                            // | || [B.2] LT_K5     ||
    };                                                                                                               // | || [B.2] LT_KE     ||
    let web = match load_witness_from_store(sc_root, "WEB", web_ref) {                                               // | || [B.2] LT_W0     ||
        Ok(w) => w,                                                                                                  // | || [B.2] LT_W1     ||
        Err(e) => {                                                                                                  // | || [B.2] LT_W2     ||
            report.push_coded_error(                                                                                 // | || [B.2] LT_W3A    ||
                Path::new("scripture/WEB"), None, DIAG_CLI_SEAL_MISSING_STORE, e,                                    // | || [B.2] LT_W3B    ||
            );                                                                                                       // | || [B.2] LT_W3C    ||
            return None;                                                                                             // | || [B.2] LT_W4     ||
        }                                                                                                            // | || [B.2] LT_W5     ||
    };                                                                                                               // | || [B.2] LT_WE     ||
    let third = match derive_third_key_for_ledger(                                                                   // | || [B.2] LT_T0     ||
        sc_root, &kjv, &web, file_id, group_tag, principle, seal_mode, ledger, explicit_third,                       // | || [B.2] LT_T1     ||
    ) {                                                                                                              // | || [B.2] LT_T2     ||
        Ok(t) => t,                                                                                                  // | || [B.2] LT_T3     ||
        Err(e) => {                                                                                                  // | || [B.2] LT_T4     ||
            report.push_coded_error(Path::new("scripture"), None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, e);                 // | || [B.2] LT_T5     ||
            return None;                                                                                             // | || [B.2] LT_T6     ||
        }                                                                                                            // | || [B.2] LT_T7     ||
    };                                                                                                               // | || [B.2] LT_TE     ||
    let third_text = match load_third_key_text(sc_root, &third) {                                                    // | || [B.2] LT_X0     ||
        Ok(t) => t,                                                                                                  // | || [B.2] LT_X1     ||
        Err(e) => {                                                                                                  // | || [B.2] LT_X2     ||
            report.push_coded_error(Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE, e);                   // | || [B.2] LT_X3     ||
            return None;                                                                                             // | || [B.2] LT_X4     ||
        }                                                                                                            // | || [B.2] LT_X5     ||
    };                                                                                                               // | || [B.2] LT_XE     ||
    Some(MintWitnessTriad { kjv, web, third, third_text, _marker: std::marker::PhantomData })                      // ==| || [B.2] LT_RET    ||
}                                                                                                                    // | || [B.2] FN_LTE    ||
/**
 * Executes `omnicheck seal` study, mint, remint, or cryptographic verification workflow cleanly.
 *
 * # Arguments
 * - `scmd`: Parsed [`SealCmd`] action payload (`Study`, `Mint`, `Remint`, or `Verify`).
 * - `rules`: Active [`RuleSet`] governing pre-mint and `--verify` evaluations.
 * - `opts`: Active [`GlobalOpts`] controlling output verbosity and format.
 * - `report`: Mutable [`CheckReport`] recording items checked, traces, and DAR errors.
 * - `out`: Mutable [`Write`] sink receiving human-readable study/mint/verify output.
 *
 * # Returns
 * `()` (verdicts and errors accumulate cleanly in `report`).
 *
 * # Panics & Invariants
 * Never panics; degrades cleanly in Mode B without exposing sovereign local cipher secrets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0401]` store missing | `[E-CLI-0402]` pre-mint fail | `[E-CLI-0403]` ledger/token.
 */                                                                                                                  // | || [B.2] DOC_EXC   ||
pub(crate) fn execute_seal_command(                                                                                  // | || [B.2] FN_EXC0   ||
    scmd: &SealCmd, rules: &RuleSet, opts: &GlobalOpts,                                                              // | || [B.2] FN_EXC1   ||
    report: &mut CheckReport, out: &mut impl Write,                                                                  // | || [B.2] FN_EXC2   ||
) {                                                                                                                  // | || [B.2] FN_EXC3   ||
    use crate::auditors::metadata::{                                                                                 // | || [B.2] EX_U1A    ||
        MetadataFileKind, audit_metadata_with_rules, extract_metadata_with_rules,                                    // | || [B.2] EX_U1B    ||
    };                                                                                                               // | || [B.2] EX_U1E    ||
    use crate::auditors::opening::audit_opening_with_rules;                                                          // | || [B.2] EX_U2     ||
    use crate::scripture::{                                                                                          // | || [B.2] EX_U3A    ||
        SEAL_MATURITY, ScriptureLedger, SealMode, SealVersion, StudyOptions,                                         // | || [B.2] EX_U3B    ||
        compute_file_shape_digest, detect_seal_version, discover_default_ledger_path,                                // | || [B.2] EX_U3C    ||
        discover_scripture_root, extract_declared_third_ref, ground_concept_in_scripture,                            // | || [B.2] EX_U3D    ||
        load_ledger_cached, study_scripture_with_options, validate_distinct_witness_refs,                            // | || [B.2] EX_U3E    ||
    };                                                                                                               // | || [B.2] EX_U3Z    ||
    let resolve_ledger_path = |explicit: Option<&PathBuf>| -> PathBuf {                                              // | || [B.2] EX_RLP0   ||
        if let Some(p) = explicit { return p.clone(); }                                                              // | || [B.2] EX_RLP1   ||
        if let Some(found) = discover_default_ledger_path() { return found; }                                        // | || [B.2] EX_RLP2   ||
        if let Some(rdir) = discover_default_rules_dir() && let Some(vr) = rdir.parent() {                           // | || [B.2] EX_RLP3   ||
            return vr.join("ledger").join("scripture_hash_ledger.toml");                                             // | || [B.2] EX_RLP4   ||
        }                                                                                                            // | || [B.2] EX_RLP5   ||
        PathBuf::from("validator/ledger/scripture_hash_ledger.toml")                                                 // | || [B.2] EX_RLP6   ||
    };                                                                                                               // | || [B.2] EX_RLPE   ||
    match scmd {                                                                                                     // | || [B.2] EX_M      ||
        SealCmd::Study {                                                                                             // | || [B.2] EX_ST0    ||
            query, limit, ledger_path, unclaimed_only, for_kjv, for_web, with_kjv,                                   // | || [B.2] EX_ST1    ||
            ground, book_filter, testament_filter, cube_filter, content_seed, group_affinity,                        // | || [B.2] EX_ST2    ||
        } => {                                                                                                       // | || [B.2] EX_ST3    ||
            report.items_checked += 1;                                                                               // | || [B.2] ST_INC    ||
            let Some(sc_root) = discover_scripture_root() else {                                                     // | || [B.2] ST_RT0    ||
                report.push_coded_error(                                                                             // | || [B.2] ST_RT1    ||
                    Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE,                                       // | || [B.2] ST_RT2    ||
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found",                                 // | || [B.2] ST_RT3    ||
                );                                                                                                   // | || [B.2] ST_RT4    ||
                return;                                                                                              // | || [B.2] ST_RT5    ||
            };                                                                                                       // | || [B.2] ST_RTE    ||
            let lp = resolve_ledger_path(ledger_path.as_ref());                                                      // | || [B.2] ST_LP     ||
            let ledger = load_ledger_cached(&lp).ok();                                                               // | || [B.2] ST_LD0    ||
            let ledger_ref = ledger.as_deref();                                                                      // | || [B.2] ST_LD1    ||
            let study_opts = StudyOptions {                                                                          // | || [B.2] ST_OP0    ||
                limit: *limit, unclaimed_only: *unclaimed_only, for_kjv: *for_kjv,                                   // | || [B.2] ST_OP1    ||
                for_web: *for_web, with_kjv: with_kjv.clone(), book_filter: book_filter.clone(),                     // | || [B.2] ST_OP2    ||
                testament_filter: testament_filter.clone(), cube_filter: *cube_filter,                               // | || [B.2] ST_OP3    ||
                content_seed: content_seed.clone(), group_affinity: group_affinity.clone(),                          // | || [B.2] ST_OP4    ||
            };                                                                                                       // | || [B.2] ST_OPE    ||
            if *ground {                                                                                             // | || [B.2] ST_GR0    ||
                match ground_concept_in_scripture(&sc_root, query, &study_opts, ledger_ref) {                        // | || [B.2] ST_GR1    ||
                    Ok(counsel) => {                                                                                 // | || [B.2] ST_GR2    ||
                        if opts.format == OutputFormat::Text && !opts.quiet {                                        // | || [B.2] ST_GT0    ||
                            let _ = writeln!(                                                                        // | || [B.2] ST_GT1    ||
                                out,                                                                                 // | || [B.2] ST_GT2    ||
                                "SCRIPTURE GROUNDING COUNSEL [posture={} books={} hits={}]",                         // | || [B.2] ST_GT3    ||
                                counsel.posture.as_token(), counsel.distinct_books,                                  // | || [B.2] ST_GT4    ||
                                counsel.hits.len(),                                                                  // | || [B.2] ST_GT5    ||
                            );                                                                                       // | || [B.2] ST_GT6    ||
                            let _ = writeln!(out, "  query     : {}", counsel.query);                                // | || [B.2] ST_GT7    ||
                            if !counsel.bridge_terms.is_empty() {                                                    // | || [B.2] ST_GT8    ||
                                let s = counsel.bridge_terms.join(", ");                                             // | || [B.2] ST_GT8B   ||
                                let _ = writeln!(out, "  seed_map  : {s}");                                          // | || [B.2] ST_GT9    ||
                            }                                                                                        // | || [B.2] ST_GT10   ||
                            if !counsel.pmi_terms.is_empty() {                                                       // | || [B.2] ST_GT11   ||
                                let s = counsel.pmi_terms.join(", ");                                                // | || [B.2] ST_GT11B  ||
                                let _ = writeln!(out, "  pmi_terms : {s}");                                          // | || [B.2] ST_GT12   ||
                            }                                                                                        // | || [B.2] ST_GT13   ||
                            if !counsel.learned_terms.is_empty() {                                                   // | || [B.2] ST_GT14   ||
                                let s = counsel.learned_terms.join(", ");                                            // | || [B.2] ST_GT14B  ||
                                let _ = writeln!(out, "  learned   : {s}");                                          // | || [B.2] ST_GT15   ||
                            }                                                                                        // | || [B.2] ST_GT16   ||
                            let _ = writeln!(out, "  counsel   : {}", counsel.guidance);                             // | || [B.2] ST_GT17   ||
                            if let Some(ref k) = counsel.recommended_kjv {                                           // | || [B.2] ST_GT18   ||
                                let _ = writeln!(                                                                    // | || [B.2] ST_GT19   ||
                                    out, "  anchor 0  : {} [{}] | \"{}\"",                                           // | || [B.2] ST_GT20   ||
                                    k.reference, k.role.display_tag(), k.kjv_text,                                   // | || [B.2] ST_GT21   ||
                                );                                                                                   // | || [B.2] ST_GT22   ||
                            }                                                                                        // | || [B.2] ST_GT23   ||
                            if let Some(ref w) = counsel.recommended_web {                                           // | || [B.2] ST_GT24   ||
                                let _ = writeln!(                                                                    // | || [B.2] ST_GT25   ||
                                    out, "  light +1  : {} [{}] | \"{}\"",                                           // | || [B.2] ST_GT26   ||
                                    w.reference, w.role.display_tag(), w.web_text,                                   // | || [B.2] ST_GT27   ||
                                );                                                                                   // | || [B.2] ST_GT28   ||
                            }                                                                                        // | || [B.2] ST_GT29   ||
                            for h in &counsel.hits {                                                                 // | || [B.2] ST_GH0    ||
                                let _ = writeln!(                                                                    // | || [B.2] ST_GH1    ||
                                    out, "  [{}] {} | {} [A{}.P{}] (score={} ord={} {})",                            // | || [B.2] ST_GH2    ||
                                    h.role.display_tag(), h.reference, h.coord, h.anchor,                            // | || [B.2] ST_GH3    ||
                                    h.cube_pos, h.score, h.ordinal, h.testament,                                     // | || [B.2] ST_GH4    ||
                                );                                                                                   // | || [B.2] ST_GH5    ||
                                let _ = writeln!(out, "    KJV: {}", h.kjv_text);                                    // | || [B.2] ST_GH6    ||
                                let _ = writeln!(out, "    WEB: {}", h.web_text);                                    // | || [B.2] ST_GH7    ||
                            }                                                                                        // | || [B.2] ST_GHE    ||
                        }                                                                                            // | || [B.2] ST_GTE    ||
                        report.push_trace(                                                                           // | || [B.2] ST_GTR0   ||
                            "study-ground", &sc_root,                                                                // | || [B.2] ST_GTR1   ||
                            format!(                                                                                 // | || [B.2] ST_GTR2   ||
                                "posture={} hits={} for '{query}'",                                                  // | || [B.2] ST_GTR3   ||
                                counsel.posture.as_token(), counsel.hits.len(),                                      // | || [B.2] ST_GTR4   ||
                            ),                                                                                       // | || [B.2] ST_GTR5   ||
                        );                                                                                           // | || [B.2] ST_GTRE   ||
                    }                                                                                                // | || [B.2] ST_GR2E   ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] ST_GE0    ||
                        Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE, e,                                // | || [B.2] ST_GE1    ||
                    ),                                                                                               // | || [B.2] ST_GEE    ||
                }                                                                                                    // | || [B.2] ST_GR1E   ||
            } else {                                                                                                 // | || [B.2] ST_NG0    ||
                match study_scripture_with_options(&sc_root, query, &study_opts, ledger_ref) {                       // | || [B.2] ST_NG1    ||
                    Ok(hits) => {                                                                                    // | || [B.2] ST_NG2    ||
                        if opts.format == OutputFormat::Text && !opts.quiet {                                        // | || [B.2] ST_NT0    ||
                            let n = hits.len();                                                                      // | || [B.2] ST_NT0B   ||
                            let _ = writeln!(out, "SCRIPTURE STUDY [query='{query}' hits={n}]");                     // | || [B.2] ST_NT1    ||
                            for h in &hits {                                                                         // | || [B.2] ST_NH0    ||
                                let _ = writeln!(                                                                    // | || [B.2] ST_NH1    ||
                                    out, "  [{}] {} | {} [A{}.P{}] (score={} ord={} {})",                            // | || [B.2] ST_NH2    ||
                                    h.role.display_tag(), h.reference, h.coord, h.anchor,                            // | || [B.2] ST_NH3    ||
                                    h.cube_pos, h.score, h.ordinal, h.testament,                                     // | || [B.2] ST_NH4    ||
                                );                                                                                   // | || [B.2] ST_NH5    ||
                                let _ = writeln!(out, "    KJV: {}", h.kjv_text);                                    // | || [B.2] ST_NH6    ||
                                let _ = writeln!(out, "    WEB: {}", h.web_text);                                    // | || [B.2] ST_NH7    ||
                                let _ = writeln!(                                                                    // | || [B.2] ST_NH8    ||
                                    out, "    KJV_TXT: {} | WEB_TXT: {}",                                            // | || [B.2] ST_NH9    ||
                                    h.kjv_txt_path.display(), h.web_txt_path.display(),                              // | || [B.2] ST_NH10   ||
                                );                                                                                   // | || [B.2] ST_NH11   ||
                            }                                                                                        // | || [B.2] ST_NHE    ||
                        }                                                                                            // | || [B.2] ST_NTE    ||
                        let tr = format!("{} hit(s) for '{query}'", hits.len());                                     // | || [B.2] ST_NTR0   ||
                        report.push_trace("study", &sc_root, tr);                                                    // | || [B.2] ST_NTR    ||
                    }                                                                                                // | || [B.2] ST_NG2E   ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] ST_NE0    ||
                        Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE, e,                                // | || [B.2] ST_NE1    ||
                    ),                                                                                               // | || [B.2] ST_NEE    ||
                }                                                                                                    // | || [B.2] ST_NG1E   ||
            }                                                                                                        // | || [B.2] ST_GRE    ||
        }                                                                                                            // | || [B.2] EX_STE    ||
        SealCmd::Mint {                                                                                              // | || [B.2] EX_MN0    ||
            file_id, file_path, group_tag, kjv_ref, web_ref, principle,                                              // | || [B.2] EX_MN1    ||
            seal_mode, explicit_third, bootstrap, ledger_path,                                                       // | || [B.2] EX_MN2    ||
        } => {                                                                                                       // | || [B.2] EX_MN3    ||
            report.items_checked += 1;                                                                               // | || [B.2] MN_INC    ||
            if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {                                       // | || [B.2] MN_DV0    ||
                report.push_coded_error(                                                                             // | || [B.2] MN_DV1A   ||
                    Path::new("scripture"), None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, e,                                  // | || [B.2] MN_DV1B   ||
                );                                                                                                   // | || [B.2] MN_DV1C   ||
                return;                                                                                              // | || [B.2] MN_DV2    ||
            }                                                                                                        // | || [B.2] MN_DVE    ||
            let Some(sc_root) = discover_scripture_root() else {                                                     // | || [B.2] MN_RT0    ||
                report.push_coded_error(                                                                             // | || [B.2] MN_RT1    ||
                    Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE,                                       // | || [B.2] MN_RT2    ||
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found for minting",                     // | || [B.2] MN_RT3    ||
                );                                                                                                   // | || [B.2] MN_RT4    ||
                return;                                                                                              // | || [B.2] MN_RT5    ||
            };                                                                                                       // | || [B.2] MN_RTE    ||
            let lp = resolve_ledger_path(ledger_path.as_ref());                                                      // | || [B.2] MN_LP     ||
            let kind = MetadataFileKind::from_path(Path::new(file_path));                                            // | || [B.2] MN_KD     ||
            let (shape_digest, t4_mint, eval_note) = if *bootstrap {                                                 // | || [B.2] MN_BS0    ||
                (                                                                                                    // | || [B.2] MN_BS1    ||
                    compute_file_shape_digest(kind.shape_tag(), None), "0:AWAIT",                                    // | || [B.2] MN_BS2    ||
                    "bootstrap (0:AWAIT pre-file)".to_string(),                                                      // | || [B.2] MN_BS3    ||
                )                                                                                                    // | || [B.2] MN_BS4    ||
            } else {                                                                                                 // | || [B.2] MN_LV0    ||
                let Some(target) = resolve_mint_target_path(file_path, &lp) else {                                   // | || [B.2] MN_LV1    ||
                    report.push_coded_error(                                                                         // | || [B.2] MN_LV2    ||
                        Path::new(file_path), None, DIAG_CLI_SEAL_PREMINT_REJECT,                                    // | || [B.2] MN_LV3    ||
                        format!(                                                                                     // | || [B.2] MN_LV4    ||
                            "Target '{file_path}' missing on disk (pass --bootstrap)",                               // | || [B.2] MN_LV5    ||
                        ),                                                                                           // | || [B.2] MN_LV6    ||
                    );                                                                                               // | || [B.2] MN_LV7    ||
                    return;                                                                                          // | || [B.2] MN_LV8    ||
                };                                                                                                   // | || [B.2] MN_LV9    ||
                let raw = match fs::read(&target) {                                                                  // | || [B.2] MN_RD0    ||
                    Ok(b) => b,                                                                                      // | || [B.2] MN_RD1    ||
                    Err(e) => {                                                                                      // | || [B.2] MN_RD2    ||
                        report.push_coded_error(                                                                     // | || [B.2] MN_RD3    ||
                            &target, None, DIAG_CLI_SEAL_PREMINT_REJECT,                                             // | || [B.2] MN_RD4    ||
                            format!("Failed to read target: {e}"),                                                   // | || [B.2] MN_RD5    ||
                        );                                                                                           // | || [B.2] MN_RD6    ||
                        return;                                                                                      // | || [B.2] MN_RD7    ||
                    }                                                                                                // | || [B.2] MN_RD8    ||
                };                                                                                                   // | || [B.2] MN_RDE    ||
                let Ok(summary) = evaluate_file_before_mint(                                                         // | || [B.2] MN_EV0    ||
                    &target, kind, &raw, file_id, group_tag,                                                         // | || [B.2] MN_EV1A   ||
                    kjv_ref, web_ref, principle, rules, report,                                                      // | || [B.2] MN_EV1B   ||
                ) else { return; };                                                                                  // | || [B.2] MN_EV2    ||
                let text = String::from_utf8_lossy(&raw);                                                            // | || [B.2] MN_TX     ||
                (                                                                                                    // | || [B.2] MN_OK0    ||
                    compute_file_shape_digest(kind.shape_tag(), Some(&text)), "+1:PROCEED",                          // | || [B.2] MN_OK1    ||
                    format!("ALIGNED (+1:PROCEED | {summary})"),                                                     // | || [B.2] MN_OK2    ||
                )                                                                                                    // | || [B.2] MN_OK3    ||
            };                                                                                                       // | || [B.2] MN_BSE    ||
            let mut ledger = if lp.is_file() {                                                                       // | || [B.2] MN_LD0    ||
                match fs::read(&lp).and_then(|b| {                                                                   // | || [B.2] MN_LD1    ||
                    ScriptureLedger::from_toml_bytes(&b).map_err(std::io::Error::other)                              // | || [B.2] MN_LD2    ||
                }) {                                                                                                 // | || [B.2] MN_LD3    ||
                    Ok(l) => l,                                                                                      // | || [B.2] MN_LD4    ||
                    Err(e) => {                                                                                      // | || [B.2] MN_LD5    ||
                        let msg = format!("Failed to load ledger: {e}");                                             // | || [B.2] MN_LD6A   ||
                        report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                      // | || [B.2] MN_LD6B   ||
                        return;                                                                                      // | || [B.2] MN_LD9    ||
                    }                                                                                                // | || [B.2] MN_LD10   ||
                }                                                                                                    // | || [B.2] MN_LD11   ||
            } else { ScriptureLedger::empty() };                                                                     // | || [B.2] MN_LDE    ||
            let Some(triad) = load_mint_witness_triad(                                                               // | || [B.2] MN_TR0    ||
                &sc_root, kjv_ref, web_ref, file_id, group_tag, principle, *seal_mode,                               // | || [B.2] MN_TR1    ||
                Some(&ledger), explicit_third.as_deref(), report,                                                    // | || [B.2] MN_TR2    ||
            ) else { return; };                                                                                      // | || [B.2] MN_TRE    ||
            let (kjv, web) = (triad.kjv, triad.web);                                                                 // | || [B.2] MN_UNP1   ||
            let (third, third_text) = (triad.third, triad.third_text);                                               // | || [B.2] MN_UNP2   ||
            let entry = match ledger.mint_or_update_v2(                                                              // | || [B.2] MN_M0     ||
                file_id, file_path, group_tag, &kjv, &web, &third, &third_text,                                      // | || [B.2] MN_M1     ||
                principle, &shape_digest, t4_mint,                                                                   // | || [B.2] MN_M2     ||
            ) {                                                                                                      // | || [B.2] MN_M3     ||
                Ok(e) => e,                                                                                          // | || [B.2] MN_M4     ||
                Err(e) => {                                                                                          // | || [B.2] MN_M5     ||
                    report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, e);                            // | || [B.2] MN_M6     ||
                    return;                                                                                          // | || [B.2] MN_M7     ||
                }                                                                                                    // | || [B.2] MN_M8     ||
            };                                                                                                       // | || [B.2] MN_ME     ||
            if let Some(parent) = lp.parent() && let Err(e) = fs::create_dir_all(parent) {                           // | || [B.2] MN_CD0    ||
                let msg = format!("Failed to create ledger dir: {e}");                                               // | || [B.2] MN_CD1A   ||
                report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                              // | || [B.2] MN_CD1B   ||
                return;                                                                                              // | || [B.2] MN_CD4    ||
            }                                                                                                        // | || [B.2] MN_CDE    ||
            if let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {                                     // | || [B.2] MN_WR0    ||
                let msg = format!("Failed to write ledger: {e}");                                                    // | || [B.2] MN_WR1A   ||
                report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                              // | || [B.2] MN_WR1B   ||
                return;                                                                                              // | || [B.2] MN_WR4    ||
            }                                                                                                        // | || [B.2] MN_WRE    ||
            if opts.format == OutputFormat::Text && !opts.quiet {                                                    // | || [B.2] MN_PR0    ||
                let (sm, pl) = (seal_mode.as_str(), seal_mode.plane());                                              // | || [B.2] MN_PR0B   ||
                let _ = writeln!(                                                                                    // | || [B.2] MN_PR1    ||
                    out, "SEAL MINTED [seq={} group={} mode={SEAL_MATURITY} triad={sm}:{pl}]",                       // | || [B.2] MN_PR2    ||
                    entry.seq, entry.group_tag,                                                                      // | || [B.2] MN_PR3    ||
                );                                                                                                   // | || [B.2] MN_PR4    ||
                let _ = writeln!(out, "  file_id   : {}", entry.file_id);                                            // | || [B.2] MN_PR5    ||
                let _ = writeln!(out, "  eval      : {eval_note}");                                                  // | || [B.2] MN_PR6    ||
                let _ = writeln!(                                                                                    // | || [B.2] MN_PR7A   ||
                    out, "  kjv (0)   : {} | {} | \"{}\"",                                                           // | || [B.2] MN_PR7B   ||
                    entry.kjv_ref, entry.kjv_coord, kjv.text,                                                        // | || [B.2] MN_PR7C   ||
                );                                                                                                   // | || [B.2] MN_PR7D   ||
                let _ = writeln!(                                                                                    // | || [B.2] MN_PR8A   ||
                    out, "  web (+1)  : {} | {} | \"{}\"",                                                           // | || [B.2] MN_PR8B   ||
                    entry.web_ref, entry.web_coord, web.text,                                                        // | || [B.2] MN_PR8C   ||
                );                                                                                                   // | || [B.2] MN_PR8D   ||
                if let Some(ref sig) = third.prelock_signal {                                                        // | || [B.2] MN_PR9    ||
                    let _ = writeln!(                                                                                // | || [B.2] MN_PR10   ||
                        out, "  prelock   : SENTINEL 0x{:02X} ({}) -> {} [{} | {}]",                                 // | || [B.2] MN_PR11   ||
                        sig.trite, sig.symbol, sig.t4_state, sig.reference, sig.meaning,                             // | || [B.2] MN_PR12   ||
                    );                                                                                               // | || [B.2] MN_PR13   ||
                }                                                                                                    // | || [B.2] MN_PR14   ||
                let var_tag = match third.variant_sentinel {                                                         // | || [B.2] MN_VT0    ||
                    Some(v) => format!(" [VARIANT_SENTINEL 0x{v:02X}]"),                                             // | || [B.2] MN_VT1    ||
                    None => String::new(),                                                                           // | || [B.2] MN_VT2    ||
                };                                                                                                   // | || [B.2] MN_VTE    ||
                let _ = writeln!(                                                                                    // | || [B.2] MN_PR15   ||
                    out, "  third ({}): {} | {}{var_tag}",                                                           // | || [B.2] MN_PR16A  ||
                    third.plane, third.reference, third.coord.label,                                                 // | || [B.2] MN_PR16B  ||
                );                                                                                                   // | || [B.2] MN_PR17   ||
                let _ = writeln!(out, "  third_txt : \"{third_text}\"");                                             // | || [B.2] MN_PR18   ||
                let _ = writeln!(out, "  shape_sha : {}", entry.shape_digest);                                       // | || [B.2] MN_PR19   ||
                let _ = writeln!(out, "  seal      : {}", entry.seal);                                               // | || [B.2] MN_PR20   ||
                let _ = writeln!(out, "  chain_head: {}", ledger.chain_head);                                        // | || [B.2] MN_PR21   ||
                let _ = writeln!(out, "  ledger    : {}", lp.display());                                             // | || [B.2] MN_PR22   ||
            }                                                                                                        // | || [B.2] MN_PRE    ||
            report.push_trace("mint", &lp, format!("seq={} id={file_id}", entry.seq));                               // | || [B.2] MN_TRC    ||
        }                                                                                                            // | || [B.2] EX_MNE    ||
        SealCmd::Remint { paths, ledger_path } => {                                                                  // | || [B.2] EX_RM0    ||
            let Some(sc_root) = discover_scripture_root() else {                                                     // | || [B.2] RM_RT0    ||
                report.push_coded_error(                                                                             // | || [B.2] RM_RT1    ||
                    Path::new("scripture"), None, DIAG_CLI_SEAL_MISSING_STORE,                                       // | || [B.2] RM_RT2    ||
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found for reminting",                   // | || [B.2] RM_RT3    ||
                );                                                                                                   // | || [B.2] RM_RT4    ||
                return;                                                                                              // | || [B.2] RM_RT5    ||
            };                                                                                                       // | || [B.2] RM_RTE    ||
            let lp = resolve_ledger_path(ledger_path.as_ref());                                                      // | || [B.2] RM_LP     ||
            let mut ledger = match fs::read(&lp).and_then(|b| {                                                      // | || [B.2] RM_LD0    ||
                ScriptureLedger::from_toml_bytes(&b).map_err(std::io::Error::other)                                  // | || [B.2] RM_LD1    ||
            }) {                                                                                                     // | || [B.2] RM_LD2    ||
                Ok(l) => l,                                                                                          // | || [B.2] RM_LD3    ||
                Err(e) => {                                                                                          // | || [B.2] RM_LD4    ||
                    let msg = format!("Failed to load ledger: {e}");                                                 // | || [B.2] RM_LD5A   ||
                    report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                          // | || [B.2] RM_LD5B   ||
                    return;                                                                                          // | || [B.2] RM_LD8    ||
                }                                                                                                    // | || [B.2] RM_LD9    ||
            };                                                                                                       // | || [B.2] RM_LDE    ||
            let canon_lp = fs::canonicalize(&lp).ok();                                                               // | || [B.2] RM_CLP    ||
            let mut ledger_dirty = false;                                                                            // | || [B.2] RM_DRT    ||
            let resolved = expand_path_bundles(paths, BundleKind::SealRemint, report);                               // | || [B.2] RM_EXP    ||
            for p in &resolved {                                                                                     // | || [B.2] RM_LP0    ||
                report.items_checked += 1;                                                                           // | || [B.2] RM_INC    ||
                let is_ledger = fs::canonicalize(p).ok()                                                             // | || [B.2] RM_IL0    ||
                    .is_some_and(|cp| canon_lp.as_ref().is_some_and(|cl| *cl == cp))                                 // | || [B.2] RM_IL1    ||
                    || p.as_path() == lp.as_path();                                                                  // | || [B.2] RM_IL2    ||
                if is_ledger && ledger_dirty {                                                                       // | || [B.2] RM_FL0    ||
                    if let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {                             // | || [B.2] RM_FL1    ||
                        let msg = format!("Failed to flush ledger: {e}");                                            // | || [B.2] RM_FL2A   ||
                        report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                      // | || [B.2] RM_FL2B   ||
                        return;                                                                                      // | || [B.2] RM_FL5    ||
                    }                                                                                                // | || [B.2] RM_FL6    ||
                    ledger_dirty = false;                                                                            // | || [B.2] RM_FL7    ||
                }                                                                                                    // | || [B.2] RM_FLE    ||
                let raw = match fs::read(p) {                                                                        // | || [B.2] RM_RD0    ||
                    Ok(b) => b,                                                                                      // | || [B.2] RM_RD1    ||
                    Err(e) => {                                                                                      // | || [B.2] RM_RD2    ||
                        let msg = format!("Failed to read file: {e}");                                               // | || [B.2] RM_RD3A   ||
                        report.push_coded_error(p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                        // | || [B.2] RM_RD3B   ||
                        continue;                                                                                    // | || [B.2] RM_RD6    ||
                    }                                                                                                // | || [B.2] RM_RD7    ||
                };                                                                                                   // | || [B.2] RM_RDE    ||
                let text = String::from_utf8_lossy(&raw).into_owned();                                               // | || [B.2] RM_TX     ||
                let fkind = MetadataFileKind::from_path(p);                                                          // | || [B.2] RM_KD     ||
                let meta = extract_metadata_with_rules(&text, fkind, rules);                                         // | || [B.2] RM_MT     ||
                let Some(id_str) = meta.tags.get("id").map(String::as_str) else {                                    // | || [B.2] RM_ID0    ||
                    let msg = "Missing Block 1 '@id' for seal --remint";                                             // | || [B.2] RM_ID1A   ||
                    report.push_coded_error(p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                            // | || [B.2] RM_ID1B   ||
                    continue;                                                                                        // | || [B.2] RM_ID4    ||
                };                                                                                                   // | || [B.2] RM_IDE    ||
                let found_ex = ledger.entries.iter().find(|e| e.file_id == id_str).cloned();                         // | || [B.2] RM_EX0A   ||
                let Some(existing) = found_ex else {                                                                 // | || [B.2] RM_EX0B   ||
                    report.push_coded_error(                                                                         // | || [B.2] RM_EX1    ||
                        p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN,                                                      // | || [B.2] RM_EX2    ||
                        format!("Ledger entry '{id_str}' not found; run 'seal --mint' first"),                       // | || [B.2] RM_EX3    ||
                    );                                                                                               // | || [B.2] RM_EX4    ||
                    continue;                                                                                        // | || [B.2] RM_EX5    ||
                };                                                                                                   // | || [B.2] RM_EXE    ||
                if evaluate_file_before_mint(                                                                        // | || [B.2] RM_EV0    ||
                    p, fkind, &raw, &existing.file_id, &existing.group_tag, &existing.kjv_ref,                       // | || [B.2] RM_EV1    ||
                    &existing.web_ref, &existing.principle, rules, report,                                           // | || [B.2] RM_EV2    ||
                ).is_err() { continue; }                                                                             // | || [B.2] RM_EVE    ||
                let mode = match existing.seal_mode.as_str() {                                                       // | || [B.2] RM_MD0    ||
                    "close" => SealMode::Close, "cross" => SealMode::CrossLock, _ => SealMode::Open,                 // | || [B.2] RM_MD1    ||
                };                                                                                                   // | || [B.2] RM_MDE    ||
                let declared_third = meta.has_block5_third_key                                                       // | || [B.2] RM_DT0    ||
                    .then(|| extract_declared_third_ref(&meta.block5_third_key_line)).flatten();                     // | || [B.2] RM_DT1    ||
                let Some(triad) = load_mint_witness_triad(                                                           // | || [B.2] RM_TR0    ||
                    &sc_root, &existing.kjv_ref, &existing.web_ref, &existing.file_id,                               // | || [B.2] RM_TR1    ||
                    &existing.group_tag, &existing.principle, mode, Some(&ledger),                                   // | || [B.2] RM_TR2    ||
                    declared_third.as_deref(), report,                                                               // | || [B.2] RM_TR3    ||
                ) else { continue; };                                                                                // | || [B.2] RM_TRE    ||
                let shape_digest = compute_file_shape_digest(fkind.shape_tag(), Some(&text));                        // | || [B.2] RM_SHP    ||
                let entry = match ledger.mint_or_update_v2(                                                          // | || [B.2] RM_MN0    ||
                    &existing.file_id, &existing.file_path, &existing.group_tag,                                     // | || [B.2] RM_MN1    ||
                    &triad.kjv, &triad.web, &triad.third, &triad.third_text,                                         // | || [B.2] RM_MN2    ||
                    &existing.principle, &shape_digest, "+1:PROCEED",                                                // | || [B.2] RM_MN3    ||
                ) {                                                                                                  // | || [B.2] RM_MN4    ||
                    Ok(e) => e,                                                                                      // | || [B.2] RM_MN5    ||
                    Err(e) => {                                                                                      // | || [B.2] RM_MN6    ||
                        report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, e);                        // | || [B.2] RM_MN7    ||
                        continue;                                                                                    // | || [B.2] RM_MN8    ||
                    }                                                                                                // | || [B.2] RM_MN9    ||
                };                                                                                                   // | || [B.2] RM_MNE    ||
                if !is_ledger {                                                                                      // | || [B.2] RM_UP0    ||
                    let Some(updated) = replace_scripture_seal_in_place(&text, &entry.seal) else {                   // | || [B.2] RM_UP1    ||
                        report.push_coded_error(                                                                     // | || [B.2] RM_UP2    ||
                            p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN,                                                  // | || [B.2] RM_UP3    ||
                            "Missing Block 1 '@scripture_seal OMNI-SEAL-V*' line to update",                         // | || [B.2] RM_UP4    ||
                        );                                                                                           // | || [B.2] RM_UP5    ||
                        continue;                                                                                    // | || [B.2] RM_UP6    ||
                    };                                                                                               // | || [B.2] RM_UP7    ||
                    if let Err(e) = fs::write(p, updated.as_bytes()) {                                               // | || [B.2] RM_UP8    ||
                        let msg = format!("Failed to write file: {e}");                                              // | || [B.2] RM_UP9A   ||
                        report.push_coded_error(p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                        // | || [B.2] RM_UP9B   ||
                        continue;                                                                                    // | || [B.2] RM_UP12   ||
                    }                                                                                                // | || [B.2] RM_UP13   ||
                }                                                                                                    // | || [B.2] RM_UPE    ||
                ledger_dirty = true;                                                                                 // | || [B.2] RM_DRT1   ||
                if opts.format == OutputFormat::Text && !opts.quiet {                                                // | || [B.2] RM_PR0    ||
                    let _ = writeln!(                                                                                // | || [B.2] RM_PR1    ||
                        out, "SEAL REMINTED [seq={} id={} seal={}]",                                                 // | || [B.2] RM_PR2A   ||
                        entry.seq, entry.file_id, entry.seal,                                                        // | || [B.2] RM_PR2B   ||
                    );                                                                                               // | || [B.2] RM_PR3    ||
                }                                                                                                    // | || [B.2] RM_PRE    ||
                report.push_trace("remint", p, format!("seq={} id={}", entry.seq, entry.file_id));                   // | || [B.2] RM_TRC    ||
            }                                                                                                        // | || [B.2] RM_LPE    ||
            if ledger_dirty && let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {                     // | || [B.2] RM_WF0    ||
                let msg = format!("Failed to write ledger: {e}");                                                    // | || [B.2] RM_WF1A   ||
                report.push_coded_error(&lp, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, msg);                              // | || [B.2] RM_WF1B   ||
            }                                                                                                        // | || [B.2] RM_WFE    ||
        }                                                                                                            // | || [B.2] EX_RME    ||
        SealCmd::Verify { paths, ledger_path } => {                                                                  // | || [B.2] EX_VR0    ||
            let lp = resolve_ledger_path(ledger_path.as_ref());                                                      // | || [B.2] VR_LP     ||
            let ledger = load_ledger_cached(&lp).ok();                                                               // | || [B.2] VR_LD0    ||
            let resolved = expand_path_bundles(paths, BundleKind::SealVerify, report);                               // | || [B.2] VR_EXP    ||
            for p in &resolved {                                                                                     // | || [B.2] VR_LP0    ||
                report.items_checked += 1;                                                                           // | || [B.2] VR_INC    ||
                match fs::read_to_string(p) {                                                                        // | || [B.2] VR_RD     ||
                    Ok(text) => {                                                                                    // | || [B.2] VR_OK0    ||
                        let fkind = MetadataFileKind::from_path(p);                                                  // | || [B.2] VR_KD     ||
                        let a = audit_metadata_with_rules(p, &text, fkind, rules, report);                           // | || [B.2] VR_B1     ||
                        let o = audit_opening_with_rules(p, &text, fkind, rules, report);                            // | || [B.2] VR_B2     ||
                        let b = crate::auditors::body::audit_body_with_rules(                                        // | || [B.2] VR_B3A    ||
                            p, &text, fkind, rules, report,                                                          // | || [B.2] VR_B3B    ||
                        );                                                                                           // | || [B.2] VR_B3E    ||
                        let q = crate::auditors::audit::audit_audit_with_rules(                                      // | || [B.2] VR_B4A    ||
                            p, &text, fkind, rules, report,                                                          // | || [B.2] VR_B4B    ||
                        );                                                                                           // | || [B.2] VR_B4E    ||
                        let cl = crate::auditors::closing::audit_closing_with_rules(                                 // | || [B.2] VR_B5A    ||
                            p, &text, fkind, rules, report,                                                          // | || [B.2] VR_B5B    ||
                        );                                                                                           // | || [B.2] VR_B5E    ||
                        if opts.format == OutputFormat::Text && !opts.quiet {                                        // | || [B.2] VR_PR0    ||
                            let id_str = a.extracted.tags.get("id")                                                  // | || [B.2] VR_ID0    ||
                                .map_or("<none>", String::as_str);                                                   // | || [B.2] VR_ID     ||
                            let seal_ver = a.extracted.tags.get("scripture_seal")                                    // | || [B.2] VR_SV0    ||
                                .and_then(|s| detect_seal_version(s))                                                // | || [B.2] VR_SV1    ||
                                .map_or("NONE", |v| match v {                                                        // | || [B.2] VR_SV2    ||
                                    SealVersion::V2Triadic => "V2",                                                  // | || [B.2] VR_SV3    ||
                                    SealVersion::V1Legacy => "V1-LEGACY",                                            // | || [B.2] VR_SV4    ||
                                });                                                                                  // | || [B.2] VR_SVE    ||
                            let matched = ledger.as_ref()                                                            // | || [B.2] VR_ME0    ||
                                .and_then(|l| l.entries.iter().find(|e| e.file_id == id_str));                       // | || [B.2] VR_ME1    ||
                            let in_ledger = matched.is_some();                                                       // | || [B.2] VR_INL    ||
                            let triad_sfx = matched.filter(|e| !e.seal_mode.is_empty())                              // | || [B.2] VR_TS0    ||
                                .map(|e| format!(" | triad={} ({})", e.seal_mode, e.third_ref))                      // | || [B.2] VR_TS1    ||
                                .unwrap_or_default();                                                                // | || [B.2] VR_TSE    ||
                            let c_state = |cs: &[String], empty: bool| -> &'static str {                             // | || [B.2] VR_CS0    ||
                                if !cs.is_empty() { "CONTRADICTION" }                                                // | || [B.2] VR_CS1    ||
                                else if empty { "unsealed" }                                                         // | || [B.2] VR_CS2    ||
                                else { "verified" }                                                                  // | || [B.2] VR_CS3    ||
                            };                                                                                       // | || [B.2] VR_CSE    ||
                            let ps_st = c_state(                                                                     // | || [B.2] VR_S1A    ||
                                &o.profile.contradictions, o.profile.declared_posture.is_empty(),                    // | || [B.2] VR_S1B    ||
                            );                                                                                       // | || [B.2] VR_S1E    ||
                            let ct_st = c_state(                                                                     // | || [B.2] VR_S2A    ||
                                &b.profile.contradictions, b.profile.declared_contract.is_empty(),                   // | || [B.2] VR_S2B    ||
                            );                                                                                       // | || [B.2] VR_S2E    ||
                            let qa_st = c_state(                                                                     // | || [B.2] VR_S3A    ||
                                &q.profile.contradictions, q.profile.declared_contract.is_empty(),                   // | || [B.2] VR_S3B    ||
                            );                                                                                       // | || [B.2] VR_S3E    ||
                            let so_st = c_state(                                                                     // | || [B.2] VR_S4A    ||
                                &cl.profile.contradictions, cl.profile.declared_contract.is_empty(),                 // | || [B.2] VR_S4B    ||
                            );                                                                                       // | || [B.2] VR_S4E    ||
                            let at = a.tier.as_token();                                                              // | || [B.2] VR_TK0    ||
                            let (ot, bt) = (o.tier.as_token(), b.tier.as_token());                                   // | || [B.2] VR_TK1    ||
                            let (qt, ct) = (q.tier.as_token(), cl.tier.as_token());                                  // | || [B.2] VR_TK2    ||
                            let _ = writeln!(                                                                        // | || [B.2] VR_LN0    ||
                                out,                                                                                 // | || [B.2] VR_LN1    ||
                                concat!(                                                                             // | || [B.2] VR_LN2    ||
                                    "[{}] {} | open={} | body={} ",                                                  // | || [B.2] VR_LN3A   ||
                                    "| audit={} | closing={} | id={} ",                                              // | || [B.2] VR_LN3B   ||
                                    "| crypto={} | ver={} | ledger={} ",                                             // | || [B.2] VR_LN4    ||
                                    "| posture={} | contract={} | qa={} ",                                           // | || [B.2] VR_LN5A   ||
                                    "| sendoff={} | seal_mode={}{}",                                                 // | || [B.2] VR_LN5B   ||
                                ),                                                                                   // | || [B.2] VR_LN6    ||
                                at, p.display(), ot, bt, qt, ct, id_str,                                             // | || [B.2] VR_LN7A   ||
                                a.seal_verified_crypto, seal_ver, in_ledger,                                         // | || [B.2] VR_LN7B   ||
                                ps_st, ct_st, qa_st, so_st, SEAL_MATURITY, triad_sfx,                                // | || [B.2] VR_LN7C   ||
                            );                                                                                       // | || [B.2] VR_LNE    ||
                            for (gl, gs) in [                                                                        // | || [B.2] VR_GL0    ||
                                ("meta", &a.gaps), ("open", &o.gaps), ("body", &b.gaps),                             // | || [B.2] VR_GL1    ||
                                ("audit", &q.gaps), ("closing", &cl.gaps),                                           // | || [B.2] VR_GL2    ||
                            ] {                                                                                      // | || [B.2] VR_GL3    ||
                                if !gs.is_empty() {                                                                  // | || [B.2] VR_GL4    ||
                                    let _ = writeln!(out, "  {gl}_gaps: {}", gs.join(", "));                         // | || [B.2] VR_GL5    ||
                                }                                                                                    // | || [B.2] VR_GL6    ||
                            }                                                                                        // | || [B.2] VR_GLE    ||
                        }                                                                                            // | || [B.2] VR_PRE    ||
                    }                                                                                                // | || [B.2] VR_OKE    ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] VR_ER0    ||
                        p, None, DIAG_CLI_SEAL_LEDGER_OR_TOKEN, format!("Failed to read file: {e}"),                 // | || [B.2] VR_ER1    ||
                    ),                                                                                               // | || [B.2] VR_ERE    ||
                }                                                                                                    // | || [B.2] VR_RDE    ||
            }                                                                                                        // | || [B.2] VR_LPE    ||
        }                                                                                                            // | || [B.2] EX_VRE    ||
    }                                                                                                                // | || [B.2] EX_ME     ||
}                                                                                                                    // | || [B.2] FN_EXCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Seal Command Evaluator | Z=0 PROTOCOL SURFACE ]-------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies Mode A/B cipher availability and error state cleanly into `CliSealStatus`.               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card without touching disk or Track 3 store.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn eval_seal_cmd_status` inside `B.3.1`.                                                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Seal Capability Evaluator ([STD]) ]----------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_seal_cmd_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies local Mode A/B cipher parity and error flag into a [`CliSealStatus`].
 *
 * # Arguments
 * - `local_cipher`: `true` when Mode A local cipher is active; `false` in Mode B.
 * - `parity_ok`: `true` when `local_cipher == cfg!(omni_has_local_cipher)`.
 * - `had_error`: `true` when store/pre-mint/ledger error occurred (`-1:ROLLBACK`).
 *
 * # Returns
 * `Halt` (`!parity_ok`), `Rollback` (`had_error`), `Proceed` (Mode A), or `Await` (Mode B).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `!parity_ok` -> `[E-CLI-0404]` | `had_error` -> `[E-CLI-0401..0403]`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_seal_cmd_status(                                                                                   // | || [B.3] FN_EV0    ||
    local_cipher: bool, parity_ok: bool, had_error: bool,                                                            // | || [B.3] FN_EV1    ||
) -> CliSealStatus {                                                                                                 // | || [B.3] FN_EV2    ||
    let _ = DIAG_CLI_SEAL_SELF_AUDIT_HALT;                                                                           // | || [B.3] EV_D0     ||
    if !parity_ok {                                                                                                  // | || [B.3] EV_H0     ||
        CliSealStatus::Halt                                                                                          // | || [B.3] EV_H      ||
    } else if had_error {                                                                                            // | || [B.3] EV_R0     ||
        CliSealStatus::Rollback                                                                                      // | || [B.3] EV_R      ||
    } else if local_cipher {                                                                                         // | || [B.3] EV_P0     ||
        CliSealStatus::Proceed                                                                                     // ==| || [B.3] EV_P      ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        CliSealStatus::Await                                                                                         // | || [B.3] EV_A      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Runs public Scripture study everywhere and guards local ALGO-02 sealing against drift. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Evaluates all 16 file families (incl. Option A `Shell` and `OmniTape`) prior to  : || [B.4] INTERMED  ||
// ||   :   minting and preserves exact 143-col wall geometry on `--remint` token replacement.                          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9E `rust_body.lib` emitting coded `DIAG_CLI_SEAL_*`       : || [B.4] ENGINE    ||
// ||   :   diagnostics with Mode A/B isolation ahead of Block 4 `A.1..A.5` proof synthesis.                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9E Seal 4x4 DAR    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9E Seal Command 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9E `seal` 4x4 bench verifying Mode A/B parity & 143-col seal replacement.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x10` & 12B/16B C-ABI POD sizes.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `seal_cmd_self_audit` proving Mode A/B parity & 143-col wall preservation.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `seal_cmd_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across token rewrite, Mode A/B & Commit.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `seal_cmd_proof_sheet` (16B POD, 1x eval, earned baton `0x10`).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (Mode A) | 0:AWAIT (Mode B) | -1:ROLLBACK (E-CLI-0401..0403) | NULL:HALT (0404).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Seal Calipers) | Z=0 CALIBERS ]-----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers across Rev 5, baton `0x10` & POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if seal command ABI revision, baton bit, or POD layouts drift.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before Block 5 constructs `CliSealFlightCard`.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal Command ABI & POD Layout Calipers ([MIN/REQ]) ]---------------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_SEAL_CMD_INTERFACE_REV == 5 && CLI_SEAL_CMD_REV == 5);                                   // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_SEAL_CMD_BATON_BIT == 0x10);                                                             // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(core::mem::size_of::<CliSealFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliSealProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliSealStatus::Proceed as i8) == 1 && (CliSealStatus::Await as i8) == 0                                         // | || [A.1] T4_POS    ||
        && (CliSealStatus::Rollback as i8) == -1 && (CliSealStatus::Halt as i8) == -2                                // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Seal Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `seal_cmd_self_audit` proving Mode A/B parity & 143-col seal token replacement fidelity.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `--remint` never breaks 143-col walls and Mode B degrades cleanly without local cipher.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probe invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Mode A/B & Seal Rewriter Probe ([MIN/REQ]) ]--------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `seal_cmd_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies Mode A/B capability parity and in-place seal token preservation for `cli::seal_cmd`.
 *
 * # Arguments
 * None (in-memory Mode A/B parity and token width probe; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when `can_mint_local_seals()` matches `cfg!(omni_has_local_cipher)` and token width
 * preservation holds.
 *
 * # Errors
 * Returns `Err("[E-CLI-0404] cli::seal_cmd self-audit failed: ...")` on parity or rewriter drift.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn seal_cmd_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    let _ = (                                                                                                        // | || [A.2] SA_D0A    ||
        DIAG_CLI_SEAL_MISSING_STORE, DIAG_CLI_SEAL_PREMINT_REJECT,                                                   // | || [A.2] SA_D0B    ||
        DIAG_CLI_SEAL_SELF_AUDIT_HALT,                                                                               // | || [A.2] SA_D0C    ||
    );                                                                                                               // | || [A.2] SA_D0     ||
    if can_mint_local_seals() != cfg!(omni_has_local_cipher) {                                                       // | || [A.2] SA_M0     ||
        return Err("[E-CLI-0404] cli::seal_cmd self-audit failed: Mode A/B parity drifted");                         // | || [A.2] SA_M1     ||
    }                                                                                                                // | || [A.2] SA_ME     ||
    let old_s = concat!(                                                                                             // | || [A.2] SA_OS0    ||
        "OMNI-SEAL-V2:O:000000000000000000000000:",                                                                  // | || [A.2] SA_OS1    ||
        "000000000000000000000000000000000000000000000000",                                                          // | || [A.2] SA_OS2    ||
    );                                                                                                               // | || [A.2] SA_OSE    ||
    let new_s = concat!(                                                                                             // | || [A.2] SA_NS0    ||
        "OMNI-SEAL-V2:O:111111111111111111111111:",                                                                  // | || [A.2] SA_NS1    ||
        "222222222222222222222222222222222222222222222222",                                                          // | || [A.2] SA_NS2    ||
    );                                                                                                               // | || [A.2] SA_NSE    ||
    let sample = format!("# ||   : @scripture_seal {old_s}       : || [Z:-1] CIPHER   ||\n");                        // | || [A.2] SA_LN     ||
    let Some(upd) = replace_scripture_seal_in_place(&sample, new_s) else {                                           // | || [A.2] SA_UP0    ||
        return Err("[E-CLI-0404] cli::seal_cmd self-audit failed: token replace missed");                            // | || [A.2] SA_UP1    ||
    };                                                                                                               // | || [A.2] SA_UPE    ||
    if upd.lines().next().map_or(0, str::len) != 143 || !upd.contains(new_s) {                                       // | || [A.2] SA_W0     ||
        return Err("[E-CLI-0404] cli::seal_cmd self-audit failed: 143-col wall drifted");                            // | || [A.2] SA_W1     ||
    }                                                                                                                // | || [A.2] SA_WE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `seal_cmd_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if Mode A/B parity breaks before Block 5 emits Flight Cards or commits.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `seal_cmd_self_audit` + `eval_seal_cmd_status` cleanly inside `A.3.1`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `seal_cmd_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::seal_cmd`, returning [`CliSealStatus`].
 *
 * # Arguments
 * - `had_error`: `true` when simulating or reporting a store/pre-mint/ledger error (`Rollback`).
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (`had_error`), `Proceed` (Mode A), or `Await` (Mode B).
 *
 * # Panics & Invariants
 * Never panics; runs [`seal_cmd_self_audit`] fail-closed first.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0404]` | execution error -> `[E-CLI-0401..0403]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn seal_cmd_triad_gate(had_error: bool) -> CliSealStatus {                                                       // | || [A.3] TRIAD_FN  ||
    if seal_cmd_self_audit().is_err() { return CliSealStatus::Halt; }                                                // | || [A.3] GATE_WIRE ||
    eval_seal_cmd_status(can_mint_local_seals(), true, had_error)                                                  // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=seal_cmd_self_audit@R10 | A.3=seal_cmd_triad_gate@R15 | A.4=unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies in-place seal token replacement, Mode A/B degradation, Proof Sheet & C.4 Commit Law.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Seal Tests ([STD]) ]------------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_seal_cmd_sec1_always_pass_split_adoc_and_143_replace() {                                                 // | || [A.4] SEC1_PASS ||
        let ns = concat!(                                                                                            // | || [A.4] T1_NS0    ||
            "OMNI-SEAL-V2:O:111111111111111111111111:",                                                              // | || [A.4] T1_NS1    ||
            "222222222222222222222222222222222222222222222222",                                                      // | || [A.4] T1_NS2    ||
        );                                                                                                           // | || [A.4] T1_NSE    ||
        let adoc = ":seal-head: OMNI-SEAL-V2:O:000000000000000000000000\n:seal-body: 0000\n";                        // | || [A.4] T1_AD     ||
        let upd = replace_scripture_seal_in_place(adoc, ns).unwrap();                                                // | || [A.4] T1_UP     ||
        assert!(upd.contains(":seal-head: OMNI-SEAL-V2:O:111111111111111111111111"));                                // | || [A.4] T1_C1     ||
        assert!(upd.contains(":seal-body: 222222222222222222222222222222222222222222222222"));                       // | || [A.4] T1_C2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_seal_cmd_sec2_never_fail_rejects_faults_and_missing_token() {                                            // | || [A.4] SEC2_FAIL ||
        assert!(replace_scripture_seal_in_place("plain text\n", "OMNI-SEAL-V2:O:x:y").is_none());                    // | || [A.4] T2_1      ||
        assert_eq!(eval_seal_cmd_status(false, false, false), CliSealStatus::Halt);                                  // | || [A.4] T2_2      ||
        assert_eq!(seal_cmd_triad_gate(true), CliSealStatus::Rollback);                                              // | || [A.4] T2_3      ||
        let ps_bad = seal_cmd_proof_sheet(true);                                                                     // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 403);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_seal_cmd_sec3_invariants_mode_a_and_mode_b_states() {                                                    // | || [A.4] SEC3_INV  ||
        assert!(seal_cmd_static_proof());                                                                            // | || [A.4] T3_1      ||
        assert_eq!(eval_seal_cmd_status(true, true, false), CliSealStatus::Proceed);                                 // | || [A.4] T3_2      ||
        assert_eq!(eval_seal_cmd_status(false, true, false), CliSealStatus::Await);                                  // | || [A.4] T3_3      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_seal_cmd_sec4_emergence_proof_card_and_commit() {                                                        // | || [A.4] SEC4_EMER ||
        let ps = seal_cmd_proof_sheet(false);                                                                        // | || [A.4] T4_PS     ||
        let card = seal_cmd_flight_card(false);                                                                      // | || [A.4] T4_CARD   ||
        assert!(seal_cmd_self_audit().is_ok());                                                                      // | || [A.4] T4_SA     ||
        assert!(is_seal_cmd_ready() && seal_cmd_status() == "READY");                                                // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_SEAL_CMD_BATON_BIT);                                                   // | || [A.4] T4_BTN    ||
        let expected_rl = if can_mint_local_seals() { "CLEAR:PROCEED" } else { "CLEAR:AWAIT" };                      // | || [A.4] T4_ERL    ||
        assert_eq!(project_seal_cmd_rail_label(&card), expected_rl);                                                 // | || [A.4] T4_RL     ||
        assert!(can_commit_seal_cmd(&card));                                                                         // | || [A.4] T4_CMT    ||
        assert_eq!(commit_seal_cmd_baton(&card), Ok(CLI_SEAL_CMD_BATON_BIT));                                        // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliSealProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x10`.             | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `seal_cmd_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `seal_cmd_static_proof` certifies A.1 at compile time; `seal_cmd_proof_sheet` drives `C.1` in `1x`. | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `seal_cmd_static_proof` & `seal_cmd_proof_sheet` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9E seal-command ABI, baton `0x10` & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x10`, and 12B/16B C-ABI POD sizes hold simultaneously.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn seal_cmd_static_proof() -> bool {                                                                       // | || [A.5] FN_SP     ||
    CLI_SEAL_CMD_INTERFACE_REV == 5                                                                                  // | || [A.5] SP_1      ||
        && CLI_SEAL_CMD_REV == 5                                                                                     // | || [A.5] SP_2      ||
        && CLI_SEAL_CMD_BATON_BIT == 0x10                                                                            // | || [A.5] SP_3      ||
        && core::mem::size_of::<CliSealFlightCard>() == 12                                                           // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliSealProofSheet>() == 16                                                         // ==| || [A.5] SP_5      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliSealProofSheet`].
 *
 * # Arguments
 * - `had_error`: `true` if simulating or reporting a store/pre-mint/ledger error.
 *
 * # Returns
 * Fixed 16-byte [`CliSealProofSheet`] releasing `earned_baton` (`0x10 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0` (passes cleanly in both Mode A and Mode B).
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | execution error -> `403` | self-audit fail -> `404`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn seal_cmd_proof_sheet(had_error: bool) -> CliSealProofSheet {                                                  // | || [A.5] FN_PS     ||
    let sec1: i8 = if seal_cmd_static_proof() { 1 } else { -2 };                                                     // | || [A.5] PS_S1     ||
    let sec2: i8 = if seal_cmd_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_seal_cmd_status(can_mint_local_seals(), true, had_error) as i8                                          // | || [A.5] PS_S3B    ||
    } else { CliSealStatus::Halt as i8 };                                                                            // | || [A.5] PS_S3E    ||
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
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 } else if validity == 1 { 0 } else { -1 };                   // | || [A.5] PS_SND    ||
    let escalation_code: u16 = if validity > 0 { 0 }                                                                 // | || [A.5] PS_E0     ||
        else if sec1 <= 0 || sec2 <= 0 { 404 }                                                                       // | || [A.5] PS_E1     ||
        else { 403 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_SEAL_CMD_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                               // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliSealProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms public Scripture study works everywhere and local seal rewrites stay neat.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 5 compile-time calipers, Mode A/B parity self-audit, Signal Triad,         : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests, and a 16B `CliSealProofSheet` with zero Track 3 or ledger disk mutation.          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9E DAR bench releasing baton `0x10` cleanly across Mode A : || [A.6] ENGINE    ||
// ||   :   (`+1:PROCEED`) and Mode B (`0:AWAIT`) ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.                : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `seal_cmd_flight_card`, `is_seal_cmd_ready` & status probe.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_SEAL_CMD_MODULE_ID`, `CLI_SEAL_CMD_SEALED` & A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_seal_cmd`, `commit_seal_cmd_baton` & contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `seal_cmd_proof_sheet` once (`1x`), builds 12B `CliSealFlightCard` & readiness API.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect verifies Mode A/B parity before releasing Rung-9E leaf baton `0x10` upward.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `seal_cmd_flight_card`, `is_seal_cmd_ready`, and `seal_cmd_status` inside `C.1.1`.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliSealFlightCard`] from Block 4 `A.5` [`seal_cmd_proof_sheet`].
 *
 * # Arguments
 * - `had_error`: `true` if simulating or reporting a store/pre-mint/ledger error (`Rollback`).
 *
 * # Returns
 * Fixed 12-byte [`CliSealFlightCard`] packing `mode_flags`, `dar_subcode`, `macro_cpi`,
 * `micro_si`, `leaf_bit` (`0x10` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x10` (Mode A `246` / Mode B `245`) | fault -> `[E-CLI-0401..0404]`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn seal_cmd_flight_card(had_error: bool) -> CliSealFlightCard {                                                  // | || [C.1] FN_FC     ||
    let ps = seal_cmd_proof_sheet(had_error);                                                                        // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliSealFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        mode_flags: u32::from(can_mint_local_seals()),                                                               // | || [C.1] FC_MOD    ||
        dar_subcode: u32::from(ps.escalation_code),                                                                  // | || [C.1] FC_DAR    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_SEAL_CMD_BATON_BIT as u8 } else { 0x00 },                                           // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::seal_cmd` earns leaf baton `0x10` in Mode A or Mode B (`1x`).
 *
 * # Arguments
 * None (evaluates nominal `seal_cmd_proof_sheet(false)` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> Mode A `246` / Mode B `245` | `false` -> `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_seal_cmd_ready() -> bool {                                                                                 // | || [C.1] FN_RDY    ||
    seal_cmd_proof_sheet(false).earned_baton != 0                                                                    // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9E seal-command health checks.
 *
 * # Arguments
 * None (inspects [`is_seal_cmd_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246/245` | `"UNAVAILABLE"` -> `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn seal_cmd_status() -> &'static str {                                                                           // | || [C.1] FN_STS    ||
    if is_seal_cmd_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliSealFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping cleanly separates Mode A (`+1:PROCEED`) and Mode B (`0:AWAIT`) from seal failures.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_seal_cmd_rail_label` & `project_seal_cmd_tryte5` in `C.2.1`.    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Mode A local cipher active; public study, verify & mint/remint all ready; 0x10 )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Mode B public cloud build; study & verify active cleanly; minting deferred calmly ) | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing Track 3 store, pre-mint gate reject, or ledger error -> Closing <-- Audit ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Mode A/B parity mismatch or failed self-audit locks Rung-9E seal executor closed )  | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliSealFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliSealFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0404]` | `"THROW:ROLLBACK"` -> `[E-CLI-0401..0403]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_seal_cmd_rail_label(card: &CliSealFlightCard) -> &'static str {                                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliSealStatus::Halt as i8) {                                         // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliSealStatus::Rollback as i8) {                                                     // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliSealStatus::Await as i8) {                                                        // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliSealFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=251`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliSealFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `251` (`TrapParityCrc`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_seal_cmd_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Mode A | `245` Mode B | `251` `[E-CLI-0403]` | `243` `[E-CLI-0404]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_seal_cmd_tryte5(card: &CliSealFlightCard) -> u8 {                                               // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliSealStatus::Halt as i8) {                                         // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliSealStatus::Rollback as i8) {                                                     // | || [C.2] PT5_R     ||
        251                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliSealStatus::Await as i8) {                                                        // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_SEAL_CMD_MODULE_ID` matching Block 1 `@id` and `CLI_SEAL_CMD_SEALED = 1` baton.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_seal_cmd`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_SEAL_CMD_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.seal_cmd";                         // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::seal_cmd` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0404 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_SEAL_CMD_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_seal_cmd` & `commit_seal_cmd_baton`) + gate.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9E baton `0x10` ONLY on verified Mode A (`+1`) or Mode B (`0:AWAIT`) Flight Cards.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_seal_cmd` checks POD pins in `const fn`; `commit_seal_cmd_baton` returns `Result`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x10`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliSealFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_SEAL_CMD_SEALED == 1`, `leaf_bit == 0x10`, `dar_subcode == 0`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); accepts both Mode A (`+1`) and Mode B (`0:AWAIT`).
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0401..0404]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_seal_cmd(card: &CliSealFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    CLI_SEAL_CMD_SEALED == 1                                                                                         // | || [C.4] CAN_SLD   ||
        && !CLI_SEAL_CMD_MODULE_ID.is_empty()                                                                        // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_SEAL_CMD_BATON_BIT as u8)                                                           // | || [C.4] CAN_BTN   ||
        && card.dar_subcode == 0                                                                                     // | || [C.4] CAN_DAR   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliSealStatus::Await as i8)                                                             // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_seal_cmd`] before releasing Rung-9E baton `0x10`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliSealFlightCard`].
 *
 * # Returns
 * `Ok(CLI_SEAL_CMD_BATON_BIT)` (`0x10`) strictly when [`can_commit_seal_cmd`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliSealStatus::Halt)` (`[E-CLI-0404]`) or `Err(CliSealStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x10)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0403` | `Err(Halt)` -> `E-CLI-0404`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_seal_cmd_baton(card: &CliSealFlightCard) -> Result<u32, CliSealStatus> {                         // | || [C.4] FN_CMT    ||
    if !can_commit_seal_cmd(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliSealStatus::Halt as i8) {                                     // | || [C.4] CMT_H     ||
            return Err(CliSealStatus::Halt);                                                                         // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliSealStatus::Rollback);                                                                         // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_SEAL_CMD_BATON_BIT)                                                                                     // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Keeps public Scripture study open everywhere and verifies seals before writing changes.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `seal_cmd_flight_card`, `is_seal_cmd_ready`, `CLI_SEAL_CMD_MODULE_ID`, : || [C.5] INTERMED  ||
// ||   :   and `CLI_SEAL_CMD_SEALED = 1` cleanly across Mode A and Mode B into Rung-9 hub `cli/mod.rs`.                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9E Block 5 port certifying 16-family pre-mint checks and  : || [C.5] ENGINE    ||
// ||   :   width-preserving V2 seal rewrites via 12B Flight Card, `commit_seal_cmd_baton` (`0x10`) & ALGO-02 3rd key.  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Mode A local cipher & pre-mint evaluator verified; 12B card commits `0x10`.: || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Mode B public study/verify active calmly with local minting deferred.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates missing store or alignment reject. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Mode A/B parity or self-audit locks Rung-9E seal executor closed.   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 31:32 (open:WEB) [C3.176[+-00+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Anyone you find your gods with shall not live. Before our relatives, discern what is yours                 : || [C.5] 3RD_TXT   ||
// ||   :   with me, and take it." For Jacob didn't know that Rachel had stolen them.                                   : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
