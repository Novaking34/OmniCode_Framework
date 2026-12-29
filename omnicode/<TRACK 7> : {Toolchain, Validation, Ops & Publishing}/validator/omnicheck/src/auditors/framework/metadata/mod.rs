// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung-6A Block 1 Metadata Hub    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-heap hub chassis, seams & laws.      | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Mod-Hub Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/framework/metadata/mod.rs                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.metadata                                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung-6A - Block 1 Metadata Capsule Hub (3 Leaves `0x07` -> Capsule Baton `0x01`)         | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-22                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-26                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Hub Seams ([MIN/REQ]) ]------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Orchestrate Block 1 `types`, `scan` & `verify` (`0x07`) Into Capsule Baton `0x01`                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6A Block 1 Metadata Capsule Hub)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | zero-heap | Rust 2024 | zero_unsafe | repr_c                                         | || [M.5] PROFILE   ||
// || | @scale         O(1) 3-leaf baton rollup (`0x01|0x02|0x04 == 0x07`) -> Framework Capsule Bit `0x01`              | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=0x07 (3 leaves) | MAX=0x01 Framework Bit 0             | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         below: Rungs 1..5 (`0x003F`) | children: types, scan, verify | out: opening..closing, framework  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward cycles (`auditors::cmake` severed); strictly downward over Rungs `1..5` (`0x3F`). | || [M.6] INVAR 2   ||
// || |                3. Capsule baton `0x01` commits strictly when all 3 leaves (`0x01|0x02|0x04 == 0x07`) clear.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Nehemiah 2:8                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And a letter unto Asaph the keeper of the king's forest, that he may give me timber to make beams for the  : || [Z:-1] KJV_TXT  ||
// ||   :    gates of the palace which appertained to the house..."                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Exodus 35:17                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "the hangings of the court, its pillars, their sockets, and the screen for the gate of the court;"          : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C50.165[+--0-]] (Nehemiah 2:8) | [C10.118[000-0]] (Exodus 35:17) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     A faithful doorway names every beam, pillar, and socket before granting entry to the house     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6e8bb961152846b146fc0353:2ef6789716022241476b09e8e6e0fb7f11ca6a02bbb0f1d1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides one clear entry point for checking Block 1 headers across code, scripts,    : || [M.8] HUMAN     ||
// ||   :     pure JSON, JSONC, docs, and non-templated text files without false format mismatches.                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `types`, `scan`, and `verify`, re-exports every canonical Block 1       : || [M.8] INTERMED  ||
// ||   :     API cleanly, and rolls leaf proofs (`0x01|0x02|0x04 == 0x07`) into Capsule Baton `0x01`.                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-heap `rust_mod_hub` strictly downward over Rungs `1..5`          : || [M.8] ENGINE    ||
// ||   :     (`0x003F`), severing the legacy `auditors::cmake` upward cycle and powering Blocks `2..5` & `cli`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded mod-hub ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Block 1 Metadata Capsule Hub      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 Child Mods | O.3 Bitmasks | O.4 Hub Card | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Metadata Hub Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.mod_hub : Zero-heap Rung-6A capsule hub uniting `types`, `scan` & `verify` (`0x07`).    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Hub Rustdoc          : Closed `/*! ... */` docs mapping `DIAG_META_0101..0108`.            | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Child Mods  : Interlocks Rungs `1..5` (`0x003F`) & mounts `types`, `scan`, `vfy`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Baton Bitmask Pins   : Rev 5, leaf mask `0x07` -> Capsule Baton `0x01` & 3-leaf roster.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Hub Status & Rollup  : `MetadataHubStatus`, 12B FlightCard & 16B ProofSheet PODs.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Hub Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] HUB_DOC   ||
// || | DOC: WHAT - Documents Rung-6A Block 1 metadata capsule hub, 3 leaves, 4 grains & `DIAG_META_0101..0108`.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps folder hubs thin, acyclic (`auditors::cmake` severed), zero-heap & clear in `cargo doc`.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 96` cols, zero rail pollution).         | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Hub Documentation ([MIN/REQ]) ]-------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Hub Header & Rung-6A Diagnostic Codes ] - - - - - - - - - - - - - - - - - - - | || [GRP] O.1.1.a   ||
/*!
 * Rung-6A (`0x01`) Block 1 Metadata Sovereign Vault, 4-grain extractor & verifier hub.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101 | Tryte5 244/0xF4 Rollback]`: Missing Block 1/5 banner or JSON key.
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`: Vault `143`-col or `100`-col border drift.
 * - `[E-META-0103 | Tryte5 244/0xF4 Rollback]`: Empty `@tag` or required JSON field.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt]`: Passive `wx_safe=true` file carries `#!` shebang.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`: Invalid date, contract, archetype, or seal.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt]`: Self-audit or hub registry invariant failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Checks Block 1 headers fairly across code, Shell scripts, pure JSON, JSONC, docs, and
 * non-templated text files (such as `.gitignore`) without false format errors.
 *
 * # For Systems Programmers & Crate Architects
 * Enforces strict downward DAG order (`Rungs 1..5 0x003F -> types 0x01 -> scan 0x02 ->
 * verify 0x04 -> metadata/mod.rs 0x01`) with zero upward cycles (`auditors::cmake` severed).
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import & Child Module Firewall | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Rung-3/4/5 proof seals (`0x003F`) and mounts ordered leaves `types`, `scan`, `verify`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents upward cycles (`auditors::cmake` removed) and locks strict downward capsule layering.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named downward imports + 3 `pub mod` leaves (`0x01`, `0x02`, `0x04`).                      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports & Three Mounted Child Leaves ([MIN/REQ]) ]--------------------------------- | || [O.2.1] MOD_LIST||
// || | - - [ Group O.2.1.a: Rung 3..5 Interlock Seals & Ordered Rung-6A Submodules ] - - - - - - - - - - - - - - - - - | || [GRP] O.2.1.a   ||
use crate::core::CORE_SEALED;                                                                                        // | || [O.2] USE_CORE  ||
use crate::rules::RULES_SEALED;                                                                                      // | || [O.2] USE_RUL   ||
use crate::scripture::SCRIPTURE_SEALED;                                                                              // | || [O.2] USE_SCR   ||
/**
 * Rung-6A (`0x01`) Block 1 file kinds, 4 structural grains, `DIAG_META_*` re-exports & PODs.
 */                                                                                                                  // | || [O.2] DOC_TY    ||
pub mod types;                                                                                                       // | || [O.2] MOD_TY    ||
/**
 * Rung-6A (`0x02`) multi-grain Block 1 scanner, pure JSON/JSONC & Option A geometry helpers.
 */                                                                                                                  // | || [O.2] DOC_SC    ||
pub mod scan;                                                                                                        // | || [O.2] MOD_SC    ||
/**
 * Rung-6A (`0x04`) Block 1 policy verifier, ALGO-02 unseal & coded DAR emission engine.
 */                                                                                                                  // | || [O.2] DOC_VF    ||
pub mod verify;                                                                                                    // ==| || [O.2] MOD_VF    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Hub Revision, Baton Bitmasks & Roster | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, 3 leaf bits (`0x01|0x02|0x04 == 0x07`), capsule bit `0x01` & 3-leaf roster.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - O(1) bitmask batons let `framework/mod.rs` trust Block 1 without cascading re-climbs.               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` const assertions (`0x01|0x02|0x04 == 0x07`).                     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hub ABI, Leaf Baton Masks & Submodule Roster ([MIN/REQ]) ]----------------------------------------- | || [O.3.1] MASKS   ||
// || | - - [ Group O.3.1.a: Three Leaf Bits, 0x07 Mask, Capsule Bit 0x01 & Roster ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Hub interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 hub calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts hub commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const METADATA_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit assigned to `metadata::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR-ed into [`METADATA_FULL_MASK`] (`0x07`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Bit overlap fails compile-time assert.
 */                                                                                                                  // | || [O.3] DOC_B1    ||
pub const METADATA_BIT_TYPES: u32 = types::METADATA_TYPES_BATON_BIT;                                                 // | || [PIN] BIT_01    ||
/**
 * Earned intra-capsule baton bit assigned to `metadata::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR-ed into [`METADATA_FULL_MASK`] (`0x07`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Bit overlap fails compile-time assert.
 */                                                                                                                  // | || [O.3] DOC_B2    ||
pub const METADATA_BIT_SCAN: u32 = scan::METADATA_SCAN_BATON_BIT;                                                    // | || [PIN] BIT_02    ||
/**
 * Earned intra-capsule baton bit assigned to `metadata::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR-ed into [`METADATA_FULL_MASK`] (`0x07`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Bit overlap fails compile-time assert.
 */                                                                                                                  // | || [O.3] DOC_B3    ||
pub const METADATA_BIT_VERIFY: u32 = verify::METADATA_VERIFY_BATON_BIT;                                              // | || [PIN] BIT_04    ||
/**
 * Complete cumulative intra-capsule baton mask certifying all 3 Block 1 leaves (`0x07`).
 *
 * # Value & Invariants
 * Equals `0x01 | 0x02 | 0x04 == 0x07`; required for `+1:PROCEED` inside [`metadata_eval_status`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bits fail hub commit gate.
 */                                                                                                                  // | || [O.3] DOC_FULL  ||
pub const METADATA_FULL_MASK: u32 = METADATA_BIT_TYPES | METADATA_BIT_SCAN | METADATA_BIT_VERIFY;                  // ==| || [PIN] MASK=0x07 ||
/**
 * Framework-level Block 1 capsule baton bit released to `framework/mod.rs` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` of the 5-block `0x1F` framework mask; released only by Block 5 commit gate.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld on any leaf failure.
 */                                                                                                                  // | || [O.3] DOC_CAP   ||
pub const METADATA_BATON_BIT: u32 = 0x01;                                                                          // ==| || [PIN] CAP=0x01  ||
/**
 * Ordered list of active Rung-6A `metadata/` leaf identifiers (`types..verify`).
 *
 * # Value & Invariants
 * Exact 3-entry roster checked pairwise unique in Block 4 unit tests.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Roster drift triggers hub self-audit halt.
 */                                                                                                                  // | || [O.3] DOC_SUB   ||
pub const METADATA_PUBLIC_SUBMODULES: [&str; 3] = [                                                                  // | || [O.3] SUB_DEF   ||
    types::METADATA_TYPES_MODULE_ID,                                                                                 // | || [O.3] SUB_0     ||
    scan::METADATA_SCAN_MODULE_ID,                                                                                   // | || [O.3] SUB_1     ||
    verify::METADATA_VERIFY_MODULE_ID,                                                                               // | || [O.3] SUB_2     ||
];                                                                                                                 // ==| || [O.3] SUB_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hub Quad-State Status, 12B Rollup Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]-----------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MetadataHubStatus` (`+1/0/-1/-2`), 12B FlightCard & 16B `MetadataHubProofSheet`.           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact missing leaf bits to `framework/mod.rs` with zero heap cost.                          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1` static calipers.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Hub T4 Enum, 12B Flight Card & 16B Proof Sheet Records ([STD]) ]----------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: MetadataHubStatus, MetadataHubFlightCard (12B) & ProofSheet (16B) ] - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `auditors::framework::metadata` capsule rollup (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All 3 leaves passed and earned full `METADATA_FULL_MASK` (`0x07`).
 * - `Await (0)`: Partial leaf rollup resting cleanly at standby.
 * - `Rollback (-1)`: Zero active metadata leaves ready.
 * - `Halt (-2)`: Zero expected mask or hub self-audit tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`) for zero-heap PODs.
 *
 * # Invariants
 * Total ordering matches `Proceed > Await > Rollback > Halt`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Zero active leaves.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Zero mask or hub self-audit failure.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MetadataHubStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /**
     * All 3 Block 1 leaves passed and earned full `METADATA_FULL_MASK` (`0x07`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Partial leaf readiness holding calmly at `0:AWAIT`.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Zero active metadata leaves passed readiness checks.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Expected mask zero or hub self-audit invariant tripped fail-closed (`E-META-0108`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Block 1 Metadata Hub Flight Card POD.
 *
 * # Fields
 * - `active_mask` / `expected_mask`: Observed vs required (`0x07`) child leaf bitmasks.
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI clarity and micro verdict.
 * - `child_count` / `reserved`: Mounted child count (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * Zero heap allocation; `reserved == 0` required by [`can_commit_metadata_hub`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Zero active leaves.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bits or self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MetadataHubFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Observed bitmask of ready child leaves (`0x00..=0x07`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /**
     * Expected full bitmask required for `+1:PROCEED` (`METADATA_FULL_MASK = 0x07`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail hub verdict (`+1/0/-1/-2` matching [`MetadataHubStatus`]).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Count of mounted child leaves audited by this capsule (`3`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /**
     * Explicit zero alignment pad byte locking exact 12-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Block 1 Metadata Hub Proof Sheet POD.
 *
 * # Fields
 * - `earned_baton`: Packed capsule baton (`0x01 << 16` when valid, `0` on fault).
 * - `criteria_mask` / `escalation_code`: Four-section pass mask and DAR subcode (`105`/`108`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof cells.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * Aggregates `types`, `scan`, and `verify` Proof Sheets once (`1x`); `earned_baton != 0` iff clear.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `105` on rollback.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `108` on halt.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MetadataHubProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned capsule baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`108` on halt, `105` on rollback).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static child seals and registry verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 Rungs `1..5` + 3-leaf Proof Sheet rollup verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 active vs expected mask verdict (`+1`, `0`, `-1`, or `-2`).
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Organizes Block 1 file classification, scanning, and verification behind one door.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `types`, `scan` & `verify` (`0x07 -> 0x01`), preserving 100% of existing  : || [O.5] INTERMED  ||
// ||   :   public APIs while severing the old `auditors::cmake` upward cycle cleanly.                                  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap `rust_opening.mod_hub` strictly downward over Rungs `1..5`    : || [O.5] ENGINE    ||
// ||   :   (`0x003F`) synthesizing `MetadataHubFlightCard` (12B) & `MetadataHubProofSheet` (16B) for `framework/`.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_heap=true | repr_c=true                    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                        : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ subsections=4 | groups=4                                                                     : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Curated Re-Exports & 3-Leaf Rollup        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Re-Exports | [B.2] Active Mask | [B.3] Hub Status | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.mod_hub | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Curated Facade      : Explicit named `pub use` exports from `types`, `scan`, `vfy`.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] metadata_active_mask: Composes 3-leaf readiness once into `0x00..=0x07`.           | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     metadata_eval_status: Translates active vs expected mask to `MetadataHubStatus`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Zero-heap split-orchestrator boundary + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Curated Public Child Re-Exports | Z=0 FACADE ]------------------------------------------------+ || [B.1] REEXPORTS ||
// || | DOC: WHAT - Publishes explicit named symbols from `types`, `scan`, `verify` & shared `common`/`core` helpers.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing Block 1 caller imports while severing the old `auditors::cmake` cycle.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` & `pub(crate) use` lines with zero glob imports and zero heap allocation.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Named Public & Crate Re-Export Surface ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] PUB_USE ||
// || | - - [ Group B.1.1.a: Curated Rung-6A Block 1 Metadata Exports ] - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.1.1.a   ||
pub use crate::core::is_md_v2_seal_exempt_line;                                                                      // | || [B.1] EXP_MDX   ||
pub use self::types::{                                                                                               // | || [B.1] EXP_T0    ||
    DIAG_META_BANNER_MISSING, DIAG_META_EMPTY_TAG, DIAG_META_GEOMETRY_DRIFT,                                         // | || [B.1] EXP_T1    ||
    DIAG_META_MINIMAL_NOTICE, DIAG_META_MISALIGNED, DIAG_META_OUTDATED_NOTICE,                                       // | || [B.1] EXP_T2    ||
    DIAG_META_SELF_AUDIT_HALT, DIAG_META_WX_VIOLATION, ExtractedMetadata,                                            // | || [B.1] EXP_T2B   ||
    FRAMEWORK_GRAIN_COUNT, FrameworkGrain, METADATA_AUDITOR_ID, METADATA_FILE_KIND_COUNT,                            // | || [B.1] EXP_T3    ||
    METADATA_TYPES_BATON_BIT, METADATA_TYPES_MODULE_ID, METADATA_TYPES_REV, METADATA_TYPES_SEALED,                   // | || [B.1] EXP_T4    ||
    MetadataAssessment, MetadataFileKind, MetadataTypesFlightCard, MetadataTypesProofSheet,                          // | || [B.1] EXP_T5    ||
    MetadataTypesStatus, can_commit_metadata_types, commit_metadata_types_baton,                                     // | || [B.1] EXP_T6    ||
    eval_metadata_types_status, is_metadata_types_ready, metadata_types_flight_card,                                 // | || [B.1] EXP_T7    ||
    metadata_types_proof_sheet, metadata_types_self_audit, metadata_types_static_proof,                              // | || [B.1] EXP_T7B   ||
    metadata_types_triad_gate, project_metadata_types_rail, project_metadata_types_tryte5,                           // | || [B.1] EXP_T8    ||
};                                                                                                                   // | || [B.1] EXP_TE    ||
pub use self::scan::{                                                                                                // | || [B.1] EXP_S0    ||
    JSON_OPEN_CEILING_COLS, METADATA_SCAN_BATON_BIT, METADATA_SCAN_MODULE_ID, METADATA_SCAN_REV,                     // | || [B.1] EXP_S1    ||
    METADATA_SCAN_SEALED, MetadataScanFlightCard, MetadataScanProofSheet, MetadataScanStatus,                        // | || [B.1] EXP_S2    ||
    can_commit_metadata_scan, commit_metadata_scan_baton, eval_metadata_scan_status,                                 // | || [B.1] EXP_S3    ||
    extract_metadata_with_rules, is_metadata_scan_ready, metadata_scan_flight_card,                                  // | || [B.1] EXP_S4    ||
    metadata_scan_proof_sheet, metadata_scan_self_audit, metadata_scan_static_proof,                                 // | || [B.1] EXP_S5    ||
    metadata_scan_triad_gate, project_metadata_scan_rail, project_metadata_scan_tryte5,                              // | || [B.1] EXP_S5B   ||
};                                                                                                                   // | || [B.1] EXP_SE    ||
pub(crate) use self::scan::{                                                                                         // | || [B.1] EXP_G0    ||
    inspect_framed_image_span, inspect_open_border_adoc_span, inspect_open_border_jsonc_span,                        // | || [B.1] EXP_G1    ||
    inspect_open_border_md_span,                                                                                     // | || [B.1] EXP_G2    ||
};                                                                                                                   // | || [B.1] EXP_GE    ||
pub use self::verify::{                                                                                              // | || [B.1] EXP_V0    ||
    METADATA_VERIFY_BATON_BIT, METADATA_VERIFY_MODULE_ID, METADATA_VERIFY_REV,                                       // | || [B.1] EXP_V1    ||
    METADATA_VERIFY_SEALED,                                                                                          // | || [B.1] EXP_V1B   ||
    MetadataVerifyFlightCard, MetadataVerifyProofSheet, MetadataVerifyStatus, audit_metadata_scoped,                 // | || [B.1] EXP_V2    ||
    audit_metadata_with_rules, can_commit_metadata_verify, commit_metadata_verify_baton,                             // | || [B.1] EXP_V3    ||
    eval_metadata_verify_status, is_metadata_verify_ready, metadata_verify_flight_card,                              // | || [B.1] EXP_V4    ||
    metadata_verify_proof_sheet, metadata_verify_self_audit, metadata_verify_static_proof,                           // | || [B.1] EXP_V5    ||
    metadata_verify_triad_gate, project_metadata_verify_rail, project_metadata_verify_tryte5,                        // | || [B.1] EXP_V6    ||
};                                                                                                                 // ==| || [B.1] EXP_VE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass 3-Leaf Readiness Mask Rollup | Z=0 BATON_ROLLUP ]-------------------------------+ || [B.2] MASK_ROLL ||
// || | DOC: WHAT - Evaluates all 3 Block 1 leaves once (`1x`) and packs earned bits into `0x00..=0x07`.                | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact missing leaf bits in O(1) without cascading re-climbs across child modules.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap aggregator OR-ing `METADATA_BIT_*` whenever each mounted child reports ready.             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Cumulative Three-Leaf Baton Aggregator ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] AGG_FN  ||
// || | - - [ Group B.2.1.a: Single-Pass Bitmask Rollup ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Aggregates all three Block 1 metadata leaves into one `u32` bitmask (`0x00..=0x07`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * Bitmask OR-ing `METADATA_BIT_TYPES` (`0x01`), `METADATA_BIT_SCAN` (`0x02`), and
 * `METADATA_BIT_VERIFY` (`0x04`) for each child leaf passing readiness checks.
 *
 * # Panics & Invariants
 * Never panics and performs zero heap allocation inside the hub aggregator.
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial mask (`!= 0x07`) rests calmly.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `0x00` signals zero active.
 */                                                                                                                  // | || [B.2] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.2] MSK_MU    ||
pub fn metadata_active_mask() -> u32 {                                                                               // | || [B.2] FN_MSK    ||
    let mut mask: u32 = 0;                                                                                           // | || [B.2] MSK_INIT  ||
    if types::is_metadata_types_ready() { mask |= METADATA_BIT_TYPES; }                                              // | || [B.2] SET_TY    ||
    if scan::is_metadata_scan_ready() { mask |= METADATA_BIT_SCAN; }                                                 // | || [B.2] SET_SC    ||
    if verify::is_metadata_verify_ready() { mask |= METADATA_BIT_VERIFY; }                                           // | || [B.2] SET_VF    ||
    mask                                                                                                           // ==| || [B.2] RET_MSK   ||
}                                                                                                                    // | || [B.2] FN_MSKE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Hub Readiness Verdict Selector | Z=0 SELECTOR ]------------------------------------------+ || [B.3] SELECTOR  ||
// || | DOC: WHAT - Maps observed child bitmask against `expected_mask` cleanly into `MetadataHubStatus`.               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure zero-heap mask classification in Block 3 from Block 4 proofs and Block 5 cards.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `expected == 0` halts; full mask proceeds; `active == 0` rolls back; partial awaits.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Mask-to-T4 Verdict Translator ([STD]) ]------------------------------------------------------------ | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Pure Bitmask Classification ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies an observed child baton mask against `expected` into [`MetadataHubStatus`].
 *
 * # Arguments
 * - `active`: Observed bitmask of ready Block 1 child leaves (`0x00..=0x07`).
 * - `expected`: Required bitmask for full capsule readiness (`METADATA_FULL_MASK = 0x07`).
 *
 * # Returns
 * [`MetadataHubStatus::Halt`] when `expected == 0`, [`MetadataHubStatus::Proceed`] when all
 * expected bits hold, [`MetadataHubStatus::Rollback`] when `active == 0`, else `Await`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero heap allocation; fails closed on zero expected mask.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `expected == 0` triggers `Halt`.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `active == 0` rolls back.
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Partial rollup awaits.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn metadata_eval_status(active: u32, expected: u32) -> MetadataHubStatus {                                 // | || [B.3] FN_EV     ||
    if expected == 0 { return MetadataHubStatus::Halt; }                                                             // | || [B.3] EXP_ZERO  ||
    if (active & expected) == expected { MetadataHubStatus::Proceed }                                              // ==| || [B.3] RET_PRO   ||
    else if active == 0 { MetadataHubStatus::Rollback }                                                              // | || [B.3] RET_RB    ||
    else { MetadataHubStatus::Await }                                                                              // ==| || [B.3] RET_AW    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps the Block 1 metadata doorway thin and honest across every file format.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes curated named `pub use` exports and single-pass `0x07` baton rollup    : || [B.4] INTERMED  ||
// ||   :   under `class=rust_body.mod_hub` (`archetype=split_orchestrator`) with zero upward `cmake` dependency.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap downward-DAG hub strictly above Rungs `1..5` (`0x003F`)       : || [B.4] ENGINE    ||
// ||   :   bridging `types`, `scan` & `verify` (`0x07`) into Block 1 capsule baton `0x01` cleanly.                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | zero_unsafe=true | no_leak=true | audience=tri                               : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Metadata Hub 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Metadata Hub 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Zero-heap Rung-6A Block 1 hub 4x4 proof bench, 3-leaf baton pins & DAR map.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking Rungs `1..5`, `0x07`, `0x01`, 3 mods & PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `metadata_self_audit` cascading `types`, `scan` & `verify` self-audits.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `metadata_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section zero-heap `#[cfg(test)]` suite verifying `0x07 -> 0x01`.           | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `metadata_proof_sheet` (16B POD, 1x 3-leaf Proof Sheet relay).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`zero_heap=true`, `AUDIT --> CLOSING`).| || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x07) | 0:AWAIT (Partial) | -1:ROLLBACK (0 active) | NULL:HALT (E-META-0108).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Hub & Baton Calipers) | Z=0 CALIBERS ]----------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rungs `1..5`, 3 disjoint leaf bits (`0x07`), capsule bit `0x01`, 3 leaves & 12B/16B PODs.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers stop bitmask collisions or hub ABI drift before runtime.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions spanning Rungs `1..5` -> 3 leaves -> Block 1 Hub.       | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Hub Mask, Disjoint Leaf Bit & Layout Assertions ([MIN/REQ]) ]------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-6A Hub Calipers ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CORE_SEALED == 1 && RULES_SEALED == 1 && SCRIPTURE_SEALED == 1);                             // ==| || [A.1] R15_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] MSK_PIN0  ||
    METADATA_INTERFACE_REV == 5 && METADATA_FULL_MASK == 0x07 && METADATA_BATON_BIT == 0x01                          // | || [A.1] MSK_PIN1  ||
);                                                                                                                 // ==| || [A.1] MSK_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DISJ_0    ||
    (METADATA_BIT_TYPES & METADATA_BIT_SCAN) == 0                                                                    // | || [A.1] DISJ_1    ||
        && (METADATA_BIT_SCAN & METADATA_BIT_VERIFY) == 0                                                            // | || [A.1] DISJ_2    ||
        && (METADATA_BIT_TYPES & METADATA_BIT_VERIFY) == 0                                                           // | || [A.1] DISJ_3    ||
        && METADATA_PUBLIC_SUBMODULES.len() == 3,                                                                    // | || [A.1] DISJ_4    ||
);                                                                                                                 // ==| || [A.1] DISJ_E    ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    types::METADATA_TYPES_SEALED == 1                                                                                // | || [A.1] SLD_1     ||
        && scan::METADATA_SCAN_SEALED == 1                                                                           // | || [A.1] SLD_2     ||
        && verify::METADATA_VERIFY_SEALED == 1,                                                                      // | || [A.1] SLD_3     ||
);                                                                                                                 // ==| || [A.1] SLD_E     ||
const _: () = assert!(core::mem::size_of::<MetadataHubFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MetadataHubProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading 3-Leaf Hub Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Cascades non-destructive self-audits across `types`, `scan`, `verify` plus hub mask checks.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every Block 1 leaf holds invariant truth before releasing capsule baton `0x01`.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Short-circuits on first child error inside `metadata_self_audit()`.                                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Cascading Three-Leaf Capsule Self-Audit ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `metadata_self_audit` Cascading `types -> scan -> verify` ] - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive Rung-6A Block 1 self-audits across `types`, `scan`, and `verify`.
 *
 * # Arguments
 * None (validates compiled lower-rung pins, child leaf self-audits, and hub mask routing).
 *
 * # Returns
 * `Ok(())` when all 3 Block 1 leaves and quad-state baton evaluators pass cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` on the first invariant failure in the hub or any child.
 *
 * # Panics & Invariants
 * Pure in-memory validation with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any child or mask failure escalates to `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn metadata_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    if CORE_SEALED != 1 || RULES_SEALED != 1 || SCRIPTURE_SEALED != 1                                                // | || [A.2] SA_REG0   ||
        || METADATA_PUBLIC_SUBMODULES.len() != 3                                                                     // | || [A.2] SA_REG0B  ||
    {                                                                                                                // | || [A.2] SA_REG0C  ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E1     ||
            "[E-META-0108] metadata hub self-audit failed: ",                                                        // | || [A.2] SA_E1B    ||
            "lower rung or submodule registry drifted"                                                               // | || [A.2] SA_E1C    ||
        ));                                                                                                          // | || [A.2] SA_E1D    ||
    }                                                                                                                // | || [A.2] SA_REGE   ||
    types::metadata_types_self_audit()?;                                                                             // | || [A.2] SA_TY     ||
    scan::metadata_scan_self_audit()?;                                                                               // | || [A.2] SA_SC     ||
    verify::metadata_verify_self_audit()?;                                                                           // | || [A.2] SA_VF     ||
    if !matches!(                                                                                                    // | || [A.2] SA_M1     ||
        metadata_eval_status(METADATA_FULL_MASK, METADATA_FULL_MASK),                                                // | || [A.2] SA_M1B    ||
        MetadataHubStatus::Proceed                                                                                   // | || [A.2] SA_M1C    ||
    ) || !matches!(                                                                                                  // | || [A.2] SA_M2     ||
        metadata_eval_status(METADATA_BIT_TYPES, METADATA_FULL_MASK),                                                // | || [A.2] SA_M2B    ||
        MetadataHubStatus::Await                                                                                     // | || [A.2] SA_M2C    ||
    )                                                                                                                // | || [A.2] SA_M2D    ||
        || !matches!(metadata_eval_status(0, METADATA_FULL_MASK), MetadataHubStatus::Rollback)                       // | || [A.2] SA_M3     ||
        || !matches!(metadata_eval_status(METADATA_FULL_MASK, 0), MetadataHubStatus::Halt)                           // | || [A.2] SA_M4     ||
    {                                                                                                                // | || [A.2] SA_MB     ||
        return Err("[E-META-0108] metadata hub self-audit failed: baton mask mapping drifted");                      // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_ME     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `metadata_triad_gate` over `expected_mask` and pins 4-Signal Quad + O(1) `DAR_MAP`.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when hub self-audit breaks before releasing capsule baton `0x01`.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `metadata_self_audit()` then evaluates `metadata_active_mask()` against `expected_mask`.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Hub Signal Triad Gate & DAR Coordinates ([STD]) ]-------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `metadata_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Block 1 `metadata/` Signal Triad gate against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required leaf baton mask (normally `METADATA_FULL_MASK == 0x07`).
 *
 * # Returns
 * [`MetadataHubStatus::Halt`] when self-audit fails, else the quad-state verdict from
 * [`metadata_eval_status`] over [`metadata_active_mask`].
 *
 * # Panics & Invariants
 * Fails closed before evaluating live masks if [`metadata_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * - Zero active leaves -> `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`Rollback`)
 * - Full `0x07` mask -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn metadata_triad_gate(expected_mask: u32) -> MetadataHubStatus {                                                // | || [A.3] TRIAD_FN  ||
    if metadata_self_audit().is_err() { return MetadataHubStatus::Halt; }                                            // | || [A.3] GATE_WIRE ||
    metadata_eval_status(metadata_active_mask(), expected_mask)                                                    // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Metadata Hub Signal Semantics                       | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_masks_12B@R20 | A.2=leaf_self_audits@R10 | A.3=triad_gate@R15 | A.4=hub_unit_suite@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Zero-Heap Metadata Hub Unit Suite | Z=0 UNIT_TESTS ]-----------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 zero-heap inline tests verifying re-exports, fault masks, C.2 projectors & `0x01`.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms capsule orchestration stays sound whenever `types`, `scan` or `verify` changes underneath. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero heap calls and zero test leakage outside Block 4.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Hub Unit Tests ([STD]) ]-------------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Section 1 (`Always Pass`) inline test verifying hub re-exports, rails, and `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on passing assertions for 3 submodules, `0x07` active mask, and `0x01` commit.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any baseline Rung-6A Block 1 hub invariant drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` (`CLEAR:PROCEED`) and zero missing mask bits.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_metadata_hub_sec1_always_pass_reexports_and_baton() {                                                    // | || [A.4] SEC1_PASS ||
        let card = metadata_flight_card();                                                                           // | || [A.4] T1_CARD   ||
        assert_eq!(METADATA_PUBLIC_SUBMODULES.len(), 3);                                                             // | || [A.4] T1_LEN    ||
        assert_eq!(metadata_active_mask(), METADATA_FULL_MASK);                                                      // | || [A.4] T1_MASK   ||
        assert_eq!(project_metadata_hub_rail(&card), "CLEAR:PROCEED");                                               // | || [A.4] T1_RAIL   ||
        assert_eq!(project_metadata_missing_mask(&card), 0);                                                         // | || [A.4] T1_MISS   ||
        assert!(can_commit_metadata_hub(&card));                                                                     // | || [A.4] T1_CAN    ||
        assert_eq!(commit_metadata_capsule_baton(&card), Ok(METADATA_BATON_BIT));                                    // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fail-closed guards and fault flight cards.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on passing assertions for `Rollback`, `Halt`, missing mask `0x06`, and commit refusal.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if partial or zero masks ever bypass Commit Law.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-META-0108 | Tryte5 243/0xF3 Halt]` refusal on incomplete flight cards.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_metadata_hub_sec2_never_fail_guards_and_fault_cards() {                                                  // | || [A.4] SEC2_FAIL ||
        assert_eq!(metadata_eval_status(0, METADATA_FULL_MASK), MetadataHubStatus::Rollback);                        // | || [A.4] T2_RB     ||
        assert_eq!(metadata_triad_gate(0), MetadataHubStatus::Halt);                                                 // | || [A.4] T2_HALT   ||
        let bad = MetadataHubFlightCard {                                                                            // | || [A.4] T2_BAD0   ||
            active_mask: METADATA_BIT_TYPES, expected_mask: METADATA_FULL_MASK,                                      // | || [A.4] T2_BAD1   ||
            macro_cpi: 1, micro_si: MetadataHubStatus::Await as i8, child_count: 3, reserved: 0,                     // | || [A.4] T2_BAD2   ||
        };                                                                                                           // | || [A.4] T2_BADE   ||
        assert_eq!(project_metadata_missing_mask(&bad), 0x06);                                                       // | || [A.4] T2_MSE    ||
        assert_eq!(commit_metadata_capsule_baton(&bad), Err("E-META-0108"));                                         // | || [A.4] T2_NCMT   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying unique submodule IDs and leaf readiness.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 3 submodule labels are pairwise distinct and all 3 leaves report ready.
     *
     * # Panics & Invariants
     * Panics via `assert_ne!` / `assert!` on registry collision or unready Block 1 leaf.
     *
     * # Diagnostic & DAR Codes
     * Guards against `[E-META-0108 | Tryte5 243/0xF3 Halt]` registry or child readiness drift.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_metadata_hub_sec3_invariants_unique_submodule_ids() {                                                    // | || [A.4] SEC3_INV  ||
        assert_ne!(METADATA_PUBLIC_SUBMODULES[0], METADATA_PUBLIC_SUBMODULES[1]);                                    // | || [A.4] T3_1      ||
        assert_ne!(METADATA_PUBLIC_SUBMODULES[1], METADATA_PUBLIC_SUBMODULES[2]);                                    // | || [A.4] T3_2      ||
        assert_ne!(METADATA_PUBLIC_SUBMODULES[0], METADATA_PUBLIC_SUBMODULES[2]);                                    // | || [A.4] T3_3      ||
        assert!(                                                                                                     // | || [A.4] T3_RDY0   ||
            is_metadata_types_ready() && is_metadata_scan_ready() && is_metadata_verify_ready()                      // | || [A.4] T3_RDY    ||
        );                                                                                                           // | || [A.4] T3_RDY1   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet synthesis and hub ID lock.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `metadata_proof_sheet` packs `0x01` on `0x07` and clears baton on zero mask.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet validity, soundness, or ID drifts.
     *
     * # Diagnostic & DAR Codes
     * Exercises both `+1:PROCEED` (`0x01` baton) and `[E-META-0108 | Tryte5 243/0xF3 Halt]`
     * fail-closed zero-mask refusal.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_metadata_hub_sec4_emergence_readiness_and_proof_sheet() {                                                // | || [A.4] SEC4_EMER ||
        let ps_ok = metadata_proof_sheet(METADATA_FULL_MASK);                                                        // | || [A.4] T4_PSOK   ||
        let ps_zero = metadata_proof_sheet(0);                                                                       // | || [A.4] T4_PSZ    ||
        assert!(metadata_self_audit().is_ok());                                                                      // | || [A.4] T4_SELF   ||
        assert!(is_metadata_auditor_ready());                                                                        // | || [A.4] T4_READY  ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.soundness, 1);                                                                              // | || [A.4] T4_PSS    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.earned_baton >> 16, METADATA_BATON_BIT);                                                    // | || [A.4] T4_PSB    ||
        assert_eq!(ps_zero.earned_baton, 0);                                                                         // | || [A.4] T4_PZB    ||
        assert_eq!(METADATA_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.metadata");                    // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Hub Proof Sheet Synthesizer (1x Child Baton Relay) | Z=0 PROOF SYNTHESIS ]----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MetadataHubProofSheet` from 3 child Proof Sheets once (`1x`) -> `0x01`.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Demonstrates O(1) upward earned-baton relay across `types`, `scan` & `verify` into `framework/`.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`metadata_flight_card`) and `C.4` (`can_commit_metadata_hub`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Hub Proof Sheet Synthesizer ([STD]) ]------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `metadata_proof_sheet` & Capsule Baton Relay ] - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 3 Block 1 child Proof Sheets once (`1x`) and synthesizes a 16B
 * [`MetadataHubProofSheet`] releasing Capsule Baton `0x01`.
 *
 * # Arguments
 * - `expected_mask`: Target leaf bitmask (normally `METADATA_FULL_MASK == 0x07`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MetadataHubProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap rollup over `types`, `scan`, and `verify` Proof Sheets; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Packs `METADATA_BATON_BIT` (`0x01`) in high 16 bits strictly when `validity > 0` and `t4 >= 0`.
 * - Sets `escalation_code = 108` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `105` (`[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn metadata_proof_sheet(expected_mask: u32) -> MetadataHubProofSheet {                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if CORE_SEALED == 1 && RULES_SEALED == 1 && SCRIPTURE_SEALED == 1                                 // | || [A.5] PS_S1A    ||
        && types::METADATA_TYPES_SEALED == 1 && scan::METADATA_SCAN_SEALED == 1                                      // | || [A.5] PS_S1B    ||
        && verify::METADATA_VERIFY_SEALED == 1                                                                       // | || [A.5] PS_S1C    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let t_ps = types::metadata_types_proof_sheet(None);                                                              // | || [A.5] PS_TY     ||
    let s_ps = scan::metadata_scan_proof_sheet(None);                                                                // | || [A.5] PS_SC     ||
    let v_ps = verify::metadata_verify_proof_sheet(None);                                                            // | || [A.5] PS_VF     ||
    let mut active: u32 = 0;                                                                                         // | || [A.5] PS_ACT0   ||
    if t_ps.earned_baton != 0 { active |= METADATA_BIT_TYPES; }                                                      // | || [A.5] PS_ACT1   ||
    if s_ps.earned_baton != 0 { active |= METADATA_BIT_SCAN; }                                                       // | || [A.5] PS_ACT2   ||
    if v_ps.earned_baton != 0 { active |= METADATA_BIT_VERIFY; }                                                     // | || [A.5] PS_ACT3   ||
    let sec2: i8 = if active == METADATA_FULL_MASK { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3     ||
        metadata_eval_status(active, expected_mask) as i8                                                            // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3C    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 }                                                            // | || [A.5] PS_SND    ||
        else if validity == 1 && t4 == 0 { 0 } else { -1 };                                                          // | || [A.5] PS_SNDB   ||
    let esc: u16 = if validity > 0 && t4 == 1 { 0 } else if t4 == -1 { 105 } else { 108 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (METADATA_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    MetadataHubProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Block 1 kinds, scanning & verification work cleanly before Closing opens.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Cascades self-audits and 1x Proof Sheets across `types`, `scan` & `verify` into  : || [A.6] INTERMED  ||
// ||   :   capsule baton `0x01` with zero heap allocation inside the hub and zero upward `auditors::cmake` edges.      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap `rust_audit.mod_hub` 4x4 DAR bench interlocking downward on   : || [A.6] ENGINE    ||
// ||   :   Rungs `1..5` (`0x003F`) and certifying full `0x07 -> 0x01` closure for `auditors::framework`.               : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=toolchain | verify=true         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=true | t4_tripwires=true | four_sections=true | live_assertions=true                : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ proof_sheet=true | dar_table=true | non_destructive=true | zero_heap=true | no_leak=true     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 INDEX ]---+ || [C.0] INDEX     ||
// || | - [class] rust_closing.mod_hub : Zero-heap Rung-6A Block 1 capsule closing port (PLAY..WITNESS).                | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight & Ready : `metadata_flight_card`, `is_metadata_auditor_ready` & status.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Missing & Rail Proj: Rail label, missing bitmask, diag tag & Tryte5 projectors.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Hub ID & Seal      : `METADATA_MODULE_ID` & compile-time `METADATA_SEALED = 1`.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Capsule Gate: `can_commit_metadata_hub` & `commit_metadata_capsule_baton`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Hub Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `MetadataHubFlightCard` from `metadata_proof_sheet` once (`1x`) & reports status.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `framework/mod.rs` a single zero-heap readiness summary for Rung-6A Block 1 (`0x01`).         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `metadata_proof_sheet(METADATA_FULL_MASK)` once and maps its T4 verdict into 12B POD.         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Hub Flight Card & Readiness Probes ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `metadata_flight_card`, `is_metadata_auditor_ready` & `metadata_hub_status` ] - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`MetadataHubFlightCard`] from [`metadata_proof_sheet`] in one pass.
 *
 * # Arguments
 * None (evaluates `metadata_proof_sheet(METADATA_FULL_MASK)` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MetadataHubFlightCard`] capturing `active_mask`,
 * `expected_mask` (`0x07`), `macro_cpi`, `micro_si`, and `child_count` (`3`).
 *
 * # Panics & Invariants
 * Single-pass zero-heap rollup avoiding double evaluation of child self-audits; never panics.
 *
 * # Diagnostic & DAR Codes
 * - All 3 leaves (`0x07`) ready -> `macro_cpi = +1`, `micro_si = +1` (`CLEAR:PROCEED`)
 * - Partial leaf rollup -> `micro_si = 0` (`[I-META-0106 | Tryte5 245/0xF5 Await]`)
 * - Zero leaves ready -> `micro_si = -1` (`[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`)
 * - Self-audit failure -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-META-0108 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn metadata_flight_card() -> MetadataHubFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = metadata_proof_sheet(METADATA_FULL_MASK);                                                               // | || [C.1] FC_PS     ||
    let active_mask = if ps.sec2_validate > 0 {                                                                      // | || [C.1] FC_ACT    ||
        METADATA_FULL_MASK                                                                                           // | || [C.1] FC_ACT1   ||
    } else {                                                                                                         // | || [C.1] FC_ACT2   ||
        metadata_active_mask()                                                                                       // | || [C.1] FC_ACT3   ||
    };                                                                                                               // | || [C.1] FC_ACTE   ||
    MetadataHubFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        active_mask,                                                                                                 // | || [C.1] FC_L1     ||
        expected_mask: METADATA_FULL_MASK,                                                                           // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        child_count: METADATA_PUBLIC_SUBMODULES.len() as u8,                                                         // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when all 3 Block 1 `metadata/` submodules pass self-audit cleanly.
 *
 * # Arguments
 * None (delegates to [`metadata_self_audit`]).
 *
 * # Returns
 * `true` on `Ok(())`, `false` when any Block 1 leaf or hub check fails.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever any Block 1 leaf trips `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_metadata_auditor_ready() -> bool { metadata_self_audit().is_ok() }                                       // ==| || [C.1] FN_RDY    ||
/**
 * Returns concise hub readiness label (`"READY"` or `"UNAVAILABLE"`) for Block 1 telemetry.
 *
 * # Arguments
 * None (queries [`is_metadata_auditor_ready`]).
 *
 * # Returns
 * `"READY"` when all 3 Block 1 leaves pass self-audit, else `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Zero-allocation static label projection; never panics.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals `[E-META-0108 | Tryte5 243/0xF3 Halt]` inside the Block 1 capsule.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn metadata_hub_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_metadata_auditor_ready() { "READY" } else { "UNAVAILABLE" }                                              // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Missing-Mask, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]-------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MetadataHubFlightCard` onto Double-Rail label, missing bitmask, DAR tag & Tryte5 byte.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints any missing Block 1 leaf bit (`0x01..0x04`) in O(1) without heap allocation.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, missing bits & Tryte5 bytes.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Hub Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Zero-Heap Projectors ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 3 Block 1 metadata leaves earn 0x07; capsule baton 0x01 released )              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial leaf rollup holds calmly at Tryte5 245 )                                    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active leaves isolated E-META-0105 -> Closing <-- Audit )                      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken mask/registry E-META-0108 locks Block 1 hub closed )                         | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`MetadataHubFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn` inspecting `macro_cpi` and `micro_si`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_metadata_hub_rail(card: &MetadataHubFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Computes the exact missing Block 1 leaf bitmask (`expected_mask & !active_mask`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`].
 *
 * # Returns
 * Bitmask of expected leaf bits (`0x01..0x04`) absent from `card.active_mask` (`0` if complete).
 *
 * # Panics & Invariants
 * Pure `const fn` bitwise operation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Non-zero return localizes missing leaves contributing to
 * `[E-META-0108 | Tryte5 243/0xF3 Halt]` commit refusal.
 */                                                                                                                  // | || [C.2] DOC_MIS   ||
#[must_use]                                                                                                          // | || [C.2] MU_MIS    ||
pub const fn project_metadata_missing_mask(card: &MetadataHubFlightCard) -> u32 {                                    // | || [C.2] FN_MIS    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] MIS_RET   ||
}                                                                                                                    // | || [C.2] FN_MISE   ||
/**
 * Maps [`MetadataHubFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`].
 *
 * # Returns
 * `"E-META-0108"`, `"E-META-0105"`, or `"CLEAR"` based on quad-state rails and missing bits.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"E-META-0108"`: `[E-META-0108 | Tryte5 243/0xF3 Halt]` (halt, zero mask, or partial bits)
 * - `"E-META-0105"`: `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (zero active leaves)
 * - `"CLEAR"`: full `0x07` leaf closure verified cleanly (`+1:PROCEED`)
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_metadata_diag_tag(card: &MetadataHubFlightCard) -> &'static str {                               // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.expected_mask == 0 || card.micro_si <= -2 { "E-META-0108" }                       // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 { "E-META-0105" }                                                                    // | || [C.2] TAG_2     ||
    else if card.micro_si == 0 || project_metadata_missing_mask(card) != 0 { "E-META-0108" }                         // | || [C.2] TAG_3     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`MetadataHubFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`].
 *
 * # Returns
 * `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded directly on `Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns hub telemetry with `[E-META-0108 | Tryte5 243/0xF3 Halt]` (`243`),
 * `Tryte5 244/0xF4 Rollback`, `Tryte5 245/0xF5 Await`, and `Tryte5 246/0xF6 Proceed`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_metadata_hub_tryte5(card: &MetadataHubFlightCard) -> u8 {                                       // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Hub Identity & Compile-Time Joint Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals canonical dot-separated hub ID and `METADATA_SEALED = 1` joint baton pin.                     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `framework/mod.rs` and `opening..closing` O(1) compile-time proof of Block 1 closure.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exports `METADATA_MODULE_ID` matching Block 1 `@id` alongside `METADATA_SEALED = 1`.                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Seal ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated Block 1 metadata hub identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Mirrors `METADATA_AUDITOR_ID` (`"omnicode.track7.validator.omnicheck.auditors.metadata"`);
 * checked non-empty inside [`can_commit_metadata_hub`].
 *
 * # Diagnostic & DAR Codes
 * Empty identity trips `[E-META-0108 | Tryte5 243/0xF3 Halt]` commit refusal.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const METADATA_MODULE_ID: &str = METADATA_AUDITOR_ID;                                                          // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Rung-6A Block 1 capsule closure cleanly (`1`).
 *
 * # Value & Invariants
 * Fixed at `1` strictly after all 3 Block 1 leaves clear Block 4 static calipers; read by
 * `opening..closing` and `framework/mod.rs` for O(1) downward interlocking.
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts compile-time assertions and `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const METADATA_SEALED: u32 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Capsule Baton Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_metadata_hub` & `commit_metadata_capsule_baton`).    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Block 1 capsule baton `0x01` ONLY when all 3 leaves earn `METADATA_FULL_MASK` (`0x07`).    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_metadata_hub` checks POD pins in `const fn`; commit function returns typed `Result`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Capsule Baton Releaser ([STD]) ]------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Capsule Baton Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Block 1 baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`].
 *
 * # Returns
 * `true` strictly when `METADATA_SEALED == 1`, `expected_mask == 0x07`, zero bits are missing,
 * `macro_cpi > 0`, `micro_si == +1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_metadata_capsule_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` on any partial, halted, or malformed card before
 * `[E-META-0108 | Tryte5 243/0xF3 Halt]` or `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_metadata_hub(card: &MetadataHubFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    METADATA_SEALED == 1                                                                                             // | || [C.4] CAN_SLD   ||
        && !METADATA_MODULE_ID.is_empty()                                                                            // | || [C.4] CAN_ID    ||
        && card.expected_mask == METADATA_FULL_MASK                                                                  // | || [C.4] CAN_EXP   ||
        && project_metadata_missing_mask(card) == 0                                                                  // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (MetadataHubStatus::Proceed as i8)                                                       // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_metadata_hub`] before releasing Block 1 baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataHubFlightCard`] seeking capsule baton release.
 *
 * # Returns
 * `Ok(METADATA_BATON_BIT)` (`0x01`) when all Commit Law invariants hold cleanly.
 *
 * # Errors
 * Returns `Err("E-META-0108")` or `Err("E-META-0105")` from [`project_metadata_diag_tag`]
 * whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusals map strictly to `[E-META-0108 | Tryte5 243/0xF3 Halt]` or
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_metadata_capsule_baton(                                                                          // | || [C.4] FN_CMT0   ||
    card: &MetadataHubFlightCard,                                                                                    // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if !can_commit_metadata_hub(card) { return Err(project_metadata_diag_tag(card)); }                               // | || [C.4] CMT_CHK   ||
    Ok(METADATA_BATON_BIT)                                                                                         // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 1 checking works fairly across code, scripts, JSON, JSONC & plain text. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `metadata_flight_card`, `is_metadata_auditor_ready`, `METADATA_SEALED` : || [C.5] INTERMED  ||
// ||   :   & `0x01` commit gate under `class=rust_closing.mod_hub` with zero upward `auditors::cmake` cycles.          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap downward-DAG Rung-6A closing port bridging `0x07` leaf        : || [C.5] ENGINE    ||
// ||   :   batons into Block 1 capsule bit `0x01` with O(1) `METADATA_SEALED == 1` & ALGO-02 V2 3rd key witness.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 3 Block 1 leaves pass; 0x07 -> 12B card commits capsule bit 0x01.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial Block 1 leaf rollout rests calmly at 0:AWAIT cleanly.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates missing child bit (E-META-0105).   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken mask, registry, or self-audit E-META-0108 locks hub closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezra 5:7 (open:WEB) [C49.236[+++-+]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "they sent a letter to him, in which was written thus: To Darius the king, all peace."                      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
