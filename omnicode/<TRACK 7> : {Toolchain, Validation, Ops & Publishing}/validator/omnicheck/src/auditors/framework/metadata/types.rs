// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6A Metadata Types & Grain          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/metadata/types.rs                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.metadata.types                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6A - Block 1 Metadata File Kinds, Structural Grains, Summary & DAR Codes            | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-26                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Rung 6 Framework)                             | || [M.4] SYSTEM    ||
// || | @role          Define MetadataFileKind (Incl Shell/Json/Jsonc/Generic), FrameworkGrain, Summary & DIAG_META_*   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6A Types Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) path/grain classification & stack POD synthesis; O(T) tag map summary                       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Generic 5-Block | IDEAL=17 FileKinds / 4 Grains | MAX=All Track Artifacts   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: metadata/mod.rs | below: error, common, core, rules, scripture | out: scan/verify/B2..B5 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: zero upward imports into `fmt`, `languages`, `track`, or `cli`.          | || [M.6] INVAR 2   ||
// || |                3. Classifies unknown files as `Generic` (never false `Toml`) and exposes `DIAG_META_0101..0108`.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 4:15                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "That search may be made in the book of the records of thy fathers: so shalt thou find in the book of the   : || [Z:-1] KJV_TXT  ||
// ||   :    records..."                                                                                                : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 1:11                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "saying, \"What you see, write in a book and send to the seven assemblies...\""                             : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C49.218[++--+]] (Ezra 4:15) | [C126.90[0-0--]] (Revelation 1:11) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Honest metadata records classify every file kind and grain without distorting unknown formats  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bf760740985c02b11915dd48:70d8461ec095c19eb956f6c78fdcae6b6e760492bbf630ea      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Recognizes code, shell scripts, JSON, JSONC, docs, and plain workspace files cleanly : || [M.8] HUMAN     ||
// ||   :     so non-templated files get fair feedback instead of confusing TOML errors.                                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Defines `MetadataFileKind`, `FrameworkGrain`, `MetadataTier`, `MetadataSummary`: || [M.8] INTERMED  ||
// ||   :     and `DIAG_META_0101..0108` codes cleanly in one leaf shared by Block 1..5 framework capsules.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6A (`0x01`) types leaf locking 4 structural grains, Tryte5 DAR   : || [M.8] ENGINE    ||
// ||   :     codes, 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..5` (`0x003F`).               : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, 4-grain taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Metadata Kinds, Grains & DAR Codes| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins/Codes | O.4 Types/PODs | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-6A Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Block 1 metadata taxonomy, 4 structural grains, DAR codes & 12B/16B PODs.         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs mapping `DIAG_META_0101..0108`.            | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std` + Rungs `1..3` (`error`, `common`, `core`) only.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & DAR Presets   : Rev 5, baton `0x01`, `METADATA_AUDITOR_ID` & 8 `DIAG_META_*` codes. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Grain & PODs  : `MetadataFileKind`, `FrameworkGrain`, `ExtractedMetadata` & PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-6A Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Defines Block 1 metadata types, 4 structural framework grains & `DIAG_META_0101..0108` DAR codes.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates structural medium (`FrameworkGrain`) from maturity tier (`+1/0/-1/NULL`) across all files.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` docs keeping `cargo doc` clean with zero rail leakage.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-6A Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung-6A (`0x01`) Block 1 Metadata file kinds, 4 structural grains, summaries, and DAR codes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: Missing Block 1/5 banner.
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Vault 143/100-col drift.
 * - `[E-META-0103 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: Empty `@tag` or JSON key.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: W^X shebang breach.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Misaligned meta/seal err.
 * - `[I-META-0106 | Tryte5 245/0xF5 Await         | 0:AWAIT    ]`: Valid `0:MINIMAL` notice.
 * - `[W-META-0107 | Tryte5 245/0xF5 Await         | 0:AWAIT    ]`: Prior `-1:OUTDATED` note.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: Self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Recognizes every file format (Rust, C, Go, Shell, JSON, JSONC, docs, and non-templated text
 * files like `.gitignore`) so each file gets fair rules instead of false TOML rejections.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Separates [`MetadataFileKind`] (`16` variants) into four [`FrameworkGrain`] categories while
 * anchoring `DIAG_META_*` Tryte5 DAR codes and stack-only `12B`/`16B` proof PODs.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std` plus sealed Rung 1..3 (`error`, `common`, `core`) bindings.                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung-6A `types.rs` strictly downward with zero upward imports into `fmt`, `languages`, `cli`. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` (`no_leak=true`).                                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Standard Collections, Path & Rung 1..3 Interlock Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::{                                                                                                 // | || [O.2] USE_CM0   ||
    is_asm_path, is_json_path, is_jsonc_path, is_linker_script_path, is_modelfile_path,                              // | || [O.2] USE_CM1   ||
    is_shell_script_path, is_systemd_unit_path, is_yaml_path,                                                        // | || [O.2] USE_CM2   ||
};                                                                                                                   // | || [O.2] USE_CMN   ||
use crate::core::{CORE_SEALED, GroupCoord, MetadataTier, SubsectionCoord};                                           // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_META_BANNER_MISSING, DIAG_META_EMPTY_TAG, DIAG_META_GEOMETRY_DRIFT,                                         // | || [O.2] USE_E1    ||
    DIAG_META_MINIMAL_NOTICE, DIAG_META_MISALIGNED, DIAG_META_OUTDATED_NOTICE,                                       // | || [O.2] USE_E2    ||
    DIAG_META_SELF_AUDIT_HALT, DIAG_META_WX_VIOLATION,                                                               // | || [O.2] USE_E3    ||
};                                                                                                                 // ==| || [O.2] USE_EE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-6A Revision, Baton & Taxonomy Pins | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, module IDs & 16-kind / 4-grain taxonomy counts.                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 1 scanner, verifier, and all 4 external test tiers one shared diagnostic vocabulary.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Immutable `pub const` pins verified statically by Block 4 `A.1` calipers alongside Rung-1 codes.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Module IDs & Taxonomy Bounds ([MIN/REQ]) ]---------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-6A Identity, Baton & File-Kind/Grain Pins ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Rung-6A `metadata::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts types commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const METADATA_TYPES_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `metadata::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR-ed with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Emitted in `earned_baton` on valid run.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const METADATA_TYPES_BATON_BIT: u32 = 0x01;                                                                    // ==| || [PIN] BIT=0x01  ||
/**
 * Total supported [`MetadataFileKind`] variants (`18`, routing unknown text to `Generic`).
 *
 * # Value & Invariants
 * Fixed to `18u8`; stamped into [`MetadataTypesFlightCard`] and verified in Block 4 calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Kind count drift halts types commit.
 */                                                                                                                  // | || [O.3] DOC_KC    ||
pub const METADATA_FILE_KIND_COUNT: u8 = 18;                                                                       // ==| || [PIN] KINDS=18  ||
/**
 * Total supported [`FrameworkGrain`] physical framing categories (`4`).
 *
 * # Value & Invariants
 * Fixed to `4u8`; covers Closed Vault, Open-Border, Pure JSON, and Generic 5-Block banners.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Grain count drift halts types commit.
 */                                                                                                                  // | || [O.3] DOC_GC    ||
pub const FRAMEWORK_GRAIN_COUNT: u8 = 4;                                                                           // ==| || [PIN] GRAINS=4  ||
/**
 * Canonical module identifier registered inside `ACTIVE_AUDITORS`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.auditors.metadata"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identifier blocks hub commit.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const METADATA_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.metadata";                     // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated Rung-6A types leaf module identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.auditors.framework.metadata.types"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identifier blocks types commit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const METADATA_TYPES_MODULE_ID: &str =                                                                           // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.metadata.types";                                       // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: File Kinds, 4 Structural Grains, Metadata Structs & Proof PODs | Z=0 ONTOLOGY ]------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares `FrameworkGrain`, `MetadataFileKind`, `ExtractedMetadata`, `MetadataAssessment` & PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Enables format-aware 5-Block evaluation across code, Shell, pure JSON, JSONC & non-templated files. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(u8)]`/`#[repr(i8)]` enums & zero-padding 12B/16B `#[repr(C)]` PODs pinned in Block 4 `A.1`. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Structural Grains, File Kinds, Extracted Records & Proof PODs ([STD]) ]---------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: `FrameworkGrain`, `MetadataFileKind`, `ExtractedMetadata`, `MetadataAssessment` & PODs ] - | || [GRP] O.4.1.a   ||
/**
 * Four structural framing grains recognized universally across Rung-6 `auditors::framework`.
 *
 * # Variants
 * - `ClosedOptionAVault (0)`: Closed Option A `143+1` framed code, data, or shell files.
 * - `OpenTaggedBorder (1)`: `100`-col tagged open-border `.adoc`, `.md`, and `.jsonc`.
 * - `StructuredJsonObject (2)`: Pure commentless RFC-8259 `.json` objects.
 * - `GenericFiveBlockBanner (3)`: Universal 5-Block comment banners for non-templated text.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte unsigned discriminant (`0..=3`) embedded in stack Flight Cards.
 *
 * # Invariants
 * Separates physical framing medium from maturity tier (`+1/0/-1/NULL`) across all 5 blocks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Governs geometry rules per grain.
 */                                                                                                                  // | || [O.4] DOC_GR    ||
#[repr(u8)]                                                                                                          // | || [O.4] GR_REPR   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] GR_DRV    ||
pub enum FrameworkGrain {                                                                                            // | || [O.4] GR_DEF    ||
    /**
     * Closed Option A `143+1` Sovereign Vault frame (`Rust`, `C`, `Go`, `Shell`, `Toml`, etc.).
     */                                                                                                              // | || [O.4] GR_D1     ||
    ClosedOptionAVault = 0,                                                                                          // | || [O.4] GR_V1     ||
    /**
     * `100`-col open-border tagged ceiling/floor (`Adoc`, `Md`, inside-root `Jsonc`).
     */                                                                                                              // | || [O.4] GR_D2     ||
    OpenTaggedBorder = 1,                                                                                            // | || [O.4] GR_V2     ||
    /**
     * Pure RFC-8259 commentless JSON using `"block_1_metadata".."block_5_closing"` keys.
     */                                                                                                              // | || [O.4] GR_D3     ||
    StructuredJsonObject = 2,                                                                                        // | || [O.4] GR_V3     ||
    /**
     * Universal 5-Block comment-banner grain for non-templated files (`.gitignore`, `.txt`).
     */                                                                                                              // | || [O.4] GR_D4     ||
    GenericFiveBlockBanner = 3,                                                                                      // | || [O.4] GR_V4     ||
}                                                                                                                    // | || [O.4] GR_END    ||
/**
 * Language skin classification guiding format-aware Block 1..5 extraction and verification.
 *
 * # Variants
 * Covers `16` deterministic file skins (`Adoc`, `Md`, `Toml`, `Tablet`, `Frame`, `Slate`, `Cmake`,
 * `Makefile`, `Rust`, `Go`, `C`, `OmniTape`, `Shell`, `Json`, `Jsonc`, and `Generic`).
 *
 * # Invariants
 * Unknown extensions route cleanly to `Generic` (never silently misclassified as `Toml`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Passive skins reject `#!` shebangs.
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: `Generic` rests cleanly on standby.
 */                                                                                                                  // | || [O.4] DOC_FK    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] FK_DRV    ||
pub enum MetadataFileKind {                                                                                          // | || [O.4] FK_DEF    ||
    /**
     * AsciiDoc manual or specification (`.adoc`).
     */                                                                                                              // | || [O.4] FK_D01    ||
    Adoc,                                                                                                            // | || [O.4] FK_V01    ||
    /**
     * Markdown manual, README storefront, or Cognitive BIOS document (`.md`).
     */                                                                                                              // | || [O.4] FK_D02    ||
    Md,                                                                                                              // | || [O.4] FK_V02    ||
    /**
     * TOML manifest or rule data contract (`.toml`).
     */                                                                                                              // | || [O.4] FK_D03    ||
    Toml,                                                                                                            // | || [O.4] FK_V03    ||
    /**
     * Sealed 100-column Sovereign Vellum vault (`.tablet`).
     */                                                                                                              // | || [O.4] FK_D04    ||
    Tablet,                                                                                                          // | || [O.4] FK_V04    ||
    /**
     * Architectural context timber frame (`.frame`).
     */                                                                                                              // | || [O.4] FK_D05    ||
    Frame,                                                                                                           // | || [O.4] FK_V05    ||
    /**
     * Double-bracket working roster (`.slate`).
     */                                                                                                              // | || [O.4] FK_D06    ||
    Slate,                                                                                                           // | || [O.4] FK_V06    ||
    /**
     * CMake build orchestration manifest (`CMakeLists.txt`, `*.cmake`).
     */                                                                                                              // | || [O.4] FK_D07    ||
    Cmake,                                                                                                           // | || [O.4] FK_V07    ||
    /**
     * GNU Make command-base orchestrator or forwarder (`Makefile`, `*.mk`).
     */                                                                                                              // | || [O.4] FK_D08    ||
    Makefile,                                                                                                        // | || [O.4] FK_V08    ||
    /**
     * Rust source or test module (`.rs`).
     */                                                                                                              // | || [O.4] FK_D09    ||
    Rust,                                                                                                            // | || [O.4] FK_V09    ||
    /**
     * Go source or test module (`.go`, `go.mod`).
     */                                                                                                              // | || [O.4] FK_D10    ||
    Go,                                                                                                              // | || [O.4] FK_V10    ||
    /**
     * C or C++ header or source (`.c`, `.h`, `.cpp`, `.hpp`).
     */                                                                                                              // | || [O.4] FK_D11    ||
    C,                                                                                                               // | || [O.4] FK_V11    ||
    /**
     * Native OmniCode object or ribbon source (`.omni`, `.tape`).
     */                                                                                                              // | || [O.4] FK_D12    ||
    OmniTape,                                                                                                        // | || [O.4] FK_V12    ||
    /**
     * Executable POSIX/Bash shell script or external-cache runner (`.sh`, `.bash`).
     */                                                                                                              // | || [O.4] FK_D13    ||
    Shell,                                                                                                           // | || [O.4] FK_V13    ||
    /**
     * Pure RFC-8259 commentless JSON contract or SSOT registry (`.json`).
     */                                                                                                              // | || [O.4] FK_D14    ||
    Json,                                                                                                            // | || [O.4] FK_V14    ||
    /**
     * Open-border inside-root JSONC configuration (`.jsonc`, `devcontainer.json`, `tsconfig`).
     */                                                                                                              // | || [O.4] FK_D15    ||
    Jsonc,                                                                                                           // | || [O.4] FK_V15    ||
    /**
     * NASM or GNU GAS assembly source or include (`.asm`, `.nasm`, `.inc`, `.s`, `.S`).
     */                                                                                                              // | || [O.4] FK_D16    ||
    Asm,                                                                                                             // | || [O.4] FK_V16    ||
    /**
     * GNU `ld` or LLVM `lld` linker script (`.ld`, `.lds`).
     */                                                                                                              // | || [O.4] FK_D17    ||
    Ld,                                                                                                              // | || [O.4] FK_V17    ||
    /**
     * Systemd unit file (`.service`, `.timer`, `.socket`, `.target`, `.path`, `.mount`).
     */                                                                                                              // | || [O.4] FK_D18    ||
    Systemd,                                                                                                         // | || [O.4] FK_V18    ||
    /**
     * Open-border YAML configuration or CI workflow (`.yaml`, `.yml`).
     */                                                                                                              // | || [O.4] FK_D19    ||
    Yaml,                                                                                                            // | || [O.4] FK_V19    ||
    /**
     * Open-border Ollama local vocal-organ Modelfile (`Modelfile*`, `.modelfile`).
     */                                                                                                              // | || [O.4] FK_D20    ||
    Modelfile,                                                                                                       // | || [O.4] FK_V20    ||
    /**
     * Non-templated plain-text file evaluated via universal 5-Block banners (`.gitignore`).
     */                                                                                                              // | || [O.4] FK_D21    ||
    Generic,                                                                                                         // | || [O.4] FK_V21    ||
}                                                                                                                    // | || [O.4] FK_END    ||
/**
 * Extracted Block 1 and Block 5 Sovereign Metadata attributes for a single file.
 *
 * # Fields
 * Captures parsed `@tag`/JSON metadata maps, empty-tag coordinates, `M.0..M.9` chambers, Z-relief
 * markers, vault hull widths, geometry faults, Block 5 third-key witnesses, and Line-1 shebangs.
 *
 * # Invariants
 * Populated deterministically in one pass by `metadata::scan::extract_metadata_with_rules`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101..0105 | Tryte5 244/249/243/251]`: Consumed by `metadata::verify` for scoring.
 */                                                                                                                  // | || [O.4] DOC_EM    ||
#[derive(Debug, Clone, Default)]                                                                                     // | || [O.4] EM_DRV    ||
pub struct ExtractedMetadata {                                                                                       // | || [O.4] EM_DEF    ||
    /**
     * Key-value `@tag` or JSON metadata map (lowercased key without `@`, trimmed value).
     */                                                                                                              // | || [O.4] EM_D01    ||
    pub tags: BTreeMap<String, String>,                                                                              // | || [O.4] EM_F01    ||
    /**
     * Optional explicit `@group` tag anchoring `ALGO-02` cluster affinity.
     */                                                                                                              // | || [O.4] EM_D02    ||
    pub group: Option<String>,                                                                                       // | || [O.4] EM_F02    ||
    /**
     * Any explicitly declared `@key` lines or JSON fields with empty values (`line_no, tag`).
     */                                                                                                              // | || [O.4] EM_D03    ||
    pub empty_tags: Vec<(usize, String)>,                                                                            // | || [O.4] EM_F03    ||
    /**
     * Line number if legacy single `@date` tag is present.
     */                                                                                                              // | || [O.4] EM_D04    ||
    pub bare_date_line: Option<usize>,                                                                               // | || [O.4] EM_F04    ||
    /**
     * Detected `M.1`..`M.8` chamber markers inside Block 1.
     */                                                                                                              // | || [O.4] EM_D05    ||
    pub modules_found: Vec<String>,                                                                                  // | || [O.4] EM_F05    ||
    /**
     * Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 1.
     */                                                                                                              // | || [O.4] EM_D06    ||
    pub z_markers_found: Vec<String>,                                                                                // | || [O.4] EM_F06    ||
    /**
     * True if dual-audience `PURPOSE & ARCHITECTURAL ROLE` is present in Block 1.
     */                                                                                                              // | || [O.4] EM_D07    ||
    pub has_purpose_dual_audience: bool,                                                                             // | || [O.4] EM_F07    ||
    /**
     * True if tri-audience (`Everyday` + `Intermediate` + `Systems/Senior/CPI-SI`) appears.
     */                                                                                                              // | || [O.4] EM_D08    ||
    pub has_tri_audience: bool,                                                                                      // | || [O.4] EM_F08    ||
    /**
     * True if Block 1 opens a Sovereign (`140` or `143`-col) or Open-Border hull.
     */                                                                                                              // | || [O.4] EM_D09    ||
    pub has_140_vault_hull: bool,                                                                                    // | || [O.4] EM_F09    ||
    /**
     * Detected width of the Block 1 hull (`143`, `140`, `100`, or `0` if unframed).
     */                                                                                                              // | || [O.4] EM_D10    ||
    pub detected_vault_cols: usize,                                                                                  // | || [O.4] EM_F10    ||
    /**
     * Line-level geometry faults observed inside a declared Block 1 hull.
     */                                                                                                              // | || [O.4] EM_D11    ||
    pub vault_geometry_errors: Vec<(usize, String)>,                                                                 // | || [O.4] EM_F11    ||
    /**
     * True when `BLOCK 1:` banner or `"block_1_metadata"` key exists in the buffer.
     */                                                                                                              // | || [O.4] EM_D12    ||
    pub has_block1_banner: bool,                                                                                     // | || [O.4] EM_F12    ||
    /**
     * True when `BLOCK 5:` banner or `"block_5_closing"` key exists in the buffer.
     */                                                                                                              // | || [O.4] EM_D13    ||
    pub has_block5_banner: bool,                                                                                     // | || [O.4] EM_F13    ||
    /**
     * True when Block 1 explicitly declares skeleton / minimal / wireframe mode.
     */                                                                                                              // | || [O.4] EM_D14    ||
    pub has_skeleton_marker: bool,                                                                                   // | || [O.4] EM_F14    ||
    /**
     * True if Block 5 holds a legacy WEB Echo (`@scripture_web_echo`).
     */                                                                                                              // | || [O.4] EM_D15    ||
    pub has_block5_web_echo: bool,                                                                                   // | || [O.4] EM_F15    ||
    /**
     * Extracted Block 5 legacy WEB echo line content.
     */                                                                                                              // | || [O.4] EM_D16    ||
    pub block5_echo_line: String,                                                                                    // | || [O.4] EM_F16    ||
    /**
     * True if Block 5 holds a triadic V2 3rd key (`@scripture_third_key`).
     */                                                                                                              // | || [O.4] EM_D17    ||
    pub has_block5_third_key: bool,                                                                                  // | || [O.4] EM_F17    ||
    /**
     * Extracted Block 5 `@scripture_third_key` line content.
     */                                                                                                              // | || [O.4] EM_D18    ||
    pub block5_third_key_line: String,                                                                               // | || [O.4] EM_F18    ||
    /**
     * Exploratory domain `@tag` keys declared beyond the 24 canonical Vault tags.
     */                                                                                                              // | || [O.4] EM_D19    ||
    pub custom_tags: Vec<String>,                                                                                    // | || [O.4] EM_F19    ||
    /**
     * True if Block 1 declares `[M.0]` Metadata Index / TOC (`meta_require_index_m0`).
     */                                                                                                              // | || [O.4] EM_D20    ||
    pub has_m0_index: bool,                                                                                          // | || [O.4] EM_F20    ||
    /**
     * True if Block 1 declares `[M.9]` Metadata Contract gate (`meta_require_metadata_contract`).
     */                                                                                                              // | || [O.4] EM_D21    ||
    pub has_m9_contract: bool,                                                                                       // | || [O.4] EM_F21    ||
    /**
     * True if Block 1 declares `METADATA --> OPENING` flow arrow (`meta_require_flow_arrow`).
     */                                                                                                              // | || [O.4] EM_D22    ||
    pub has_flow_arrow: bool,                                                                                        // | || [O.4] EM_F22    ||
    /**
     * Extracted `@metadata_contract` payload when declared inside Block 1.
     */                                                                                                              // | || [O.4] EM_D23    ||
    pub metadata_contract_line: Option<String>,                                                                      // | || [O.4] EM_F23    ||
    /**
     * True when `@metadata_contract` explicitly includes `no_leak=true`.
     */                                                                                                              // | || [O.4] EM_D24    ||
    pub has_metadata_contract_no_leak: bool,                                                                         // | || [O.4] EM_F24    ||
    /**
     * Optional exploratory Block 1 chambers (`M.10`..`M.99`, `M.X`) beyond `M.0`..`M.9`.
     */                                                                                                              // | || [O.4] EM_D25    ||
    pub exploratory_modules: Vec<String>,                                                                            // | || [O.4] EM_F25    ||
    /**
     * Extracted 3-level `Subsection` coordinates (`M.y.z`) inside Block 1.
     */                                                                                                              // | || [O.4] EM_D26    ||
    pub subsections_found: Vec<SubsectionCoord>,                                                                     // | || [O.4] EM_F26    ||
    /**
     * Extracted 4-level `Group` coordinates (`M.y.z.<g>`) inside Block 1.
     */                                                                                                              // | || [O.4] EM_D27    ||
    pub groups_found: Vec<GroupCoord>,                                                                               // | || [O.4] EM_F27    ||
    /**
     * True when Block 1 uses modern `100`-col tagged open-border ceilings/floors.
     */                                                                                                              // | || [O.4] EM_D28    ||
    pub is_open_border_doc: bool,                                                                                    // | || [O.4] EM_F28    ||
    /**
     * True when Block 1 was extracted from a pure RFC-8259 `"block_1_metadata"` JSON object.
     */                                                                                                              // | || [O.4] EM_D29    ||
    pub is_structured_json: bool,                                                                                    // | || [O.4] EM_F29    ||
    /**
     * True when a bare Line-1 executable shebang (`#!`) appeared before Block 1.
     */                                                                                                              // | || [O.4] EM_D30    ||
    pub has_shebang_line1: bool,                                                                                     // | || [O.4] EM_F30    ||
}                                                                                                                    // | || [O.4] EM_END    ||
/**
 * Complete quad-state Block 1 assessment outcome for a single audited file.
 *
 * # Fields
 * - `tier`: Final quad-state [`MetadataTier`] (`Standard`, `Minimal`, `AlignedOutdated`,
 *   or `Misaligned`).
 * - `extracted`: Parsed [`ExtractedMetadata`] record.
 * - `gaps`: Explicit upgrade debt notes when `tier != Standard`.
 * - `seal_verified_crypto`: `true` when live Track 3 V1/V2 unseal verified cleanly.
 *
 * # Invariants
 * `tier == MetadataTier::Standard` implies `gaps.is_empty()` and zero hard errors emitted.
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: `MetadataTier::Minimal` notice.
 * - `[W-META-0107 | Tryte5 245/0xF5 Await | 0:AWAIT]`: `MetadataTier::AlignedOutdated` note.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `MetadataTier::Misaligned`.
 */                                                                                                                  // | || [O.4] DOC_MA    ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] MA_DRV    ||
pub struct MetadataAssessment {                                                                                      // | || [O.4] MA_DEF    ||
    /**
     * Final quad-state tier (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
     */                                                                                                              // | || [O.4] MA_D1     ||
    pub tier: MetadataTier,                                                                                          // | || [O.4] MA_F1     ||
    /**
     * Parsed Sovereign Metadata fields and geometry flags.
     */                                                                                                              // | || [O.4] MA_D2     ||
    pub extracted: ExtractedMetadata,                                                                                // | || [O.4] MA_F2     ||
    /**
     * Explicit upgrade debt reasons when `tier != Standard`.
     */                                                                                                              // | || [O.4] MA_D3     ||
    pub gaps: Vec<String>,                                                                                           // | || [O.4] MA_F3     ||
    /**
     * `true` when live Track 3 cryptographic unseal ran and succeeded.
     */                                                                                                              // | || [O.4] MA_D4     ||
    pub seal_verified_crypto: bool,                                                                                  // | || [O.4] MA_F4     ||
}                                                                                                                    // | || [O.4] MA_END    ||
/**
 * Quad-state T4 outcome for `metadata::types` classification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Dedicated format kind (`Adoc..Jsonc`) resolved deterministically.
 * - `Await (0)`: `Generic` fallback or standby `None` probe resting cleanly.
 * - `Rollback (-1)`: Classification anomaly detected.
 * - `Halt (-2)`: Rung-3 interlock or self-audit trip.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`) for stack PODs.
 *
 * # Invariants
 * Total ordering matches `Proceed > Await > Rollback > Halt` for monotone meet (`min`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Standby or `Generic` route.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Classification anomaly.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Types self-audit failure.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MetadataTypesStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /**
     * All 16 file kinds and 4 structural grains map deterministically (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Generic fallback or standby probe resting calmly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Classification anomaly detected (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Self-audit or Rung-3 interlock tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `metadata::types` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `kind_count` / `grain_count`: Pinned `16` kinds and `4` structural grains.
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI clarity and micro verdict.
 * - `diag_count` / `reserved`: Active `DIAG_META_*` count (`8`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * `reserved` is always `0`; `kind_count == 16` and `grain_count == 4` required for commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `macro_cpi <= 0` blocks commit.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MetadataTypesFlightCard {                                                                                 // | || [O.4] FC_DEF    ||
    /**
     * Active `MetadataFileKind` count pinned at compile time (`16`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub kind_count: u32,                                                                                             // | || [POD] KINDS     ||
    /**
     * Active `FrameworkGrain` count pinned at compile time (`4`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub grain_count: u32,                                                                                            // | || [POD] GRAINS    ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Active `DIAG_META_*` preset count (`8`).
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub diag_count: u8,                                                                                              // | || [POD] DIAGS     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `metadata::types` Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x01 << 16` when valid, `0` on fault).
 * - `criteria_mask` / `escalation_code`: Four-section pass mask and DAR subcode (`105`/`108`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof cells.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * Interlocks downward on `CORE_SEALED == 1`; `earned_baton != 0` iff valid and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `105` on rollback.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `108` on halt.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MetadataTypesProofSheet {                                                                                 // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`METADATA_TYPES_BATON_BIT = 0x01` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `105` rollback, `108` halt).
     */                                                                                                              // | || [O.4] PS_D3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 classification triad verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [O.4] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_D8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_D9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_D10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_D11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sorts every repository file into its honest format before checking a single rule.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Maps 16 `MetadataFileKind` variants onto 4 `FrameworkGrain` shapes and 8         : || [O.5] INTERMED  ||
// ||   :   `DIAG_META_0101..0108` codes shared cleanly across Blocks 1..5.                                             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x01`) static taxonomy eliminating false `_ => Toml` fallback : || [O.5] ENGINE    ||
// ||   :   with zero upward dependencies and exact 12B/16B `#[repr(C)]` C-ABI PODs.                                    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | File Kind, Grain & Tag Methods            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Grain Methods | [B.2] MetadataFileKind | [B.3] Eval | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 ]---+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   FrameworkGrain     : Canonical string labels & structural property queries across 4 grains.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> MetadataFileKind   : Path classifier (`16` kinds, `Generic` fallback), `grain` & `shape_tag`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Types Evaluator    : `eval_metadata_types_status` mapping path probes into T4 states.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] FrameworkGrain Structural Queries | Z=0 GRAIN ]-----------------------------------------------+ || [B.1] GRAIN     ||
// || | DOC: WHAT - Exposes canonical labels and framing traits across the four `FrameworkGrain` variants.              | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets all five Block 1..5 capsules branch on physical grain cleanly instead of duplicating matches.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` methods on `FrameworkGrain` (`zero_heap`, `zero_unsafe`).                           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Grain Label & Structural Predicates ([MIN/REQ]) ]-------------------------------------------------- | || [B.1.1] GRAIN   ||
// || | - - [ Group B.1.1.a: `FrameworkGrain::as_str` & Framing Queries ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl FrameworkGrain {                                                                                                // | || [B.1] IMP_GR    ||
    /**
     * Returns the canonical snake-case label for this structural [`FrameworkGrain`].
     *
     * # Arguments
     * - `self`: Structural grain variant classifying a file's physical framing grammar.
     *
     * # Returns
     * Static lowercase snake-case identifier string (`"closed_option_a_vault"`,
     * `"open_tagged_border"`, `"structured_json_object"`, or `"generic_five_block_banner"`).
     *
     * # Panics & Invariants
     * Pure `const fn` with exhaustive matching; never panics or allocates.
     *
     * # Diagnostic & DAR Codes
     * Consumed by Block `1..5` scanners and verifiers when reporting
     * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` geometry faults.
     */                                                                                                              // | || [B.1] DOC_AS    ||
    #[must_use]                                                                                                      // | || [B.1] MU_AS     ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [B.1] FN_AS     ||
        match self {                                                                                                 // | || [B.1] AS_MT     ||
            Self::ClosedOptionAVault => "closed_option_a_vault",                                                     // | || [B.1] AS_0      ||
            Self::OpenTaggedBorder => "open_tagged_border",                                                          // | || [B.1] AS_1      ||
            Self::StructuredJsonObject => "structured_json_object",                                                  // | || [B.1] AS_2      ||
            Self::GenericFiveBlockBanner => "generic_five_block_banner",                                             // | || [B.1] AS_3      ||
        }                                                                                                            // | || [B.1] AS_MTE    ||
    }                                                                                                                // | || [B.1] FN_ASE    ||
}                                                                                                                    // | || [B.1] IMP_GRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> MetadataFileKind Path Classifier & Grain Mapping | Z=0 CLASSIFIER ]-------------------------+ || [B.2] KIND      ||
// || | DOC: WHAT - Maps file paths onto `16` `MetadataFileKind` variants, `FrameworkGrain`, shebang & `shape_tag`.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Replaces legacy `_ => Self::Toml` with honest `Shell`, `Json`, `Jsonc` & `Generic` routing.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates `.sh`, `.json`, `.jsonc` detection to Rung-2B `common::paths` classifiers.                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Deterministic Path Classification & Grain Queries ([MIN/REQ]) ]------------------------------------ | || [B.2.1] KIND    ||
// || | - - [ Group B.2.1.a: `from_path`, `grain`, `supports_vault_140`, `allows_shebang_line1` & `shape_tag` ] - - -   | || [GRP] B.2.1.a   ||
impl MetadataFileKind {                                                                                              // | || [B.2] IMP_FK    ||
    /**
     * Detects [`MetadataFileKind`] deterministically from file name or extension.
     *
     * # Arguments
     * - `path`: Target file path whose filename and extension are inspected.
     *
     * # Returns
     * Matching [`MetadataFileKind`] across all 16 formats, falling back honestly to
     * [`MetadataFileKind::Generic`] for unknown or non-templated text files.
     *
     * # Panics & Invariants
     * Never panics on missing filenames, non-UTF-8 bytes, or extensionless paths; delegates
     * `.sh`, `.json`, and `.jsonc` detection to `common::paths`.
     *
     * # Diagnostic & DAR Codes
     * Unknown paths route to [`MetadataFileKind::Generic`] (`0:AWAIT` under
     * `[I-META-0106 | Tryte5 245/0xF5 Await]`) rather than false `Toml` classification.
     */                                                                                                              // | || [B.2] DOC_FP    ||
    #[must_use]                                                                                                      // | || [B.2] MU_FP     ||
    pub fn from_path(path: &Path) -> Self {                                                                          // | || [B.2] FN_FP     ||
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                          // | || [B.2] FP_NM     ||
        if name == "CMakeLists.txt" || name.ends_with(".cmake") {                                                    // | || [B.2] FP_CMK    ||
            return Self::Cmake;                                                                                      // | || [B.2] FP_CMKR   ||
        }                                                                                                            // | || [B.2] FP_CMKE   ||
        if name == "Makefile"                                                                                        // | || [B.2] FP_MK0    ||
            || name == "GNUmakefile"                                                                                 // | || [B.2] FP_MK1    ||
            || name.starts_with("Makefile.")                                                                         // | || [B.2] FP_MK2    ||
            || name.ends_with(".mk")                                                                                 // | || [B.2] FP_MK3    ||
        {                                                                                                            // | || [B.2] FP_MKB    ||
            return Self::Makefile;                                                                                   // | || [B.2] FP_MKR    ||
        }                                                                                                            // | || [B.2] FP_MKE    ||
        if name == "go.mod" {                                                                                        // | || [B.2] FP_GM     ||
            return Self::Go;                                                                                         // | || [B.2] FP_GMR    ||
        }                                                                                                            // | || [B.2] FP_GME    ||
        if is_shell_script_path(path) {                                                                              // | || [B.2] FP_SH     ||
            return Self::Shell;                                                                                      // | || [B.2] FP_SHR    ||
        }                                                                                                            // | || [B.2] FP_SHE    ||
        if is_jsonc_path(path) {                                                                                     // | || [B.2] FP_JC     ||
            return Self::Jsonc;                                                                                      // | || [B.2] FP_JCR    ||
        }                                                                                                            // | || [B.2] FP_JCE    ||
        if is_json_path(path) {                                                                                      // | || [B.2] FP_JS     ||
            return Self::Json;                                                                                       // | || [B.2] FP_JSR    ||
        }                                                                                                            // | || [B.2] FP_JSE    ||
        if is_asm_path(path) {                                                                                       // | || [B.2] FP_ASM    ||
            return Self::Asm;                                                                                        // | || [B.2] FP_ASMR   ||
        }                                                                                                            // | || [B.2] FP_ASME   ||
        if is_linker_script_path(path) {                                                                             // | || [B.2] FP_LD     ||
            return Self::Ld;                                                                                         // | || [B.2] FP_LDR    ||
        }                                                                                                            // | || [B.2] FP_LDE    ||
        if is_systemd_unit_path(path) {                                                                              // | || [B.2] FP_SYS    ||
            return Self::Systemd;                                                                                    // | || [B.2] FP_SYSR   ||
        }                                                                                                            // | || [B.2] FP_SYSE   ||
        if is_yaml_path(path) {                                                                                      // | || [B.2] FP_YML    ||
            return Self::Yaml;                                                                                       // | || [B.2] FP_YMLR   ||
        }                                                                                                            // | || [B.2] FP_YMLE   ||
        if is_modelfile_path(path) {                                                                                 // | || [B.2] FP_MDF    ||
            return Self::Modelfile;                                                                                  // | || [B.2] FP_MDFR   ||
        }                                                                                                            // | || [B.2] FP_MDFE   ||
        match path.extension().and_then(|s| s.to_str()).unwrap_or("") {                                              // | || [B.2] FP_MT     ||
            "adoc" => Self::Adoc,                                                                                    // | || [B.2] FP_AD     ||
            "md" | "markdown" => Self::Md,                                                                           // | || [B.2] FP_MD     ||
            "toml" => Self::Toml,                                                                                    // | || [B.2] FP_TM     ||
            "tablet" => Self::Tablet,                                                                                // | || [B.2] FP_TB     ||
            "frame" => Self::Frame,                                                                                  // | || [B.2] FP_FR     ||
            "slate" => Self::Slate,                                                                                  // | || [B.2] FP_SL     ||
            "rs" => Self::Rust,                                                                                      // | || [B.2] FP_RS     ||
            "go" => Self::Go,                                                                                        // | || [B.2] FP_GO     ||
            "c" | "h" | "cpp" | "hpp" => Self::C,                                                                    // | || [B.2] FP_C      ||
            "omni" | "tape" => Self::OmniTape,                                                                       // | || [B.2] FP_OM     ||
            _ => Self::Generic,                                                                                      // | || [B.2] FP_GN     ||
        }                                                                                                            // | || [B.2] FP_MTE    ||
    }                                                                                                                // | || [B.2] FN_FPE    ||
    /**
     * Returns the structural [`FrameworkGrain`] governing this [`MetadataFileKind`].
     *
     * # Arguments
     * - `self`: Classified file format variant.
     *
     * # Returns
     * One of the 4 [`FrameworkGrain`] physical framing families: `ClosedOptionAVault`,
     * `OpenTaggedBorder`, `StructuredJsonObject`, or `GenericFiveBlockBanner`.
     *
     * # Panics & Invariants
     * Pure `const fn` covering all 16 [`MetadataFileKind`] variants exhaustively; never panics.
     *
     * # Diagnostic & DAR Codes
     * Selects the Block `1..5` framing checks that emit
     * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`).
     */                                                                                                              // | || [B.2] DOC_GR    ||
    #[must_use]                                                                                                      // | || [B.2] MU_GR     ||
    pub const fn grain(self) -> FrameworkGrain {                                                                     // | || [B.2] FN_GR     ||
        match self {                                                                                                 // | || [B.2] GR_MT     ||
            Self::Adoc | Self::Md | Self::Jsonc | Self::Yaml | Self::Modelfile => {                                  // | || [B.2] GR_OP     ||
                FrameworkGrain::OpenTaggedBorder                                                                     // | || [B.2] GR_OP2    ||
            }                                                                                                        // | || [B.2] GR_OPE    ||
            Self::Json => FrameworkGrain::StructuredJsonObject,                                                      // | || [B.2] GR_JS     ||
            Self::Generic => FrameworkGrain::GenericFiveBlockBanner,                                                 // | || [B.2] GR_GN     ||
            Self::Toml | Self::Tablet | Self::Frame | Self::Slate | Self::Cmake                                      // | || [B.2] GR_CL0    ||
            | Self::Makefile | Self::Rust | Self::Go | Self::C | Self::OmniTape | Self::Shell                        // | || [B.2] GR_CL1    ||
            | Self::Asm | Self::Ld | Self::Systemd => {                                                              // | || [B.2] GR_CL1B   ||
                FrameworkGrain::ClosedOptionAVault                                                                   // | || [B.2] GR_CL2    ||
            }                                                                                                        // | || [B.2] GR_CLE    ||
        }                                                                                                            // | || [B.2] GR_MTE    ||
    }                                                                                                                // | || [B.2] FN_GRE    ||
    /**
     * Returns `true` when this format supports closed `143`-col or open-border Block 1 Vaults.
     *
     * # Arguments
     * - `self`: Classified file format variant.
     *
     * # Returns
     * `false` strictly for commentless [`Self::Json`] and [`Self::Generic`] plain-text files;
     * `true` for all 14 framed or open-border formats.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics or allocates.
     *
     * # Diagnostic & DAR Codes
     * Guards Block 1 hull extraction so pure JSON and generic text do not trigger spurious
     * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` closed-vault errors.
     */                                                                                                              // | || [B.2] DOC_V140  ||
    #[must_use]                                                                                                      // | || [B.2] MU_V140   ||
    pub const fn supports_vault_140(self) -> bool {                                                                  // | || [B.2] FN_V140   ||
        !matches!(self, Self::Json | Self::Generic)                                                                  // | || [B.2] V140_RET  ||
    }                                                                                                                // | || [B.2] FN_V140E  ||
    /**
     * Returns `true` when Line 1 may legally carry a bare `#!` executable shebang.
     *
     * # Arguments
     * - `self`: Classified file format variant.
     *
     * # Returns
     * `true` strictly for [`Self::Shell`]; `false` for all other 15 formats.
     *
     * # Panics & Invariants
     * Pure `const fn` enforcing the W^X passive-data boundary; never panics.
     *
     * # Diagnostic & DAR Codes
     * Passive formats carrying `#!` on Line 1 fail closed with
     * `[E-META-0104 | Tryte5 243/0xF3 Halt]` (`DIAG_META_WX_VIOLATION`).
     */                                                                                                              // | || [B.2] DOC_SHB   ||
    #[must_use]                                                                                                      // | || [B.2] MU_SHB    ||
    pub const fn allows_shebang_line1(self) -> bool {                                                                // | || [B.2] FN_SHB    ||
        matches!(self, Self::Shell)                                                                                  // | || [B.2] SHB_RET   ||
    }                                                                                                                // | || [B.2] FN_SHBE   ||
    /**
     * Returns `true` when this file kind is strictly passive data (`wx_safe=true`).
     *
     * # Arguments
     * - `self`: Classified file format variant.
     *
     * # Returns
     * `true` for `Toml`, `Tablet`, `Frame`, `Slate`, `Json`, and `Jsonc`; `false` otherwise.
     *
     * # Panics & Invariants
     * Pure `const fn` locking passive configuration files against executable headers; never
     * panics.
     *
     * # Diagnostic & DAR Codes
     * Pairs with `has_shebang_line1` in `metadata::verify` to trigger
     * `[E-META-0104 | Tryte5 243/0xF3 Halt]` (`DIAG_META_WX_VIOLATION`).
     */                                                                                                              // | || [B.2] DOC_WX    ||
    #[must_use]                                                                                                      // | || [B.2] MU_WX     ||
    pub const fn is_passive_wx_data(self) -> bool {                                                                  // | || [B.2] FN_WX     ||
        matches!(                                                                                                    // | || [B.2] WX_MT     ||
            self,                                                                                                    // | || [B.2] WX_0      ||
            Self::Toml | Self::Tablet | Self::Frame | Self::Slate | Self::Json | Self::Jsonc                         // | || [B.2] WX_1      ||
            | Self::Systemd | Self::Yaml | Self::Modelfile                                                           // | || [B.2] WX_2      ||
        )                                                                                                            // | || [B.2] WX_MTE    ||
    }                                                                                                                // | || [B.2] FN_WXE    ||
    /**
     * Returns the canonical lowercase format tag mixed into `ALGO-02` `V2` `shape_digest`.
     *
     * # Arguments
     * - `self`: Classified file format variant.
     *
     * # Returns
     * Static lowercase format slug (`"rust"`, `"shell"`, `"json"`, `"jsonc"`, etc.) bound
     * into the file's structural shape hash.
     *
     * # Panics & Invariants
     * Pure `const fn` with exhaustive matching across all 16 variants; never panics.
     *
     * # Diagnostic & DAR Codes
     * Cross-format seal reuse fails V2 verification under
     * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub const fn shape_tag(self) -> &'static str {                                                                   // | || [B.2] FN_ST     ||
        match self {                                                                                                 // | || [B.2] ST_MT     ||
            Self::Adoc => "adoc",                                                                                    // | || [B.2] ST_AD     ||
            Self::Md => "md",                                                                                        // | || [B.2] ST_MD     ||
            Self::Toml => "toml",                                                                                    // | || [B.2] ST_TM     ||
            Self::Tablet => "tablet",                                                                                // | || [B.2] ST_TB     ||
            Self::Frame => "frame",                                                                                  // | || [B.2] ST_FR     ||
            Self::Slate => "slate",                                                                                  // | || [B.2] ST_SL     ||
            Self::Cmake => "cmake",                                                                                  // | || [B.2] ST_CM     ||
            Self::Makefile => "makefile",                                                                            // | || [B.2] ST_MK     ||
            Self::Rust => "rust",                                                                                    // | || [B.2] ST_RS     ||
            Self::Go => "go",                                                                                        // | || [B.2] ST_GO     ||
            Self::C => "c",                                                                                          // | || [B.2] ST_C      ||
            Self::OmniTape => "omnitape",                                                                            // | || [B.2] ST_OM     ||
            Self::Shell => "shell",                                                                                  // | || [B.2] ST_SH     ||
            Self::Json => "json",                                                                                    // | || [B.2] ST_JS     ||
            Self::Jsonc => "jsonc",                                                                                  // | || [B.2] ST_JC     ||
            Self::Asm => "asm",                                                                                      // | || [B.2] ST_ASM    ||
            Self::Ld => "ld",                                                                                        // | || [B.2] ST_LD     ||
            Self::Systemd => "systemd",                                                                              // | || [B.2] ST_SYS    ||
            Self::Yaml => "yaml",                                                                                    // | || [B.2] ST_YML    ||
            Self::Modelfile => "modelfile",                                                                          // | || [B.2] ST_MDF    ||
            Self::Generic => "generic",                                                                              // | || [B.2] ST_GN     ||
        }                                                                                                            // | || [B.2] ST_MTE    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMP_FKE   ||
impl MetadataAssessment {                                                                                            // | || [B.2] IMP_MA    ||
    /**
     * Returns `true` when this Block 1 assessment cleared with zero hard errors.
     *
     * # Arguments
     * - `&self`: Completed Block 1 [`MetadataAssessment`] to inspect.
     *
     * # Returns
     * `true` for `Standard`, `Minimal`, or `AlignedOutdated`; `false` for `Misaligned`.
     *
     * # Panics & Invariants
     * Pure `const fn` reading only `self.tier`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Returns `false` strictly when hard faults emitted
     * `[E-META-0101..0105]` (`DIAG_META_*`) and dropped `tier` to `Misaligned`.
     */                                                                                                              // | || [B.2] DOC_PT    ||
    #[must_use]                                                                                                      // | || [B.2] MU_PT     ||
    pub const fn is_passing_tier(&self) -> bool {                                                                    // | || [B.2] FN_PT     ||
        !matches!(self.tier, MetadataTier::Misaligned)                                                             // ==| || [B.2] PT_RET    ||
    }                                                                                                                // | || [B.2] FN_PTE    ||
    /**
     * Returns `true` strictly when this file achieved full `+1:STANDARD` Block 1 compliance.
     *
     * # Arguments
     * - `&self`: Completed Block 1 [`MetadataAssessment`] to inspect.
     *
     * # Returns
     * `true` if and only if `self.tier == MetadataTier::Standard` and `self.gaps.is_empty()`.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation or mutation; never panics.
     *
     * # Diagnostic & DAR Codes
     * Any non-empty `gaps` keeps the file in `[I-META-0106 | Tryte5 245/0xF5 Await]`
     * (`Minimal`) or `[W-META-0107 | Tryte5 245/0xF5 Await]` (`AlignedOutdated`).
     */                                                                                                              // | || [B.2] DOC_ST2   ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST2    ||
    pub fn is_standard(&self) -> bool {                                                                              // | || [B.2] FN_ST2    ||
        self.tier == MetadataTier::Standard && self.gaps.is_empty()                                                // ==| || [B.2] ST2_RET   ||
    }                                                                                                                // | || [B.2] FN_ST2E   ||
}                                                                                                                    // | || [B.2] IMP_MAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Types Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------------+ || [B.3] EVAL      ||
// || | DOC: WHAT - Evaluates an optional [`MetadataFileKind`] into [`MetadataTypesStatus`].                            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 proof sheets and Block 5 projectors deterministic T4 semantics over file kinds.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` or `Generic` -> `Await`, known kinds -> `Proceed` (`const fn`).                              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only File-Kind Evaluator ([STD]) ]----------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_metadata_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`MetadataFileKind`] into its quad-state [`MetadataTypesStatus`].
 *
 * # Arguments
 * - `kind`: Optional classified file kind (`None` for standby probe, `Some(k)` for live).
 *
 * # Returns
 * [`MetadataTypesStatus::Proceed`] for all 15 dedicated formats, or
 * [`MetadataTypesStatus::Await`] for `None` and [`MetadataFileKind::Generic`].
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Dedicated format kinds (`Adoc..Jsonc`) -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `None` or [`MetadataFileKind::Generic`] -> `[I-META-0106 | Tryte5 245/0xF5 Await]`
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_metadata_types_status(kind: Option<MetadataFileKind>) -> MetadataTypesStatus {                     // | || [B.3] FN_EV     ||
    match kind {                                                                                                     // | || [B.3] EV_MT     ||
        None | Some(MetadataFileKind::Generic) => MetadataTypesStatus::Await,                                        // | || [B.3] EV_AW     ||
        Some(_) => MetadataTypesStatus::Proceed,                                                                   // ==| || [B.3] EV_PR     ||
    }                                                                                                                // | || [B.3] EV_MTE    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Recognizes code, Shell, JSON, JSONC, docs, and `.gitignore` accurately on sight.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `MetadataFileKind::from_path` (`16` variants) and `FrameworkGrain`   : || [B.4] INTERMED  ||
// ||   :   (`4` grains) so every Block 1..5 capsule shares one authoritative classification table.                     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6A (`0x01`) `rust_body.lib` leaf (`no_leak=true`)         : || [B.4] ENGINE    ||
// ||   :   eliminating `_ => Toml` misclassification across all downstream framework and CLI callers.                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Metadata Types 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Metadata Types DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-6A (`0x01`) file-kind, 4-grain, DAR code & 12B/16B POD 4x4 verification bench.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rung 3, Rev 5, `0x01`, `16`/`4` & PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `metadata_types_self_audit` confirming Shell/Json/Jsonc/Generic routing.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `metadata_types_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying all 16 kinds & 4 grains.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `metadata_types_proof_sheet` (16B POD, 1x eval, baton `0x01`).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Generic/None) | -1:ROLLBACK (E-META-0105) | NULL:HALT (E-META-0108).        | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rung-3 `CORE_SEALED`, Rev 5, `0x01`, `16` kinds, `4` grains & 12B/16B POD layouts.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers prevent silent grain/kind or ABI drift before runtime.              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` calipers paired with `const fn metadata_types_static_proof()`.     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Baton, Kind/Grain & POD Assertions ([MIN/REQ]) ]---------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-6A Types Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CORE_SEALED == 1);                                                                           // ==| || [A.1] CORE_PIN  ||
const _: () = assert!(METADATA_TYPES_REV == 5 && METADATA_TYPES_BATON_BIT == 0x01);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(METADATA_FILE_KIND_COUNT == 18 && FRAMEWORK_GRAIN_COUNT == 4);                               // ==| || [A.1] CNT_PIN   ||
const _: () = assert!(core::mem::size_of::<MetadataTypesFlightCard>() == 12);                                      // ==| || [A.1] FC_PIN    ||
const _: () = assert!(core::mem::size_of::<MetadataTypesProofSheet>() == 16);                                      // ==| || [A.1] PS_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] DG_PIN0   ||
    DIAG_META_BANNER_MISSING.subcode == 101 && DIAG_META_SELF_AUDIT_HALT.subcode == 108                              // | || [A.1] DG_PIN1   ||
);                                                                                                                 // ==| || [A.1] DG_PIN    ||
/**
 * Returns `true` when all static Rung-6A `metadata::types` invariants hold at compile time.
 *
 * # Arguments
 * None (evaluates compile-time constants and `size_of` pins).
 *
 * # Returns
 * `true` when `CORE_SEALED == 1`, `Rev 5`, baton `0x01`, `16` kinds, `4` grains, and
 * 12B/16B `#[repr(C)]` POD sizes all match.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation or I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any failure maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` inside
 * [`metadata_types_self_audit`] and [`metadata_types_proof_sheet`].
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn metadata_types_static_proof() -> bool {                                                                 // | || [A.1] FN_SP     ||
    CORE_SEALED == 1 && METADATA_TYPES_REV == 5 && METADATA_TYPES_BATON_BIT == 0x01                                  // | || [A.1] SP_1      ||
        && METADATA_FILE_KIND_COUNT == 18 && FRAMEWORK_GRAIN_COUNT == 4                                              // | || [A.1] SP_2      ||
        && core::mem::size_of::<MetadataTypesFlightCard>() == 12                                                     // | || [A.1] SP_3      ||
        && core::mem::size_of::<MetadataTypesProofSheet>() == 16                                                   // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Classification Self-Audit) | Z=0 AUDIT ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `Shell`, `Json`, `Jsonc`, `Generic`, `Rust`, `Md` & `Toml` classification & grain splits.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees unknown files never regress back to false `MetadataFileKind::Toml` classification.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `Path::new` checks returning `Err("[E-META-0108] ...")` on any predicate drift.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive File-Kind & Grain Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `metadata_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying all 4 grains and 16 file-kind mappings.
 *
 * # Arguments
 * None (runs pure in-memory `Path::new` classification probes across all 4 grains).
 *
 * # Returns
 * `Ok(())` when Shell, JSON, JSONC, devcontainer, Generic, and W^X predicates all hold.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` if any file-kind or grain predicate drifts.
 *
 * # Panics & Invariants
 * Read-only in-memory validation with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any predicate drift escalates to `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn metadata_types_self_audit() -> Result<(), &'static str> {                                                     // | || [A.2] FN_SA     ||
    if !metadata_types_static_proof()                                                                                // | || [A.2] SA_SP     ||
        || MetadataFileKind::from_path(Path::new("run.sh")) != MetadataFileKind::Shell                               // | || [A.2] SA_SH     ||
        || MetadataFileKind::from_path(Path::new("env.json")) != MetadataFileKind::Json                              // | || [A.2] SA_JS     ||
        || MetadataFileKind::from_path(Path::new("cfg.jsonc")) != MetadataFileKind::Jsonc                            // | || [A.2] SA_JC     ||
        || MetadataFileKind::from_path(Path::new(".devcontainer/devcontainer.json"))                                 // | || [A.2] SA_DC     ||
            != MetadataFileKind::Jsonc                                                                               // | || [A.2] SA_DCB    ||
        || MetadataFileKind::from_path(Path::new(".gitignore")) != MetadataFileKind::Generic                         // | || [A.2] SA_GN     ||
        || MetadataFileKind::from_path(Path::new("boot.asm")) != MetadataFileKind::Asm                               // | || [A.2] SA_ASM1   ||
        || MetadataFileKind::from_path(Path::new("entry.S")) != MetadataFileKind::Asm                                // | || [A.2] SA_ASM2   ||
        || MetadataFileKind::from_path(Path::new("kernel.ld")) != MetadataFileKind::Ld                               // | || [A.2] SA_LD     ||
        || MetadataFileKind::Asm.grain() != FrameworkGrain::ClosedOptionAVault                                       // | || [A.2] SA_GASM   ||
        || MetadataFileKind::Ld.grain() != FrameworkGrain::ClosedOptionAVault                                        // | || [A.2] SA_GLD    ||
        || MetadataFileKind::Shell.grain() != FrameworkGrain::ClosedOptionAVault                                     // | || [A.2] SA_G1     ||
        || MetadataFileKind::Jsonc.grain() != FrameworkGrain::OpenTaggedBorder                                       // | || [A.2] SA_G2     ||
        || MetadataFileKind::Json.grain() != FrameworkGrain::StructuredJsonObject                                    // | || [A.2] SA_G3     ||
        || MetadataFileKind::Generic.grain() != FrameworkGrain::GenericFiveBlockBanner                               // | || [A.2] SA_G4     ||
        || !MetadataFileKind::Shell.allows_shebang_line1()                                                           // | || [A.2] SA_SB1    ||
        || MetadataFileKind::Toml.allows_shebang_line1()                                                             // | || [A.2] SA_SB2    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-META-0108] metadata::types self-audit failed: kind/grain predicate drifted");                 // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `metadata_types_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes `DAR_MAP`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit trips before Block 5 commits kind or grain telemetry.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `metadata_types_self_audit` + `eval_metadata_types_status` cleanly.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `metadata_types_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<MetadataFileKind>` cleanly.
 *
 * # Arguments
 * - `kind`: Optional classified file kind to evaluate after self-audit clearance.
 *
 * # Returns
 * [`MetadataTypesStatus::Halt`] on self-audit failure, else [`eval_metadata_types_status`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `kind` if [`metadata_types_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * - Dedicated format kind -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `None` or `Generic` -> `[I-META-0106 | Tryte5 245/0xF5 Await]`
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn metadata_types_triad_gate(kind: Option<MetadataFileKind>) -> MetadataTypesStatus {                            // | || [A.3] FN_TG     ||
    if metadata_types_self_audit().is_err() { return MetadataTypesStatus::Halt; }                                    // | || [A.3] TG_HL     ||
    eval_metadata_types_status(kind)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Metadata Types Signal Semantics                     | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying all 16 kinds, 4 grains, Proof Sheet & Commit Law.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `Shell`, `Json`, `Jsonc` & `Generic` routing stays locked independently of scanner/verify. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Metadata Types Unit Tests ([STD]) ]-------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying Shell, JSON, JSONC, and Generic routing.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 4 newly added file kinds classify and emit exact `shape_tag` slugs.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any path classifier or shape tag drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms baseline `+1:PROCEED` classification across all 4 structural grains.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_metadata_types_sec1_always_pass_new_grains() {                                                           // | || [A.4] T1_FN     ||
        assert_eq!(                                                                                                  // | || [A.4] T1_1A     ||
            MetadataFileKind::from_path(Path::new("agy_cloud_setup.sh")), MetadataFileKind::Shell                    // | || [A.4] T1_1      ||
        );                                                                                                           // | || [A.4] T1_1B     ||
        assert_eq!(                                                                                                  // | || [A.4] T1_2A     ||
            MetadataFileKind::from_path(Path::new("environment.json")), MetadataFileKind::Json                       // | || [A.4] T1_2      ||
        );                                                                                                           // | || [A.4] T1_2B     ||
        assert_eq!(MetadataFileKind::from_path(Path::new("config.jsonc")), MetadataFileKind::Jsonc);                 // | || [A.4] T1_3      ||
        assert_eq!(MetadataFileKind::from_path(Path::new(".gitignore")), MetadataFileKind::Generic);                 // | || [A.4] T1_4      ||
        assert_eq!(MetadataFileKind::Shell.shape_tag(), "shell");                                                    // | || [A.4] T1_5      ||
        assert_eq!(MetadataFileKind::Json.shape_tag(), "json");                                                      // | || [A.4] T1_6      ||
        assert_eq!(MetadataFileKind::Jsonc.shape_tag(), "jsonc");                                                    // | || [A.4] T1_7      ||
        assert_eq!(MetadataFileKind::Generic.shape_tag(), "generic");                                                // | || [A.4] T1_8      ||
        assert_eq!(MetadataFileKind::from_path(Path::new("boot.asm")), MetadataFileKind::Asm);                       // | || [A.4] T1_9      ||
        assert_eq!(MetadataFileKind::from_path(Path::new("stub.S")), MetadataFileKind::Asm);                         // | || [A.4] T1_10     ||
        assert_eq!(MetadataFileKind::from_path(Path::new("link.ld")), MetadataFileKind::Ld);                         // | || [A.4] T1_11     ||
        assert_eq!(MetadataFileKind::Asm.shape_tag(), "asm");                                                        // | || [A.4] T1_12     ||
        assert_eq!(MetadataFileKind::Ld.shape_tag(), "ld");                                                          // | || [A.4] T1_13     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test ensuring unknown extensions never map to `Toml`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `notes.txt` routes to `Generic` and W^X passive-data flags stay distinct.
     *
     * # Panics & Invariants
     * Panics via `assert_ne!` / `assert!` on legacy `Toml` fallback or W^X inversion.
     *
     * # Diagnostic & DAR Codes
     * Protects `[E-META-0104 | Tryte5 243/0xF3 Halt]` passive-data boundary accuracy.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_metadata_types_sec2_never_fail_no_false_toml_fallback() {                                                // | || [A.4] T2_FN     ||
        assert_ne!(MetadataFileKind::from_path(Path::new("notes.txt")), MetadataFileKind::Toml);                     // | || [A.4] T2_1      ||
        assert_eq!(MetadataFileKind::from_path(Path::new("notes.txt")), MetadataFileKind::Generic);                  // | || [A.4] T2_2      ||
        assert!(MetadataFileKind::Json.is_passive_wx_data());                                                        // | || [A.4] T2_3      ||
        assert!(!MetadataFileKind::Shell.is_passive_wx_data());                                                      // | || [A.4] T2_4      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test locking grain labels, `DIAG_META_WX_VIOLATION`,
     * and `Generic` standby triage.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when grain labels, subcode `104`, and `Await` triage match expected constants.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if grain labels or subcode numbering drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-META-0104 | Tryte5 243/0xF3 Halt]` and `[I-META-0106 | Tryte5 245/0xF5 Await]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_metadata_types_sec3_invariants_diag_codes_and_grains() {                                                 // | || [A.4] T3_FN     ||
        assert_eq!(FrameworkGrain::StructuredJsonObject.as_str(), "structured_json_object");                         // | || [A.4] T3_1      ||
        assert_eq!(FrameworkGrain::OpenTaggedBorder.as_str(), "open_tagged_border");                                 // | || [A.4] T3_2      ||
        assert_eq!(DIAG_META_WX_VIOLATION.subcode, 104);                                                             // | || [A.4] T3_3      ||
        assert_eq!(                                                                                                  // | || [A.4] T3_4A     ||
            metadata_types_triad_gate(Some(MetadataFileKind::Generic)),                                              // | || [A.4] T3_4      ||
            MetadataTypesStatus::Await                                                                               // | || [A.4] T3_4B     ||
        );                                                                                                           // | || [A.4] T3_4C     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying Proof Sheet synthesis and `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `metadata_types_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_metadata_types_sec4_emergence_proof_sheet_and_commit() {                                                 // | || [A.4] T4_FN     ||
        let ps = metadata_types_proof_sheet(Some(MetadataFileKind::Shell));                                          // | || [A.4] T4_PS     ||
        let card = metadata_types_flight_card(Some(MetadataFileKind::Shell));                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_metadata_types_ready());                                                                          // | || [A.4] T4_RD     ||
        assert_eq!(commit_metadata_types_baton(&card), Ok(METADATA_TYPES_BATON_BIT));                                // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MetadataTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `metadata/mod.rs` verify `types.rs` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `metadata_types_flight_card` and `is_metadata_types_ready`.                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `metadata_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `metadata::types` criteria once (`1x`) and synthesizes a 16B
 * [`MetadataTypesProofSheet`].
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] evaluated for Section 3 live triad status.
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MetadataTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 108` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `105` (`[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn metadata_types_proof_sheet(kind: Option<MetadataFileKind>) -> MetadataTypesProofSheet {                       // | || [A.5] FN_PS     ||
    let s1: i8 = if metadata_types_static_proof() { 1 } else { -2 };                                                 // | || [A.5] PS_S1     ||
    let s2: i8 = if metadata_types_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 { eval_metadata_types_status(kind) as i8 } else { -2 };                                  // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && METADATA_TYPES_SEALED == 1 { s3 } else { -2 };                             // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 == -2 { 108 } else if t4 == -1 { 105 } else { 0 };                                          // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (METADATA_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                         // | || [A.5] PS_E1     ||
    } else {                                                                                                         // | || [A.5] PS_E2     ||
        0                                                                                                            // | || [A.5] PS_E3     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    MetadataTypesProofSheet {                                                                                        // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every file format maps cleanly to its honest home before audits inspect lines.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x01`) `rust_audit.lib` bench releasing `0x01` baton strictly : || [A.6] ENGINE    ||
// ||   :   when all 16 kinds, 4 grains & 8 `DIAG_META_*` presets hold (`no_leak=true`).                                : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `metadata_types_flight_card` & `is_metadata_types_ready`.                  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_metadata_types_rail` & `project_metadata_types_tryte5`.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `METADATA_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_metadata_types` & `commit_metadata_types_baton`.               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MetadataTypesFlightCard` via 1x `metadata_types_proof_sheet` & exposes readiness.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `metadata_types_flight_card` & `is_metadata_types_ready` ([MIN/REQ]) ]----------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MetadataTypesFlightCard`] by evaluating
 * [`metadata_types_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `kind`: Optional [`MetadataFileKind`] evaluated once for live Section 3 status.
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MetadataTypesFlightCard`] capturing `16` kinds, `4` grains,
 * `8` `DIAG_META_*` presets, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid `kind` -> `macro_cpi = +1`, `micro_si = +1` (`CLEAR:PROCEED`)
 * - `None` or `Generic` -> `micro_si = 0` (`[I-META-0106 | Tryte5 245/0xF5 Await]`)
 * - Self-audit halt -> `macro_cpi = -2`, `micro_si = -2` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn metadata_types_flight_card(kind: Option<MetadataFileKind>) -> MetadataTypesFlightCard {                       // | || [C.1] FN_FC     ||
    let ps = metadata_types_proof_sheet(kind);                                                                       // | || [C.1] FC_PS     ||
    MetadataTypesFlightCard {                                                                                        // | || [C.1] FC_0      ||
        kind_count: u32::from(METADATA_FILE_KIND_COUNT),                                                             // | || [C.1] FC_1      ||
        grain_count: u32::from(FRAMEWORK_GRAIN_COUNT),                                                               // | || [C.1] FC_1B     ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_2      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_2B     ||
        diag_count: 8,                                                                                               // | || [C.1] FC_2C     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_2D     ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `metadata::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `metadata_types_proof_sheet(Some(MetadataFileKind::Rust))`).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-META-0108 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_metadata_types_ready() -> bool {                                                                           // | || [C.1] FN_RD     ||
    metadata_types_proof_sheet(Some(MetadataFileKind::Rust)).earned_baton != 0                                     // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MetadataTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung-6A telemetry aligned with Track 0 Tryte5 (`243..246`) and CPI-SI Double-Rail semantics.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_metadata_types_rail` & `project_metadata_types_tryte5` ] - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MetadataTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`, `0` -> `[I-META-0106 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_metadata_types_rail(card: &MetadataTypesFlightCard) -> &'static str {                           // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MetadataTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataTypesFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` over `card.micro_si`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_metadata_types_tryte5(card: &MetadataTypesFlightCard) -> u8 {                                   // | || [C.2] FN_T5     ||
    match card.micro_si { 1 => 246, 0 => 245, -1 => 244, _ => 243 }                                                // ==| || [C.2] T5_RET    ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `METADATA_TYPES_SEALED = 1` consumed by `scan.rs` & `mod.rs`.   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Rung 6A without recursive runtime audits.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `scan.rs` `A.1`.                     | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `METADATA_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Rung-6A `metadata::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify all 16 kinds, 4 grains, and 12B/16B PODs;
 * read by `metadata::scan`, `metadata::verify`, and `metadata/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const METADATA_TYPES_SEALED: u32 = 1;                                                                          // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `METADATA_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, kind counts, or T4 state drifts (`-1`/`-2`).               | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_metadata_types` pure predicate gating `commit_metadata_types_baton`.                    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_metadata_types` & `commit_metadata_types_baton` ] - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `kind_count == 16`, `grain_count == 4`, `macro_cpi > 0`,
 * `micro_si >= 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_metadata_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` in [`commit_metadata_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_metadata_types(card: &MetadataTypesFlightCard) -> bool {                                     // | || [C.4] FN_CAN    ||
    card.kind_count == METADATA_FILE_KIND_COUNT as u32                                                               // | || [C.4] CAN_1     ||
        && card.grain_count == FRAMEWORK_GRAIN_COUNT as u32                                                          // | || [C.4] CAN_1B    ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.reserved == 0                                          // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_metadata_types`] before releasing `METADATA_TYPES_BATON_BIT`
 * (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(METADATA_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` whenever [`can_commit_metadata_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-META-0108 | Tryte5 243/0xF3 Halt]` (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_metadata_types_baton(                                                                            // | || [C.4] FN_CMT    ||
    card: &MetadataTypesFlightCard,                                                                                  // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if can_commit_metadata_types(card) { Ok(METADATA_TYPES_BATON_BIT) }                                              // | || [C.4] CMT_OK    ||
    else { Err("[E-META-0108] metadata::types commit law refused baton release") }                                 // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the file-type table cleanly so every file format starts on honest ground.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `16` file kinds, `4` grains, `8` `DIAG_META_*` codes & `0x01` baton.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x01`) leaf closing with 12B/16B PODs & ALGO-02 V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 16 file kinds, 4 grains & 8 DAR codes clear `0x01` baton cleanly.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Generic fallback or empty probe resting cleanly at calm standby.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Misclassification anomaly caught before downstream scanning runs.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-3 interlock or self-audit trip stops fail-closed (`E-META-0108`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Nehemiah 12:8 (open:WEB) [C51.242[+++++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Moreover the Levites: Jeshua, Binnui, Kadmiel, Sherebiah, Judah, [and] Mattaniah, who was over the         : || [C.5] 3RD_TXT   ||
// ||   :    thanksgiving, he and his brothers."                                                                        : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
