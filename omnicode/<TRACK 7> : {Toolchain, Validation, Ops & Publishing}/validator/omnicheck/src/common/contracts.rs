// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 2E Contract & Hierarchy    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/common/contracts.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.common.contracts                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2E - Dotted Class, Pipe KV, Schema Tier & Subsection/Group Parsers                  | || [M.2] LAYER     ||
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
// || | @role          Parse Dotted Classes, Contract KV Lines, Schema Tiers & 4-Level Block Hierarchies                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2E Contracts Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(K) over contract tokens K; O(L) over block lines L in hierarchy audits                         | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Token | IDEAL=4-Level Tree | MAX=5 Blocks (M,O,B,A,C)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: common/mod.rs | below: error (0x0002), vault (0x08) | consumers: core, auditors          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`std::collections`, `crate::error` & `super::vault` only).               | || [M.6] INVAR 2   ||
// || |                3. Rejects malformed classes (0901), broken KV (0902) & non-monotonic hierarchies (0903).        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Joshua 24:25                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "So Joshua made a covenant with the people that day, and set them a statute and an ordinance in Shechem."   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 105:10                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "and confirmed it to Jacob for a statute; to Israel for an everlasting covenant,"                           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C26.183[+-+0-]] (Joshua 24:25) | [C64.68[-+00+]] (Psalms 105:10) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Ordered statutes and dotted contract schemas bind every block chamber in monotonic truth       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f8462f720a1d0ab50d5afd31:6b8d8956e916210d605d89a6319173642ff997ccf0dee4ed      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads structured block contract lines (`key=value | key2=value2`) and checks that    : || [M.8] HUMAN     ||
// ||   :     every subsection (`X.Y.Z`) and group (`X.Y.Z.a`) stays cleanly numbered inside its own block.             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `SubsectionCoord`, `GroupCoord`, `is_valid_schema_tier`,           : || [M.8] INTERMED  ||
// ||   :     `split_class_and_subclass`, `parse_contract_kv_tokens`, and `audit_subsection_group_hierarchy`.           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2E (`0x10`) leaf chaining `ERROR_SEALED` and            : || [M.8] ENGINE    ||
// ||   :     `VAULT_SEALED`, publishing 20B/16B PODs & `E-CORE-0901..0904` DAR tags beneath `core.rs` and auditors.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Contract & Hierarchy Axioms       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2E Contract Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-2E contract token & 4-level hierarchy ontology (`O.1..O.6`).        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-CORE-0901..0904` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std::collections`, `crate::error` & `super::vault` only.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Schema & Block Pins  : Rev 5, baton `0x10`, `['M','O','B','A','C']` & 4 schema tiers.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `SubsectionCoord`, `GroupCoord`, 20B/16B PODs & `0901..0904`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-2E Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents dotted-class parsers, pipe-KV parsers, 4-level hierarchy audits & `E-CORE-0901..0904`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes contract token parsing and subsection/group validation across all 5 Block auditors.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-2E Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Shared Rung-2E dotted-class, pipe key-value, schema-tier, and 4-level hierarchy parsers.
 *
 * ### For Everyday Builders & Non-Programmers
 * Parses contract lines (`class=rust_body.lib | no_leak=true`) and checks that subsections
 * (`X.Y.Z`) and groups (`X.Y.Z.a`) remain strictly ordered inside their parent blocks.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `2E` (`CONTRACTS_BATON_BIT = 0x10`) strictly downward on Rung `1`
 * (`crate::error`) and Rung `2D` (`super::vault`). Hosts `SubsectionCoord`, `GroupCoord`,
 * `parse_contract_kv_tokens`, and `audit_subsection_group_hierarchy` natively beneath `core.rs`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK]`: Malformed dotted class token.
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK]`: Malformed pipe `key=value` line.
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Orphan or non-monotonic group.
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt       | NULL:HALT]`: Downward seal or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::collections`, Rung-1 `crate::error` & Rung-2D `super::vault` bindings.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 2E acyclic beneath `common/mod.rs`, `core.rs`, and all 5 framework auditors.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` with zero leakage into Blocks 3, 4, or 5.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Collections & Downward Rung-1/2D Imports ([MIN/REQ]) ]------------------------------------ | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: BTree Collections, Error Trunks & Rung-2D Vault Bindings ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_STD   ||
use crate::error::{ERROR_SEALED, Tryte5Trunk};                                                                       // | || [O.2] USE_ERR   ||
use super::vault::{VAULT_SEALED, strip_vault_comment_prefix, vault_static_proof};                                  // ==| || [O.2] USE_VLT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Block Letters, Schema Tiers & Baton Pins | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `CONTRACTS_REV = 5`, baton `0x10`, 5 block letters (`M,O,B,A,C`) & 4 canonical schema tiers.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents drift in valid block letters and living-schema tier names across all 5 Block auditors.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions alongside `ERROR_SEALED` and `VAULT_SEALED`.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit, Block Letters & Schema Tier Table ([MIN/REQ]) ]------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x10, 5 Block Letters & 4 Living Schema Tiers ] - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `common::contracts` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`ContractsFlightCard::rev`] before Block 5 `C.4` [`can_commit_contracts_card`] commits.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev drift or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CONTRACTS_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-2E `common::contracts` (`0x10`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x10`), completing the 5-leaf `COMMON_FULL_MASK` (`0x1F`)
 *   alongside `0x01 | 0x02 | 0x04 | 0x08`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on self-audit fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CONTRACTS_BATON_BIT: u32 = 0x10;                                                                         // ==| || [PIN] BATON=10  ||
/**
 * Ordered 5-Block coordinate prefix letters (`M` Metadata .. `C` Closing).
 *
 * # Value & Invariants
 * - Fixed 5-element ASCII array `['M', 'O', 'B', 'A', 'C']` matching Blocks `1..=5`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: wrong block letter prefix.
 */                                                                                                                  // | || [O.3] DOC_BLK   ||
pub const CONTRACT_BLOCK_LETTERS: [char; 5] = ['M', 'O', 'B', 'A', 'C'];                                           // ==| || [PIN] BLKS=5    ||
/**
 * Canonical `v0.2.0` living-schema tier identifiers accepted by [`is_valid_schema_tier`].
 *
 * # Value & Invariants
 * - Fixed 4-element table `["minimum", "standard", "extended", "template_schema"]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: invalid `schema_tier=` value.
 */                                                                                                                  // | || [O.3] DOC_TRS   ||
pub const SCHEMA_TIERS: [&str; 4] = ["minimum", "standard", "extended", "template_schema"];                        // ==| || [PIN] TIERS=4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hierarchy Coordinates, 20B Flight Card, 16B Proof Sheet & Diagnostic Presets | Z=0 ONTOLOGY ]----------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SubsectionCoord`, `GroupCoord`, `ContractsStatus`, PODs & `E-CORE-0901..0904` re-exports.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Shares exact 4-level structural coordinate structs between `core.rs` and every Block auditor.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines coordinate structs; `O.4.2` locks T4 enum, PODs & `crate::error` `0901..0904`.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Subsection & Semantic Group Coordinate Types ([MIN/REQ]) ]----------------------------------------- | || [O.4.1] COORDS  ||
// || | - - [ Group O.4.1.a: `SubsectionCoord` (Level 3) & `GroupCoord` (Level 4) ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Parsed 3-level Subsection coordinate (`---[ <B>.<S>.<U>: <Title> ]---`).
 *
 * # Fields
 * - `block`: Enclosing block letter (`M`, `O`, `B`, `A`, or `C`).
 * - `section`: Enclosing section number (`Y` in `X.Y.Z`).
 * - `subsection`: Monotonic 1-based subsection index (`Z` in `X.Y.Z`, `>= 1`).
 *
 * # Invariants
 * - Produced exclusively by [`detect_subsection_coord`] with `subsection >= 1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: wrong block or non-monotonic.
 */                                                                                                                  // | || [O.4] DOC_SUB   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] SUB_DRV   ||
pub struct SubsectionCoord {                                                                                         // | || [O.4] SUB_DEF   ||
    /**
     * Enclosing block letter (`M`, `O`, `B`, `A`, or `C`).
     */                                                                                                              // | || [O.4] SUB_F1    ||
    pub block: char,                                                                                                 // | || [O.4] SUB_V1    ||
    /**
     * Enclosing section number (`Y` in `X.Y.Z`).
     */                                                                                                              // | || [O.4] SUB_F2    ||
    pub section: usize,                                                                                              // | || [O.4] SUB_V2    ||
    /**
     * Monotonic subsection index within the section (`Z` in `X.Y.Z`, `>= 1`).
     */                                                                                                              // | || [O.4] SUB_F3    ||
    pub subsection: usize,                                                                                           // | || [O.4] SUB_V3    ||
}                                                                                                                    // | || [O.4] SUB_END   ||
/**
 * Parsed 4-level Semantic Group coordinate (`- - [ Group <B>.<S>.<U>.<g>: <Title> ] - -`).
 *
 * # Fields
 * - `block`, `section`, `subsection`: Enclosing 3-level subsection coordinate.
 * - `group`: Monotonic lowercase ASCII group letter (`'a'..='z'`).
 *
 * # Invariants
 * - Produced by [`detect_group_coord`] with `subsection >= 1` and lowercase ASCII `group`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: orphan or out-of-order group.
 */                                                                                                                  // | || [O.4] DOC_GRP   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] GRP_DRV   ||
pub struct GroupCoord {                                                                                              // | || [O.4] GRP_DEF   ||
    /**
     * Enclosing block letter (`M`, `O`, `B`, `A`, or `C`).
     */                                                                                                              // | || [O.4] GRP_F1    ||
    pub block: char,                                                                                                 // | || [O.4] GRP_V1    ||
    /**
     * Enclosing section number (`Y` in `X.Y.Z.<g>`).
     */                                                                                                              // | || [O.4] GRP_F2    ||
    pub section: usize,                                                                                              // | || [O.4] GRP_V2    ||
    /**
     * Enclosing subsection number (`Z` in `X.Y.Z.<g>`).
     */                                                                                                              // | || [O.4] GRP_F3    ||
    pub subsection: usize,                                                                                           // | || [O.4] GRP_V3    ||
    /**
     * Monotonic lowercase semantic group letter (`a..=z`).
     */                                                                                                              // | || [O.4] GRP_F4    ||
    pub group: char,                                                                                                 // | || [O.4] GRP_V4    ||
}                                                                                                                    // | || [O.4] GRP_END   ||
// || | ---[ O.4.2: Quad-State ContractsStatus, 20B/16B PODs & Diagnostic Re-Exports ([STD]) ]------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: Status Enum, 20B/16B PODs & `E-CORE-0901..0904` Presets ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome governing `common::contracts` class/KV/hierarchy verification.
 *
 * # Variants
 * - `Proceed (+1)`: valid dotted class token or monotonic contract payload.
 * - `Await (0)`: optional contract token absent (`None`) at `Tryte5 245`.
 * - `Rollback (-1)`: malformed class, pipe KV syntax, or 4-level hierarchy drift.
 * - `Halt (-2)`: downward seal or self-audit invariant tripped closed.
 *
 * # ABI & Memory Layout
 * - `#[repr(i8)]`, exact size `1` byte, alignment `1` (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - Discriminants match the universal Track 0 T4 lattice (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed dotted class token.
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed pipe `key=value` line.
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: orphan/non-monotonic group.
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: downward seal or self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ContractsStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /**
     * Valid dotted class or contract payload (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional contract token absent resting calmly at standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Malformed class (`0901`), KV (`0902`), or hierarchy (`0903`) (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Downward seal or self-audit invariant tripped fail-closed (`0904`, `NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `pair_count`: ABI rev (`5`), earned baton (`0x10`), segment count.
 * - `dar_code`, `has_subclass`, `tryte5_trunk`: DAR subcode (`0 | 901..=904`), sub flag, tag.
 * - `macro_cpi`, `micro_si`, `tier_valid`, `reserved`: dual-rail T4 verdicts, valid flag, pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `20` bytes, alignment `4`, zero hidden padding:
 *   `4 + 4 + 4 + 2 + 1 + 1 + 1 + 1 + 1 + 1 = 20` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == CONTRACTS_BATON_BIT` iff `macro_cpi == 1 && micro_si >= 0 && dar_code == 0`.
 * - `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901..0904 | Tryte5 243..249]`: carried in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ContractsFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`CONTRACTS_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-2E baton (`CONTRACTS_BATON_BIT = 0x10`) when `>= 0:AWAIT`, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Observed key-value or token segment count (`1` for valid class token, `0` if absent).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub pair_count: u32,                                                                                             // | || [POD] PAIRS     ||
    /**
     * Module DAR subcode (`0` when clean, or `901..=904` matching `E-CORE-0901..0904`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Dotted subclass indicator (`1` when `<root>.<subclass>` carries a subclass, else `0`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub has_subclass: u8,                                                                                            // | || [POD] SUBCLS    ||
    /**
     * Active Track 0 Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Macro `CPI-` ground clarity (`+1` clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` verdict (`+1/0/-1/-2` matching [`ContractsStatus`]).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Validation pass flag (`1` when class/tier validation succeeded cleanly, else `0`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub tier_valid: u8,                                                                                              // | || [POD] VALID     ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-2E Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: baton word, 4-bit mask, DAR subcode.
 * - `sec1_verify..sec4_emerge`: individual Block 4 section verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: monotone lattice summary and zero pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding:
 *   `4 + 2 + 2 + 8*1 = 16` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `earned_baton == 0` whenever `validity <= 0` or `t4_verdict < 0`.
 * - `t4_verdict == min(sec1_verify, sec2_validate, sec3_triad, sec4_emerge)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901..0904 | Tryte5 243..249]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ContractsProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-2E baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-2E DAR subcode (`901`, `902`, `903`, or `904`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static caliper and downward baton verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 non-destructive self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live contract-token verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent readiness invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
/**
 * Re-exports canonical Rung-2E `common::contracts` diagnostic codes from Rung 1 `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_CONTRACT_BAD_CLASS`: `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
 * - `DIAG_CONTRACT_BAD_KV`: `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
 * - `DIAG_CONTRACT_BAD_HIERARCHY`: `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_CONTRACT_SELF_AUDIT`: `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.4] DOC_901   ||
pub use crate::error::{                                                                                              // | || [O.4] D901_1    ||
    DIAG_CONTRACT_BAD_CLASS, DIAG_CONTRACT_BAD_HIERARCHY, DIAG_CONTRACT_BAD_KV,                                      // | || [O.4] D901_2    ||
    DIAG_CONTRACT_SELF_AUDIT,                                                                                        // | || [O.4] D901_3    ||
};                                                                                                                 // ==| || [O.4] D904_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps contract lines and numbered subsection/group outlines strict and consistent.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts `SubsectionCoord`, `GroupCoord`, dotted-class splitting, strict & relaxed  : || [O.5] INTERMED  ||
// ||   :   pipe-KV parsers, and `audit_subsection_group_hierarchy` cleanly beneath `core.rs` and all Block auditors.   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2E (`0x10`) leaf chaining `ERROR_SEALED` and              : || [O.5] ENGINE    ||
// ||   :   `VAULT_SEALED`, publishing 20B/16B PODs & `E-CORE-0901..0904` DAR tags with zero upward imports.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Contract & Hierarchy Cogs                 | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Class & Tier | [B.2] Pipe KV | [B.3] 4-Level Hierarchy | [B.4] WHY & Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Class & Tier      : `is_valid_schema_tier`, `split_dotted_class` & strict split.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Pipe KV Parsers   : `parse_pipe_kv_pairs`, `parse_contract_kv_tokens` & evaluator. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Hierarchy Audits  : `detect_subsection_coord`, `detect_group_coord` & full audit.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Zero-panic deterministic parsers + honest `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Schema-Tier & Dotted-Class Parsers | Z=0 CLASS_TIER ]-----------------------------------------+ || [B.1] CLASS     ||
// || | DOC: WHAT - Validates `v0.2.0` schema tiers and splits `<root>.<subclass>` tokens both simply and strictly.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared by all 5 Block auditors and `core.rs` so dotted class syntax never drifts across blocks.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte-level `[a-z0-9_]` checks rejecting multiple dots, empty segments, and illegal punctuation.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Schema Tier & Dotted Class Splitters ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] CLS_FN  ||
// || | - - [ Group B.1.1.a: `is_valid_schema_tier`, `split_dotted_class` & `split_class_and_subclass` ] - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `val` matches a canonical `v0.2.0` living-schema tier.
 *
 * # Arguments
 * - `val`: Candidate `schema_tier=` value extracted from a Block contract line.
 *
 * # Returns
 * - `true` iff `val` is one of `"minimum"`, `"standard"`, `"extended"`, or `"template_schema"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `O(1)` exact string match synchronized with [`SCHEMA_TIERS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: invalid `schema_tier=` value.
 */                                                                                                                  // | || [B.1] DOC_ST    ||
#[must_use]                                                                                                          // | || [B.1] MU_ST     ||
pub fn is_valid_schema_tier(val: &str) -> bool {                                                                     // | || [B.1] FN_ST     ||
    matches!(val, "minimum" | "standard" | "extended" | "template_schema")                                         // ==| || [B.1] ST_RET    ||
}                                                                                                                    // | || [B.1] FN_STE    ||
/**
 * Splits a dotted class token (`"rust_body.lib"`) into `("rust_body", Some("lib"))`.
 *
 * # Arguments
 * - `raw`: Raw class identifier token (bare or dotted).
 *
 * # Returns
 * - `(root, Some(sub))` when `raw` splits at its first `.` into two non-empty segments;
 *   otherwise `(raw, None)`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, non-validating convenience split (use
 *   [`split_class_and_subclass`] for strict validation).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: strict peer rejects bad syntax.
 */                                                                                                                  // | || [B.1] DOC_SDC   ||
#[must_use]                                                                                                          // | || [B.1] MU_SDC    ||
pub fn split_dotted_class(raw: &str) -> (&str, Option<&str>) {                                                       // | || [B.1] FN_SDC    ||
    match raw.split_once('.') {                                                                                      // | || [B.1] SDC_M     ||
        Some((root, sub)) if !root.is_empty() && !sub.is_empty() => (root, Some(sub)),                             // ==| || [B.1] SDC_S     ||
        _ => (raw, None),                                                                                            // | || [B.1] SDC_N     ||
    }                                                                                                                // | || [B.1] SDC_ME    ||
}                                                                                                                    // | || [B.1] FN_SDCE   ||
/**
 * Splits a contract `class=` token into `(root_class, optional_subclass)` with strict ASCII checks.
 *
 * Accepts either a bare root class (`"toml_opening"`) or a single dotted subclass
 * (`"rust_body.lib"`). Rejects empty segments, multiple dots, or characters outside `[a-z0-9_]`.
 *
 * # Arguments
 * - `raw`: Raw `class=` value slice (trimmed internally before identifier checks).
 *
 * # Returns
 * - `Ok((root, Some(subclass)))` for valid dotted identifiers, or `Ok((root, None))` for valid
 *   bare root classes.
 *
 * # Errors
 * - Returns `Err(String)` describing the malformed token when any segment is empty, contains
 *   more than one dot, or includes bytes outside `[a-z0-9_]`.
 *
 * # Panics & Invariants
 * - Never panics; borrowed `&str` slices tie directly to `raw` on `Ok`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed dotted class identifier.
 */                                                                                                                  // | || [B.1] DOC_SCS   ||
pub fn split_class_and_subclass(raw: &str) -> Result<(&str, Option<&str>), String> {                                 // | || [B.1] FN_SCS    ||
    let t = raw.trim();                                                                                              // | || [B.1] SCS_TR    ||
    let is_ident = |s: &str| {                                                                                       // | || [B.1] SCS_ID0   ||
        !s.is_empty()                                                                                                // | || [B.1] SCS_ID1A  ||
            && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')                          // | || [B.1] SCS_ID1B  ||
    };                                                                                                               // | || [B.1] SCS_IDE   ||
    if let Some((root, rest)) = t.split_once('.') {                                                                  // | || [B.1] SCS_DOT   ||
        if rest.contains('.') || !is_ident(root) || !is_ident(rest) {                                                // | || [B.1] SCS_BAD   ||
            return Err(format!(                                                                                      // | || [B.1] SCS_E0    ||
                "malformed dotted class '{raw}' (expected <root> or <root>.<subclass>)"                              // | || [B.1] SCS_E1    ||
            ));                                                                                                      // | || [B.1] SCS_E2    ||
        }                                                                                                            // | || [B.1] SCS_BADE  ||
        Ok((root, Some(rest)))                                                                                     // ==| || [B.1] SCS_OK1   ||
    } else if is_ident(t) {                                                                                          // | || [B.1] SCS_BARE  ||
        Ok((t, None))                                                                                                // | || [B.1] SCS_OK2   ||
    } else {                                                                                                         // | || [B.1] SCS_EL    ||
        Err(format!("malformed class '{raw}' (expected lowercase [a-z0-9_])"))                                       // | || [B.1] SCS_E3    ||
    }                                                                                                                // | || [B.1] SCS_END   ||
}                                                                                                                    // | || [B.1] FN_SCSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pipe Key-Value Contract Parsers & Class Evaluator | Z=0 PIPE_KV ]---------------------------+ || [B.2] PIPE_KV   ||
// || | DOC: WHAT - Parses pipe-separated `key=value` lines (owned and strict borrowed) and evaluates class tokens.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Shared by `metadata`, `opening`, `body`, `audit`, and `closing` auditors cleanly at Rung 2E.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Splits on `|` and whitespace without allocating on strict token scans (`parse_contract_kv_tokens`). | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Owned & Strict Contract KV Parsers + Token Evaluator ([MIN/REQ]) ]--------------------------------- | || [B.2.1] KV_FN   ||
// || | - - [ Group B.2.1.a: `parse_pipe_kv_pairs`, `parse_contract_kv_tokens` & `eval_class_token_status` ] - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Parses pipe-separated `key=value` pairs from a contract line into owned `(key, value)` pairs.
 *
 * # Arguments
 * - `raw`: Contract line payload containing `|`-delimited `key=value` entries.
 *
 * # Returns
 * - `Vec<(String, String)>` of trimmed non-empty keys paired with their trimmed values; segments
 *   without `=` or with empty keys are skipped cleanly.
 *
 * # Panics & Invariants
 * - Never panics; preserves encounter order across `raw.split('|')`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: strict peer rejects malformed KV.
 */                                                                                                                  // | || [B.2] DOC_PKV   ||
#[must_use]                                                                                                          // | || [B.2] MU_PKV    ||
pub fn parse_pipe_kv_pairs(raw: &str) -> Vec<(String, String)> {                                                     // | || [B.2] FN_PKV    ||
    let mut out = Vec::new();                                                                                        // | || [B.2] PKV_OUT   ||
    for seg in raw.split('|') {                                                                                      // | || [B.2] PKV_LP    ||
        let trimmed = seg.trim();                                                                                    // | || [B.2] PKV_TR    ||
        if let Some((k, v)) = trimmed.split_once('=') {                                                              // | || [B.2] PKV_SP    ||
            let key = k.trim();                                                                                      // | || [B.2] PKV_K     ||
            let val = v.trim();                                                                                      // | || [B.2] PKV_V     ||
            if !key.is_empty() { out.push((key.to_string(), val.to_string())); }                                     // | || [B.2] PKV_P     ||
        }                                                                                                            // | || [B.2] PKV_SPE   ||
    }                                                                                                                // | || [B.2] PKV_LPE   ||
    out                                                                                                            // ==| || [B.2] PKV_RET   ||
}                                                                                                                    // | || [B.2] FN_PKVE   ||
/**
 * Strictly parses pipe-and-whitespace-separated `key=value` tokens into borrowed pairs.
 *
 * # Arguments
 * - `raw`: Contract payload slice split on `|` segments and internal ASCII whitespace.
 *
 * # Returns
 * - `Some(Vec<(&str, &str)>)` when every pipe segment is non-empty and every whitespace token
 *   contains exactly one `=` with non-empty key and value; otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero string cloning (borrowed `&str` slices), rejects empty result sets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `None` on malformed pipe KV token.
 */                                                                                                                  // | || [B.2] DOC_CKV   ||
#[must_use]                                                                                                          // | || [B.2] MU_CKV    ||
pub fn parse_contract_kv_tokens(raw: &str) -> Option<Vec<(&str, &str)>> {                                            // | || [B.2] FN_CKV    ||
    let mut pairs = Vec::new();                                                                                      // | || [B.2] CKV_OUT   ||
    for segment in raw.split('|') {                                                                                  // | || [B.2] CKV_LP    ||
        let seg = segment.trim();                                                                                    // | || [B.2] CKV_TR    ||
        if seg.is_empty() { return None; }                                                                           // | || [B.2] CKV_EMP   ||
        for tok in seg.split_whitespace() {                                                                          // | || [B.2] CKV_TLP   ||
            let (k, v) = tok.split_once('=')?;                                                                       // | || [B.2] CKV_SP    ||
            if k.is_empty() || v.is_empty() || v.contains('=') { return None; }                                      // | || [B.2] CKV_CHK   ||
            pairs.push((k, v));                                                                                      // | || [B.2] CKV_PSH   ||
        }                                                                                                            // | || [B.2] CKV_TLE   ||
    }                                                                                                                // | || [B.2] CKV_LPE   ||
    (!pairs.is_empty()).then_some(pairs)                                                                           // ==| || [B.2] CKV_RET   ||
}                                                                                                                    // | || [B.2] FN_CKVE   ||
/**
 * Evaluates an optional dotted class token into `(ContractsStatus, has_subclass, dar_code)`.
 *
 * # Arguments
 * - `raw`: Optional `class=` token slice (`None` enters calm standby `0:AWAIT`).
 *
 * # Returns
 * - `(ContractsStatus::Await, 0, 0)` on `None`.
 * - `(ContractsStatus::Proceed, has_sub, 0)` on valid `<root>` (`0`) or `<root>.<sub>` (`1`).
 * - `(ContractsStatus::Rollback, 0, 901)` when [`split_class_and_subclass`] rejects `tok`.
 *
 * # Panics & Invariants
 * - Never panics; maps every invalid class string cleanly onto DAR subcode `901`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed dotted class syntax.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub fn eval_class_token_status(raw: Option<&str>) -> (ContractsStatus, u8, u16) {                                    // | || [B.2] FN_EV     ||
    let Some(tok) = raw else { return (ContractsStatus::Await, 0, 0); };                                             // | || [B.2] EV_NONE   ||
    match split_class_and_subclass(tok) {                                                                            // | || [B.2] EV_M      ||
        Ok((_, sub)) => (ContractsStatus::Proceed, u8::from(sub.is_some()), 0),                                    // ==| || [B.2] EV_OK     ||
        Err(_) => (ContractsStatus::Rollback, 0, 901),                                                               // | || [B.2] EV_ERR    ||
    }                                                                                                                // | || [B.2] EV_ME     ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Four-Level Subsection (`X.Y.Z`) & Group (`X.Y.Z.g`) Hierarchy Audits | Z=0 HIERARCHY ]--------+ || [B.3] HIERARCHY ||
// || | DOC: WHAT - Detects Level-3 Subsections and Level-4 Groups and enforces block ownership & monotonic ordering.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Shared across all 5 Block auditors and `core.rs` with zero duplicated coordinate-parsing state.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Strips Option A vault prefixes cleanly via `super::vault::strip_vault_comment_prefix`.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Subsection/Group Detectors & Monotonic Block Auditor ([STD]) ]------------------------------------- | || [B.3.1] HIER_FN ||
// || | - - [ Group B.3.1.a: `detect_subsection_coord`, `detect_group_coord` & `audit_subsection_group_hierarchy` ] -   | || [GRP] B.3.1.a   ||
/**
 * Strips Option A comment prefixes, outer double-pipe walls, inner rails, and trailing gutter
 * payloads so Subsection (`---[`) and Group (`- - [`) headers parse uniformly.
 *
 * # Arguments
 * - `line`: Raw line slice inside a Block `1..5` chamber.
 *
 * # Returns
 * - `Some(&str)` containing the stripped inner divider prefix, or `None` when `line` ends with
 *   `\` or begins with non-divider prose (`DOC:`, `For ...`, or `@` metadata tags).
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, delegates comment stripping to `super::vault`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: feeds hierarchy detectors.
 */                                                                                                                  // | || [B.3] DOC_SHH   ||
fn strip_hierarchy_header_inner(line: &str) -> Option<&str> {                                                        // | || [B.3] FN_SHH    ||
    if line.trim_end().ends_with('\\') { return None; }                                                              // | || [B.3] SHH_BS    ||
    let mut s = strip_vault_comment_prefix(line).trim_start();                                                       // | || [B.3] SHH_S0    ||
    if let Some(rest) = s.strip_prefix("||") {                                                                       // | || [B.3] SHH_W1    ||
        s = rest.trim_start();                                                                                       // | || [B.3] SHH_W1S   ||
    } else if let Some(rest) = s.strip_prefix('|') {                                                                 // | || [B.3] SHH_W2    ||
        s = rest.trim_start();                                                                                       // | || [B.3] SHH_W2S   ||
    }                                                                                                                // | || [B.3] SHH_WE    ||
    if let Some(pillar) = s.find("||") { s = s[..pillar].trim_end(); }                                               // | || [B.3] SHH_PL    ||
    if let Some(rest) = s.strip_prefix('|') {                                                                        // | || [B.3] SHH_I1    ||
        s = rest.trim_start();                                                                                       // | || [B.3] SHH_I1S   ||
    } else if let Some(rest) = s.strip_prefix(':') {                                                                 // | || [B.3] SHH_I2    ||
        s = rest.trim_start();                                                                                       // | || [B.3] SHH_I2S   ||
    }                                                                                                                // | || [B.3] SHH_IE    ||
    if s.starts_with("DOC:")                                                                                         // | || [B.3] SHH_X1    ||
        || s.starts_with("For Everyday")                                                                             // | || [B.3] SHH_X2    ||
        || s.starts_with("For Intermediate")                                                                         // | || [B.3] SHH_X3    ||
        || s.starts_with("For Senior")                                                                               // | || [B.3] SHH_X4    ||
        || s.starts_with("For Systems")                                                                              // | || [B.3] SHH_X5    ||
        || s.starts_with('@')                                                                                        // | || [B.3] SHH_X6    ||
    {                                                                                                                // | || [B.3] SHH_XB    ||
        return None;                                                                                                 // | || [B.3] SHH_XN    ||
    }                                                                                                                // | || [B.3] SHH_XE    ||
    Some(s)                                                                                                        // ==| || [B.3] SHH_RET   ||
}                                                                                                                    // | || [B.3] FN_SHHE   ||
/**
 * Parses an explicit 3-level Subsection divider (`---[ <B>.<S>.<U>: <Title> ]---`).
 *
 * # Arguments
 * - `line`: Raw line slice inspected for a Level-3 Subsection banner.
 *
 * # Returns
 * - `Some(SubsectionCoord)` when `line` carries a valid block letter (`M/O/B/A/C`), numeric
 *   section, and non-zero numeric subsection index; otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; rejects `subsection == 0`, unknown block letters, and non-ASCII digits.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: wrong block or non-monotonic.
 */                                                                                                                  // | || [B.3] DOC_DSC   ||
#[must_use]                                                                                                          // | || [B.3] MU_DSC    ||
pub fn detect_subsection_coord(line: &str) -> Option<SubsectionCoord> {                                              // | || [B.3] FN_DSC    ||
    let inner = strip_hierarchy_header_inner(line)?;                                                                 // | || [B.3] DSC_IN    ||
    let after_open = inner.strip_prefix("---[")?;                                                                    // | || [B.3] DSC_OP    ||
    let close_idx = after_open.find(']')?;                                                                           // | || [B.3] DSC_CL    ||
    let payload = after_open[..close_idx].trim();                                                                    // | || [B.3] DSC_PL    ||
    let bytes = payload.as_bytes();                                                                                  // | || [B.3] DSC_BY    ||
    if bytes.len() < 5 { return None; }                                                                              // | || [B.3] DSC_LN    ||
    let block = bytes[0] as char;                                                                                    // | || [B.3] DSC_BK    ||
    if !matches!(block, 'M' | 'O' | 'B' | 'A' | 'C') || bytes[1] != b'.' { return None; }                            // | || [B.3] DSC_BC    ||
    let mut i = 2usize;                                                                                              // | || [B.3] DSC_I0    ||
    while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }                                                   // | || [B.3] DSC_IL    ||
    if i == 2 || i >= bytes.len() || bytes[i] != b'.' { return None; }                                               // | || [B.3] DSC_IC    ||
    let section = payload[2..i].parse::<usize>().ok()?;                                                              // | || [B.3] DSC_SC    ||
    let sub_start = i + 1;                                                                                           // | || [B.3] DSC_S0    ||
    let mut j = sub_start;                                                                                           // | || [B.3] DSC_J0    ||
    while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }                                                   // | || [B.3] DSC_JL    ||
    if j == sub_start { return None; }                                                                               // | || [B.3] DSC_JC    ||
    if j < bytes.len() && !matches!(bytes[j], b':' | b' ') { return None; }                                          // | || [B.3] DSC_JT    ||
    let subsection = payload[sub_start..j].parse::<usize>().ok()?;                                                   // | || [B.3] DSC_SB    ||
    if subsection == 0 { return None; }                                                                              // | || [B.3] DSC_SZ    ||
    Some(SubsectionCoord { block, section, subsection })                                                           // ==| || [B.3] DSC_RET   ||
}                                                                                                                    // | || [B.3] FN_DSCE   ||
/**
 * Parses an explicit 4-level Semantic Group divider (`- - [ Group <B>.<S>.<U>.<g>: ... ] - -`).
 *
 * # Arguments
 * - `line`: Raw line slice inspected for a Level-4 Semantic Group banner.
 *
 * # Returns
 * - `Some(GroupCoord)` when `line` carries `Group`/`GROUP`/`group`, valid block letter
 *   (`M/O/B/A/C`), numeric section, non-zero subsection, and lowercase `'a'..='z'` group letter;
 *   otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; rejects uppercase group tags, zero subsections, and truncated coordinates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: orphan or out-of-order group.
 */                                                                                                                  // | || [B.3] DOC_DGC   ||
#[must_use]                                                                                                          // | || [B.3] MU_DGC    ||
pub fn detect_group_coord(line: &str) -> Option<GroupCoord> {                                                        // | || [B.3] FN_DGC    ||
    let inner = strip_hierarchy_header_inner(line)?;                                                                 // | || [B.3] DGC_IN    ||
    let after_open = inner.strip_prefix("- - [").or_else(|| inner.strip_prefix("-- ["))?;                            // | || [B.3] DGC_OP    ||
    let close_idx = after_open.find(']')?;                                                                           // | || [B.3] DGC_CL    ||
    let payload = after_open[..close_idx].trim();                                                                    // | || [B.3] DGC_P0    ||
    let payload = payload                                                                                            // | || [B.3] DGC_P1    ||
        .strip_prefix("Group ")                                                                                      // | || [B.3] DGC_P2    ||
        .or_else(|| payload.strip_prefix("GROUP "))                                                                  // | || [B.3] DGC_P3    ||
        .or_else(|| payload.strip_prefix("group "))?                                                                 // | || [B.3] DGC_P4    ||
        .trim_start();                                                                                               // | || [B.3] DGC_P5    ||
    let bytes = payload.as_bytes();                                                                                  // | || [B.3] DGC_BY    ||
    if bytes.len() < 7 { return None; }                                                                              // | || [B.3] DGC_LN    ||
    let block = bytes[0] as char;                                                                                    // | || [B.3] DGC_BK    ||
    if !matches!(block, 'M' | 'O' | 'B' | 'A' | 'C') || bytes[1] != b'.' { return None; }                            // | || [B.3] DGC_BC    ||
    let mut i = 2usize;                                                                                              // | || [B.3] DGC_I0    ||
    while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }                                                   // | || [B.3] DGC_IL    ||
    if i == 2 || i >= bytes.len() || bytes[i] != b'.' { return None; }                                               // | || [B.3] DGC_IC    ||
    let section = payload[2..i].parse::<usize>().ok()?;                                                              // | || [B.3] DGC_SC    ||
    let sub_start = i + 1;                                                                                           // | || [B.3] DGC_S0    ||
    let mut j = sub_start;                                                                                           // | || [B.3] DGC_J0    ||
    while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }                                                   // | || [B.3] DGC_JL    ||
    if j == sub_start || j + 1 >= bytes.len() || bytes[j] != b'.' { return None; }                                   // | || [B.3] DGC_JC    ||
    let subsection = payload[sub_start..j].parse::<usize>().ok()?;                                                   // | || [B.3] DGC_SB    ||
    if subsection == 0 { return None; }                                                                              // | || [B.3] DGC_SZ    ||
    let group_byte = bytes[j + 1];                                                                                   // | || [B.3] DGC_GB    ||
    if !group_byte.is_ascii_lowercase() { return None; }                                                             // | || [B.3] DGC_GC    ||
    if j + 2 < bytes.len() && !matches!(bytes[j + 2], b':' | b' ') { return None; }                                  // | || [B.3] DGC_GT    ||
    Some(GroupCoord { block, section, subsection, group: group_byte as char })                                     // ==| || [B.3] DGC_RET   ||
}                                                                                                                    // | || [B.3] FN_DGCE   ||
/**
 * Scans one block slice for 3-level `Subsection` (`X.Y.Z`) and 4-level `Group` (`X.Y.Z.<g>`)
 * coordinates, enforcing block ownership, monotonic numbering, and parent-subsection containment.
 *
 * # Arguments
 * - `expected_block`: Expected enclosing block letter (`'M'`, `'O'`, `'B'`, `'A'`, or `'C'`).
 * - `lines`: Ordered slice of lines belonging to that single block.
 * - `start_line`: 1-based source line number of `lines[0]` for accurate error localization.
 *
 * # Returns
 * - `(subsections, groups, errors)` holding every accepted [`SubsectionCoord`], every accepted
 *   [`GroupCoord`], and `(line_no, message)` entries for every hierarchy violation detected.
 *
 * # Panics & Invariants
 * - Never panics; single pass `O(lines.len())`, reports cross-block drift, non-monotonic indices,
 *   orphan groups, and groups placed outside their active parent subsection.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: non-empty `errors` vector.
 */                                                                                                                  // | || [B.3] DOC_ASH   ||
#[must_use]                                                                                                          // | || [B.3] MU_ASH    ||
pub fn audit_subsection_group_hierarchy(                                                                             // | || [B.3] FN_ASH    ||
    expected_block: char,                                                                                            // | || [B.3] ASH_A1    ||
    lines: &[&str],                                                                                                  // | || [B.3] ASH_A2    ||
    start_line: usize,                                                                                               // | || [B.3] ASH_A3    ||
) -> (Vec<SubsectionCoord>, Vec<GroupCoord>, Vec<(usize, String)>) {                                                 // | || [B.3] ASH_SIG   ||
    let mut subsections = Vec::new();                                                                                // | || [B.3] ASH_S     ||
    let mut groups = Vec::new();                                                                                     // | || [B.3] ASH_G     ||
    let mut errors = Vec::new();                                                                                     // | || [B.3] ASH_E     ||
    let mut last_sub_by_sec: BTreeMap<usize, usize> = BTreeMap::new();                                               // | || [B.3] ASH_LS    ||
    let mut seen_subs: BTreeSet<(usize, usize)> = BTreeSet::new();                                                   // | || [B.3] ASH_SS    ||
    let mut last_grp_by_sub: BTreeMap<(usize, usize), char> = BTreeMap::new();                                       // | || [B.3] ASH_LG    ||
    let mut active_sub: Option<(usize, usize)> = None;                                                               // | || [B.3] ASH_AS    ||
    for (rel_idx, raw) in lines.iter().enumerate() {                                                                 // | || [B.3] ASH_LP    ||
        let line_no = start_line + rel_idx;                                                                          // | || [B.3] ASH_LN    ||
        if let Some(sub) = detect_subsection_coord(raw) {                                                            // | || [B.3] ASH_SUB   ||
            if sub.block != expected_block {                                                                         // | || [B.3] ASH_SB    ||
                errors.push((                                                                                        // | || [B.3] ASH_SE0   ||
                    line_no,                                                                                         // | || [B.3] ASH_SE1   ||
                    format!(                                                                                         // | || [B.3] ASH_SE2   ||
                        "Subsection {}.{}.{} belongs to block '{}' but sits in block '{}'",                          // | || [B.3] ASH_SE3   ||
                        sub.block, sub.section, sub.subsection, sub.block, expected_block                            // | || [B.3] ASH_SE4   ||
                    ),                                                                                               // | || [B.3] ASH_SE5   ||
                ));                                                                                                  // | || [B.3] ASH_SE6   ||
            } else {                                                                                                 // | || [B.3] ASH_SOK   ||
                if let Some(&prev) = last_sub_by_sec.get(&sub.section) && sub.subsection <= prev {                   // | || [B.3] ASH_SM0   ||
                    errors.push((                                                                                    // | || [B.3] ASH_SM1   ||
                        line_no,                                                                                     // | || [B.3] ASH_SM2   ||
                        format!(                                                                                     // | || [B.3] ASH_SM3   ||
                            "Non-monotonic Subsection {}.{}.{} after {}.{}.{}",                                      // | || [B.3] ASH_SM4   ||
                            sub.block, sub.section, sub.subsection, sub.block, sub.section, prev                     // | || [B.3] ASH_SM5   ||
                        ),                                                                                           // | || [B.3] ASH_SM6   ||
                    ));                                                                                              // | || [B.3] ASH_SM7   ||
                }                                                                                                    // | || [B.3] ASH_SME   ||
                last_sub_by_sec.insert(sub.section, sub.subsection);                                                 // | || [B.3] ASH_SI1   ||
                seen_subs.insert((sub.section, sub.subsection));                                                     // | || [B.3] ASH_SI2   ||
                active_sub = Some((sub.section, sub.subsection));                                                    // | || [B.3] ASH_SI3   ||
                subsections.push(sub);                                                                               // | || [B.3] ASH_SI4   ||
            }                                                                                                        // | || [B.3] ASH_SBE   ||
        } else if let Some(grp) = detect_group_coord(raw) {                                                          // | || [B.3] ASH_GRP   ||
            if grp.block != expected_block {                                                                         // | || [B.3] ASH_GB    ||
                errors.push((                                                                                        // | || [B.3] ASH_GE0   ||
                    line_no,                                                                                         // | || [B.3] ASH_GE1   ||
                    format!(                                                                                         // | || [B.3] ASH_GE2   ||
                        "Group {}.{}.{}.{} belongs to block '{}' but sits in block '{}'",                            // | || [B.3] ASH_GE3   ||
                        grp.block, grp.section, grp.subsection, grp.group, grp.block, expected_block                 // | || [B.3] ASH_GE4   ||
                    ),                                                                                               // | || [B.3] ASH_GE5   ||
                ));                                                                                                  // | || [B.3] ASH_GE6   ||
            } else {                                                                                                 // | || [B.3] ASH_GOK   ||
                let parent = (grp.section, grp.subsection);                                                          // | || [B.3] ASH_GP    ||
                if !seen_subs.contains(&parent) {                                                                    // | || [B.3] ASH_GO0   ||
                    errors.push((                                                                                    // | || [B.3] ASH_GO1   ||
                        line_no,                                                                                     // | || [B.3] ASH_GO2   ||
                        format!(                                                                                     // | || [B.3] ASH_GO3   ||
                            "Orphan Group {}.{}.{}.{} has no enclosing Subsection {}.{}.{}",                         // | || [B.3] ASH_GO4   ||
                            grp.block, grp.section, grp.subsection, grp.group,                                       // | || [B.3] ASH_GO5   ||
                            grp.block, grp.section, grp.subsection                                                   // | || [B.3] ASH_GO6   ||
                        ),                                                                                           // | || [B.3] ASH_GO7   ||
                    ));                                                                                              // | || [B.3] ASH_GO8   ||
                } else if active_sub != Some(parent) {                                                               // | || [B.3] ASH_GA0   ||
                    errors.push((                                                                                    // | || [B.3] ASH_GA1   ||
                        line_no,                                                                                     // | || [B.3] ASH_GA2   ||
                        format!(                                                                                     // | || [B.3] ASH_GA3   ||
                            "Group {}.{}.{}.{} placed outside active Subsection {}.{}.{}",                           // | || [B.3] ASH_GA4   ||
                            grp.block, grp.section, grp.subsection, grp.group,                                       // | || [B.3] ASH_GA5   ||
                            grp.block, grp.section, grp.subsection                                                   // | || [B.3] ASH_GA6   ||
                        ),                                                                                           // | || [B.3] ASH_GA7   ||
                    ));                                                                                              // | || [B.3] ASH_GA8   ||
                }                                                                                                    // | || [B.3] ASH_GOE   ||
                if let Some(&prev_g) = last_grp_by_sub.get(&parent) && grp.group <= prev_g {                         // | || [B.3] ASH_GM0   ||
                    errors.push((                                                                                    // | || [B.3] ASH_GM1   ||
                        line_no,                                                                                     // | || [B.3] ASH_GM2   ||
                        format!(                                                                                     // | || [B.3] ASH_GM3   ||
                            "Non-monotonic Group {}.{}.{}.{} after .{prev_g}",                                       // | || [B.3] ASH_GM4   ||
                            grp.block, grp.section, grp.subsection, grp.group                                        // | || [B.3] ASH_GM5   ||
                        ),                                                                                           // | || [B.3] ASH_GM6   ||
                    ));                                                                                              // | || [B.3] ASH_GM7   ||
                }                                                                                                    // | || [B.3] ASH_GME   ||
                last_grp_by_sub.insert(parent, grp.group);                                                           // | || [B.3] ASH_GI1   ||
                groups.push(grp);                                                                                    // | || [B.3] ASH_GI2   ||
            }                                                                                                        // | || [B.3] ASH_GBE   ||
        }                                                                                                            // | || [B.3] ASH_IF    ||
    }                                                                                                                // | || [B.3] ASH_LPE   ||
    (subsections, groups, errors)                                                                                  // ==| || [B.3] ASH_RET   ||
}                                                                                                                    // | || [B.3] FN_ASHE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience Body Rationale & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps every contract line and numbered block outline clean, ordered, and honest.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 9 contract/tier/hierarchy primitives beneath `core.rs` and all 5 Block     : || [B.4] INTERMED  ||
// ||   :   auditors so dotted classes, pipe KV tokens, and `X.Y.Z.<g>` coordinates share one exact implementation.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2E (`0x10`) leaf chaining `ERROR_SEALED` and              : || [B.4] ENGINE    ||
// ||   :   `VAULT_SEALED`, lifting contract parsing out of `core.rs` and `auditors/framework/metadata` cleanly.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | bounds_checked=true | no_leak=true | audience=tri                          : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [PROTO] DAR QA | AUDIT --> CLOSING | Contracts QA Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Map | [A.1] VERIFY | [A.2] VALIDATE | [A.3] TRIAD | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 7 const assertions locking Rev 5, baton `0x10`, seals & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] contracts_audit  : Non-destructive probe across classes, KV, tiers & hierarchies.  | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    [STD]     Signal Triad/DAR : `contracts_triad_gate`, 4-Signal Quad & O(1) `DAR_MAP` table.   | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     4-Sec Unit Suite : 4 inline `#[cfg(test)]` tests exercising `E-CORE-0901..0904`.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     Proof Sheet      : `contracts_static_proof` & 1x `contracts_proof_sheet` (`0x10`). | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [STD]     Audit Contract   : Tri-Audience WHY + `@audit_contract` handoff to Block 5.        | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Static Calipers & Downward Seal Locks | Z=0 COMPILE_TIME ]------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, baton `0x10`, Rung-1/2D seals, block/tier tables & 20B/16B POD sizes at compile time.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost static calipers catch schema-tier or ABI drift before any contract parser executes.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` assertions spanning Rung 1 -> 2D -> 2E.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Contract Table, Downward Seal & ABI Assertions ([MIN/REQ]) ]-------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Seven Static Calipers for Rung 2E Contracts ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CONTRACTS_REV == 5 && CONTRACTS_BATON_BIT == 0x10);                                            // | || [A.1] CHK_REV   ||
const _: () = assert!(ERROR_SEALED == 1 && VAULT_SEALED == 1 && vault_static_proof());                               // | || [A.1] CHK_SLD   ||
const _: () = assert!(CONTRACT_BLOCK_LETTERS.len() == 5 && SCHEMA_TIERS.len() == 4);                                 // | || [A.1] CHK_TBL   ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_D12A  ||
    DIAG_CONTRACT_BAD_CLASS.subcode == 901 && DIAG_CONTRACT_BAD_KV.subcode == 902                                    // | || [A.1] CHK_D12B  ||
);                                                                                                                   // | || [A.1] CHK_D12E  ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_D34A  ||
    DIAG_CONTRACT_BAD_HIERARCHY.subcode == 903 && DIAG_CONTRACT_SELF_AUDIT.subcode == 904                            // | || [A.1] CHK_D34B  ||
);                                                                                                                   // | || [A.1] CHK_D34E  ||
const _: () = assert!(core::mem::size_of::<ContractsFlightCard>() == 20);                                            // | || [A.1] CHK_FC    ||
const _: () = assert!(core::mem::size_of::<ContractsProofSheet>() == 16);                                          // ==| || [A.1] CHK_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Contract Self-Audit | Z=0 RUNTIME_AUDIT ]-----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes dotted classes, strict/owned pipe KV, schema tiers & 4-level hierarchy ordering safely.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms contract parsing holds identically across all 5 blocks before releasing baton `0x10`.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `contracts_self_audit` returning `Err("... (E-CORE-0904)")` on any regression.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Rung-2E Contract Self-Audit ([MIN/REQ]) ]------------------------------------------ | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: Class Split, Pipe KV & Hierarchy Order Verification ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive self-audit verifying `common::contracts` parsers and hierarchy checks.
 *
 * # Arguments
 * - None; probes schema-tier matching, dotted-class splitting, strict/owned pipe-KV parsing,
 *   and 4-level subsection/group hierarchy enforcement purely in memory.
 *
 * # Returns
 * - `Ok(())` when all nominal and adversarial contract checks hold cleanly.
 *
 * # Errors
 * - Returns `Err(&'static str)` tagged `E-CORE-0904` if any contract parser invariant drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: contract self-audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn contracts_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let pairs = parse_pipe_kv_pairs("class=rust_body.bin | no_leak=true");                                           // | || [A.2] SA_P      ||
    let strict = parse_contract_kv_tokens("class=rust_body.bin | no_leak=true");                                     // | || [A.2] SA_S      ||
    let lines = [                                                                                                    // | || [A.2] SA_L0     ||
        "// || | ---[ B.1.1: Core ]--- | ||",                                                                        // | || [A.2] SA_L1     ||
        "// || | - - [ Group B.1.1.a: Item ] - - | ||",                                                              // | || [A.2] SA_L2     ||
    ];                                                                                                               // | || [A.2] SA_LE     ||
    let (subs, grps, errs) = audit_subsection_group_hierarchy('B', &lines, 1);                                       // | || [A.2] SA_H      ||
    if !is_valid_schema_tier("standard")                                                                             // | || [A.2] SA_C1     ||
        || is_valid_schema_tier("unknown_tier")                                                                      // | || [A.2] SA_C2     ||
        || split_dotted_class("rust_body.bin") != ("rust_body", Some("bin"))                                         // | || [A.2] SA_C3     ||
        || split_class_and_subclass("rust_body.bin").is_err()                                                        // | || [A.2] SA_C4     ||
        || split_class_and_subclass("bad.a.b").is_ok()                                                               // | || [A.2] SA_C5     ||
        || pairs.len() != 2                                                                                          // | || [A.2] SA_C6     ||
        || strict.as_ref().map_or(0, Vec::len) != 2                                                                  // | || [A.2] SA_C7     ||
        || subs.len() != 1                                                                                           // | || [A.2] SA_C8     ||
        || grps.len() != 1                                                                                           // | || [A.2] SA_C9     ||
        || !errs.is_empty()                                                                                          // | || [A.2] SA_C10    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("common::contracts self-audit failed: contract parser drifted (E-CORE-0904)");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `contracts_triad_gate` over an optional class token and pins 4-Signal Quad + O(1) `DAR_MAP`.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks before Block 5 issues a Contracts Flight Card.         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `contracts_self_audit()` then evaluates `eval_class_token_status(raw)`.                       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Rung-2E Signal Triad Gate & DAR Coordinates ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Contract Triad Interlock & O(1) DAR Fault Map ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `common::contracts` Signal Triad gate over `raw`, returning [`ContractsStatus`].
 *
 * # Arguments
 * - `raw`: Optional dotted `class=` token slice (`None` yields `ContractsStatus::Await`).
 *
 * # Returns
 * - [`ContractsStatus::Halt`] on self-audit failure, else [`eval_class_token_status`] verdict.
 *
 * # Panics & Invariants
 * - Never panics; fails closed (`Halt`) when [`contracts_self_audit`] fails ahead of parsing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed dotted class syntax.
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: preflight self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn contracts_triad_gate(raw: Option<&str>) -> ContractsStatus {                                                  // | || [A.3] FN_TG     ||
    if contracts_self_audit().is_err() {                                                                             // | || [A.3] TG_CHK    ||
        return ContractsStatus::Halt;                                                                                // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_CE     ||
    eval_class_token_status(raw).0                                                                                 // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2E Contract Parser Signal Semantics            | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_tables_20B@R20 | A.2=contracts_audit@R10 | A.3=triad_gate@R15 | A.4=contracts_tests@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Contracts Unit Suite | Z=0 UNIT_TESTS ]-----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests covering classes, strict KV, orphan groups & 16B Proof Sheet.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms exact hierarchy rejection and `E-CORE-0901..0904` DAR tags under `cargo test`.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Strictly `#[cfg(test)]` inside Block 4; zero test leakage into production builds.                   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Contracts Unit Tests ([STD]) ]-------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies nominal dotted class splitting, Flight Card clearance, and
     * C.4 `commit_split_class` acceptance (`B.1`/`B.2`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if `"rust_body.lib"` fails to commit `("rust_body", Some("lib"))`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0901..0904 | Tryte5 243..249]`: verifies clean `+1:PROCEED` (`0` faults).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_contracts_sec1_always_pass_class_and_commit() {                                                          // | || [A.4] SEC1_PASS ||
        let card = contracts_flight_card(Some("rust_body.lib"));                                                     // | || [A.4] T1_CARD   ||
        assert_eq!(project_contracts_rail_label(&card), "CLEAR:PROCEED");                                            // | || [A.4] T1_RAIL   ||
        assert_eq!(card.has_subclass, 1);                                                                            // | || [A.4] T1_SUB    ||
        assert!(can_commit_contracts_card(&card));                                                                   // | || [A.4] T1_CAN    ||
        assert_eq!(commit_split_class(&card, "rust_body.lib"), Ok(("rust_body", Some("lib"))));                      // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): proves malformed dotted class tokens map to `E-CORE-0901` rollback and
     * empty pipe KV segments reject cleanly (`B.1`/`B.2`/`C.2`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if malformed class or empty pipe KV tokens slip past validation.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: rejected `"BAD..CLASS"`.
     * - `[E-CORE-0902 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: rejected `"k=v | | a=b"`.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_contracts_sec2_never_fail_bad_class_and_kv() {                                                           // | || [A.4] SEC2_FAIL ||
        let bad = contracts_flight_card(Some("BAD..CLASS"));                                                         // | || [A.4] T2_BAD    ||
        assert_eq!(project_contracts_rail_label(&bad), "THROW:ROLLBACK");                                            // | || [A.4] T2_RL     ||
        assert_eq!(project_contracts_diag_tag(&bad), "E-CORE-0901");                                                 // | || [A.4] T2_TAG    ||
        assert_eq!(commit_split_class(&bad, "BAD..CLASS"), Err("E-CORE-0901"));                                      // | || [A.4] T2_ERR    ||
        assert!(parse_contract_kv_tokens("k=v | | a=b").is_none());                                                  // | || [A.4] T2_KV     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants): proves `audit_subsection_group_hierarchy` catches orphan groups and
     * cross-block subsection coordinates (`B.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if either the orphan group or wrong-block subsection is missed.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0903 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: orphan/cross-block errors.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_contracts_sec3_invariants_orphan_and_wrong_block() {                                                     // | || [A.4] SEC3_INV  ||
        let lines = [                                                                                                // | || [A.4] T3_L0     ||
            "// || | - - [ Group B.1.1.a: Orphan ] - - | ||",                                                        // | || [A.4] T3_L1     ||
            "// || | ---[ M.1.1: Wrong Block ]--- | ||",                                                             // | || [A.4] T3_L2     ||
        ];                                                                                                           // | || [A.4] T3_LE     ||
        let (_, _, errs) = audit_subsection_group_hierarchy('B', &lines, 10);                                        // | || [A.4] T3_H      ||
        assert_eq!(errs.len(), 2);                                                                                   // | || [A.4] T3_EC     ||
        assert!(errs[0].1.contains("Orphan Group"));                                                                 // | || [A.4] T3_E0     ||
        assert!(errs[1].1.contains("belongs to block 'M'"));                                                         // | || [A.4] T3_E1     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies `is_contracts_ready`, `contracts_status`, `CONTRACTS_MODULE_ID`,
     * and 16-byte `contracts_proof_sheet` baton issuance vs. withholding (`A.5`/`C.1`/`C.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if `contracts_proof_sheet` fails to emit `0x10` on valid tokens or
     *   fails to withhold `earned_baton` (`escalation_code = 901`) on `"UPPER"`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `ps_bad.escalation_code == 901`.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_contracts_sec4_emergence_proof_sheet_and_readiness() {                                                   // | || [A.4] SEC4_EMER ||
        let ps_ok = contracts_proof_sheet(Some("rust_closing.mod_hub"));                                             // | || [A.4] T4_OK     ||
        let ps_aw = contracts_proof_sheet(None);                                                                     // | || [A.4] T4_AW     ||
        let ps_bad = contracts_proof_sheet(Some("UPPER"));                                                           // | || [A.4] T4_BAD    ||
        assert!(is_contracts_ready());                                                                               // | || [A.4] T4_RDY    ||
        assert_eq!(contracts_status(), "READY");                                                                     // | || [A.4] T4_STS    ||
        assert_eq!(ps_ok.earned_baton >> 16, CONTRACTS_BATON_BIT);                                                   // | || [A.4] T4_B1     ||
        assert_eq!(ps_aw.t4_verdict, 0);                                                                             // | || [A.4] T4_AW0    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 901);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(CONTRACTS_MODULE_ID, "omnicode.track7.validator.omnicheck.common.contracts");                     // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ContractsProofSheet` evaluating Sec 1..4 once (`1x`) and releasing `earned_baton`. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Interlocks downward on Rung 1/2D seals and supplies earned baton `0x10` upward to `common/mod.rs`.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `contracts_static_proof` certifies Sec 1 at compile time; `contracts_proof_sheet` drives `C.1`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `contracts_static_proof` & `contracts_proof_sheet` ] - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1/2D seals, tables, baton `0x10`, and POD sizes.
 *
 * # Arguments
 * - None; pure compile-time verification over `O.3`, `O.4`, and downward `ERROR_SEALED` /
 *   `VAULT_SEALED` constants.
 *
 * # Returns
 * - `true` iff all Rung-2E static calipers and downward Rung-1/2D seals hold.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `sec1_verify = -2`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn contracts_static_proof() -> bool {                                                                      // | || [A.5] FN_SP     ||
    ERROR_SEALED == 1                                                                                                // | || [A.5] SP_1      ||
        && VAULT_SEALED == 1                                                                                         // | || [A.5] SP_2      ||
        && vault_static_proof()                                                                                      // | || [A.5] SP_3      ||
        && CONTRACTS_REV == 5                                                                                        // | || [A.5] SP_4      ||
        && CONTRACTS_BATON_BIT == 0x10                                                                               // | || [A.5] SP_5      ||
        && CONTRACT_BLOCK_LETTERS.len() == 5                                                                         // | || [A.5] SP_6      ||
        && SCHEMA_TIERS.len() == 4                                                                                   // | || [A.5] SP_7      ||
        && core::mem::size_of::<ContractsFlightCard>() == 20                                                         // | || [A.5] SP_8      ||
        && core::mem::size_of::<ContractsProofSheet>() == 16                                                       // ==| || [A.5] SP_9      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`ContractsProofSheet`].
 *
 * Combines compile-time [`contracts_static_proof`] (Sec 1), [`contracts_self_audit`] (Sec 2),
 * [`eval_class_token_status`] (Sec 3), and emergent readiness (Sec 4) in one pass.
 *
 * # Arguments
 * - `raw`: Optional dotted `class=` token slice (`None` yields `t4_verdict = 0`, valid baton).
 *
 * # Returns
 * - Fixed 16-byte [`ContractsProofSheet`] releasing `CONTRACTS_BATON_BIT` (`0x10`) in the upper
 *   16 bits of `earned_baton` strictly when `validity > 0 && t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * - Never panics; monotone meet `t4_verdict = min(sec1..4)`, fails closed on Sec 1/2 drift.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `escalation_code = 901`.
 * - `[E-CORE-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `escalation_code = 904` on audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn contracts_proof_sheet(raw: Option<&str>) -> ContractsProofSheet {                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if contracts_static_proof() { 1 } else { -2 };                                                    // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && contracts_self_audit().is_ok() { 1 } else { -2 };                                  // | || [A.5] PS_S2     ||
    let (ev_st, _, ev_code) = if sec2 > 0 {                                                                          // | || [A.5] PS_S3A    ||
        eval_class_token_status(raw)                                                                                 // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        (ContractsStatus::Halt, 0, 904)                                                                              // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec3: i8 = ev_st as i8;                                                                                      // | || [A.5] PS_S3     ||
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
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        904                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        ev_code                                                                                                      // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CONTRACTS_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    ContractsProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies contract syntax and numbered block outlines hold before any file audit runs.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 const calipers, non-destructive `contracts_self_audit`, Signal Triad,    : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests & 1x `contracts_proof_sheet` driving Block 5 Flight Cards and split commits.       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2E DAR airlock interlocking downward on Rung 1 and 2D     : || [A.6] ENGINE    ||
// ||   :   and releasing earned baton `0x10` upward to `common/mod.rs` with zero upward crate imports.                 : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `contracts_flight_card`, `execute_class_check`, readiness probes.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 exits.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CONTRACTS_MODULE_ID`, `CONTRACTS_SEALED` & Block 4 A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_contracts_card`, `commit_split_class` & contract.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `contracts_proof_sheet` once (`1x`), populates 20B `ContractsFlightCard` & probes.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees callers never accept malformed class tokens before Block 4 clears them.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `contracts_flight_card`, `execute_class_check`, `is_contracts_ready` & `contracts_status`.          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Contract Execution Port ([MIN/REQ]) ]------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`ContractsFlightCard`] from Block 4 `A.5` [`contracts_proof_sheet`].
 *
 * # Arguments
 * - `raw` - Optional dotted class string evaluated through Block 4 `A.5`.
 *
 * # Returns
 * A stack-allocated [`ContractsFlightCard`] carrying earned baton bit `0x10`, pair count,
 * subclass flag, Tryte5 trunk byte, and Double-Rail Macro/Micro posture.
 *
 * # Panics & Invariants
 * Never panics. Executes [`contracts_proof_sheet`] once (`1x`) and zeroes `baton_mask` on fault.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0900 | Tryte5 246 Proceed]` - Valid dotted class (`baton_mask = 0x10`).
 * - `[I-CORE-0900 | Tryte5 245 Await]` - `None` input resting calmly (`baton_mask = 0x10`).
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Malformed class token (`dar_code = 901`).
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Preflight self-audit trip (`dar_code = 904`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn contracts_flight_card(raw: Option<&str>) -> ContractsFlightCard {                                             // | || [C.1] FN_FC     ||
    let ps = contracts_proof_sheet(raw);                                                                             // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (st, has_subclass, _) = if ps.sec2_validate > 0 {                                                            // | || [C.1] FC_E0     ||
        eval_class_token_status(raw)                                                                                 // | || [C.1] FC_E1     ||
    } else {                                                                                                         // | || [C.1] FC_E2     ||
        (ContractsStatus::Halt, 0, 904)                                                                              // | || [C.1] FC_E3     ||
    };                                                                                                               // | || [C.1] FC_EE     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        901 | 902 => Tryte5Trunk::TrapBus.as_u8(),                                                                   // | || [C.1] FC_T1     ||
        903 => Tryte5Trunk::TrapBounds.as_u8(),                                                                      // | || [C.1] FC_T2     ||
        904 => Tryte5Trunk::Halt.as_u8(),                                                                            // | || [C.1] FC_T3     ||
        _ if ps.t4_verdict == 0 => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_T4     ||
        _ => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T5     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let pair_count = u32::from(st == ContractsStatus::Proceed);                                                      // | || [C.1] FC_PC     ||
    ContractsFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        rev: CONTRACTS_REV,                                                                                          // | || [C.1] FC_REV    ||
        baton_mask: if ready { CONTRACTS_BATON_BIT } else { 0x00 },                                                  // | || [C.1] FC_BTN    ||
        pair_count,                                                                                                  // | || [C.1] FC_CNT    ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DAR    ||
        has_subclass,                                                                                                // | || [C.1] FC_SUB    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tier_valid: u8::from(ready),                                                                                 // | || [C.1] FC_TV     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`contracts_triad_gate`] on `raw` and returns `Ok(())` or its [`ContractsStatus`].
 *
 * # Arguments
 * - `raw` - Candidate dotted `<root>` or `<root>.<subclass>` contract class string.
 *
 * # Returns
 * `Ok(())` when the Signal Triad evaluates to `Proceed` or `Await`.
 *
 * # Errors
 * Returns `Err(ContractsStatus::Rollback)` on malformed class syntax, or
 * `Err(ContractsStatus::Halt)` if preflight self-audit fails.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; delegates directly to Block 4 `A.3` [`contracts_triad_gate`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Malformed class syntax (`ContractsStatus::Rollback`).
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Self-audit or seal trip (`ContractsStatus::Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_class_check(raw: &str) -> Result<(), ContractsStatus> {                                               // | || [C.1] FN_EX     ||
    match contracts_triad_gate(Some(raw)) {                                                                          // | || [C.1] EX_M      ||
        ContractsStatus::Proceed | ContractsStatus::Await => Ok(()),                                               // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `common::contracts` earns a non-zero baton via [`contracts_proof_sheet`].
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when Block 4 `A.5` emits a non-zero `earned_baton` on `None`; otherwise `false`.
 *
 * # Panics & Invariants
 * Never panics. Executes a single `1x` preflight proof-sheet pass with zero allocations.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0900 | Tryte5 245 Await]` - `true` (Rung-2E leaf ready on standby).
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - `false` (preflight self-audit or seal trip).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_contracts_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    contracts_proof_sheet(None).earned_baton != 0                                                                    // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2E telemetry probes.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_contracts_ready`] succeeds; otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Always returns a static 7-bit ASCII uppercase telemetry token.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0900 | Tryte5 245 Await]` - `"READY"` telemetry status.
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - `"UNAVAILABLE"` telemetry status.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn contracts_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_contracts_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ContractsFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR tags.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes malformed class, KV, and hierarchy violations straight to exact DAR codes.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Valid dotted class/contract -> baton 0x10 & FlightCard clear )                      | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Absent optional token resting calmly at Tryte5 245 Await )                          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bad class 0901, KV 0902, or hierarchy 0903 routed into DAR )                        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Downward seal or self-audit E-CORE-0904 locks closed )                              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`ContractsFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card` - Reference to the [`ContractsFlightCard`] emitted by [`contracts_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` prioritizing `macro_cpi <= 0` fail-closed before micro checks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0900 | Tryte5 246 Proceed]` - `"CLEAR:PROCEED"` posture.
 * - `[I-CORE-0900 | Tryte5 245 Await]` - `"CLEAR:AWAIT"` posture.
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - `"THROW:ROLLBACK"` posture (also `0902`/`0903`).
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - `"TRIP:HALT"` posture.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_contracts_rail_label(card: &ContractsFlightCard) -> &'static str {                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (ContractsStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (ContractsStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (ContractsStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`ContractsFlightCard`] onto its in-band Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card` - Reference to the [`ContractsFlightCard`] to project.
 *
 * # Returns
 * A byte guaranteed to lie in `243..=255` (`Tryte5Trunk::Halt` when `macro_cpi <= 0`,
 * `card.tryte5_trunk` when `>= 243`, or `Tryte5Trunk::NullSentinel` otherwise).
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` clamping out-of-band values to `255` (`NullSentinel`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Forced when `card.macro_cpi <= 0`.
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Passed through for class/KV faults (`0902`).
 * - `[E-CORE-0903 | Tryte5 249 TrapBounds]` - Passed through for hierarchy faults.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_contracts_tryte5(card: &ContractsFlightCard) -> u8 {                                            // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NULL  ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`ContractsFlightCard`] onto its canonical Rung-2E diagnostic tag string.
 *
 * # Arguments
 * - `card` - Reference to the [`ContractsFlightCard`] to map.
 *
 * # Returns
 * Static tag `"E-CORE-0901"`, `"E-CORE-0902"`, `"E-CORE-0903"`, `"E-CORE-0904"`,
 * `"I-CORE-0900"`, or `"T-CORE-0900"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn`; `macro_cpi <= 0` always resolves to `"E-CORE-0904"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Malformed class syntax tag.
 * - `[E-CORE-0902 | Tryte5 248 TrapBus]` - Malformed KV contract line tag.
 * - `[E-CORE-0903 | Tryte5 249 TrapBounds]` - Hierarchy outline fault tag.
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Self-audit or seal trip tag.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_contracts_diag_tag(card: &ContractsFlightCard) -> &'static str {                                // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 904 {                                                                 // | || [C.2] PDT_904   ||
        "E-CORE-0904"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            901 => "E-CORE-0901",                                                                                    // | || [C.2] PDT_901   ||
            902 => "E-CORE-0902",                                                                                    // | || [C.2] PDT_902   ||
            903 => "E-CORE-0903",                                                                                    // | || [C.2] PDT_903   ||
            _ if card.micro_si == (ContractsStatus::Await as i8) => "I-CORE-0900",                                   // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0900",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-2E Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CONTRACTS_MODULE_ID` matching Block 1 `@id` and `CONTRACTS_SEALED` earned Rung-2E baton. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/common/mod.rs` an O(1) compile-time leaf seal (`CONTRACTS_SEALED == 1`).                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `common::contracts` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.common.contracts"`. Non-empty 7-bit ASCII string checked
 * at compile time in [`can_commit_contracts_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Empty or mismatched identity fails Rung-2E commit gates.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CONTRACTS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.common.contracts";                        // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `common::contracts` (`1`).
 *
 * # Value & Invariants
 * `1u32`. Read downward by `common::mod` in `const` assertions to confirm Rung-2E closure in
 * `O(1)` without re-climbing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Zero seal halts Rung-2E and Rung-2 hub assembly.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CONTRACTS_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_contracts_card` & `commit_split_class`) + gate.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents malformed contract class strings from entering Block 1..5 schema routing tables.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_contracts_card` checks 20B POD pins in `const fn`; `commit_split_class` emits tuple.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Class-Split Gate ([STD]) ]------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Dotted-Class Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit contract parser outputs.
 *
 * # Arguments
 * - `card` - Reference to the [`ContractsFlightCard`] evaluated under Commit Law pins.
 *
 * # Returns
 * `true` only when `CONTRACTS_SEALED == 1`, [`contracts_static_proof`] holds,
 * `rev == CONTRACTS_REV`, `baton_mask == CONTRACTS_BATON_BIT`, `macro_cpi > 0`,
 * `micro_si >= Await`, `dar_code == 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` rejecting `-1:ROLLBACK` and `NULL:HALT` cards unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0900 | Tryte5 246 Proceed]` - Commit permitted (`true`).
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Refused when `dar_code != 0` (`false`).
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Refused when `macro_cpi <= 0` or seal invalid (`false`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_contracts_card(card: &ContractsFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    CONTRACTS_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && contracts_static_proof()                                                                                  // | || [C.4] CAN_SP    ||
        && !CONTRACTS_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.rev == CONTRACTS_REV                                                                                 // | || [C.4] CAN_REV   ||
        && card.baton_mask == CONTRACTS_BATON_BIT                                                                    // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (ContractsStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_contracts_card`] + syntax before emitting `(root, subclass)`.
 *
 * # Type Parameters
 * - `'a` - Borrow lifetime tying the emitted `(root, subclass)` slices directly to `raw`.
 *
 * # Arguments
 * - `card` - Precomputed [`ContractsFlightCard`] proving Rung-2E clearance.
 * - `raw` - Candidate dotted `<root>` or `<root>.<subclass>` contract class string.
 *
 * # Returns
 * `Ok((&'a str, Option<&'a str>))` containing the validated root class and optional subclass.
 *
 * # Errors
 * Returns `Err(project_contracts_diag_tag(card))` if [`can_commit_contracts_card`] fails, or
 * `Err("E-CORE-0901")` when `raw` violates dotted class grammar.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; borrows slices directly from `raw`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0901 | Tryte5 248 TrapBus]` - Malformed class syntax refusal tag.
 * - `[E-CORE-0902 | Tryte5 248 TrapBus]` - Malformed KV card refusal tag.
 * - `[E-CORE-0903 | Tryte5 249 TrapBounds]` - Hierarchy card refusal tag.
 * - `[E-CORE-0904 | Tryte5 243 Halt]` - Self-audit or unsealed card refusal tag.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_split_class<'a>(                                                                                       // | || [C.4] FN_CMT    ||
    card: &ContractsFlightCard,                                                                                      // | || [C.4] CMT_A1    ||
    raw: &'a str,                                                                                                    // | || [C.4] CMT_A2    ||
) -> Result<(&'a str, Option<&'a str>), &'static str> {                                                              // | || [C.4] CMT_SIG   ||
    if !can_commit_contracts_card(card) {                                                                            // | || [C.4] CMT_C1    ||
        return Err(project_contracts_diag_tag(card));                                                                // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    split_class_and_subclass(raw).map_err(|_| "E-CORE-0901")                                                       // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0901..0904.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Keeps contract lines and 4-level numbered outlines faithful across every file.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 9 contract/hierarchy parsers, 20B/16B PODs, live `C.2` projectors, and     : || [C.5] INTERMED  ||
// ||   :   `C.4` commit gates cleanly under `class=rust_closing.lib`.                                                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2E (`0x10`) leaf chaining `ERROR_SEALED` and              : || [C.5] ENGINE    ||
// ||   :   `VAULT_SEALED`, publishing `CONTRACTS_MODULE_ID`, `CONTRACTS_SEALED`, and ALGO-02 V2 3rd key cleanly.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid dotted class / contract commits `(root, sub)` cleanly (`0x10`).      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Absent optional token rests calmly at Tryte5 245 without error.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Bad class `0901`, KV `0902`, or hierarchy `0903` routes into DAR.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken downward seal or self-audit (`E-CORE-0904`) locks closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Revelation 3:16 (open:WEB) [C126.157[0++00]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "So, because you are lukewarm, and neither hot nor cold, I will vomit you out of my mouth."                 : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
