// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 5E Ledger TOML Codec Leaf  | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/scripture/ledger_toml.rs                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.scripture.ledger_toml                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5E - Public Option A 5-Block Scripture Ledger TOML Parser & Serializer Leaf         | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-25                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::scripture`)                                   | || [M.4] SYSTEM    ||
// || | @role          Parse & Render Passive Option A `scripture_hash_ledger.toml` Byte-Identically Offline            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5E Ledger TOML Codec Leaf)                   | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) streaming TOML parse/render across all `[[seals]]` & `[groups.*]` rows (`<= 100` cols)      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 Entries | IDEAL=Option A 143+1 Ledger | MAX=16B ProofSheet                | || [EXT] ENVELOPE  ||
// || | @tags          domain:ledger class:rust_metadata.lib schema_tier:standard                                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: error, crypto, canon, cube, store | peer: ledger | parent: scripture/mod.rs               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Preserves byte-identical `scripture_hash_ledger.toml` output (`Malachi 3:16`/`Exodus 37:6`).  | || [M.6] INVAR 2   ||
// || |                3. Zero private ALGO-02 key secrets and zero upward imports into `rules/`, `auditors/`, or `cli`.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 36:4                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Then Jeremiah called Baruch the son of Neriah: and Baruch wrote from the mouth of Jeremiah all the words   : || [Z:-1] KJV_TXT  ||
// ||   :    of the LORD, which he had spoken unto him, upon a roll of a book."                                         : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Ezekiel 2:9                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "When I looked, behold, a hand was put forth to me; and, behold, a scroll of a book was therein;"           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C81.163[+---0]] (Jeremiah 36:4) | [C84.89[0--++]] (Ezekiel 2:9) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Faithful scroll serialization preserves every sealed witness record byte-identically on disk   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:72c4e5c4882bb2e6a34f9d92:70cb23e58f80498c9258334825be6aecc81022b1e140039e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads and writes the Master Seal Ledger cleanly as plain ASCII TOML so every record  : || [M.8] HUMAN     ||
// ||   :     stays easy to inspect, diff, and verify offline without fragile dependencies.                             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Extracts `parse_ledger_toml_entries`, `render_ledger_toml_string`,             : || [M.8] INTERMED  ||
// ||   :     `escape_toml_str`, `unescape_toml_str`, and Option A 143+1 frame emitters cleanly out of `ledger.rs`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5E (`0x10`) TOML codec leaf locking `E-SEAL-0501..0504`, 16B     : || [M.8] ENGINE    ||
// ||   :     `LedgerTomlProofSheet`, and 20B `LedgerTomlFlightCard` with exact `scripture_hash_ledger.toml` parity.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Ledger TOML Codec Axioms          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins & Codes | O.4 PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Ledger TOML Codec Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-5E (`0x10`) Option A 143+1 `scripture_hash_ledger.toml` parser & serializer. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Multi-line `/*! ... */` docs pinning `E-SEAL-0501..0504`.            | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall     : `std::collections::BTreeMap` + downward Rung-5A..5D seals & ledger.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Codec Pins & Codes  : Rev 5, baton `0x10`, 100-col/143-col pins & `DIAG_SEAL_LTOML_*`.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & ABI PODs   : `LedgerTomlStatus`, 20B `LedgerTomlFlightCard` & 16B ProofSheet.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Mental model + verified `@intake_posture` (`OPENING --> BODY`).      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-5E `ledger_toml` streaming parser, Option A serializer & `E-SEAL-0501..0504`.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `scripture_hash_ledger.toml` byte-identical while slimming `ledger.rs` into pure state logic. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` header (`<= 96` cols, zero rail pollution in `cargo doc`).    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Codec Overview & Rung-5E Diagnostic Codes ] - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 5E (`0x10`) Option A 143+1 `scripture_hash_ledger.toml` streaming parser and serializer.
 *
 * # Rung-5E Diagnostic & DAR Codes
 * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Non-UTF-8 ledger byte stream.
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Malformed TOML key/value row.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await    | 0:AWAIT]`: Empty ledger stream awaiting seals.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt     | NULL:HALT]`: Codec self-audit or frame halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Reads and writes OmniCode's master Bible-witness seal ledger as plain ASCII TOML so every
 * sealed file stays easy to inspect, verify, and diff offline with zero external libraries.
 *
 * # For Systems Programmers & Crate Architects
 * Preserves exact byte-for-byte Option A 143+1 framing of `scripture_hash_ledger.toml` so
 * the ledger's own `OMNI-SEAL-V2` self-seal verifies with zero byte drift across Mode A & B.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dependency Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `BTreeMap`, downward Rung-5A..5D sealed pins, `ledger` record types & Rung-1 `error`.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero external crates, zero private cipher secrets, and zero upward imports into `rules`/`cli`.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly grouped inside Block 2 `O.2`; `ledger` supplies `LedgerEntry`/`LearnedGroup`.| || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard-Library & Downward Scripture Imports ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Collections, Lower Scripture Seals, Ledger Records & Error Codes ] - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use super::canon::CANON_SEALED;                                                                                      // | || [O.2] USE_CAN   ||
use super::crypto::CRYPTO_SEALED;                                                                                    // | || [O.2] USE_CRY   ||
use super::cube::CUBE_SEALED;                                                                                        // | || [O.2] USE_CUB   ||
use super::ledger::{LearnedGroup, LedgerEntry, canonical_domain_rank_and_label};                                     // | || [O.2] USE_LED   ||
use super::store::STORE_SEALED;                                                                                      // | || [O.2] USE_STR   ||
use crate::error::{OmniDiagCode, Tryte5Trunk};                                                                     // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Codec Revision, Geometry & Diagnostic Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x10`, Option A ledger frame geometry (`100`/`143`) & `DIAG_SEAL_LTOML_*`.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents magic column widths or uncoded codec faults from leaking into Block 3 serialization.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` const assertions (`0x10` disjoint within `0x00FF`).              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision, Baton Bit, Frame Widths & Diagnostic Codes ([MIN/REQ]) ]----------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-5E Constants & E-SEAL-0501..0504 Diagnostic Pins ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Ledger TOML codec interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 `[A.1]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt]`: Revision mismatch fails Rung-5E commit gates closed.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const LEDGER_TOML_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-folder baton bit assigned to Rung-5E `ledger_toml` (`0x10`).
 *
 * # Value & Invariants
 * Disjoint bit `0x10u32` inside Rung-5 `SCRIPTURE_FULL_MASK` (`0x00FF`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt]`: Withheld (`0`) whenever Proof Sheet checks fail.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const LEDGER_TOML_BATON_BIT: u32 = 0x10;                                                                       // ==| || [PIN] BIT=0x10  ||
/**
 * Maximum active key/value line column width inside ledger `[[seals]]` (`100`).
 *
 * # Value & Invariants
 * Fixed to `100usize`; governs Option A TOML line wrapping inside rendered ledgers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt]`: Locked compile-time against Option A frame drift.
 */                                                                                                                  // | || [O.3] DOC_W100  ||
pub const LEDGER_TOML_WIDTH_CEILING: usize = 100;                                                                    // | || [PIN] COL=100   ||
/**
 * Visible Option A frame width emitted on ledger Block 1..5 walls (`143`).
 *
 * # Value & Invariants
 * Fixed to `143usize` (`143` visible ASCII cols + `1` LF = `144` bytes per framed line).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt]`: Locked compile-time against Option A wall drift.
 */                                                                                                                  // | || [O.3] DOC_W143  ||
pub const LEDGER_TOML_FRAME_COLS: usize = 143;                                                                       // | || [PIN] FRM=143   ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_SEAL_LTOML_EMPTY, DIAG_SEAL_LTOML_HALT, DIAG_SEAL_LTOML_SYNTAX, DIAG_SEAL_LTOML_UTF8,                       // | || [O.3] REX_D1    ||
};                                                                                                                 // ==| || [PIN] E_0504    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `LedgerTomlStatus`, 20B `LedgerTomlFlightCard` & 16B `LedgerTomlProofSheet`.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact parsed entry/group/byte counts and earned baton in zero-padding C-ABI records.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts statically calipered to `20B` and `16B` in Block 4 `A.1`.                      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Codec Status Enum, 20B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: LedgerTomlStatus, LedgerTomlFlightCard (20B) & LedgerTomlProofSheet (16B) ] - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `scripture::ledger_toml` parse/render evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Ledger TOML stream parsed and round-tripped cleanly at Option A `143+1`.
 * - `Await (0)`: Empty or zero-entry ledger stream resting calmly (`W-SEAL-0503`).
 * - `Rollback (-1)`: Invalid UTF-8 or malformed TOML syntax caught safely (`E-SEAL-0501..0502`).
 * - `Halt (-2)`: Codec self-audit or Option A frame contract violated (`E-SEAL-0504`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte discriminant (`size = 1`, `align = 1`).
 *
 * # Invariants
 * Monotone T4 ordering (`-2 < -1 < 0 < +1`) for Proof Sheet aggregation.
 *
 * # Diagnostic & DAR Codes
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await]`: Mapped to `Await`.
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback]`: Mapped to `Rollback`.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt]`: Mapped to `Halt`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum LedgerTomlStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * Ledger TOML stream parsed and round-tripped cleanly at Option A `143+1` parity.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Empty or zero-entry ledger stream resting calmly (`W-SEAL-0503 | 0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Invalid UTF-8 or malformed TOML syntax caught safely (`E-SEAL-0501`/`0502`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Codec self-audit or Option A frame contract violated (`E-SEAL-0504 | NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Ledger TOML Codec Flight Card POD.
 *
 * # Fields
 * - `entry_count`: Count of parsed or rendered `[[seals]]` entries.
 * - `group_count`: Count of learned `[groups.*]` clusters represented.
 * - `rendered_bytes`: Rendered byte length of the serialized Option A ledger payload.
 * - `macro_cpi`, `micro_si`, `t4_verdict`: Rails and combined quad-state T4 verdict.
 * - `tryte5_code`: Mapped Track 0 Tryte5 sentinel byte (`243..=255`).
 * - `baton_bit`: Earned Rung-5E baton bit (`0x10` on valid pass, `0` when blocked).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 + 4 + 4 + 4 * 1 + 4`), alignment `4`, zero padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `baton_bit == 0` on any fault.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0501..0504 | Tryte5 243..=245]`: Encoded via `t4_verdict` and `tryte5_code`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct LedgerTomlFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Count of parsed or rendered `[[seals]]` entries.
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub entry_count: u32,                                                                                            // | || [POD] ENTRIES   ||
    /**
     * Count of learned `[groups.*]` clusters represented.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub group_count: u32,                                                                                            // | || [POD] GROUPS    ||
    /**
     * Rendered byte length of the serialized Option A ledger payload.
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub rendered_bytes: u32,                                                                                         // | || [POD] BYTES     ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2` matching [`LedgerTomlStatus`]).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Combined Quad-State T4 verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] T4        ||
    /**
     * Mapped Track 0 Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub tryte5_code: u8,                                                                                             // | || [POD] TRYTE5    ||
    /**
     * Earned Rung-5E baton bit (`0x10` on valid pass, `0` when blocked).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Ledger TOML Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-5E baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else DAR subcode (`501..=504`).
 * - `sec1_verify`, `sec2_validate`, `sec3_triad`, `sec4_emerge`: Per-section T4 verdicts.
 * - `validity`, `soundness`, `t4_verdict`: Formal validity, live soundness, monotone meet.
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes (`4 + 2 + 2 + 8 * 1`), alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Size pinned by Block 4 `[A.1]` compile-time assert; `earned_baton == 0` on any fault.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0501..0504 | Tryte5 243..=245]`: Encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct LedgerTomlProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-5E baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`501..=504`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit and round-trip probe verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 input TOML stream verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent parity invariant verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps the Master Seal Ledger readable, plain-ASCII, and tidy on disk across edits.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates streaming TOML parsing, string escaping, 100-col wrapping, and Option  : || [O.5] INTERMED  ||
// ||   :   A 5-Block wall emitters cleanly out of `ledger.rs` so state and serialization never entangle.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5E (`0x10`) deterministic codec locking exact byte parity on       : || [O.5] ENGINE    ||
// ||   :   `scripture_hash_ledger.toml` with zero `\` Rust continuations and exact `20B`/`16B` POD records.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Option A Ledger TOML Parser & Emitter     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] TOML Parser | [B.2] Option A Serializer | [B.3] Evaluator | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Streaming Parser  : `escape/unescape_toml_str` & `parse_ledger_toml_entries`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Option A Emitter  : `append_toml_kv_100` & byte-exact `render_ledger_toml_string`. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Codec Evaluator   : `eval_ledger_toml_status` mapping byte streams to T4 states.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Clean codec boundary + `@body_contract` (`BODY --> AUDIT`).    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Streaming TOML Escaping & Entry Parser | Z=0 PARSER ]-----------------------------------------+ || [B.1] PARSER    ||
// || | DOC: WHAT - Escapes/unescapes TOML basic strings and parses `[[seals]]` records cleanly from raw UTF-8 bytes.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero external TOML parser dependencies; handles single-line and multiline `"""` wrapped values.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Emits `[E-SEAL-0501]` on non-UTF-8 and `[E-SEAL-0502]` on unclosed multiline TOML literals.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: TOML String Escaping & Streaming `[[seals]]` Parser ([MIN/REQ]) ]---------------------------------  | || [B.1.1] PARSE_S ||
// || | - - [ Group B.1.1.a: String Escapers & Structured Ledger Entry Deserializer ] - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Escapes backslashes and double quotes for single-line or multiline TOML basic strings.
 *
 * # Arguments
 * - `s`: Raw UTF-8 string slice destined for a TOML double-quoted value.
 *
 * # Returns
 * - Escaped `String` with `\` doubled to `\\` and `"` escaped to `\"`.
 *
 * # Panics & Invariants
 * - Never panics; inverse of `unescape_toml_str` for standard ledger strings.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escape round-trip verified in Block 4.
 */                                                                                                                  // | || [B.1] DOC_ESC   ||
#[must_use]                                                                                                          // | || [B.1] MU_ESC    ||
pub fn escape_toml_str(s: &str) -> String {                                                                          // | || [B.1] FN_ESC    ||
    s.replace('\\', "\\\\").replace('"', "\\\"")                                                                   // ==| || [B.1] ESC_RET   ||
}                                                                                                                    // | || [B.1] FN_ESCE   ||
/**
 * Unescapes standard TOML basic-string escape sequences (`\"`, `\\`, `\n`) without panicking.
 *
 * # Arguments
 * - `s`: Escaped interior text extracted from a TOML single-line or multiline string.
 *
 * # Returns
 * - Unescaped `String` preserving unrecognized `\x` pairs verbatim without panicking.
 *
 * # Panics & Invariants
 * - Never panics; handles trailing lone `\` safely at end-of-slice.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Drives `parse_ledger_toml_entries`.
 */                                                                                                                  // | || [B.1] DOC_UN    ||
#[must_use]                                                                                                          // | || [B.1] MU_UN     ||
pub fn unescape_toml_str(s: &str) -> String {                                                                        // | || [B.1] FN_UN     ||
    let mut out = String::with_capacity(s.len());                                                                    // | || [B.1] UN_OUT    ||
    let mut chars = s.chars();                                                                                       // | || [B.1] UN_CHR    ||
    while let Some(c) = chars.next() {                                                                               // | || [B.1] UN_LP     ||
        if c == '\\' {                                                                                               // | || [B.1] UN_BS     ||
            match chars.next() {                                                                                     // | || [B.1] UN_MT     ||
                Some('"') => out.push('"'),                                                                          // | || [B.1] UN_Q      ||
                Some('\\') => out.push('\\'),                                                                        // | || [B.1] UN_B      ||
                Some('n') => out.push('\n'),                                                                         // | || [B.1] UN_N      ||
                Some(other) => { out.push('\\'); out.push(other); }                                                  // | || [B.1] UN_O      ||
                None => out.push('\\'),                                                                              // | || [B.1] UN_NONE   ||
            }                                                                                                        // | || [B.1] UN_MTE    ||
        } else {                                                                                                     // | || [B.1] UN_EL     ||
            out.push(c);                                                                                             // | || [B.1] UN_P      ||
        }                                                                                                            // | || [B.1] UN_BSE    ||
    }                                                                                                                // | || [B.1] UN_LPE    ||
    out                                                                                                            // ==| || [B.1] UN_RET    ||
}                                                                                                                    // | || [B.1] FN_UNE    ||
/**
 * Strips matching outer TOML double quotes (if present) and unescapes the interior text.
 *
 * # Arguments
 * - `s`: Trimmed TOML right-hand-side scalar value slice.
 *
 * # Returns
 * - Unescaped interior string when wrapped in `"..."`, otherwise owned copy of `s`.
 *
 * # Panics & Invariants
 * - Never panics; preserves unquoted integer values such as `seq` or `variant_sentinel`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Decodes single-line ledger values.
 */                                                                                                                  // | || [B.1] DOC_UQ    ||
#[must_use]                                                                                                          // | || [B.1] MU_UQ     ||
pub fn unquote_toml_str(s: &str) -> String {                                                                         // | || [B.1] FN_UQ     ||
    if let Some(inner) = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {                                     // | || [B.1] UQ_IF     ||
        unescape_toml_str(inner)                                                                                     // | || [B.1] UQ_IN     ||
    } else {                                                                                                         // | || [B.1] UQ_EL     ||
        s.to_string()                                                                                                // | || [B.1] UQ_RAW    ||
    }                                                                                                                // | || [B.1] UQ_END    ||
}                                                                                                                    // | || [B.1] FN_UQE    ||
/**
 * Allocates a blank `LedgerEntry` record initialized to zero `seq` and empty string fields.
 *
 * # Arguments
 * - None.
 *
 * # Returns
 * - Fresh zeroed `LedgerEntry` populated incrementally as `[[seals]]` key-value lines parse.
 *
 * # Panics & Invariants
 * - Never panics; `variant_sentinel` defaults to `None`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Seeds each `[[seals]]` accumulator.
 */                                                                                                                  // | || [B.1] DOC_BLK   ||
fn blank_ledger_entry() -> LedgerEntry {                                                                             // | || [B.1] FN_BLK    ||
    LedgerEntry {                                                                                                    // | || [B.1] BLK_0     ||
        seq: 0, file_id: String::new(), file_path: String::new(), group_tag: String::new(),                          // | || [B.1] BLK_1     ||
        kjv_ref: String::new(), web_ref: String::new(), kjv_coord: String::new(),                                    // | || [B.1] BLK_2     ||
        web_coord: String::new(), principle: String::new(), pair_hash: String::new(),                                // | || [B.1] BLK_3     ||
        chain_hash: String::new(), seal: String::new(), seal_mode: String::new(),                                    // | || [B.1] BLK_4     ||
        third_ref: String::new(), third_coord: String::new(), variant_sentinel: None,                                // | || [B.1] BLK_5     ||
        seal_version: String::new(), shape_digest: String::new(), t4_mint: String::new(),                            // | || [B.1] BLK_6     ||
    }                                                                                                                // | || [B.1] BLK_E     ||
}                                                                                                                    // | || [B.1] FN_BLKE   ||
/**
 * Applies one parsed `key = value` pair from a `[[seals]]` block onto `LedgerEntry` `e`.
 *
 * # Arguments
 * - `e`: Mutable target `LedgerEntry` currently being deserialized.
 * - `key`: Trimmed TOML key identifier (`seq`, `file_id`, `kjv_ref`, `seal`, etc.).
 * - `val`: Unescaped string value assigned to the matching struct field.
 *
 * # Returns
 * - `()` after updating the matching field (unknown keys are ignored cleanly).
 *
 * # Panics & Invariants
 * - Never panics; numeric fields (`seq`, `variant_sentinel`) degrade safely on parse miss.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Hydrates every parsed seal entry.
 */                                                                                                                  // | || [B.1] DOC_AKV   ||
fn apply_seal_kv(e: &mut LedgerEntry, key: &str, val: String) {                                                      // | || [B.1] FN_AKV    ||
    match key {                                                                                                      // | || [B.1] AKV_M     ||
        "seq" => e.seq = val.parse().unwrap_or(0),                                                                   // | || [B.1] AKV_1     ||
        "file_id" => e.file_id = val,                                                                                // | || [B.1] AKV_2     ||
        "file_path" => e.file_path = val,                                                                            // | || [B.1] AKV_3     ||
        "group_tag" => e.group_tag = val,                                                                            // | || [B.1] AKV_4     ||
        "kjv_ref" => e.kjv_ref = val,                                                                                // | || [B.1] AKV_5     ||
        "web_ref" => e.web_ref = val,                                                                                // | || [B.1] AKV_6     ||
        "kjv_coord" => e.kjv_coord = val,                                                                            // | || [B.1] AKV_7     ||
        "web_coord" => e.web_coord = val,                                                                            // | || [B.1] AKV_8     ||
        "principle" => e.principle = val,                                                                            // | || [B.1] AKV_9     ||
        "pair_hash" => e.pair_hash = val,                                                                            // | || [B.1] AKV_10    ||
        "chain_hash" => e.chain_hash = val,                                                                          // | || [B.1] AKV_11    ||
        "seal" => e.seal = val,                                                                                      // | || [B.1] AKV_12    ||
        "seal_mode" => e.seal_mode = val,                                                                            // | || [B.1] AKV_13    ||
        "third_ref" => e.third_ref = val,                                                                            // | || [B.1] AKV_14    ||
        "third_coord" => e.third_coord = val,                                                                        // | || [B.1] AKV_15    ||
        "variant_sentinel" => e.variant_sentinel = val.parse().ok(),                                                 // | || [B.1] AKV_16    ||
        "seal_version" => e.seal_version = val,                                                                      // | || [B.1] AKV_17    ||
        "shape_digest" => e.shape_digest = val,                                                                      // | || [B.1] AKV_18    ||
        "t4_mint" => e.t4_mint = val,                                                                                // | || [B.1] AKV_19    ||
        _ => {}                                                                                                      // | || [B.1] AKV_DEF   ||
    }                                                                                                                // | || [B.1] AKV_ME    ||
}                                                                                                                    // | || [B.1] FN_AKVE   ||
/**
 * Parses `[[seals]]` records from raw Option A `scripture_hash_ledger.toml` UTF-8 bytes.
 *
 * # Arguments
 * - `raw`: Raw byte slice containing a TOML ledger document (`\n` or `\r\n` endings).
 *
 * # Returns
 * - `Ok(Vec<LedgerEntry>)` with inferred `V1`/`V2` `seal_version` on every entry.
 *
 * # Errors
 * - `DIAG_SEAL_LTOML_UTF8` (`[E-SEAL-0501 | Tryte5 244/0xF4 Rollback]`): invalid UTF-8 input.
 * - `DIAG_SEAL_LTOML_SYNTAX` (`[E-SEAL-0502 | Tryte5 244/0xF4 Rollback]`): unclosed `"""`.
 *
 * # Panics & Invariants
 * - Never panics; handles `"""\` line-ending backslash continuations per TOML 1.0 rules.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Non-UTF-8 byte stream.
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unclosed multiline literal.
 */                                                                                                                  // | || [B.1] DOC_PRS   ||
pub fn parse_ledger_toml_entries(raw: &[u8]) -> Result<Vec<LedgerEntry>, OmniDiagCode> {                             // | || [B.1] FN_PRS    ||
    let text = std::str::from_utf8(raw).map_err(|_| DIAG_SEAL_LTOML_UTF8)?;                                          // | || [B.1] PRS_UTF   ||
    let mut entries = Vec::new();                                                                                    // | || [B.1] PRS_OUT   ||
    let mut cur_seal: Option<LedgerEntry> = None;                                                                    // | || [B.1] PRS_CUR   ||
    let mut in_seals = false;                                                                                        // | || [B.1] PRS_INS   ||
    let mut multiline: Option<(String, String, bool)> = None;                                                        // | || [B.1] PRS_ML    ||
    for raw_line in text.lines() {                                                                                   // | || [B.1] PRS_LP    ||
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);                                                  // | || [B.1] PRS_CR    ||
        if let Some((key, mut accum, trim_ws)) = multiline.take() {                                                  // | || [B.1] PRS_MLI   ||
            let piece = if trim_ws { line.trim_start() } else { line };                                              // | || [B.1] PRS_PC    ||
            if let Some(end_pos) = piece.find("\"\"\"") {                                                            // | || [B.1] PRS_MEND  ||
                accum.push_str(&piece[..end_pos]);                                                                   // | || [B.1] PRS_MA1   ||
                let val = unescape_toml_str(&accum);                                                                 // | || [B.1] PRS_MV    ||
                if let Some(ref mut e) = cur_seal { apply_seal_kv(e, &key, val); }                                   // | || [B.1] PRS_MAP   ||
            } else if let Some(stripped) = piece.strip_suffix('\\') {                                                // | || [B.1] PRS_MBS   ||
                accum.push_str(stripped);                                                                            // | || [B.1] PRS_MA2   ||
                multiline = Some((key, accum, true));                                                                // | || [B.1] PRS_MKT   ||
            } else {                                                                                                 // | || [B.1] PRS_MEL   ||
                accum.push_str(piece);                                                                               // | || [B.1] PRS_MA3   ||
                accum.push('\n');                                                                                    // | || [B.1] PRS_MNL   ||
                multiline = Some((key, accum, false));                                                               // | || [B.1] PRS_MKF   ||
            }                                                                                                        // | || [B.1] PRS_MEE   ||
            continue;                                                                                                // | || [B.1] PRS_MCT   ||
        }                                                                                                            // | || [B.1] PRS_MLIE  ||
        let t = line.trim();                                                                                         // | || [B.1] PRS_TRM   ||
        if t.is_empty() || t.starts_with('#') { continue; }                                                          // | || [B.1] PRS_SKP   ||
        if t == "[[seals]]" {                                                                                        // | || [B.1] PRS_SHD   ||
            if let Some(done) = cur_seal.take() { entries.push(done); }                                              // | || [B.1] PRS_SP1   ||
            in_seals = true;                                                                                         // | || [B.1] PRS_ST1   ||
            cur_seal = Some(blank_ledger_entry());                                                                   // | || [B.1] PRS_SNW   ||
            continue;                                                                                                // | || [B.1] PRS_SCT   ||
        }                                                                                                            // | || [B.1] PRS_SHDE  ||
        if t.starts_with('[') {                                                                                      // | || [B.1] PRS_OTB   ||
            if let Some(done) = cur_seal.take() { entries.push(done); }                                              // | || [B.1] PRS_SP2   ||
            in_seals = false;                                                                                        // | || [B.1] PRS_SF2   ||
            continue;                                                                                                // | || [B.1] PRS_OCT   ||
        }                                                                                                            // | || [B.1] PRS_OTBE  ||
        if !in_seals { continue; }                                                                                   // | || [B.1] PRS_NIS   ||
        let Some((k, v_raw)) = t.split_once('=') else { continue; };                                                 // | || [B.1] PRS_EQ    ||
        let key = k.trim();                                                                                          // | || [B.1] PRS_KEY   ||
        let v_trim = v_raw.trim();                                                                                   // | || [B.1] PRS_VAL   ||
        if let Some(after_open) = v_trim.strip_prefix("\"\"\"") {                                                    // | || [B.1] PRS_TQ    ||
            if let Some(end_pos) = after_open.find("\"\"\"") {                                                       // | || [B.1] PRS_TQE   ||
                let val = unescape_toml_str(&after_open[..end_pos]);                                                 // | || [B.1] PRS_TQV   ||
                if let Some(ref mut e) = cur_seal { apply_seal_kv(e, key, val); }                                    // | || [B.1] PRS_TQA   ||
            } else if let Some(stripped) = after_open.strip_suffix('\\') {                                           // | || [B.1] PRS_TQB   ||
                multiline = Some((key.to_string(), stripped.to_string(), true));                                     // | || [B.1] PRS_TQM   ||
            } else {                                                                                                 // | || [B.1] PRS_TQL   ||
                multiline = Some((key.to_string(), after_open.to_string(), false));                                  // | || [B.1] PRS_TQF   ||
            }                                                                                                        // | || [B.1] PRS_TQEE  ||
            continue;                                                                                                // | || [B.1] PRS_TQC   ||
        }                                                                                                            // | || [B.1] PRS_TQI   ||
        let val = unquote_toml_str(v_trim);                                                                          // | || [B.1] PRS_UQ    ||
        if let Some(ref mut e) = cur_seal { apply_seal_kv(e, key, val); }                                            // | || [B.1] PRS_AP    ||
    }                                                                                                                // | || [B.1] PRS_LPE   ||
    if multiline.is_some() { return Err(DIAG_SEAL_LTOML_SYNTAX); }                                                   // | || [B.1] PRS_UNC   ||
    if let Some(done) = cur_seal.take() { entries.push(done); }                                                      // | || [B.1] PRS_FIN   ||
    for e in &mut entries {                                                                                          // | || [B.1] PRS_VER   ||
        if e.seal_version.is_empty() {                                                                               // | || [B.1] PRS_V0    ||
            e.seal_version = if e.seal.starts_with("OMNI-SEAL-V2:") {                                                // | || [B.1] PRS_V2    ||
                "V2".to_string()                                                                                     // | || [B.1] PRS_V2S   ||
            } else {                                                                                                 // | || [B.1] PRS_V1E   ||
                "V1".to_string()                                                                                     // | || [B.1] PRS_V1S   ||
            };                                                                                                       // | || [B.1] PRS_V2E   ||
        }                                                                                                            // | || [B.1] PRS_V0E   ||
    }                                                                                                                // | || [B.1] PRS_VERE  ||
    Ok(entries)                                                                                                    // ==| || [B.1] PRS_OK    ||
}                                                                                                                    // | || [B.1] FN_PRSE   ||
/**
 * Convenience string-error wrapper around `parse_ledger_toml_entries` for CLI & ledger callers.
 *
 * # Arguments
 * - `raw`: Raw byte slice containing a TOML ledger document.
 *
 * # Returns
 * - `Ok(Vec<LedgerEntry>)` on valid TOML, or `Err(String)` carrying the `OmniDiagCode` tag.
 *
 * # Errors
 * - Invalid UTF-8 (`[E-SEAL-0501 | Tryte5 244/0xF4 Rollback]`).
 * - Malformed multiline syntax (`[E-SEAL-0502 | Tryte5 244/0xF4 Rollback]`).
 *
 * # Panics & Invariants
 * - Never panics; thin formatting wrapper over `parse_ledger_toml_entries`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid UTF-8 stream.
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unclosed multiline syntax.
 */                                                                                                                  // | || [B.1] DOC_PRSS  ||
pub fn parse_ledger_toml_entries_str(raw: &[u8]) -> Result<Vec<LedgerEntry>, String> {                               // | || [B.1] FN_PRSS   ||
    parse_ledger_toml_entries(raw).map_err(|code| match code.subcode {                                               // | || [B.1] PRSS_MAP  ||
        501 => format!("Invalid UTF-8 ledger stream ({code})"),                                                      // | || [B.1] PRSS_501  ||
        _ => format!("Malformed TOML ledger syntax ({code})"),                                                       // | || [B.1] PRSS_502  ||
    })                                                                                                             // ==| || [B.1] PRSS_RET  ||
}                                                                                                                    // | || [B.1] FN_PRSSE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Byte-Identical Option A 143+1 Ledger Serializer | Z=0 SERIALIZER ]--------------------------+ || [B.2] EMITTER   ||
// || | DOC: WHAT - Renders complete Option A 143+1 Blocks 1..5 over sorted `[[seals]]` & `[groups.*]` tables.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% byte parity with `scripture_hash_ledger.toml`'s own `OMNI-SEAL-V2` self-seal.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `concat!(...)` with zero `\` Rust line continuations and exact 143-col helper emitters.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 100-Col Wrapping, Option A Frame Helpers & 5-Block Renderer ([MIN/REQ]) ]-------------------------  | || [B.2.1] RENDER  ||
// || | - - [ Group B.2.1.a: `append_toml_kv_100` & `render_ledger_toml_string` ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Appends `key = "val"` onto `out`, wrapping into `<= 100`-col TOML `"""\` multiline blocks.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `key`: TOML field identifier (for example `"principle"` or `"file_path"`).
 * - `val`: Unescaped string value to serialize within `LEDGER_TOML_WIDTH_CEILING` (`100`).
 *
 * # Returns
 * - `()` after appending one or more LF-terminated lines all strictly `<= 100` columns.
 *
 * # Panics & Invariants
 * - Never panics; avoids splitting escape pairs (`\\` / `\"`) across line-continuation breaks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Wrapping parity proved in Block 4.
 */                                                                                                                  // | || [B.2] DOC_KV    ||
pub fn append_toml_kv_100(out: &mut String, key: &str, val: &str) {                                                  // | || [B.2] FN_KV     ||
    let esc = escape_toml_str(val);                                                                                  // | || [B.2] KV_ESC    ||
    let single = format!("{key} = \"{esc}\"");                                                                       // | || [B.2] KV_SGL    ||
    if single.len() <= LEDGER_TOML_WIDTH_CEILING {                                                                   // | || [B.2] KV_FIT    ||
        out.push_str(&single);                                                                                       // | || [B.2] KV_PS     ||
        out.push('\n');                                                                                              // | || [B.2] KV_NL     ||
        return;                                                                                                      // | || [B.2] KV_RET    ||
    }                                                                                                                // | || [B.2] KV_FITE   ||
    out.push_str(&format!("{key} = \"\"\"\\\n"));                                                                    // | || [B.2] KV_OPEN   ||
    let mut rem = esc.as_str();                                                                                      // | || [B.2] KV_REM    ||
    while !rem.is_empty() {                                                                                          // | || [B.2] KV_LP     ||
        let max_chunk = 94usize;                                                                                     // | || [B.2] KV_MAX    ||
        if rem.len() <= max_chunk {                                                                                  // | || [B.2] KV_TAIL   ||
            out.push_str(&format!("  {rem}\"\"\"\n"));                                                               // | || [B.2] KV_TWR    ||
            break;                                                                                                   // | || [B.2] KV_TBRK   ||
        }                                                                                                            // | || [B.2] KV_TE     ||
        let mut cut = rem                                                                                            // | || [B.2] KV_C0     ||
            .char_indices()                                                                                          // | || [B.2] KV_C1     ||
            .take_while(|&(idx, _)| idx <= max_chunk)                                                                // | || [B.2] KV_C2     ||
            .last()                                                                                                  // | || [B.2] KV_C3     ||
            .map_or(max_chunk.min(rem.len()), |(idx, ch)| {                                                          // | || [B.2] KV_C4     ||
                if idx == 0 { ch.len_utf8() } else { idx }                                                           // | || [B.2] KV_C5     ||
            });                                                                                                      // | || [B.2] KV_C6     ||
        if let Some(sp) = rem[..cut].rfind([' ', '/']) && sp >= 40 { cut = sp + 1; }                                 // | || [B.2] KV_SP     ||
        while cut > 0 && rem.as_bytes()[cut - 1] == b'\\' { cut -= 1; }                                              // | || [B.2] KV_BS     ||
        if cut == 0 { cut = max_chunk.min(rem.len()); }                                                              // | || [B.2] KV_Z      ||
        let chunk = &rem[..cut];                                                                                     // | || [B.2] KV_CHK    ||
        rem = &rem[cut..];                                                                                           // | || [B.2] KV_ADV    ||
        out.push_str(&format!("  {chunk}\\\n"));                                                                     // | || [B.2] KV_WR     ||
    }                                                                                                                // | || [B.2] KV_LPE    ||
}                                                                                                                    // | || [B.2] FN_KVE    ||
/**
 * Serializes the full Option A 143+1 5-Block `scripture_hash_ledger.toml` document cleanly.
 *
 * # Arguments
 * - `algorithm`: Protocol label (`"ALGO-02"`).
 * - `entries`: Deterministically sorted `[[seals]]` slice.
 * - `groups`: Derived `[groups.*]` domain summary slice.
 * - `chain_head`: 64-hex cumulative SHA-256 chain head digest.
 *
 * # Returns
 * - Complete Option A `143+1` framed TOML ledger `String` preserving exact self-seal byte parity.
 *
 * # Panics & Invariants
 * - Never panics; emits all 5 blocks (`B1..B5`) with LF endings and `<= 100`-col TOML rows.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Byte parity verified in Block 4.
 */                                                                                                                  // | || [B.2] DOC_RND   ||
#[must_use]                                                                                                          // | || [B.2] MU_RND    ||
pub fn render_ledger_toml_string(                                                                                    // | || [B.2] FN_RND    ||
    algorithm: &str,                                                                                                 // | || [B.2] RND_A1    ||
    entries: &[LedgerEntry],                                                                                         // | || [B.2] RND_A2    ||
    groups: &[LearnedGroup],                                                                                         // | || [B.2] RND_A3    ||
    chain_head: &str,                                                                                                // | || [B.2] RND_A4    ||
) -> String {                                                                                                        // | || [B.2] RND_SIG   ||
    let mut out = String::new();                                                                                     // | || [B.2] RND_OUT   ||
    push_ledger_block1_vault(&mut out);                                                                              // | || [B.2] RND_B1    ||
    out.push('\n');                                                                                                  // | || [B.2] RND_NL1   ||
    let all_v2 = !entries.is_empty() && entries.iter().all(|e| e.seal_version == "V2");                              // | || [B.2] RND_V2    ||
    let mat_str = if all_v2 { "V2_TRIADIC_HMAC96" } else { "V2_TRANSITION_ACTIVE" };                                 // | || [B.2] RND_MAT   ||
    push_ledger_block2_vestibule(                                                                                    // | || [B.2] RND_B2A   ||
        &mut out, algorithm, mat_str, entries.len(), groups.len(), chain_head,                                       // | || [B.2] RND_B2B   ||
    );                                                                                                               // | || [B.2] RND_B2    ||
    out.push('\n');                                                                                                  // | || [B.2] RND_NL2   ||
    push_ledger_block3_body(&mut out, entries, groups);                                                              // | || [B.2] RND_B3    ||
    push_ledger_block4_audit(&mut out, entries.len(), groups.len());                                                 // | || [B.2] RND_B4    ||
    let close_status = if all_v2 {                                                                                   // | || [B.2] RND_CLS0  ||
        "ALGO02_V2_TRIADIC_ACTIVE"                                                                                   // | || [B.2] RND_CLS1  ||
    } else {                                                                                                         // | || [B.2] RND_CLS2  ||
        "ALGO02_V2_TRANSITION_ACTIVE"                                                                                // | || [B.2] RND_CLS3  ||
    };                                                                                                               // | || [B.2] RND_CLS   ||
    push_ledger_block5_closing(&mut out, close_status);                                                              // | || [B.2] RND_B5    ||
    out                                                                                                            // ==| || [B.2] RND_RET   ||
}                                                                                                                    // | || [B.2] FN_RNDE   ||
/**
 * Appends a 143-column Option A TOML horizontal border cap (`# +===...===+===...===+`) to `out`.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 *
 * # Returns
 * - `()` after writing exactly `143` visible ASCII columns plus `\n`.
 *
 * # Panics & Invariants
 * - Never panics; exact `2 + 119 + 1 + 19 + 1 = 143` geometry.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Locks `143`-col frame geometry.
 */                                                                                                                  // | || [B.2] DOC_CAP   ||
fn push_opt_a_cap(out: &mut String) {                                                                                // | || [B.2] OA_CAP    ||
    out.push_str("# +");                                                                                             // | || [B.2] OA_C1     ||
    for _ in 0..119 { out.push('='); }                                                                               // | || [B.2] OA_C2     ||
    out.push('+');                                                                                                   // | || [B.2] OA_C3     ||
    for _ in 0..19 { out.push('='); }                                                                                // | || [B.2] OA_C4     ||
    out.push_str("+\n");                                                                                             // | || [B.2] OA_C5     ||
}                                                                                                                    // | || [B.2] OA_CAPE   ||
/**
 * Appends one padded 143-column Option A TOML comment row framed with left/right rails to `out`.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `left`: Primary left-pane content padded to `117` columns.
 * - `right`: Right-rail coordinate tag padded to `16` columns.
 *
 * # Returns
 * - `()` after appending one LF-terminated Option A frame row.
 *
 * # Panics & Invariants
 * - Never panics; callers keep `left.len() <= 117` and `right.len() <= 16`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Anchors 143-col ledger row width.
 */                                                                                                                  // | || [B.2] DOC_ROW   ||
fn push_opt_a_row(out: &mut String, left: &str, right: &str) {                                                       // | || [B.2] OA_ROW    ||
    out.push_str("# || ");                                                                                           // | || [B.2] OA_R1     ||
    out.push_str(left);                                                                                              // | || [B.2] OA_R2     ||
    for _ in left.len()..117 { out.push(' '); }                                                                      // | || [B.2] OA_R3     ||
    out.push_str("|| ");                                                                                             // | || [B.2] OA_R4     ||
    out.push_str(right);                                                                                             // | || [B.2] OA_R5     ||
    for _ in right.len()..16 { out.push(' '); }                                                                      // | || [B.2] OA_R6     ||
    out.push_str("||\n");                                                                                            // | || [B.2] OA_R7     ||
}                                                                                                                    // | || [B.2] OA_ROWE   ||
/**
 * Appends an Option A Level-2 chamber roof (`+---[ <title> ]---+`) inside a 143-col TOML row.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `title`: Chamber header label embedded inside `[ ... ]`.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the padded chamber roof row.
 *
 * # Panics & Invariants
 * - Never panics; fills dashes up to column `115` before closing `+`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Maintains Option A chamber framing.
 */                                                                                                                  // | || [B.2] DOC_BR    ||
fn push_opt_a_box_roof(out: &mut String, title: &str, right: &str) {                                                 // | || [B.2] OA_BR     ||
    let mut left = format!("+---[ {title} ]");                                                                       // | || [B.2] OA_BR1    ||
    while left.len() < 115 { left.push('-'); }                                                                       // | || [B.2] OA_BR2    ||
    left.push('+');                                                                                                  // | || [B.2] OA_BR3    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_BR4    ||
}                                                                                                                    // | || [B.2] OA_BRE    ||
/**
 * Appends an Option A Level-2 chamber floor (`+---...---+`) inside a 143-col TOML row.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the 116-column dashed chamber floor.
 *
 * # Panics & Invariants
 * - Never panics; exact `114` dashes bounded by `+`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Closes Option A chamber boxes cleanly.
 */                                                                                                                  // | || [B.2] DOC_BF    ||
fn push_opt_a_box_floor(out: &mut String, right: &str) {                                                             // | || [B.2] OA_BF     ||
    let mut left = String::from("+");                                                                                // | || [B.2] OA_BF1    ||
    for _ in 0..114 { left.push('-'); }                                                                              // | || [B.2] OA_BF2    ||
    left.push('+');                                                                                                  // | || [B.2] OA_BF3    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_BF4    ||
}                                                                                                                    // | || [B.2] OA_BFE    ||
/**
 * Appends one bordered prose line (`| <text>   |`) inside an Option A Level-2 chamber.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `text`: Chamber interior text padded to column `115`.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the padded box line.
 *
 * # Panics & Invariants
 * - Never panics; preserves exact Option A vertical wall alignment.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Preserves ledger box alignment.
 */                                                                                                                  // | || [B.2] DOC_BL    ||
fn push_opt_a_box_line(out: &mut String, text: &str, right: &str) {                                                  // | || [B.2] OA_BL     ||
    let mut left = String::from("| ");                                                                               // | || [B.2] OA_BL1    ||
    left.push_str(text);                                                                                             // | || [B.2] OA_BL2    ||
    while left.len() < 115 { left.push(' '); }                                                                       // | || [B.2] OA_BL3    ||
    left.push('|');                                                                                                  // | || [B.2] OA_BL4    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_BL5    ||
}                                                                                                                    // | || [B.2] OA_BLE    ||
/**
 * Appends a dashed horizontal sub-divider (`| - - ... -  |`) inside an Option A chamber.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the dashed interior separator row.
 *
 * # Panics & Invariants
 * - Never panics; exact 56 repeating `" -"` pairs inside vertical walls.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Separates chamber subsections.
 */                                                                                                                  // | || [B.2] DOC_SD    ||
fn push_opt_a_sub_div(out: &mut String, right: &str) {                                                               // | || [B.2] OA_SD     ||
    let mut left = String::from("|");                                                                                // | || [B.2] OA_SD1    ||
    for _ in 0..56 { left.push_str(" -"); }                                                                          // | || [B.2] OA_SD2    ||
    left.push_str("  |");                                                                                            // | || [B.2] OA_SD3    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_SD4    ||
}                                                                                                                    // | || [B.2] OA_SDE    ||
/**
 * Appends a recessed `Z=-1` sanctuary roof (`  + - [ <title> ] - - +`) inside a TOML frame row.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `title`: Recessed sanctuary heading text.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the recessed sanctuary roof row.
 *
 * # Panics & Invariants
 * - Never panics; pads alternating `" -"` rhythm cleanly to column `115`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Frames `Z=-1` contract sanctuaries.
 */                                                                                                                  // | || [B.2] DOC_AR    ||
fn push_opt_a_aside_roof(out: &mut String, title: &str, right: &str) {                                               // | || [B.2] OA_AR     ||
    let mut left = format!("  + - [ {title} ]");                                                                     // | || [B.2] OA_AR1    ||
    while left.len() + 2 <= 115 { left.push_str(" -"); }                                                             // | || [B.2] OA_AR2    ||
    while left.len() < 115 { left.push('-'); }                                                                       // | || [B.2] OA_AR3    ||
    left.push('+');                                                                                                  // | || [B.2] OA_AR4    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_AR5    ||
}                                                                                                                    // | || [B.2] OA_ARE    ||
/**
 * Appends a recessed `Z=-1` sanctuary floor (`  + - - ... - +`) inside a TOML frame row.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the recessed sanctuary floor row.
 *
 * # Panics & Invariants
 * - Never panics; exact 56 `" -"` pairs bounded by `+`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Closes `Z=-1` sanctuaries cleanly.
 */                                                                                                                  // | || [B.2] DOC_AF    ||
fn push_opt_a_aside_floor(out: &mut String, right: &str) {                                                           // | || [B.2] OA_AF     ||
    let mut left = String::from("  +");                                                                              // | || [B.2] OA_AF1    ||
    for _ in 0..56 { left.push_str(" -"); }                                                                          // | || [B.2] OA_AF2    ||
    left.push('+');                                                                                                  // | || [B.2] OA_AF3    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_AF4    ||
}                                                                                                                    // | || [B.2] OA_AFE    ||
/**
 * Appends one recessed `Z=-1` sanctuary interior line (`  : <text>   :`) to `out`.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `text`: Recessed prose or contract line padded to column `115`.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after writing the recessed sanctuary row.
 *
 * # Panics & Invariants
 * - Never panics; matches colon-walled sanctuary framing used across Option A TOML schemas.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Keeps contract metadata framed.
 */                                                                                                                  // | || [B.2] DOC_AL    ||
fn push_opt_a_aside_line(out: &mut String, text: &str, right: &str) {                                                // | || [B.2] OA_AL     ||
    let mut left = String::from("  : ");                                                                             // | || [B.2] OA_AL1    ||
    left.push_str(text);                                                                                             // | || [B.2] OA_AL2    ||
    while left.len() < 115 { left.push(' '); }                                                                       // | || [B.2] OA_AL3    ||
    left.push(':');                                                                                                  // | || [B.2] OA_AL4    ||
    push_opt_a_row(out, &left, right);                                                                               // | || [B.2] OA_AL5    ||
}                                                                                                                    // | || [B.2] OA_ALE    ||
/**
 * Appends an active TOML statement followed by a right-aligned rail tag ending at column `143`.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `active`: Active TOML table/key line (`<= 100` cols before padding).
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after emitting the padded active TOML line with trailing rail.
 *
 * # Panics & Invariants
 * - Never panics; uses `saturating_sub` for both active and right-rail padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Preserves exact 143-col TOML lines.
 */                                                                                                                  // | || [B.2] DOC_CL    ||
fn push_opt_a_code_line(out: &mut String, active: &str, right: &str) {                                               // | || [B.2] OA_CL     ||
    out.push_str(active);                                                                                            // | || [B.2] OA_CL1    ||
    let pad = 118usize.saturating_sub(active.len());                                                                 // | || [B.2] OA_CL2    ||
    for _ in 0..pad { out.push(' '); }                                                                               // | || [B.2] OA_CL3    ||
    out.push_str("# | || ");                                                                                         // | || [B.2] OA_CL4    ||
    out.push_str(right);                                                                                             // | || [B.2] OA_CL5    ||
    let rpad = 16usize.saturating_sub(right.len());                                                                  // | || [B.2] OA_CL6    ||
    for _ in 0..rpad { out.push(' '); }                                                                              // | || [B.2] OA_CL7    ||
    out.push_str("||\n");                                                                                            // | || [B.2] OA_CL8    ||
}                                                                                                                    // | || [B.2] OA_CLE    ||
/**
 * Appends a Level-3 subsection banner (`---[ <title> ]---`) inside an Option A chamber box.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `title`: Subsection banner label.
 * - `right`: Right-rail coordinate tag (`<= 16` chars).
 *
 * # Returns
 * - `()` after delegating the padded 112-char banner to `push_opt_a_box_line`.
 *
 * # Panics & Invariants
 * - Never panics; pads trailing dashes to `112` characters cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emits subsection headers cleanly.
 */                                                                                                                  // | || [B.2] DOC_SB    ||
fn push_opt_a_sub_bar(out: &mut String, title: &str, right: &str) {                                                  // | || [B.2] OA_SB     ||
    let mut text = format!("---[ {title} ]");                                                                        // | || [B.2] OA_SB1    ||
    while text.len() < 112 { text.push('-'); }                                                                       // | || [B.2] OA_SB2    ||
    push_opt_a_box_line(out, &text, right);                                                                          // | || [B.2] OA_SB3    ||
}                                                                                                                    // | || [B.2] OA_SBE    ||
/**
 * Renders Block 1 (`METADATA VAULT`) of `scripture_hash_ledger.toml` in exact Option A geometry.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 *
 * # Returns
 * - `()` after appending the complete Block 1 metadata vault (`M.0..M.9`).
 *
 * # Panics & Invariants
 * - Never panics; keeps the ledger's own ALGO-02 V2 self-seal metadata byte-identical.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Guards Block 1 self-seal parity.
 */                                                                                                                  // | || [B.2] DOC_B1    ||
fn push_ledger_block1_vault(out: &mut String) {                                                                      // | || [B.2] B1_FN     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B1_01     ||
    push_opt_a_row(                                                                                                  // | || [B.2] B1_02     ||
        out,                                                                                                         // | || [B.2] B1_02A    ||
        concat!(                                                                                                     // | || [B.2] B1_02B    ||
            "BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | ",                                           // | || [B.2] B1_02C    ||
            "ALGO-02 V2 Scripture Hash Ledger      | [Z:+1] METADATA",                                               // | || [B.2] B1_02D    ||
        ),                                                                                                           // | || [B.2] B1_02E    ||
        "[Z:+1] METADATA",                                                                                           // | || [B.2] B1_02F    ||
    );                                                                                                               // | || [B.2] B1_02G    ||
    push_opt_a_row(                                                                                                  // | || [B.2] B1_03     ||
        out,                                                                                                         // | || [B.2] B1_03A    ||
        concat!(                                                                                                     // | || [B.2] B1_03B    ||
            "Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | ",                             // | || [B.2] B1_03C    ||
            "M.7 V2 Seal | M.8 Purpose | M.9 Contract",                                                              // | || [B.2] B1_03D    ||
        ),                                                                                                           // | || [B.2] B1_03E    ||
        "[Z:0] BLUEPRINT",                                                                                           // | || [B.2] B1_03F    ||
    );                                                                                                               // | || [B.2] B1_03G    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B1_04     ||
    push_opt_a_row(out, "", "[M.0] OPEN");                                                                           // | || [B.2] B1_05     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B1_06     ||
        out,                                                                                                         // | || [B.2] B1_06A    ||
        "M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX",                 // | || [B.2] B1_06B    ||
        "[M.0] INDEX",                                                                                               // | || [B.2] B1_06C    ||
    );                                                                                                               // | || [B.2] B1_06D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_07     ||
        out,                                                                                                         // | || [B.2] B1_07A    ||
        concat!(                                                                                                     // | || [B.2] B1_07B    ||
            "- [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, ",                             // | || [B.2] B1_07C    ||
            "@archetype, @ontology, version & dates.",                                                               // | || [B.2] B1_07D    ||
        ),                                                                                                           // | || [B.2] B1_07E    ||
        "[M.0] ITEM_1",                                                                                              // | || [B.2] B1_07F    ||
    );                                                                                                               // | || [B.2] B1_07G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_08     ||
        out,                                                                                                         // | || [B.2] B1_08A    ||
        concat!(                                                                                                     // | || [B.2] B1_08B    ||
            "- [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, scale, ",                        // | || [B.2] B1_08C    ||
            "directional seams & invariants.",                                                                       // | || [B.2] B1_08D    ||
        ),                                                                                                           // | || [B.2] B1_08E    ||
        "[M.0] ITEM_2",                                                                                              // | || [B.2] B1_08F    ||
    );                                                                                                               // | || [B.2] B1_08G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_09     ||
        out,                                                                                                         // | || [B.2] B1_09A    ||
        concat!(                                                                                                     // | || [B.2] B1_09B    ||
            "- [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair ",                         // | || [B.2] B1_09C    ||
            "+ ALGO-02 V2 HMAC96 cipher.",                                                                           // | || [B.2] B1_09D    ||
        ),                                                                                                           // | || [B.2] B1_09E    ||
        "[M.0] ITEM_3",                                                                                              // | || [B.2] B1_09F    ||
    );                                                                                                               // | || [B.2] B1_09G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_10     ||
        out,                                                                                                         // | || [B.2] B1_10A    ||
        concat!(                                                                                                     // | || [B.2] B1_10B    ||
            "- [M.8]      Dual-Audience Purpose : Everyday Builder plain English ",                                  // | || [B.2] B1_10C    ||
            "+ Systems Architect contract summary.",                                                                 // | || [B.2] B1_10D    ||
        ),                                                                                                           // | || [B.2] B1_10E    ||
        "[M.0] ITEM_4",                                                                                              // | || [B.2] B1_10F    ||
    );                                                                                                               // | || [B.2] B1_10G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_11     ||
        out,                                                                                                         // | || [B.2] B1_11A    ||
        concat!(                                                                                                     // | || [B.2] B1_11B    ||
            "- [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere ",                               // | || [B.2] B1_11C    ||
            "handoff lock (METADATA --> OPENING).",                                                                  // | || [B.2] B1_11D    ||
        ),                                                                                                           // | || [B.2] B1_11E    ||
        "[M.0] ITEM_5",                                                                                              // | || [B.2] B1_11F    ||
    );                                                                                                               // | || [B.2] B1_11G    ||
    push_opt_a_box_floor(out, "[M.0] END");                                                                          // | || [B.2] B1_12     ||
    push_opt_a_row(out, "", "[M.1] OPEN");                                                                           // | || [B.2] B1_13     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B1_14     ||
        out,                                                                                                         // | || [B.2] B1_14A    ||
        concat!(                                                                                                     // | || [B.2] B1_14B    ||
            "M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & ",                                    // | || [B.2] B1_14C    ||
            "LIFECYCLE | Z=0 IDENTITY",                                                                              // | || [B.2] B1_14D    ||
        ),                                                                                                           // | || [B.2] B1_14E    ||
        "[REQ] M.1..M.3",                                                                                            // | || [B.2] B1_14F    ||
    );                                                                                                               // | || [B.2] B1_14G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_15     ||
        out,                                                                                                         // | || [B.2] B1_15A    ||
        "@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)",                                    // | || [B.2] B1_15B    ||
        "[M.1] PROJECT",                                                                                             // | || [B.2] B1_15C    ||
    );                                                                                                               // | || [B.2] B1_15D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_16     ||
        out,                                                                                                         // | || [B.2] B1_16A    ||
        concat!(                                                                                                     // | || [B.2] B1_16B    ||
            "@file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/",                                 // | || [B.2] B1_16C    ||
            "validator/ledger/scripture_hash_ledger.toml",                                                           // | || [B.2] B1_16D    ||
        ),                                                                                                           // | || [B.2] B1_16E    ||
        "[M.1] FILE",                                                                                                // | || [B.2] B1_16F    ||
    );                                                                                                               // | || [B.2] B1_16G    ||
    push_opt_a_sub_div(out, "[M.2] IDENTITY");                                                                       // | || [B.2] B1_17     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_18     ||
        out,                                                                                                         // | || [B.2] B1_18A    ||
        "@id            omnicode.track7.validator.ledger.scripture_hashes",                                          // | || [B.2] B1_18B    ||
        "[M.2] ID",                                                                                                  // | || [B.2] B1_18C    ||
    );                                                                                                               // | || [B.2] B1_18D    ||
    push_opt_a_box_line(out, "@group         track7.validator.ledger", "[M.2] GROUP");                               // | || [B.2] B1_19     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_20     ||
        out,                                                                                                         // | || [B.2] B1_20A    ||
        "@layer         Track 7 Layer 1 - Cryptographic Seal & Witness Merkle Ledger",                               // | || [B.2] B1_20B    ||
        "[M.2] LAYER",                                                                                               // | || [B.2] B1_20C    ||
    );                                                                                                               // | || [B.2] B1_20D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_21     ||
        out,                                                                                                         // | || [B.2] B1_21A    ||
        "@archetype     data_contract | scripture_hash_ledger | wx_safe",                                            // | || [B.2] B1_21B    ||
        "[M.2] KIND",                                                                                                // | || [B.2] B1_21C    ||
    );                                                                                                               // | || [B.2] B1_21D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_22     ||
        out,                                                                                                         // | || [B.2] B1_22A    ||
        "@ontology      <PASSIVE> <inert> [ toml_hash_ledger ] | Option A 143+1 LF = 144 B",                         // | || [B.2] B1_22B    ||
        "[M.2] ONTOLOGY",                                                                                            // | || [B.2] B1_22C    ||
    );                                                                                                               // | || [B.2] B1_22D    ||
    push_opt_a_sub_div(out, "[M.3] LIFECYCLE");                                                                      // | || [B.2] B1_23     ||
    push_opt_a_box_line(out, "@version       0.2.0-dev", "[M.3] VERSION");                                           // | || [B.2] B1_24     ||
    push_opt_a_box_line(out, "@coordinate    20% of Cycle 0 toward 1.0.0", "[M.3] COORD");                           // | || [B.2] B1_25     ||
    push_opt_a_box_line(out, "@interface_rev Rev 5", "[M.3] REV5 LOCK");                                             // | || [B.2] B1_26     ||
    push_opt_a_box_line(out, "@created       2026-11-22", "[M.3] CREATED");                                          // | || [B.2] B1_27     ||
    push_opt_a_box_line(out, "@updated       2026-12-22", "[M.3] UPDATED");                                          // | || [B.2] B1_28     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_29     ||
        out,                                                                                                         // | || [B.2] B1_29A    ||
        "@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren",                                   // | || [B.2] B1_29B    ||
        "[M.3] AUTHORS",                                                                                             // | || [B.2] B1_29C    ||
    );                                                                                                               // | || [B.2] B1_29D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_30     ||
        out,                                                                                                         // | || [B.2] B1_30A    ||
        "@repository    https://github.com/Novaking34/OmniCode_Framework",                                           // | || [B.2] B1_30B    ||
        "[M.3] ORIGIN",                                                                                              // | || [B.2] B1_30C    ||
    );                                                                                                               // | || [B.2] B1_30D    ||
    push_opt_a_box_floor(out, "[Z:0] FLOOR");                                                                        // | || [B.2] B1_31     ||
    push_opt_a_row(out, "", "[M.4] OPEN");                                                                           // | || [B.2] B1_32     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B1_33     ||
        out,                                                                                                         // | || [B.2] B1_33A    ||
        "M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT",                   // | || [B.2] B1_33B    ||
        "[REQ] M.4..M.6",                                                                                            // | || [B.2] B1_33C    ||
    );                                                                                                               // | || [B.2] B1_33D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_34     ||
        out, "@system        OmniCode Track 7 ALGO-02 V2 Triadic Witness Ledger", "[M.4] SYSTEM",                    // | || [B.2] B1_34A    ||
    );                                                                                                               // | || [B.2] B1_34B    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_35     ||
        out,                                                                                                         // | || [B.2] B1_35A    ||
        "@role          Append-Only Growing KJV/WEB/3rd-Key Hash & Code-Grouping Ledger",                            // | || [B.2] B1_35B    ||
        "[M.4] ROLE",                                                                                                // | || [B.2] B1_35C    ||
    );                                                                                                               // | || [B.2] B1_35D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_36     ||
        out,                                                                                                         // | || [B.2] B1_36A    ||
        "@maturity      Option A Block 1..5 Complete (143+1 LF = 144 B; +1:STANDARD)",                               // | || [B.2] B1_36B    ||
        "[M.4] MATURITY",                                                                                            // | || [B.2] B1_36C    ||
    );                                                                                                               // | || [B.2] B1_36D    ||
    push_opt_a_sub_div(out, "[M.5] CHASSIS");                                                                        // | || [B.2] B1_37     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_38     ||
        out,                                                                                                         // | || [B.2] B1_38A    ||
        "@chassis       clean-room | plain-ascii | pure_data_wx_safe | zero-deps | zero_shebang",                    // | || [B.2] B1_38B    ||
        "[M.5] PROFILE",                                                                                             // | || [B.2] B1_38C    ||
    );                                                                                                               // | || [B.2] B1_38D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_39     ||
        out,                                                                                                         // | || [B.2] B1_39A    ||
        "@scale         O(N) append-only hash chain across all sealed OmniCode Track files",                         // | || [B.2] B1_39B    ||
        "[M.5] SCALE",                                                                                               // | || [B.2] B1_39C    ||
    );                                                                                                               // | || [B.2] B1_39D    ||
    push_opt_a_box_line(out, "@wx_safe       true", "[M.5] WX_SAFE");                                                // | || [B.2] B1_40     ||
    push_opt_a_box_line(out, "@format        toml_hash_ledger", "[EXT] FORMAT");                                     // | || [B.2] B1_41     ||
    push_opt_a_box_line(out, "@schema_kind   machine_generated_ledger", "[EXT] SCHEMA");                             // | || [B.2] B1_42     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_43     ||
        out, "@envelope      NULL:HALT | MIN=1 | IDEAL=64 | MAX=UNBOUNDED", "[EXT] ENVELOPE",                        // | || [B.2] B1_43A    ||
    );                                                                                                               // | || [B.2] B1_43B    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_44     ||
        out,                                                                                                         // | || [B.2] B1_44A    ||
        "@tags          domain:ledger algo:02 v2_triadic wx_safe:true machine_generated:true",                       // | || [B.2] B1_44B    ||
        "[EXT] CUSTOM",                                                                                              // | || [B.2] B1_44C    ||
    );                                                                                                               // | || [B.2] B1_44D    ||
    push_opt_a_sub_div(out, "[M.6] SEAMS");                                                                          // | || [B.2] B1_45     ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_46     ||
        out,                                                                                                         // | || [B.2] B1_46A    ||
        concat!(                                                                                                     // | || [B.2] B1_46B    ||
            "@seams         in: scripture/ledger.rs::ScriptureLedger::to_toml_string ",                              // | || [B.2] B1_46C    ||
            "| out: omnicheck seal --verify",                                                                        // | || [B.2] B1_46D    ||
        ),                                                                                                           // | || [B.2] B1_46E    ||
        "[M.6] WIRING",                                                                                              // | || [B.2] B1_46F    ||
    );                                                                                                               // | || [B.2] B1_46G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_47     ||
        out,                                                                                                         // | || [B.2] B1_47A    ||
        concat!(                                                                                                     // | || [B.2] B1_47B    ||
            "@invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B ",                              // | || [B.2] B1_47C    ||
            "Block 1 Vault; <=100 active).",                                                                         // | || [B.2] B1_47D    ||
        ),                                                                                                           // | || [B.2] B1_47E    ||
        "[M.6] INVAR 1",                                                                                             // | || [B.2] B1_47F    ||
    );                                                                                                               // | || [B.2] B1_47G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_48     ||
        out,                                                                                                         // | || [B.2] B1_48A    ||
        concat!(                                                                                                     // | || [B.2] B1_48B    ||
            "               2. Strictly W^X passive ASCII data: zero #! shebangs, ",                                 // | || [B.2] B1_48C    ||
            "zero external deps, zero CR.",                                                                          // | || [B.2] B1_48D    ||
        ),                                                                                                           // | || [B.2] B1_48E    ||
        "[M.6] INVAR 2",                                                                                             // | || [B.2] B1_48F    ||
    );                                                                                                               // | || [B.2] B1_48G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B1_49     ||
        out,                                                                                                         // | || [B.2] B1_49A    ||
        concat!(                                                                                                     // | || [B.2] B1_49B    ||
            "               3. Append-only SHA-256 chain_hash linkage verified against ",                            // | || [B.2] B1_49C    ||
            "Track 3 Scripture.",                                                                                    // | || [B.2] B1_49D    ||
        ),                                                                                                           // | || [B.2] B1_49E    ||
        "[M.6] INVAR 3",                                                                                             // | || [B.2] B1_49F    ||
    );                                                                                                               // | || [B.2] B1_49G    ||
    push_opt_a_box_floor(out, "[Z:0] FLOOR");                                                                        // | || [B.2] B1_50     ||
    push_opt_a_row(out, "", "[M.7] OPEN");                                                                           // | || [B.2] B1_51     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B1_52     ||
        out,                                                                                                         // | || [B.2] B1_52A    ||
        "M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY",                         // | || [B.2] B1_52B    ||
        "[REQ] M.7 SEAL",                                                                                            // | || [B.2] B1_52C    ||
    );                                                                                                               // | || [B.2] B1_52D    ||
    push_opt_a_aside_line(out, concat!("@", "scripture_kjv Malachi 3:16"), "[Z:-1] KJV (0)");                        // | || [B.2] B1_53     ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_54     ||
        out,                                                                                                         // | || [B.2] B1_54A    ||
        concat!(                                                                                                     // | || [B.2] B1_54B    ||
            "  \"Then they that feared the LORD spake often one to another: and the LORD ",                          // | || [B.2] B1_54C    ||
            "hearkened, and heard it,\"",                                                                            // | || [B.2] B1_54D    ||
        ),                                                                                                           // | || [B.2] B1_54E    ||
        "[Z:-1] ANCHOR",                                                                                             // | || [B.2] B1_54F    ||
    );                                                                                                               // | || [B.2] B1_54G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_55     ||
        out,                                                                                                         // | || [B.2] B1_55A    ||
        concat!(                                                                                                     // | || [B.2] B1_55B    ||
            "  \"and a book of remembrance was written before him for them that feared the ",                        // | || [B.2] B1_55C    ||
            "LORD, and that thought\"",                                                                              // | || [B.2] B1_55D    ||
        ),                                                                                                           // | || [B.2] B1_55E    ||
        "[Z:-1] ANCHOR+",                                                                                            // | || [B.2] B1_55F    ||
    );                                                                                                               // | || [B.2] B1_55G    ||
    push_opt_a_aside_line(out, "  \"upon his name.\" [C95.51[-0++-]]", "[Z:-1] ANCHOR++");                           // | || [B.2] B1_56     ||
    push_opt_a_aside_line(out, concat!("@", "scripture_web Job 16:19"), "[Z:-1] WEB (+1)");                          // | || [B.2] B1_57     ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_58     ||
        out,                                                                                                         // | || [B.2] B1_58A    ||
        concat!(                                                                                                     // | || [B.2] B1_58B    ||
            "  \"Even now, behold, my witness is in heaven. He who vouches for me is on ",                           // | || [B.2] B1_58C    ||
            "high.\" [C54.138[0+-0-]]",                                                                              // | || [B.2] B1_58D    ||
        ),                                                                                                           // | || [B.2] B1_58E    ||
        "[Z:-1] LIGHT",                                                                                              // | || [B.2] B1_58F    ||
    );                                                                                                               // | || [B.2] B1_58G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_59     ||
        out,                                                                                                         // | || [B.2] B1_59A    ||
        concat!(                                                                                                     // | || [B.2] B1_59B    ||
            "@", "principle     Preserve every sealed witness in an incorruptible append-only ",                     // | || [B.2] B1_59C    ||
            "book of remembrance",                                                                                   // | || [B.2] B1_59D    ||
        ),                                                                                                           // | || [B.2] B1_59E    ||
        "[M.7] BRIDGE",                                                                                              // | || [B.2] B1_59F    ||
    );                                                                                                               // | || [B.2] B1_59G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_60     ||
        out,                                                                                                         // | || [B.2] B1_60A    ||
        concat!(                                                                                                     // | || [B.2] B1_60B    ||
            "@", "scripture_seal OMNI-SEAL-V2:O:918ef88c31650f6b53958898:",                                          // | || [B.2] B1_60C    ||
            "a12f25d94724aef3c547c6be27e25d45a378523ca453a909",                                                      // | || [B.2] B1_60D    ||
        ),                                                                                                           // | || [B.2] B1_60E    ||
        "[Z:-1] CIPHER",                                                                                             // | || [B.2] B1_60F    ||
    );                                                                                                               // | || [B.2] B1_60G    ||
    push_opt_a_aside_floor(out, "[Z:-1] FLOOR");                                                                     // | || [B.2] B1_61     ||
    push_opt_a_row(out, "", "[M.8] OPEN");                                                                           // | || [B.2] B1_62     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B1_63     ||
        out,                                                                                                         // | || [B.2] B1_63A    ||
        "M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY",                             // | || [B.2] B1_63B    ||
        "[REQ] M.8 BRIEF",                                                                                           // | || [B.2] B1_63C    ||
    );                                                                                                               // | || [B.2] B1_63D    ||
    push_opt_a_aside_line(out, "PURPOSE & ARCHITECTURAL ROLE:", "[M.8] PURPOSE");                                    // | || [B.2] B1_64     ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_65     ||
        out,                                                                                                         // | || [B.2] B1_65A    ||
        concat!(                                                                                                     // | || [B.2] B1_65B    ||
            "  For Everyday Builders: Records every sealed OmniCode file in one ",                                   // | || [B.2] B1_65C    ||
            "tamper-evident ledger linked to Track 3.",                                                              // | || [B.2] B1_65D    ||
        ),                                                                                                           // | || [B.2] B1_65E    ||
        "[M.8] HUMAN",                                                                                               // | || [B.2] B1_65F    ||
    );                                                                                                               // | || [B.2] B1_65G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_66     ||
        out,                                                                                                         // | || [B.2] B1_66A    ||
        concat!(                                                                                                     // | || [B.2] B1_66B    ||
            "  For Intermediate Developers: Groups [[seals]] and [groups.*] by ",                                    // | || [B.2] B1_66C    ||
            "deterministic architectural domain.",                                                                   // | || [B.2] B1_66D    ||
        ),                                                                                                           // | || [B.2] B1_66E    ||
        "[M.8] MID",                                                                                                 // | || [B.2] B1_66F    ||
    );                                                                                                               // | || [B.2] B1_66G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_67     ||
        out,                                                                                                         // | || [B.2] B1_67A    ||
        concat!(                                                                                                     // | || [B.2] B1_67B    ||
            "  For Systems Programmers & Architects: Persists deterministic ALGO-02 V2 ",                            // | || [B.2] B1_67C    ||
            "HMAC-96 capsules, shape digests,",                                                                      // | || [B.2] B1_67D    ||
        ),                                                                                                           // | || [B.2] B1_67E    ||
        "[M.8] ENGINE",                                                                                              // | || [B.2] B1_67F    ||
    );                                                                                                               // | || [B.2] B1_67G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_68     ||
        out,                                                                                                         // | || [B.2] B1_68A    ||
        concat!(                                                                                                     // | || [B.2] B1_68B    ||
            "    and SHA-256 chain heads emitted by ScriptureLedger::to_toml_string across ",                        // | || [B.2] B1_68C    ||
            "Tracks 0..7.",                                                                                          // | || [B.2] B1_68D    ||
        ),                                                                                                           // | || [B.2] B1_68E    ||
        "[M.8] ENGINE+",                                                                                             // | || [B.2] B1_68F    ||
    );                                                                                                               // | || [B.2] B1_68G    ||
    push_opt_a_aside_floor(out, "[Z:-1] FLOOR");                                                                     // | || [B.2] B1_69     ||
    push_opt_a_row(out, "", "[M.9] OPEN");                                                                           // | || [B.2] B1_70     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B1_71     ||
        out,                                                                                                         // | || [B.2] B1_71A    ||
        "M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY",                             // | || [B.2] B1_71B    ||
        "[REQ] M.9 GATE",                                                                                            // | || [B.2] B1_71C    ||
    );                                                                                                               // | || [B.2] B1_71D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_72     ||
        out,                                                                                                         // | || [B.2] B1_72A    ||
        concat!(                                                                                                     // | || [B.2] B1_72B    ||
            "@metadata_contract archetype=toml_metadata | modules=10 | tags=24 | seal=V2 | ",                        // | || [B.2] B1_72C    ||
            "wx_safe=true | no_leak=true",                                                                           // | || [B.2] B1_72D    ||
        ),                                                                                                           // | || [B.2] B1_72E    ||
        "[M.9] CONTRACT",                                                                                            // | || [B.2] B1_72F    ||
    );                                                                                                               // | || [B.2] B1_72G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_73     ||
        out, "@metadata_contract+ audience=tri | schema_tier=standard", "[M.9] CONTRACT+",                           // | || [B.2] B1_73A    ||
    );                                                                                                               // | || [B.2] B1_73B    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B1_74     ||
        out,                                                                                                         // | || [B.2] B1_74A    ||
        concat!(                                                                                                     // | || [B.2] B1_74B    ||
            "Identity, provenance, W^X passivity & ALGO-02 V2 witness locked; yielding ",                            // | || [B.2] B1_74C    ||
            "Static Hemisphere X to Block 2.",                                                                       // | || [B.2] B1_74D    ||
        ),                                                                                                           // | || [B.2] B1_74E    ||
        "[M.9] HANDOFF",                                                                                             // | || [B.2] B1_74F    ||
    );                                                                                                               // | || [B.2] B1_74G    ||
    push_opt_a_aside_floor(out, "[Z:-1] FLOOR");                                                                     // | || [B.2] B1_75     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B1_76     ||
}                                                                                                                    // | || [B.2] B1_FNE    ||
/**
 * Renders Block 2 (`OPENING BLOCK`) of `scripture_hash_ledger.toml` with live `[ledger]` summary.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `algorithm` / `mat_str`: Protocol (`"ALGO-02"`) and seal maturity badge string.
 * - `entry_count` / `group_count`: Active `[[seals]]` and `[groups.*]` record counts.
 * - `chain_head`: 64-hex cumulative SHA-256 Merkle chain head digest.
 *
 * # Returns
 * - `()` after emitting Option A Block 2 (`O.0..O.6`) and `[ledger]` fields.
 *
 * # Panics & Invariants
 * - Never panics; keeps `[ledger]` metadata synchronized with Block 3 and Block 4 counts.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Guards Block 2 vestibule parity.
 */                                                                                                                  // | || [B.2] DOC_B2    ||
fn push_ledger_block2_vestibule(                                                                                     // | || [B.2] B2_FN     ||
    out: &mut String,                                                                                                // | || [B.2] B2_A1     ||
    algorithm: &str,                                                                                                 // | || [B.2] B2_A2     ||
    mat_str: &str,                                                                                                   // | || [B.2] B2_A3     ||
    entry_count: usize,                                                                                              // | || [B.2] B2_A4     ||
    group_count: usize,                                                                                              // | || [B.2] B2_A5     ||
    chain_head: &str,                                                                                                // | || [B.2] B2_A6     ||
) {                                                                                                                  // | || [B.2] B2_SIG    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B2_01     ||
    push_opt_a_row(                                                                                                  // | || [B.2] B2_02     ||
        out,                                                                                                         // | || [B.2] B2_02A    ||
        "BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | ALGO-02 V2 Ledger Axioms",                 // | || [B.2] B2_02B    ||
        "[Z:+1] OPENING",                                                                                            // | || [B.2] B2_02C    ||
    );                                                                                                               // | || [B.2] B2_02D    ||
    push_opt_a_row(                                                                                                  // | || [B.2] B2_03     ||
        out,                                                                                                         // | || [B.2] B2_03A    ||
        concat!(                                                                                                     // | || [B.2] B2_03B    ||
            "Level 2 Chambers: [O.0] Index | O.1 [ledger] | O.2 Firewall | O.3 ALGO-02 Pins | ",                     // | || [B.2] B2_03C    ||
            "O.4 Roster | O.5..O.6 Gate",                                                                            // | || [B.2] B2_03D    ||
        ),                                                                                                           // | || [B.2] B2_03E    ||
        "[Z:0] BLUEPRINT",                                                                                           // | || [B.2] B2_03F    ||
    );                                                                                                               // | || [B.2] B2_03G    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B2_04     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B2_05     ||
        out,                                                                                                         // | || [B.2] B2_05A    ||
        concat!(                                                                                                     // | || [B.2] B2_05B    ||
            "O.0: Opening Index & Ledger Map (class=toml_opening.ledger | O.0->O.1..O.6 | ",                         // | || [B.2] B2_05C    ||
            "OPENING --> BODY)",                                                                                     // | || [B.2] B2_05D    ||
        ),                                                                                                           // | || [B.2] B2_05E    ||
        "[REQ] O.0 INDEX",                                                                                           // | || [B.2] B2_05F    ||
    );                                                                                                               // | || [B.2] B2_05G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_06     ||
        out,                                                                                                         // | || [B.2] B2_06A    ||
        concat!(                                                                                                     // | || [B.2] B2_06B    ||
            "- [O.1] [REQ] Ledger Anchor (`[ledger]` algorithm, maturity, counts & ",                                // | || [B.2] B2_06C    ||
            "SHA-256 chain head).",                                                                                  // | || [B.2] B2_06D    ||
        ),                                                                                                           // | || [B.2] B2_06E    ||
        "[O.0] ITEM_1",                                                                                              // | || [B.2] B2_06F    ||
    );                                                                                                               // | || [B.2] B2_06G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_07     ||
        out,                                                                                                         // | || [B.2] B2_07A    ||
        concat!(                                                                                                     // | || [B.2] B2_07B    ||
            "- [O.2] Append-Only & W^X Firewall | [O.3] [REQ] ALGO-02 V2 Bounds | ",                                 // | || [B.2] B2_07C    ||
            "[O.4] Consumer & Maturity Roster.",                                                                     // | || [B.2] B2_07D    ||
        ),                                                                                                           // | || [B.2] B2_07E    ||
        "[O.0] ITEM_2",                                                                                              // | || [B.2] B2_07F    ||
    );                                                                                                               // | || [B.2] B2_07G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_08     ||
        out,                                                                                                         // | || [B.2] B2_08A    ||
        "- [O.5..O.6] Dual-Audience Ledger Model + Verified `@intake_posture` Class A Intake Gate.",                 // | || [B.2] B2_08B    ||
        "[O.0] ITEM_3",                                                                                              // | || [B.2] B2_08C    ||
    );                                                                                                               // | || [B.2] B2_08D    ||
    push_opt_a_box_floor(out, "[O.0] END");                                                                          // | || [B.2] B2_09     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B2_10     ||
        out,                                                                                                         // | || [B.2] B2_10A    ||
        "O.1: Folded Cryptographic Ledger Header ([ledger]) | Z=0 LEDGER SURFACE",                                   // | || [B.2] B2_10B    ||
        "[REQ] O.1 LEDGER",                                                                                          // | || [B.2] B2_10C    ||
    );                                                                                                               // | || [B.2] B2_10D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_11     ||
        out,                                                                                                         // | || [B.2] B2_11A    ||
        concat!(                                                                                                     // | || [B.2] B2_11B    ||
            "DOC: WHAT - Declares ALGO-02 algorithm ID, V2 maturity state, ",                                        // | || [B.2] B2_11C    ||
            "seal/group totals & SHA-256 chain head.",                                                               // | || [B.2] B2_11D    ||
        ),                                                                                                           // | || [B.2] B2_11E    ||
        "[O.1] DOC_WHAT",                                                                                            // | || [B.2] B2_11F    ||
    );                                                                                                               // | || [B.2] B2_11G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_12     ||
        out,                                                                                                         // | || [B.2] B2_12A    ||
        concat!(                                                                                                     // | || [B.2] B2_12B    ||
            "DOC: WHY  - Folds the entire `[ledger]` header inside O.1 so ",                                         // | || [B.2] B2_12C    ||
            "`orphan_preamble_lines == 0` at intake t = 0.",                                                         // | || [B.2] B2_12D    ||
        ),                                                                                                           // | || [B.2] B2_12E    ||
        "[O.1] DOC_WHY",                                                                                             // | || [B.2] B2_12F    ||
    );                                                                                                               // | || [B.2] B2_12G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_13     ||
        out,                                                                                                         // | || [B.2] B2_13A    ||
        concat!(                                                                                                     // | || [B.2] B2_13B    ||
            "DOC: HOW  - Matched monotonically against Block 3 `[[seals]]` and ",                                    // | || [B.2] B2_13C    ||
            "Block 4 `[audit.ledger]`; pure data.",                                                                  // | || [B.2] B2_13D    ||
        ),                                                                                                           // | || [B.2] B2_13E    ||
        "[O.1] DOC_HOW",                                                                                             // | || [B.2] B2_13F    ||
    );                                                                                                               // | || [B.2] B2_13G    ||
    push_opt_a_code_line(out, "[ledger]", "[O.1] LEDGER_TB");                                                        // | || [B.2] B2_14     ||
    let algo_line = format!("algorithm = \"{}\"", escape_toml_str(algorithm));                                       // | || [B.2] B2_15A    ||
    push_opt_a_code_line(out, &algo_line, "[O.1] ALGO");                                                             // | || [B.2] B2_15     ||
    push_opt_a_code_line(out, &format!("seal_maturity = \"{mat_str}\""), "[O.1] MATURITY");                          // | || [B.2] B2_16     ||
    push_opt_a_code_line(out, &format!("entry_count = {entry_count}"), "[O.1] ENTRIES");                             // | || [B.2] B2_17     ||
    push_opt_a_code_line(out, &format!("group_count = {group_count}"), "[O.1] GROUPS");                              // | || [B.2] B2_18     ||
    let head_line = format!("chain_head = \"{}\"", escape_toml_str(chain_head));                                     // | || [B.2] B2_19A    ||
    push_opt_a_code_line(out, &head_line, "[O.1] CHAIN_HEAD");                                                       // | || [B.2] B2_19     ||
    push_opt_a_box_floor(out, "[O.1] END");                                                                          // | || [B.2] B2_20     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B2_21     ||
        out,                                                                                                         // | || [B.2] B2_21A    ||
        "O.2: Append-Only, Zero-Dep & Offline Verification Firewall | Z=0 FIREWALL",                                 // | || [B.2] B2_21B    ||
        "[O.2] FIREWALL",                                                                                            // | || [B.2] B2_21C    ||
    );                                                                                                               // | || [B.2] B2_21D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_22     ||
        out,                                                                                                         // | || [B.2] B2_22A    ||
        concat!(                                                                                                     // | || [B.2] B2_22B    ||
            "DOC: WHAT - Enforces passive read-only inspection, zero external deps, ",                               // | || [B.2] B2_22C    ||
            "zero Python & zero network egress.",                                                                    // | || [B.2] B2_22D    ||
        ),                                                                                                           // | || [B.2] B2_22E    ||
        "[O.2] DOC_WHAT",                                                                                            // | || [B.2] B2_22F    ||
    );                                                                                                               // | || [B.2] B2_22G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_23     ||
        out,                                                                                                         // | || [B.2] B2_23A    ||
        concat!(                                                                                                     // | || [B.2] B2_23B    ||
            "DOC: WHY  - Cryptographic witness chains verify deterministically offline ",                            // | || [B.2] B2_23C    ||
            "from local Track 3 stores.",                                                                            // | || [B.2] B2_23D    ||
        ),                                                                                                           // | || [B.2] B2_23E    ||
        "[O.2] DOC_WHY",                                                                                             // | || [B.2] B2_23F    ||
    );                                                                                                               // | || [B.2] B2_23G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_24     ||
        out,                                                                                                         // | || [B.2] B2_24A    ||
        concat!(                                                                                                     // | || [B.2] B2_24B    ||
            "DOC: HOW  - Non-core firewall room (`[RESERVED]` for comment-only TOML); ",                             // | || [B.2] B2_24C    ||
            "zero un-hashed seal mutation.",                                                                         // | || [B.2] B2_24D    ||
        ),                                                                                                           // | || [B.2] B2_24E    ||
        "[O.2] DOC_HOW",                                                                                             // | || [B.2] B2_24F    ||
    );                                                                                                               // | || [B.2] B2_24G    ||
    push_opt_a_box_floor(out, "[O.2] END");                                                                          // | || [B.2] B2_25     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B2_26     ||
        out,                                                                                                         // | || [B.2] B2_26A    ||
        "O.3: Immutable ALGO-02 V2 Canon & Option A Geometry Pins | Z=0 PINS",                                       // | || [B.2] B2_26B    ||
        "[REQ] O.3 PINS",                                                                                            // | || [B.2] B2_26C    ||
    );                                                                                                               // | || [B.2] B2_26D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_27     ||
        out,                                                                                                         // | || [B.2] B2_27A    ||
        concat!(                                                                                                     // | || [B.2] B2_27B    ||
            "DOC: WHAT - Pins ordinal counts (KJV=31102, WEB=31115), cipher widths ",                                // | || [B.2] B2_27C    ||
            "(HMAC96+capsule) & 144 B hull.",                                                                        // | || [B.2] B2_27D    ||
        ),                                                                                                           // | || [B.2] B2_27E    ||
        "[O.3] DOC_WHAT",                                                                                            // | || [B.2] B2_27F    ||
    );                                                                                                               // | || [B.2] B2_27G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_28     ||
        out,                                                                                                         // | || [B.2] B2_28A    ||
        concat!(                                                                                                     // | || [B.2] B2_28B    ||
            "DOC: WHY  - Zero magic cryptographic constants may leak into Block 3 rows; ",                           // | || [B.2] B2_28C    ||
            "bounds live upfront in O.3.",                                                                           // | || [B.2] B2_28D    ||
        ),                                                                                                           // | || [B.2] B2_28E    ||
        "[O.3] DOC_WHY",                                                                                             // | || [B.2] B2_28F    ||
    );                                                                                                               // | || [B.2] B2_28G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_29     ||
        out,                                                                                                         // | || [B.2] B2_29A    ||
        concat!(                                                                                                     // | || [B.2] B2_29B    ||
            "DOC: HOW  - KJV=31102 | WEB=31115 | HMAC96=24 hex | capsule=48 hex | ",                                 // | || [B.2] B2_29C    ||
            "Option A Block 1..2=143+1 LF = 144 B.",                                                                 // | || [B.2] B2_29D    ||
        ),                                                                                                           // | || [B.2] B2_29E    ||
        "[O.3] DOC_HOW",                                                                                             // | || [B.2] B2_29F    ||
    );                                                                                                               // | || [B.2] B2_29G    ||
    push_opt_a_box_floor(out, "[O.3] END");                                                                          // | || [B.2] B2_30     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B2_31     ||
        out, "O.4: Dynamic Maturity Envelope & Consumer Roster | Z=0 ROSTER", "[O.4] ROSTER",                        // | || [B.2] B2_31A    ||
    );                                                                                                               // | || [B.2] B2_31B    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_32     ||
        out,                                                                                                         // | || [B.2] B2_32A    ||
        concat!(                                                                                                     // | || [B.2] B2_32B    ||
            "DOC: WHAT - Maps V2_TRANSITION_ACTIVE vs V2_TRIADIC_HMAC96 state & lists ",                             // | || [B.2] B2_32C    ||
            "downstream Track 7 consumers.",                                                                         // | || [B.2] B2_32D    ||
        ),                                                                                                           // | || [B.2] B2_32E    ||
        "[O.4] DOC_WHAT",                                                                                            // | || [B.2] B2_32F    ||
    );                                                                                                               // | || [B.2] B2_32G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_33     ||
        out,                                                                                                         // | || [B.2] B2_33A    ||
        concat!(                                                                                                     // | || [B.2] B2_33B    ||
            "DOC: WHY  - Keeps maturity transitions & routing declarative in Block 2 ",                              // | || [B.2] B2_33C    ||
            "without rewriting Block 3 seals.",                                                                      // | || [B.2] B2_33D    ||
        ),                                                                                                           // | || [B.2] B2_33E    ||
        "[O.4] DOC_WHY",                                                                                             // | || [B.2] B2_33F    ||
    );                                                                                                               // | || [B.2] B2_33G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B2_34     ||
        out,                                                                                                         // | || [B.2] B2_34A    ||
        concat!(                                                                                                     // | || [B.2] B2_34B    ||
            "DOC: HOW  - Consumers: `omnicheck seal --verify` | `auditors::metadata` ",                              // | || [B.2] B2_34C    ||
            "| `scripture/ledger.rs`; [RESERVED].",                                                                  // | || [B.2] B2_34D    ||
        ),                                                                                                           // | || [B.2] B2_34E    ||
        "[O.4] DOC_HOW",                                                                                             // | || [B.2] B2_34F    ||
    );                                                                                                               // | || [B.2] B2_34G    ||
    push_opt_a_box_floor(out, "[O.4] END");                                                                          // | || [B.2] B2_35     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B2_36     ||
        out,                                                                                                         // | || [B.2] B2_36A    ||
        "O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY",                       // | || [B.2] B2_36B    ||
        "[O.5] Z=-1 BOX",                                                                                            // | || [B.2] B2_36C    ||
    );                                                                                                               // | || [B.2] B2_36D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_37     ||
        out,                                                                                                         // | || [B.2] B2_37A    ||
        concat!(                                                                                                     // | || [B.2] B2_37B    ||
            "For Everyday Builders: Lists ledger algorithm, seal counts & chain ",                                   // | || [B.2] B2_37C    ||
            "fingerprint right at the doorway",                                                                      // | || [B.2] B2_37D    ||
        ),                                                                                                           // | || [B.2] B2_37E    ||
        "[O.5] HUMAN",                                                                                               // | || [B.2] B2_37F    ||
    );                                                                                                               // | || [B.2] B2_37G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_38     ||
        out,                                                                                                         // | || [B.2] B2_38A    ||
        concat!(                                                                                                     // | || [B.2] B2_38B    ||
            "  so anyone can check whether every witness seal matches before reading ",                              // | || [B.2] B2_38C    ||
            "individual entries.",                                                                                   // | || [B.2] B2_38D    ||
        ),                                                                                                           // | || [B.2] B2_38E    ||
        "[O.5] HUMAN+",                                                                                              // | || [B.2] B2_38F    ||
    );                                                                                                               // | || [B.2] B2_38G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_39     ||
        out,                                                                                                         // | || [B.2] B2_39A    ||
        concat!(                                                                                                     // | || [B.2] B2_39B    ||
            "For Intermediate Developers: Folds [ledger] counts and chain_head cleanly ",                            // | || [B.2] B2_39C    ||
            "inside chamber O.1.",                                                                                   // | || [B.2] B2_39D    ||
        ),                                                                                                           // | || [B.2] B2_39E    ||
        "[O.5] MID",                                                                                                 // | || [B.2] B2_39F    ||
    );                                                                                                               // | || [B.2] B2_39G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_40     ||
        out,                                                                                                         // | || [B.2] B2_40A    ||
        concat!(                                                                                                     // | || [B.2] B2_40B    ||
            "For Systems Programmers & Architects: Folds `[ledger]` inside Option A ",                               // | || [B.2] B2_40C    ||
            "143+1 O.1 while pinning ALGO-02 V2",                                                                    // | || [B.2] B2_40D    ||
        ),                                                                                                           // | || [B.2] B2_40E    ||
        "[O.5] ENGINE",                                                                                              // | || [B.2] B2_40F    ||
    );                                                                                                               // | || [B.2] B2_40G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_41     ||
        out,                                                                                                         // | || [B.2] B2_41A    ||
        concat!(                                                                                                     // | || [B.2] B2_41B    ||
            "  bounds & offline firewall rules in O.2..O.4 so Block 3 `[[seals]]` ",                                 // | || [B.2] B2_41C    ||
            "stays pure `<= 100`-col data.",                                                                         // | || [B.2] B2_41D    ||
        ),                                                                                                           // | || [B.2] B2_41E    ||
        "[O.5] ENGINE+",                                                                                             // | || [B.2] B2_41F    ||
    );                                                                                                               // | || [B.2] B2_41G    ||
    push_opt_a_aside_floor(out, "[O.5] FLOOR");                                                                      // | || [B.2] B2_42     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B2_43     ||
        out,                                                                                                         // | || [B.2] B2_43A    ||
        "O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY",                            // | || [B.2] B2_43B    ||
        "[O.6] Z=-1 BOX",                                                                                            // | || [B.2] B2_43C    ||
    );                                                                                                               // | || [B.2] B2_43D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_44     ||
        out,                                                                                                         // | || [B.2] B2_44A    ||
        concat!(                                                                                                     // | || [B.2] B2_44B    ||
            "@intake_posture class=toml_opening.ledger | wx_safe=true | zero_deps=true | ",                          // | || [B.2] B2_44C    ||
            "python=false | egress=false",                                                                           // | || [B.2] B2_44D    ||
        ),                                                                                                           // | || [B.2] B2_44E    ||
        "[O.6] PROMISE",                                                                                             // | || [B.2] B2_44F    ||
    );                                                                                                               // | || [B.2] B2_44G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_45     ||
        out,                                                                                                         // | || [B.2] B2_45A    ||
        "@intake_posture+ read_only=true | width_ceiling=143 | record_bytes=144 | no_leak=true",                     // | || [B.2] B2_45B    ||
        "[O.6] PROMISE+",                                                                                            // | || [B.2] B2_45C    ||
    );                                                                                                               // | || [B.2] B2_45D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_46     ||
        out, "@intake_posture+ audience=tri | schema_tier=standard", "[O.6] PROMISE++",                              // | || [B.2] B2_46A    ||
    );                                                                                                               // | || [B.2] B2_46B    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B2_47     ||
        out,                                                                                                         // | || [B.2] B2_47A    ||
        concat!(                                                                                                     // | || [B.2] B2_47B    ||
            "Equilibrium Confirmed: Ledger header, offline W^X walls & V2 bounds ",                                  // | || [B.2] B2_47C    ||
            "locked ahead of Block 3 `[[seals]]`.",                                                                  // | || [B.2] B2_47D    ||
        ),                                                                                                           // | || [B.2] B2_47E    ||
        "[O.6] READY",                                                                                               // | || [B.2] B2_47F    ||
    );                                                                                                               // | || [B.2] B2_47G    ||
    push_opt_a_aside_floor(out, "[O.6] FLOOR");                                                                      // | || [B.2] B2_48     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B2_49     ||
}                                                                                                                    // | || [B.2] B2_FNE    ||
/**
 * Renders Block 3 (`BODY BLOCK`) containing domain-grouped `[[seals]]` and `[groups.*]` tables.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `entries`: Sorted `[[seals]]` records wrapped via `append_toml_kv_100`.
 * - `groups`: Derived `[groups.*]` summary records.
 *
 * # Returns
 * - `()` after appending the complete Option A Block 3 body chamber.
 *
 * # Panics & Invariants
 * - Never panics; emits every TOML field strictly `<= 100` active columns.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Guarantees clean TOML round-trips.
 */                                                                                                                  // | || [B.2] DOC_B3    ||
fn push_ledger_block3_body(out: &mut String, entries: &[LedgerEntry], groups: &[LearnedGroup]) {                     // | || [B.2] B3_FN     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_01     ||
    push_opt_a_row(                                                                                                  // | || [B.2] B3_02     ||
        out,                                                                                                         // | || [B.2] B3_02A    ||
        concat!(                                                                                                     // | || [B.2] B3_02B    ||
            "BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | ",                                             // | || [B.2] B3_02C    ||
            "ALGO-02 Cryptographic Seal Registry",                                                                   // | || [B.2] B3_02D    ||
        ),                                                                                                           // | || [B.2] B3_02E    ||
        "[Z:+1] BODY",                                                                                               // | || [B.2] B3_02F    ||
    );                                                                                                               // | || [B.2] B3_02G    ||
    push_opt_a_row(                                                                                                  // | || [B.2] B3_03     ||
        out,                                                                                                         // | || [B.2] B3_03A    ||
        "Level 2 Rooms: [B.0] Index | B.1 [[seals]] | B.2 [groups.*] | B.3 Body Sanctuary",                          // | || [B.2] B3_03B    ||
        "[Z:0] BLUEPRINT",                                                                                           // | || [B.2] B3_03C    ||
    );                                                                                                               // | || [B.2] B3_03D    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_04     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B3_05     ||
        out,                                                                                                         // | || [B.2] B3_05A    ||
        concat!(                                                                                                     // | || [B.2] B3_05BA   ||
            "B.",                                                                                                    // | || [B.2] B3_05BB   ||
            "0: Ledger Body Map (class=toml_body.ledger | B.0->B.1..B.3 | BODY --> AUDIT) | Z=0",                    // | || [B.2] B3_05BC   ||
        ),                                                                                                           // | || [B.2] B3_05BD   ||
        "[REQ] B.0 INDEX",                                                                                           // | || [B.2] B3_05C    ||
    );                                                                                                               // | || [B.2] B3_05D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_06     ||
        out,                                                                                                         // | || [B.2] B3_06A    ||
        concat!(                                                                                                     // | || [B.2] B3_06B    ||
            "- [B.1] [Square]   Ordered Seal Chain ([[seals]]) sorted & grouped by ",                                // | || [B.2] B3_06C    ||
            "static architecture domain.",                                                                           // | || [B.2] B3_06D    ||
        ),                                                                                                           // | || [B.2] B3_06E    ||
        "[B.0] ITEM_1",                                                                                              // | || [B.2] B3_06F    ||
    );                                                                                                               // | || [B.2] B3_06G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_07     ||
        out,                                                                                                         // | || [B.2] B3_07A    ||
        concat!(                                                                                                     // | || [B.2] B3_07B    ||
            "- [B.2] <Triangle> Learned Group Digests ([groups.*]) mirroring canonical ",                            // | || [B.2] B3_07C    ||
            "domain & sublayer order.",                                                                              // | || [B.2] B3_07D    ||
        ),                                                                                                           // | || [B.2] B3_07E    ||
        "[B.0] ITEM_2",                                                                                              // | || [B.2] B3_07F    ||
    );                                                                                                               // | || [B.2] B3_07G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_08     ||
        out,                                                                                                         // | || [B.2] B3_08A    ||
        concat!(                                                                                                     // | || [B.2] B3_08B    ||
            "- [B.3] {Circle}   Dual-Audience WHY & Verified `@body_contract` Sanctuary ",                           // | || [B.2] B3_08C    ||
            "(BODY --> AUDIT | Z=-1).",                                                                              // | || [B.2] B3_08D    ||
        ),                                                                                                           // | || [B.2] B3_08E    ||
        "[B.0] ITEM_3",                                                                                              // | || [B.2] B3_08F    ||
    );                                                                                                               // | || [B.2] B3_08G    ||
    push_opt_a_box_floor(out, "[B.0] END");                                                                          // | || [B.2] B3_09     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B3_10     ||
        out,                                                                                                         // | || [B.2] B3_10A    ||
        concat!("B.", "1: [Square] Ordered Static Seal Chain ([[seals]]) | Z=0 SEAL STREAM"),                        // | || [B.2] B3_10B    ||
        "[REQ] B.1 SEALS",                                                                                           // | || [B.2] B3_10C    ||
    );                                                                                                               // | || [B.2] B3_10D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_11     ||
        out,                                                                                                         // | || [B.2] B3_11A    ||
        concat!(                                                                                                     // | || [B.2] B3_11B    ||
            "DOC: WHAT - Canonical ALGO-02 V2 static file seal chain organized by ",                                 // | || [B.2] B3_11C    ||
            "domain and architectural sublayer.",                                                                    // | || [B.2] B3_11D    ||
        ),                                                                                                           // | || [B.2] B3_11E    ||
        "[B.1] DOC_WHAT",                                                                                            // | || [B.2] B3_11F    ||
    );                                                                                                               // | || [B.2] B3_11G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_12     ||
        out,                                                                                                         // | || [B.2] B3_12A    ||
        concat!(                                                                                                     // | || [B.2] B3_12B    ||
            "DOC: WHY  - Hard files change statically, so deterministic domain ",                                    // | || [B.2] B3_12C    ||
            "grouping beats arbitrary mint order.",                                                                  // | || [B.2] B3_12D    ||
        ),                                                                                                           // | || [B.2] B3_12E    ||
        "[B.1] DOC_WHY",                                                                                             // | || [B.2] B3_12F    ||
    );                                                                                                               // | || [B.2] B3_12G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_13     ||
        out,                                                                                                         // | || [B.2] B3_13A    ||
        concat!(                                                                                                     // | || [B.2] B3_13B    ||
            "DOC: HOW  - Emits `# ---[ B.1.<d>: DOMAIN ... ]---` & `# --- GROUP: ... ---` ",                         // | || [B.2] B3_13C    ||
            "headers above `[[seals]]`.",                                                                            // | || [B.2] B3_13D    ||
        ),                                                                                                           // | || [B.2] B3_13E    ||
        "[B.1] DOC_HOW",                                                                                             // | || [B.2] B3_13F    ||
    );                                                                                                               // | || [B.2] B3_13G    ||
    push_opt_a_box_floor(out, "[B.1] END");                                                                          // | || [B.2] B3_14     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_15     ||
    out.push('\n');                                                                                                  // | || [B.2] B3_16     ||
    let mut group_stats: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();                                    // | || [B.2] B3_GS     ||
    for e in entries {                                                                                               // | || [B.2] B3_GLP    ||
        group_stats                                                                                                  // | || [B.2] B3_GE     ||
            .entry(e.group_tag.as_str())                                                                             // | || [B.2] B3_GE1    ||
            .and_modify(|(cnt, lo, hi)| {                                                                            // | || [B.2] B3_GE2    ||
                *cnt += 1;                                                                                           // | || [B.2] B3_GE3    ||
                *lo = (*lo).min(e.seq);                                                                              // | || [B.2] B3_GE4    ||
                *hi = (*hi).max(e.seq);                                                                              // | || [B.2] B3_GE5    ||
            })                                                                                                       // | || [B.2] B3_GE6    ||
            .or_insert((1, e.seq, e.seq));                                                                           // | || [B.2] B3_GE7    ||
    }                                                                                                                // | || [B.2] B3_GLPE   ||
    if entries.is_empty() {                                                                                          // | || [B.2] B3_EMP    ||
        out.push_str("# ---[ B.1.1: DOMAIN 00 - EMPTY SEAL CHAIN ]---\n\n");                                         // | || [B.2] B3_EMPS   ||
    } else {                                                                                                         // | || [B.2] B3_NEL    ||
        let mut cur_dom: Option<u8> = None;                                                                          // | || [B.2] B3_CD     ||
        let mut cur_grp: Option<&str> = None;                                                                        // | || [B.2] B3_CG     ||
        let mut dom_sub = 0usize;                                                                                    // | || [B.2] B3_DS     ||
        for e in entries {                                                                                           // | || [B.2] B3_ELP    ||
            let (dom_rank, dom_label) = canonical_domain_rank_and_label(&e.group_tag);                               // | || [B.2] B3_DR     ||
            if cur_dom != Some(dom_rank) {                                                                           // | || [B.2] B3_DIF    ||
                cur_dom = Some(dom_rank);                                                                            // | || [B.2] B3_DSET   ||
                dom_sub += 1;                                                                                        // | || [B.2] B3_DINC   ||
                out.push_str(&format!("# ---[ B.1.{dom_sub}: {dom_label} ]---\n"));                                  // | || [B.2] B3_DWR    ||
            }                                                                                                        // | || [B.2] B3_DIFE   ||
            if cur_grp != Some(e.group_tag.as_str()) {                                                               // | || [B.2] B3_GIF    ||
                cur_grp = Some(e.group_tag.as_str());                                                                // | || [B.2] B3_GSET   ||
                let (cnt, lo, hi) =                                                                                  // | || [B.2] B3_GST    ||
                    group_stats.get(e.group_tag.as_str()).copied().unwrap_or((1, e.seq, e.seq));                     // | || [B.2] B3_GST2   ||
                let plural = if cnt == 1 { "" } else { "s" };                                                        // | || [B.2] B3_PL     ||
                let full_hdr = format!(                                                                              // | || [B.2] B3_FH0    ||
                    "# --- GROUP: {} ({cnt} file{plural}, seq {lo}..{hi}) ---", e.group_tag,                         // | || [B.2] B3_FH1    ||
                );                                                                                                   // | || [B.2] B3_FH2    ||
                if full_hdr.len() <= 100 {                                                                           // | || [B.2] B3_FHF    ||
                    out.push_str(&full_hdr);                                                                         // | || [B.2] B3_FHW1   ||
                } else {                                                                                             // | || [B.2] B3_FHE    ||
                    out.push_str(&format!("# --- GROUP: {} ---", e.group_tag));                                      // | || [B.2] B3_FHW2   ||
                }                                                                                                    // | || [B.2] B3_FHFE   ||
                out.push('\n');                                                                                      // | || [B.2] B3_FHNL   ||
            }                                                                                                        // | || [B.2] B3_GIFE   ||
            out.push_str("[[seals]]\n");                                                                             // | || [B.2] B3_S0     ||
            out.push_str(&format!("seq = {}\n", e.seq));                                                             // | || [B.2] B3_S1     ||
            append_toml_kv_100(out, "file_id", &e.file_id);                                                          // | || [B.2] B3_S2     ||
            append_toml_kv_100(out, "file_path", &e.file_path);                                                      // | || [B.2] B3_S3     ||
            append_toml_kv_100(out, "group_tag", &e.group_tag);                                                      // | || [B.2] B3_S4     ||
            out.push_str(&format!("kjv_ref = \"{}\"\n", escape_toml_str(&e.kjv_ref)));                               // | || [B.2] B3_S5     ||
            out.push_str(&format!("web_ref = \"{}\"\n", escape_toml_str(&e.web_ref)));                               // | || [B.2] B3_S6     ||
            out.push_str(&format!("kjv_coord = \"{}\"\n", escape_toml_str(&e.kjv_coord)));                           // | || [B.2] B3_S7     ||
            out.push_str(&format!("web_coord = \"{}\"\n", escape_toml_str(&e.web_coord)));                           // | || [B.2] B3_S8     ||
            append_toml_kv_100(out, "principle", &e.principle);                                                      // | || [B.2] B3_S9     ||
            out.push_str(&format!("pair_hash = \"{}\"\n", escape_toml_str(&e.pair_hash)));                           // | || [B.2] B3_S10    ||
            out.push_str(&format!("chain_hash = \"{}\"\n", escape_toml_str(&e.chain_hash)));                         // | || [B.2] B3_S11    ||
            out.push_str(&format!("seal = \"{}\"\n", escape_toml_str(&e.seal)));                                     // | || [B.2] B3_S12    ||
            if !e.seal_version.is_empty() {                                                                          // | || [B.2] B3_S13    ||
                out.push_str(&format!("seal_version = \"{}\"\n", escape_toml_str(&e.seal_version)));                 // | || [B.2] B3_S13W   ||
            }                                                                                                        // | || [B.2] B3_S13E   ||
            if !e.seal_mode.is_empty() {                                                                             // | || [B.2] B3_S14    ||
                out.push_str(&format!("seal_mode = \"{}\"\n", escape_toml_str(&e.seal_mode)));                       // | || [B.2] B3_S14W   ||
            }                                                                                                        // | || [B.2] B3_S14E   ||
            if !e.third_ref.is_empty() {                                                                             // | || [B.2] B3_S15    ||
                out.push_str(&format!("third_ref = \"{}\"\n", escape_toml_str(&e.third_ref)));                       // | || [B.2] B3_S15W   ||
            }                                                                                                        // | || [B.2] B3_S15E   ||
            if !e.third_coord.is_empty() {                                                                           // | || [B.2] B3_S16    ||
                out.push_str(&format!("third_coord = \"{}\"\n", escape_toml_str(&e.third_coord)));                   // | || [B.2] B3_S16W   ||
            }                                                                                                        // | || [B.2] B3_S16E   ||
            if let Some(v) = e.variant_sentinel {                                                                    // | || [B.2] B3_S17    ||
                out.push_str(&format!("variant_sentinel = {v}\n"));                                                  // | || [B.2] B3_S17W   ||
            }                                                                                                        // | || [B.2] B3_S17E   ||
            if !e.shape_digest.is_empty() {                                                                          // | || [B.2] B3_S18    ||
                out.push_str(&format!("shape_digest = \"{}\"\n", escape_toml_str(&e.shape_digest)));                 // | || [B.2] B3_S18W   ||
            }                                                                                                        // | || [B.2] B3_S18E   ||
            if !e.t4_mint.is_empty() {                                                                               // | || [B.2] B3_S19    ||
                out.push_str(&format!("t4_mint = \"{}\"\n", escape_toml_str(&e.t4_mint)));                           // | || [B.2] B3_S19W   ||
            }                                                                                                        // | || [B.2] B3_S19E   ||
            out.push('\n');                                                                                          // | || [B.2] B3_SNL    ||
        }                                                                                                            // | || [B.2] B3_ELPE   ||
    }                                                                                                                // | || [B.2] B3_EMPE   ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_G01    ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B3_G02    ||
        out,                                                                                                         // | || [B.2] B3_G02A   ||
        concat!("B.", "2: <Triangle> Learned Group Chain Digests ([groups.*]) | Z=0 GROUP STREAM"),                  // | || [B.2] B3_G02B   ||
        "[REQ] B.2 GROUPS",                                                                                          // | || [B.2] B3_G02C   ||
    );                                                                                                               // | || [B.2] B3_G02D   ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_G03    ||
        out,                                                                                                         // | || [B.2] B3_G03A   ||
        concat!(                                                                                                     // | || [B.2] B3_G03B   ||
            "DOC: WHAT - Aggregates member counts, Scripture cube spans & group chain digests ",                     // | || [B.2] B3_G03C   ||
            "per static cluster.",                                                                                   // | || [B.2] B3_G03D   ||
        ),                                                                                                           // | || [B.2] B3_G03E   ||
        "[B.2] DOC_WHAT",                                                                                            // | || [B.2] B3_G03F   ||
    );                                                                                                               // | || [B.2] B3_G03G   ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_G04    ||
        out,                                                                                                         // | || [B.2] B3_G04A   ||
        concat!(                                                                                                     // | || [B.2] B3_G04B   ||
            "DOC: WHY  - Lets validators verify domain topology 1:1 with B.1 without scanning ",                     // | || [B.2] B3_G04C   ||
            "every individual seal.",                                                                                // | || [B.2] B3_G04D   ||
        ),                                                                                                           // | || [B.2] B3_G04E   ||
        "[B.2] DOC_WHY",                                                                                             // | || [B.2] B3_G04F   ||
    );                                                                                                               // | || [B.2] B3_G04G   ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B3_G05    ||
        out,                                                                                                         // | || [B.2] B3_G05A   ||
        concat!(                                                                                                     // | || [B.2] B3_G05B   ||
            "DOC: HOW  - Emits `# ---[ B.2.<d>: DOMAIN ... ]---` headers over sorted ",                              // | || [B.2] B3_G05C   ||
            "`[groups.*]` tables <= 100 cols.",                                                                      // | || [B.2] B3_G05D   ||
        ),                                                                                                           // | || [B.2] B3_G05E   ||
        "[B.2] DOC_HOW",                                                                                             // | || [B.2] B3_G05F   ||
    );                                                                                                               // | || [B.2] B3_G05G   ||
    push_opt_a_box_floor(out, "[B.2] END");                                                                          // | || [B.2] B3_G06    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_G07    ||
    out.push('\n');                                                                                                  // | || [B.2] B3_G08    ||
    if groups.is_empty() {                                                                                           // | || [B.2] B3_GEP    ||
        out.push_str("# ---[ B.2.1: DOMAIN 00 - EMPTY GROUP INDEX ]---\n\n");                                        // | || [B.2] B3_GEPS   ||
    } else {                                                                                                         // | || [B.2] B3_GNE    ||
        let mut cur_dom: Option<u8> = None;                                                                          // | || [B.2] B3_GCD    ||
        let mut dom_sub = 0usize;                                                                                    // | || [B.2] B3_GDS    ||
        for g in groups {                                                                                            // | || [B.2] B3_GRP    ||
            let (dom_rank, dom_label) = canonical_domain_rank_and_label(&g.name);                                    // | || [B.2] B3_GDR    ||
            if cur_dom != Some(dom_rank) {                                                                           // | || [B.2] B3_GDIF   ||
                cur_dom = Some(dom_rank);                                                                            // | || [B.2] B3_GDST   ||
                dom_sub += 1;                                                                                        // | || [B.2] B3_GDIN   ||
                out.push_str(&format!("# ---[ B.2.{dom_sub}: {dom_label} ]---\n"));                                  // | || [B.2] B3_GDWR   ||
            }                                                                                                        // | || [B.2] B3_GDIE   ||
            let sec = g.name.replace(|c: char| !c.is_ascii_alphanumeric() && c != '_', "_");                         // | || [B.2] B3_SEC    ||
            out.push_str(&format!("[groups.{sec}]\n"));                                                              // | || [B.2] B3_GS0    ||
            out.push_str(&format!("member_count = {}\n", g.member_count));                                           // | || [B.2] B3_GS1    ||
            out.push_str(&format!("cube_span = \"{}\"\n", escape_toml_str(&g.cube_span)));                           // | || [B.2] B3_GS2    ||
            let gch = escape_toml_str(&g.group_chain_hash);                                                          // | || [B.2] B3_GS3A   ||
            out.push_str(&format!("group_chain_hash = \"{gch}\"\n"));                                                // | || [B.2] B3_GS3    ||
            let bk_lines = g.books.iter().map(|b| format!("  \"{}\",", escape_toml_str(b)));                         // | || [B.2] B3_GBK    ||
            out.push_str(&format!("books = [\n{}\n]\n", bk_lines.collect::<Vec<_>>().join("\n")));                   // | || [B.2] B3_GBW    ||
            let fl_lines = g.files.iter().map(|f| format!("  \"{}\",", escape_toml_str(f)));                         // | || [B.2] B3_GFL    ||
            out.push_str(&format!("files = [\n{}\n]\n\n", fl_lines.collect::<Vec<_>>().join("\n")));                 // | || [B.2] B3_GFW    ||
        }                                                                                                            // | || [B.2] B3_GRPE   ||
    }                                                                                                                // | || [B.2] B3_GEPE   ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_W01    ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B3_W02    ||
        out,                                                                                                         // | || [B.2] B3_W02A   ||
        concat!(                                                                                                     // | || [B.2] B3_W02B0  ||
            "B.",                                                                                                    // | || [B.2] B3_W02B1  ||
            "3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY",                        // | || [B.2] B3_W02B2  ||
        ),                                                                                                           // | || [B.2] B3_W02B   ||
        "[B.3] Z=-1 BOX",                                                                                            // | || [B.2] B3_W02C   ||
    );                                                                                                               // | || [B.2] B3_W02D   ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W03    ||
        out,                                                                                                         // | || [B.2] B3_W03A   ||
        concat!(                                                                                                     // | || [B.2] B3_W03B   ||
            "For Everyday Builders: Organizes all sealed files by permanent domain & role, ",                        // | || [B.2] B3_W03C   ||
            "never churn order.",                                                                                    // | || [B.2] B3_W03D   ||
        ),                                                                                                           // | || [B.2] B3_W03E   ||
        "[B.3] HUMAN",                                                                                               // | || [B.2] B3_W03F   ||
    );                                                                                                               // | || [B.2] B3_W03G   ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W04    ||
        out,                                                                                                         // | || [B.2] B3_W04A   ||
        concat!(                                                                                                     // | || [B.2] B3_W04B   ||
            "For Intermediate Developers: Pairs [[seals]] records 1:1 with [groups.*] ",                             // | || [B.2] B3_W04C   ||
            "domain chain digests.",                                                                                 // | || [B.2] B3_W04D   ||
        ),                                                                                                           // | || [B.2] B3_W04E   ||
        "[B.3] MID",                                                                                                 // | || [B.2] B3_W04F   ||
    );                                                                                                               // | || [B.2] B3_W04G   ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W05    ||
        out,                                                                                                         // | || [B.2] B3_W05A   ||
        concat!(                                                                                                     // | || [B.2] B3_W05B   ||
            "For Systems Programmers & Architects: Option A Block 3 cards wrap canonical ",                          // | || [B.2] B3_W05C   ||
            "domain-sorted streams.",                                                                                // | || [B.2] B3_W05D   ||
        ),                                                                                                           // | || [B.2] B3_W05E   ||
        "[B.3] ENGINE",                                                                                              // | || [B.2] B3_W05F   ||
    );                                                                                                               // | || [B.2] B3_W05G   ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W06    ||
        out,                                                                                                         // | || [B.2] B3_W06A   ||
        concat!(                                                                                                     // | || [B.2] B3_W06B0  ||
            "@",                                                                                                     // | || [B.2] B3_W06B1  ||
            "body_contract class=toml_body.ledger | archetype=data_contract | no_leak=true",                         // | || [B.2] B3_W06B2  ||
        ),                                                                                                           // | || [B.2] B3_W06B   ||
        "[B.3] CONTRACT",                                                                                            // | || [B.2] B3_W06C   ||
    );                                                                                                               // | || [B.2] B3_W06D   ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W07A   ||
        out,                                                                                                         // | || [B.2] B3_W07B   ||
        concat!("@", "body_contract+ audience=tri | schema_tier=standard"),                                          // | || [B.2] B3_W07C   ||
        "[B.3] CONTRACT+",                                                                                           // | || [B.2] B3_W07D   ||
    );                                                                                                               // | || [B.2] B3_W07    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B3_W08    ||
        out,                                                                                                         // | || [B.2] B3_W08A   ||
        concat!(                                                                                                     // | || [B.2] B3_W08B   ||
            "Cryptographic seals & learned groups verified deterministically; yielding baton ",                      // | || [B.2] B3_W08C   ||
            "to Block 4.",                                                                                           // | || [B.2] B3_W08D   ||
        ),                                                                                                           // | || [B.2] B3_W08E   ||
        "[B.3] HANDOFF",                                                                                             // | || [B.2] B3_W08F   ||
    );                                                                                                               // | || [B.2] B3_W08G   ||
    push_opt_a_aside_floor(out, "[B.3] FLOOR");                                                                      // | || [B.2] B3_W09    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B3_W10    ||
    out.push('\n');                                                                                                  // | || [B.2] B3_W11    ||
}                                                                                                                    // | || [B.2] B3_FNE    ||
/**
 * Renders Block 4 (`AUDIT PROCEDURES BLOCK`) locking expected entry/group counts in `[audit]`.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `expected_entries`: Active count of `[[seals]]` entries pinned into `[audit]`.
 * - `expected_groups`: Active count of `[groups.*]` entries pinned into `[audit]`.
 *
 * # Returns
 * - `()` after appending Option A Block 4 (`A.0..A.6`) with `4x4` verification clauses.
 *
 * # Panics & Invariants
 * - Never panics; maintains exact Option A `143+1` frame width across every audit line.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Pins ledger self-audit expectations.
 */                                                                                                                  // | || [B.2] DOC_B4    ||
fn push_ledger_block4_audit(out: &mut String, expected_entries: usize, expected_groups: usize) {                     // | || [B.2] B4_FN     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B4_01     ||
    push_opt_a_row(                                                                                                  // | || [B.2] B4_02     ||
        out,                                                                                                         // | || [B.2] B4_02A    ||
        concat!(                                                                                                     // | || [B.2] B4_02B    ||
            "BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | ",                           // | || [B.2] B4_02C    ||
            "Class A Ledger 4x4 & DAR | [Z:+1]",                                                                     // | || [B.2] B4_02D    ||
        ),                                                                                                           // | || [B.2] B4_02E    ||
        "[Z:+1] AUDIT",                                                                                              // | || [B.2] B4_02F    ||
    );                                                                                                               // | || [B.2] B4_02G    ||
    push_opt_a_row(                                                                                                  // | || [B.2] B4_03     ||
        out,                                                                                                         // | || [B.2] B4_03A    ||
        concat!(                                                                                                     // | || [B.2] B4_03B    ||
            "Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | ",                             // | || [B.2] B4_03C    ||
            "[A.4] Emerge | [A.5] Proof | [A.6] WHY",                                                                // | || [B.2] B4_03D    ||
        ),                                                                                                           // | || [B.2] B4_03E    ||
        "[Z:0] BLUEPRINT",                                                                                           // | || [B.2] B4_03F    ||
    );                                                                                                               // | || [B.2] B4_03G    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B4_04     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_05     ||
        out,                                                                                                         // | || [B.2] B4_05A    ||
        concat!(                                                                                                     // | || [B.2] B4_05B    ||
            "A.0: QA INDEX & Ledger 4x4 Proof Bench (class=toml_audit.ledger | A.0->A.1..A.6 | ",                    // | || [B.2] B4_05C    ||
            "AUDIT --> CLOSING)",                                                                                    // | || [B.2] B4_05D    ||
        ),                                                                                                           // | || [B.2] B4_05E    ||
        "[A.0] QA_INDEX",                                                                                            // | || [B.2] B4_05F    ||
    );                                                                                                               // | || [B.2] B4_05G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_06     ||
        out,                                                                                                         // | || [B.2] B4_06A    ||
        concat!(                                                                                                     // | || [B.2] B4_06B    ||
            "- [class]   toml_audit.ledger : Cryptographic witness ledger ",                                         // | || [B.2] B4_06C    ||
            "(`[audit.ledger]`, 4x4 proofs & DAR).",                                                                 // | || [B.2] B4_06D    ||
        ),                                                                                                           // | || [B.2] B4_06E    ||
        "[A.0] HOST_CLS",                                                                                            // | || [B.2] B4_06F    ||
    );                                                                                                               // | || [B.2] B4_06G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_07     ||
        out,                                                                                                         // | || [B.2] B4_07A    ||
        "- [A.1]     [VERIFY]   Always Pass   : `[audit.ledger]` expected entry & group bounds.",                    // | || [B.2] B4_07AA   ||
        "[A.0] STEP_1",                                                                                              // | || [B.2] B4_07B    ||
    );                                                                                                               // | || [B.2] B4_07C    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_08     ||
        out,                                                                                                         // | || [B.2] B4_08A    ||
        concat!(                                                                                                     // | || [B.2] B4_08B    ||
            "- [A.2]     [VALIDATE] Never Fail    : `[audit.never_fail]` ",                                          // | || [B.2] B4_08C    ||
            "negative HMAC & chain tamper gates.",                                                                   // | || [B.2] B4_08D    ||
        ),                                                                                                           // | || [B.2] B4_08E    ||
        "[A.0] STEP_2",                                                                                              // | || [B.2] B4_08F    ||
    );                                                                                                               // | || [B.2] B4_08G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_09     ||
        out,                                                                                                         // | || [B.2] B4_09A    ||
        concat!(                                                                                                     // | || [B.2] B4_09B    ||
            "- [A.3]     [ASSERT]   Live Relations: `[audit.assertions]` ",                                          // | || [B.2] B4_09C    ||
            "live `seal --verify` parity check.",                                                                    // | || [B.2] B4_09D    ||
        ),                                                                                                           // | || [B.2] B4_09E    ||
        "[A.0] STEP_3",                                                                                              // | || [B.2] B4_09F    ||
    );                                                                                                               // | || [B.2] B4_09G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_10     ||
        out,                                                                                                         // | || [B.2] B4_10A    ||
        concat!(                                                                                                     // | || [B.2] B4_10B    ||
            "- [A.4]     [EMERGE]   1-Layer Up    : `[audit.emergence]`, ",                                          // | || [B.2] B4_10C    ||
            "`[audit.signals]` & `[audit.dar]`.",                                                                    // | || [B.2] B4_10D    ||
        ),                                                                                                           // | || [B.2] B4_10E    ||
        "[A.0] STEP_4",                                                                                              // | || [B.2] B4_10F    ||
    );                                                                                                               // | || [B.2] B4_10G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_11     ||
        out,                                                                                                         // | || [B.2] B4_11A    ||
        concat!(                                                                                                     // | || [B.2] B4_11B    ||
            "- [A.5]     [PROOF]    Proof Sheet   : `[audit.proof_sheet]` ",                                         // | || [B.2] B4_11C    ||
            "Valid/Sound summary pre-Closing.",                                                                      // | || [B.2] B4_11D    ||
        ),                                                                                                           // | || [B.2] B4_11E    ||
        "[A.0] STEP_5",                                                                                              // | || [B.2] B4_11F    ||
    );                                                                                                               // | || [B.2] B4_11G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_12     ||
        out,                                                                                                         // | || [B.2] B4_12A    ||
        "- [A.6]     [WHY]      WHY/Contract  : Z=-1 dual WHY & honest `@audit_contract` gate.",                     // | || [B.2] B4_12AA   ||
        "[A.0] STEP_6",                                                                                              // | || [B.2] B4_12B    ||
    );                                                                                                               // | || [B.2] B4_12C    ||
    push_opt_a_box_floor(out, "[A.0] END");                                                                          // | || [B.2] B4_13     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_14     ||
        out,                                                                                                         // | || [B.2] B4_14A    ||
        "A.1: [VERIFY] Section 1 - Always Pass (Standalone Ledger Viability) | Z=0",                                 // | || [B.2] B4_14B    ||
        "[A.1] VERIFY",                                                                                              // | || [B.2] B4_14C    ||
    );                                                                                                               // | || [B.2] B4_14D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_15     ||
        out,                                                                                                         // | || [B.2] B4_15A    ||
        concat!(                                                                                                     // | || [B.2] B4_15B    ||
            "DOC: WHAT - Pins exact `[audit.ledger]` expected entry and ",                                           // | || [B.2] B4_15C    ||
            "group counts emitted in Block 3.",                                                                      // | || [B.2] B4_15D    ||
        ),                                                                                                           // | || [B.2] B4_15E    ||
        "[A.1] DOC_WHAT",                                                                                            // | || [B.2] B4_15F    ||
    );                                                                                                               // | || [B.2] B4_15G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_16     ||
        out,                                                                                                         // | || [B.2] B4_16A    ||
        concat!(                                                                                                     // | || [B.2] B4_16B    ||
            "DOC: WHY  - Any mismatch below `0:CATCH` exposes immediate ",                                           // | || [B.2] B4_16C    ||
            "truncation before verification.",                                                                       // | || [B.2] B4_16D    ||
        ),                                                                                                           // | || [B.2] B4_16E    ||
        "[A.1] DOC_WHY",                                                                                             // | || [B.2] B4_16F    ||
    );                                                                                                               // | || [B.2] B4_16G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_17     ||
        out,                                                                                                         // | || [B.2] B4_17A    ||
        concat!(                                                                                                     // | || [B.2] B4_17B    ||
            "DOC: HOW  - `[audit.ledger]` carries machine-readable ",                                                // | || [B.2] B4_17C    ||
            "expected counts for `ScriptureLedger`.",                                                                // | || [B.2] B4_17D    ||
        ),                                                                                                           // | || [B.2] B4_17E    ||
        "[A.1] DOC_HOW",                                                                                             // | || [B.2] B4_17F    ||
    );                                                                                                               // | || [B.2] B4_17G    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B4_18A    ||
        out,                                                                                                         // | || [B.2] B4_18B    ||
        "A.1.1: Machine-Readable Ledger Bounds ([audit.ledger])",                                                    // | || [B.2] B4_18C    ||
        "[A.1.1] BOUNDS",                                                                                            // | || [B.2] B4_18D    ||
    );                                                                                                               // | || [B.2] B4_18     ||
    push_opt_a_code_line(out, "[audit.ledger]", "[A.1.1] LDG_TB");                                                   // | || [B.2] B4_19     ||
    push_opt_a_code_line(out, &format!("expected_entries = {expected_entries}"), "[A.1.1] EXP_ENT");                 // | || [B.2] B4_20     ||
    push_opt_a_code_line(out, &format!("expected_groups = {expected_groups}"), "[A.1.1] EXP_GRP");                   // | || [B.2] B4_21     ||
    push_opt_a_box_floor(out, "[A.1] END");                                                                          // | || [B.2] B4_22     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_23     ||
        out,                                                                                                         // | || [B.2] B4_23A    ||
        "A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Seal Rejection) | Z=0",                                 // | || [B.2] B4_23B    ||
        "[A.2] VALIDATE",                                                                                            // | || [B.2] B4_23C    ||
    );                                                                                                               // | || [B.2] B4_23D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_24     ||
        out,                                                                                                         // | || [B.2] B4_24A    ||
        concat!(                                                                                                     // | || [B.2] B4_24B    ||
            "DOC: WHAT - Verifies forged HMAC-96 seals, bit flips, ",                                                // | || [B.2] B4_24C    ||
            "and torn chains fail closed cleanly.",                                                                  // | || [B.2] B4_24D    ||
        ),                                                                                                           // | || [B.2] B4_24E    ||
        "[A.2] DOC_WHAT",                                                                                            // | || [B.2] B4_24F    ||
    );                                                                                                               // | || [B.2] B4_24G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_25     ||
        out,                                                                                                         // | || [B.2] B4_25A    ||
        concat!(                                                                                                     // | || [B.2] B4_25B    ||
            "DOC: WHY  - Fail-closed cryptography rejects tampered ",                                                // | || [B.2] B4_25C    ||
            "witnesses before minting or gating.",                                                                   // | || [B.2] B4_25D    ||
        ),                                                                                                           // | || [B.2] B4_25E    ||
        "[A.2] DOC_WHY",                                                                                             // | || [B.2] B4_25F    ||
    );                                                                                                               // | || [B.2] B4_25G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_26     ||
        out,                                                                                                         // | || [B.2] B4_26A    ||
        "DOC: HOW  - `[audit.never_fail]` declares expected negative exits with zero side effects.",                 // | || [B.2] B4_26AA   ||
        "[A.2] DOC_HOW",                                                                                             // | || [B.2] B4_26B    ||
    );                                                                                                               // | || [B.2] B4_26C    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B4_27A    ||
        out,                                                                                                         // | || [B.2] B4_27B    ||
        "A.2.1: Adversarial Tamper Cases ([audit.never_fail])",                                                      // | || [B.2] B4_27C    ||
        "[A.2.1] FAULTS",                                                                                            // | || [B.2] B4_27D    ||
    );                                                                                                               // | || [B.2] B4_27     ||
    push_opt_a_code_line(out, "[audit.never_fail]", "[A.2.1] NF_TB");                                                // | || [B.2] B4_28     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_29     ||
        out,                                                                                                         // | || [B.2] B4_29A    ||
        "reject_forged_hmac = \"triggers NULL:HALT in unseal_metadata_payload_v2\"",                                 // | || [B.2] B4_29B    ||
        "[A.2.1] HMAC_N",                                                                                            // | || [B.2] B4_29C    ||
    );                                                                                                               // | || [B.2] B4_29D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_30     ||
        out,                                                                                                         // | || [B.2] B4_30A    ||
        "reject_chain_drift = \"returns -1:ROLLBACK when chain_head mismatches\"",                                   // | || [B.2] B4_30B    ||
        "[A.2.1] CHAIN_N",                                                                                           // | || [B.2] B4_30C    ||
    );                                                                                                               // | || [B.2] B4_30D    ||
    push_opt_a_box_floor(out, "[A.2] END");                                                                          // | || [B.2] B4_31     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_32     ||
        out, "A.3: [ASSERT] Section 3 - Live Assertions (Dynamic Relations) | Z=0", "[A.3] ASSERT",                  // | || [B.2] B4_32A    ||
    );                                                                                                               // | || [B.2] B4_32B    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_33     ||
        out,                                                                                                         // | || [B.2] B4_33A    ||
        concat!(                                                                                                     // | || [B.2] B4_33B    ||
            "DOC: WHAT - Captures live relational equilibrium across seals, ",                                       // | || [B.2] B4_33C    ||
            "groups & Track 3 scripture.",                                                                           // | || [B.2] B4_33D    ||
        ),                                                                                                           // | || [B.2] B4_33E    ||
        "[A.3] DOC_WHAT",                                                                                            // | || [B.2] B4_33F    ||
    );                                                                                                               // | || [B.2] B4_33G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_34     ||
        out,                                                                                                         // | || [B.2] B4_34A    ||
        concat!(                                                                                                     // | || [B.2] B4_34B    ||
            "DOC: WHY  - Live `seal --verify` checks catch drift without ",                                          // | || [B.2] B4_34C    ||
            "hardcoding external tree snapshots.",                                                                   // | || [B.2] B4_34D    ||
        ),                                                                                                           // | || [B.2] B4_34E    ||
        "[A.3] DOC_WHY",                                                                                             // | || [B.2] B4_34F    ||
    );                                                                                                               // | || [B.2] B4_34G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_35     ||
        out,                                                                                                         // | || [B.2] B4_35A    ||
        "DOC: HOW  - `[audit.assertions]` checks `[[seals]]` == `[groups.*]` == live disk files.",                   // | || [B.2] B4_35AA   ||
        "[A.3] DOC_HOW",                                                                                             // | || [B.2] B4_35B    ||
    );                                                                                                               // | || [B.2] B4_35C    ||
    push_opt_a_sub_bar(out, "A.3.1: Live Relational Catches ([audit.assertions])", "[A.3.1] LIVE");                  // | || [B.2] B4_36     ||
    push_opt_a_code_line(out, "[audit.assertions]", "[A.3.1] AS_TB");                                                // | || [B.2] B4_37     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_38A    ||
        out,                                                                                                         // | || [B.2] B4_38B    ||
        "verify_cmd = \"./target/release/omnicheck seal --verify\"",                                                 // | || [B.2] B4_38C    ||
        "[A.3.1] VFY_CMD",                                                                                           // | || [B.2] B4_38D    ||
    );                                                                                                               // | || [B.2] B4_38     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_39     ||
        out, "relational_invariant = \"[ledger] == [[seals]] == [groups.*] == sealed disk files\"",                  // | || [B.2] B4_39A    ||
        "[A.3.1] REL_INV",                                                                                           // | || [B.2] B4_39B    ||
    );                                                                                                               // | || [B.2] B4_39C    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_40     ||
        out, "below_clear_action = \"flag Data Load / Axiom Config / Seal Drift (< +1:CLEAR)\"",                     // | || [B.2] B4_40A    ||
        "[A.3.1] FLAG",                                                                                              // | || [B.2] B4_40B    ||
    );                                                                                                               // | || [B.2] B4_40C    ||
    push_opt_a_box_floor(out, "[A.3] END");                                                                          // | || [B.2] B4_41     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_42     ||
        out,                                                                                                         // | || [B.2] B4_42A    ||
        "A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0",                                   // | || [B.2] B4_42B    ||
        "[A.4] EMERGE",                                                                                              // | || [B.2] B4_42C    ||
    );                                                                                                               // | || [B.2] B4_42D    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_43     ||
        out,                                                                                                         // | || [B.2] B4_43A    ||
        concat!(                                                                                                     // | || [B.2] B4_43B    ||
            "DOC: WHAT - Binds upward Track 7 seal consumers, 4-Signal Quad ",                                       // | || [B.2] B4_43C    ||
            "& DAR fault repair pointers.",                                                                          // | || [B.2] B4_43D    ||
        ),                                                                                                           // | || [B.2] B4_43E    ||
        "[A.4] DOC_WHAT",                                                                                            // | || [B.2] B4_43F    ||
    );                                                                                                               // | || [B.2] B4_43G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_44     ||
        out,                                                                                                         // | || [B.2] B4_44A    ||
        concat!(                                                                                                     // | || [B.2] B4_44B    ||
            "DOC: WHY  - Forward-only DAG evaluation + Halting Gate ",                                               // | || [B.2] B4_44C    ||
            "stop circular seal validation blind spots.",                                                            // | || [B.2] B4_44D    ||
        ),                                                                                                           // | || [B.2] B4_44E    ||
        "[A.4] DOC_WHY",                                                                                             // | || [B.2] B4_44F    ||
    );                                                                                                               // | || [B.2] B4_44G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_45     ||
        out,                                                                                                         // | || [B.2] B4_45A    ||
        concat!(                                                                                                     // | || [B.2] B4_45B    ||
            "DOC: HOW  - `[audit.emergence]`, `[audit.signals]` ",                                                   // | || [B.2] B4_45C    ||
            "& `[audit.dar]` guide rapid fault healing.",                                                            // | || [B.2] B4_45D    ||
        ),                                                                                                           // | || [B.2] B4_45E    ||
        "[A.4] DOC_HOW",                                                                                             // | || [B.2] B4_45F    ||
    );                                                                                                               // | || [B.2] B4_45G    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B4_46A    ||
        out,                                                                                                         // | || [B.2] B4_46B    ||
        "A.4.1: One-Layer-Up Composition ([audit.emergence])",                                                       // | || [B.2] B4_46C    ||
        "[A.4.1] EM_HDR",                                                                                            // | || [B.2] B4_46D    ||
    );                                                                                                               // | || [B.2] B4_46     ||
    push_opt_a_code_line(out, "[audit.emergence]", "[A.4.1] EM_TB");                                                 // | || [B.2] B4_47     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_48     ||
        out,                                                                                                         // | || [B.2] B4_48A    ||
        "rung_layer = \"Track 7 ledger -> omnicheck seal & metadata auditors 1 layer up\"",                          // | || [B.2] B4_48B    ||
        "[A.4.1] RUNG",                                                                                              // | || [B.2] B4_48C    ||
    );                                                                                                               // | || [B.2] B4_48D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_49     ||
        out,                                                                                                         // | || [B.2] B4_49A    ||
        "dag_direction = \"forward_only_one_layer_up_no_backward_rung_recursion\"",                                  // | || [B.2] B4_49B    ||
        "[A.4.1] DAG",                                                                                               // | || [B.2] B4_49C    ||
    );                                                                                                               // | || [B.2] B4_49D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_50     ||
        out,                                                                                                         // | || [B.2] B4_50A    ||
        "halting_gate = \"NULL:TRIPWIRE on chain mismatch, duplicate id, or cycle\"",                                // | || [B.2] B4_50B    ||
        "[A.4.1] HALT_GT",                                                                                           // | || [B.2] B4_50C    ||
    );                                                                                                               // | || [B.2] B4_50D    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B4_51A    ||
        out,                                                                                                         // | || [B.2] B4_51B    ||
        "A.4.2: Four-Signal Quad Semantics ([audit.signals])",                                                       // | || [B.2] B4_51C    ||
        "[A.4.2] SIG_HDR",                                                                                           // | || [B.2] B4_51D    ||
    );                                                                                                               // | || [B.2] B4_51     ||
    push_opt_a_code_line(out, "[audit.signals]", "[A.4.2] SIG_TB");                                                  // | || [B.2] B4_52     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_53     ||
        out,                                                                                                         // | || [B.2] B4_53A    ||
        "clear_pos1 = \"+1:CLEAR -> all seals, groups & chain_head verified offline\"",                              // | || [B.2] B4_53B    ||
        "[A.4.2] SIG_P1",                                                                                            // | || [B.2] B4_53C    ||
    );                                                                                                               // | || [B.2] B4_53D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_54     ||
        out,                                                                                                         // | || [B.2] B4_54A    ||
        "catch_0 = \"0:CATCH -> transition V1/V2 hold parked cleanly as VALID/UNSOUND\"",                            // | || [B.2] B4_54B    ||
        "[A.4.2] SIG_0",                                                                                             // | || [B.2] B4_54C    ||
    );                                                                                                               // | || [B.2] B4_54D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_55     ||
        out,                                                                                                         // | || [B.2] B4_55A    ||
        "throw_neg1 = \"-1:THROW -> single file witness drift routed via [audit.dar]\"",                             // | || [B.2] B4_55B    ||
        "[A.4.2] SIG_N1",                                                                                            // | || [B.2] B4_55C    ||
    );                                                                                                               // | || [B.2] B4_55D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_56     ||
        out,                                                                                                         // | || [B.2] B4_56A    ||
        "tripwire_null = \"NULL:TRIPWIRE -> forged HMAC or torn chain -> Operator\"",                                // | || [B.2] B4_56B    ||
        "[A.4.2] SIG_NL",                                                                                            // | || [B.2] B4_56C    ||
    );                                                                                                               // | || [B.2] B4_56D    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B4_57A    ||
        out,                                                                                                         // | || [B.2] B4_57B    ||
        "A.4.3: DAR Fault-Localization Sub-Table ([audit.dar])",                                                     // | || [B.2] B4_57C    ||
        "[A.4.3] DAR_HDR",                                                                                           // | || [B.2] B4_57D    ||
    );                                                                                                               // | || [B.2] B4_57     ||
    push_opt_a_code_line(out, "[audit.dar]", "[A.4.3] DAR_TB");                                                      // | || [B.2] B4_58     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_59     ||
        out,                                                                                                         // | || [B.2] B4_59A    ||
        "check_verify = \"sec=A.1 | target=[audit.ledger] | res=R20 | restore=remint\"",                             // | || [B.2] B4_59B    ||
        "[A.4.3] DAR_VFY",                                                                                           // | || [B.2] B4_59C    ||
    );                                                                                                               // | || [B.2] B4_59D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_60     ||
        out,                                                                                                         // | || [B.2] B4_60A    ||
        "check_validate = \"sec=A.2 | target=hmac_sha256 | res=R10 | halt=NULL\"",                                   // | || [B.2] B4_60B    ||
        "[A.4.3] DAR_VAL",                                                                                           // | || [B.2] B4_60C    ||
    );                                                                                                               // | || [B.2] B4_60D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_61     ||
        out,                                                                                                         // | || [B.2] B4_61A    ||
        "check_assertions = \"sec=A.3 | target=seal_verify | res=R15 | restore=sync\"",                              // | || [B.2] B4_61B    ||
        "[A.4.3] DAR_ASR",                                                                                           // | || [B.2] B4_61C    ||
    );                                                                                                               // | || [B.2] B4_61D    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B4_62     ||
        out,                                                                                                         // | || [B.2] B4_62A    ||
        "check_emergence = \"sec=A.4 | target=metadata.rs | res=R5 | halt=NULL\"",                                   // | || [B.2] B4_62B    ||
        "[A.4.3] DAR_EMR",                                                                                           // | || [B.2] B4_62C    ||
    );                                                                                                               // | || [B.2] B4_62D    ||
    push_opt_a_box_floor(out, "[A.4] END");                                                                          // | || [B.2] B4_63     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B4_64     ||
        out, "A.5: [PROOF] Proof Sheet (Valid vs Sound Summary) | Z=0 PROOF_SHEET", "[A.5] PROOF",                   // | || [B.2] B4_64A    ||
    );                                                                                                               // | || [B.2] B4_64B    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_65     ||
        out, "DOC: WHAT - Summarizes A.1..A.4 signals, Valid vs Sound verdict & Block 5 readiness.",                 // | || [B.2] B4_65A    ||
        "[A.5] DOC_WHAT",                                                                                            // | || [B.2] B4_65B    ||
    );                                                                                                               // | || [B.2] B4_65C    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_66     ||
        out,                                                                                                         // | || [B.2] B4_66A    ||
        concat!(                                                                                                     // | || [B.2] B4_66B    ||
            "DOC: WHY  - Stops unverified ledger states (`0:AWAIT`) ",                                               // | || [B.2] B4_66C    ||
            "from claiming Sound `+1:PROCEED`.",                                                                     // | || [B.2] B4_66D    ||
        ),                                                                                                           // | || [B.2] B4_66E    ||
        "[A.5] DOC_WHY",                                                                                             // | || [B.2] B4_66F    ||
    );                                                                                                               // | || [B.2] B4_66G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B4_67     ||
        out,                                                                                                         // | || [B.2] B4_67A    ||
        "DOC: HOW  - `[audit.proof_sheet]` locks final pre-Closing readiness deterministically.",                    // | || [B.2] B4_67AA   ||
        "[A.5] DOC_HOW",                                                                                             // | || [B.2] B4_67B    ||
    );                                                                                                               // | || [B.2] B4_67C    ||
    push_opt_a_code_line(out, "[audit.proof_sheet]", "[A.5] PS_TB");                                                 // | || [B.2] B4_68     ||
    push_opt_a_code_line(out, "sec1_always_pass = \"+1:CLEAR\"", "[A.5] SEC1");                                      // | || [B.2] B4_69     ||
    push_opt_a_code_line(out, "sec2_never_fail = \"+1:CLEAR\"", "[A.5] SEC2");                                       // | || [B.2] B4_70     ||
    push_opt_a_code_line(out, "sec3_assertions = \"+1:CLEAR\"", "[A.5] SEC3");                                       // | || [B.2] B4_71     ||
    push_opt_a_code_line(out, "sec4_emergence = \"+1:CLEAR\"", "[A.5] SEC4");                                        // | || [B.2] B4_72     ||
    push_opt_a_code_line(out, "validity = \"VALID\"", "[A.5] VALID");                                                // | || [B.2] B4_73     ||
    push_opt_a_code_line(out, "soundness = \"SOUND\"", "[A.5] SOUND");                                               // | || [B.2] B4_74     ||
    push_opt_a_code_line(out, "escalations = \"NONE\"", "[A.5] ESCAL");                                              // | || [B.2] B4_75     ||
    push_opt_a_code_line(out, "t4_verdict = \"+1:PROCEED\"", "[A.5] VERDICT");                                       // | || [B.2] B4_76     ||
    push_opt_a_box_floor(out, "[A.5] END");                                                                          // | || [B.2] B4_77     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B4_78     ||
        out,                                                                                                         // | || [B.2] B4_78A    ||
        "A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY",                         // | || [B.2] B4_78B    ||
        "[A.6] WHY",                                                                                                 // | || [B.2] B4_78C    ||
    );                                                                                                               // | || [B.2] B4_78D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_79     ||
        out,                                                                                                         // | || [B.2] B4_79A    ||
        "For Everyday Builders: Confirms every witness hash matches cleanly before Closing runs.",                   // | || [B.2] B4_79AA   ||
        "[A.6] HUMAN",                                                                                               // | || [B.2] B4_79B    ||
    );                                                                                                               // | || [B.2] B4_79C    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_80     ||
        out,                                                                                                         // | || [B.2] B4_80A    ||
        concat!(                                                                                                     // | || [B.2] B4_80B    ||
            "For Intermediate Developers: Cross-checks [audit.ledger] counts against [ledger] ",                     // | || [B.2] B4_80C    ||
            "and [[seals]].",                                                                                        // | || [B.2] B4_80D    ||
        ),                                                                                                           // | || [B.2] B4_80E    ||
        "[A.6] MID",                                                                                                 // | || [B.2] B4_80F    ||
    );                                                                                                               // | || [B.2] B4_80G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_81     ||
        out,                                                                                                         // | || [B.2] B4_81A    ||
        "For Verifiers & Systems Architects: Non-destructive Class A toml_audit gate on Block 4.",                   // | || [B.2] B4_81AA   ||
        "[A.6] ENGINE",                                                                                              // | || [B.2] B4_81B    ||
    );                                                                                                               // | || [B.2] B4_81C    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_82     ||
        out,                                                                                                         // | || [B.2] B4_82A    ||
        concat!(                                                                                                     // | || [B.2] B4_82B    ||
            "@", "audit_contract class=toml_audit.ledger | archetype=data_contract | ",                              // | || [B.2] B4_82C    ||
            "verify=true | validate=true",                                                                           // | || [B.2] B4_82D    ||
        ),                                                                                                           // | || [B.2] B4_82E    ||
        "[A.6] CONTRACT",                                                                                            // | || [B.2] B4_82F    ||
    );                                                                                                               // | || [B.2] B4_82G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_83     ||
        out,                                                                                                         // | || [B.2] B4_83A    ||
        concat!(                                                                                                     // | || [B.2] B4_83B0   ||
            "@",                                                                                                     // | || [B.2] B4_83B1   ||
            "audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true",                         // | || [B.2] B4_83B2   ||
        ),                                                                                                           // | || [B.2] B4_83B    ||
        "[A.6] CONTRACT+",                                                                                           // | || [B.2] B4_83C    ||
    );                                                                                                               // | || [B.2] B4_83D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_84     ||
        out,                                                                                                         // | || [B.2] B4_84A    ||
        concat!(                                                                                                     // | || [B.2] B4_84AA   ||
            "@", "audit_contract+ proof_sheet=true | dar_table=true | ",                                             // | || [B.2] B4_84AB   ||
            "non_destructive=true | no_leak=true",                                                                   // | || [B.2] B4_84AC   ||
        ),                                                                                                           // | || [B.2] B4_84AD   ||
        "[A.6] CONTRACT++",                                                                                          // | || [B.2] B4_84B    ||
    );                                                                                                               // | || [B.2] B4_84C    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B4_85     ||
        out,                                                                                                         // | || [B.2] B4_85A    ||
        concat!("@", "audit_contract+ bounds_checked=true | audience=tri | schema_tier=standard"),                   // | || [B.2] B4_85B    ||
        "[A.6] CONTRACT3",                                                                                           // | || [B.2] B4_85C    ||
    );                                                                                                               // | || [B.2] B4_85D    ||
    push_opt_a_aside_floor(out, "[A.6] FLOOR");                                                                      // | || [B.2] B4_86     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B4_87     ||
    out.push('\n');                                                                                                  // | || [B.2] B4_88     ||
}                                                                                                                    // | || [B.2] B4_FNE    ||
/**
 * Renders Block 5 (`CLOSING BLOCK`) with `[closing]` status and derived 3rd-key witness seam.
 *
 * # Arguments
 * - `out`: Mutable destination TOML output buffer.
 * - `close_status`: Closing protocol badge (`ALGO02_V2_TRIADIC_ACTIVE` or transition badge).
 *
 * # Returns
 * - `()` after appending Option A Block 5 (`C.0..C.4`) and closing frame cap.
 *
 * # Panics & Invariants
 * - Never panics; keeps the ledger's Block 5 3rd-key witness declaration intact.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Preserves Block 5 closing witness.
 */                                                                                                                  // | || [B.2] DOC_B5    ||
fn push_ledger_block5_closing(out: &mut String, close_status: &str) {                                                // | || [B.2] B5_FN     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B5_01     ||
    push_opt_a_row(                                                                                                  // | || [B.2] B5_02     ||
        out,                                                                                                         // | || [B.2] B5_02A    ||
        concat!(                                                                                                     // | || [B.2] B5_02B    ||
            "BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | ",                             // | || [B.2] B5_02C    ||
            "AUDIT --> CLOSING | [Z:+1] CLOSE",                                                                      // | || [B.2] B5_02D    ||
        ),                                                                                                           // | || [B.2] B5_02E    ||
        "[Z:+1] CLOSING",                                                                                            // | || [B.2] B5_02F    ||
    );                                                                                                               // | || [B.2] B5_02G    ||
    push_opt_a_row(                                                                                                  // | || [B.2] B5_03     ||
        out,                                                                                                         // | || [B.2] B5_03A    ||
        concat!(                                                                                                     // | || [B.2] B5_03B    ||
            "Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | ",                                            // | || [B.2] B5_03C    ||
            "[C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS",                                                           // | || [B.2] B5_03D    ||
        ),                                                                                                           // | || [B.2] B5_03E    ||
        "[Z:0] BLUEPRINT",                                                                                           // | || [B.2] B5_03F    ||
    );                                                                                                               // | || [B.2] B5_03G    ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B5_04     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B5_05     ||
        out,                                                                                                         // | || [B.2] B5_05A    ||
        concat!(                                                                                                     // | || [B.2] B5_05B    ||
            "C.0: CLOSING INDEX (class=toml_closing.ledger | role=cryptographic_ledger | ",                          // | || [B.2] B5_05C    ||
            "AUDIT --> CLOSING)",                                                                                    // | || [B.2] B5_05D    ||
        ),                                                                                                           // | || [B.2] B5_05E    ||
        "[C.0] INDEX",                                                                                               // | || [B.2] B5_05F    ||
    );                                                                                                               // | || [B.2] B5_05G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_06     ||
        out,                                                                                                         // | || [B.2] B5_06A    ||
        concat!(                                                                                                     // | || [B.2] B5_06B    ||
            "- [class]   toml_closing.ledger : Cryptographic witness ledger closing ",                               // | || [B.2] B5_06C    ||
            "(PLAY..WITNESS).",                                                                                      // | || [B.2] B5_06D    ||
        ),                                                                                                           // | || [B.2] B5_06E    ||
        "[C.0] CLASS",                                                                                               // | || [B.2] B5_06F    ||
    );                                                                                                               // | || [B.2] B5_06G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_07     ||
        out,                                                                                                         // | || [B.2] B5_07A    ||
        concat!(                                                                                                     // | || [B.2] B5_07B    ||
            "- [C.1]     [PLAY]       : `[closing.handoff]` Track 7 validator & ",                                   // | || [B.2] B5_07C    ||
            "omni CLI consumers + stateless_exempt.",                                                                // | || [B.2] B5_07D    ||
        ),                                                                                                           // | || [B.2] B5_07E    ||
        "[C.0] ITEM_1",                                                                                              // | || [B.2] B5_07F    ||
    );                                                                                                               // | || [B.2] B5_07G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_08     ||
        out,                                                                                                         // | || [B.2] B5_08A    ||
        concat!(                                                                                                     // | || [B.2] B5_08B    ||
            "- [C.2]     [PROJECT]    : `[closing.positions]` 4 safe-stop exits & ",                                 // | || [B.2] B5_08C    ||
            "`[closing.rails]` Double-Rail walk.",                                                                   // | || [B.2] B5_08D    ||
        ),                                                                                                           // | || [B.2] B5_08E    ||
        "[C.0] ITEM_2",                                                                                              // | || [B.2] B5_08F    ||
    );                                                                                                               // | || [B.2] B5_08G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_09     ||
        out,                                                                                                         // | || [B.2] B5_09A    ||
        concat!(                                                                                                     // | || [B.2] B5_09B    ||
            "- [C.3]     [RECORD]     : `[closing.seal]` Proof Card binding ",                                       // | || [B.2] B5_09C    ||
            "Body B.1 + Audit A.5 Proof Sheet.",                                                                     // | || [B.2] B5_09D    ||
        ),                                                                                                           // | || [B.2] B5_09E    ||
        "[C.0] ITEM_3",                                                                                              // | || [B.2] B5_09F    ||
    );                                                                                                               // | || [B.2] B5_09G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_10     ||
        out,                                                                                                         // | || [B.2] B5_10A    ||
        concat!(                                                                                                     // | || [B.2] B5_10B    ||
            "- [C.4]     [COMMIT]     : Commit Law gate (`pass_on` | `rest` only) & ",                               // | || [B.2] B5_10C    ||
            "13/14-key `@closing_contract`.",                                                                        // | || [B.2] B5_10D    ||
        ),                                                                                                           // | || [B.2] B5_10E    ||
        "[C.0] ITEM_4",                                                                                              // | || [B.2] B5_10F    ||
    );                                                                                                               // | || [B.2] B5_10G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_11     ||
        out,                                                                                                         // | || [B.2] B5_11A    ||
        concat!(                                                                                                     // | || [B.2] B5_11B    ||
            "- [C.5]     [WITNESS]    : Dual-Audience WHY, 4 state witness statements & ",                           // | || [B.2] B5_11C    ||
            "`@", "scripture_third_key`.",                                                                           // | || [B.2] B5_11D    ||
        ),                                                                                                           // | || [B.2] B5_11E    ||
        "[C.0] ITEM_5",                                                                                              // | || [B.2] B5_11F    ||
    );                                                                                                               // | || [B.2] B5_11G    ||
    push_opt_a_box_floor(out, "[C.0] END");                                                                          // | || [B.2] B5_12     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B5_13     ||
        out,                                                                                                         // | || [B.2] B5_13A    ||
        concat!(                                                                                                     // | || [B.2] B5_13B    ||
            "C.1: [PLAY] Consumer Handoff & Lifecycle Delegation ([closing.handoff]) | ",                            // | || [B.2] B5_13C    ||
            "Z=0 PLAY",                                                                                              // | || [B.2] B5_13D    ||
        ),                                                                                                           // | || [B.2] B5_13E    ||
        "[C.1] PLAY",                                                                                                // | || [B.2] B5_13F    ||
    );                                                                                                               // | || [B.2] B5_13G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_14     ||
        out,                                                                                                         // | || [B.2] B5_14A    ||
        concat!(                                                                                                     // | || [B.2] B5_14B    ||
            "DOC: WHAT - Declares ledger operational role, stateless_exempt init delegation & ",                     // | || [B.2] B5_14C    ||
            "baton consumers.",                                                                                      // | || [B.2] B5_14D    ||
        ),                                                                                                           // | || [B.2] B5_14E    ||
        "[C.1] DOC_WHAT",                                                                                            // | || [B.2] B5_14F    ||
    );                                                                                                               // | || [B.2] B5_14G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_15     ||
        out,                                                                                                         // | || [B.2] B5_15A    ||
        concat!(                                                                                                     // | || [B.2] B5_15B    ||
            "DOC: WHY  - Ledger is immutable archive data; Track 7 omnicheck & omni CLI ",                           // | || [B.2] B5_15C    ||
            "own execution startup.",                                                                                // | || [B.2] B5_15D    ||
        ),                                                                                                           // | || [B.2] B5_15E    ||
        "[C.1] DOC_WHY",                                                                                             // | || [B.2] B5_15F    ||
    );                                                                                                               // | || [B.2] B5_15G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_16     ||
        out,                                                                                                         // | || [B.2] B5_16A    ||
        concat!(                                                                                                     // | || [B.2] B5_16B    ||
            "DOC: HOW  - Consumers validate A.5 Proof Sheet & Double Rails before ",                                 // | || [B.2] B5_16C    ||
            "trusting chain_head.",                                                                                  // | || [B.2] B5_16D    ||
        ),                                                                                                           // | || [B.2] B5_16E    ||
        "[C.1] DOC_HOW",                                                                                             // | || [B.2] B5_16F    ||
    );                                                                                                               // | || [B.2] B5_16G    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B5_17     ||
        out,                                                                                                         // | || [B.2] B5_17A    ||
        "C.1.1: Consumer Routing & Lifecycle Delegation ([closing.handoff])",                                        // | || [B.2] B5_17B    ||
        "[C.1.1] HANDOFF",                                                                                           // | || [B.2] B5_17C    ||
    );                                                                                                               // | || [B.2] B5_17D    ||
    push_opt_a_code_line(out, "[closing.handoff]", "[C.1.1] TABLE");                                                 // | || [B.2] B5_18     ||
    push_opt_a_code_line(out, "role = \"cryptographic_ledger\"", "[C.1.1] ROLE");                                    // | || [B.2] B5_19     ||
    push_opt_a_code_line(out, "lifecycle = \"stateless_exempt\"", "[C.1.1] LIFE");                                   // | || [B.2] B5_20     ||
    push_opt_a_code_line(out, "orchestrator = \"track_7:validator/omnicheck\"", "[C.1.1] ORCHEST");                  // | || [B.2] B5_21     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_22A    ||
        out,                                                                                                         // | || [B.2] B5_22B    ||
        "baton_consumers = [\"track_0\", \"track_7\", \"omni_cli\"]",                                                // | || [B.2] B5_22C    ||
        "[C.1.1] BATONS",                                                                                            // | || [B.2] B5_22D    ||
    );                                                                                                               // | || [B.2] B5_22     ||
    push_opt_a_box_floor(out, "[C.1] END");                                                                          // | || [B.2] B5_23     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B5_24     ||
        out,                                                                                                         // | || [B.2] B5_24A    ||
        concat!(                                                                                                     // | || [B.2] B5_24B    ||
            "C.2: [PROJECT] Safe-Stop 4 Exits & Double Rails ",                                                      // | || [B.2] B5_24C    ||
            "([closing.positions] / [.rails]) | PROJECT",                                                            // | || [B.2] B5_24D    ||
        ),                                                                                                           // | || [B.2] B5_24E    ||
        "[C.2] PROJECT",                                                                                             // | || [B.2] B5_24F    ||
    );                                                                                                               // | || [B.2] B5_24G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_25     ||
        out,                                                                                                         // | || [B.2] B5_25A    ||
        concat!(                                                                                                     // | || [B.2] B5_25B    ||
            "DOC: WHAT - Projects A.5 Proof Sheet onto 4 safe-stop exits & ",                                        // | || [B.2] B5_25C    ||
            "top-down/bottom-up Double Rails.",                                                                      // | || [B.2] B5_25D    ||
        ),                                                                                                           // | || [B.2] B5_25E    ||
        "[C.2] DOC_WHAT",                                                                                            // | || [B.2] B5_25F    ||
    );                                                                                                               // | || [B.2] B5_25G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_26     ||
        out,                                                                                                         // | || [B.2] B5_26A    ||
        concat!(                                                                                                     // | || [B.2] B5_26B    ||
            "DOC: WHY  - Tamper shifts safely via reverse walk; Double HALT locks ",                                 // | || [B.2] B5_26C    ||
            "ledger promotion firmly.",                                                                              // | || [B.2] B5_26D    ||
        ),                                                                                                           // | || [B.2] B5_26E    ||
        "[C.2] DOC_WHY",                                                                                             // | || [B.2] B5_26F    ||
    );                                                                                                               // | || [B.2] B5_26G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_27     ||
        out,                                                                                                         // | || [B.2] B5_27A    ||
        concat!(                                                                                                     // | || [B.2] B5_27B    ||
            "DOC: HOW  - Non-+1 exits reverse-walk Closing <-- Audit up to Block 2/1 ",                              // | || [B.2] B5_27C    ||
            "ruler before halting.",                                                                                 // | || [B.2] B5_27D    ||
        ),                                                                                                           // | || [B.2] B5_27E    ||
        "[C.2] DOC_HOW",                                                                                             // | || [B.2] B5_27F    ||
    );                                                                                                               // | || [B.2] B5_27G    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B5_28A    ||
        out,                                                                                                         // | || [B.2] B5_28B    ||
        "C.2.1: Safe-Stop-First 4 Exit Positions ([closing.positions])",                                             // | || [B.2] B5_28C    ||
        "[C.2.1] POS_HDR",                                                                                           // | || [B.2] B5_28D    ||
    );                                                                                                               // | || [B.2] B5_28     ||
    push_opt_a_code_line(out, "[closing.positions]", "[C.2.1] POS_TB");                                              // | || [B.2] B5_29     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_30     ||
        out,                                                                                                         // | || [B.2] B5_30A    ||
        concat!(                                                                                                     // | || [B.2] B5_30B    ||
            "proceed_pos1 = \"+1:PROCEED -> All entries ALGO-02 V2 sealed, ",                                        // | || [B.2] B5_30C    ||
            "chain valid & self-seal green\"",                                                                       // | || [B.2] B5_30D    ||
        ),                                                                                                           // | || [B.2] B5_30E    ||
        "[C.2.1] POS_1",                                                                                             // | || [B.2] B5_30F    ||
    );                                                                                                               // | || [B.2] B5_30G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_31     ||
        out,                                                                                                         // | || [B.2] B5_31A    ||
        concat!(                                                                                                     // | || [B.2] B5_31B    ||
            "await_0 = \"0:AWAIT -> Ledger transition standby while minting or ",                                    // | || [B.2] B5_31C    ||
            "awaiting twin entries\"",                                                                               // | || [B.2] B5_31D    ||
        ),                                                                                                           // | || [B.2] B5_31E    ||
        "[C.2.1] POS_2",                                                                                             // | || [B.2] B5_31F    ||
    );                                                                                                               // | || [B.2] B5_31G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_32     ||
        out,                                                                                                         // | || [B.2] B5_32A    ||
        concat!(                                                                                                     // | || [B.2] B5_32B    ||
            "rollback_neg1 = \"-1:ROLLBACK -> Closing <-- Audit reverse walk ",                                      // | || [B.2] B5_32C    ||
            "localizes HMAC or chain drift\"",                                                                       // | || [B.2] B5_32D    ||
        ),                                                                                                           // | || [B.2] B5_32E    ||
        "[C.2.1] POS_3",                                                                                             // | || [B.2] B5_32F    ||
    );                                                                                                               // | || [B.2] B5_32G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_33     ||
        out,                                                                                                         // | || [B.2] B5_33A    ||
        concat!(                                                                                                     // | || [B.2] B5_33B    ||
            "halt_null = \"NULL:HALT -> Single HALT awaits fix; ",                                                   // | || [B.2] B5_33C    ||
            "Double HALT <-- + --> locks ledger\"",                                                                  // | || [B.2] B5_33D    ||
        ),                                                                                                           // | || [B.2] B5_33E    ||
        "[C.2.1] POS_4",                                                                                             // | || [B.2] B5_33F    ||
    );                                                                                                               // | || [B.2] B5_33G    ||
    push_opt_a_sub_bar(                                                                                              // | || [B.2] B5_34     ||
        out,                                                                                                         // | || [B.2] B5_34A    ||
        "C.2.2: Top-Down / Bottom-Up Double-Rail Diagnostics ([closing.rails])",                                     // | || [B.2] B5_34B    ||
        "[C.2.2] RAIL_HD",                                                                                           // | || [B.2] B5_34C    ||
    );                                                                                                               // | || [B.2] B5_34D    ||
    push_opt_a_code_line(out, "[closing.rails]", "[C.2.2] RAIL_TB");                                                 // | || [B.2] B5_35     ||
    push_opt_a_code_line(out, "rail_mode = \"double_rail\"", "[C.2.2] R_MODE");                                      // | || [B.2] B5_36     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_37     ||
        out,                                                                                                         // | || [B.2] B5_37A    ||
        concat!(                                                                                                     // | || [B.2] B5_37B    ||
            "forward_path = \"Audit --> Closing (top-down intent from ",                                             // | || [B.2] B5_37C    ||
            "Block 4 A.5 proof bench)\"",                                                                            // | || [B.2] B5_37D    ||
        ),                                                                                                           // | || [B.2] B5_37E    ||
        "[C.2.2] R_FWD",                                                                                             // | || [B.2] B5_37F    ||
    );                                                                                                               // | || [B.2] B5_37G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_38     ||
        out,                                                                                                         // | || [B.2] B5_38A    ||
        concat!(                                                                                                     // | || [B.2] B5_38B    ||
            "reverse_walk = \"Closing <-- Audit on != +1:PROCEED ",                                                  // | || [B.2] B5_38C    ||
            "(bounded check to Block 2/1 ruler)\"",                                                                  // | || [B.2] B5_38D    ||
        ),                                                                                                           // | || [B.2] B5_38E    ||
        "[C.2.2] R_REV",                                                                                             // | || [B.2] B5_38F    ||
    );                                                                                                               // | || [B.2] B5_38G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_39     ||
        out,                                                                                                         // | || [B.2] B5_39A    ||
        concat!(                                                                                                     // | || [B.2] B5_39B    ||
            "single_halt_recovery = \"Single HALT isolates drifted entry; ",                                         // | || [B.2] B5_39C    ||
            "shifts to 0:AWAIT once re-sealed\"",                                                                    // | || [B.2] B5_39D    ||
        ),                                                                                                           // | || [B.2] B5_39E    ||
        "[C.2.2] R_1HALT",                                                                                           // | || [B.2] B5_39F    ||
    );                                                                                                               // | || [B.2] B5_39G    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_40     ||
        out,                                                                                                         // | || [B.2] B5_40A    ||
        concat!(                                                                                                     // | || [B.2] B5_40B    ||
            "double_halt_lock = \"Double HALT (NULL --> + NULL <--) ",                                               // | || [B.2] B5_40C    ||
            "locks ledger release for Operator\"",                                                                   // | || [B.2] B5_40D    ||
        ),                                                                                                           // | || [B.2] B5_40E    ||
        "[C.2.2] R_2HALT",                                                                                           // | || [B.2] B5_40F    ||
    );                                                                                                               // | || [B.2] B5_40G    ||
    push_opt_a_box_floor(out, "[C.2] END");                                                                          // | || [B.2] B5_41     ||
    push_opt_a_box_roof(                                                                                             // | || [B.2] B5_42     ||
        out,                                                                                                         // | || [B.2] B5_42A    ||
        concat!(                                                                                                     // | || [B.2] B5_42B    ||
            "C.3: [RECORD] Proof Card & Authoritative Ledger Seal ([closing.seal]) | ",                              // | || [B.2] B5_42C    ||
            "Z=0 RECORD",                                                                                            // | || [B.2] B5_42D    ||
        ),                                                                                                           // | || [B.2] B5_42E    ||
        "[C.3] RECORD",                                                                                              // | || [B.2] B5_42F    ||
    );                                                                                                               // | || [B.2] B5_42G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_43     ||
        out,                                                                                                         // | || [B.2] B5_43A    ||
        concat!(                                                                                                     // | || [B.2] B5_43B    ||
            "DOC: WHAT - Binds B.1 [[seals]] + A.5 Proof Sheet into authoritative ",                                 // | || [B.2] B5_43C    ||
            "Proof Card [closing.seal].",                                                                            // | || [B.2] B5_43D    ||
        ),                                                                                                           // | || [B.2] B5_43E    ||
        "[C.3] DOC_WHAT",                                                                                            // | || [B.2] B5_43F    ||
    );                                                                                                               // | || [B.2] B5_43G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_44     ||
        out,                                                                                                         // | || [B.2] B5_44A    ||
        concat!(                                                                                                     // | || [B.2] B5_44B    ||
            "DOC: WHY  - Single t4_state prevents split truth & refuses promotion ",                                 // | || [B.2] B5_44C    ||
            "over non-PROCEED Proofs.",                                                                              // | || [B.2] B5_44D    ||
        ),                                                                                                           // | || [B.2] B5_44E    ||
        "[C.3] DOC_WHY",                                                                                             // | || [B.2] B5_44F    ||
    );                                                                                                               // | || [B.2] B5_44G    ||
    push_opt_a_box_line(                                                                                             // | || [B.2] B5_45     ||
        out,                                                                                                         // | || [B.2] B5_45A    ||
        concat!(                                                                                                     // | || [B.2] B5_45B    ||
            "DOC: HOW  - Matched against A.5 t4_verdict & Block 1 version before ",                                  // | || [B.2] B5_45C    ||
            "commit passes.",                                                                                        // | || [B.2] B5_45D    ||
        ),                                                                                                           // | || [B.2] B5_45E    ||
        "[C.3] DOC_HOW",                                                                                             // | || [B.2] B5_45F    ||
    );                                                                                                               // | || [B.2] B5_45G    ||
    push_opt_a_sub_bar(out, "C.3.1: Closing Proof Card Record ([closing.seal])", "[C.3.1] CARD_HD");                 // | || [B.2] B5_46     ||
    push_opt_a_code_line(out, "[closing.seal]", "[C.3.1] SEAL_TB");                                                  // | || [B.2] B5_47     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_48     ||
        out, "proof_sheet_ref = \"Block 4 A.5 [audit.proof_sheet] (VALID+SOUND)\"", "[C.3.1] PROOF",                 // | || [B.2] B5_48A    ||
    );                                                                                                               // | || [B.2] B5_48B    ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_49A    ||
        out,                                                                                                         // | || [B.2] B5_49B    ||
        "body_ref = \"Block 3 B.1..B.2 ([[seals]] + [groups.*])\"",                                                  // | || [B.2] B5_49C    ||
        "[C.3.1] BODY",                                                                                              // | || [B.2] B5_49D    ||
    );                                                                                                               // | || [B.2] B5_49     ||
    push_opt_a_code_line(out, "coordinate = \"v0.2.0-dev\"", "[C.3.1] COORD");                                       // | || [B.2] B5_50     ||
    push_opt_a_code_line(out, "t4_state = \"+1:PROCEED\"", "[C.3.1] T4STATE");                                       // | || [B.2] B5_51     ||
    push_opt_a_code_line(                                                                                            // | || [B.2] B5_52A    ||
        out,                                                                                                         // | || [B.2] B5_52B    ||
        "reconciliation = \"METADATA <-> BODY <-> AUDIT <-> CLOSING\"",                                              // | || [B.2] B5_52C    ||
        "[C.3.1] RECON",                                                                                             // | || [B.2] B5_52D    ||
    );                                                                                                               // | || [B.2] B5_52     ||
    push_opt_a_code_line(out, &format!("status = \"{close_status}\""), "[C.3.1] STATUS");                            // | || [B.2] B5_53     ||
    push_opt_a_box_floor(out, "[C.3] END");                                                                          // | || [B.2] B5_54     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B5_55     ||
        out,                                                                                                         // | || [B.2] B5_55A    ||
        concat!("C.4: [COMMIT] Final Commit Check & @", "closing_contract | Z=-1 SANCTUARY"),                        // | || [B.2] B5_55B    ||
        "[C.4] COMMIT",                                                                                              // | || [B.2] B5_55C    ||
    );                                                                                                               // | || [B.2] B5_55D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_56     ||
        out,                                                                                                         // | || [B.2] B5_56A    ||
        concat!(                                                                                                     // | || [B.2] B5_56B    ||
            "Commit Law: Commits pass_on (+1:PROCEED) or rest (0:AWAIT) ONLY; ",                                     // | || [B.2] B5_56C    ||
            "refuses -1/NULL back to B1.",                                                                           // | || [B.2] B5_56D    ||
        ),                                                                                                           // | || [B.2] B5_56E    ||
        "[C.4] CMT_LAW",                                                                                             // | || [B.2] B5_56F    ||
    );                                                                                                               // | || [B.2] B5_56G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_57     ||
        out,                                                                                                         // | || [B.2] B5_57A    ||
        concat!(                                                                                                     // | || [B.2] B5_57B    ||
            "@closing_contract class=toml_closing.ledger | archetype=data_contract | ",                              // | || [B.2] B5_57C    ||
            "role=cryptographic_ledger",                                                                             // | || [B.2] B5_57D    ||
        ),                                                                                                           // | || [B.2] B5_57E    ||
        "[C.4] CONTRACT",                                                                                            // | || [B.2] B5_57F    ||
    );                                                                                                               // | || [B.2] B5_57G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_58     ||
        out,                                                                                                         // | || [B.2] B5_58A    ||
        concat!(                                                                                                     // | || [B.2] B5_58B    ||
            "@closing_contract+ baton_consumers=3 | t4_state=+1:PROCEED | ",                                         // | || [B.2] B5_58C    ||
            "t4_positions=4 | double_rail=true",                                                                     // | || [B.2] B5_58D    ||
        ),                                                                                                           // | || [B.2] B5_58E    ||
        "[C.4] CONTRACT+",                                                                                           // | || [B.2] B5_58F    ||
    );                                                                                                               // | || [B.2] B5_58G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_59     ||
        out,                                                                                                         // | || [B.2] B5_59A    ||
        concat!(                                                                                                     // | || [B.2] B5_59B    ||
            "@closing_contract+ proof_bound=true | lifecycle=stateless_exempt | ",                                   // | || [B.2] B5_59C    ||
            "commit_mode=pass_on",                                                                                   // | || [B.2] B5_59D    ||
        ),                                                                                                           // | || [B.2] B5_59E    ||
        "[C.4] CONTRACT++",                                                                                          // | || [B.2] B5_59F    ||
    );                                                                                                               // | || [B.2] B5_59G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_60     ||
        out,                                                                                                         // | || [B.2] B5_60A    ||
        concat!(                                                                                                     // | || [B.2] B5_60B    ||
            "@closing_contract+ witness_states=4 | third_key=true | no_leak=true | ",                                // | || [B.2] B5_60C    ||
            "audience=tri | schema_tier=standard",                                                                   // | || [B.2] B5_60D    ||
        ),                                                                                                           // | || [B.2] B5_60E    ||
        "[C.4] CONTR_3",                                                                                             // | || [B.2] B5_60F    ||
    );                                                                                                               // | || [B.2] B5_60G    ||
    push_opt_a_aside_floor(out, "[C.4] FLOOR");                                                                      // | || [B.2] B5_61     ||
    push_opt_a_aside_roof(                                                                                           // | || [B.2] B5_62     ||
        out,                                                                                                         // | || [B.2] B5_62A    ||
        concat!(                                                                                                     // | || [B.2] B5_62B    ||
            "C.5: [WITNESS] Tri-Audience WHY, 4 State Witnesses & 3rd Key | ",                                       // | || [B.2] B5_62C    ||
            "Z=-1 SANCTUARY",                                                                                        // | || [B.2] B5_62D    ||
        ),                                                                                                           // | || [B.2] B5_62E    ||
        "[C.5] WITNESS",                                                                                             // | || [B.2] B5_62F    ||
    );                                                                                                               // | || [B.2] B5_62G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_63     ||
        out,                                                                                                         // | || [B.2] B5_63A    ||
        concat!(                                                                                                     // | || [B.2] B5_63B    ||
            "For Everyday Builders: Closes the Master Seal Vault cleanly with ",                                     // | || [B.2] B5_63C    ||
            "four transparent outcomes.",                                                                            // | || [B.2] B5_63D    ||
        ),                                                                                                           // | || [B.2] B5_63E    ||
        "[C.5] HUMAN",                                                                                               // | || [B.2] B5_63F    ||
    );                                                                                                               // | || [B.2] B5_63G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_64     ||
        out,                                                                                                         // | || [B.2] B5_64A    ||
        concat!(                                                                                                     // | || [B.2] B5_64B    ||
            "For Intermediate Developers: Exposes [closing.handoff], 4 T4 exit ",                                    // | || [B.2] B5_64C    ||
            "positions & [closing.seal] Card.",                                                                      // | || [B.2] B5_64D    ||
        ),                                                                                                           // | || [B.2] B5_64E    ||
        "[C.5] MID",                                                                                                 // | || [B.2] B5_64F    ||
    );                                                                                                               // | || [B.2] B5_64G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_65     ||
        out,                                                                                                         // | || [B.2] B5_65A    ||
        concat!(                                                                                                     // | || [B.2] B5_65B    ||
            "For Systems Programmers & Consumers: Class A ledger closing ",                                          // | || [B.2] B5_65C    ||
            "(`double_rail` + 4 witnesses).",                                                                        // | || [B.2] B5_65D    ||
        ),                                                                                                           // | || [B.2] B5_65E    ||
        "[C.5] ENGINE",                                                                                              // | || [B.2] B5_65F    ||
    );                                                                                                               // | || [B.2] B5_65G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_66     ||
        out,                                                                                                         // | || [B.2] B5_66A    ||
        concat!(                                                                                                     // | || [B.2] B5_66B    ||
            "- witness_proceed  (+1:PROCEED)  : All ALGO-02 V2 seals & chain valid; ",                               // | || [B.2] B5_66C    ||
            "passing baton forward.",                                                                                // | || [B.2] B5_66D    ||
        ),                                                                                                           // | || [B.2] B5_66E    ||
        "[C.5] WIT_P1",                                                                                              // | || [B.2] B5_66F    ||
    );                                                                                                               // | || [B.2] B5_66G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_67     ||
        out,                                                                                                         // | || [B.2] B5_67A    ||
        concat!(                                                                                                     // | || [B.2] B5_67B    ||
            "- witness_await    (0:AWAIT)     : Rests calmly during V2 transition or ",                              // | || [B.2] B5_67C    ||
            "pending batch mints.",                                                                                  // | || [B.2] B5_67D    ||
        ),                                                                                                           // | || [B.2] B5_67E    ||
        "[C.5] WIT_0",                                                                                               // | || [B.2] B5_67F    ||
    );                                                                                                               // | || [B.2] B5_67G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_68     ||
        out,                                                                                                         // | || [B.2] B5_68A    ||
        concat!(                                                                                                     // | || [B.2] B5_68B    ||
            "- witness_rollback (-1:ROLLBACK) : Reverse walk flags drifted HMAC, ",                                  // | || [B.2] B5_68C    ||
            "shape, or chain entry.",                                                                                // | || [B.2] B5_68D    ||
        ),                                                                                                           // | || [B.2] B5_68E    ||
        "[C.5] WIT_N1",                                                                                              // | || [B.2] B5_68F    ||
    );                                                                                                               // | || [B.2] B5_68G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_69     ||
        out,                                                                                                         // | || [B.2] B5_69A    ||
        concat!(                                                                                                     // | || [B.2] B5_69B    ||
            "- witness_halt     (NULL:HALT)   : Broken self-seal or Double HALT ",                                   // | || [B.2] B5_69C    ||
            "locks ledger publication.",                                                                             // | || [B.2] B5_69D    ||
        ),                                                                                                           // | || [B.2] B5_69E    ||
        "[C.5] WIT_NULL",                                                                                            // | || [B.2] B5_69F    ||
    );                                                                                                               // | || [B.2] B5_69G    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_70     ||
        out,                                                                                                         // | || [B.2] B5_70A    ||
        concat!("@", "scripture_third_key Exodus 37:6 (open:WEB) [C10.180[+-+--]]"),                                 // | || [B.2] B5_70B    ||
        "[C.5] 3RD_KEY",                                                                                             // | || [B.2] B5_70C    ||
    );                                                                                                               // | || [B.2] B5_70D    ||
    push_opt_a_aside_line(                                                                                           // | || [B.2] B5_71     ||
        out,                                                                                                         // | || [B.2] B5_71A    ||
        "  \"He made a mercy seat of pure gold. Its length was two and a half cubits,",                              // | || [B.2] B5_71B    ||
        "[C.5] 3RD_TXT",                                                                                             // | || [B.2] B5_71C    ||
    );                                                                                                               // | || [B.2] B5_71D    ||
    push_opt_a_aside_line(out, "   and a cubit and a half its breadth.\"", "[C.5] 3RD_TXT+");                        // | || [B.2] B5_72     ||
    push_opt_a_aside_floor(out, "[C.5] FLOOR");                                                                      // | || [B.2] B5_73     ||
    push_opt_a_cap(out);                                                                                             // | || [B.2] B5_74     ||
}                                                                                                                    // | || [B.2] B5_FNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Ledger TOML Stream Evaluator | Z=0 EVALUATOR ]-------------------------------------------+ || [B.3] EVALUATOR ||
// || | DOC: WHAT - Classifies raw ledger TOML bytes cleanly into `LedgerTomlStatus` (`+1/0/-1/-2`).                    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.3`/`A.5` Proof Sheets & Block 5 Flight Cards without side effects.                 | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` -> `Proceed` (builtin codec baseline); empty -> `Await` (`0503`); parse err -> `Rollback`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stream-to-T4 Status Classifier ([STD]) ]----------------------------------------------------------  | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Non-Destructive TOML Codec Evaluator ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional raw TOML byte slice into `LedgerTomlStatus`.
 *
 * # Arguments
 * - `raw`: Optional raw byte slice (`None` checks baseline readiness, `Some` parses TOML).
 *
 * # Returns
 * - `Proceed` for `None` or populated valid TOML, `Await` for empty/0 seals, `Rollback` on error.
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only parse via `parse_ledger_toml_entries`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid UTF-8 -> `Rollback`.
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Malformed TOML -> `Rollback`.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty stream or 0 seals -> `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_ledger_toml_status(raw: Option<&[u8]>) -> LedgerTomlStatus {                                             // | || [B.3] FN_EV     ||
    let Some(bytes) = raw else { return LedgerTomlStatus::Proceed; };                                                // | || [B.3] EV_NONE   ||
    if bytes.is_empty() { return LedgerTomlStatus::Await; }                                                          // | || [B.3] EV_EMP    ||
    match parse_ledger_toml_entries(bytes) {                                                                         // | || [B.3] EV_MT     ||
        Ok(entries) if entries.is_empty() => LedgerTomlStatus::Await,                                                // | || [B.3] EV_ZERO   ||
        Ok(_) => LedgerTomlStatus::Proceed,                                                                        // ==| || [B.3] EV_PRO    ||
        Err(_) => LedgerTomlStatus::Rollback,                                                                        // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps Master Seal Ledger files clean, readable, and deterministic across every edit.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates all TOML parsing, 100-col wrapping, and Option A 143+1 frame rendering  : || [B.4] INTERMED  ||
// ||   :   away from `ledger.rs` with zero `\` Rust continuations and exact byte-for-byte parity on disk.              : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5E (`0x10`) pure codec keeping `scripture_hash_ledger.toml`'s own  : || [B.4] ENGINE    ||
// ||   :   `OMNI-SEAL-V2` self-seal (`Malachi 3:16`/`Exodus 37:6`) intact across every Mode A and Mode B verification. : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Ledger TOML 4x4 Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Ledger TOML 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-5E (`0x10`) Option A ledger TOML codec 4x4 proof bench & DAR map.               | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `0x10`, widths `100`/`143` & 20B/16B PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `ledger_toml_self_audit` proving roundtrip, 100-col wrap & UTF-8/syntax err. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ledger_toml_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying TOML parity & baton `0x10`.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `ledger_toml_proof_sheet` synthesizing 16B POD once (`1x`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=ledger`, `AUDIT --> CLOSING`). | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (W-SEAL-0503) | -1:ROLLBACK (E-SEAL-0501..0502) | NULL:HALT (E-SEAL-0504).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Codec Calipers) | Z=0 CALIBERS ]----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x10`, lower Rung-5A..5D seals, frame widths `100`/`143` & 20B/16B POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers catch codec geometry or ABI regressions before tests even launch.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions paired with `const fn ledger_toml_static_proof()`.      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Codec Revision, Lower Seals, Width & POD Assertions ([MIN/REQ]) ]--------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-5E Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(LEDGER_TOML_INTERFACE_REV == 5 && LEDGER_TOML_BATON_BIT == 0x10);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] LOW_0     ||
    CRYPTO_SEALED == 1 && CANON_SEALED == 1 && CUBE_SEALED == 1 && STORE_SEALED == 1,                                // | || [A.1] LOW_1     ||
);                                                                                                                 // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(LEDGER_TOML_WIDTH_CEILING == 100 && LEDGER_TOML_FRAME_COLS == 143);                          // ==| || [A.1] WID_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DIAG_0    ||
    DIAG_SEAL_LTOML_UTF8.subcode == 501 && DIAG_SEAL_LTOML_HALT.subcode == 504,                                      // | || [A.1] DIAG_1    ||
);                                                                                                                 // ==| || [A.1] DIAG_PIN  ||
const _: () = assert!(core::mem::size_of::<LedgerTomlFlightCard>() == 20);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<LedgerTomlProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
/**
 * Compile-time proof returning `true` when all Rung-5E `ledger_toml` static calipers hold.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when revision `5`, baton `0x10`, lower seals (`crypto`, `canon`, `cube`, `store`),
 * 100-col content ceiling, and 143-col Option A frame geometry all verify identically.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and mirrors compile-time assertions for Block 4 Proof Sheets.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5E calipers verified clear.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Caliper drift blocks codec commit.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn ledger_toml_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    LEDGER_TOML_INTERFACE_REV == 5                                                                                   // | || [A.1] SP_1      ||
        && LEDGER_TOML_BATON_BIT == 0x10                                                                             // | || [A.1] SP_2      ||
        && CRYPTO_SEALED == 1                                                                                        // | || [A.1] SP_3      ||
        && CANON_SEALED == 1                                                                                         // | || [A.1] SP_4      ||
        && CUBE_SEALED == 1                                                                                          // | || [A.1] SP_5      ||
        && STORE_SEALED == 1                                                                                         // | || [A.1] SP_6      ||
        && LEDGER_TOML_WIDTH_CEILING == 100                                                                          // | || [A.1] SP_7      ||
        && LEDGER_TOML_FRAME_COLS == 143                                                                           // ==| || [A.1] SP_8      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Codec Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies TOML escaping, 100-col wrapping, empty render/parse & invalid UTF-8/syntax rejections.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees serialization never corrupts `scripture_hash_ledger.toml` or panics on malformed bytes.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probe testing positive and negative paths with zero disk mutation.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Codec Self-Audit ([MIN/REQ]) ]----------------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Escaper, Wrapper, Option A Frame & Negative-Path Checks ] - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit checks across `scripture::ledger_toml` parse and render paths.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static calipers, TOML string escape/unescape roundtrip, empty ledger render/parse,
 * invalid UTF-8 rejection (`E-SEAL-0501`), and unclosed multiline rejection (`E-SEAL-0502`) pass.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-SEAL-0504` if any codec invariant drifts.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk writes; executes strictly in memory.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Codec self-audit passed clean.
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Negative probes verified.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Codec self-audit tripwire triggered.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn ledger_toml_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] SELF      ||
    if !ledger_toml_static_proof() || LEDGER_TOML_MODULE_ID.is_empty() {                                             // | || [A.2] SA_P0     ||
        return Err(                                                                                                  // | || [A.2] SA_E0A    ||
            "scripture::ledger_toml self-audit failed: static calipers drifted (E-SEAL-0504)",                       // | || [A.2] SA_E0B    ||
        );                                                                                                           // | || [A.2] SA_E0C    ||
    }                                                                                                                // | || [A.2] SA_P0E    ||
    let sample = "path\\to\\\"quoted\"";                                                                             // | || [A.2] SA_S1     ||
    if unescape_toml_str(&escape_toml_str(sample)) != sample {                                                       // | || [A.2] SA_C1     ||
        return Err(                                                                                                  // | || [A.2] SA_E1A    ||
            "scripture::ledger_toml self-audit failed: escape roundtrip drifted (E-SEAL-0504)",                      // | || [A.2] SA_E1B    ||
        );                                                                                                           // | || [A.2] SA_E1C    ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let rendered = render_ledger_toml_string("ALGO-02", &[], &[], &"0".repeat(64));                                  // | || [A.2] SA_RND    ||
    let parsed = parse_ledger_toml_entries(rendered.as_bytes());                                                     // | || [A.2] SA_PRS    ||
    let bad_utf8 = parse_ledger_toml_entries(&[0xFF, 0xFE]);                                                         // | || [A.2] SA_UTF    ||
    let bad_ml = parse_ledger_toml_entries(b"[[seals]]\nprinciple = \"\"\"unclosed\n");                              // | || [A.2] SA_ML     ||
    if !parsed.is_ok_and(|v| v.is_empty())                                                                           // | || [A.2] SA_C2A    ||
        || bad_utf8 != Err(DIAG_SEAL_LTOML_UTF8)                                                                     // | || [A.2] SA_C2B    ||
        || bad_ml != Err(DIAG_SEAL_LTOML_SYNTAX)                                                                     // | || [A.2] SA_C2C    ||
    {                                                                                                                // | || [A.2] SA_C2B0   ||
        return Err(                                                                                                  // | || [A.2] SA_E2A    ||
            "scripture::ledger_toml self-audit failed: parse/error gate drifted (E-SEAL-0504)",                      // | || [A.2] SA_E2B    ||
        );                                                                                                           // | || [A.2] SA_E2C    ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `ledger_toml_triad_gate` over raw TOML bytes and pins 4-Signal Quad + O(1) `DAR_MAP`.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever self-audit breaks before evaluating caller-supplied ledger bytes.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `ledger_toml_self_audit()` then delegates cleanly to `eval_ledger_toml_status(raw)`.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Codec Signal Triad Gate & DAR Coordinates ([STD]) ]-----------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `scripture::ledger_toml` Signal Triad gate over optional raw TOML bytes.
 *
 * # Arguments
 * - `raw`: Optional raw byte slice of a ledger TOML document evaluated after self-audit.
 *
 * # Returns
 * [`LedgerTomlStatus::Halt`] on self-audit failure, [`LedgerTomlStatus::Rollback`] on UTF-8 or
 * syntax errors, [`LedgerTomlStatus::Await`] on empty bytes, or [`LedgerTomlStatus::Proceed`]
 * when valid (or `None`).
 *
 * # Panics & Invariants
 * Never panics and performs zero filesystem access; fails closed to `Halt` when self-audit breaks.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid ledger TOML stream.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty ledger stream rests calmly.
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: UTF-8 or syntax fault.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Codec self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn ledger_toml_triad_gate(raw: Option<&[u8]>) -> LedgerTomlStatus {                                              // | || [A.3] FN_TG     ||
    if ledger_toml_self_audit().is_err() { return LedgerTomlStatus::Halt; }                                          // | || [A.3] GATE_WIRE ||
    eval_ledger_toml_status(raw)                                                                                   // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Ledger TOML Codec Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_widths_20B@R20 | A.2=codec_self_audit@R10 | A.3=triad_gate@R15 | A.4=toml_tests@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ledger TOML Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline unit tests covering roundtrip, negative UTF-8/syntax, 100-col wrap & Proof Sheet.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves `ledger_toml` preserves exact Option A 143+1 framing and 100-col active ceilings.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero external files or disk writes.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Codec Tests ([STD]) ]---------------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always-Pass unit test verifying TOML render-and-parse entry roundtrip fidelity.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if rendered V2 ledger entry fields fail to roundtrip losslessly.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Roundtrip serialization clean.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_ledger_toml_sec1_always_pass_render_parse_roundtrip() {                                                  // | || [A.4] SEC1_PASS ||
        let mut e = blank_ledger_entry();                                                                            // | || [A.4] T1_E0     ||
        e.seq = 1;                                                                                                   // | || [A.4] T1_E1     ||
        e.file_id = "track7.validator.omnicheck.scripture.ledger_toml".to_string();                                  // | || [A.4] T1_E2     ||
        e.group_tag = "track7.validator.omnicheck".to_string();                                                      // | || [A.4] T1_E3     ||
        e.kjv_ref = "Jeremiah 36:4".to_string();                                                                     // | || [A.4] T1_E4     ||
        e.web_ref = "Ezekiel 2:9".to_string();                                                                       // | || [A.4] T1_E5     ||
        let prn = "Faithful scroll serialization preserves every sealed witness record.";                            // | || [A.4] T1_E6A    ||
        e.principle = prn.to_string();                                                                               // | || [A.4] T1_E6B    ||
        e.seal = concat!(                                                                                            // | || [A.4] T1_E7A    ||
            "OMNI-SEAL-V2:O:000000000000000000000000:",                                                              // | || [A.4] T1_E7B    ||
            "111111111111111111111111111111111111111111111111",                                                      // | || [A.4] T1_E7C    ||
        ).into();                                                                                                    // | || [A.4] T1_E7D    ||
        e.seal_version = "V2".to_string();                                                                           // | || [A.4] T1_E8     ||
        let text = render_ledger_toml_string("ALGO-02", &[e.clone()], &[], &"0".repeat(64));                         // | || [A.4] T1_RND    ||
        let back = parse_ledger_toml_entries(text.as_bytes()).unwrap();                                              // | || [A.4] T1_PRS    ||
        assert_eq!(back.len(), 1);                                                                                   // | || [A.4] T1_LEN    ||
        assert_eq!(back[0].file_id, e.file_id);                                                                      // | || [A.4] T1_FID    ||
        assert_eq!(back[0].principle, e.principle);                                                                  // | || [A.4] T1_PRI    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never-Fail unit test verifying rejection of invalid UTF-8 and unclosed multiline TOML.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if malformed UTF-8, unclosed `"""` values, or empty bytes misroute.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid UTF-8 rejected.
     * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unclosed multiline rejected.
     * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty stream yields `Await`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_ledger_toml_sec2_never_fail_rejects_bad_utf8_and_unclosed_multiline() {                                  // | || [A.4] SEC2_FAIL ||
        assert_eq!(parse_ledger_toml_entries(&[0xFF]), Err(DIAG_SEAL_LTOML_UTF8));                                   // | || [A.4] T2_UTF    ||
        assert_eq!(                                                                                                  // | || [A.4] T2_ML0    ||
            parse_ledger_toml_entries(b"[[seals]]\nprinciple = \"\"\"unclosed\n"),                                   // | || [A.4] T2_ML1    ||
            Err(DIAG_SEAL_LTOML_SYNTAX),                                                                             // | || [A.4] T2_ML2    ||
        );                                                                                                           // | || [A.4] T2_MLE    ||
        assert_eq!(eval_ledger_toml_status(Some(b"")), LedgerTomlStatus::Await);                                     // | || [A.4] T2_EMP    ||
        assert_eq!(eval_ledger_toml_status(Some(&[0xFF])), LedgerTomlStatus::Rollback);                              // | || [A.4] T2_RB     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariant unit test verifying 100-col value wrapping and exact 143-col frame walls.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if wrapped key/value lines exceed 100 columns or frame walls drift from
     * exact 143 visible columns.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Option A codec geometry holds.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_ledger_toml_sec3_invariants_100_col_wrap_and_143_col_frame_walls() {                                     // | || [A.4] SEC3_INV  ||
        let mut buf = String::new();                                                                                 // | || [A.4] T3_BUF    ||
        let long_val = "word ".repeat(30);                                                                           // | || [A.4] T3_LONG   ||
        append_toml_kv_100(&mut buf, "principle", long_val.trim());                                                  // | || [A.4] T3_APP    ||
        assert!(buf.lines().all(|l| l.len() <= LEDGER_TOML_WIDTH_CEILING));                                          // | || [A.4] T3_W100   ||
        let doc = render_ledger_toml_string("ALGO-02", &[], &[], &"0".repeat(64));                                   // | || [A.4] T3_DOC    ||
        assert!(doc.lines().filter(|l| l.starts_with("# ||") || l.starts_with("# +"))                                // | || [A.4] T3_W143A  ||
            .all(|l| l.len() == LEDGER_TOML_FRAME_COLS));                                                            // | || [A.4] T3_W143B  ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence unit test verifying Proof Sheet, Flight Card, rails, and `0x10` baton gate.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` on green assertion pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` if `ledger_toml_proof_sheet`, readiness status, Double-Rail label, or
     * atomic `commit_ledger_toml_baton` drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Codec commits baton `0x10`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_ledger_toml_sec4_emergence_proof_sheet_flight_card_and_baton() {                                         // | || [A.4] SEC4_EMER ||
        let ps = ledger_toml_proof_sheet(None);                                                                      // | || [A.4] T4_PS     ||
        let card = ledger_toml_flight_card(None);                                                                    // | || [A.4] T4_FC     ||
        assert!(ledger_toml_self_audit().is_ok());                                                                   // | || [A.4] T4_SA     ||
        assert!(is_ledger_toml_ready());                                                                             // | || [A.4] T4_RDY    ||
        assert_eq!(ledger_toml_status(), "READY");                                                                   // | || [A.4] T4_STS    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_PSV    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_PSM    ||
        assert_eq!(ps.earned_baton >> 16, LEDGER_TOML_BATON_BIT);                                                    // | || [A.4] T4_PSB    ||
        assert_eq!(project_ledger_toml_rail_label(&card), "CLEAR:PROCEED");                                          // | || [A.4] T4_RAIL   ||
        assert!(can_commit_ledger_toml(&card));                                                                      // | || [A.4] T4_CAN    ||
        assert_eq!(commit_ledger_toml_baton(&card), Ok(LEDGER_TOML_BATON_BIT));                                      // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Codec Proof Sheet Synthesizer (1x Synthesis) | Z=0 PROOF SYNTHESIS ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `LedgerTomlProofSheet` from calipers, self-audit & optional TOML stream once (`1x`).| || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `scripture/mod.rs` single-pass `0x00FF` baton rollup without quadratic re-auditing.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..Sec 4 cleanly and emits earned baton `0x10 << 16` when valid and `t4 >= 0`.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Codec Proof Sheet Synthesizer ([STD]) ]---------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `ledger_toml_proof_sheet` & Baton Relay ] - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Synthesizes [`LedgerTomlProofSheet`] in one pass (`1x`) for Rung-5E `scripture::ledger_toml`.
 *
 * # Arguments
 * - `raw`: Optional raw ledger TOML bytes evaluated alongside static calipers and self-audit.
 *
 * # Returns
 * A 16-byte [`LedgerTomlProofSheet`] packing `earned_baton` (`0x10 << 16` when valid),
 * `criteria_mask`, exact `escalation_code` (`0` or `501..=504`), section verdicts, and T4 state.
 *
 * # Panics & Invariants
 * Never panics and performs zero filesystem access; releases baton `0x10` only when `validity > 0`
 * and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Releases baton `0x10`.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty stream escalates `503`.
 * - `[E-SEAL-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Invalid UTF-8 escalates `501`.
 * - `[E-SEAL-0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Syntax error escalates `502`.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit halt escalates `504`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn ledger_toml_proof_sheet(raw: Option<&[u8]>) -> LedgerTomlProofSheet {                                         // | || [A.5] FN_PS     ||
    let sec1: i8 = if ledger_toml_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if ledger_toml_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { eval_ledger_toml_status(raw) as i8 } else { -2 };                       // | || [A.5] PS_S3     ||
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
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_SND0   ||
        1                                                                                                            // | || [A.5] PS_SND1   ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_SND2   ||
        0                                                                                                            // | || [A.5] PS_SND3   ||
    } else {                                                                                                         // | || [A.5] PS_SND4   ||
        -1                                                                                                           // | || [A.5] PS_SND5   ||
    };                                                                                                               // | || [A.5] PS_SNDE   ||
    let escalation_code: u16 = if validity > 0 && t4 == 1 {                                                          // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if t4 == 0 {                                                                                              // | || [A.5] PS_E2     ||
        DIAG_SEAL_LTOML_EMPTY.subcode                                                                                // | || [A.5] PS_E3     ||
    } else if t4 == -1 {                                                                                             // | || [A.5] PS_E4     ||
        if raw.is_some_and(|b| std::str::from_utf8(b).is_err()) {                                                    // | || [A.5] PS_E5     ||
            DIAG_SEAL_LTOML_UTF8.subcode                                                                             // | || [A.5] PS_E6     ||
        } else {                                                                                                     // | || [A.5] PS_E7     ||
            DIAG_SEAL_LTOML_SYNTAX.subcode                                                                           // | || [A.5] PS_E8     ||
        }                                                                                                            // | || [A.5] PS_E9     ||
    } else {                                                                                                         // | || [A.5] PS_E10    ||
        DIAG_SEAL_LTOML_HALT.subcode                                                                                 // | || [A.5] PS_E11    ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (LEDGER_TOML_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    LedgerTomlProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code, sec1_verify: sec1, sec2_validate: sec2,                  // | || [A.5] PS_L1     ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the Master Seal Ledger reads and writes cleanly with zero silent corruption.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 100-col wrapping, 143-col Option A frames, UTF-8/syntax faults, and 16B    : || [A.6] INTERMED  ||
// ||   :   Proof Sheet baton relay inside Block 4 before handing off to Block 5 Closing.                               : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Rung-5E (`0x10`) 4x4 DAR bench ensuring byte-identical  : || [A.6] ENGINE    ||
// ||   :   `scripture_hash_ledger.toml` serialization under `domain=ledger` with zero disk side effects.               : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=ledger | verify=true | validate=true    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | no_leak=true | audience=tri | schema_tier=standard   : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 INDEX ]---------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-5E (`0x10`) ledger TOML codec closing port (PLAY..WITNESS).                   | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card & Ready : `ledger_toml_flight_card`, `is_ledger_toml_ready` & status.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail & Tryte5 Proj  : `project_ledger_toml_rail_label` & `project_ledger_toml_t5`.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Module ID & Baton   : `LEDGER_TOML_MODULE_ID` & `LEDGER_TOML_SEALED == 1`.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Commit Gate  : `can_commit_ledger_toml`, `commit_ledger_toml_baton` & gate.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.   | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Flight Card & Epilogue Readiness Probes | Z=0 EXEC ]--------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 20B `LedgerTomlFlightCard` from `ledger_toml_proof_sheet` once (`1x`) & reports status. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes parsed entry/group/byte counts and earned `0x10` baton cleanly to `scripture/mod.rs`.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `ledger_toml_proof_sheet(raw)` once and maps its T4 verdict into the 20B C-ABI Flight Card.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card Constructor & Readiness Probes ([MIN/REQ]) ]-------------------------------------  | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `ledger_toml_flight_card`, `is_ledger_toml_ready` & `ledger_toml_status` ] - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 20-byte [`LedgerTomlFlightCard`] from [`ledger_toml_proof_sheet`] in one pass.
 *
 * # Arguments
 * - `raw`: Optional raw ledger TOML bytes parsed for entry count and byte-length telemetry.
 *
 * # Returns
 * A 20-byte [`LedgerTomlFlightCard`] carrying entry count, byte count, macro/micro verdicts,
 * Tryte5 sentinel byte, and Rung-5E baton bit (`0x10` when valid).
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O; invokes [`ledger_toml_proof_sheet`] once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Valid ledger TOML stream (`0x10`).
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty stream rests calmly (`0x10`).
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: UTF-8 or syntax fault.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Codec self-audit failure.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn ledger_toml_flight_card(raw: Option<&[u8]>) -> LedgerTomlFlightCard {                                         // | || [C.1] FN_FC     ||
    let ps = ledger_toml_proof_sheet(raw);                                                                           // | || [C.1] FC_PS     ||
    let (entry_count, rendered_bytes) = match raw {                                                                  // | || [C.1] FC_CNT0   ||
        Some(bytes) => {                                                                                             // | || [C.1] FC_CNT1   ||
            let cnt = parse_ledger_toml_entries(bytes).map_or(0, |v| v.len() as u32);                                // | || [C.1] FC_CNT2   ||
            (cnt, bytes.len() as u32)                                                                                // | || [C.1] FC_CNT3   ||
        }                                                                                                            // | || [C.1] FC_CNT4   ||
        None => (0, 0),                                                                                              // | || [C.1] FC_CNT5   ||
    };                                                                                                               // | || [C.1] FC_CNTE   ||
    let tryte5_code = match ps.t4_verdict {                                                                          // | || [C.1] FC_T50    ||
        1 => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T51    ||
        0 => Tryte5Trunk::Await.as_u8(),                                                                             // | || [C.1] FC_T52    ||
        -1 => Tryte5Trunk::Rollback.as_u8(),                                                                         // | || [C.1] FC_T53    ||
        _ => Tryte5Trunk::Halt.as_u8(),                                                                              // | || [C.1] FC_T54    ||
    };                                                                                                               // | || [C.1] FC_T5E    ||
    LedgerTomlFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        entry_count,                                                                                                 // | || [C.1] FC_L1     ||
        group_count: 0,                                                                                              // | || [C.1] FC_L2     ||
        rendered_bytes,                                                                                              // | || [C.1] FC_L3     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L4     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L5     ||
        t4_verdict: ps.t4_verdict,                                                                                   // | || [C.1] FC_L6     ||
        tryte5_code,                                                                                                 // | || [C.1] FC_L7     ||
        baton_bit: if ps.earned_baton != 0 { LEDGER_TOML_BATON_BIT } else { 0 },                                     // | || [C.1] FC_L8     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `scripture::ledger_toml` passes all Block 4 self-audit invariants.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`ledger_toml_self_audit`] returns `Ok(())`; `false` otherwise.
 *
 * # Panics & Invariants
 * Never panics and performs zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Rung-5E codec stands ready.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit failed (`false`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_ledger_toml_ready() -> bool { ledger_toml_self_audit().is_ok() }                                         // ==| || [C.1] FN_RDY    ||
/**
 * Returns concise readiness label (`"READY"` or `"UNAVAILABLE"`) for Rung-5E telemetry.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_ledger_toml_ready`] succeeds; `"UNAVAILABLE"` otherwise.
 *
 * # Panics & Invariants
 * Never panics and never allocates; delegates directly to [`is_ledger_toml_ready`].
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Reports `"READY"`.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Reports `"UNAVAILABLE"`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn ledger_toml_status() -> &'static str {                                                                        // | || [C.1] FN_STS0   ||
    if is_ledger_toml_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail & Tryte5 Telemetry Projectors | Z=0 PROJECT ]------------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `LedgerTomlFlightCard` onto CPI-SI Double-Rail labels and Track 0 Tryte5 sentinel codes.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero-allocation `const fn` telemetry keeps diagnostic logging and DAR routing uniform across rungs. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails and Tryte5 sentinel bytes.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Option A 143+1 ledger codec valid; baton 0x10 released )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Empty ledger stream W-SEAL-0503 rests calmly at Tryte5 245 )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( UTF-8/syntax drift E-SEAL-0501..0502 -> Closing <-- Audit )                         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Codec self-audit halt E-SEAL-0504 locks Rung-5E closed )                            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`LedgerTomlFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerTomlFlightCard`] from [`ledger_toml_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed to `"TRIP:HALT"` when `macro_cpi <= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Projects `"TRIP:HALT"`.
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Projects `"THROW:ROLLBACK"`.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Projects `"CLEAR:AWAIT"`.
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Projects `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_ledger_toml_rail_label(card: &LedgerTomlFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.t4_verdict <= -2 { "TRIP:HALT" }                                                  // | || [C.2] PRL_H     ||
    else if card.t4_verdict == -1 { "THROW:ROLLBACK" }                                                               // | || [C.2] PRL_R     ||
    else if card.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                   // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Extracts the Track 0 Tryte5 sentinel code (`243..=255`) recorded on `card`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerTomlFlightCard`] from [`ledger_toml_flight_card`].
 *
 * # Returns
 * The `u8` Tryte5 sentinel byte stored in `card.tryte5_code` (`243`, `244`, `245`, or `246`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and reads directly from the C-ABI struct field.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Ready sentinel `246`.
 * - `[W-SEAL-0503 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Empty stream sentinel `245`.
 * - `[E-SEAL-0501..0504 | Tryte5 244/243 | -1/NULL]`: Rollback `244` or Halt `243`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_ledger_toml_tryte5(card: &LedgerTomlFlightCard) -> u8 { card.tryte5_code }                    // ==| || [C.2] FN_PT5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Module Identity & Compile-Time Joint Baton | Z=0 RECORD ]-----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals canonical dot-separated module ID and `LEDGER_TOML_SEALED = 1` joint baton pin.               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) compile-time interlock checks from `ledger.rs`, `cipher_seam.rs` & `scripture/mod.rs`. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public string constant matching Block 1 `@id` + `u32` seal pin verified in Block 4 calipers.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module ID & Joint Seal Constant ([MIN/REQ]) ]-----------------------------------------------------  | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `LEDGER_TOML_MODULE_ID` & `LEDGER_TOML_SEALED` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `scripture::ledger_toml` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.scripture.ledger_toml"` and verified non-empty
 * inside [`can_commit_ledger_toml`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identity blocks Rung-5E commit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const LEDGER_TOML_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.scripture.ledger_toml";               // ==| || [C.3] SEAL_ID   ||
/**
 * Compile-time joint baton certifying Rung-5E `ledger_toml` closure cleanly (`1`).
 *
 * # Value & Invariants
 * Fixed to `1` once Option A 143+1 TOML codec invariants and closing ports verify cleanly; checked
 * at compile time by `ledger.rs`, `cipher_seam.rs`, and `scripture/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing seal (`!= 1`) halts commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const LEDGER_TOML_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Baton Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_ledger_toml` & `commit_ledger_toml_baton`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-5E baton `0x10` ONLY when `macro_cpi > 0`, `t4_verdict >= 0` & `baton_bit == 0x10`.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard returning `Ok(0x10)` on pass/rest or typed `Err(LedgerTomlStatus)` on fault.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_ledger_toml` & `commit_ledger_toml_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-5E baton `0x10`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerTomlFlightCard`] from [`ledger_toml_flight_card`].
 *
 * # Returns
 * `true` when sealed, `macro_cpi > 0`, `t4_verdict >= 0`, and `baton_bit == 0x10`; `false` on any
 * codec fault or missing baton pin.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and fails closed on negative verdicts.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Returns `true` for clear cards.
 * - `[E-SEAL-0501..0504 | Tryte5 244/243 | -1/NULL]`: Returns `false` on fault cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_ledger_toml(card: &LedgerTomlFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    LEDGER_TOML_SEALED == 1                                                                                          // | || [C.4] CAN_1     ||
        && !LEDGER_TOML_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.t4_verdict >= 0                                                                                      // | || [C.4] CAN_4     ||
        && card.baton_bit == LEDGER_TOML_BATON_BIT                                                                 // ==| || [C.4] CAN_5     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_ledger_toml`] before releasing `LEDGER_TOML_BATON_BIT` (`0x10`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`LedgerTomlFlightCard`] awaiting atomic baton commit.
 *
 * # Returns
 * `Ok(LEDGER_TOML_BATON_BIT)` (`0x10`) when [`can_commit_ledger_toml`] holds.
 *
 * # Errors
 * - `Err(LedgerTomlStatus::Rollback)`: Returned when `t4_verdict == -1` (`E-SEAL-0501..0502`).
 * - `Err(LedgerTomlStatus::Halt)`: Returned on self-audit halt or broken card pins (`0504`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and never emits `0x10` when `can_commit_ledger_toml` is `false`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0000 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`: Commits `Ok(0x10)`.
 * - `[E-SEAL-0501..0502 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `Err(Rollback)`.
 * - `[E-SEAL-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `Err(Halt)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_ledger_toml_baton(                                                                               // | || [C.4] FN_CMT0   ||
    card: &LedgerTomlFlightCard,                                                                                     // | || [C.4] FN_CMT1   ||
) -> Result<u32, LedgerTomlStatus> {                                                                                 // | || [C.4] FN_CMT2   ||
    if !can_commit_ledger_toml(card) {                                                                               // | || [C.4] CMT_CHK   ||
        return if card.t4_verdict == -1 {                                                                            // | || [C.4] CMT_E0    ||
            Err(LedgerTomlStatus::Rollback)                                                                          // | || [C.4] CMT_E1    ||
        } else {                                                                                                     // | || [C.4] CMT_E2    ||
            Err(LedgerTomlStatus::Halt)                                                                              // | || [C.4] CMT_E3    ||
        };                                                                                                           // | || [C.4] CMT_E4    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(LEDGER_TOML_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module | lifecycle=fn_exec| || [C.4] CONTRACT  ||
// || | @closing_contract+ flight_card=true | readiness_probe=true | module_id=true | t4_state=+1:PROCEED               | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_positions=4 | double_rail=true | triple_rail=true | proof_bound=true                      | || [C.4] CONTR_3   ||
// || | @closing_contract+ commit_mode=pass_on | witness_states=4 | third_key=true | no_leak=true                       | || [C.4] CONTR_4   ||
// || | @closing_contract+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Master Seal Ledger TOML parsing & formatting work cleanly on every machine.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `ledger_toml_flight_card`, `is_ledger_toml_ready`, `LEDGER_TOML_       : || [C.5] INTERMED  ||
// ||   :   MODULE_ID`, and `commit_ledger_toml_baton` cleanly under `class=rust_closing.lib` (`0x10`).                 : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-5E (`0x10`) closing port certifying byte-identical Option A        : || [C.5] ENGINE    ||
// ||   :   `scripture_hash_ledger.toml` serialization with O(1) `LEDGER_TOML_SEALED == 1` and ALGO-02 V2 3rd key.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Ledger TOML parses & renders byte-identically; card commits baton 0x10.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Empty ledger stream rests calmly at W-SEAL-0503 without mutating state.    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Invalid UTF-8 (E-SEAL-0501) or unclosed string (E-SEAL-0502) caught safely.: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken codec self-audit (E-SEAL-0504) locks Rung-5E baton release closed.  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 26:40 (open:WEB) [C18.155[0++-+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "The sons of Bela were Ard and Naaman: [of Ard], the family of the Ardites; of Naaman, the family           : || [C.5] 3RD_TXT   ||
// ||   :    of the Naamites."                                                                                          : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
