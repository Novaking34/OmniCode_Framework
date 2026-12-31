// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4C TOML Rule Loader Leaf   | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/toml_loader.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.toml_loader                                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4C - Zero-Dep TOML Statement Parser & Seven Rule Contract Loaders                   | || [M.2] LAYER     ||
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
// || | @role          Parse Zero-Dep Rule TOML Tables Into RuleSet Cleanly Across All 7 Rule Contracts                 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4C TOML Loader Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass quote-aware TOML scan over rule contract bytes                                  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 entry | IDEAL=7 rule files | MAX=100 Active Cols                          | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error, common::lex, schema | peers: tablet_loader, track_policy    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external TOML crates; quote-safe `#` stripping delegates to `crate::common::lex`.        | || [M.6] INVAR 2   ||
// || |                3. Every parse failure maps to `E-RULE-0301..0304` Tryte5 codes and withholds `0` baton.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 17:37                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the statutes, and the ordinances, and the law, and the commandment, which he wrote for you, ye shall   : || [Z:-1] KJV_TXT  ||
// ||   :    observe to do for evermore; and ye shall not fear other gods."                                             : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Romans 2:20                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "a corrector of the foolish, a teacher of babies, having in the law the form of knowledge and of the        : || [Z:-1] WEB_TXT  ||
// ||   :    truth."                                                                                                    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C41.57[-+-0-]] (2 Kings 17:37) | [C115.45[-0+--]] (Romans 2:20) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Written statutes parsed with quote-safe precision deliver exact truth without external crates  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4cad1e132ab156335b0692a7:ca0d7c1cbb1aec3f7587337cdc519699138310efa3944fff      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads human-editable `.toml` rule sheets directly into `omnicheck` without pulling   : || [M.8] HUMAN     ||
// ||   :     in any third-party parser crate, preserving `#` inside quoted rule tokens cleanly.                        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides quote-aware `parse_toml_entries`, radix-aware `parse_usize_field`,    : || [M.8] INTERMED  ||
// ||   :     inline-table splitting, and all 7 `parse_*_toml` contract loaders shared with `tablet_loader`/`policy`.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4C (`0x04`) leaf interlocking on `SCHEMA_SEALED` and    : || [M.8] ENGINE    ||
// ||   :     `COMMON_SEALED`, emitting `20B` Flight Cards, `16B` Proof Sheets & `E-RULE-0301..0304` Tryte5 codes.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TOML Rule Loader Ontology         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4C TOML Loader Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4C TOML statement & 7-rule contract loader ontology (`O.1..O.6`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0301..0304` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `error`, `common`, and `super::schema`.                    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Loader Pins & Codes  : Rev 5, baton `0x04` & `DIAG_RULE_TOML_*` (`E-RULE-0301..0304`).     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     TOML AST & Proof PODs: `TomlVal`, `TomlEntry`, Status, 20B Card & 16B ProofSheet PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4C Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents quote-safe TOML statement scanning, 7 rule contract parsers, and `E-RULE-0301..0304`.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps zero-dependency TOML rule parsing isolated from `.tablet` twin parsing and Track policy code. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4C Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4C` (`0x04`) zero-dependency TOML rule loader leaf for `omnicheck::rules`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Reads human-editable `.toml` rule files directly into `omnicheck` without any external parser
 * crate, supporting multiline string arrays, inline tables, and TOML 1.0 integer radices.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4C` (`0x04`) above `error` (`0x0002`), `common` (`0x0004`), and `rules::schema`
 * (`0x01`), exporting quote-safe scalar/list helpers reused by `tablet_loader` and `track_policy`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0301 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid UTF-8 bytes in TOML.
 * - `[E-RULE-0302 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Unclosed or malformed array.
 * - `[E-RULE-0303 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: Invalid int/bool/type mismatch.
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Unknown key or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `super::schema`, `crate::common`, and `crate::error` bindings.                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG with zero upward or sibling parser dependencies.                      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Bindings ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Schema, Common Lexer & Error Diagnostic Imports ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::schema::{RuleSet, SCHEMA_SEALED};                                                                         // | || [O.2] USE_SCH   ||
use crate::common::{COMMON_SEALED, strip_unquoted_hash};                                                             // | || [O.2] USE_CMN   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Loader Revision, Baton Bit & Diagnostic Code Pins | Z=0 PINS ]-------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x04` & `DIAG_RULE_TOML_*` (`E-RULE-0301..0304`).                               | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps every TOML rule parsing failure to an auditable Tryte5 sentinel trunk cleanly.                 | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside `ERROR_SEALED`, `COMMON_SEALED`, `SCHEMA_SEALED`.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit & Diagnostic Code Constants ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x04 & E-RULE-0301..0304 Presets ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * TOML rule loader revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and runtime in commit gates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: revision mismatch halts Rung 4C.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TOML_LOADER_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit for Rung-4C `rules::toml_loader` (`0x04`).
 *
 * # Value & Invariants
 * - Fixed at `0x04` (`u32`), bitwise-disjoint from sibling Rung-4 leaves (`0x01..0x20`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on preflight fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TOML_LOADER_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BATON=04  ||
/**
 * Re-exports the 4 canonical Rung-4C `rules::toml_loader` diagnostic codes from `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_RULE_TOML_INVALID_UTF8`: `[E-RULE-0301 | Tryte5 251/0xFB TrapParityCrc]`
 * - `DIAG_RULE_TOML_MALFORMED_ARRAY`: `[E-RULE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_RULE_TOML_BAD_SCALAR`: `[E-RULE-0303 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`
 * - `DIAG_RULE_TOML_UNKNOWN_KEY`: `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub use crate::error::{                                                                                              // | || [O.3] D1_DEF    ||
    DIAG_RULE_TOML_BAD_SCALAR, DIAG_RULE_TOML_INVALID_UTF8, DIAG_RULE_TOML_MALFORMED_ARRAY,                          // | || [O.3] D2_DEF    ||
    DIAG_RULE_TOML_UNKNOWN_KEY,                                                                                      // | || [O.3] D3_DEF    ||
};                                                                                                                 // ==| || [PIN] E_0304    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Decoded TOML AST, Quad-State Status & 20B/16B Proof PODs | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TomlVal`, `TomlEntry`, `TomlLoaderStatus`, 20B Flight Card & 16B Proof Sheet PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Shares minimal zero-dep TOML records cleanly with `track_policy` while proving loader soundness.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `TomlVal`/`TomlEntry` are `pub(super)`; POD sizes (`20B`/`16B`) are locked statically in `A.1`.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Internal TOML AST & Public Proof POD Records ([STD]) ]--------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: TomlVal, TomlEntry, TomlLoaderStatus, 20B Card & 16B Sheet ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Decoded TOML property value supporting scalars and string arrays.
 *
 * # Variants
 * - `Scalar(String)`: unquoted string, boolean, or integer token.
 * - `List(Vec<String>)`: ordered sequence of string elements parsed from `[...]`.
 *
 * # Invariants
 * - Emitted strictly by `parse_toml_entries` and consumed by `expect_scalar` / `expect_list`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: malformed array syntax.
 * - `[E-RULE-0303 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: scalar vs list type mismatch.
 */                                                                                                                  // | || [O.4] DOC_TV    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] TV_DRV    ||
pub(super) enum TomlVal {                                                                                            // | || [O.4] TV_DEF    ||
    /**
     * Unquoted scalar string value.
     */                                                                                                              // | || [O.4] TV_D1     ||
    Scalar(String),                                                                                                  // | || [O.4] TV_S      ||
    /**
     * Ordered string array value.
     */                                                                                                              // | || [O.4] TV_D2     ||
    List(Vec<String>),                                                                                               // | || [O.4] TV_L      ||
}                                                                                                                    // | || [O.4] TV_END    ||
/**
 * Single key-value assignment paired with its enclosing section metadata.
 *
 * # Fields
 * - `section`, `table_seq`: enclosing `[section]` name and monotonic `[[array]]` sequence ID.
 * - `key`, `val`: assignment key (dotted for inline tables) and decoded [`TomlVal`].
 *
 * # Invariants
 * - Preserves source appearance order so repeated `[[layers]]` blocks group cleanly by `table_seq`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0304 | Tryte5 243..251]`: malformed statement or unknown key faults.
 */                                                                                                                  // | || [O.4] DOC_TE    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] TE_DRV    ||
pub(super) struct TomlEntry {                                                                                        // | || [O.4] TE_DEF    ||
    /**
     * Enclosing `[section]` header name.
     */                                                                                                              // | || [O.4] TE_F1     ||
    pub(super) section: String,                                                                                      // | || [O.4] TE_V1     ||
    /**
     * Monotonic table sequence distinguishing repeated `[[array]]` blocks.
     */                                                                                                              // | || [O.4] TE_F2     ||
    pub(super) table_seq: usize,                                                                                     // | || [O.4] TE_V2     ||
    /**
     * Assignment key (dotted for expanded inline tables).
     */                                                                                                              // | || [O.4] TE_F3     ||
    pub(super) key: String,                                                                                          // | || [O.4] TE_V3     ||
    /**
     * Decoded scalar or array value.
     */                                                                                                              // | || [O.4] TE_F4     ||
    pub(super) val: TomlVal,                                                                                         // | || [O.4] TE_V4     ||
}                                                                                                                    // | || [O.4] TE_END    ||
/**
 * Quad-state T4 outcome for Rung-4C `rules::toml_loader` buffer scanning (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: TOML buffer parsed cleanly with one or more decoded entries.
 * - `Await (0)`: valid comment-only or empty TOML buffer with zero entries.
 * - `Rollback (-1)`: invalid UTF-8, unclosed array, or scalar conversion error.
 * - `Halt (-2)`: revision pin or self-audit invariant tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Discriminants are pinned compile-time in Block 4 `A.1` static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244/249/251]` (`Rollback`), `[E-RULE-0304 | Tryte5 243]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TomlLoaderStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /**
     * TOML buffer parsed cleanly with one or more decoded entries (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Valid comment-only or empty TOML buffer with zero entries (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Invalid UTF-8, unclosed array, or scalar conversion error (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Revision pin or self-audit invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding TOML Loader Flight Card POD.
 *
 * # Fields
 * - `interface_rev`, `baton_bit`: ABI rev (`5`) and earned Rung-4C baton (`0x04` or `0`).
 * - `entry_count`, `byte_len`: decoded statement count and scanned byte length.
 * - `macro_cpi`, `micro_si`, `tryte5_trunk`, `reserved`: dual-rail T4, sentinel byte, zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero hidden padding (`4*4 + 4*1 = 20B`).
 *
 * # Invariants
 * - `baton_bit == TOML_LOADER_BATON_BIT` iff preflight passed; `reserved == 0` unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0304 | Tryte5 243..251]`: mapped via [`project_toml_loader_diag_tag`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TomlLoaderFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`TOML_LOADER_REV = 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned Rung-4C baton bit (`TOML_LOADER_BATON_BIT = 0x04`, or `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Count of decoded entries in the inspected TOML buffer.
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub entry_count: u32,                                                                                            // | || [POD] ENTRIES   ||
    /**
     * Count of bytes scanned in the inspected TOML buffer.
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
 * Fixed 16-byte `#[repr(C)]` zero-padding TOML Loader Proof Sheet POD synthesized in `A.5`.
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
 * - `[E-RULE-0301..0304 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TomlLoaderProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-4C baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-4C DAR subcode (`301..=304`).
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
     * Section 4 emergent radix/array invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Parses human-readable `.toml` rule sheets safely without third-party dependencies.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `TomlVal`/`TomlEntry` plus `E-RULE-0301..0304` and POD proofs before      : || [O.5] INTERMED  ||
// ||   :   Block 3 runs the quote-aware statement scanner and all seven `parse_*_toml` rule contract loaders.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4C (`0x04`) leaf interlocking on `ERROR_SEALED`, `COMMON_SEALED`,  : || [O.5] ENGINE    ||
// ||   :   and `SCHEMA_SEALED`, keeping TOML parsing strictly separate from `.tablet` and Track policy modules.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Quote-Aware TOML Scanner & 7 Rule Loaders | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Statement Scanner | [B.2] Rulers & Lang | [B.3] 5-Block Standards | [B.4] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Statement Scanner : Table headers, string arrays, inline tables, radix & entries.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Rulers & Lang     : `parse_structural_rulers_toml` & `parse_language_policies_toml`| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     5-Block Standards : `parse_{metadata,opening,body,audit,closing}_standard_toml`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Pure Y-Space TOML parsers + `eval_toml_loader_status`.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Quote-Aware TOML Statement Scanner & Typed Field Parsers | Z=0 SCANNER ]----------------------+ || [B.1] SCANNER   ||
// || | DOC: WHAT - Scans TOML sections, multiline arrays, inline tables, radices (`0x`/`0b`/`0o`), and booleans.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Replaces external TOML crates while preserving `#` inside quoted tokens via `common::lex`.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass line scanner returning `Result<Vec<TomlEntry>, String>` with zero panics.               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Headers, Arrays, Inline Tables & Entry Scanner ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] LEXER   ||
// || | - - [ Group B.1.1.a: Header, Array, Inline Pair, Entries, Radix & Scalar Extractors ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Extracts the bare section name from a `[section]` TOML header line (rejects `[[array]]`).
 *
 * # Arguments
 * - `trimmed`: Leading- and trailing-whitespace-trimmed TOML line slice.
 *
 * # Returns
 * `Some(section_name)` for a valid single-bracket `[section]` header, or `None` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-allocation slice inspection rejecting empty or `[[...]]` headers.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; feeds section state into `parse_toml_entries`.
 */                                                                                                                  // | || [B.1] DOC_HDR   ||
#[must_use]                                                                                                          // | || [B.1] MU_HDR    ||
pub fn parse_toml_table_header(trimmed: &str) -> Option<&str> {                                                      // | || [B.1] FN_HDR    ||
    let inner = trimmed.strip_prefix('[')?.strip_suffix(']')?.trim();                                                // | || [B.1] HDR_0     ||
    if inner.is_empty() || inner.starts_with('[') {                                                                  // | || [B.1] HDR_1     ||
        return None;                                                                                                 // | || [B.1] HDR_2     ||
    }                                                                                                                // | || [B.1] HDR_3     ||
    Some(inner)                                                                                                    // ==| || [B.1] HDR_RET   ||
}                                                                                                                    // | || [B.1] FN_HDRE   ||
/**
 * Unquotes a single TOML string literal (`"..."` or `'...'`) when enclosed in matching quotes.
 *
 * # Arguments
 * - `raw`: Raw scalar RHS token slice from a TOML assignment.
 *
 * # Returns
 * Owned unquoted string contents, or the trimmed raw token when unquoted.
 *
 * # Panics & Invariants
 * - Never panics; slices strictly inside verified ASCII quote delimiters (`len >= 2`).
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; helper for `parse_toml_entries` and `track_policy`.
 */                                                                                                                  // | || [B.1] DOC_UNQ   ||
pub(super) fn unquote_scalar(raw: &str) -> String {                                                                  // | || [B.1] FN_UNQ    ||
    let t = raw.trim();                                                                                              // | || [B.1] UNQ_0     ||
    let dq = t.starts_with('"') && t.ends_with('"');                                                                 // | || [B.1] UNQ_1     ||
    let sq = t.starts_with('\'') && t.ends_with('\'');                                                               // | || [B.1] UNQ_2     ||
    if t.len() >= 2 && (dq || sq) {                                                                                  // | || [B.1] UNQ_3     ||
        t[1..t.len() - 1].to_string()                                                                                // | || [B.1] UNQ_4     ||
    } else {                                                                                                         // | || [B.1] UNQ_5     ||
        t.to_string()                                                                                                // | || [B.1] UNQ_6     ||
    }                                                                                                                // | || [B.1] UNQ_7     ||
}                                                                                                                    // | || [B.1] FN_UNQE   ||
/**
 * Parses a quote-aware TOML array literal (`["a", 'b']`) into trimmed strings.
 *
 * # Arguments
 * - `raw`: Raw TOML array expression beginning with `[` and ending with `]`.
 *
 * # Returns
 * `Ok(Vec<String>)` holding decoded elements in source order.
 *
 * # Errors
 * Returns `Err(String)` if outer `[...]` brackets are missing or a quoted element is unclosed.
 *
 * # Panics & Invariants
 * - Never panics; scans bytes strictly within `0..inner.len()` honoring `\"` escapes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed or unclosed array.
 */                                                                                                                  // | || [B.1] DOC_ARR   ||
pub(super) fn parse_toml_string_array(raw: &str) -> Result<Vec<String>, String> {                                    // | || [B.1] FN_ARR    ||
    let t = raw.trim();                                                                                              // | || [B.1] ARR_0     ||
    let Some(inner) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {                                   // | || [B.1] ARR_1     ||
        return Err(format!("Expected TOML array '[...]', found '{t}'"));                                             // | || [B.1] ARR_2     ||
    };                                                                                                               // | || [B.1] ARR_3     ||
    let mut out = Vec::new();                                                                                        // | || [B.1] ARR_4     ||
    let bytes = inner.as_bytes();                                                                                    // | || [B.1] ARR_5     ||
    let mut i = 0usize;                                                                                              // | || [B.1] ARR_6     ||
    while i < bytes.len() {                                                                                          // | || [B.1] ARR_7     ||
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b',') {                           // | || [B.1] ARR_8     ||
            i += 1;                                                                                                  // | || [B.1] ARR_9     ||
        }                                                                                                            // | || [B.1] ARR_10    ||
        if i >= bytes.len() {                                                                                        // | || [B.1] ARR_11    ||
            break;                                                                                                   // | || [B.1] ARR_12    ||
        }                                                                                                            // | || [B.1] ARR_13    ||
        if bytes[i] == b'"' || bytes[i] == b'\'' {                                                                   // | || [B.1] ARR_14    ||
            let q = bytes[i];                                                                                        // | || [B.1] ARR_15    ||
            i += 1;                                                                                                  // | || [B.1] ARR_16    ||
            let start = i;                                                                                           // | || [B.1] ARR_17    ||
            while i < bytes.len() {                                                                                  // | || [B.1] ARR_18    ||
                if bytes[i] == q && (q == b'\'' || bytes[i - 1] != b'\\') {                                          // | || [B.1] ARR_19    ||
                    break;                                                                                           // | || [B.1] ARR_20    ||
                }                                                                                                    // | || [B.1] ARR_21    ||
                i += 1;                                                                                              // | || [B.1] ARR_22    ||
            }                                                                                                        // | || [B.1] ARR_23    ||
            if i >= bytes.len() {                                                                                    // | || [B.1] ARR_24    ||
                return Err("Unterminated string inside TOML array".to_string());                                     // | || [B.1] ARR_25    ||
            }                                                                                                        // | || [B.1] ARR_26    ||
            out.push(inner[start..i].to_string());                                                                   // | || [B.1] ARR_27    ||
            i += 1;                                                                                                  // | || [B.1] ARR_28    ||
        } else {                                                                                                     // | || [B.1] ARR_29    ||
            let start = i;                                                                                           // | || [B.1] ARR_30    ||
            while i < bytes.len() && bytes[i] != b',' {                                                              // | || [B.1] ARR_31    ||
                i += 1;                                                                                              // | || [B.1] ARR_32    ||
            }                                                                                                        // | || [B.1] ARR_33    ||
            let item = inner[start..i].trim();                                                                       // | || [B.1] ARR_34    ||
            if !item.is_empty() {                                                                                    // | || [B.1] ARR_35    ||
                out.push(item.to_string());                                                                          // | || [B.1] ARR_36    ||
            }                                                                                                        // | || [B.1] ARR_37    ||
        }                                                                                                            // | || [B.1] ARR_38    ||
    }                                                                                                                // | || [B.1] ARR_39    ||
    Ok(out)                                                                                                          // | || [B.1] ARR_RET   ||
}                                                                                                                    // | || [B.1] FN_ARRE   ||
/**
 * Splits top-level comma-separated pairs inside a TOML inline table `{ a = 1, b = "x" }`.
 *
 * # Arguments
 * - `inner`: Slice strictly inside the outer `{` and `}` inline-table braces.
 *
 * # Returns
 * `Vec<&str>` of trimmed non-empty top-level assignment slices.
 *
 * # Panics & Invariants
 * - Never panics; tracks double/single quote state plus `[...]` and `{...}` nesting depths.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; supports inline-table expansion in `parse_toml_entries`.
 */                                                                                                                  // | || [B.1] DOC_INL   ||
pub(super) fn split_top_level_inline_pairs(inner: &str) -> Vec<&str> {                                               // | || [B.1] FN_INL    ||
    let bytes = inner.as_bytes();                                                                                    // | || [B.1] INL_0     ||
    let mut out = Vec::new();                                                                                        // | || [B.1] INL_1     ||
    let mut in_dquote = false;                                                                                       // | || [B.1] INL_2     ||
    let mut in_squote = false;                                                                                       // | || [B.1] INL_3     ||
    let mut bracket_depth = 0usize;                                                                                  // | || [B.1] INL_4     ||
    let mut brace_depth = 0usize;                                                                                    // | || [B.1] INL_5     ||
    let mut start = 0usize;                                                                                          // | || [B.1] INL_6     ||
    let mut i = 0usize;                                                                                              // | || [B.1] INL_7     ||
    while i < bytes.len() {                                                                                          // | || [B.1] INL_8     ||
        let b = bytes[i];                                                                                            // | || [B.1] INL_9     ||
        if b == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {                                            // | || [B.1] INL_10    ||
            in_dquote = !in_dquote;                                                                                  // | || [B.1] INL_11    ||
        } else if b == b'\'' && !in_dquote {                                                                         // | || [B.1] INL_12    ||
            in_squote = !in_squote;                                                                                  // | || [B.1] INL_13    ||
        } else if !in_dquote && !in_squote {                                                                         // | || [B.1] INL_14    ||
            match b {                                                                                                // | || [B.1] INL_15    ||
                b'[' => bracket_depth += 1,                                                                          // | || [B.1] INL_16    ||
                b']' => bracket_depth = bracket_depth.saturating_sub(1),                                             // | || [B.1] INL_17    ||
                b'{' => brace_depth += 1,                                                                            // | || [B.1] INL_18    ||
                b'}' => brace_depth = brace_depth.saturating_sub(1),                                                 // | || [B.1] INL_19    ||
                b',' if bracket_depth == 0 && brace_depth == 0 => {                                                  // | || [B.1] INL_20    ||
                    let seg = inner[start..i].trim();                                                                // | || [B.1] INL_21    ||
                    if !seg.is_empty() { out.push(seg); }                                                            // | || [B.1] INL_22    ||
                    start = i + 1;                                                                                   // | || [B.1] INL_23    ||
                }                                                                                                    // | || [B.1] INL_24    ||
                _ => {}                                                                                              // | || [B.1] INL_25    ||
            }                                                                                                        // | || [B.1] INL_26    ||
        }                                                                                                            // | || [B.1] INL_27    ||
        i += 1;                                                                                                      // | || [B.1] INL_28    ||
    }                                                                                                                // | || [B.1] INL_29    ||
    let tail = inner[start..].trim();                                                                                // | || [B.1] INL_30    ||
    if !tail.is_empty() { out.push(tail); }                                                                          // | || [B.1] INL_31    ||
    out                                                                                                              // | || [B.1] INL_RET   ||
}                                                                                                                    // | || [B.1] FN_INLE   ||
/**
 * Checks whether a quote-aware TOML array buffer contains its closing `]`.
 *
 * # Arguments
 * - `s`: Accumulated single-line or multiline TOML array text.
 *
 * # Returns
 * `true` when an unquoted `]` byte appears in `s`, else `false`.
 *
 * # Panics & Invariants
 * - Never panics; ignores `]` inside `"..."` (honoring `\"`) and `'...'` literals.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: unclosed array when never `true`.
 */                                                                                                                  // | || [B.1] DOC_BRK   ||
fn has_closing_bracket_outside_quotes(s: &str) -> bool {                                                             // | || [B.1] FN_BRK    ||
    let bytes = s.as_bytes();                                                                                        // | || [B.1] BRK_0     ||
    let mut in_dquote = false;                                                                                       // | || [B.1] BRK_1     ||
    let mut in_squote = false;                                                                                       // | || [B.1] BRK_2     ||
    let mut i = 0usize;                                                                                              // | || [B.1] BRK_3     ||
    while i < bytes.len() {                                                                                          // | || [B.1] BRK_4     ||
        if bytes[i] == b'"' && !in_squote {                                                                          // | || [B.1] BRK_5     ||
            let escaped = i > 0 && bytes[i - 1] == b'\\';                                                            // | || [B.1] BRK_6     ||
            if !escaped { in_dquote = !in_dquote; }                                                                  // | || [B.1] BRK_7     ||
        } else if bytes[i] == b'\'' && !in_dquote {                                                                  // | || [B.1] BRK_8     ||
            in_squote = !in_squote;                                                                                  // | || [B.1] BRK_9     ||
        } else if bytes[i] == b']' && !in_dquote && !in_squote {                                                     // | || [B.1] BRK_10    ||
            return true;                                                                                             // | || [B.1] BRK_11    ||
        }                                                                                                            // | || [B.1] BRK_12    ||
        i += 1;                                                                                                      // | || [B.1] BRK_13    ||
    }                                                                                                                // | || [B.1] BRK_14    ||
    false                                                                                                            // | || [B.1] BRK_RET   ||
}                                                                                                                    // | || [B.1] FN_BRKE   ||
/**
 * Parses TOML entries while preserving section names, inline tables, and multiline arrays.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 TOML file bytes.
 *
 * # Returns
 * `Ok(Vec<TomlEntry>)` containing every decoded scalar and string-list entry in source order.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0301`) or unclosed/malformed arrays (`0302`).
 *
 * # Panics & Invariants
 * - Never panics; strips `#` comments quote-safely via `strip_unquoted_hash`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 * - `[E-RULE-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: unclosed or malformed array.
 */                                                                                                                  // | || [B.1] DOC_ENT   ||
pub(super) fn parse_toml_entries(raw: &[u8]) -> Result<Vec<TomlEntry>, String> {                                     // | || [B.1] FN_ENT    ||
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 TOML: {e}"))?;                            // | || [B.1] ENT_0     ||
    let mut entries = Vec::new();                                                                                    // | || [B.1] ENT_1     ||
    let mut section = String::new();                                                                                 // | || [B.1] ENT_2     ||
    let mut table_seq = 0usize;                                                                                      // | || [B.1] ENT_3     ||
    let mut in_multiline_str = false;                                                                                // | || [B.1] ENT_4     ||
    let mut pending_arr: Option<(String, usize, String, String)> = None;                                             // | || [B.1] ENT_5     ||
    for raw_line in text.lines() {                                                                                   // | || [B.1] ENT_6     ||
        let trimmed_raw = raw_line.trim();                                                                           // | || [B.1] ENT_7     ||
        if in_multiline_str {                                                                                        // | || [B.1] ENT_8     ||
            if trimmed_raw.ends_with("\"\"\"") { in_multiline_str = false; }                                         // | || [B.1] ENT_9     ||
            continue;                                                                                                // | || [B.1] ENT_10    ||
        }                                                                                                            // | || [B.1] ENT_11    ||
        let clean = strip_unquoted_hash(raw_line).trim();                                                            // | || [B.1] ENT_12    ||
        if clean.is_empty() { continue; }                                                                            // | || [B.1] ENT_13    ||
        if let Some((sec, seq, key, mut buf)) = pending_arr.take() {                                                 // | || [B.1] ENT_14    ||
            buf.push(' ');                                                                                           // | || [B.1] ENT_15    ||
            buf.push_str(clean);                                                                                     // | || [B.1] ENT_16    ||
            if has_closing_bracket_outside_quotes(&buf) {                                                            // | || [B.1] ENT_17    ||
                let list = parse_toml_string_array(&buf)?;                                                           // | || [B.1] ENT_18    ||
                entries.push(TomlEntry {                                                                             // | || [B.1] ENT_19    ||
                    section: sec, table_seq: seq, key, val: TomlVal::List(list),                                     // | || [B.1] ENT_20    ||
                });                                                                                                  // | || [B.1] ENT_21    ||
            } else {                                                                                                 // | || [B.1] ENT_22    ||
                pending_arr = Some((sec, seq, key, buf));                                                            // | || [B.1] ENT_23    ||
            }                                                                                                        // | || [B.1] ENT_24    ||
            continue;                                                                                                // | || [B.1] ENT_25    ||
        }                                                                                                            // | || [B.1] ENT_26    ||
        if clean.starts_with('[') {                                                                                  // | || [B.1] ENT_27    ||
            table_seq += 1;                                                                                          // | || [B.1] ENT_28    ||
            section = clean.trim_start_matches('[').trim_end_matches(']').trim().to_string();                        // | || [B.1] ENT_29    ||
            continue;                                                                                                // | || [B.1] ENT_30    ||
        }                                                                                                            // | || [B.1] ENT_31    ||
        if clean.contains("\"\"\"") && clean.matches("\"\"\"").count() == 1 {                                        // | || [B.1] ENT_32    ||
            in_multiline_str = true;                                                                                 // | || [B.1] ENT_33    ||
            continue;                                                                                                // | || [B.1] ENT_34    ||
        }                                                                                                            // | || [B.1] ENT_35    ||
        if let Some((k, v)) = clean.split_once('=') {                                                                // | || [B.1] ENT_36    ||
            let key = k.trim().to_string();                                                                          // | || [B.1] ENT_37    ||
            let rhs = v.trim();                                                                                      // | || [B.1] ENT_38    ||
            if rhs.starts_with('[') {                                                                                // | || [B.1] ENT_39    ||
                if has_closing_bracket_outside_quotes(rhs) {                                                         // | || [B.1] ENT_40    ||
                    let list = parse_toml_string_array(rhs)?;                                                        // | || [B.1] ENT_41    ||
                    entries.push(TomlEntry {                                                                         // | || [B.1] ENT_42    ||
                        section: section.clone(), table_seq, key, val: TomlVal::List(list),                          // | || [B.1] ENT_43    ||
                    });                                                                                              // | || [B.1] ENT_44    ||
                } else {                                                                                             // | || [B.1] ENT_45    ||
                    pending_arr = Some((section.clone(), table_seq, key, rhs.to_string()));                          // | || [B.1] ENT_46    ||
                }                                                                                                    // | || [B.1] ENT_47    ||
            } else if let Some(inner) = rhs.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {                    // | || [B.1] ENT_48    ||
                for pair in split_top_level_inline_pairs(inner) {                                                    // | || [B.1] ENT_49    ||
                    if let Some((subk, subv)) = pair.split_once('=') {                                               // | || [B.1] ENT_50    ||
                        let subkey = format!("{key}.{}", subk.trim());                                               // | || [B.1] ENT_51    ||
                        let subrhs = subv.trim();                                                                    // | || [B.1] ENT_52    ||
                        let val = if subrhs.starts_with('[')                                                         // | || [B.1] ENT_53    ||
                            && has_closing_bracket_outside_quotes(subrhs)                                            // | || [B.1] ENT_54    ||
                        {                                                                                            // | || [B.1] ENT_55    ||
                            TomlVal::List(parse_toml_string_array(subrhs)?)                                          // | || [B.1] ENT_56    ||
                        } else {                                                                                     // | || [B.1] ENT_57    ||
                            TomlVal::Scalar(unquote_scalar(subrhs))                                                  // | || [B.1] ENT_58    ||
                        };                                                                                           // | || [B.1] ENT_59    ||
                        entries.push(TomlEntry {                                                                     // | || [B.1] ENT_60    ||
                            section: section.clone(), table_seq, key: subkey, val,                                   // | || [B.1] ENT_61    ||
                        });                                                                                          // | || [B.1] ENT_62    ||
                    }                                                                                                // | || [B.1] ENT_63    ||
                }                                                                                                    // | || [B.1] ENT_64    ||
            } else {                                                                                                 // | || [B.1] ENT_65    ||
                entries.push(TomlEntry {                                                                             // | || [B.1] ENT_66    ||
                    section: section.clone(), table_seq, key,                                                        // | || [B.1] ENT_67    ||
                    val: TomlVal::Scalar(unquote_scalar(rhs)),                                                       // | || [B.1] ENT_68    ||
                });                                                                                                  // | || [B.1] ENT_69    ||
            }                                                                                                        // | || [B.1] ENT_70    ||
        }                                                                                                            // | || [B.1] ENT_71    ||
    }                                                                                                                // | || [B.1] ENT_72    ||
    if pending_arr.is_some() {                                                                                       // | || [B.1] ENT_73    ||
        return Err("Unclosed multi-line TOML array".to_string());                                                    // | || [B.1] ENT_74    ||
    }                                                                                                                // | || [B.1] ENT_75    ||
    Ok(entries)                                                                                                      // | || [B.1] ENT_RET   ||
}                                                                                                                    // | || [B.1] FN_ENTE   ||
/**
 * Parses an ASCII unsigned integer supporting TOML 1.0 `_`, `0x`, `0b`, and `0o` radices.
 *
 * # Arguments
 * - `val`: Raw trimmed or untrimmed numeric string slice.
 * - `key`: Field key name included in error messages on parse failure.
 *
 * # Returns
 * `Ok(usize)` holding the parsed unsigned integer value.
 *
 * # Errors
 * Returns `Err(String)` on empty digits, leading/trailing/double `_`, or radix overflow.
 *
 * # Panics & Invariants
 * - Never panics; enforces strict TOML 1.0 underscore placement rules before radix conversion.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0303 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid unsigned integer token.
 */                                                                                                                  // | || [B.1] DOC_USZ   ||
pub(super) fn parse_usize_field(val: &str, key: &str) -> Result<usize, String> {                                     // | || [B.1] FN_USZ    ||
    let raw = val.trim();                                                                                            // | || [B.1] USZ_0     ||
    let (radix, body) = if let Some(r) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {                 // | || [B.1] USZ_1     ||
        (16, r)                                                                                                      // | || [B.1] USZ_2     ||
    } else if let Some(r) = raw.strip_prefix("0b").or_else(|| raw.strip_prefix("0B")) {                              // | || [B.1] USZ_3     ||
        (2, r)                                                                                                       // | || [B.1] USZ_4     ||
    } else if let Some(r) = raw.strip_prefix("0o").or_else(|| raw.strip_prefix("0O")) {                              // | || [B.1] USZ_5     ||
        (8, r)                                                                                                       // | || [B.1] USZ_6     ||
    } else {                                                                                                         // | || [B.1] USZ_7     ||
        (10, raw)                                                                                                    // | || [B.1] USZ_8     ||
    };                                                                                                               // | || [B.1] USZ_9     ||
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {                      // | || [B.1] USZ_10    ||
        return Err(format!("Invalid integer for '{key}': '{val}'"));                                                 // | || [B.1] USZ_11    ||
    }                                                                                                                // | || [B.1] USZ_12    ||
    let clean: String = body.chars().filter(|&c| c != '_').collect();                                                // | || [B.1] USZ_13    ||
    usize::from_str_radix(&clean, radix)                                                                             // | || [B.1] USZ_R1    ||
        .map_err(|_| format!("Invalid integer for '{key}': '{val}'"))                                                // | || [B.1] USZ_RET   ||
}                                                                                                                    // | || [B.1] FN_USZE   ||
/**
 * Parses a strict `true` or `false` ASCII boolean field.
 *
 * # Arguments
 * - `val`: Raw scalar token slice to parse as boolean.
 * - `key`: Field key name included in error messages on mismatch.
 *
 * # Returns
 * `Ok(true)` for `"true"` and `Ok(false)` for `"false"`.
 *
 * # Errors
 * Returns `Err(String)` for any token other than exact `"true"` or `"false"`.
 *
 * # Panics & Invariants
 * - Never panics; pure zero-allocation match after whitespace trimming.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0303 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid boolean scalar token.
 */                                                                                                                  // | || [B.1] DOC_BL    ||
pub(super) fn parse_bool_field(val: &str, key: &str) -> Result<bool, String> {                                       // | || [B.1] FN_BL     ||
    match val.trim() {                                                                                               // | || [B.1] BL_0      ||
        "true" => Ok(true),                                                                                          // | || [B.1] BL_T      ||
        "false" => Ok(false),                                                                                        // | || [B.1] BL_F      ||
        other => Err(format!("Invalid boolean for '{key}': '{other}'")),                                             // | || [B.1] BL_E      ||
    }                                                                                                                // | || [B.1] BL_END    ||
}                                                                                                                    // | || [B.1] FN_BLE    ||
/**
 * Extracts a borrowed scalar string slice from a [`TomlVal`].
 *
 * # Type Parameters
 * - `'a`: Lifetime tying the returned `&'a str` slice directly to `val`.
 *
 * # Arguments
 * - `val`: Decoded TOML value expected to be [`TomlVal::Scalar`].
 * - `key`: Field key name included in error text when `val` is a list.
 *
 * # Returns
 * `Ok(&'a str)` referencing the scalar string contents.
 *
 * # Errors
 * Returns `Err(String)` if `val` is `TomlVal::List(_)`.
 *
 * # Panics & Invariants
 * - Never panics; zero-allocation borrow extraction.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0303 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: type mismatch (array vs scalar).
 */                                                                                                                  // | || [B.1] DOC_SC    ||
pub(super) fn expect_scalar<'a>(val: &'a TomlVal, key: &str) -> Result<&'a str, String> {                            // | || [B.1] FN_SC     ||
    match val {                                                                                                      // | || [B.1] SC_0      ||
        TomlVal::Scalar(s) => Ok(s.as_str()),                                                                        // | || [B.1] SC_S      ||
        TomlVal::List(_) => Err(format!("Expected scalar for '{key}', found array")),                                // | || [B.1] SC_L      ||
    }                                                                                                                // | || [B.1] SC_END    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
/**
 * Extracts an owned string vector from a [`TomlVal`].
 *
 * # Arguments
 * - `val`: Decoded TOML value expected to be [`TomlVal::List`].
 * - `key`: Field key name included in error text when `val` is a scalar.
 *
 * # Returns
 * `Ok(Vec<String>)` cloned from the decoded list variant.
 *
 * # Errors
 * Returns `Err(String)` if `val` is `TomlVal::Scalar(_)`.
 *
 * # Panics & Invariants
 * - Never panics; preserves original element order verbatim.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0303 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: type mismatch (scalar vs array).
 */                                                                                                                  // | || [B.1] DOC_LS    ||
pub(super) fn expect_list(val: &TomlVal, key: &str) -> Result<Vec<String>, String> {                                 // | || [B.1] FN_LS     ||
    match val {                                                                                                      // | || [B.1] LS_0      ||
        TomlVal::List(v) => Ok(v.clone()),                                                                           // | || [B.1] LS_L      ||
        TomlVal::Scalar(s) => Err(format!("Expected array for '{key}', found '{s}'")),                               // | || [B.1] LS_S      ||
    }                                                                                                                // | || [B.1] LS_END    ||
}                                                                                                                    // | || [B.1] FN_LSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Structural Rulers & Language Policy TOML Parsers | Z=0 LOADERS ]----------------------------+ || [B.2] RUL_LANG  ||
// || | DOC: WHAT - Parses `structural_rulers.toml` and `language_policies.toml` into `RuleSet`.                        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Hydrates geometry widths, verdicts, and C/C++/Rust/Go/TOML/Make/ADOC/MD policies cleanly.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Loops decoded `TomlEntry` rows matching `(section, key)` against exact `RuleSet` fields.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Structural Rulers & Language Policy TOML Contract Parsers ([MIN/REQ]) ]---------------------------- | || [B.2.1] LOAD_2  ||
// || | - - [ Group B.2.1.a: parse_structural_rulers_toml & parse_language_policies_toml ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Parses `structural_rulers.toml` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `structural_rulers.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with ruler, envelope, and verdict fields.
 *
 * # Returns
 * `Ok(())` when every recognized `[rulers]`, `[envelopes]`, and `[verdicts]` field parses cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8, unclosed arrays, or integer/boolean conversion errors.
 *
 * # Panics & Invariants
 * - Never panics; ignores passive `[schema]`, `[audit.*]`, and `[closing.*]` metadata tables.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: surfaced on UTF-8, array, or scalar failures.
 */                                                                                                                  // | || [B.2] DOC_SR    ||
pub fn parse_structural_rulers_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                           // | || [B.2] FN_SR     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.2] SR_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.2] SR_K      ||
        let v = &entry.val;                                                                                          // | || [B.2] SR_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.2] SR_M      ||
            ("rulers", "banner_cols") => {                                                                           // | || [B.2] SR_01A    ||
                out.banner_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                       // | || [B.2] SR_01B    ||
            }                                                                                                        // | || [B.2] SR_01E    ||
            ("rulers", "max_line_cols") => {                                                                         // | || [B.2] SR_02A    ||
                out.max_line_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                     // | || [B.2] SR_02B    ||
            }                                                                                                        // | || [B.2] SR_02E    ||
            ("rulers", "tablet_vault_cols") => {                                                                     // | || [B.2] SR_03A    ||
                out.tablet_vault_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] SR_03B    ||
            }                                                                                                        // | || [B.2] SR_03E    ||
            ("rulers", "tablet_pillar_col") => {                                                                     // | || [B.2] SR_04A    ||
                out.tablet_pillar_col = parse_usize_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] SR_04B    ||
            }                                                                                                        // | || [B.2] SR_04E    ||
            ("rulers", "tablet_room_left_col") => {                                                                  // | || [B.2] SR_05A    ||
                out.tablet_room_left_col = parse_usize_field(expect_scalar(v, k)?, k)?;                              // | || [B.2] SR_05B    ||
            }                                                                                                        // | || [B.2] SR_05E    ||
            ("rulers", "tablet_room_right_col") => {                                                                 // | || [B.2] SR_06A    ||
                out.tablet_room_right_col = parse_usize_field(expect_scalar(v, k)?, k)?;                             // | || [B.2] SR_06B    ||
            }                                                                                                        // | || [B.2] SR_06E    ||
            ("rulers", "vault_cols") => {                                                                            // | || [B.2] SR_07A    ||
                out.vault_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                        // | || [B.2] SR_07B    ||
            }                                                                                                        // | || [B.2] SR_07E    ||
            ("rulers", "vault_inner_cols") => {                                                                      // | || [B.2] SR_08A    ||
                out.vault_inner_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                  // | || [B.2] SR_08B    ||
            }                                                                                                        // | || [B.2] SR_08E    ||
            ("rulers", "vault_gutter_cols") => {                                                                     // | || [B.2] SR_09A    ||
                out.vault_gutter_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] SR_09B    ||
            }                                                                                                        // | || [B.2] SR_09E    ||
            ("rulers", "vault_center_col") => {                                                                      // | || [B.2] SR_10A    ||
                out.vault_center_col = parse_usize_field(expect_scalar(v, k)?, k)?;                                  // | || [B.2] SR_10B    ||
            }                                                                                                        // | || [B.2] SR_10E    ||
            ("rulers", "lucas_inner_cols") => {                                                                      // | || [B.2] SR_11A    ||
                out.lucas_inner_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                  // | || [B.2] SR_11B    ||
            }                                                                                                        // | || [B.2] SR_11E    ||
            ("rulers", "require_5block") => {                                                                        // | || [B.2] SR_12A    ||
                out.require_5block = parse_bool_field(expect_scalar(v, k)?, k)?;                                     // | || [B.2] SR_12B    ||
            }                                                                                                        // | || [B.2] SR_12E    ||
            ("rulers", "ascii_only") => out.ascii_only = parse_bool_field(expect_scalar(v, k)?, k)?,                 // | || [B.2] SR_13     ||
            ("envelopes", "required_blocks") => out.required_blocks = expect_list(v, k)?,                            // | || [B.2] SR_14     ||
            ("envelopes", "wx_markers") => out.wx_markers = expect_list(v, k)?,                                      // | || [B.2] SR_15     ||
            ("envelopes", "scaffold_heads") => out.scaffold_heads = expect_list(v, k)?,                              // | || [B.2] SR_16     ||
            ("verdicts", "proceed") => out.verdict_proceed = expect_scalar(v, k)?.to_string(),                       // | || [B.2] SR_17     ||
            ("verdicts", "await") => out.verdict_await = expect_scalar(v, k)?.to_string(),                           // | || [B.2] SR_18     ||
            ("verdicts", "rollback") => out.verdict_rollback = expect_scalar(v, k)?.to_string(),                     // | || [B.2] SR_19     ||
            ("verdicts", "halt") => out.verdict_halt = expect_scalar(v, k)?.to_string(),                             // | || [B.2] SR_20     ||
            _ => {}                                                                                                  // | || [B.2] SR_OT     ||
        }                                                                                                            // | || [B.2] SR_ME     ||
    }                                                                                                                // | || [B.2] SR_LE     ||
    Ok(())                                                                                                           // | || [B.2] SR_OK     ||
}                                                                                                                    // | || [B.2] FN_SRE    ||
/**
 * Parses `language_policies.toml` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `language_policies.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with per-language guardrail fields.
 *
 * # Returns
 * `Ok(())` when every recognized language policy section parses cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8, unclosed arrays, or integer/boolean conversion errors.
 *
 * # Panics & Invariants
 * - Never panics; preserves existing `out` fields for any omitted optional table keys.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: surfaced on UTF-8, array, or scalar failures.
 */                                                                                                                  // | || [B.2] DOC_LP    ||
pub fn parse_language_policies_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                           // | || [B.2] FN_LP     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.2] LP_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.2] LP_K      ||
        let v = &entry.val;                                                                                          // | || [B.2] LP_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.2] LP_M      ||
            ("c_policy", "c_standards") => out.c_standards = expect_list(v, k)?,                                     // | || [B.2] LP_01     ||
            ("c_policy", "cpp_standards") => out.cpp_standards = expect_list(v, k)?,                                 // | || [B.2] LP_02     ||
            ("c_policy", "polyglot_cpp_standards") => {                                                              // | || [B.2] LP_03A    ||
                out.polyglot_cpp_standards = expect_list(v, k)?;                                                     // | || [B.2] LP_03B    ||
            }                                                                                                        // | || [B.2] LP_03E    ||
            ("c_policy", "zero_heap_layers") => out.zero_heap_layers = expect_list(v, k)?,                           // | || [B.2] LP_04     ||
            ("c_policy", "test_exempt_dirs") => out.test_exempt_dirs = expect_list(v, k)?,                           // | || [B.2] LP_05     ||
            ("c_policy", "forbidden_includes") => out.forbidden_includes = expect_list(v, k)?,                       // | || [B.2] LP_06     ||
            ("c_policy", "forbidden_allocs") => out.forbidden_allocs = expect_list(v, k)?,                           // | || [B.2] LP_07     ||
            ("c_policy", "doc_markers") => out.c_doc_markers = expect_list(v, k)?,                                   // | || [B.2] LP_08     ||
            ("c_policy", "ast_doc_markers") => out.c_ast_doc_markers = expect_list(v, k)?,                           // | || [B.2] LP_09     ||
            ("c_policy", "forbid_framed_line_doc") => {                                                              // | || [B.2] LP_10A    ||
                out.c_forbid_framed_line_doc = parse_bool_field(expect_scalar(v, k)?, k)?;                           // | || [B.2] LP_10B    ||
            }                                                                                                        // | || [B.2] LP_10E    ||
            ("omni_policy", "tape_spine") => out.tape_spine = expect_list(v, k)?,                                    // | || [B.2] LP_11     ||
            ("omni_policy", "flow_operators") => out.flow_operators = expect_list(v, k)?,                            // | || [B.2] LP_12     ||
            ("omni_policy", "forbid_shebang") => {                                                                   // | || [B.2] LP_13A    ||
                out.forbid_shebang = parse_bool_field(expect_scalar(v, k)?, k)?;                                     // | || [B.2] LP_13B    ||
            }                                                                                                        // | || [B.2] LP_13E    ||
            ("rust_policy", "doc_prefixes") => out.rust_doc_prefixes = expect_list(v, k)?,                           // | || [B.2] LP_14     ||
            ("rust_policy", "max_external_deps") => {                                                                // | || [B.2] LP_15A    ||
                out.max_external_deps = parse_usize_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] LP_15B    ||
            }                                                                                                        // | || [B.2] LP_15E    ||
            ("go_policy", "go_min_version") => {                                                                     // | || [B.2] LP_16A    ||
                out.go_min_version = expect_scalar(v, k)?.to_string();                                               // | || [B.2] LP_16B    ||
            }                                                                                                        // | || [B.2] LP_16E    ||
            ("go_policy", "go_doc_prefixes") => out.go_doc_prefixes = expect_list(v, k)?,                            // | || [B.2] LP_17     ||
            ("go_policy", "go_max_external_deps") => {                                                               // | || [B.2] LP_18A    ||
                out.go_max_external_deps = parse_usize_field(expect_scalar(v, k)?, k)?;                              // | || [B.2] LP_18B    ||
            }                                                                                                        // | || [B.2] LP_18E    ||
            ("go_policy", "go_forbid_cgo") => {                                                                      // | || [B.2] LP_19A    ||
                out.go_forbid_cgo = parse_bool_field(expect_scalar(v, k)?, k)?;                                      // | || [B.2] LP_19B    ||
            }                                                                                                        // | || [B.2] LP_19E    ||
            ("config_policy", "frame_beam_cols") => {                                                                // | || [B.2] LP_20A    ||
                out.frame_beam_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                   // | || [B.2] LP_20B    ||
            }                                                                                                        // | || [B.2] LP_20E    ||
            ("config_policy", "slate_trim_cols") => {                                                                // | || [B.2] LP_21A    ||
                out.slate_trim_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                   // | || [B.2] LP_21B    ||
            }                                                                                                        // | || [B.2] LP_21E    ||
            ("config_policy", "config_binding_ops") => out.config_binding_ops = expect_list(v, k)?,                  // | || [B.2] LP_22     ||
            ("data_contract_policy", "schema_keys") => out.data_schema_keys = expect_list(v, k)?,                    // | || [B.2] LP_23     ||
            ("data_contract_policy", "require_data_audit_closing") => {                                              // | || [B.2] LP_24A    ||
                out.require_data_audit_closing = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.2] LP_24B    ||
            }                                                                                                        // | || [B.2] LP_24E    ||
            ("data_contract_policy", "enforce_room_block_alignment") => {                                            // | || [B.2] LP_25A    ||
                out.enforce_room_block_alignment = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.2] LP_25B    ||
            }                                                                                                        // | || [B.2] LP_25E    ||
            ("data_contract_policy", "enforce_pair_identity_parity") => {                                            // | || [B.2] LP_26A    ||
                out.enforce_pair_identity_parity = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.2] LP_26B    ||
            }                                                                                                        // | || [B.2] LP_26E    ||
            ("adoc_policy", "adoc_max_line_cols") => {                                                               // | || [B.2] LP_27A    ||
                out.adoc_max_line_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                // | || [B.2] LP_27B    ||
            }                                                                                                        // | || [B.2] LP_27E    ||
            ("adoc_policy", "adoc_border_style") => {                                                                // | || [B.2] LP_28A    ||
                out.adoc_border_style = expect_scalar(v, k)?.to_string();                                            // | || [B.2] LP_28B    ||
            }                                                                                                        // | || [B.2] LP_28E    ||
            ("adoc_policy", "adoc_ceiling_cols") => {                                                                // | || [B.2] LP_29A    ||
                out.adoc_ceiling_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] LP_29B    ||
            }                                                                                                        // | || [B.2] LP_29E    ||
            ("adoc_policy", "adoc_allow_closed_legacy") => {                                                         // | || [B.2] LP_30A    ||
                out.adoc_allow_closed_legacy = parse_bool_field(expect_scalar(v, k)?, k)?;                           // | || [B.2] LP_30B    ||
            }                                                                                                        // | || [B.2] LP_30E    ||
            ("md_policy", "md_max_line_cols") => {                                                                   // | || [B.2] LP_31A    ||
                out.md_max_line_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                  // | || [B.2] LP_31B    ||
            }                                                                                                        // | || [B.2] LP_31E    ||
            ("md_policy", "md_border_style") => {                                                                    // | || [B.2] LP_32A    ||
                out.md_border_style = expect_scalar(v, k)?.to_string();                                              // | || [B.2] LP_32B    ||
            }                                                                                                        // | || [B.2] LP_32E    ||
            ("md_policy", "md_ceiling_cols") => {                                                                    // | || [B.2] LP_33A    ||
                out.md_ceiling_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                   // | || [B.2] LP_33B    ||
            }                                                                                                        // | || [B.2] LP_33E    ||
            ("md_policy", "md_allow_80_col_legacy") => {                                                             // | || [B.2] LP_34A    ||
                out.md_allow_80_col_legacy = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.2] LP_34B    ||
            }                                                                                                        // | || [B.2] LP_34E    ||
            ("toml_policy", "toml_block1_comment_only") => {                                                         // | || [B.2] LP_35A    ||
                out.toml_block1_comment_only = parse_bool_field(expect_scalar(v, k)?, k)?;                           // | || [B.2] LP_35B    ||
            }                                                                                                        // | || [B.2] LP_35E    ||
            ("toml_policy", "toml_enforce_x_hemisphere_parity") => {                                                 // | || [B.2] LP_36A    ||
                out.toml_enforce_x_hemisphere_parity = parse_bool_field(expect_scalar(v, k)?, k)?;                   // | || [B.2] LP_36B    ||
            }                                                                                                        // | || [B.2] LP_36E    ||
            ("toml_policy", "toml_schema_parity_keys") => {                                                          // | || [B.2] LP_37A    ||
                out.toml_schema_parity_keys = expect_list(v, k)?;                                                    // | || [B.2] LP_37B    ||
            }                                                                                                        // | || [B.2] LP_37E    ||
            ("toml_policy", "toml_track_parity_keys") => {                                                           // | || [B.2] LP_38A    ||
                out.toml_track_parity_keys = expect_list(v, k)?;                                                     // | || [B.2] LP_38B    ||
            }                                                                                                        // | || [B.2] LP_38E    ||
            ("toml_policy", "toml_cargo_version_prefix_match") => {                                                  // | || [B.2] LP_39A    ||
                out.toml_cargo_version_prefix_match = parse_bool_field(expect_scalar(v, k)?, k)?;                    // | || [B.2] LP_39B    ||
            }                                                                                                        // | || [B.2] LP_39E    ||
            ("makefile_policy", "makefile_forbid_tabs") => {                                                         // | || [B.2] LP_40A    ||
                out.makefile_forbid_tabs = parse_bool_field(expect_scalar(v, k)?, k)?;                               // | || [B.2] LP_40B    ||
            }                                                                                                        // | || [B.2] LP_40E    ||
            ("makefile_policy", "makefile_forbid_backslashes") => {                                                  // | || [B.2] LP_41A    ||
                out.makefile_forbid_backslashes = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.2] LP_41B    ||
            }                                                                                                        // | || [B.2] LP_41E    ||
            ("makefile_policy", "makefile_forbid_python") => {                                                       // | || [B.2] LP_42A    ||
                out.makefile_forbid_python = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.2] LP_42B    ||
            }                                                                                                        // | || [B.2] LP_42E    ||
            ("makefile_policy", "makefile_require_recipeprefix") => {                                                // | || [B.2] LP_43A    ||
                out.makefile_require_recipeprefix = parse_bool_field(expect_scalar(v, k)?, k)?;                      // | || [B.2] LP_43B    ||
            }                                                                                                        // | || [B.2] LP_43E    ||
            ("makefile_policy", "makefile_require_oneshell") => {                                                    // | || [B.2] LP_44A    ||
                out.makefile_require_oneshell = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.2] LP_44B    ||
            }                                                                                                        // | || [B.2] LP_44E    ||
            ("asm_policy", "asm_dialects") => {                                                                      // | || [B.2] LP_45A    ||
                out.asm_dialects = expect_list(v, k)?;                                                               // | || [B.2] LP_45B    ||
            }                                                                                                        // | || [B.2] LP_45E    ||
            ("asm_policy", "asm_require_wx_stack") => {                                                              // | || [B.2] LP_46A    ||
                out.asm_require_wx_stack = parse_bool_field(expect_scalar(v, k)?, k)?;                               // | || [B.2] LP_46B    ||
            }                                                                                                        // | || [B.2] LP_46E    ||
            ("asm_policy", "asm_zero_heap") => {                                                                     // | || [B.2] LP_47A    ||
                out.asm_zero_heap = parse_bool_field(expect_scalar(v, k)?, k)?;                                      // | || [B.2] LP_47B    ||
            }                                                                                                        // | || [B.2] LP_47E    ||
            ("ld_policy", "ld_require_entry") => {                                                                   // | || [B.2] LP_48A    ||
                out.ld_require_entry = parse_bool_field(expect_scalar(v, k)?, k)?;                                   // | || [B.2] LP_48B    ||
            }                                                                                                        // | || [B.2] LP_48E    ||
            ("ld_policy", "ld_forbid_rwx_phdr") => {                                                                 // | || [B.2] LP_49A    ||
                out.ld_forbid_rwx_phdr = parse_bool_field(expect_scalar(v, k)?, k)?;                                 // | || [B.2] LP_49B    ||
            }                                                                                                        // | || [B.2] LP_49E    ||
            ("ld_policy", "ld_require_sections") => {                                                                // | || [B.2] LP_50A    ||
                out.ld_require_sections = parse_bool_field(expect_scalar(v, k)?, k)?;                                // | || [B.2] LP_50B    ||
            }                                                                                                        // | || [B.2] LP_50E    ||
            ("systemd_policy", "systemd_forbid_inline_hash") => {                                                    // | || [B.2] LP_51A    ||
                out.systemd_forbid_inline_hash = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.2] LP_51B    ||
            }                                                                                                        // | || [B.2] LP_51E    ||
            ("systemd_policy", "systemd_require_unit_section") => {                                                  // | || [B.2] LP_52A    ||
                out.systemd_require_unit_section = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.2] LP_52B    ||
            }                                                                                                        // | || [B.2] LP_52E    ||
            ("systemd_policy", "systemd_require_install_section") => {                                               // | || [B.2] LP_53A    ||
                out.systemd_require_install_section = parse_bool_field(expect_scalar(v, k)?, k)?;                    // | || [B.2] LP_53B    ||
            }                                                                                                        // | || [B.2] LP_53E    ||
            ("yaml_policy", "yaml_forbid_tabs") => {                                                                 // | || [B.2] LP_54A    ||
                out.yaml_forbid_tabs = parse_bool_field(expect_scalar(v, k)?, k)?;                                   // | || [B.2] LP_54B    ||
            }                                                                                                        // | || [B.2] LP_54E    ||
            ("yaml_policy", "yaml_max_line_cols") => {                                                               // | || [B.2] LP_55A    ||
                out.yaml_max_line_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                                // | || [B.2] LP_55B    ||
            }                                                                                                        // | || [B.2] LP_55E    ||
            ("yaml_policy", "yaml_border_style") => {                                                                // | || [B.2] LP_56A    ||
                out.yaml_border_style = expect_scalar(v, k)?.to_string();                                            // | || [B.2] LP_56B    ||
            }                                                                                                        // | || [B.2] LP_56E    ||
            ("modelfile_policy", "modelfile_require_from") => {                                                      // | || [B.2] LP_57A    ||
                out.modelfile_require_from = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.2] LP_57B    ||
            }                                                                                                        // | || [B.2] LP_57E    ||
            ("modelfile_policy", "modelfile_max_line_cols") => {                                                     // | || [B.2] LP_58A    ||
                out.modelfile_max_line_cols = parse_usize_field(expect_scalar(v, k)?, k)?;                           // | || [B.2] LP_58B    ||
            }                                                                                                        // | || [B.2] LP_58E    ||
            ("modelfile_policy", "modelfile_border_style") => {                                                      // | || [B.2] LP_59A    ||
                out.modelfile_border_style = expect_scalar(v, k)?.to_string();                                       // | || [B.2] LP_59B    ||
            }                                                                                                        // | || [B.2] LP_59E    ||
            _ => {}                                                                                                  // | || [B.2] LP_OT     ||
        }                                                                                                            // | || [B.2] LP_ME     ||
    }                                                                                                                // | || [B.2] LP_LE     ||
    Ok(())                                                                                                           // | || [B.2] LP_OK     ||
}                                                                                                                    // | || [B.2] FN_LPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Five-Block Standard TOML Parsers & Loader Status Evaluator | Z=0 STANDARDS ]------------------+ || [B.3] FIVE_BLK  ||
// || | DOC: WHAT - Parses `metadata`, `opening`, `body`, `audit`, and `closing` standard TOMLs + `eval_toml_loader`.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Loads all 5-block standards strictly and surfaces unknown keys on `audit`/`closing` (`0304`).       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Reuses `parse_toml_entries`, `parse_bool_field`, `expect_scalar`, and `expect_list` cleanly.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Metadata, Opening, Body, Audit, Closing TOML Parsers & Evaluator ([STD]) ]------------------------- | || [B.3.1] STD_5   ||
// || | - - [ Group B.3.1.a: Five-Block Standard Loaders & eval_toml_loader_status ] - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Parses `metadata_standard.toml` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `metadata_standard.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 1 metadata conformance fields.
 *
 * # Returns
 * `Ok(())` when all recognized Block 1 tier, tag, archetype, and qualifier rules parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8, unclosed arrays, or integer/boolean conversion errors.
 *
 * # Panics & Invariants
 * - Never panics; accepts canonical tag-group aliases (`m1_id_tags` / `m1_header_tags`, etc.).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: surfaced on UTF-8, array, or scalar failures.
 */                                                                                                                  // | || [B.3] DOC_MT    ||
pub fn parse_metadata_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                           // | || [B.3] FN_MT     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.3] MT_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.3] MT_K      ||
        let v = &entry.val;                                                                                          // | || [B.3] MT_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.3] MT_M      ||
            ("conformance_tiers", "tier_failed") => {                                                                // | || [B.3] MT_01A    ||
                out.meta_tier_failed = expect_scalar(v, k)?.to_string();                                             // | || [B.3] MT_01B    ||
            }                                                                                                        // | || [B.3] MT_01E    ||
            ("conformance_tiers", "tier_outdated") => {                                                              // | || [B.3] MT_02A    ||
                out.meta_tier_outdated = expect_scalar(v, k)?.to_string();                                           // | || [B.3] MT_02B    ||
            }                                                                                                        // | || [B.3] MT_02E    ||
            ("conformance_tiers", "tier_minimal") => {                                                               // | || [B.3] MT_03A    ||
                out.meta_tier_minimal = expect_scalar(v, k)?.to_string();                                            // | || [B.3] MT_03B    ||
            }                                                                                                        // | || [B.3] MT_03E    ||
            ("conformance_tiers", "tier_standard") => {                                                              // | || [B.3] MT_04A    ||
                out.meta_tier_standard = expect_scalar(v, k)?.to_string();                                           // | || [B.3] MT_04B    ||
            }                                                                                                        // | || [B.3] MT_04E    ||
            ("conformance_tiers", "seal_prefix") => {                                                                // | || [B.3] MT_05A    ||
                out.meta_seal_prefix = expect_scalar(v, k)?.to_string();                                             // | || [B.3] MT_05B    ||
            }                                                                                                        // | || [B.3] MT_05E    ||
            ("metadata_pass_minimum", "require_block1_5") => {                                                       // | || [B.3] MT_06A    ||
                out.meta_require_block1_5 = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] MT_06B    ||
            }                                                                                                        // | || [B.3] MT_06E    ||
            ("metadata_pass_minimum", "pass_min_identity") => {                                                      // | || [B.3] MT_07A    ||
                out.meta_pass_min_identity = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] MT_07B    ||
            }                                                                                                        // | || [B.3] MT_07E    ||
            ("metadata_pass_minimum", "allow_minimal_skeleton") => {                                                 // | || [B.3] MT_08A    ||
                out.meta_allow_minimal_skeleton = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] MT_08B    ||
            }                                                                                                        // | || [B.3] MT_08E    ||
            ("metadata_pass_minimum", "minimal_max_tags") => {                                                       // | || [B.3] MT_09A    ||
                out.meta_minimal_max_tags = parse_usize_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] MT_09B    ||
            }                                                                                                        // | || [B.3] MT_09E    ||
            ("metadata_full_standard", "require_vault_140") => {                                                     // | || [B.3] MT_10A    ||
                out.meta_require_vault_140 = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] MT_10B    ||
            }                                                                                                        // | || [B.3] MT_10E    ||
            ("metadata_full_standard", "require_dual_witness") => {                                                  // | || [B.3] MT_11A    ||
                out.meta_require_dual_witness = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.3] MT_11B    ||
            }                                                                                                        // | || [B.3] MT_11E    ||
            ("metadata_full_standard", "require_web_echo" | "require_third_key") => {                                // | || [B.3] MT_12A    ||
                out.meta_require_block5_web_echo = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.3] MT_12B    ||
            }                                                                                                        // | || [B.3] MT_12E    ||
            ("metadata_full_standard", "require_index_m0") => {                                                      // | || [B.3] MT_13A    ||
                out.meta_require_index_m0 = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] MT_13B    ||
            }                                                                                                        // | || [B.3] MT_13E    ||
            ("metadata_full_standard", "require_flow_arrow") => {                                                    // | || [B.3] MT_14A    ||
                out.meta_require_flow_arrow = parse_bool_field(expect_scalar(v, k)?, k)?;                            // | || [B.3] MT_14B    ||
            }                                                                                                        // | || [B.3] MT_14E    ||
            ("metadata_full_standard", "require_metadata_contract") => {                                             // | || [B.3] MT_15A    ||
                out.meta_require_metadata_contract = parse_bool_field(expect_scalar(v, k)?, k)?;                     // | || [B.3] MT_15B    ||
            }                                                                                                        // | || [B.3] MT_15E    ||
            ("metadata_full_standard", "reject_bare_date") => {                                                      // | || [B.3] MT_16A    ||
                out.meta_reject_bare_date = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] MT_16B    ||
            }                                                                                                        // | || [B.3] MT_16E    ||
            ("metadata_full_standard", "standard_modules") => {                                                      // | || [B.3] MT_17A    ||
                out.meta_standard_modules = expect_list(v, k)?;                                                      // | || [B.3] MT_17B    ||
            }                                                                                                        // | || [B.3] MT_17E    ||
            ("metadata_full_standard", "z_markers") => out.meta_z_markers = expect_list(v, k)?,                      // | || [B.3] MT_18     ||
            ("metadata_full_standard", "m1_id_tags" | "m1_header_tags") => {                                         // | || [B.3] MT_19A    ||
                out.meta_m1_id_tags = expect_list(v, k)?;                                                            // | || [B.3] MT_19B    ||
            }                                                                                                        // | || [B.3] MT_19E    ||
            ("metadata_full_standard", "m2_ver_tags" | "m2_id_tags") => {                                            // | || [B.3] MT_20A    ||
                out.meta_m2_ver_tags = expect_list(v, k)?;                                                           // | || [B.3] MT_20B    ||
            }                                                                                                        // | || [B.3] MT_20E    ||
            ("metadata_full_standard", "m3_time_tags" | "m3_lifecycle_tags") => {                                    // | || [B.3] MT_21A    ||
                out.meta_m3_time_tags = expect_list(v, k)?;                                                          // | || [B.3] MT_21B    ||
            }                                                                                                        // | || [B.3] MT_21E    ||
            ("metadata_full_standard", "m4_sys_tags" | "m4_role_tags") => {                                          // | || [B.3] MT_22A    ||
                out.meta_m4_sys_tags = expect_list(v, k)?;                                                           // | || [B.3] MT_22B    ||
            }                                                                                                        // | || [B.3] MT_22E    ||
            ("metadata_full_standard", "m5_seam_tags" | "m5_chassis_tags") => {                                      // | || [B.3] MT_23A    ||
                out.meta_m5_seam_tags = expect_list(v, k)?;                                                          // | || [B.3] MT_23B    ||
            }                                                                                                        // | || [B.3] MT_23E    ||
            ("metadata_full_standard", "m6_kjv_tags" | "m6_seam_tags") => {                                          // | || [B.3] MT_24A    ||
                out.meta_m6_kjv_tags = expect_list(v, k)?;                                                           // | || [B.3] MT_24B    ||
            }                                                                                                        // | || [B.3] MT_24E    ||
            ("metadata_full_standard", "m7_seal_tags") => {                                                          // | || [B.3] MT_25A    ||
                out.meta_m7_seal_tags = expect_list(v, k)?;                                                          // | || [B.3] MT_25B    ||
            }                                                                                                        // | || [B.3] MT_25E    ||
            ("metadata_full_standard", "meta_c_archetypes") => {                                                     // | || [B.3] MT_26A    ||
                out.meta_c_archetypes = expect_list(v, k)?;                                                          // | || [B.3] MT_26B    ||
            }                                                                                                        // | || [B.3] MT_26E    ||
            ("metadata_full_standard", "meta_c_qualifiers") => {                                                     // | || [B.3] MT_27A    ||
                out.meta_c_qualifiers = expect_list(v, k)?;                                                          // | || [B.3] MT_27B    ||
            }                                                                                                        // | || [B.3] MT_27E    ||
            ("metadata_full_standard", "meta_rust_archetypes") => {                                                  // | || [B.3] MT_28A    ||
                out.meta_rust_archetypes = expect_list(v, k)?;                                                       // | || [B.3] MT_28B    ||
            }                                                                                                        // | || [B.3] MT_28E    ||
            ("metadata_full_standard", "meta_rust_qualifiers") => {                                                  // | || [B.3] MT_29A    ||
                out.meta_rust_qualifiers = expect_list(v, k)?;                                                       // | || [B.3] MT_29B    ||
            }                                                                                                        // | || [B.3] MT_29E    ||
            ("metadata_full_standard", "meta_go_archetypes") => {                                                    // | || [B.3] MT_30A    ||
                out.meta_go_archetypes = expect_list(v, k)?;                                                         // | || [B.3] MT_30B    ||
            }                                                                                                        // | || [B.3] MT_30E    ||
            ("metadata_full_standard", "meta_go_qualifiers") => {                                                    // | || [B.3] MT_31A    ||
                out.meta_go_qualifiers = expect_list(v, k)?;                                                         // | || [B.3] MT_31B    ||
            }                                                                                                        // | || [B.3] MT_31E    ||
            _ => {}                                                                                                  // | || [B.3] MT_OT     ||
        }                                                                                                            // | || [B.3] MT_ME     ||
    }                                                                                                                // | || [B.3] MT_LE     ||
    Ok(())                                                                                                           // | || [B.3] MT_OK     ||
}                                                                                                                    // | || [B.3] FN_MTE    ||
/**
 * Parses `opening_standard.toml` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `opening_standard.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 2 opening conformance fields.
 *
 * # Returns
 * `Ok(())` when all recognized Block 2 tier, gate, posture, and class rules parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8, unclosed arrays, or integer/boolean conversion errors.
 *
 * # Panics & Invariants
 * - Never panics; maps dotted subclass aliases cleanly into shared `RuleSet` subclass lists.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: surfaced on UTF-8, array, or scalar failures.
 */                                                                                                                  // | || [B.3] DOC_OP    ||
pub fn parse_opening_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                            // | || [B.3] FN_OP     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.3] OP_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.3] OP_K      ||
        let v = &entry.val;                                                                                          // | || [B.3] OP_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.3] OP_M      ||
            ("opening_tiers", "open_tier_failed") => {                                                               // | || [B.3] OP_01A    ||
                out.open_tier_failed = expect_scalar(v, k)?.to_string();                                             // | || [B.3] OP_01B    ||
            }                                                                                                        // | || [B.3] OP_01E    ||
            ("opening_tiers", "open_tier_outdated") => {                                                             // | || [B.3] OP_02A    ||
                out.open_tier_outdated = expect_scalar(v, k)?.to_string();                                           // | || [B.3] OP_02B    ||
            }                                                                                                        // | || [B.3] OP_02E    ||
            ("opening_tiers", "open_tier_minimal") => {                                                              // | || [B.3] OP_03A    ||
                out.open_tier_minimal = expect_scalar(v, k)?.to_string();                                            // | || [B.3] OP_03B    ||
            }                                                                                                        // | || [B.3] OP_03E    ||
            ("opening_tiers", "open_tier_standard") => {                                                             // | || [B.3] OP_04A    ||
                out.open_tier_standard = expect_scalar(v, k)?.to_string();                                           // | || [B.3] OP_04B    ||
            }                                                                                                        // | || [B.3] OP_04E    ||
            ("opening_pass_minimum", "open_require_block2") => {                                                     // | || [B.3] OP_05A    ||
                out.open_require_block2 = parse_bool_field(expect_scalar(v, k)?, k)?;                                // | || [B.3] OP_05B    ||
            }                                                                                                        // | || [B.3] OP_05E    ||
            ("opening_pass_minimum", "open_require_vestibule_140") => {                                              // | || [B.3] OP_06A    ||
                out.open_require_vestibule_140 = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.3] OP_06B    ||
            }                                                                                                        // | || [B.3] OP_06E    ||
            ("opening_pass_minimum", "open_forbid_orphan_preamble") => {                                             // | || [B.3] OP_07A    ||
                out.open_forbid_orphan_preamble = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] OP_07B    ||
            }                                                                                                        // | || [B.3] OP_07E    ||
            ("opening_pass_minimum", "open_allow_minimal_skeleton") => {                                             // | || [B.3] OP_08A    ||
                out.open_allow_minimal_skeleton = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] OP_08B    ||
            }                                                                                                        // | || [B.3] OP_08E    ||
            ("opening_full_standard", "open_require_index_o0") => {                                                  // | || [B.3] OP_09A    ||
                out.open_require_index_o0 = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] OP_09B    ||
            }                                                                                                        // | || [B.3] OP_09E    ||
            ("opening_full_standard", "open_require_flow_gate") => {                                                 // | || [B.3] OP_10A    ||
                out.open_require_flow_gate = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] OP_10B    ||
            }                                                                                                        // | || [B.3] OP_10E    ||
            ("opening_full_standard", "open_require_dual_audience") => {                                             // | || [B.3] OP_11A    ||
                out.open_require_dual_audience = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.3] OP_11B    ||
            }                                                                                                        // | || [B.3] OP_11E    ||
            ("opening_full_standard", "open_require_intake_posture") => {                                            // | || [B.3] OP_12A    ||
                out.open_require_intake_posture = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] OP_12B    ||
            }                                                                                                        // | || [B.3] OP_12E    ||
            ("opening_full_standard", "open_require_posture_honesty") => {                                           // | || [B.3] OP_13A    ||
                out.open_require_posture_honesty = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.3] OP_13B    ||
            }                                                                                                        // | || [B.3] OP_13E    ||
            ("opening_full_standard", "open_require_room_doc") => {                                                  // | || [B.3] OP_14A    ||
                out.open_require_room_doc = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] OP_14B    ||
            }                                                                                                        // | || [B.3] OP_14E    ||
            ("opening_full_standard", "open_allow_subrooms") => {                                                    // | || [B.3] OP_15A    ||
                out.open_allow_subrooms = parse_bool_field(expect_scalar(v, k)?, k)?;                                // | || [B.3] OP_15B    ||
            }                                                                                                        // | || [B.3] OP_15E    ||
            ("opening_full_standard", "open_standard_chambers") => {                                                 // | || [B.3] OP_16A    ||
                out.open_standard_chambers = expect_list(v, k)?;                                                     // | || [B.3] OP_16B    ||
            }                                                                                                        // | || [B.3] OP_16E    ||
            ("opening_full_standard", "open_vestibule_markers") => {                                                 // | || [B.3] OP_17A    ||
                out.open_vestibule_markers = expect_list(v, k)?;                                                     // | || [B.3] OP_17B    ||
            }                                                                                                        // | || [B.3] OP_17E    ||
            ("opening_full_standard", "open_posture_keys") => {                                                      // | || [B.3] OP_18A    ||
                out.open_posture_keys = expect_list(v, k)?;                                                          // | || [B.3] OP_18B    ||
            }                                                                                                        // | || [B.3] OP_18E    ||
            ("opening_full_standard", "open_toml_classes") => {                                                      // | || [B.3] OP_19A    ||
                out.open_toml_classes = expect_list(v, k)?;                                                          // | || [B.3] OP_19B    ||
            }                                                                                                        // | || [B.3] OP_19E    ||
            ("opening_full_standard", "open_toml_subclasses") => {                                                   // | || [B.3] OP_20A    ||
                out.open_toml_subclasses = expect_list(v, k)?;                                                       // | || [B.3] OP_20B    ||
            }                                                                                                        // | || [B.3] OP_20E    ||
            ("opening_full_standard", "open_cargo_subclasses") => {                                                  // | || [B.3] OP_21A    ||
                out.open_cargo_subclasses = expect_list(v, k)?;                                                      // | || [B.3] OP_21B    ||
            }                                                                                                        // | || [B.3] OP_21E    ||
            ("opening_full_standard", "open_slate_classes") => {                                                     // | || [B.3] OP_22A    ||
                out.open_slate_classes = expect_list(v, k)?;                                                         // | || [B.3] OP_22B    ||
            }                                                                                                        // | || [B.3] OP_22E    ||
            ("opening_full_standard", "open_slate_subclasses") => {                                                  // | || [B.3] OP_23A    ||
                out.open_slate_subclasses = expect_list(v, k)?;                                                      // | || [B.3] OP_23B    ||
            }                                                                                                        // | || [B.3] OP_23E    ||
            ("opening_full_standard", "open_cmake_classes") => {                                                     // | || [B.3] OP_24A    ||
                out.open_cmake_classes = expect_list(v, k)?;                                                         // | || [B.3] OP_24B    ||
            }                                                                                                        // | || [B.3] OP_24E    ||
            ("opening_full_standard", "open_c_classes") => out.open_c_classes = expect_list(v, k)?,                  // | || [B.3] OP_25     ||
            ("opening_full_standard", "open_c_subclasses" | "c_subclasses") => {                                     // | || [B.3] OP_26A    ||
                out.c_subclasses = expect_list(v, k)?;                                                               // | || [B.3] OP_26B    ||
            }                                                                                                        // | || [B.3] OP_26E    ||
            ("opening_full_standard", "open_rust_classes") => {                                                      // | || [B.3] OP_27A    ||
                out.open_rust_classes = expect_list(v, k)?;                                                          // | || [B.3] OP_27B    ||
            }                                                                                                        // | || [B.3] OP_27E    ||
            ("opening_full_standard", "open_rust_subclasses" | "rust_subclasses") => {                               // | || [B.3] OP_28A    ||
                out.rust_subclasses = expect_list(v, k)?;                                                            // | || [B.3] OP_28B    ||
            }                                                                                                        // | || [B.3] OP_28E    ||
            ("opening_full_standard", "open_go_classes") => {                                                        // | || [B.3] OP_29A    ||
                out.open_go_classes = expect_list(v, k)?;                                                            // | || [B.3] OP_29B    ||
            }                                                                                                        // | || [B.3] OP_29E    ||
            ("opening_full_standard", "open_go_subclasses" | "go_subclasses") => {                                   // | || [B.3] OP_30A    ||
                out.go_subclasses = expect_list(v, k)?;                                                              // | || [B.3] OP_30B    ||
            }                                                                                                        // | || [B.3] OP_30E    ||
            ("opening_full_standard", "open_makefile_classes") => {                                                  // | || [B.3] OP_31A    ||
                out.open_makefile_classes = expect_list(v, k)?;                                                      // | || [B.3] OP_31B    ||
            }                                                                                                        // | || [B.3] OP_31E    ||
            ("opening_full_standard", "open_makefile_subclasses" | "makefile_subclasses") => {                       // | || [B.3] OP_32A    ||
                out.makefile_subclasses = expect_list(v, k)?;                                                        // | || [B.3] OP_32B    ||
            }                                                                                                        // | || [B.3] OP_32E    ||
            _ => {}                                                                                                  // | || [B.3] OP_OT     ||
        }                                                                                                            // | || [B.3] OP_ME     ||
    }                                                                                                                // | || [B.3] OP_LE     ||
    Ok(())                                                                                                           // | || [B.3] OP_OK     ||
}                                                                                                                    // | || [B.3] FN_OPE    ||
/**
 * Parses `body_standard.toml` bytes into `out` [`RuleSet`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `body_standard.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 3 body conformance fields.
 *
 * # Returns
 * `Ok(())` when all recognized Block 3 tier, gate, archetype, and class rules parse cleanly.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8, unclosed arrays, or integer/boolean conversion errors.
 *
 * # Panics & Invariants
 * - Never panics; preserves exact key order across `body_contract_keys` and language classes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: surfaced on UTF-8, array, or scalar failures.
 */                                                                                                                  // | || [B.3] DOC_BD    ||
pub fn parse_body_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                               // | || [B.3] FN_BD     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.3] BD_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.3] BD_K      ||
        let v = &entry.val;                                                                                          // | || [B.3] BD_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.3] BD_M      ||
            ("body_tiers", "body_tier_failed") => {                                                                  // | || [B.3] BD_01A    ||
                out.body_tier_failed = expect_scalar(v, k)?.to_string();                                             // | || [B.3] BD_01B    ||
            }                                                                                                        // | || [B.3] BD_01E    ||
            ("body_tiers", "body_tier_outdated") => {                                                                // | || [B.3] BD_02A    ||
                out.body_tier_outdated = expect_scalar(v, k)?.to_string();                                           // | || [B.3] BD_02B    ||
            }                                                                                                        // | || [B.3] BD_02E    ||
            ("body_tiers", "body_tier_minimal") => {                                                                 // | || [B.3] BD_03A    ||
                out.body_tier_minimal = expect_scalar(v, k)?.to_string();                                            // | || [B.3] BD_03B    ||
            }                                                                                                        // | || [B.3] BD_03E    ||
            ("body_tiers", "body_tier_standard") => {                                                                // | || [B.3] BD_04A    ||
                out.body_tier_standard = expect_scalar(v, k)?.to_string();                                           // | || [B.3] BD_04B    ||
            }                                                                                                        // | || [B.3] BD_04E    ||
            ("body_pass_minimum", "body_require_block3") => {                                                        // | || [B.3] BD_05A    ||
                out.body_require_block3 = parse_bool_field(expect_scalar(v, k)?, k)?;                                // | || [B.3] BD_05B    ||
            }                                                                                                        // | || [B.3] BD_05E    ||
            ("body_pass_minimum", "body_require_frame_140") => {                                                     // | || [B.3] BD_06A    ||
                out.body_require_frame_140 = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] BD_06B    ||
            }                                                                                                        // | || [B.3] BD_06E    ||
            ("body_pass_minimum", "body_require_org_chart") => {                                                     // | || [B.3] BD_07A    ||
                out.body_require_org_chart = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] BD_07B    ||
            }                                                                                                        // | || [B.3] BD_07E    ||
            ("body_pass_minimum", "body_require_non_empty") => {                                                     // | || [B.3] BD_08A    ||
                out.body_require_non_empty = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] BD_08B    ||
            }                                                                                                        // | || [B.3] BD_08E    ||
            ("body_pass_minimum", "body_allow_minimal_skeleton") => {                                                // | || [B.3] BD_09A    ||
                out.body_allow_minimal_skeleton = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] BD_09B    ||
            }                                                                                                        // | || [B.3] BD_09E    ||
            ("body_full_standard", "body_require_flow_gate") => {                                                    // | || [B.3] BD_10A    ||
                out.body_require_flow_gate = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] BD_10B    ||
            }                                                                                                        // | || [B.3] BD_10E    ||
            ("body_full_standard", "body_require_dual_audience") => {                                                // | || [B.3] BD_11A    ||
                out.body_require_dual_audience = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.3] BD_11B    ||
            }                                                                                                        // | || [B.3] BD_11E    ||
            ("body_full_standard", "body_require_colocated_doc") => {                                                // | || [B.3] BD_12A    ||
                out.body_require_colocated_doc = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.3] BD_12B    ||
            }                                                                                                        // | || [B.3] BD_12E    ||
            ("body_full_standard", "body_require_subsections") => {                                                  // | || [B.3] BD_13A    ||
                out.body_require_subsections = parse_bool_field(expect_scalar(v, k)?, k)?;                           // | || [B.3] BD_13B    ||
            }                                                                                                        // | || [B.3] BD_13E    ||
            ("body_full_standard", "body_require_contract") => {                                                     // | || [B.3] BD_14A    ||
                out.body_require_contract = parse_bool_field(expect_scalar(v, k)?, k)?;                              // | || [B.3] BD_14B    ||
            }                                                                                                        // | || [B.3] BD_14E    ||
            ("body_full_standard", "body_require_contract_honesty") => {                                             // | || [B.3] BD_15A    ||
                out.body_require_contract_honesty = parse_bool_field(expect_scalar(v, k)?, k)?;                      // | || [B.3] BD_15B    ||
            }                                                                                                        // | || [B.3] BD_15E    ||
            ("body_full_standard", "body_forbid_block_leakage") => {                                                 // | || [B.3] BD_16A    ||
                out.body_forbid_block_leakage = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.3] BD_16B    ||
            }                                                                                                        // | || [B.3] BD_16E    ||
            ("body_full_standard", "body_archetypes") => out.body_archetypes = expect_list(v, k)?,                   // | || [B.3] BD_17     ||
            ("body_full_standard", "body_flow_markers") => {                                                         // | || [B.3] BD_18A    ||
                out.body_flow_markers = expect_list(v, k)?;                                                          // | || [B.3] BD_18B    ||
            }                                                                                                        // | || [B.3] BD_18E    ||
            ("body_full_standard", "body_toml_classes") => {                                                         // | || [B.3] BD_19A    ||
                out.body_toml_classes = expect_list(v, k)?;                                                          // | || [B.3] BD_19B    ||
            }                                                                                                        // | || [B.3] BD_19E    ||
            ("body_full_standard", "body_toml_subclasses") => {                                                      // | || [B.3] BD_20A    ||
                out.body_toml_subclasses = expect_list(v, k)?;                                                       // | || [B.3] BD_20B    ||
            }                                                                                                        // | || [B.3] BD_20E    ||
            ("body_full_standard", "body_cargo_subclasses") => {                                                     // | || [B.3] BD_21A    ||
                out.body_cargo_subclasses = expect_list(v, k)?;                                                      // | || [B.3] BD_21B    ||
            }                                                                                                        // | || [B.3] BD_21E    ||
            ("body_full_standard", "body_slate_classes") => {                                                        // | || [B.3] BD_22A    ||
                out.body_slate_classes = expect_list(v, k)?;                                                         // | || [B.3] BD_22B    ||
            }                                                                                                        // | || [B.3] BD_22E    ||
            ("body_full_standard", "body_slate_subclasses") => {                                                     // | || [B.3] BD_23A    ||
                out.body_slate_subclasses = expect_list(v, k)?;                                                      // | || [B.3] BD_23B    ||
            }                                                                                                        // | || [B.3] BD_23E    ||
            ("body_full_standard", "body_cmake_classes") => {                                                        // | || [B.3] BD_24A    ||
                out.body_cmake_classes = expect_list(v, k)?;                                                         // | || [B.3] BD_24B    ||
            }                                                                                                        // | || [B.3] BD_24E    ||
            ("body_full_standard", "body_c_classes") => out.body_c_classes = expect_list(v, k)?,                     // | || [B.3] BD_25     ||
            ("body_full_standard", "body_c_subclasses" | "c_subclasses") => {                                        // | || [B.3] BD_26A    ||
                out.c_subclasses = expect_list(v, k)?;                                                               // | || [B.3] BD_26B    ||
            }                                                                                                        // | || [B.3] BD_26E    ||
            ("body_full_standard", "body_rust_classes") => {                                                         // | || [B.3] BD_27A    ||
                out.body_rust_classes = expect_list(v, k)?;                                                          // | || [B.3] BD_27B    ||
            }                                                                                                        // | || [B.3] BD_27E    ||
            ("body_full_standard", "body_rust_subclasses" | "rust_subclasses") => {                                  // | || [B.3] BD_28A    ||
                out.rust_subclasses = expect_list(v, k)?;                                                            // | || [B.3] BD_28B    ||
            }                                                                                                        // | || [B.3] BD_28E    ||
            ("body_full_standard", "body_go_classes") => out.body_go_classes = expect_list(v, k)?,                   // | || [B.3] BD_29     ||
            ("body_full_standard", "body_go_subclasses" | "go_subclasses") => {                                      // | || [B.3] BD_30A    ||
                out.go_subclasses = expect_list(v, k)?;                                                              // | || [B.3] BD_30B    ||
            }                                                                                                        // | || [B.3] BD_30E    ||
            ("body_full_standard", "body_makefile_classes") => {                                                     // | || [B.3] BD_31A    ||
                out.body_makefile_classes = expect_list(v, k)?;                                                      // | || [B.3] BD_31B    ||
            }                                                                                                        // | || [B.3] BD_31E    ||
            ("body_full_standard", "body_makefile_subclasses" | "makefile_subclasses") => {                          // | || [B.3] BD_32A    ||
                out.makefile_subclasses = expect_list(v, k)?;                                                        // | || [B.3] BD_32B    ||
            }                                                                                                        // | || [B.3] BD_32E    ||
            ("body_full_standard", "body_contract_keys") => {                                                        // | || [B.3] BD_33A    ||
                out.body_contract_keys = expect_list(v, k)?;                                                         // | || [B.3] BD_33B    ||
            }                                                                                                        // | || [B.3] BD_33E    ||
            _ => {}                                                                                                  // | || [B.3] BD_OT     ||
        }                                                                                                            // | || [B.3] BD_ME     ||
    }                                                                                                                // | || [B.3] BD_LE     ||
    Ok(())                                                                                                           // | || [B.3] BD_OK     ||
}                                                                                                                    // | || [B.3] FN_BDE    ||
/**
 * Parses `audit_standard.toml` into `out` [`RuleSet`], rejecting unknown keys strictly.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `audit_standard.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 4 audit conformance fields.
 *
 * # Returns
 * `Ok(())` when every non-metadata entry matches a recognized Block 4 rule field.
 *
 * # Errors
 * Returns `Err(String)` on UTF-8, array, scalar errors, or any unknown `[section].key` entry.
 *
 * # Panics & Invariants
 * - Never panics; permits `[schema]`, `[audit.*]`, and `[closing.*]` metadata tables only.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: UTF-8, array, or scalar conversion failures.
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: unknown `[section].key` rejected.
 */                                                                                                                  // | || [B.3] DOC_AU    ||
pub fn parse_audit_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                              // | || [B.3] FN_AU     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.3] AU_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.3] AU_K      ||
        let v = &entry.val;                                                                                          // | || [B.3] AU_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.3] AU_M      ||
            ("schema", _) => {}                                                                                      // | || [B.3] AU_S0     ||
            (tbl, _) if tbl.starts_with("closing.") || tbl.starts_with("audit.") => {}                               // | || [B.3] AU_S1     ||
            ("audit_tiers", "audit_tier_failed") => {                                                                // | || [B.3] AU_01A    ||
                out.audit_tier_failed = expect_scalar(v, k)?.to_string();                                            // | || [B.3] AU_01B    ||
            }                                                                                                        // | || [B.3] AU_01E    ||
            ("audit_tiers", "audit_tier_outdated") => {                                                              // | || [B.3] AU_02A    ||
                out.audit_tier_outdated = expect_scalar(v, k)?.to_string();                                          // | || [B.3] AU_02B    ||
            }                                                                                                        // | || [B.3] AU_02E    ||
            ("audit_tiers", "audit_tier_minimal") => {                                                               // | || [B.3] AU_03A    ||
                out.audit_tier_minimal = expect_scalar(v, k)?.to_string();                                           // | || [B.3] AU_03B    ||
            }                                                                                                        // | || [B.3] AU_03E    ||
            ("audit_tiers", "audit_tier_standard") => {                                                              // | || [B.3] AU_04A    ||
                out.audit_tier_standard = expect_scalar(v, k)?.to_string();                                          // | || [B.3] AU_04B    ||
            }                                                                                                        // | || [B.3] AU_04E    ||
            ("audit_pass_minimum", "audit_require_block4") => {                                                      // | || [B.3] AU_05A    ||
                out.audit_require_block4 = parse_bool_field(expect_scalar(v, k)?, k)?;                               // | || [B.3] AU_05B    ||
            }                                                                                                        // | || [B.3] AU_05E    ||
            ("audit_pass_minimum", "audit_require_frame_140") => {                                                   // | || [B.3] AU_06A    ||
                out.audit_require_frame_140 = parse_bool_field(expect_scalar(v, k)?, k)?;                            // | || [B.3] AU_06B    ||
            }                                                                                                        // | || [B.3] AU_06E    ||
            ("audit_pass_minimum", "audit_require_qa_map") => {                                                      // | || [B.3] AU_07A    ||
                out.audit_require_qa_map = parse_bool_field(expect_scalar(v, k)?, k)?;                               // | || [B.3] AU_07B    ||
            }                                                                                                        // | || [B.3] AU_07E    ||
            ("audit_pass_minimum", "audit_require_non_empty") => {                                                   // | || [B.3] AU_08A    ||
                out.audit_require_non_empty = parse_bool_field(expect_scalar(v, k)?, k)?;                            // | || [B.3] AU_08B    ||
            }                                                                                                        // | || [B.3] AU_08E    ||
            ("audit_pass_minimum", "audit_allow_minimal_skeleton") => {                                              // | || [B.3] AU_09A    ||
                out.audit_allow_minimal_skeleton = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.3] AU_09B    ||
            }                                                                                                        // | || [B.3] AU_09E    ||
            ("audit_full_standard", "audit_require_flow_gate") => {                                                  // | || [B.3] AU_10A    ||
                out.audit_require_flow_gate = parse_bool_field(expect_scalar(v, k)?, k)?;                            // | || [B.3] AU_10B    ||
            }                                                                                                        // | || [B.3] AU_10E    ||
            ("audit_full_standard", "audit_require_dual_audience") => {                                              // | || [B.3] AU_11A    ||
                out.audit_require_dual_audience = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] AU_11B    ||
            }                                                                                                        // | || [B.3] AU_11E    ||
            ("audit_full_standard", "audit_require_contract") => {                                                   // | || [B.3] AU_12A    ||
                out.audit_require_contract = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] AU_12B    ||
            }                                                                                                        // | || [B.3] AU_12E    ||
            ("audit_full_standard", "audit_require_contract_honesty") => {                                           // | || [B.3] AU_13A    ||
                out.audit_require_contract_honesty = parse_bool_field(expect_scalar(v, k)?, k)?;                     // | || [B.3] AU_13B    ||
            }                                                                                                        // | || [B.3] AU_13E    ||
            ("audit_full_standard", "audit_forbid_block_leakage") => {                                               // | || [B.3] AU_14A    ||
                out.audit_forbid_block_leakage = parse_bool_field(expect_scalar(v, k)?, k)?;                         // | || [B.3] AU_14B    ||
            }                                                                                                        // | || [B.3] AU_14E    ||
            ("audit_full_standard", "audit_require_non_destructive") => {                                            // | || [B.3] AU_15A    ||
                out.audit_require_non_destructive = parse_bool_field(expect_scalar(v, k)?, k)?;                      // | || [B.3] AU_15B    ||
            }                                                                                                        // | || [B.3] AU_15E    ||
            ("audit_full_standard", "audit_room_classes") => {                                                       // | || [B.3] AU_16A    ||
                out.audit_room_classes = expect_list(v, k)?;                                                         // | || [B.3] AU_16B    ||
            }                                                                                                        // | || [B.3] AU_16E    ||
            ("audit_full_standard", "audit_flow_markers") => {                                                       // | || [B.3] AU_17A    ||
                out.audit_flow_markers = expect_list(v, k)?;                                                         // | || [B.3] AU_17B    ||
            }                                                                                                        // | || [B.3] AU_17E    ||
            ("audit_full_standard", "audit_toml_classes") => {                                                       // | || [B.3] AU_18A    ||
                out.audit_toml_classes = expect_list(v, k)?;                                                         // | || [B.3] AU_18B    ||
            }                                                                                                        // | || [B.3] AU_18E    ||
            ("audit_full_standard", "audit_toml_subclasses") => {                                                    // | || [B.3] AU_19A    ||
                out.audit_toml_subclasses = expect_list(v, k)?;                                                      // | || [B.3] AU_19B    ||
            }                                                                                                        // | || [B.3] AU_19E    ||
            ("audit_full_standard", "audit_cargo_subclasses") => {                                                   // | || [B.3] AU_20A    ||
                out.audit_cargo_subclasses = expect_list(v, k)?;                                                     // | || [B.3] AU_20B    ||
            }                                                                                                        // | || [B.3] AU_20E    ||
            ("audit_full_standard", "audit_slate_classes") => {                                                      // | || [B.3] AU_21A    ||
                out.audit_slate_classes = expect_list(v, k)?;                                                        // | || [B.3] AU_21B    ||
            }                                                                                                        // | || [B.3] AU_21E    ||
            ("audit_full_standard", "audit_slate_subclasses") => {                                                   // | || [B.3] AU_22A    ||
                out.audit_slate_subclasses = expect_list(v, k)?;                                                     // | || [B.3] AU_22B    ||
            }                                                                                                        // | || [B.3] AU_22E    ||
            ("audit_full_standard", "audit_cmake_classes") => {                                                      // | || [B.3] AU_23A    ||
                out.audit_cmake_classes = expect_list(v, k)?;                                                        // | || [B.3] AU_23B    ||
            }                                                                                                        // | || [B.3] AU_23E    ||
            ("audit_full_standard", "audit_c_classes") => out.audit_c_classes = expect_list(v, k)?,                  // | || [B.3] AU_24     ||
            ("audit_full_standard", "audit_c_subclasses" | "c_subclasses") => {                                      // | || [B.3] AU_25A    ||
                out.c_subclasses = expect_list(v, k)?;                                                               // | || [B.3] AU_25B    ||
            }                                                                                                        // | || [B.3] AU_25E    ||
            ("audit_full_standard", "audit_c_archetypes") => {                                                       // | || [B.3] AU_26A    ||
                out.audit_c_archetypes = expect_list(v, k)?;                                                         // | || [B.3] AU_26B    ||
            }                                                                                                        // | || [B.3] AU_26E    ||
            ("audit_full_standard", "audit_rust_classes") => {                                                       // | || [B.3] AU_27A    ||
                out.audit_rust_classes = expect_list(v, k)?;                                                         // | || [B.3] AU_27B    ||
            }                                                                                                        // | || [B.3] AU_27E    ||
            ("audit_full_standard", "audit_rust_subclasses" | "rust_subclasses") => {                                // | || [B.3] AU_28A    ||
                out.rust_subclasses = expect_list(v, k)?;                                                            // | || [B.3] AU_28B    ||
            }                                                                                                        // | || [B.3] AU_28E    ||
            ("audit_full_standard", "audit_rust_archetypes") => {                                                    // | || [B.3] AU_29A    ||
                out.audit_rust_archetypes = expect_list(v, k)?;                                                      // | || [B.3] AU_29B    ||
            }                                                                                                        // | || [B.3] AU_29E    ||
            ("audit_full_standard", "audit_go_classes") => {                                                         // | || [B.3] AU_30A    ||
                out.audit_go_classes = expect_list(v, k)?;                                                           // | || [B.3] AU_30B    ||
            }                                                                                                        // | || [B.3] AU_30E    ||
            ("audit_full_standard", "audit_go_subclasses" | "go_subclasses") => {                                    // | || [B.3] AU_31A    ||
                out.go_subclasses = expect_list(v, k)?;                                                              // | || [B.3] AU_31B    ||
            }                                                                                                        // | || [B.3] AU_31E    ||
            ("audit_full_standard", "audit_go_archetypes") => {                                                      // | || [B.3] AU_32A    ||
                out.audit_go_archetypes = expect_list(v, k)?;                                                        // | || [B.3] AU_32B    ||
            }                                                                                                        // | || [B.3] AU_32E    ||
            ("audit_full_standard", "audit_makefile_classes") => {                                                   // | || [B.3] AU_33A    ||
                out.audit_makefile_classes = expect_list(v, k)?;                                                     // | || [B.3] AU_33B    ||
            }                                                                                                        // | || [B.3] AU_33E    ||
            ("audit_full_standard", "audit_makefile_subclasses" | "makefile_subclasses") => {                        // | || [B.3] AU_34A    ||
                out.makefile_subclasses = expect_list(v, k)?;                                                        // | || [B.3] AU_34B    ||
            }                                                                                                        // | || [B.3] AU_34E    ||
            ("audit_full_standard", "audit_domain_tags") => {                                                        // | || [B.3] AU_35A    ||
                out.audit_domain_tags = expect_list(v, k)?;                                                          // | || [B.3] AU_35B    ||
            }                                                                                                        // | || [B.3] AU_35E    ||
            ("audit_full_standard", "audit_proof_sections") => {                                                     // | || [B.3] AU_36A    ||
                out.audit_proof_sections = expect_list(v, k)?;                                                       // | || [B.3] AU_36B    ||
            }                                                                                                        // | || [B.3] AU_36E    ||
            ("audit_full_standard", "audit_signal_states") => {                                                      // | || [B.3] AU_37A    ||
                out.audit_signal_states = expect_list(v, k)?;                                                        // | || [B.3] AU_37B    ||
            }                                                                                                        // | || [B.3] AU_37E    ||
            ("audit_full_standard", "audit_contract_keys") => {                                                      // | || [B.3] AU_38A    ||
                out.audit_contract_keys = expect_list(v, k)?;                                                        // | || [B.3] AU_38B    ||
            }                                                                                                        // | || [B.3] AU_38E    ||
            (tbl, _) => return Err(format!("unknown key [{tbl}].{k} in audit_standard.toml")),                       // | || [B.3] AU_UNK    ||
        }                                                                                                            // | || [B.3] AU_ME     ||
    }                                                                                                                // | || [B.3] AU_LE     ||
    Ok(())                                                                                                           // | || [B.3] AU_OK     ||
}                                                                                                                    // | || [B.3] FN_AUE    ||
/**
 * Parses `closing_standard.toml` into `out` [`RuleSet`], rejecting unknown keys strictly.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `closing_standard.toml`.
 * - `out`: Mutable [`RuleSet`] updated in place with Block 5 closing conformance fields.
 *
 * # Returns
 * `Ok(())` when every non-metadata entry matches a recognized Block 5 rule field.
 *
 * # Errors
 * Returns `Err(String)` on UTF-8, array, scalar errors, or any unknown `[section].key` entry.
 *
 * # Panics & Invariants
 * - Never panics; permits `[schema]`, `[audit.*]`, and `[closing.*]` metadata tables only.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0303 | Tryte5 244..251]`: UTF-8, array, or scalar conversion failures.
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: unknown `[section].key` rejected.
 */                                                                                                                  // | || [B.3] DOC_CL    ||
pub fn parse_closing_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {                            // | || [B.3] FN_CL     ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.3] CL_LP     ||
        let k = entry.key.as_str();                                                                                  // | || [B.3] CL_K      ||
        let v = &entry.val;                                                                                          // | || [B.3] CL_V      ||
        match (entry.section.as_str(), k) {                                                                          // | || [B.3] CL_M      ||
            (                                                                                                        // | || [B.3] CL_S0A    ||
                "schema"                                                                                             // | || [B.3] CL_S0B    ||
                | "closing.handoff"                                                                                  // | || [B.3] CL_S0C    ||
                | "closing.positions"                                                                                // | || [B.3] CL_S0D    ||
                | "closing.rails"                                                                                    // | || [B.3] CL_S0E    ||
                | "closing.seal",                                                                                    // | || [B.3] CL_S0F    ||
                _,                                                                                                   // | || [B.3] CL_S0G    ||
            ) => {}                                                                                                  // | || [B.3] CL_S0H    ||
            (tbl, _) if tbl.starts_with("audit.") => {}                                                              // | || [B.3] CL_S1     ||
            ("closing_tiers", "closing_tier_failed") => {                                                            // | || [B.3] CL_01A    ||
                out.closing_tier_failed = expect_scalar(v, k)?.to_string();                                          // | || [B.3] CL_01B    ||
            }                                                                                                        // | || [B.3] CL_01E    ||
            ("closing_tiers", "closing_tier_outdated") => {                                                          // | || [B.3] CL_02A    ||
                out.closing_tier_outdated = expect_scalar(v, k)?.to_string();                                        // | || [B.3] CL_02B    ||
            }                                                                                                        // | || [B.3] CL_02E    ||
            ("closing_tiers", "closing_tier_minimal") => {                                                           // | || [B.3] CL_03A    ||
                out.closing_tier_minimal = expect_scalar(v, k)?.to_string();                                         // | || [B.3] CL_03B    ||
            }                                                                                                        // | || [B.3] CL_03E    ||
            ("closing_tiers", "closing_tier_standard") => {                                                          // | || [B.3] CL_04A    ||
                out.closing_tier_standard = expect_scalar(v, k)?.to_string();                                        // | || [B.3] CL_04B    ||
            }                                                                                                        // | || [B.3] CL_04E    ||
            ("closing_pass_minimum", "closing_require_block5") => {                                                  // | || [B.3] CL_05A    ||
                out.closing_require_block5 = parse_bool_field(expect_scalar(v, k)?, k)?;                             // | || [B.3] CL_05B    ||
            }                                                                                                        // | || [B.3] CL_05E    ||
            ("closing_pass_minimum", "closing_require_frame_140") => {                                               // | || [B.3] CL_06A    ||
                out.closing_require_frame_140 = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.3] CL_06B    ||
            }                                                                                                        // | || [B.3] CL_06E    ||
            ("closing_pass_minimum", "closing_require_closing_map") => {                                             // | || [B.3] CL_07A    ||
                out.closing_require_closing_map = parse_bool_field(expect_scalar(v, k)?, k)?;                        // | || [B.3] CL_07B    ||
            }                                                                                                        // | || [B.3] CL_07E    ||
            ("closing_pass_minimum", "closing_require_non_empty") => {                                               // | || [B.3] CL_08A    ||
                out.closing_require_non_empty = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.3] CL_08B    ||
            }                                                                                                        // | || [B.3] CL_08E    ||
            ("closing_pass_minimum", "closing_allow_minimal_skeleton") => {                                          // | || [B.3] CL_09A    ||
                out.closing_allow_minimal_skeleton = parse_bool_field(expect_scalar(v, k)?, k)?;                     // | || [B.3] CL_09B    ||
            }                                                                                                        // | || [B.3] CL_09E    ||
            ("closing_full_standard", "closing_require_flow_gate") => {                                              // | || [B.3] CL_10A    ||
                out.closing_require_flow_gate = parse_bool_field(expect_scalar(v, k)?, k)?;                          // | || [B.3] CL_10B    ||
            }                                                                                                        // | || [B.3] CL_10E    ||
            ("closing_full_standard", "closing_require_dual_audience") => {                                          // | || [B.3] CL_11A    ||
                out.closing_require_dual_audience = parse_bool_field(expect_scalar(v, k)?, k)?;                      // | || [B.3] CL_11B    ||
            }                                                                                                        // | || [B.3] CL_11E    ||
            ("closing_full_standard", "closing_require_contract") => {                                               // | || [B.3] CL_12A    ||
                out.closing_require_contract = parse_bool_field(expect_scalar(v, k)?, k)?;                           // | || [B.3] CL_12B    ||
            }                                                                                                        // | || [B.3] CL_12E    ||
            ("closing_full_standard", "closing_require_contract_honesty") => {                                       // | || [B.3] CL_13A    ||
                out.closing_require_contract_honesty = parse_bool_field(expect_scalar(v, k)?, k)?;                   // | || [B.3] CL_13B    ||
            }                                                                                                        // | || [B.3] CL_13E    ||
            ("closing_full_standard", "closing_forbid_block_leakage") => {                                           // | || [B.3] CL_14A    ||
                out.closing_forbid_block_leakage = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.3] CL_14B    ||
            }                                                                                                        // | || [B.3] CL_14E    ||
            ("closing_full_standard", "closing_require_t4_positions") => {                                           // | || [B.3] CL_15A    ||
                out.closing_require_t4_positions = parse_bool_field(expect_scalar(v, k)?, k)?;                       // | || [B.3] CL_15B    ||
            }                                                                                                        // | || [B.3] CL_15E    ||
            ("closing_full_standard", "closing_flow_markers") => {                                                   // | || [B.3] CL_16A    ||
                out.closing_flow_markers = expect_list(v, k)?;                                                       // | || [B.3] CL_16B    ||
            }                                                                                                        // | || [B.3] CL_16E    ||
            ("closing_full_standard", "closing_contract_keys") => {                                                  // | || [B.3] CL_17A    ||
                out.closing_contract_keys = expect_list(v, k)?;                                                      // | || [B.3] CL_17B    ||
            }                                                                                                        // | || [B.3] CL_17E    ||
            ("closing_full_standard", "closing_toml_classes") => {                                                   // | || [B.3] CL_18A    ||
                out.closing_toml_classes = expect_list(v, k)?;                                                       // | || [B.3] CL_18B    ||
            }                                                                                                        // | || [B.3] CL_18E    ||
            ("closing_full_standard", "closing_toml_subclasses") => {                                                // | || [B.3] CL_19A    ||
                out.closing_toml_subclasses = expect_list(v, k)?;                                                    // | || [B.3] CL_19B    ||
            }                                                                                                        // | || [B.3] CL_19E    ||
            ("closing_full_standard", "closing_cargo_subclasses") => {                                               // | || [B.3] CL_20A    ||
                out.closing_cargo_subclasses = expect_list(v, k)?;                                                   // | || [B.3] CL_20B    ||
            }                                                                                                        // | || [B.3] CL_20E    ||
            ("closing_full_standard", "closing_slate_classes") => {                                                  // | || [B.3] CL_21A    ||
                out.closing_slate_classes = expect_list(v, k)?;                                                      // | || [B.3] CL_21B    ||
            }                                                                                                        // | || [B.3] CL_21E    ||
            ("closing_full_standard", "closing_slate_subclasses") => {                                               // | || [B.3] CL_22A    ||
                out.closing_slate_subclasses = expect_list(v, k)?;                                                   // | || [B.3] CL_22B    ||
            }                                                                                                        // | || [B.3] CL_22E    ||
            ("closing_full_standard", "closing_cmake_classes") => {                                                  // | || [B.3] CL_23A    ||
                out.closing_cmake_classes = expect_list(v, k)?;                                                      // | || [B.3] CL_23B    ||
            }                                                                                                        // | || [B.3] CL_23E    ||
            ("closing_full_standard", "closing_c_classes") => {                                                      // | || [B.3] CL_24A    ||
                out.closing_c_classes = expect_list(v, k)?;                                                          // | || [B.3] CL_24B    ||
            }                                                                                                        // | || [B.3] CL_24E    ||
            ("closing_full_standard", "closing_c_subclasses" | "c_subclasses") => {                                  // | || [B.3] CL_25A    ||
                out.c_subclasses = expect_list(v, k)?;                                                               // | || [B.3] CL_25B    ||
            }                                                                                                        // | || [B.3] CL_25E    ||
            ("closing_full_standard", "closing_c_archetypes") => {                                                   // | || [B.3] CL_26A    ||
                out.closing_c_archetypes = expect_list(v, k)?;                                                       // | || [B.3] CL_26B    ||
            }                                                                                                        // | || [B.3] CL_26E    ||
            ("closing_full_standard", "closing_c_roles") => {                                                        // | || [B.3] CL_27A    ||
                out.closing_c_roles = expect_list(v, k)?;                                                            // | || [B.3] CL_27B    ||
            }                                                                                                        // | || [B.3] CL_27E    ||
            ("closing_full_standard", "closing_c_lifecycles") => {                                                   // | || [B.3] CL_28A    ||
                out.closing_c_lifecycles = expect_list(v, k)?;                                                       // | || [B.3] CL_28B    ||
            }                                                                                                        // | || [B.3] CL_28E    ||
            ("closing_full_standard", "closing_rust_classes") => {                                                   // | || [B.3] CL_29A    ||
                out.closing_rust_classes = expect_list(v, k)?;                                                       // | || [B.3] CL_29B    ||
            }                                                                                                        // | || [B.3] CL_29E    ||
            ("closing_full_standard", "closing_rust_subclasses" | "rust_subclasses") => {                            // | || [B.3] CL_30A    ||
                out.rust_subclasses = expect_list(v, k)?;                                                            // | || [B.3] CL_30B    ||
            }                                                                                                        // | || [B.3] CL_30E    ||
            ("closing_full_standard", "closing_rust_archetypes") => {                                                // | || [B.3] CL_31A    ||
                out.closing_rust_archetypes = expect_list(v, k)?;                                                    // | || [B.3] CL_31B    ||
            }                                                                                                        // | || [B.3] CL_31E    ||
            ("closing_full_standard", "closing_rust_roles") => {                                                     // | || [B.3] CL_32A    ||
                out.closing_rust_roles = expect_list(v, k)?;                                                         // | || [B.3] CL_32B    ||
            }                                                                                                        // | || [B.3] CL_32E    ||
            ("closing_full_standard", "closing_rust_lifecycles") => {                                                // | || [B.3] CL_33A    ||
                out.closing_rust_lifecycles = expect_list(v, k)?;                                                    // | || [B.3] CL_33B    ||
            }                                                                                                        // | || [B.3] CL_33E    ||
            ("closing_full_standard", "closing_go_classes") => {                                                     // | || [B.3] CL_34A    ||
                out.closing_go_classes = expect_list(v, k)?;                                                         // | || [B.3] CL_34B    ||
            }                                                                                                        // | || [B.3] CL_34E    ||
            ("closing_full_standard", "closing_go_subclasses" | "go_subclasses") => {                                // | || [B.3] CL_35A    ||
                out.go_subclasses = expect_list(v, k)?;                                                              // | || [B.3] CL_35B    ||
            }                                                                                                        // | || [B.3] CL_35E    ||
            ("closing_full_standard", "closing_go_archetypes") => {                                                  // | || [B.3] CL_36A    ||
                out.closing_go_archetypes = expect_list(v, k)?;                                                      // | || [B.3] CL_36B    ||
            }                                                                                                        // | || [B.3] CL_36E    ||
            ("closing_full_standard", "closing_go_roles") => {                                                       // | || [B.3] CL_37A    ||
                out.closing_go_roles = expect_list(v, k)?;                                                           // | || [B.3] CL_37B    ||
            }                                                                                                        // | || [B.3] CL_37E    ||
            ("closing_full_standard", "closing_go_lifecycles") => {                                                  // | || [B.3] CL_38A    ||
                out.closing_go_lifecycles = expect_list(v, k)?;                                                      // | || [B.3] CL_38B    ||
            }                                                                                                        // | || [B.3] CL_38E    ||
            ("closing_full_standard", "closing_makefile_classes") => {                                               // | || [B.3] CL_39A    ||
                out.closing_makefile_classes = expect_list(v, k)?;                                                   // | || [B.3] CL_39B    ||
            }                                                                                                        // | || [B.3] CL_39E    ||
            ("closing_full_standard", "closing_makefile_subclasses" | "makefile_subclasses") => {                    // | || [B.3] CL_40A    ||
                out.makefile_subclasses = expect_list(v, k)?;                                                        // | || [B.3] CL_40B    ||
            }                                                                                                        // | || [B.3] CL_40E    ||
            (tbl, _) => return Err(format!("unknown key [{tbl}].{k} in closing_standard.toml")),                     // | || [B.3] CL_UNK    ||
        }                                                                                                            // | || [B.3] CL_ME     ||
    }                                                                                                                // | || [B.3] CL_LE     ||
    Ok(())                                                                                                           // | || [B.3] CL_OK     ||
}                                                                                                                    // | || [B.3] FN_CLE    ||
/**
 * Evaluates a raw TOML buffer onto `(TomlLoaderStatus, usize, Option<OmniDiagCode>)`.
 *
 * # Arguments
 * - `raw`: Raw input byte slice inspected for UTF-8 validity and TOML entries.
 *
 * # Returns
 * Tuple `(status, entry_count, diag_code)` classifying the buffer into quad-state T4 form.
 *
 * # Panics & Invariants
 * - Never panics; returns `Await` with count `0` for empty or comment-only valid UTF-8 buffers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 * - `[E-RULE-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed or unclosed array.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_toml_loader_status(raw: &[u8]) -> (TomlLoaderStatus, usize, Option<OmniDiagCode>) {                      // | || [B.3] FN_EV     ||
    if std::str::from_utf8(raw).is_err() {                                                                           // | || [B.3] EV_U0     ||
        return (TomlLoaderStatus::Rollback, 0, Some(DIAG_RULE_TOML_INVALID_UTF8));                                   // | || [B.3] EV_U1     ||
    }                                                                                                                // | || [B.3] EV_UE     ||
    match parse_toml_entries(raw) {                                                                                  // | || [B.3] EV_M0     ||
        Ok(list) if list.is_empty() => (TomlLoaderStatus::Await, 0, None),                                           // | || [B.3] EV_M1     ||
        Ok(list) => (TomlLoaderStatus::Proceed, list.len(), None),                                                   // | || [B.3] EV_M2     ||
        Err(_) => (TomlLoaderStatus::Rollback, 0, Some(DIAG_RULE_TOML_MALFORMED_ARRAY)),                             // | || [B.3] EV_M3     ||
    }                                                                                                              // ==| || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns all 7 human-readable `.toml` rule sheets into checked `RuleSet` fields cleanly.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Isolates quote-safe TOML scanning, radix parsing, inline-table expansion, and    : || [B.4] INTERMED  ||
// ||   :   all 7 `parse_*_toml` contract loaders cleanly away from `.tablet` twin loading and Track policy code.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4C (`0x04`) leaf consuming `common::strip_unquoted_hash`  : || [B.4] ENGINE    ||
// ||   :   and projecting every parse fault onto `E-RULE-0301..0304` Tryte5 diagnostic codes cleanly.                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [Z:+1] 4x4 FRACTAL QA | AUDIT --> CLOSING | Rung-4C TOML QA      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Audit Index & Rung-4C TOML Loader QA Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]-----------+ || [A.0] QA MAP    ||
// || | - [A.1]   [VERIFY]   Calipers    : 7 compile-time assertions (Rev 5, `0x04`, downward seals, 20B & 16B PODs).   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Self-Audit  : Non-destructive `toml_loader_self_audit` verifying headers, radices & 5-blk. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `toml_loader_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite covering arrays, faults & Proof Sheet. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `toml_loader_proof_sheet` (16B POD, 1x eval, `0x04` baton relay). | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & verified `@audit_contract` (`AUDIT --> CLOSING`).         | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Compile-Time Calipers & Downward Seal Locks | Z=0 STATIC ASSERTS ]----------------+ || [A.1] CALIPERS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x04`, `ERROR`/`COMMON`/`SCHEMA_SEALED`, 20B Card & 16B ProofSheet PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI shift or unsealed downward dependency breaks compilation before tests run.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` calipers + `toml_loader_static_proof`.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Baton & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Layout & Seal Locks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TOML_LOADER_REV == 5);                                                                         // | || [A.1] SA_REV    ||
const _: () = assert!(TOML_LOADER_BATON_BIT == 0x04);                                                                // | || [A.1] SA_BTN    ||
const _: () = assert!(ERROR_SEALED == 1);                                                                            // | || [A.1] SA_R1     ||
const _: () = assert!(COMMON_SEALED == 1);                                                                           // | || [A.1] SA_R2     ||
const _: () = assert!(SCHEMA_SEALED == 1);                                                                           // | || [A.1] SA_4A     ||
const _: () = assert!(core::mem::size_of::<TomlLoaderFlightCard>() == 20);                                           // | || [A.1] SA_FC20   ||
const _: () = assert!(core::mem::size_of::<TomlLoaderProofSheet>() == 16);                                         // ==| || [A.1] SA_PS16   ||
/**
 * Compile-time proof gate returning `true` when all static calipers for `rules::toml_loader` hold.
 *
 * # Arguments
 * - None; inspects Rev 5, baton `0x04`, and downward `ERROR`/`COMMON`/`SCHEMA` seal constants.
 *
 * # Returns
 * `true` iff every compile-time caliper for Rung-4C `rules::toml_loader` holds.
 *
 * # Panics & Invariants
 * - Pure `const fn`; never panics; matches the 7 Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped if `false`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn toml_loader_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    TOML_LOADER_REV == 5 && TOML_LOADER_BATON_BIT == 0x04 && ERROR_SEALED == 1                                       // | || [A.1] SP_1      ||
        && COMMON_SEALED == 1 && SCHEMA_SEALED == 1                                                                // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive TOML Loader Self-Audit | Z=0 SELF_AUDIT ]-----------------------+ || [A.2] SELF_AUD  ||
// || | DOC: WHAT - Verifies table headers, radix parsing (`0x`/`0b`/`0o`), multiline arrays & 5-block TOML parsers.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms zero-dep TOML parsing stays exact before disk parity runs in `rules::parity`.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory probe with zero disk I/O and zero global state mutation.                             | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory TOML Loader Self-Audit ([MIN/REQ]) ]------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Header, Radix, Array & Standard Contract Probes ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies table-header, radix, multiline array, and standard-rule TOML parsing invariants.
 *
 * # Arguments
 * - None; runs pure in-memory probes over header, radix (`0x`/`0b`), bool, and array parsers.
 *
 * # Returns
 * `Ok(())` when all Rung-4C TOML loader invariants pass cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-RULE-0304` or `E-RULE-0302` if any probe drifts.
 *
 * # Panics & Invariants
 * - Never panics; strictly non-destructive with zero filesystem I/O or global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0302 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: multiline array parse drifted.
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: static proof, header, or radix drifted.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn toml_loader_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !toml_loader_static_proof()                                                                                   // | || [A.2] SA_C0     ||
        || parse_toml_table_header("[rulers]") != Some("rulers")                                                     // | || [A.2] SA_C1     ||
        || parse_toml_table_header("[[array]]").is_some()                                                            // | || [A.2] SA_C2     ||
        || parse_usize_field("0x003F", "mask").ok() != Some(0x003F)                                                  // | || [A.2] SA_C3     ||
        || parse_usize_field("0b1010_0101", "bits").ok() != Some(0xA5)                                               // | || [A.2] SA_C4     ||
        || parse_bool_field("true", "flag").ok() != Some(true)                                                       // | || [A.2] SA_C5     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::toml_loader self-audit failed: header or radix drifted (E-RULE-0304)");                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    let sample = concat!(                                                                                            // | || [A.2] SA_SMP0   ||
        "[rulers]\nbanner_cols = 80\n[envelopes]\n",                                                                 // | || [A.2] SA_SMP1   ||
        "required_blocks = [\n  \"BLOCK 1:\",\n]\n",                                                                 // | || [A.2] SA_SMP2   ||
    )                                                                                                                // | || [A.2] SA_SMP3   ||
    .as_bytes();                                                                                                     // | || [A.2] SA_SMP    ||
    let mut parsed = RuleSet::builtin_rev5();                                                                        // | || [A.2] SA_OUT    ||
    if parse_structural_rulers_toml(sample, &mut parsed).is_err()                                                    // | || [A.2] SA_CHK1   ||
        || parsed.required_blocks.len() != 1                                                                         // | || [A.2] SA_CHK    ||
    {                                                                                                                // | || [A.2] SA_CB2    ||
        return Err("rules::toml_loader self-audit failed: multiline array drifted (E-RULE-0302)");                   // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `toml_loader_triad_gate` over `Option<&[u8]>` and pins 4-Signal Quad + O(1) `DAR_MAP`.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when loader self-audit breaks before releasing baton `0x04`.                  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `toml_loader_self_audit()` then evaluates raw bytes or returns `Proceed` on `None`.           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: TOML Loader Signal Triad Gate & DAR Map ([STD]) ]-------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::toml_loader` Signal Triad gate over an optional raw TOML slice.
 *
 * # Arguments
 * - `raw`: Optional raw TOML byte slice to evaluate after `toml_loader_self_audit` clears.
 *
 * # Returns
 * Quad-state [`TomlLoaderStatus`] (`Halt`, `Rollback`, `Await`, or `Proceed`).
 *
 * # Panics & Invariants
 * - Never panics; fails closed to `Halt` when `toml_loader_self_audit` fails.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0302 | Tryte5 244..251]`: UTF-8 or array fault yields `Rollback`.
 * - `[E-RULE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit failure yields `Halt`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn toml_loader_triad_gate(raw: Option<&[u8]>) -> TomlLoaderStatus {                                              // | || [A.3] FN_TG     ||
    if toml_loader_self_audit().is_err() {                                                                           // | || [A.3] TG_SA     ||
        return TomlLoaderStatus::Halt;                                                                               // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_SAE    ||
    match raw {                                                                                                      // | || [A.3] TG_M      ||
        Some(bytes) => eval_toml_loader_status(bytes).0,                                                             // | || [A.3] TG_SOME   ||
        None => TomlLoaderStatus::Proceed,                                                                           // | || [A.3] TG_NONE   ||
    }                                                                                                              // ==| || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4C TOML Loader Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=20B_16B_seals@R20 | A.2=toml_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline TOML Loader Unit Suite | Z=0 UNIT_TESTS ]---------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests covering all 7 rule parsers, fault codes, radices & Proof Sheet PODs.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `E-RULE-0301..0304` and unknown-key guards stay exact across refactors.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; pure in-memory bytes with zero disk I/O.                    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline TOML Loader Unit Tests ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always Pass (`B.2`/`B.3`): verifies policy, audit, and closing TOML parsers.
     *
     * # Arguments
     * - None; exercises `parse_language_policies_toml`, `parse_audit_standard_toml`, and closing.
     *
     * # Returns
     * `()` on passing assertions for all nominal TOML rule updates.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if nominal TOML standard parsing regresses.
     *
     * # Diagnostic & DAR Codes
     * - Verifies clean `+1:PROCEED` parsing (`0` faults across `[E-RULE-0301..0304]`).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_toml_loader_sec1_always_pass_standards_and_policies() {                                                  // | || [A.4] SEC1_PASS ||
        let mut r = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_R0     ||
        r.md_max_line_cols = 0;                                                                                      // | || [A.4] T1_R1     ||
        r.go_min_version.clear();                                                                                    // | || [A.4] T1_R2     ||
        let lp = b"[md_policy]\nmd_max_line_cols = 100\n[go_policy]\ngo_min_version = \"1.26\"\n";                   // | || [A.4] T1_LP     ||
        assert!(parse_language_policies_toml(lp, &mut r).is_ok());                                                   // | || [A.4] T1_LPOK   ||
        assert_eq!(r.md_max_line_cols, 100);                                                                         // | || [A.4] T1_MD     ||
        assert_eq!(r.go_min_version, "1.26");                                                                        // | || [A.4] T1_GO     ||
        let au = b"[audit_tiers]\naudit_tier_standard = \"+1:STANDARD\"\n";                                          // | || [A.4] T1_AU     ||
        assert!(parse_audit_standard_toml(au, &mut r).is_ok());                                                      // | || [A.4] T1_AUOK   ||
        let cl = b"[closing_tiers]\nclosing_tier_standard = \"+1:STANDARD\"\n";                                      // | || [A.4] T1_CL     ||
        assert!(parse_closing_standard_toml(cl, &mut r).is_ok());                                                    // | || [A.4] T1_CLOK   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail (`B.1`/`B.3`): verifies rejection of bad UTF-8, arrays, and unknown keys.
     *
     * # Arguments
     * - None; feeds invalid UTF-8, unclosed arrays, bogus keys, and bad scalars into loaders.
     *
     * # Returns
     * `()` when every fault path returns the expected `Rollback` status or `Err`.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if malformed TOML input is accepted silently.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-RULE-0301..0304 | Tryte5 243..251]` fault localization directly.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_toml_loader_sec2_never_fail_rejects_utf8_arrays_and_unknown_keys() {                                     // | || [A.4] SEC2_FAIL ||
        let bad_utf8: &[u8] = &[0xFF, 0xFE];                                                                         // | || [A.4] T2_U0     ||
        let (st_u, _, code_u) = eval_toml_loader_status(bad_utf8);                                                   // | || [A.4] T2_U1     ||
        assert_eq!(st_u, TomlLoaderStatus::Rollback);                                                                // | || [A.4] T2_U2     ||
        assert_eq!(code_u, Some(DIAG_RULE_TOML_INVALID_UTF8));                                                       // | || [A.4] T2_U3     ||
        let unclosed = b"[envelopes]\nrequired_blocks = [\"BLOCK 1:\"\n";                                            // | || [A.4] T2_A0     ||
        let (st_a, _, code_a) = eval_toml_loader_status(unclosed);                                                   // | || [A.4] T2_A1     ||
        assert_eq!(st_a, TomlLoaderStatus::Rollback);                                                                // | || [A.4] T2_A2     ||
        assert_eq!(code_a, Some(DIAG_RULE_TOML_MALFORMED_ARRAY));                                                    // | || [A.4] T2_A3     ||
        let mut r = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_K0     ||
        assert!(parse_audit_standard_toml(b"[audit_tiers]\nbogus = 1\n", &mut r).is_err());                          // | || [A.4] T2_K1     ||
        assert!(parse_closing_standard_toml(b"[closing_tiers]\nbogus = 1\n", &mut r).is_err());                      // | || [A.4] T2_K2     ||
        assert!(parse_usize_field("0x_FF", "bad").is_err());                                                         // | || [A.4] T2_K3     ||
        assert!(parse_bool_field("yes", "bad").is_err());                                                            // | || [A.4] T2_K4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants (`B.1`/`B.3`): verifies inline-table expansion, quoted `#`, and `Await`.
     *
     * # Arguments
     * - None; parses an inline table with hex + quoted `#` values and a comment-only buffer.
     *
     * # Returns
     * `()` when dotted inline keys preserve `#` inside quotes and comment-only yields `Await`.
     *
     * # Panics & Invariants
     * - Panics via `expect`/`assert_eq!` only if inline-table or comment invariants regress.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0:AWAIT` rest behavior without spuriously raising `[E-RULE-0301..0304]`.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_toml_loader_sec3_invariants_inline_tables_and_quoted_hashes() {                                          // | || [A.4] SEC3_INV  ||
        let raw = b"[sec]\npairs = { a = 0x10, b = [\"#keep\", 'c#d'] } # trailing\n";                               // | || [A.4] T3_RAW    ||
        let entries = parse_toml_entries(raw).expect("inline table must parse");                                     // | || [A.4] T3_ENT    ||
        assert_eq!(entries.len(), 2);                                                                                // | || [A.4] T3_LEN    ||
        assert_eq!(entries[0].key, "pairs.a");                                                                       // | || [A.4] T3_K0     ||
        assert_eq!(entries[1].key, "pairs.b");                                                                       // | || [A.4] T3_K1     ||
        assert_eq!(eval_toml_loader_status(b"# comment only\n").0, TomlLoaderStatus::Await);                         // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence (`A.5`/`C.1`..`C.4`): verifies 16B Proof Sheet, 20B card, and commit gate.
     *
     * # Arguments
     * - None; exercises `toml_loader_proof_sheet`, flight card, projectors, and header commit.
     *
     * # Returns
     * `()` when baton `0x04` and `"CLEAR:PROCEED"` emerge end to end across Blocks 4 and 5.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if Proof Sheet, rail label, or commit gate invariants break.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0` escalations (`[T-RULE-0300]`) and full baton relay (`0x04`).
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_toml_loader_sec4_emergence_proof_sheet_and_commit_gate() {                                               // | || [A.4] SEC4_EMER ||
        let ok_buf = b"[rulers]\nbanner_cols = 80\n";                                                                // | || [A.4] T4_BUF    ||
        let card = toml_loader_flight_card(Some(ok_buf));                                                            // | || [A.4] T4_CARD   ||
        let ps = toml_loader_proof_sheet(Some(ok_buf));                                                              // | || [A.4] T4_PS     ||
        assert!(toml_loader_self_audit().is_ok());                                                                   // | || [A.4] T4_SA     ||
        assert!(is_toml_loader_ready() && toml_loader_status() == "READY");                                          // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_VAL    ||
        assert_eq!(ps.earned_baton >> 16, TOML_LOADER_BATON_BIT);                                                    // | || [A.4] T4_BTN    ||
        assert_eq!(project_toml_loader_rail_label(&card), "CLEAR:PROCEED");                                          // | || [A.4] T4_RAIL   ||
        assert!(can_commit_toml_loader_card(&card));                                                                 // | || [A.4] T4_CAN    ||
        assert_eq!(commit_toml_table_header("[rulers]"), Ok("rulers"));                                              // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable TOML Loader Proof Sheet Synthesizer (1x Evaluation) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TomlLoaderProofSheet` once (`1x`), interlocking on downward sealed rungs.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases `TOML_LOADER_BATON_BIT = 0x04` upward to `src/rules/mod.rs` strictly on sound probes.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 in one pass; withholds `earned_baton == 0` with `301..=304` on any fault.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound TOML Loader Proof Sheet Synthesizer ([STD]) ]---------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `toml_loader_proof_sheet` & 0x04 Relay ] - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 4 proof sections once (`1x`) and synthesizes [`TomlLoaderProofSheet`].
 *
 * # Arguments
 * - `raw`: Optional raw TOML byte slice probed in Sec 3 (`None` runs nominal baseline probe).
 *
 * # Returns
 * 16-byte [`TomlLoaderProofSheet`] carrying `TOML_LOADER_BATON_BIT` (`0x04`) when valid/sound.
 *
 * # Panics & Invariants
 * - Never panics; withholds `earned_baton = 0` and stamps `escalation_code` (`301..=304`) on err.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0301..0304 | Tryte5 243..251]`: encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn toml_loader_proof_sheet(raw: Option<&[u8]>) -> TomlLoaderProofSheet {                                         // | || [A.5] FN_PS     ||
    let sec1: i8 = if toml_loader_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if toml_loader_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let (s3_stat, _, diag) = match raw {                                                                             // | || [A.5] PS_S3A    ||
        Some(bytes) if sec1 > 0 && sec2 > 0 => eval_toml_loader_status(bytes),                                       // | || [A.5] PS_S3B    ||
        None if sec1 > 0 && sec2 > 0 => (TomlLoaderStatus::Proceed, 0, None),                                        // | || [A.5] PS_S3C    ||
        _ => (TomlLoaderStatus::Halt, 0, Some(DIAG_RULE_TOML_UNKNOWN_KEY)),                                          // | || [A.5] PS_S3D    ||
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
        DIAG_RULE_TOML_UNKNOWN_KEY.subcode                                                                           // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (TOML_LOADER_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    TomlLoaderProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms TOML rule files decode cleanly without losing quoted symbols or radices.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, `toml_loader_self_audit`, Signal Triad, DAR_MAP,  : || [A.6] INTERMED  ||
// ||   :   4-section inline tests, and `toml_loader_proof_sheet` covering UTF-8, array, radix, and unknown-key guards. : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4C (`0x04`) DAR bench interlocking on `ERROR`/`COMMON`/`SCHEMA`,   : || [A.6] ENGINE    ||
// ||   :   releasing `TOML_LOADER_BATON_BIT` upward to `rules/mod.rs` strictly on sound Proof Sheet synthesis.         : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Loader Card   : Sandwich `toml_loader_flight_card`, readiness & status probes.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Projectors    : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `TOML_LOADER_MODULE_ID`, `TOML_LOADER_SEALED` & A.5 Proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_toml_loader_card`, `commit_toml_table_header` & gate.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect TOML Loader Flight Card & Readiness Probes | Z=0 EXEC ]------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `toml_loader_proof_sheet` once (`1x`), populates 20B `TomlLoaderFlightCard` & readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one O(1) readiness handshake for `tablet_loader`, `track_policy`, `parity` & `rules/mod`.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates cleanly to Block 4 probes without duplicating parsing work.                               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: TOML Loader Flight Card & Readiness Port ([MIN/REQ]) ]--------------------------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: 20B Flight Card Synthesis & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`TomlLoaderFlightCard`] by running [`toml_loader_proof_sheet`] once.
 *
 * # Arguments
 * - `raw`: Optional `.toml` byte buffer evaluated once to measure decoded entries and byte length.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`TomlLoaderFlightCard`] carrying Rev 5, `TOML_LOADER_BATON_BIT`
 * (`0x04`) when earned, entry/byte telemetry, rails, and projected Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`toml_loader_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: Clean TOML decode with `>= 1` entries (`0x04` earned).
 * - `[I-RULE-0300 | Tryte5 Await (245)]`: Valid empty/comment-only buffer or `None` (`0x04` held).
 * - `[E-RULE-0301 | Tryte5 TrapParityCrc (251)]`: Non-UTF-8 byte sequence (`subcode = 301`).
 * - `[E-RULE-0302 | Tryte5 TrapBounds (249)]`: Unterminated TOML array (`subcode = 302`).
 * - `[E-RULE-0303 | Tryte5 Rollback (244)]`: Invalid scalar or integer value (`subcode = 303`).
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: Self-audit trip or unknown key (`subcode = 304`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn toml_loader_flight_card(raw: Option<&[u8]>) -> TomlLoaderFlightCard {                                         // | || [C.1] FN_FC     ||
    let ps = toml_loader_proof_sheet(raw);                                                                           // | || [C.1] FC_PS     ||
    let (entries, blen) = match raw {                                                                                // | || [C.1] FC_M0     ||
        Some(b) => (eval_toml_loader_status(b).1 as u32, b.len() as u32),                                            // | || [C.1] FC_M1     ||
        None => (0, 0),                                                                                              // | || [C.1] FC_M2     ||
    };                                                                                                               // | || [C.1] FC_ME     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        0 if ps.t4_verdict == 1 => Tryte5Trunk::Proceed as u8,                                                       // | || [C.1] FC_T1     ||
        0 => Tryte5Trunk::Await as u8,                                                                               // | || [C.1] FC_T2     ||
        301 => Tryte5Trunk::TrapParityCrc as u8,                                                                     // | || [C.1] FC_T3     ||
        302 => Tryte5Trunk::TrapBounds as u8,                                                                        // | || [C.1] FC_T4     ||
        303 => Tryte5Trunk::Rollback as u8,                                                                          // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Halt as u8,                                                                                // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    TomlLoaderFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        interface_rev: TOML_LOADER_REV,                                                                              // | || [C.1] FC_REV    ||
        baton_bit: if ps.earned_baton != 0 { TOML_LOADER_BATON_BIT } else { 0 },                                     // | || [C.1] FC_BTN    ||
        entry_count: entries,                                                                                        // | || [C.1] FC_ENT    ||
        byte_len: blen,                                                                                              // | || [C.1] FC_BLEN   ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether `rules::toml_loader` passes [`toml_loader_self_audit`] cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`toml_loader_self_audit`] returns `Ok(())`; `false` on any self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive in-memory probe with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `true` when Rung-4C TOML loader self-audit clears.
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: `false` when self-audit detects parser or pin drift.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_toml_loader_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    toml_loader_self_audit().is_ok()                                                                                 // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4C TOML loader diagnostics.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_toml_loader_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4C TOML loader is operational.
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when self-audit fails closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn toml_loader_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_toml_loader_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live TOML Loader Projectors | Z=0 PROJECT ]------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TomlLoaderFlightCard` onto 4 exits, Double-Rail, Tryte5 & `E-RULE-030*` tag.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping localizes exact UTF-8, array, or scalar faults before committing `0x04`.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, Tryte5 & `E-RULE-030*` tags.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exits & Projection Functions ([MIN/REQ]) ]--------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail Label, Tryte5 & DiagTag ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( TOML buffer decoded cleanly with entries -> `T-RULE-0300` )                         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Comment-only or empty valid TOML buffer -> `I-RULE-0300` )                          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( UTF-8, array, or scalar fault -> `E-RULE-0301..0303` -> Closing <-- Audit )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Unknown key or self-audit trip -> `E-RULE-0304`, fail-closed halt )                 | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`TomlLoaderFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TomlLoaderFlightCard`] built by `toml_loader_flight_card`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Evaluates fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when macro and micro rails clear.
 * - `[I-RULE-0300 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` on valid zero-entry TOML buffers.
 * - `[E-RULE-0301..0303 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on UTF-8/array/scalar fault.
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: `"TRIP:HALT"` when macro rail or micro rail trips closed.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_toml_loader_rail_label(card: &TomlLoaderFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TomlLoaderStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (TomlLoaderStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (TomlLoaderStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`TomlLoaderFlightCard`] onto its Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TomlLoaderFlightCard`] produced by Rung-4C closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk` (`243..=255`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `246` on clean TOML rule load.
 * - `[I-RULE-0300 | Tryte5 Await (245)]`: `245` on valid empty or comment-only input.
 * - `[E-RULE-0301..0304 | Tryte5 243..=251]`: Fault trunk matching UTF-8, array, scalar, or halt.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_toml_loader_tryte5(card: &TomlLoaderFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`TomlLoaderFlightCard`] onto its canonical Rung-4C diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TomlLoaderFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0304"`, `"E-RULE-0301"`, `"E-RULE-0302"`, `"E-RULE-0303"`,
 * `"I-RULE-0300"`, or `"T-RULE-0300"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0304`) before fault trunks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: Returned when macro rail `<= 0` or micro rail `<= Halt`.
 * - `[E-RULE-0301 | Tryte5 TrapParityCrc (251)]`: Returned for invalid UTF-8 input.
 * - `[E-RULE-0302 | Tryte5 TrapBounds (249)]`: Returned for unterminated TOML arrays.
 * - `[E-RULE-0303 | Tryte5 Rollback (244)]`: Returned for invalid TOML scalars.
 * - `[I-RULE-0300 | Tryte5 Await (245)]`: Returned when `micro_si == Await`.
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: Returned when all Rung-4C TOML gates clear.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_toml_loader_diag_tag(card: &TomlLoaderFlightCard) -> &'static str {                             // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TomlLoaderStatus::Halt as i8) {                                      // | || [C.2] PDT_H0    ||
        "E-RULE-0304"                                                                                                // | || [C.2] PDT_H1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_U0    ||
        "E-RULE-0301"                                                                                                // | || [C.2] PDT_U1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapBounds as u8) {                                                 // | || [C.2] PDT_A0    ||
        "E-RULE-0302"                                                                                                // | || [C.2] PDT_A1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::Rollback as u8) {                                                   // | || [C.2] PDT_S0    ||
        "E-RULE-0303"                                                                                                // | || [C.2] PDT_S1    ||
    } else if card.micro_si == (TomlLoaderStatus::Await as i8) {                                                     // | || [C.2] PDT_W0    ||
        "I-RULE-0300"                                                                                                // | || [C.2] PDT_W1    ||
    } else {                                                                                                         // | || [C.2] PDT_OK0   ||
        "T-RULE-0300"                                                                                              // ==| || [C.2] PDT_OK1   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Identity Seal & Earned Joint Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks `TOML_LOADER_MODULE_ID` and compile-time `TOML_LOADER_SEALED` baton (`1`) for `rules/mod`.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets sibling leaves (`tablet_loader`, `track_policy`, `parity`) & hub trust Rung 4C in O(1).        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public const module ID and seal flag bound directly to Block 4 `A.5` Proof Sheet discipline.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & O(1) Seal Flag ([STD]) ]--------------------------------------------------------- | || [C.3.1] RECORD  ||
// || | - - [ Group C.3.1.a: Identity Seal, Earned Flag & Proof Sheet Anchor ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `rules::toml_loader`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.toml_loader"` matching Block 1 `@id`.
 * Never empty; bound at compile time to Block 5 `[C.3]` identity sealing.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4C TOML logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const TOML_LOADER_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.toml_loader";                   // ==| || [C.3] SEAL_ID   ||
/**
 * O(1) earned joint seal flag proving Rung-4C `rules::toml_loader` cleared Option A gates (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` consumed downward by `rules::tablet_loader`, `rules::track_policy`,
 * `rules::parity`, and `rules/mod.rs` to verify Rung-4C closure without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `1` certifies Rung-4C `0x04` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TOML_LOADER_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 `toml_loader_proof_sheet` (16B POD; earned_baton >> 16 == 0x04)                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic TOML Loader Commit Gate & Closing Contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces `can_commit_toml_loader_card` and `commit_toml_table_header` on non-faulted cards.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees malformed TOML headers or broken loader cards never pass silently.                       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Validates card revision, `0x04` baton, and T4 polarity before returning parsed table headers.       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Atomic Loader Commit Predicates & Contract ([STD]) ]----------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Non-Faulted Header Commit & Closing Contract ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Verifies whether `card` satisfies the Rung-4C Commit Law before releasing `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TomlLoaderFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when `interface_rev == TOML_LOADER_REV`, `baton_bit == TOML_LOADER_BATON_BIT`,
 * `macro_cpi > 0`, and `micro_si >= 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses both `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `true` on `+1:PROCEED` (`micro_si == 1`).
 * - `[I-RULE-0300 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` (`micro_si == 0`).
 * - `[E-RULE-0301..0304 | Tryte5 243..=251]`: `false` on any rollback or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_toml_loader_card(card: &TomlLoaderFlightCard) -> bool {                                      // | || [C.4] FN_CAN    ||
    card.interface_rev == TOML_LOADER_REV                                                                            // | || [C.4] CAN_1     ||
        && card.baton_bit == TOML_LOADER_BATON_BIT                                                                   // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CAN_4     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Parses `trimmed` as a `[table]` TOML header strictly when the Rung-4C commit gate clears.
 *
 * # Arguments
 * - `trimmed`: Pre-trimmed line slice expected to hold a bracketed `[table]` TOML header.
 *
 * # Returns
 * `Ok(&str)` containing the extracted inner table name when the Rung-4C gate clears and `trimmed`
 * is a valid `[table]` header.
 *
 * # Errors
 * - Returns `Err("E-RULE-0304")` (or projected fault tag) if `can_commit_toml_loader_card` blocks.
 * - Returns `Err("E-RULE-0303")` when `trimmed` is not a well-formed bracketed `[table]` header.
 *
 * # Panics & Invariants
 * Never panics. Enforces the Commit Law gate prior to calling [`parse_toml_table_header`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0300 | Tryte5 Proceed (246)]`: `Ok(table)` emitted after passing the commit gate.
 * - `[E-RULE-0303 | Tryte5 Rollback (244)]`: Malformed or non-table line rejected cleanly.
 * - `[E-RULE-0304 | Tryte5 Halt (243)]`: Self-audit trip blocks header parsing fail-closed.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_toml_table_header(trimmed: &str) -> Result<&str, &'static str> {                                       // | || [C.4] FN_CMT    ||
    let card = toml_loader_flight_card(None);                                                                        // | || [C.4] CMT_C     ||
    if !can_commit_toml_loader_card(&card) {                                                                         // | || [C.4] CMT_IF    ||
        return Err(project_toml_loader_diag_tag(&card));                                                             // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_IFE   ||
    parse_toml_table_header(trimmed).ok_or("E-RULE-0303")                                                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the zero-dep `.toml` rule parser cleanly so every rule sheet loads reliably.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Ties quote-safe TOML scanning, all 7 `parse_*_toml` loaders, Proof Sheet,        : || [C.5] INTERMED  ||
// ||   :   and `commit_toml_table_header` behind `TOML_LOADER_SEALED == 1` (`0x04`) for `src/rules/mod.rs`.            : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4C (`0x04`) closure interlocking on `ERROR`, `COMMON` & `SCHEMA`,  : || [C.5] ENGINE    ||
// ||   :   exposing reusable `pub(super)` scalar/array helpers cleanly downward to `tablet_loader` and `track_policy`. : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 7 `.toml` rule parsers and quote-safe scanners verified (`0x04`).      : || [C.5] WIT_P     ||
// ||   : - witness_await    (0:AWAIT)     : Comment-only or empty valid TOML held calmly (`I-RULE-0300`).              : || [C.5] WIT_A     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit localizes drift (`E-RULE-0301..0303`).      : || [C.5] WIT_R     ||
// ||   : - witness_halt     (NULL:HALT)   : Unknown standard key or self-audit trip locks leaf (`E-RULE-0304`).        : || [C.5] WIT_H     ||
// ||   : @scripture_third_key Acts 14:9 (open:WEB) [C112.215[+0+++]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "He was listening to Paul speaking, who, fastening eyes on him, and seeing that he had faith to be made     : || [C.5] 3RD_TXT   ||
// ||   :    whole,"                                                                                                    : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
