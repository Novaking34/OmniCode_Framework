// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4D Tablet Rule Loader Leaf | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/tablet_loader.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.tablet_loader                                          | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4D - Passive `.tablet` Rule Twin Loader for 1:1 Parity Verification                 | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Parse Passive `.tablet` Rule Twins Using `common::vault` Geometry For 1:1 Parity Verification    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4D Tablet Loader Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass vault inner-room scan over `.tablet` rule rows                                  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  100-col Legacy <=> 140-col Transitional <=> Option A 143+1 LF = 144 B                            | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=100 cols | IDEAL=143 cols | MAX=7 `.tablet` contracts                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error, common::vault, schema, toml_loader | peer: parity           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Imports vault pillar/wall rulers directly from `crate::common::vault` (zero core indirection).| || [M.6] INVAR 2   ||
// || |                3. Every `.tablet` parse failure maps to `E-RULE-0401..0404` Tryte5 codes cleanly.               | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Leviticus 26:46                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "These are the statutes and judgments and laws, which the LORD made between him and the children of Israel  : || [Z:-1] KJV_TXT  ||
// ||   :    in mount Sinai by the hand of Moses."                                                                      : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web John 8:17                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "It's also written in your law that the testimony of two people is valid."                                  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C14.168[+--+-]] (Leviticus 26:46) | [C108.162[+----]] (John 8:17) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Passive tablet stones carry a second independent witness proving every rule pair matches 1:1   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d5ec308d798647bfdf70ac44:15a77ef3872dcd1da8f479a3321e596d6eb9d7e7864e1084      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads OmniCode's passive `.tablet` rule stones across 100-, 140-, and 143-column     : || [M.8] HUMAN     ||
// ||   :     layouts so `omnicheck` can confirm every `.toml` rule matches its `.tablet` twin word for word.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Imports vault pillar/wall indices directly from `crate::common::vault`,        : || [M.8] INTERMED  ||
// ||   :     extracts `snake_case : value` pairs & pipe lists, and populates all 7 `parse_*_tablet` rule contracts.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4D (`0x08`) leaf interlocking on `VAULT_SEALED`,        : || [M.8] ENGINE    ||
// ||   :     `SCHEMA_SEALED`, and `TOML_LOADER_SEALED`, emitting 20B/16B PODs & `E-RULE-0401..0404` Tryte5 codes.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tablet Rule Twin Loader Ontology  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4D Tablet Loader Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4D passive `.tablet` twin rule loader ontology (`O.1..O.6`).        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0401..0404` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `error`, `common::vault`, `schema` & `toml_loader`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Loader Pins & Codes  : Rev 5, baton `0x08` & `DIAG_RULE_TABLET_*` (`E-RULE-0401..0404`).   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `TabletLoaderStatus`, 20B Flight Card & 16B Proof Sheet PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4D Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents `.tablet` KV extraction, pipe-list splitting, 7 rule twin parsers & `E-RULE-0401..0404`.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps geometric `.tablet` twin extraction decoupled cleanly from `.toml` and `rules/mod.rs`.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4D Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4D` (`0x08`) passive `.tablet` rule twin loader leaf for `omnicheck::rules`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Reads OmniCode's passive `.tablet` rule stones across legacy `100`-col, transitional `140`-col,
 * and Option A `143`-col layouts to confirm 1:1 parity against `.toml` rules.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4D` (`0x08`) strictly above `error` (`0x0002`), `common::vault` (`0x08`),
 * `rules::schema` (`0x01`), and `rules::toml_loader` (`0x04`). Imports Sovereign vault pillar and
 * wall geometry directly from `crate::common::vault`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid UTF-8 bytes in tablet.
 * - `[E-RULE-0402 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Misaligned pillar/wall row.
 * - `[E-RULE-0403 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: Invalid int/bool scalar value.
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Revision pin or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `error`, `common::vault`, `super::schema`, and `super::toml_loader` helpers.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates `core` geometry indirection by binding directly to Rung-2D `crate::common::vault`.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Bindings ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Vault Geometry, Schema, Scalar Parsers & Error Diagnostics ] - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::schema::{RuleSet, SCHEMA_SEALED};                                                                         // | || [O.2] USE_SCH   ||
use super::toml_loader::{TOML_LOADER_SEALED, parse_bool_field, parse_usize_field};                                   // | || [O.2] USE_TML   ||
use crate::common::vault::{                                                                                          // | || [O.2] USE_VL0   ||
    LEGACY_VAULT_COLS, SOVEREIGN_VAULT_COLS, VAULT_SEALED, vault_pillar_idx_for_width,                               // | || [O.2] USE_VL1   ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_VL2   ||
};                                                                                                                   // | || [O.2] USE_VLE   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tablet Loader Revision, Baton Bit & Diagnostic Pins | Z=0 PINS ]-----------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x08` & `DIAG_RULE_TABLET_*` (`E-RULE-0401..0404`).                             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps every `.tablet` decoding fault cleanly onto Tryte5 trunks for DAR localization.                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside `ERROR`, `VAULT`, `SCHEMA` & `TOML_LOADER` seals.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit & Diagnostic Code Constants ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x08 & E-RULE-0401..0404 Presets ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Tablet rule loader revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and runtime in commit gates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: revision mismatch halts Rung 4D.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TABLET_LOADER_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit for Rung-4D `rules::tablet_loader` (`0x08`).
 *
 * # Value & Invariants
 * - Fixed at `0x08` (`u32`), bitwise-disjoint from sibling Rung-4 leaves (`0x01..0x20`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on preflight fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TABLET_LOADER_BATON_BIT: u32 = 0x08;                                                                     // ==| || [PIN] BATON=08  ||
/**
 * Re-exports the 4 canonical Rung-4D `rules::tablet_loader` diagnostic codes from `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_RULE_TABLET_INVALID_UTF8`: `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc]`
 * - `DIAG_RULE_TABLET_BAD_PILLAR`: `[E-RULE-0402 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_RULE_TABLET_BAD_SCALAR`: `[E-RULE-0403 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`
 * - `DIAG_RULE_TABLET_SELF_AUDIT`: `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub use crate::error::{                                                                                              // | || [O.3] D1_DEF    ||
    DIAG_RULE_TABLET_BAD_PILLAR, DIAG_RULE_TABLET_BAD_SCALAR, DIAG_RULE_TABLET_INVALID_UTF8,                         // | || [O.3] D2_DEF    ||
    DIAG_RULE_TABLET_SELF_AUDIT,                                                                                     // | || [O.3] D3_DEF    ||
};                                                                                                                 // ==| || [PIN] E_0404    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TabletLoaderStatus`, 20B `TabletLoaderFlightCard` & 16B `TabletLoaderProofSheet` PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `rules/mod.rs` and Tier-1/2 tests deterministic zero-padding POD verification records.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Both `#[repr(C)]` PODs are statically pinned to `20` and `16` bytes in Block 4 `A.1`.               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum, 20B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: TabletLoaderStatus, TabletLoaderFlightCard (20B) & ProofSheet (16B) ] - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-4D `rules::tablet_loader` buffer scanning (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: `.tablet` buffer decoded cleanly with one or more KV pairs.
 * - `Await (0)`: valid `.tablet` text containing zero KV rule rows.
 * - `Rollback (-1)`: invalid UTF-8, misaligned pillar, or scalar conversion failure.
 * - `Halt (-2)`: revision pin or self-audit invariant tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Discriminants are pinned compile-time in Block 4 `A.1` static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401..0403 | Tryte5 244/249/251]` (`Rollback`), `[E-RULE-0404 | Tryte5 243]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TabletLoaderStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * `.tablet` buffer decoded cleanly with one or more KV pairs (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Valid `.tablet` text containing zero KV rule rows (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Invalid UTF-8, misaligned pillar, or scalar conversion failure (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Revision pin or self-audit invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Tablet Loader Flight Card POD.
 *
 * # Fields
 * - `interface_rev`, `baton_bit`: ABI rev (`5`) and earned Rung-4D baton (`0x08` or `0`).
 * - `pair_count`, `byte_len`: decoded KV pair count and scanned byte length.
 * - `macro_cpi`, `micro_si`, `tryte5_trunk`, `reserved`: dual-rail T4, sentinel byte, zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero hidden padding (`4*4 + 4*1 = 20B`).
 *
 * # Invariants
 * - `baton_bit == TABLET_LOADER_BATON_BIT` iff preflight passed; `reserved == 0` unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401..0404 | Tryte5 243..251]`: mapped via [`project_tablet_loader_diag_tag`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TabletLoaderFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`TABLET_LOADER_REV = 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned Rung-4D baton bit (`TABLET_LOADER_BATON_BIT = 0x08`, or `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Count of decoded KV pairs in the inspected `.tablet` buffer.
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub pair_count: u32,                                                                                             // | || [POD] PAIRS     ||
    /**
     * Count of bytes scanned in the inspected `.tablet` buffer.
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub byte_len: u32,                                                                                               // | || [POD] BYTES     ||
    /**
     * Macro CPI- ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI loader verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Projected Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /**
     * Explicit zero alignment tail locking exact 20-byte ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Tablet Loader Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: baton word, 4-bit mask, DAR subcode.
 * - `sec1_verify..sec4_emerge`: individual Block 4 section verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: monotone summary and zero alignment pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding (`4 + 2 + 2 + 8*1 = 16B`).
 *
 * # Invariants
 * - `earned_baton == 0` whenever `validity <= 0` or `t4_verdict < 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401..0404 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TabletLoaderProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-4D baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-4D DAR subcode (`401..=404`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers & downward seal verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 buffer parse triad verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent pipe-list invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
     * Explicit zero alignment tail locking exact 16-byte ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Reads passive `.tablet` rule stones across 100/140/143-col layouts cleanly.            : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pulls Sovereign vault pillar indices directly from `crate::common::vault`,       : || [O.5] INTERMED  ||
// ||   :   reuses `toml_loader` scalar parsers, and populates all 7 `parse_*_tablet` twin loaders in Block 3.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4D (`0x08`) leaf interlocking on `VAULT_SEALED`, `SCHEMA_SEALED`,  : || [O.5] ENGINE    ||
// ||   :   and `TOML_LOADER_SEALED`, emitting `E-RULE-0401..0404` Tryte5 diagnostics & 16B Proof Sheets.               : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tablet KV Extractor & 7 Rule Twin Loaders | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] KV Extractor | [B.2] Rulers & Lang | [B.3] 5-Block Twins | [B.4] WHY/Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] KV Extractor    : `split_tablet_pipe_list` & `parse_tablet_kv_pairs` via `vault`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Rulers & Lang   : `parse_structural_rulers_tablet` & `parse_language_policies_*`.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     5-Block Twins   : `parse_{metadata,opening,body,audit,closing}_standard_tablet`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure Y-Space `.tablet` loaders + `eval_tablet_loader_status`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] `.tablet` Pipe-List Splitter & Vault Inner-Room KV Extractor | Z=0 EXTRACTOR ]----------------+ || [B.1] EXTRACTOR ||
// || | DOC: WHAT - Splits `a | b | c` lists and extracts `snake_case : value` pairs from 100/140/143-col `.tablet`s.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures passive `.tablet` rule stones hydrate independently from `.toml` using `common::vault`.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Tracks `active_block` (`BLOCK 1..5`) and slices inner walls via `vault_pillar_idx_for_width`.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Pipe-List Splitter & Inner-Room KV Scanner ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] KV_SCAN ||
// || | - - [ Group B.1.1.a: split_tablet_pipe_list & parse_tablet_kv_pairs ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Splits a pipe-delimited `.tablet` list string (`"a | b | c"`) into trimmed items.
 *
 * # Arguments
 * - `raw`: Raw `.tablet` value string containing zero or more single-pipe separators.
 *
 * # Returns
 * `Vec<String>` of non-empty trimmed items preserving left-to-right source order.
 *
 * # Panics & Invariants
 * - Never panics; empty segments produced by leading, trailing, or empty spans are omitted.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; feeds list fields in all seven `parse_*_tablet` loaders.
 */                                                                                                                  // | || [B.1] DOC_SPL   ||
#[must_use]                                                                                                          // | || [B.1] MU_SPL    ||
pub fn split_tablet_pipe_list(raw: &str) -> Vec<String> {                                                            // | || [B.1] FN_SPL    ||
    raw.split('|')                                                                                                   // | || [B.1] SPL_0     ||
        .map(str::trim)                                                                                              // | || [B.1] SPL_1     ||
        .filter(|s| !s.is_empty())                                                                                   // | || [B.1] SPL_2     ||
        .map(ToString::to_string)                                                                                    // | || [B.1] SPL_3     ||
        .collect()                                                                                                 // ==| || [B.1] SPL_RET   ||
}                                                                                                                    // | || [B.1] FN_SPLE   ||
/**
 * Extracts `snake_case_key : value` pairs from `.tablet` Inner Room content lines.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 `.tablet` rule stone bytes across `100`, `140`, or `143`-col layouts.
 *
 * # Returns
 * `Ok(Vec<(String, String)>)` of validated lowercase `snake_case` key and trimmed value pairs.
 *
 * # Errors
 * Returns `Err(String)` when `raw` is not valid UTF-8 (`E-RULE-0401`).
 *
 * # Panics & Invariants
 * - Never panics; uses `crate::common::vault` pillar/wall indices and tracks `BLOCK 1..5`.
 * - Skips rows outside Blocks 2 and 3 or rows missing the central double-pipe pillar safely.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 */                                                                                                                  // | || [B.1] DOC_KV    ||
fn parse_tablet_kv_pairs(raw: &[u8]) -> Result<Vec<(String, String)>, String> {                                      // | || [B.1] FN_KV     ||
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 .tablet: {e}"))?;                         // | || [B.1] KV_0      ||
    let mut pairs = Vec::new();                                                                                      // | || [B.1] KV_1      ||
    let mut active_block = 0usize;                                                                                   // | || [B.1] KV_2      ||
    for line in text.lines() {                                                                                       // | || [B.1] KV_3      ||
        if line.contains("BLOCK 1:") {                                                                               // | || [B.1] KV_B1     ||
            active_block = 1;                                                                                        // | || [B.1] KV_B1V    ||
        } else if line.contains("BLOCK 2:") {                                                                        // | || [B.1] KV_B2     ||
            active_block = 2;                                                                                        // | || [B.1] KV_B2V    ||
        } else if line.contains("BLOCK 3:") {                                                                        // | || [B.1] KV_B3     ||
            active_block = 3;                                                                                        // | || [B.1] KV_B3V    ||
        } else if line.contains("BLOCK 4:") {                                                                        // | || [B.1] KV_B4     ||
            active_block = 4;                                                                                        // | || [B.1] KV_B4V    ||
        } else if line.contains("BLOCK 5:") {                                                                        // | || [B.1] KV_B5     ||
            active_block = 5;                                                                                        // | || [B.1] KV_B5V    ||
        }                                                                                                            // | || [B.1] KV_BE     ||
        let is_vault_row = (active_block == 2 || active_block == 3)                                                  // | || [B.1] KV_V0     ||
            && line.starts_with("|| | ")                                                                             // | || [B.1] KV_V1     ||
            && (line.len() == SOVEREIGN_VAULT_COLS || line.len() == LEGACY_VAULT_COLS);                              // | || [B.1] KV_V2     ||
        let inner = if line.starts_with("| | ") && line.len() >= 75 {                                                // | || [B.1] KV_I0     ||
            line[4..74].trim()                                                                                       // | || [B.1] KV_I1     ||
        } else if is_vault_row {                                                                                     // | || [B.1] KV_I2     ||
            let p = vault_pillar_idx_for_width(line.len());                                                          // | || [B.1] KV_I3     ||
            let r = vault_room_right_idx_for_width(line.len());                                                      // | || [B.1] KV_I4     ||
            if line.get(p..p + 2) != Some("||") || line.as_bytes().get(r) != Some(&b'|') {                           // | || [B.1] KV_I5     ||
                continue;                                                                                            // | || [B.1] KV_I6     ||
            }                                                                                                        // | || [B.1] KV_I7     ||
            line[5..r].trim()                                                                                        // | || [B.1] KV_I8     ||
        } else {                                                                                                     // | || [B.1] KV_I9     ||
            continue;                                                                                                // | || [B.1] KV_I10    ||
        };                                                                                                           // | || [B.1] KV_IE     ||
        let Some((lhs, rhs)) = inner.split_once(':') else {                                                          // | || [B.1] KV_SP0    ||
            continue;                                                                                                // | || [B.1] KV_SP1    ||
        };                                                                                                           // | || [B.1] KV_SPE    ||
        let key = lhs.trim();                                                                                        // | || [B.1] KV_K0     ||
        let valid_key = !key.is_empty()                                                                              // | || [B.1] KV_K1     ||
            && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');                       // | || [B.1] KV_K2     ||
        if !valid_key { continue; }                                                                                  // | || [B.1] KV_K3     ||
        pairs.push((key.to_string(), rhs.trim().to_string()));                                                       // | || [B.1] KV_PUSH   ||
    }                                                                                                                // | || [B.1] KV_LE     ||
    Ok(pairs)                                                                                                        // | || [B.1] KV_RET    ||
}                                                                                                                    // | || [B.1] FN_KVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Structural Rulers & Language Policy `.tablet` Twin Parsers | Z=0 LOADERS ]------------------+ || [B.2] RUL_LANG  ||
// || | DOC: WHAT - Parses `structural_rulers.tablet` and `language_policies.tablet` into `RuleSet`.                    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Hydrates geometry and language guardrails directly from passive `.tablet` twin stones.              | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Reuses `parse_tablet_kv_pairs`, `split_tablet_pipe_list`, and `toml_loader` scalar parsers.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Structural Rulers & Language Policy `.tablet` Parsers ([MIN/REQ]) ]-------------------------------- | || [B.2.1] LOAD_2  ||
// || | - - [ Group B.2.1.a: parse_structural_rulers_tablet & parse_language_policies_tablet ] - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Parses `structural_rulers.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `structural_rulers.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with ruler, envelope, and verdict fields.
 *
 * # Returns
 * `Ok(())` when every extracted ruler/verdict key parses cleanly into `out`.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; mirrors `parse_structural_rulers_toml` 1:1 for parity checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.2] DOC_SR    ||
pub fn parse_structural_rulers_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                         // | || [B.2] FN_SR     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.2] SR_LP     ||
        match k.as_str() {                                                                                           // | || [B.2] SR_M      ||
            "banner_cols" => out.banner_cols = parse_usize_field(&v, &k)?,                                           // | || [B.2] SR_01     ||
            "max_line_cols" => out.max_line_cols = parse_usize_field(&v, &k)?,                                       // | || [B.2] SR_02     ||
            "tablet_vault_cols" => out.tablet_vault_cols = parse_usize_field(&v, &k)?,                               // | || [B.2] SR_03     ||
            "tablet_pillar_col" => out.tablet_pillar_col = parse_usize_field(&v, &k)?,                               // | || [B.2] SR_04     ||
            "tablet_room_left_col" => out.tablet_room_left_col = parse_usize_field(&v, &k)?,                         // | || [B.2] SR_05     ||
            "tablet_room_right_col" => out.tablet_room_right_col = parse_usize_field(&v, &k)?,                       // | || [B.2] SR_06     ||
            "vault_cols" => out.vault_cols = parse_usize_field(&v, &k)?,                                             // | || [B.2] SR_07     ||
            "vault_inner_cols" => out.vault_inner_cols = parse_usize_field(&v, &k)?,                                 // | || [B.2] SR_08     ||
            "vault_gutter_cols" => out.vault_gutter_cols = parse_usize_field(&v, &k)?,                               // | || [B.2] SR_09     ||
            "vault_center_col" => out.vault_center_col = parse_usize_field(&v, &k)?,                                 // | || [B.2] SR_10     ||
            "lucas_inner_cols" => out.lucas_inner_cols = parse_usize_field(&v, &k)?,                                 // | || [B.2] SR_11     ||
            "require_5block" => out.require_5block = parse_bool_field(&v, &k)?,                                      // | || [B.2] SR_12     ||
            "ascii_only" => out.ascii_only = parse_bool_field(&v, &k)?,                                              // | || [B.2] SR_13     ||
            "required_blocks" => out.required_blocks = split_tablet_pipe_list(&v),                                   // | || [B.2] SR_14     ||
            "wx_markers" => out.wx_markers = split_tablet_pipe_list(&v),                                             // | || [B.2] SR_15     ||
            "scaffold_heads" => out.scaffold_heads = split_tablet_pipe_list(&v),                                     // | || [B.2] SR_16     ||
            "proceed" => out.verdict_proceed = v,                                                                    // | || [B.2] SR_17     ||
            "await" => out.verdict_await = v,                                                                        // | || [B.2] SR_18     ||
            "rollback" => out.verdict_rollback = v,                                                                  // | || [B.2] SR_19     ||
            "halt" => out.verdict_halt = v,                                                                          // | || [B.2] SR_20     ||
            _ => {}                                                                                                  // | || [B.2] SR_OT     ||
        }                                                                                                            // | || [B.2] SR_ME     ||
    }                                                                                                                // | || [B.2] SR_LE     ||
    Ok(())                                                                                                           // | || [B.2] SR_OK     ||
}                                                                                                                    // | || [B.2] FN_SRE    ||
/**
 * Parses `language_policies.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `language_policies.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with per-language guardrail fields.
 *
 * # Returns
 * `Ok(())` when every extracted language policy key parses cleanly into `out`.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; mirrors `parse_language_policies_toml` 1:1 for parity checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.2] DOC_LP    ||
pub fn parse_language_policies_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                         // | || [B.2] FN_LP     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.2] LP_LP     ||
        match k.as_str() {                                                                                           // | || [B.2] LP_M      ||
            "c_standards" => out.c_standards = split_tablet_pipe_list(&v),                                           // | || [B.2] LP_01     ||
            "cpp_standards" => out.cpp_standards = split_tablet_pipe_list(&v),                                       // | || [B.2] LP_02     ||
            "polyglot_cpp_standards" => out.polyglot_cpp_standards = split_tablet_pipe_list(&v),                     // | || [B.2] LP_03     ||
            "zero_heap_layers" => out.zero_heap_layers = split_tablet_pipe_list(&v),                                 // | || [B.2] LP_04     ||
            "test_exempt_dirs" => out.test_exempt_dirs = split_tablet_pipe_list(&v),                                 // | || [B.2] LP_05     ||
            "forbidden_includes" => out.forbidden_includes = split_tablet_pipe_list(&v),                             // | || [B.2] LP_06     ||
            "forbidden_allocs" => out.forbidden_allocs = split_tablet_pipe_list(&v),                                 // | || [B.2] LP_07     ||
            "doc_markers" => out.c_doc_markers = split_tablet_pipe_list(&v),                                         // | || [B.2] LP_08     ||
            "ast_doc_markers" => out.c_ast_doc_markers = split_tablet_pipe_list(&v),                                 // | || [B.2] LP_09     ||
            "forbid_framed_line_doc" => out.c_forbid_framed_line_doc = parse_bool_field(&v, &k)?,                    // | || [B.2] LP_10     ||
            "tape_spine" => out.tape_spine = split_tablet_pipe_list(&v),                                             // | || [B.2] LP_11     ||
            "flow_operators" => out.flow_operators = split_tablet_pipe_list(&v),                                     // | || [B.2] LP_12     ||
            "forbid_shebang" => out.forbid_shebang = parse_bool_field(&v, &k)?,                                      // | || [B.2] LP_13     ||
            "doc_prefixes" => out.rust_doc_prefixes = split_tablet_pipe_list(&v),                                    // | || [B.2] LP_14     ||
            "max_external_deps" => out.max_external_deps = parse_usize_field(&v, &k)?,                               // | || [B.2] LP_15     ||
            "go_min_version" => out.go_min_version = v,                                                              // | || [B.2] LP_16     ||
            "go_doc_prefixes" => out.go_doc_prefixes = split_tablet_pipe_list(&v),                                   // | || [B.2] LP_17     ||
            "go_max_external_deps" => out.go_max_external_deps = parse_usize_field(&v, &k)?,                         // | || [B.2] LP_18     ||
            "go_forbid_cgo" => out.go_forbid_cgo = parse_bool_field(&v, &k)?,                                        // | || [B.2] LP_19     ||
            "frame_beam_cols" => out.frame_beam_cols = parse_usize_field(&v, &k)?,                                   // | || [B.2] LP_20     ||
            "slate_trim_cols" => out.slate_trim_cols = parse_usize_field(&v, &k)?,                                   // | || [B.2] LP_21     ||
            "config_binding_ops" => out.config_binding_ops = split_tablet_pipe_list(&v),                             // | || [B.2] LP_22     ||
            "schema_keys" => out.data_schema_keys = split_tablet_pipe_list(&v),                                      // | || [B.2] LP_23     ||
            "require_data_audit_closing" => {                                                                        // | || [B.2] LP_24A    ||
                out.require_data_audit_closing = parse_bool_field(&v, &k)?;                                          // | || [B.2] LP_24B    ||
            }                                                                                                        // | || [B.2] LP_24E    ||
            "enforce_room_block_alignment" => {                                                                      // | || [B.2] LP_25A    ||
                out.enforce_room_block_alignment = parse_bool_field(&v, &k)?;                                        // | || [B.2] LP_25B    ||
            }                                                                                                        // | || [B.2] LP_25E    ||
            "enforce_pair_identity_parity" => {                                                                      // | || [B.2] LP_26A    ||
                out.enforce_pair_identity_parity = parse_bool_field(&v, &k)?;                                        // | || [B.2] LP_26B    ||
            }                                                                                                        // | || [B.2] LP_26E    ||
            "adoc_max_line_cols" => out.adoc_max_line_cols = parse_usize_field(&v, &k)?,                             // | || [B.2] LP_27     ||
            "adoc_border_style" => out.adoc_border_style = v,                                                        // | || [B.2] LP_28     ||
            "adoc_ceiling_cols" => out.adoc_ceiling_cols = parse_usize_field(&v, &k)?,                               // | || [B.2] LP_29     ||
            "adoc_allow_closed_legacy" => out.adoc_allow_closed_legacy = parse_bool_field(&v, &k)?,                  // | || [B.2] LP_30     ||
            "md_max_line_cols" => out.md_max_line_cols = parse_usize_field(&v, &k)?,                                 // | || [B.2] LP_31     ||
            "md_border_style" => out.md_border_style = v,                                                            // | || [B.2] LP_32     ||
            "md_ceiling_cols" => out.md_ceiling_cols = parse_usize_field(&v, &k)?,                                   // | || [B.2] LP_33     ||
            "md_allow_80_col_legacy" => out.md_allow_80_col_legacy = parse_bool_field(&v, &k)?,                      // | || [B.2] LP_34     ||
            "toml_block1_comment_only" => out.toml_block1_comment_only = parse_bool_field(&v, &k)?,                  // | || [B.2] LP_35     ||
            "toml_enforce_x_hemisphere_parity" => {                                                                  // | || [B.2] LP_36A    ||
                out.toml_enforce_x_hemisphere_parity = parse_bool_field(&v, &k)?;                                    // | || [B.2] LP_36B    ||
            }                                                                                                        // | || [B.2] LP_36E    ||
            "toml_schema_parity_keys" => out.toml_schema_parity_keys = split_tablet_pipe_list(&v),                   // | || [B.2] LP_37     ||
            "toml_track_parity_keys" => out.toml_track_parity_keys = split_tablet_pipe_list(&v),                     // | || [B.2] LP_38     ||
            "toml_cargo_version_prefix_match" => {                                                                   // | || [B.2] LP_39A    ||
                out.toml_cargo_version_prefix_match = parse_bool_field(&v, &k)?;                                     // | || [B.2] LP_39B    ||
            }                                                                                                        // | || [B.2] LP_39E    ||
            "makefile_forbid_tabs" => out.makefile_forbid_tabs = parse_bool_field(&v, &k)?,                          // | || [B.2] LP_40     ||
            "makefile_forbid_backslashes" => {                                                                       // | || [B.2] LP_41A    ||
                out.makefile_forbid_backslashes = parse_bool_field(&v, &k)?;                                         // | || [B.2] LP_41B    ||
            }                                                                                                        // | || [B.2] LP_41E    ||
            "makefile_forbid_python" => out.makefile_forbid_python = parse_bool_field(&v, &k)?,                      // | || [B.2] LP_42     ||
            "makefile_require_recipeprefix" => {                                                                     // | || [B.2] LP_43A    ||
                out.makefile_require_recipeprefix = parse_bool_field(&v, &k)?;                                       // | || [B.2] LP_43B    ||
            }                                                                                                        // | || [B.2] LP_43E    ||
            "makefile_require_oneshell" => {                                                                         // | || [B.2] LP_44A    ||
                out.makefile_require_oneshell = parse_bool_field(&v, &k)?;                                           // | || [B.2] LP_44B    ||
            }                                                                                                        // | || [B.2] LP_44E    ||
            "asm_dialects" => out.asm_dialects = split_tablet_pipe_list(&v),                                         // | || [B.2] LP_45     ||
            "asm_require_wx_stack" => out.asm_require_wx_stack = parse_bool_field(&v, &k)?,                          // | || [B.2] LP_46     ||
            "asm_zero_heap" => out.asm_zero_heap = parse_bool_field(&v, &k)?,                                        // | || [B.2] LP_47     ||
            "ld_require_entry" => out.ld_require_entry = parse_bool_field(&v, &k)?,                                  // | || [B.2] LP_48     ||
            "ld_forbid_rwx_phdr" => out.ld_forbid_rwx_phdr = parse_bool_field(&v, &k)?,                              // | || [B.2] LP_49     ||
            "ld_require_sections" => out.ld_require_sections = parse_bool_field(&v, &k)?,                            // | || [B.2] LP_50     ||
            "systemd_forbid_inline_hash" => {                                                                        // | || [B.2] LP_51A    ||
                out.systemd_forbid_inline_hash = parse_bool_field(&v, &k)?;                                          // | || [B.2] LP_51B    ||
            }                                                                                                        // | || [B.2] LP_51E    ||
            "systemd_require_unit_section" => {                                                                      // | || [B.2] LP_52A    ||
                out.systemd_require_unit_section = parse_bool_field(&v, &k)?;                                        // | || [B.2] LP_52B    ||
            }                                                                                                        // | || [B.2] LP_52E    ||
            "systemd_require_install_section" => {                                                                   // | || [B.2] LP_53A    ||
                out.systemd_require_install_section = parse_bool_field(&v, &k)?;                                     // | || [B.2] LP_53B    ||
            }                                                                                                        // | || [B.2] LP_53E    ||
            "yaml_forbid_tabs" => out.yaml_forbid_tabs = parse_bool_field(&v, &k)?,                                  // | || [B.2] LP_54     ||
            "yaml_max_line_cols" => out.yaml_max_line_cols = parse_usize_field(&v, &k)?,                             // | || [B.2] LP_55     ||
            "yaml_border_style" => out.yaml_border_style = v,                                                        // | || [B.2] LP_56     ||
            "modelfile_require_from" => out.modelfile_require_from = parse_bool_field(&v, &k)?,                      // | || [B.2] LP_57     ||
            "modelfile_max_line_cols" => out.modelfile_max_line_cols = parse_usize_field(&v, &k)?,                   // | || [B.2] LP_58     ||
            "modelfile_border_style" => out.modelfile_border_style = v,                                              // | || [B.2] LP_59     ||
            _ => {}                                                                                                  // | || [B.2] LP_OT     ||
        }                                                                                                            // | || [B.2] LP_ME     ||
    }                                                                                                                // | || [B.2] LP_LE     ||
    Ok(())                                                                                                           // | || [B.2] LP_OK     ||
}                                                                                                                    // | || [B.2] FN_LPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Five-Block Standard `.tablet` Twin Parsers & Loader Evaluator | Z=0 STANDARDS ]---------------+ || [B.3] FIVE_BLK  ||
// || | DOC: WHAT - Parses `metadata`, `opening`, `body`, `audit`, and `closing` `.tablet` twins + status evaluator.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact continuation-row extension (`*_ext`, `*_more`, `*_tail`) for 1:1 `.toml` parity.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Loops extracted inner-room `(k, v)` pairs matching every Block `1..5` field cleanly.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Five-Block `.tablet` Twin Parsers & Evaluator ([STD]) ]-------------------------------------------- | || [B.3.1] STD_5   ||
// || | - - [ Group B.3.1.a: Metadata, Opening, Body, Audit, Closing Twin Loaders & Evaluator ] - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Parses `metadata_standard.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `metadata_standard.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 1 metadata conformance fields.
 *
 * # Returns
 * `Ok(())` when all extracted Block 1 keys and continuation rows parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; appends `*_ext` and `*_cpp` continuation rows preserving exact list order.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.3] DOC_MT    ||
pub fn parse_metadata_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                         // | || [B.3] FN_MT     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.3] MT_LP     ||
        match k.as_str() {                                                                                           // | || [B.3] MT_M      ||
            "tier_failed" => out.meta_tier_failed = v,                                                               // | || [B.3] MT_01     ||
            "tier_outdated" => out.meta_tier_outdated = v,                                                           // | || [B.3] MT_02     ||
            "tier_minimal" => out.meta_tier_minimal = v,                                                             // | || [B.3] MT_03     ||
            "tier_standard" => out.meta_tier_standard = v,                                                           // | || [B.3] MT_04     ||
            "seal_prefix" => out.meta_seal_prefix = v,                                                               // | || [B.3] MT_05     ||
            "require_block1_5" => out.meta_require_block1_5 = parse_bool_field(&v, &k)?,                             // | || [B.3] MT_06     ||
            "pass_min_identity" => out.meta_pass_min_identity = parse_bool_field(&v, &k)?,                           // | || [B.3] MT_07     ||
            "allow_minimal_skeleton" => out.meta_allow_minimal_skeleton = parse_bool_field(&v, &k)?,                 // | || [B.3] MT_08     ||
            "minimal_max_tags" => out.meta_minimal_max_tags = parse_usize_field(&v, &k)?,                            // | || [B.3] MT_09     ||
            "require_vault_140" => out.meta_require_vault_140 = parse_bool_field(&v, &k)?,                           // | || [B.3] MT_10     ||
            "require_dual_witness" => out.meta_require_dual_witness = parse_bool_field(&v, &k)?,                     // | || [B.3] MT_11     ||
            "require_web_echo" | "require_third_key" => {                                                            // | || [B.3] MT_12A    ||
                out.meta_require_block5_web_echo = parse_bool_field(&v, &k)?;                                        // | || [B.3] MT_12B    ||
            }                                                                                                        // | || [B.3] MT_12E    ||
            "require_index_m0" => out.meta_require_index_m0 = parse_bool_field(&v, &k)?,                             // | || [B.3] MT_13     ||
            "require_flow_arrow" => out.meta_require_flow_arrow = parse_bool_field(&v, &k)?,                         // | || [B.3] MT_14     ||
            "require_metadata_contract" => {                                                                         // | || [B.3] MT_15A    ||
                out.meta_require_metadata_contract = parse_bool_field(&v, &k)?;                                      // | || [B.3] MT_15B    ||
            }                                                                                                        // | || [B.3] MT_15E    ||
            "reject_bare_date" => out.meta_reject_bare_date = parse_bool_field(&v, &k)?,                             // | || [B.3] MT_16     ||
            "standard_modules" => out.meta_standard_modules = split_tablet_pipe_list(&v),                            // | || [B.3] MT_17     ||
            "z_markers" => out.meta_z_markers = split_tablet_pipe_list(&v),                                          // | || [B.3] MT_18     ||
            "m1_id_tags" | "m1_header_tags" => out.meta_m1_id_tags = split_tablet_pipe_list(&v),                     // | || [B.3] MT_19     ||
            "m2_ver_tags" | "m2_id_tags" => out.meta_m2_ver_tags = split_tablet_pipe_list(&v),                       // | || [B.3] MT_20     ||
            "m3_time_tags" | "m3_lifecycle_tags" => {                                                                // | || [B.3] MT_21A    ||
                out.meta_m3_time_tags = split_tablet_pipe_list(&v);                                                  // | || [B.3] MT_21B    ||
            }                                                                                                        // | || [B.3] MT_21E    ||
            "m4_sys_tags" | "m4_role_tags" => out.meta_m4_sys_tags = split_tablet_pipe_list(&v),                     // | || [B.3] MT_22     ||
            "m5_seam_tags" | "m5_chassis_tags" => {                                                                  // | || [B.3] MT_23A    ||
                out.meta_m5_seam_tags = split_tablet_pipe_list(&v);                                                  // | || [B.3] MT_23B    ||
            }                                                                                                        // | || [B.3] MT_23E    ||
            "m6_kjv_tags" | "m6_seam_tags" => out.meta_m6_kjv_tags = split_tablet_pipe_list(&v),                     // | || [B.3] MT_24     ||
            "m7_seal_tags" => out.meta_m7_seal_tags = split_tablet_pipe_list(&v),                                    // | || [B.3] MT_25     ||
            "meta_c_archetypes" => out.meta_c_archetypes = split_tablet_pipe_list(&v),                               // | || [B.3] MT_26     ||
            "meta_c_archetypes_ext" | "meta_c_archetypes_cpp" => {                                                   // | || [B.3] MT_27A    ||
                out.meta_c_archetypes.extend(split_tablet_pipe_list(&v));                                            // | || [B.3] MT_27B    ||
            }                                                                                                        // | || [B.3] MT_27E    ||
            "meta_c_qualifiers" => out.meta_c_qualifiers = split_tablet_pipe_list(&v),                               // | || [B.3] MT_28     ||
            "meta_rust_archetypes" => out.meta_rust_archetypes = split_tablet_pipe_list(&v),                         // | || [B.3] MT_29     ||
            "meta_rust_arch_ext" => out.meta_rust_archetypes.extend(split_tablet_pipe_list(&v)),                     // | || [B.3] MT_30     ||
            "meta_rust_qualifiers" => out.meta_rust_qualifiers = split_tablet_pipe_list(&v),                         // | || [B.3] MT_31     ||
            "meta_rust_qual_ext" => out.meta_rust_qualifiers.extend(split_tablet_pipe_list(&v)),                     // | || [B.3] MT_32     ||
            "meta_go_archetypes" => out.meta_go_archetypes = split_tablet_pipe_list(&v),                             // | || [B.3] MT_33     ||
            "meta_go_arch_ext" => out.meta_go_archetypes.extend(split_tablet_pipe_list(&v)),                         // | || [B.3] MT_34     ||
            "meta_go_qualifiers" => out.meta_go_qualifiers = split_tablet_pipe_list(&v),                             // | || [B.3] MT_35     ||
            "meta_go_qual_ext" => out.meta_go_qualifiers.extend(split_tablet_pipe_list(&v)),                         // | || [B.3] MT_36     ||
            _ => {}                                                                                                  // | || [B.3] MT_OT     ||
        }                                                                                                            // | || [B.3] MT_ME     ||
    }                                                                                                                // | || [B.3] MT_LE     ||
    Ok(())                                                                                                           // | || [B.3] MT_OK     ||
}                                                                                                                    // | || [B.3] FN_MTE    ||
/**
 * Parses `opening_standard.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `opening_standard.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 2 opening conformance fields.
 *
 * # Returns
 * `Ok(())` when all extracted Block 2 keys and continuation rows parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; appends `*_more`, `*_ext`, and `*_tail` continuation rows verbatim.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.3] DOC_OP    ||
pub fn parse_opening_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                          // | || [B.3] FN_OP     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.3] OP_LP     ||
        match k.as_str() {                                                                                           // | || [B.3] OP_M      ||
            "open_tier_failed" => out.open_tier_failed = v,                                                          // | || [B.3] OP_01     ||
            "open_tier_outdated" => out.open_tier_outdated = v,                                                      // | || [B.3] OP_02     ||
            "open_tier_minimal" => out.open_tier_minimal = v,                                                        // | || [B.3] OP_03     ||
            "open_tier_standard" => out.open_tier_standard = v,                                                      // | || [B.3] OP_04     ||
            "open_require_block2" => out.open_require_block2 = parse_bool_field(&v, &k)?,                            // | || [B.3] OP_05     ||
            "open_require_vestibule_140" => {                                                                        // | || [B.3] OP_06A    ||
                out.open_require_vestibule_140 = parse_bool_field(&v, &k)?;                                          // | || [B.3] OP_06B    ||
            }                                                                                                        // | || [B.3] OP_06E    ||
            "open_forbid_orphan_preamble" => {                                                                       // | || [B.3] OP_07A    ||
                out.open_forbid_orphan_preamble = parse_bool_field(&v, &k)?;                                         // | || [B.3] OP_07B    ||
            }                                                                                                        // | || [B.3] OP_07E    ||
            "open_allow_minimal_skeleton" => {                                                                       // | || [B.3] OP_08A    ||
                out.open_allow_minimal_skeleton = parse_bool_field(&v, &k)?;                                         // | || [B.3] OP_08B    ||
            }                                                                                                        // | || [B.3] OP_08E    ||
            "open_require_index_o0" => out.open_require_index_o0 = parse_bool_field(&v, &k)?,                        // | || [B.3] OP_09     ||
            "open_require_flow_gate" => out.open_require_flow_gate = parse_bool_field(&v, &k)?,                      // | || [B.3] OP_10     ||
            "open_require_dual_audience" => {                                                                        // | || [B.3] OP_11A    ||
                out.open_require_dual_audience = parse_bool_field(&v, &k)?;                                          // | || [B.3] OP_11B    ||
            }                                                                                                        // | || [B.3] OP_11E    ||
            "open_require_intake_posture" => {                                                                       // | || [B.3] OP_12A    ||
                out.open_require_intake_posture = parse_bool_field(&v, &k)?;                                         // | || [B.3] OP_12B    ||
            }                                                                                                        // | || [B.3] OP_12E    ||
            "open_require_posture_honesty" => {                                                                      // | || [B.3] OP_13A    ||
                out.open_require_posture_honesty = parse_bool_field(&v, &k)?;                                        // | || [B.3] OP_13B    ||
            }                                                                                                        // | || [B.3] OP_13E    ||
            "open_require_room_doc" => out.open_require_room_doc = parse_bool_field(&v, &k)?,                        // | || [B.3] OP_14     ||
            "open_allow_subrooms" => out.open_allow_subrooms = parse_bool_field(&v, &k)?,                            // | || [B.3] OP_15     ||
            "open_standard_chambers" => out.open_standard_chambers = split_tablet_pipe_list(&v),                     // | || [B.3] OP_16     ||
            "open_vestibule_markers" => out.open_vestibule_markers = split_tablet_pipe_list(&v),                     // | || [B.3] OP_17     ||
            "open_posture_keys" => out.open_posture_keys = split_tablet_pipe_list(&v),                               // | || [B.3] OP_18     ||
            "open_posture_more" | "open_posture_ext" | "open_posture_tail" => {                                      // | || [B.3] OP_19A    ||
                out.open_posture_keys.extend(split_tablet_pipe_list(&v));                                            // | || [B.3] OP_19B    ||
            }                                                                                                        // | || [B.3] OP_19E    ||
            "open_toml_classes" => out.open_toml_classes = split_tablet_pipe_list(&v),                               // | || [B.3] OP_20     ||
            "open_toml_subclasses" => out.open_toml_subclasses = split_tablet_pipe_list(&v),                         // | || [B.3] OP_21     ||
            "open_cargo_subclasses" => out.open_cargo_subclasses = split_tablet_pipe_list(&v),                       // | || [B.3] OP_22     ||
            "open_slate_classes" => out.open_slate_classes = split_tablet_pipe_list(&v),                             // | || [B.3] OP_23     ||
            "open_slate_subclasses" => out.open_slate_subclasses = split_tablet_pipe_list(&v),                       // | || [B.3] OP_24     ||
            "open_cmake_classes" => out.open_cmake_classes = split_tablet_pipe_list(&v),                             // | || [B.3] OP_25     ||
            "open_c_classes" => out.open_c_classes = split_tablet_pipe_list(&v),                                     // | || [B.3] OP_26     ||
            "open_c_classes_ext" | "open_cpp_classes" => {                                                           // | || [B.3] OP_27A    ||
                out.open_c_classes.extend(split_tablet_pipe_list(&v));                                               // | || [B.3] OP_27B    ||
            }                                                                                                        // | || [B.3] OP_27E    ||
            "open_c_subclasses" | "c_subclasses" => out.c_subclasses = split_tablet_pipe_list(&v),                   // | || [B.3] OP_28     ||
            "open_rust_classes" => out.open_rust_classes = split_tablet_pipe_list(&v),                               // | || [B.3] OP_29     ||
            "open_rust_classes_ext" => out.open_rust_classes.extend(split_tablet_pipe_list(&v)),                     // | || [B.3] OP_30     ||
            "open_rust_subclasses" | "rust_subclasses" => {                                                          // | || [B.3] OP_31A    ||
                out.rust_subclasses = split_tablet_pipe_list(&v);                                                    // | || [B.3] OP_31B    ||
            }                                                                                                        // | || [B.3] OP_31E    ||
            "open_go_classes" => out.open_go_classes = split_tablet_pipe_list(&v),                                   // | || [B.3] OP_32     ||
            "open_go_classes_ext" => out.open_go_classes.extend(split_tablet_pipe_list(&v)),                         // | || [B.3] OP_33     ||
            "open_go_subclasses" | "go_subclasses" => {                                                              // | || [B.3] OP_34A    ||
                out.go_subclasses = split_tablet_pipe_list(&v);                                                      // | || [B.3] OP_34B    ||
            }                                                                                                        // | || [B.3] OP_34E    ||
            "open_makefile_classes" => out.open_makefile_classes = split_tablet_pipe_list(&v),                       // | || [B.3] OP_35     ||
            "open_makefile_subclasses" | "makefile_subclasses" => {                                                  // | || [B.3] OP_36A    ||
                out.makefile_subclasses = split_tablet_pipe_list(&v);                                                // | || [B.3] OP_36B    ||
            }                                                                                                        // | || [B.3] OP_36E    ||
            _ => {}                                                                                                  // | || [B.3] OP_OT     ||
        }                                                                                                            // | || [B.3] OP_ME     ||
    }                                                                                                                // | || [B.3] OP_LE     ||
    Ok(())                                                                                                           // | || [B.3] OP_OK     ||
}                                                                                                                    // | || [B.3] FN_OPE    ||
/**
 * Parses `body_standard.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `body_standard.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 3 body conformance fields.
 *
 * # Returns
 * `Ok(())` when all extracted Block 3 keys and continuation rows parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; appends `*_more`, `*_ext`, and `*_tail` continuation rows verbatim.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.3] DOC_BD    ||
pub fn parse_body_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                             // | || [B.3] FN_BD     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.3] BD_LP     ||
        match k.as_str() {                                                                                           // | || [B.3] BD_M      ||
            "body_tier_failed" => out.body_tier_failed = v,                                                          // | || [B.3] BD_01     ||
            "body_tier_outdated" => out.body_tier_outdated = v,                                                      // | || [B.3] BD_02     ||
            "body_tier_minimal" => out.body_tier_minimal = v,                                                        // | || [B.3] BD_03     ||
            "body_tier_standard" => out.body_tier_standard = v,                                                      // | || [B.3] BD_04     ||
            "body_require_block3" => out.body_require_block3 = parse_bool_field(&v, &k)?,                            // | || [B.3] BD_05     ||
            "body_require_frame_140" => out.body_require_frame_140 = parse_bool_field(&v, &k)?,                      // | || [B.3] BD_06     ||
            "body_require_org_chart" => out.body_require_org_chart = parse_bool_field(&v, &k)?,                      // | || [B.3] BD_07     ||
            "body_require_non_empty" => out.body_require_non_empty = parse_bool_field(&v, &k)?,                      // | || [B.3] BD_08     ||
            "body_allow_minimal_skeleton" => {                                                                       // | || [B.3] BD_09A    ||
                out.body_allow_minimal_skeleton = parse_bool_field(&v, &k)?;                                         // | || [B.3] BD_09B    ||
            }                                                                                                        // | || [B.3] BD_09E    ||
            "body_require_flow_gate" => out.body_require_flow_gate = parse_bool_field(&v, &k)?,                      // | || [B.3] BD_10     ||
            "body_require_dual_audience" => {                                                                        // | || [B.3] BD_11A    ||
                out.body_require_dual_audience = parse_bool_field(&v, &k)?;                                          // | || [B.3] BD_11B    ||
            }                                                                                                        // | || [B.3] BD_11E    ||
            "body_require_colocated_doc" => {                                                                        // | || [B.3] BD_12A    ||
                out.body_require_colocated_doc = parse_bool_field(&v, &k)?;                                          // | || [B.3] BD_12B    ||
            }                                                                                                        // | || [B.3] BD_12E    ||
            "body_require_subsections" => out.body_require_subsections = parse_bool_field(&v, &k)?,                  // | || [B.3] BD_13     ||
            "body_require_contract" => out.body_require_contract = parse_bool_field(&v, &k)?,                        // | || [B.3] BD_14     ||
            "body_require_contract_honesty" => {                                                                     // | || [B.3] BD_15A    ||
                out.body_require_contract_honesty = parse_bool_field(&v, &k)?;                                       // | || [B.3] BD_15B    ||
            }                                                                                                        // | || [B.3] BD_15E    ||
            "body_forbid_block_leakage" => {                                                                         // | || [B.3] BD_16A    ||
                out.body_forbid_block_leakage = parse_bool_field(&v, &k)?;                                           // | || [B.3] BD_16B    ||
            }                                                                                                        // | || [B.3] BD_16E    ||
            "body_archetypes" => out.body_archetypes = split_tablet_pipe_list(&v),                                   // | || [B.3] BD_17     ||
            "body_archetypes_ext" | "body_archetypes_tail" => {                                                      // | || [B.3] BD_18A    ||
                out.body_archetypes.extend(split_tablet_pipe_list(&v));                                              // | || [B.3] BD_18B    ||
            }                                                                                                        // | || [B.3] BD_18E    ||
            "body_flow_markers" => out.body_flow_markers = split_tablet_pipe_list(&v),                               // | || [B.3] BD_19     ||
            "body_toml_classes" => out.body_toml_classes = split_tablet_pipe_list(&v),                               // | || [B.3] BD_20     ||
            "body_toml_subclasses" => out.body_toml_subclasses = split_tablet_pipe_list(&v),                         // | || [B.3] BD_21     ||
            "body_cargo_subclasses" => out.body_cargo_subclasses = split_tablet_pipe_list(&v),                       // | || [B.3] BD_22     ||
            "body_slate_classes" => out.body_slate_classes = split_tablet_pipe_list(&v),                             // | || [B.3] BD_23     ||
            "body_slate_subclasses" => out.body_slate_subclasses = split_tablet_pipe_list(&v),                       // | || [B.3] BD_24     ||
            "body_cmake_classes" => out.body_cmake_classes = split_tablet_pipe_list(&v),                             // | || [B.3] BD_25     ||
            "body_c_classes" => out.body_c_classes = split_tablet_pipe_list(&v),                                     // | || [B.3] BD_26     ||
            "body_c_classes_ext" | "body_cpp_classes" => {                                                           // | || [B.3] BD_27A    ||
                out.body_c_classes.extend(split_tablet_pipe_list(&v));                                               // | || [B.3] BD_27B    ||
            }                                                                                                        // | || [B.3] BD_27E    ||
            "body_c_subclasses" | "c_subclasses" => out.c_subclasses = split_tablet_pipe_list(&v),                   // | || [B.3] BD_28     ||
            "body_rust_classes" => out.body_rust_classes = split_tablet_pipe_list(&v),                               // | || [B.3] BD_29     ||
            "body_rust_classes_ext" => out.body_rust_classes.extend(split_tablet_pipe_list(&v)),                     // | || [B.3] BD_30     ||
            "body_rust_subclasses" | "rust_subclasses" => {                                                          // | || [B.3] BD_31A    ||
                out.rust_subclasses = split_tablet_pipe_list(&v);                                                    // | || [B.3] BD_31B    ||
            }                                                                                                        // | || [B.3] BD_31E    ||
            "body_go_classes" => out.body_go_classes = split_tablet_pipe_list(&v),                                   // | || [B.3] BD_32     ||
            "body_go_classes_ext" => out.body_go_classes.extend(split_tablet_pipe_list(&v)),                         // | || [B.3] BD_33     ||
            "body_go_subclasses" | "go_subclasses" => {                                                              // | || [B.3] BD_34A    ||
                out.go_subclasses = split_tablet_pipe_list(&v);                                                      // | || [B.3] BD_34B    ||
            }                                                                                                        // | || [B.3] BD_34E    ||
            "body_makefile_classes" => out.body_makefile_classes = split_tablet_pipe_list(&v),                       // | || [B.3] BD_35     ||
            "body_makefile_subclasses" | "makefile_subclasses" => {                                                  // | || [B.3] BD_36A    ||
                out.makefile_subclasses = split_tablet_pipe_list(&v);                                                // | || [B.3] BD_36B    ||
            }                                                                                                        // | || [B.3] BD_36E    ||
            "body_contract_keys" => out.body_contract_keys = split_tablet_pipe_list(&v),                             // | || [B.3] BD_37     ||
            "body_contract_more" | "body_contract_ext" | "body_contract_tail" => {                                   // | || [B.3] BD_38A    ||
                out.body_contract_keys.extend(split_tablet_pipe_list(&v));                                           // | || [B.3] BD_38B    ||
            }                                                                                                        // | || [B.3] BD_38E    ||
            _ => {}                                                                                                  // | || [B.3] BD_OT     ||
        }                                                                                                            // | || [B.3] BD_ME     ||
    }                                                                                                                // | || [B.3] BD_LE     ||
    Ok(())                                                                                                           // | || [B.3] BD_OK     ||
}                                                                                                                    // | || [B.3] FN_BDE    ||
/**
 * Parses `audit_standard.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `audit_standard.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 4 audit conformance fields.
 *
 * # Returns
 * `Ok(())` when all extracted Block 4 keys and continuation rows parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; appends `*_more`, `*_ext`, `*_tail`, and `*_sys` continuation rows verbatim.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.3] DOC_AU    ||
pub fn parse_audit_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                            // | || [B.3] FN_AU     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.3] AU_LP     ||
        match k.as_str() {                                                                                           // | || [B.3] AU_M      ||
            "audit_tier_failed" => out.audit_tier_failed = v,                                                        // | || [B.3] AU_01     ||
            "audit_tier_outdated" => out.audit_tier_outdated = v,                                                    // | || [B.3] AU_02     ||
            "audit_tier_minimal" => out.audit_tier_minimal = v,                                                      // | || [B.3] AU_03     ||
            "audit_tier_standard" => out.audit_tier_standard = v,                                                    // | || [B.3] AU_04     ||
            "audit_require_block4" => out.audit_require_block4 = parse_bool_field(&v, &k)?,                          // | || [B.3] AU_05     ||
            "audit_require_frame_140" => out.audit_require_frame_140 = parse_bool_field(&v, &k)?,                    // | || [B.3] AU_06     ||
            "audit_require_qa_map" => out.audit_require_qa_map = parse_bool_field(&v, &k)?,                          // | || [B.3] AU_07     ||
            "audit_require_non_empty" => out.audit_require_non_empty = parse_bool_field(&v, &k)?,                    // | || [B.3] AU_08     ||
            "audit_allow_minimal_skeleton" => {                                                                      // | || [B.3] AU_09A    ||
                out.audit_allow_minimal_skeleton = parse_bool_field(&v, &k)?;                                        // | || [B.3] AU_09B    ||
            }                                                                                                        // | || [B.3] AU_09E    ||
            "audit_require_flow_gate" => out.audit_require_flow_gate = parse_bool_field(&v, &k)?,                    // | || [B.3] AU_10     ||
            "audit_require_dual_audience" => {                                                                       // | || [B.3] AU_11A    ||
                out.audit_require_dual_audience = parse_bool_field(&v, &k)?;                                         // | || [B.3] AU_11B    ||
            }                                                                                                        // | || [B.3] AU_11E    ||
            "audit_require_contract" => out.audit_require_contract = parse_bool_field(&v, &k)?,                      // | || [B.3] AU_12     ||
            "audit_require_contract_honesty" => {                                                                    // | || [B.3] AU_13A    ||
                out.audit_require_contract_honesty = parse_bool_field(&v, &k)?;                                      // | || [B.3] AU_13B    ||
            }                                                                                                        // | || [B.3] AU_13E    ||
            "audit_forbid_block_leakage" => {                                                                        // | || [B.3] AU_14A    ||
                out.audit_forbid_block_leakage = parse_bool_field(&v, &k)?;                                          // | || [B.3] AU_14B    ||
            }                                                                                                        // | || [B.3] AU_14E    ||
            "audit_require_non_destructive" => {                                                                     // | || [B.3] AU_15A    ||
                out.audit_require_non_destructive = parse_bool_field(&v, &k)?;                                       // | || [B.3] AU_15B    ||
            }                                                                                                        // | || [B.3] AU_15E    ||
            "audit_room_classes" => out.audit_room_classes = split_tablet_pipe_list(&v),                             // | || [B.3] AU_16     ||
            "audit_flow_markers" => out.audit_flow_markers = split_tablet_pipe_list(&v),                             // | || [B.3] AU_17     ||
            "audit_toml_classes" => out.audit_toml_classes = split_tablet_pipe_list(&v),                             // | || [B.3] AU_18     ||
            "audit_toml_subclasses" => out.audit_toml_subclasses = split_tablet_pipe_list(&v),                       // | || [B.3] AU_19     ||
            "audit_cargo_subclasses" => out.audit_cargo_subclasses = split_tablet_pipe_list(&v),                     // | || [B.3] AU_20     ||
            "audit_slate_classes" => out.audit_slate_classes = split_tablet_pipe_list(&v),                           // | || [B.3] AU_21     ||
            "audit_slate_subclasses" => out.audit_slate_subclasses = split_tablet_pipe_list(&v),                     // | || [B.3] AU_22     ||
            "audit_cmake_classes" => out.audit_cmake_classes = split_tablet_pipe_list(&v),                           // | || [B.3] AU_23     ||
            "audit_c_classes" => out.audit_c_classes = split_tablet_pipe_list(&v),                                   // | || [B.3] AU_24     ||
            "audit_cpp_classes" => out.audit_c_classes.extend(split_tablet_pipe_list(&v)),                           // | || [B.3] AU_25     ||
            "audit_c_subclasses" | "c_subclasses" => out.c_subclasses = split_tablet_pipe_list(&v),                  // | || [B.3] AU_26     ||
            "audit_c_archetypes" => out.audit_c_archetypes = split_tablet_pipe_list(&v),                             // | || [B.3] AU_27     ||
            "audit_c_archetypes_ext" | "audit_cpp_archetypes" => {                                                   // | || [B.3] AU_28A    ||
                out.audit_c_archetypes.extend(split_tablet_pipe_list(&v));                                           // | || [B.3] AU_28B    ||
            }                                                                                                        // | || [B.3] AU_28E    ||
            "audit_rust_classes" => out.audit_rust_classes = split_tablet_pipe_list(&v),                             // | || [B.3] AU_29     ||
            "audit_rust_classes_ext" => out.audit_rust_classes.extend(split_tablet_pipe_list(&v)),                   // | || [B.3] AU_30     ||
            "audit_rust_subclasses" | "rust_subclasses" => {                                                         // | || [B.3] AU_31A    ||
                out.rust_subclasses = split_tablet_pipe_list(&v);                                                    // | || [B.3] AU_31B    ||
            }                                                                                                        // | || [B.3] AU_31E    ||
            "audit_rust_archetypes" => out.audit_rust_archetypes = split_tablet_pipe_list(&v),                       // | || [B.3] AU_32     ||
            "audit_rust_arch_ext" => out.audit_rust_archetypes.extend(split_tablet_pipe_list(&v)),                   // | || [B.3] AU_33     ||
            "audit_go_classes" => out.audit_go_classes = split_tablet_pipe_list(&v),                                 // | || [B.3] AU_34     ||
            "audit_go_classes_ext" => out.audit_go_classes.extend(split_tablet_pipe_list(&v)),                       // | || [B.3] AU_35     ||
            "audit_go_subclasses" | "go_subclasses" => {                                                             // | || [B.3] AU_36A    ||
                out.go_subclasses = split_tablet_pipe_list(&v);                                                      // | || [B.3] AU_36B    ||
            }                                                                                                        // | || [B.3] AU_36E    ||
            "audit_go_archetypes" => out.audit_go_archetypes = split_tablet_pipe_list(&v),                           // | || [B.3] AU_37     ||
            "audit_go_arch_ext" => out.audit_go_archetypes.extend(split_tablet_pipe_list(&v)),                       // | || [B.3] AU_38     ||
            "audit_makefile_classes" => out.audit_makefile_classes = split_tablet_pipe_list(&v),                     // | || [B.3] AU_39     ||
            "audit_makefile_subclasses" | "makefile_subclasses" => {                                                 // | || [B.3] AU_40A    ||
                out.makefile_subclasses = split_tablet_pipe_list(&v);                                                // | || [B.3] AU_40B    ||
            }                                                                                                        // | || [B.3] AU_40E    ||
            "audit_domain_tags" => out.audit_domain_tags = split_tablet_pipe_list(&v),                               // | || [B.3] AU_41     ||
            "audit_domain_more" | "audit_domain_ext" | "audit_domain_tail" => {                                      // | || [B.3] AU_42A    ||
                out.audit_domain_tags.extend(split_tablet_pipe_list(&v));                                            // | || [B.3] AU_42B    ||
            }                                                                                                        // | || [B.3] AU_42E    ||
            "audit_proof_sections" => out.audit_proof_sections = split_tablet_pipe_list(&v),                         // | || [B.3] AU_43     ||
            "audit_signal_states" => out.audit_signal_states = split_tablet_pipe_list(&v),                           // | || [B.3] AU_44     ||
            "audit_contract_keys" => out.audit_contract_keys = split_tablet_pipe_list(&v),                           // | || [B.3] AU_45     ||
            "audit_contract_more"                                                                                    // | || [B.3] AU_46A1   ||
            | "audit_contract_tail"                                                                                  // | || [B.3] AU_46A2   ||
            | "audit_contract_ext"                                                                                   // | || [B.3] AU_46A3   ||
            | "audit_contract_sys" => {                                                                              // | || [B.3] AU_46A4   ||
                out.audit_contract_keys.extend(split_tablet_pipe_list(&v));                                          // | || [B.3] AU_46B    ||
            }                                                                                                        // | || [B.3] AU_46E    ||
            _ => {}                                                                                                  // | || [B.3] AU_OT     ||
        }                                                                                                            // | || [B.3] AU_ME     ||
    }                                                                                                                // | || [B.3] AU_LE     ||
    Ok(())                                                                                                           // | || [B.3] AU_OK     ||
}                                                                                                                    // | || [B.3] FN_AUE    ||
/**
 * Parses `closing_standard.tablet` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `closing_standard.tablet`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 5 closing conformance fields.
 *
 * # Returns
 * `Ok(())` when all extracted Block 5 keys and continuation rows parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0401`) or integer/boolean failures (`0403`).
 *
 * # Panics & Invariants
 * - Never panics; appends `*_more`, `*_code`, `*_ext`, and `*_tail` continuation rows verbatim.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 `.tablet`.
 * - `[E-RULE-0403 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid scalar conversion.
 */                                                                                                                  // | || [B.3] DOC_CL    ||
pub fn parse_closing_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                          // | || [B.3] FN_CL     ||
    for (k, v) in parse_tablet_kv_pairs(raw)? {                                                                      // | || [B.3] CL_LP     ||
        match k.as_str() {                                                                                           // | || [B.3] CL_M      ||
            "closing_tier_failed" => out.closing_tier_failed = v,                                                    // | || [B.3] CL_01     ||
            "closing_tier_outdated" => out.closing_tier_outdated = v,                                                // | || [B.3] CL_02     ||
            "closing_tier_minimal" => out.closing_tier_minimal = v,                                                  // | || [B.3] CL_03     ||
            "closing_tier_standard" => out.closing_tier_standard = v,                                                // | || [B.3] CL_04     ||
            "closing_require_block5" => out.closing_require_block5 = parse_bool_field(&v, &k)?,                      // | || [B.3] CL_05     ||
            "closing_require_frame_140" => {                                                                         // | || [B.3] CL_06A    ||
                out.closing_require_frame_140 = parse_bool_field(&v, &k)?;                                           // | || [B.3] CL_06B    ||
            }                                                                                                        // | || [B.3] CL_06E    ||
            "closing_require_closing_map" => {                                                                       // | || [B.3] CL_07A    ||
                out.closing_require_closing_map = parse_bool_field(&v, &k)?;                                         // | || [B.3] CL_07B    ||
            }                                                                                                        // | || [B.3] CL_07E    ||
            "closing_require_non_empty" => {                                                                         // | || [B.3] CL_08A    ||
                out.closing_require_non_empty = parse_bool_field(&v, &k)?;                                           // | || [B.3] CL_08B    ||
            }                                                                                                        // | || [B.3] CL_08E    ||
            "closing_allow_minimal_skeleton" => {                                                                    // | || [B.3] CL_09A    ||
                out.closing_allow_minimal_skeleton = parse_bool_field(&v, &k)?;                                      // | || [B.3] CL_09B    ||
            }                                                                                                        // | || [B.3] CL_09E    ||
            "closing_require_flow_gate" => {                                                                         // | || [B.3] CL_10A    ||
                out.closing_require_flow_gate = parse_bool_field(&v, &k)?;                                           // | || [B.3] CL_10B    ||
            }                                                                                                        // | || [B.3] CL_10E    ||
            "closing_require_dual_audience" => {                                                                     // | || [B.3] CL_11A    ||
                out.closing_require_dual_audience = parse_bool_field(&v, &k)?;                                       // | || [B.3] CL_11B    ||
            }                                                                                                        // | || [B.3] CL_11E    ||
            "closing_require_contract" => out.closing_require_contract = parse_bool_field(&v, &k)?,                  // | || [B.3] CL_12     ||
            "closing_require_contract_honesty" => {                                                                  // | || [B.3] CL_13A    ||
                out.closing_require_contract_honesty = parse_bool_field(&v, &k)?;                                    // | || [B.3] CL_13B    ||
            }                                                                                                        // | || [B.3] CL_13E    ||
            "closing_forbid_block_leakage" => {                                                                      // | || [B.3] CL_14A    ||
                out.closing_forbid_block_leakage = parse_bool_field(&v, &k)?;                                        // | || [B.3] CL_14B    ||
            }                                                                                                        // | || [B.3] CL_14E    ||
            "closing_require_t4_positions" => {                                                                      // | || [B.3] CL_15A    ||
                out.closing_require_t4_positions = parse_bool_field(&v, &k)?;                                        // | || [B.3] CL_15B    ||
            }                                                                                                        // | || [B.3] CL_15E    ||
            "closing_flow_markers" => out.closing_flow_markers = split_tablet_pipe_list(&v),                         // | || [B.3] CL_16     ||
            "closing_contract_keys" => out.closing_contract_keys = split_tablet_pipe_list(&v),                       // | || [B.3] CL_17     ||
            "closing_contract_more" | "closing_contract_code" | "closing_contract_tail" => {                         // | || [B.3] CL_18A    ||
                out.closing_contract_keys.extend(split_tablet_pipe_list(&v));                                        // | || [B.3] CL_18B    ||
            }                                                                                                        // | || [B.3] CL_18E    ||
            "closing_toml_classes" => out.closing_toml_classes = split_tablet_pipe_list(&v),                         // | || [B.3] CL_19     ||
            "closing_toml_subclasses" => out.closing_toml_subclasses = split_tablet_pipe_list(&v),                   // | || [B.3] CL_20     ||
            "closing_cargo_subclasses" => out.closing_cargo_subclasses = split_tablet_pipe_list(&v),                 // | || [B.3] CL_21     ||
            "closing_slate_classes" => out.closing_slate_classes = split_tablet_pipe_list(&v),                       // | || [B.3] CL_22     ||
            "closing_slate_subclasses" => out.closing_slate_subclasses = split_tablet_pipe_list(&v),                 // | || [B.3] CL_23     ||
            "closing_cmake_classes" => out.closing_cmake_classes = split_tablet_pipe_list(&v),                       // | || [B.3] CL_24     ||
            "closing_c_classes" => out.closing_c_classes = split_tablet_pipe_list(&v),                               // | || [B.3] CL_25     ||
            "closing_cpp_classes" => out.closing_c_classes.extend(split_tablet_pipe_list(&v)),                       // | || [B.3] CL_26     ||
            "closing_c_subclasses" | "c_subclasses" => {                                                             // | || [B.3] CL_27A    ||
                out.c_subclasses = split_tablet_pipe_list(&v);                                                       // | || [B.3] CL_27B    ||
            }                                                                                                        // | || [B.3] CL_27E    ||
            "closing_c_archetypes" => out.closing_c_archetypes = split_tablet_pipe_list(&v),                         // | || [B.3] CL_28     ||
            "closing_c_archetypes_ext" => {                                                                          // | || [B.3] CL_29A    ||
                out.closing_c_archetypes.extend(split_tablet_pipe_list(&v));                                         // | || [B.3] CL_29B    ||
            }                                                                                                        // | || [B.3] CL_29E    ||
            "closing_c_roles" => out.closing_c_roles = split_tablet_pipe_list(&v),                                   // | || [B.3] CL_30     ||
            "closing_c_roles_ext" => out.closing_c_roles.extend(split_tablet_pipe_list(&v)),                         // | || [B.3] CL_31     ||
            "closing_c_lifecycles" => out.closing_c_lifecycles = split_tablet_pipe_list(&v),                         // | || [B.3] CL_32     ||
            "closing_c_lifecycles_ext" => {                                                                          // | || [B.3] CL_33A    ||
                out.closing_c_lifecycles.extend(split_tablet_pipe_list(&v));                                         // | || [B.3] CL_33B    ||
            }                                                                                                        // | || [B.3] CL_33E    ||
            "closing_rust_classes" => out.closing_rust_classes = split_tablet_pipe_list(&v),                         // | || [B.3] CL_34     ||
            "closing_rust_classes_ext" => {                                                                          // | || [B.3] CL_35A    ||
                out.closing_rust_classes.extend(split_tablet_pipe_list(&v));                                         // | || [B.3] CL_35B    ||
            }                                                                                                        // | || [B.3] CL_35E    ||
            "closing_rust_subclasses" | "rust_subclasses" => {                                                       // | || [B.3] CL_36A    ||
                out.rust_subclasses = split_tablet_pipe_list(&v);                                                    // | || [B.3] CL_36B    ||
            }                                                                                                        // | || [B.3] CL_36E    ||
            "closing_rust_archetypes" => out.closing_rust_archetypes = split_tablet_pipe_list(&v),                   // | || [B.3] CL_37     ||
            "closing_rust_arch_ext" => {                                                                             // | || [B.3] CL_38A    ||
                out.closing_rust_archetypes.extend(split_tablet_pipe_list(&v));                                      // | || [B.3] CL_38B    ||
            }                                                                                                        // | || [B.3] CL_38E    ||
            "closing_rust_roles" => out.closing_rust_roles = split_tablet_pipe_list(&v),                             // | || [B.3] CL_39     ||
            "closing_rust_roles_ext" => out.closing_rust_roles.extend(split_tablet_pipe_list(&v)),                   // | || [B.3] CL_40     ||
            "closing_rust_lifecycles" => out.closing_rust_lifecycles = split_tablet_pipe_list(&v),                   // | || [B.3] CL_41     ||
            "closing_go_classes" => out.closing_go_classes = split_tablet_pipe_list(&v),                             // | || [B.3] CL_42     ||
            "closing_go_classes_ext" => out.closing_go_classes.extend(split_tablet_pipe_list(&v)),                   // | || [B.3] CL_43     ||
            "closing_go_subclasses" | "go_subclasses" => {                                                           // | || [B.3] CL_44A    ||
                out.go_subclasses = split_tablet_pipe_list(&v);                                                      // | || [B.3] CL_44B    ||
            }                                                                                                        // | || [B.3] CL_44E    ||
            "closing_go_archetypes" => out.closing_go_archetypes = split_tablet_pipe_list(&v),                       // | || [B.3] CL_45     ||
            "closing_go_arch_ext" => out.closing_go_archetypes.extend(split_tablet_pipe_list(&v)),                   // | || [B.3] CL_46     ||
            "closing_go_roles" => out.closing_go_roles = split_tablet_pipe_list(&v),                                 // | || [B.3] CL_47     ||
            "closing_go_roles_ext" => out.closing_go_roles.extend(split_tablet_pipe_list(&v)),                       // | || [B.3] CL_48     ||
            "closing_go_lifecycles" => out.closing_go_lifecycles = split_tablet_pipe_list(&v),                       // | || [B.3] CL_49     ||
            "closing_makefile_classes" => out.closing_makefile_classes = split_tablet_pipe_list(&v),                 // | || [B.3] CL_50     ||
            "closing_makefile_subclasses" | "makefile_subclasses" => {                                               // | || [B.3] CL_51A    ||
                out.makefile_subclasses = split_tablet_pipe_list(&v);                                                // | || [B.3] CL_51B    ||
            }                                                                                                        // | || [B.3] CL_51E    ||
            _ => {}                                                                                                  // | || [B.3] CL_OT     ||
        }                                                                                                            // | || [B.3] CL_ME     ||
    }                                                                                                                // | || [B.3] CL_LE     ||
    Ok(())                                                                                                           // | || [B.3] CL_OK     ||
}                                                                                                                    // | || [B.3] FN_CLE    ||
/**
 * Evaluates a raw `.tablet` buffer onto `(TabletLoaderStatus, usize, Option<OmniDiagCode>)`.
 *
 * # Arguments
 * - `raw`: Raw input byte slice inspected for UTF-8, pillar alignment, and KV pairs.
 *
 * # Returns
 * Tuple `(status, pair_count, diag_code)` classifying the buffer into quad-state T4 form.
 *
 * # Panics & Invariants
 * - Never panics; checks central double-pipe pillar on every `143`-col and `140`-col vault row.
 * - Returns `Await` with count `0` on valid UTF-8 buffers containing zero `snake_case` KV rows.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 * - `[E-RULE-0402 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed central vault pillar.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_tablet_loader_status(raw: &[u8]) -> (TabletLoaderStatus, usize, Option<OmniDiagCode>) {                  // | || [B.3] FN_EV     ||
    let Ok(text) = std::str::from_utf8(raw) else {                                                                   // | || [B.3] EV_U0     ||
        return (TabletLoaderStatus::Rollback, 0, Some(DIAG_RULE_TABLET_INVALID_UTF8));                               // | || [B.3] EV_U1     ||
    };                                                                                                               // | || [B.3] EV_UE     ||
    for line in text.lines() {                                                                                       // | || [B.3] EV_P0     ||
        if line.starts_with("|| | ")                                                                                 // | || [B.3] EV_P1     ||
            && (line.len() == SOVEREIGN_VAULT_COLS || line.len() == LEGACY_VAULT_COLS)                               // | || [B.3] EV_P2     ||
        {                                                                                                            // | || [B.3] EV_P3     ||
            let p = vault_pillar_idx_for_width(line.len());                                                          // | || [B.3] EV_P4     ||
            let r = vault_room_right_idx_for_width(line.len());                                                      // | || [B.3] EV_P5     ||
            if line.get(p..p + 2) != Some("||") || line.as_bytes().get(r) != Some(&b'|') {                           // | || [B.3] EV_P6     ||
                return (TabletLoaderStatus::Rollback, 0, Some(DIAG_RULE_TABLET_BAD_PILLAR));                         // | || [B.3] EV_P7     ||
            }                                                                                                        // | || [B.3] EV_P8     ||
        }                                                                                                            // | || [B.3] EV_P9     ||
    }                                                                                                                // | || [B.3] EV_PE     ||
    match parse_tablet_kv_pairs(raw) {                                                                               // | || [B.3] EV_M0     ||
        Ok(pairs) if pairs.is_empty() => (TabletLoaderStatus::Await, 0, None),                                       // | || [B.3] EV_M1     ||
        Ok(pairs) => (TabletLoaderStatus::Proceed, pairs.len(), None),                                               // | || [B.3] EV_M2     ||
        Err(_) => (TabletLoaderStatus::Rollback, 0, Some(DIAG_RULE_TABLET_INVALID_UTF8)),                            // | || [B.3] EV_M3     ||
    }                                                                                                              // ==| || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Reads passive `.tablet` rule stones cleanly across every vault column width.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `split_tablet_pipe_list`, `parse_tablet_kv_pairs`, and all 7            : || [B.4] INTERMED  ||
// ||   :   `parse_*_tablet` twin loaders using direct `crate::common::vault` pillar/wall geometry helpers.             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4D (`0x08`) leaf proving geometric `.tablet` extraction   : || [B.4] ENGINE    ||
// ||   :   with structured `E-RULE-0401..0404` Tryte5 diagnostics and zero upward or core-geometry indirection.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [Z:+1] 4x4 FRACTAL QA | AUDIT --> CLOSING | Rung-4D Tablet QA    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Audit Index & Rung-4D Tablet Loader QA Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]---------+ || [A.0] QA MAP    ||
// || | - [A.1]   [VERIFY]   Calipers    : 7 compile-time assertions (Rev 5, `0x08`, downward seals, 20B & 16B PODs).   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Self-Audit  : Non-destructive `tablet_loader_self_audit` checking pipe lists & KV rows.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `tablet_loader_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite covering 100/143 rows, faults & PODs.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `tablet_loader_proof_sheet` (16B POD, 1x eval, `0x08` relay).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & verified `@audit_contract` (`AUDIT --> CLOSING`).         | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Compile-Time Calipers & Downward Seal Locks | Z=0 STATIC ASSERTS ]----------------+ || [A.1] CALIPERS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x08`, `ERROR`/`VAULT`/`SCHEMA`/`TOML_LOADER` seals, 20B & 16B POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI shift or unsealed downward dependency fails compilation before tests execute.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` calipers + `tablet_loader_static_proof`.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Baton & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Layout & Seal Locks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TABLET_LOADER_REV == 5);                                                                       // | || [A.1] SA_REV    ||
const _: () = assert!(TABLET_LOADER_BATON_BIT == 0x08);                                                              // | || [A.1] SA_BTN    ||
const _: () = assert!(ERROR_SEALED == 1 && VAULT_SEALED == 1);                                                       // | || [A.1] SA_R12    ||
const _: () = assert!(SCHEMA_SEALED == 1 && TOML_LOADER_SEALED == 1);                                                // | || [A.1] SA_4AC    ||
const _: () = assert!(SOVEREIGN_VAULT_COLS == 143 && LEGACY_VAULT_COLS == 140);                                      // | || [A.1] SA_VLT    ||
const _: () = assert!(core::mem::size_of::<TabletLoaderFlightCard>() == 20);                                         // | || [A.1] SA_FC20   ||
const _: () = assert!(core::mem::size_of::<TabletLoaderProofSheet>() == 16);                                       // ==| || [A.1] SA_PS16   ||
/**
 * Compile-time proof gate returning `true` when `rules::tablet_loader` calipers hold.
 *
 * # Arguments
 * - None; inspects Rev 5, baton `0x08`, and downward `ERROR`/`VAULT`/`SCHEMA`/`TOML_LOADER`.
 *
 * # Returns
 * `true` iff every compile-time caliper for Rung-4D `rules::tablet_loader` holds.
 *
 * # Panics & Invariants
 * - Pure `const fn`; never panics; matches the 7 Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped if `false`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn tablet_loader_static_proof() -> bool {                                                                  // | || [A.1] FN_SP     ||
    TABLET_LOADER_REV == 5 && TABLET_LOADER_BATON_BIT == 0x08 && ERROR_SEALED == 1                                   // | || [A.1] SP_1      ||
        && VAULT_SEALED == 1 && SCHEMA_SEALED == 1 && TOML_LOADER_SEALED == 1                                      // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Tablet Loader Self-Audit | Z=0 SELF_AUDIT ]---------------------+ || [A.2] SELF_AUD  ||
// || | DOC: WHAT - Verifies `split_tablet_pipe_list` and legacy/Option-A `.tablet` KV extraction in memory.            | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `.tablet` twin loading stays exact before `rules::parity` compares `.toml == .tablet`.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) in-memory probe with zero disk I/O and zero global state mutation.                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Tablet Loader Self-Audit ([MIN/REQ]) ]----------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Pipe-List & KV Extraction Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies pipe-list splitting and KV row extraction for `rules::tablet_loader`.
 *
 * # Arguments
 * - None; runs pure in-memory probes over `split_tablet_pipe_list` and structural `.tablet` row.
 *
 * # Returns
 * `Ok(())` when all Rung-4D `.tablet` loader invariants pass cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-RULE-0404` if static proof, pipe split, or KV drifts.
 *
 * # Panics & Invariants
 * - Never panics; strictly non-destructive with zero filesystem I/O or global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit probe failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn tablet_loader_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    let tab_row = concat!(                                                                                           // | || [A.2] SA_R0     ||
        "| | banner_cols : 80                                                      ",                                // | || [A.2] SA_R1     ||
        "| | rev5 ruler           |\n"                                                                               // | || [A.2] SA_R2     ||
    );                                                                                                               // | || [A.2] SA_RE     ||
    let mut out = RuleSet::builtin_rev5();                                                                           // | || [A.2] SA_OUT    ||
    out.banner_cols = 0;                                                                                             // | || [A.2] SA_Z      ||
    if !tablet_loader_static_proof()                                                                                 // | || [A.2] SA_C0     ||
        || split_tablet_pipe_list("c99 | c11 | c23") != vec!["c99", "c11", "c23"]                                    // | || [A.2] SA_C1     ||
        || parse_structural_rulers_tablet(tab_row.as_bytes(), &mut out).is_err()                                     // | || [A.2] SA_C2     ||
        || out.banner_cols != 80                                                                                     // | || [A.2] SA_C3     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::tablet_loader self-audit failed: pipe or KV drifted (E-RULE-0404)");                      // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `tablet_loader_triad_gate` over `Option<&[u8]>` and pins 4-Signal Quad + O(1) `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when loader self-audit breaks before releasing baton `0x08`.                  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `tablet_loader_self_audit()` then evaluates raw bytes or returns `Proceed` on `None`.         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Tablet Loader Signal Triad Gate & DAR Map ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::tablet_loader` Signal Triad gate over an optional raw `.tablet` slice.
 *
 * # Arguments
 * - `raw`: Optional raw `.tablet` byte slice evaluated after `tablet_loader_self_audit` clears.
 *
 * # Returns
 * Quad-state [`TabletLoaderStatus`] (`Halt`, `Rollback`, `Await`, or `Proceed`).
 *
 * # Panics & Invariants
 * - Never panics; fails closed to `Halt` when `tablet_loader_self_audit` fails.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401..0402 | Tryte5 244..251]`: UTF-8 or pillar fault yields `Rollback`.
 * - `[E-RULE-0404 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit failure yields `Halt`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn tablet_loader_triad_gate(raw: Option<&[u8]>) -> TabletLoaderStatus {                                          // | || [A.3] FN_TG     ||
    if tablet_loader_self_audit().is_err() {                                                                         // | || [A.3] TG_SA     ||
        return TabletLoaderStatus::Halt;                                                                             // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_SAE    ||
    match raw {                                                                                                      // | || [A.3] TG_M      ||
        Some(bytes) => eval_tablet_loader_status(bytes).0,                                                           // | || [A.3] TG_SOME   ||
        None => TabletLoaderStatus::Proceed,                                                                         // | || [A.3] TG_NONE   ||
    }                                                                                                              // ==| || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4D Tablet Loader Signal Semantics              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=20B_16B_seals@R20 | A.2=tablet_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Tablet Loader Unit Suite | Z=0 UNIT_TESTS ]-------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests covering 100/143-col KV rows, UTF-8/pillar faults, extensions & Proof Sheet.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `E-RULE-0401..0404` and `common::vault` pillar math stay exact across refactors.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; pure in-memory bytes with zero disk I/O.                    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Tablet Loader Unit Tests ([STD]) ]--------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always Pass (`B.1`/`B.2`): verifies `143`-col Option A `.tablet` KV extraction.
     *
     * # Arguments
     * - None; constructs a canonical `143`-col Block 3 row and parses it into a [`RuleSet`].
     *
     * # Returns
     * `()` when Option A row length and extracted `md_max_line_cols` equal `143` and `100`.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if `143`-col vault pillar extraction regresses.
     *
     * # Diagnostic & DAR Codes
     * - Verifies clean `+1:PROCEED` extraction (`0` faults across `[E-RULE-0401..0404]`).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_tablet_loader_sec1_always_pass_legacy_and_option_a_rows() {                                              // | || [A.4] SEC1_PASS ||
        let row_143 = format!(                                                                                       // | || [A.4] T1_F0     ||
            "BLOCK 3:\n|| | {:<115}| || [B.3] ROW       ||\n",                                                       // | || [A.4] T1_F1     ||
            "md_max_line_cols : 100"                                                                                 // | || [A.4] T1_F2     ||
        );                                                                                                           // | || [A.4] T1_FE     ||
        assert_eq!(row_143.lines().nth(1).unwrap().len(), SOVEREIGN_VAULT_COLS);                                     // | || [A.4] T1_LEN    ||
        let mut r = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_R0     ||
        r.md_max_line_cols = 0;                                                                                      // | || [A.4] T1_R1     ||
        assert!(parse_language_policies_tablet(row_143.as_bytes(), &mut r).is_ok());                                 // | || [A.4] T1_OK     ||
        assert_eq!(r.md_max_line_cols, 100);                                                                         // | || [A.4] T1_MD     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail (`B.1`..`B.3`): verifies rejection of bad UTF-8, pillars, and scalars.
     *
     * # Arguments
     * - None; probes invalid UTF-8, fractured `143`-col vault pillar, and bad integer value.
     *
     * # Returns
     * `()` when every fault path yields `Rollback` with exact DAR code or `Err`.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if malformed `.tablet` input bypasses validation.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-RULE-0401..0403 | Tryte5 244..251]` fault localization directly.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_tablet_loader_sec2_never_fail_rejects_utf8_and_bad_pillar() {                                            // | || [A.4] SEC2_FAIL ||
        let (st_u, _, code_u) = eval_tablet_loader_status(&[0xFF, 0xFE]);                                            // | || [A.4] T2_U1     ||
        assert_eq!(st_u, TabletLoaderStatus::Rollback);                                                              // | || [A.4] T2_U2     ||
        assert_eq!(code_u, Some(DIAG_RULE_TABLET_INVALID_UTF8));                                                     // | || [A.4] T2_U3     ||
        let bad_pillar = format!("|| | {:<138}\n", "banner_cols : 80");                                              // | || [A.4] T2_P0     ||
        assert_eq!(bad_pillar.trim_end_matches('\n').len(), SOVEREIGN_VAULT_COLS);                                   // | || [A.4] T2_PL     ||
        let (st_p, _, code_p) = eval_tablet_loader_status(bad_pillar.as_bytes());                                    // | || [A.4] T2_P1     ||
        assert_eq!(st_p, TabletLoaderStatus::Rollback);                                                              // | || [A.4] T2_P2     ||
        assert_eq!(code_p, Some(DIAG_RULE_TABLET_BAD_PILLAR));                                                       // | || [A.4] T2_P3     ||
        let bad_num = concat!(                                                                                       // | || [A.4] T2_N0A    ||
            "| | banner_cols : nope                                                   ",                             // | || [A.4] T2_N0B    ||
            "| | [X] |\n"                                                                                            // | || [A.4] T2_N0C    ||
        );                                                                                                           // | || [A.4] T2_N0     ||
        let mut r = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_N1     ||
        assert!(parse_structural_rulers_tablet(bad_num.as_bytes(), &mut r).is_err());                                // | || [A.4] T2_N2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants (`B.1`/`B.3`): verifies pipe-list trimming and zero-KV `Await` rest.
     *
     * # Arguments
     * - None; checks `split_tablet_pipe_list` empty filtering and `BLOCK 1:` header-only buffer.
     *
     * # Returns
     * `()` when empty segments drop cleanly and zero-KV valid UTF-8 returns `Await`.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if pipe-list or empty-buffer invariants regress.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0:AWAIT` rest state (`[I-RULE-0400]`) with zero spurious errors.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_tablet_loader_sec3_invariants_pipe_split_and_empty_await() {                                             // | || [A.4] SEC3_INV  ||
        assert_eq!(split_tablet_pipe_list(" a | | b | c "), vec!["a", "b", "c"]);                                    // | || [A.4] T3_SPL    ||
        assert!(split_tablet_pipe_list(" | | ").is_empty());                                                         // | || [A.4] T3_EMP    ||
        assert_eq!(eval_tablet_loader_status(b"BLOCK 1:\n").0, TabletLoaderStatus::Await);                           // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence (`A.5`/`C.1`..`C.4`): verifies 16B Proof Sheet, 20B card, and commit gate.
     *
     * # Arguments
     * - None; exercises `tablet_loader_proof_sheet`, flight card, projectors, and pipe commit.
     *
     * # Returns
     * `()` when baton `0x08` and `"CLEAR:PROCEED"` emerge end to end across Blocks 4 and 5.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if Proof Sheet, rail label, or commit gate invariants break.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0` escalations (`[T-RULE-0400]`) and full baton relay (`0x08`).
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_tablet_loader_sec4_emergence_proof_sheet_and_commit_gate() {                                             // | || [A.4] SEC4_EMER ||
        let row = concat!(                                                                                           // | || [A.4] T4_R0     ||
            "| | banner_cols : 80                                                      ",                            // | || [A.4] T4_R1     ||
            "| | [X] |\n"                                                                                            // | || [A.4] T4_R2     ||
        );                                                                                                           // | || [A.4] T4_ROW    ||
        let card = tablet_loader_flight_card(Some(row.as_bytes()));                                                  // | || [A.4] T4_CARD   ||
        let ps = tablet_loader_proof_sheet(Some(row.as_bytes()));                                                    // | || [A.4] T4_PS     ||
        assert!(tablet_loader_self_audit().is_ok());                                                                 // | || [A.4] T4_SA     ||
        assert!(is_tablet_loader_ready() && tablet_loader_status() == "READY");                                      // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_VAL    ||
        assert_eq!(ps.earned_baton >> 16, TABLET_LOADER_BATON_BIT);                                                  // | || [A.4] T4_BTN    ||
        assert_eq!(project_tablet_loader_rail_label(&card), "CLEAR:PROCEED");                                        // | || [A.4] T4_RAIL   ||
        assert!(can_commit_tablet_loader_card(&card));                                                               // | || [A.4] T4_CAN    ||
        let exp = Ok(vec!["c11".to_string(), "c23".to_string()]);                                                    // | || [A.4] T4_EXP    ||
        assert_eq!(commit_tablet_pipe_list("c11 | c23"), exp);                                                       // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tablet Loader Proof Sheet Synthesizer (1x Evaluation) | Z=0 PROOF SYNTHESIS ]-------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TabletLoaderProofSheet` once (`1x`), interlocking on downward sealed rungs.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases `TABLET_LOADER_BATON_BIT = 0x08` upward to `src/rules/mod.rs` strictly on sound probes.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 in one pass; withholds `earned_baton == 0` with `401..=404` on any fault.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Tablet Loader Proof Sheet Synthesizer ([STD]) ]-------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `tablet_loader_proof_sheet` & 0x08 Relay ] - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 4 proof sections once (`1x`) and synthesizes [`TabletLoaderProofSheet`].
 *
 * # Arguments
 * - `raw`: Optional raw `.tablet` byte slice probed in Sec 3 (`None` runs nominal baseline).
 *
 * # Returns
 * 16-byte [`TabletLoaderProofSheet`] carrying `TABLET_LOADER_BATON_BIT` (`0x08`) when sound.
 *
 * # Panics & Invariants
 * - Never panics; withholds `earned_baton = 0` and stamps `escalation_code` (`401..=404`) on err.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0401..0404 | Tryte5 243..251]`: encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tablet_loader_proof_sheet(raw: Option<&[u8]>) -> TabletLoaderProofSheet {                                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if tablet_loader_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let sec2: i8 = if tablet_loader_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let (s3_stat, _, diag) = match raw {                                                                             // | || [A.5] PS_S3A    ||
        Some(bytes) if sec1 > 0 && sec2 > 0 => eval_tablet_loader_status(bytes),                                     // | || [A.5] PS_S3B    ||
        None if sec1 > 0 && sec2 > 0 => (TabletLoaderStatus::Proceed, 0, None),                                      // | || [A.5] PS_S3C    ||
        _ => (TabletLoaderStatus::Halt, 0, Some(DIAG_RULE_TABLET_SELF_AUDIT)),                                       // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec3: i8 = s3_stat as i8;                                                                                    // | || [A.5] PS_S3V    ||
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
    let escalation_code: u16 = if validity > 0 && t4 >= 0 {                                                          // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if let Some(code) = diag {                                                                                // | || [A.5] PS_E2     ||
        code.subcode                                                                                                 // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        DIAG_RULE_TABLET_SELF_AUDIT.subcode                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (TABLET_LOADER_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                              // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    TabletLoaderProofSheet {                                                                                         // | || [A.5] PS_LIT    ||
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
        reserved: 0,                                                                                                 // | || [A.5] PS_LP0    ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `.tablet` rule stones decode accurately across legacy and Option A layouts.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, `tablet_loader_self_audit`, Signal Triad,         : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section inline tests, and `tablet_loader_proof_sheet` covering UTF-8 and pillar fractures.       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4D (`0x08`) DAR bench interlocking directly on `VAULT_SEALED`,     : || [A.6] ENGINE    ||
// ||   :   `SCHEMA_SEALED`, and `TOML_LOADER_SEALED`, releasing `0x08` strictly when `validity > 0 && t4 >= 0`.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=rules | subsystems=3                    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 OUTPUT PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Loader Card   : Sandwich `tablet_loader_flight_card`, readiness & status probes.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Projectors    : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `TABLET_LOADER_MODULE_ID`, `TABLET_LOADER_SEALED` & A.5 Proof ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_tablet_loader_card`, `commit_tablet_pipe_list` & gate.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Tablet Loader Flight Card & Readiness Probes | Z=0 EXEC ]----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `tablet_loader_proof_sheet` once (`1x`), populates 20B `TabletLoaderFlightCard` & readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one O(1) readiness handshake for `rules::parity` and `src/rules/mod.rs`.                    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates cleanly to Block 4 probes without duplicating parsing work.                               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Tablet Loader Flight Card & Readiness Port ([MIN/REQ]) ]------------------------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: 20B Flight Card Synthesis & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`TabletLoaderFlightCard`] by running [`tablet_loader_proof_sheet`].
 *
 * # Arguments
 * - `raw`: Optional `.tablet` byte slice evaluated once to count decoded KV pairs and byte length.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`TabletLoaderFlightCard`] holding Rev 5, `TABLET_LOADER_BATON_BIT`
 * (`0x08`) when earned, pair/byte telemetry, rails, and projected Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`tablet_loader_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: Clean `.tablet` decode with `>= 1` pairs (`0x08`).
 * - `[I-RULE-0400 | Tryte5 Await (245)]`: Valid zero-pair `.tablet` buffer or `None` (`0x08`).
 * - `[E-RULE-0401 | Tryte5 TrapParityCrc (251)]`: Non-UTF-8 byte sequence (`subcode = 401`).
 * - `[E-RULE-0402 | Tryte5 TrapBounds (249)]`: Vault pillar fracture (`subcode = 402`).
 * - `[E-RULE-0403 | Tryte5 Rollback (244)]`: Malformed scalar or integer (`subcode = 403`).
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: Rev pin or self-audit trip (`subcode = 404`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn tablet_loader_flight_card(raw: Option<&[u8]>) -> TabletLoaderFlightCard {                                     // | || [C.1] FN_FC     ||
    let ps = tablet_loader_proof_sheet(raw);                                                                         // | || [C.1] FC_PS     ||
    let (pairs, blen) = match raw {                                                                                  // | || [C.1] FC_M0     ||
        Some(b) => (eval_tablet_loader_status(b).1 as u32, b.len() as u32),                                          // | || [C.1] FC_M1     ||
        None => (0, 0),                                                                                              // | || [C.1] FC_M2     ||
    };                                                                                                               // | || [C.1] FC_ME     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        0 if ps.t4_verdict == 1 => Tryte5Trunk::Proceed as u8,                                                       // | || [C.1] FC_T1     ||
        0 => Tryte5Trunk::Await as u8,                                                                               // | || [C.1] FC_T2     ||
        401 => Tryte5Trunk::TrapParityCrc as u8,                                                                     // | || [C.1] FC_T3     ||
        402 => Tryte5Trunk::TrapBounds as u8,                                                                        // | || [C.1] FC_T4     ||
        403 => Tryte5Trunk::Rollback as u8,                                                                          // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Halt as u8,                                                                                // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    TabletLoaderFlightCard {                                                                                         // | || [C.1] FC_LIT    ||
        interface_rev: TABLET_LOADER_REV,                                                                            // | || [C.1] FC_REV    ||
        baton_bit: if ps.earned_baton != 0 { TABLET_LOADER_BATON_BIT } else { 0 },                                   // | || [C.1] FC_BTN    ||
        pair_count: pairs,                                                                                           // | || [C.1] FC_PRS    ||
        byte_len: blen,                                                                                              // | || [C.1] FC_BLEN   ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether `rules::tablet_loader` passes [`tablet_loader_self_audit`] cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`tablet_loader_self_audit`] returns `Ok(())`; `false` on any self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive in-memory probe with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `true` when Rung-4D tablet loader self-audit clears.
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: `false` when self-audit detects pillar or parser drift.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tablet_loader_ready() -> bool {                                                                            // | || [C.1] FN_RDY    ||
    tablet_loader_self_audit().is_ok()                                                                               // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4D tablet loader diagnostics.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_tablet_loader_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4D tablet loader is operational.
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when self-audit fails closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn tablet_loader_status() -> &'static str {                                                                      // | || [C.1] FN_STS    ||
    if is_tablet_loader_ready() { "READY" } else { "UNAVAILABLE" }                                                   // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Tablet Loader Projectors | Z=0 PROJECT ]----------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TabletLoaderFlightCard` onto 4 exits, Double-Rail, Tryte5 & `E-RULE-040*` tag.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping localizes exact UTF-8, pillar, or scalar faults before committing `0x08`.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, Tryte5 & `E-RULE-040*` tags.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exits & Projection Functions ([MIN/REQ]) ]--------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail Label, Tryte5 & DiagTag ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( `.tablet` rows decoded cleanly with valid pillars -> `T-RULE-0400` )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Valid `.tablet` buffer with zero KV pairs -> `I-RULE-0400` )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( UTF-8, pillar fracture, or scalar fault -> `E-RULE-0401..0403` -> Closing <-- Audit)| || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Rev pin or self-audit trip -> `E-RULE-0404`, fail-closed halt )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`TabletLoaderFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TabletLoaderFlightCard`] synthesized by Block 5 `[C.1]`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Checks fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when macro and micro rails clear.
 * - `[I-RULE-0400 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` on valid zero-pair `.tablet` buffers.
 * - `[E-RULE-0401..0403 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on UTF-8/pillar/scalar fault.
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: `"TRIP:HALT"` when macro rail or micro rail trips closed.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_tablet_loader_rail_label(card: &TabletLoaderFlightCard) -> &'static str {                       // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TabletLoaderStatus::Halt as i8) {                                    // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (TabletLoaderStatus::Rollback as i8) {                                                // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (TabletLoaderStatus::Await as i8) {                                                   // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`TabletLoaderFlightCard`] onto its Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TabletLoaderFlightCard`] produced by Rung-4D closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk` (`243..=255`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `246` on clean `.tablet` twin decode.
 * - `[I-RULE-0400 | Tryte5 Await (245)]`: `245` on valid zero-pair input.
 * - `[E-RULE-0401..0404 | Tryte5 243..=251]`: Fault trunk matching UTF-8, pillar, scalar, or halt.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_tablet_loader_tryte5(card: &TabletLoaderFlightCard) -> u8 {                                     // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`TabletLoaderFlightCard`] onto its canonical Rung-4D diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TabletLoaderFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0404"`, `"E-RULE-0401"`, `"E-RULE-0402"`, `"E-RULE-0403"`,
 * `"I-RULE-0400"`, or `"T-RULE-0400"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0404`) before fault trunks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: Returned when macro rail `<= 0` or micro rail `<= Halt`.
 * - `[E-RULE-0401 | Tryte5 TrapParityCrc (251)]`: Returned for invalid UTF-8 input.
 * - `[E-RULE-0402 | Tryte5 TrapBounds (249)]`: Returned for fractured vault pillars.
 * - `[E-RULE-0403 | Tryte5 Rollback (244)]`: Returned for malformed scalar or integer values.
 * - `[I-RULE-0400 | Tryte5 Await (245)]`: Returned when `micro_si == Await`.
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: Returned when all Rung-4D tablet gates clear.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_tablet_loader_diag_tag(card: &TabletLoaderFlightCard) -> &'static str {                         // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TabletLoaderStatus::Halt as i8) {                                    // | || [C.2] PDT_H0    ||
        "E-RULE-0404"                                                                                                // | || [C.2] PDT_H1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_U0    ||
        "E-RULE-0401"                                                                                                // | || [C.2] PDT_U1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapBounds as u8) {                                                 // | || [C.2] PDT_P0    ||
        "E-RULE-0402"                                                                                                // | || [C.2] PDT_P1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::Rollback as u8) {                                                   // | || [C.2] PDT_S0    ||
        "E-RULE-0403"                                                                                                // | || [C.2] PDT_S1    ||
    } else if card.micro_si == (TabletLoaderStatus::Await as i8) {                                                   // | || [C.2] PDT_W0    ||
        "I-RULE-0400"                                                                                                // | || [C.2] PDT_W1    ||
    } else {                                                                                                         // | || [C.2] PDT_OK0   ||
        "T-RULE-0400"                                                                                              // ==| || [C.2] PDT_OK1   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Identity Seal & Earned Joint Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks `TABLET_LOADER_MODULE_ID` and compile-time `TABLET_LOADER_SEALED` (`1`) for `rules/mod`.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `rules::parity` and `rules/mod.rs` verify Rung 4D in O(1) without redundant re-climbs.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public const module ID and seal flag bound directly to Block 4 `A.5` Proof Sheet discipline.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & O(1) Seal Flag ([STD]) ]--------------------------------------------------------- | || [C.3.1] RECORD  ||
// || | - - [ Group C.3.1.a: Identity Seal, Earned Flag & Proof Sheet Anchor ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `rules::tablet_loader`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.tablet_loader"` matching Block 1 `@id`.
 * Never empty; bound at compile time to Block 5 `[C.3]` identity sealing.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4D tablet logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const TABLET_LOADER_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.tablet_loader";               // ==| || [C.3] SEAL_ID   ||
/**
 * O(1) earned joint seal flag certifying Rung-4D `rules::tablet_loader` closure (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` consumed downward by `rules::parity` and `rules/mod.rs` to verify
 * Rung-4D closure in O(1) without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `1` certifies Rung-4D `0x08` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TABLET_LOADER_SEALED: u32 = 1;                                                                           // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 `tablet_loader_proof_sheet` (16B POD; earned_baton >> 16 == 0x08)                 | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Tablet Loader Commit Gate & Closing Contract | Z=0 COMMIT ]----------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces `can_commit_tablet_loader_card` and `commit_tablet_pipe_list` on non-faulted cards.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees empty pipe inputs or broken loader cards never commit silently.                          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Validates card revision, `0x08` baton, and T4 polarity before returning split list values.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Atomic Tablet Loader Commit Predicates & Contract ([STD]) ]---------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Non-Faulted Pipe-List Commit & Closing Contract ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Verifies whether `card` satisfies the Rung-4D Commit Law before releasing `0x08`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TabletLoaderFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when `interface_rev == TABLET_LOADER_REV`, `baton_bit == 0x08`, `macro_cpi > 0`,
 * and `micro_si >= 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses both `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `true` on `+1:PROCEED` (`micro_si == 1`).
 * - `[I-RULE-0400 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` (`micro_si == 0`).
 * - `[E-RULE-0401..0404 | Tryte5 243..=251]`: `false` on any rollback or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_tablet_loader_card(card: &TabletLoaderFlightCard) -> bool {                                  // | || [C.4] FN_CAN    ||
    card.interface_rev == TABLET_LOADER_REV                                                                          // | || [C.4] CAN_1     ||
        && card.baton_bit == TABLET_LOADER_BATON_BIT                                                                 // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CAN_4     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Splits a non-empty `.tablet` pipe-delimited list strictly when the Rung-4D commit gate clears.
 *
 * # Arguments
 * - `raw`: Raw `.tablet` value string containing pipe-separated list items.
 *
 * # Returns
 * `Ok(Vec<String>)` holding the trimmed non-empty list items when the Rung-4D commit gate clears
 * and at least one item is present.
 *
 * # Errors
 * - Returns `Err("E-RULE-0404")` (or projected fault tag) if `can_commit_tablet_loader_card` trips.
 * - Returns `Err("E-RULE-0403")` when `raw` splits into zero non-empty items.
 *
 * # Panics & Invariants
 * Never panics. Checks the Rung-4D Commit Law gate prior to calling [`split_tablet_pipe_list`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0400 | Tryte5 Proceed (246)]`: `Ok(items)` emitted when commit gate and split clear.
 * - `[E-RULE-0403 | Tryte5 Rollback (244)]`: Empty pipe list rejected cleanly.
 * - `[E-RULE-0404 | Tryte5 Halt (243)]`: Self-audit trip blocks pipe splitting fail-closed.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_tablet_pipe_list(raw: &str) -> Result<Vec<String>, &'static str> {                                     // | || [C.4] FN_CMT    ||
    let card = tablet_loader_flight_card(None);                                                                      // | || [C.4] CMT_C     ||
    if !can_commit_tablet_loader_card(&card) {                                                                       // | || [C.4] CMT_IF    ||
        return Err(project_tablet_loader_diag_tag(&card));                                                           // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_IFE   ||
    let items = split_tablet_pipe_list(raw);                                                                         // | || [C.4] CMT_SPL   ||
    if items.is_empty() { Err("E-RULE-0403") } else { Ok(items) }                                                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the passive `.tablet` twin parser cleanly so every rule pair proves 1:1 parity. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Ties `common::vault` pillar math, all 7 `parse_*_tablet` loaders, Proof Sheet,   : || [C.5] INTERMED  ||
// ||   :   and `commit_tablet_pipe_list` behind `TABLET_LOADER_SEALED == 1` (`0x08`) for `src/rules/mod.rs`.           : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4D (`0x08`) closure interlocking on `VAULT`, `SCHEMA` &            : || [C.5] ENGINE    ||
// ||   :   `TOML_LOADER`, feeding independent `.tablet` witnesses cleanly into `rules::parity` (`0x20`).               : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 7 `.tablet` twin parsers & vault pillar extractors verified (`0x08`).  : || [C.5] WIT_P     ||
// ||   : - witness_await    (0:AWAIT)     : Valid `.tablet` text with zero KV pairs held calmly (`I-RULE-0400`).       : || [C.5] WIT_A     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit localizes drift (`E-RULE-0401..0403`).      : || [C.5] WIT_R     ||
// ||   : - witness_halt     (NULL:HALT)   : Revision pin or self-audit failure locks leaf closed (`E-RULE-0404`).      : || [C.5] WIT_H     ||
// ||   : @scripture_third_key John 15:15 (open:WEB) [C109.235[+++-0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "No longer do I call you servants, for the servant doesn't know what his lord does. But I have called you   : || [C.5] 3RD_TXT   ||
// ||   :    friends, for everything that I heard from my Father, I have made known to you."                            : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
