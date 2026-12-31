// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6A Metadata Extraction Scanner     | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/metadata/scan.rs                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.metadata.scan                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6A - Block 1 Multi-Grain Banner, Tag, Vault Geometry & JSON Object Extractor        | || [M.2] LAYER     ||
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
// || | @role          Scan Block 1..5 Anchors, @tags, Pure JSON Objects, JSONC Beams, Shell Shebang & Vault Geometry   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6A Scanner Leaf)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass line scan over Block 1..5 lines with zero external parsers                      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Line | IDEAL=Option A/Open/JSON | MAX=Whole Track File Sweep              | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: metadata/mod.rs | below: metadata/types, common, core, rules, scripture | out: verify.rs | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Handles all 4 grains: ClosedOptionA (incl. Shell), OpenTagged (incl. Jsonc), Json, Generic.   | || [M.6] INVAR 2   ||
// || |                3. Preserves exact Block 1 extraction compatibility across all existing Track 0..7 auditors.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 31:35                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "Oh that one would hear me! behold, my desire is, that the Almighty would answer me, and that mine          : || [Z:-1] KJV_TXT  ||
// ||   :    adversary had written a book."                                                                             : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Jeremiah 36:32                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Then took Jeremiah another scroll, and gave it to Baruch the scribe, the son of Neriah..."                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C56.15[--0+-]] (Job 31:35) | [C81.191[+0--+]] (Jeremiah 36:32) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Faithful line scanning reads every written tag, JSON field, and banner without distortion      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b610336ef81e55ed9fc05de5:99dae8990f3109425fa488f99f49d8bd98feb34fb845ad36      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads Block 1 headers across code, scripts, JSON, JSONC, and docs in one clean pass  : || [M.8] HUMAN     ||
// ||   :     so missing identity fields or bad borders are spotted accurately by line number.                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `extract_metadata_with_rules` plus pure JSON object extraction,     : || [M.8] INTERMED  ||
// ||   :     inside-root JSONC open-border scanning, and bare Line-1 Shell shebang geometry handling.                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6A (`0x02`) scanner leaf decoupling Block 1 parsing from Block 1 : || [M.8] ENGINE    ||
// ||   :     policy reporting (`verify.rs`) with zero external crates and 16B `MetadataScanProofSheet` verification.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, multi-grain scanning scope, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Metadata Scanner Axioms & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-6A Scanner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Block 1 multi-grain scanner imports, pins, status enum & 12B/16B proof PODs.      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs explaining 4-grain Block 1 extraction.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `metadata::types`, `common`, `core`, `rules` & `std`.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins  : Rev 5, baton `0x02`, JSONC ceiling `100` & module identifier.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `MetadataScanStatus`, 12B FlightCard & 16B ProofSheet PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Four-Grain Extraction Charter | Z=0 THRESHOLD ]---------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents multi-grain Block 1 & Block 5 extraction across Closed Vault, Open-Border, JSON & Generic.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Decouples line-by-line parsing from policy scoring (`verify.rs`) so both remain concise & testable. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` docs with zero rail leakage into generated `cargo doc`.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Scanner Scope ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6A (`0x02`) Block 1 multi-grain metadata extractor, vault geometry, and open-border scanner.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101 | Tryte5 244/0xF4 Rollback]`: Missing Block 1 / `"block_1_metadata"` anchor.
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`: Vault `143`-col or `100`-col open-border drift.
 * - `[E-META-0103 | Tryte5 244/0xF4 Rollback]`: Empty `@tag` or required pure JSON string.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt]`: Scanner self-audit invariant tripped.
 *
 * # For Everyday Builders & Non-Programmers
 * Reads headers, JSON metadata blocks, JSONC comment beams, and shell shebangs cleanly in one pass.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Exposes `extract_metadata_with_rules` plus shared `inspect_sovereign_140_span`,
 * `inspect_open_border_adoc_span`, `inspect_open_border_md_span`, `inspect_open_border_jsonc_span`,
 * and `inspect_framed_image_span` helpers consumed by Blocks `2..5`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std`, Rung 2..4 (`common`, `core`, `rules`) and sibling `super::types`.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`types 0x01 -> scan 0x02 -> verify 0x04 -> mod.rs`).                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` (`no_leak=true`).                                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Standard Map, Common/Core/Rules & Rung-6A Types Imports ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use crate::common::contracts::parse_contract_kv_tokens;                                                              // | || [O.2] USE_CON   ||
use crate::common::lex::is_multiline_doc_window_open;                                                                // | || [O.2] USE_LEX   ||
use crate::common::vault::{contains_z_compact, strip_metadata_line_decor};                                           // | || [O.2] USE_VLT   ||
use crate::core::{                                                                                                   // | || [O.2] USE_C0    ||
    ColumnZone, MAX_LINE_COLS, audit_subsection_group_hierarchy, effective_adoc_max_line_cols,                       // | || [O.2] USE_C1    ||
    find_open_border_adoc_span, find_open_border_md_span, inspect_framed_code_line,                                  // | || [O.2] USE_C2    ||
    is_block_banner_line, is_md_v2_seal_exempt_line, is_open_border_beam,                                            // | || [O.2] USE_C3    ||
    is_supported_vault_width, is_tagged_open_border_adoc_open, is_tagged_open_border_md_close,                       // | || [O.2] USE_C4    ||
    is_tagged_open_border_md_open, strip_vault_comment_prefix, vault_pillar_idx_for_width,                           // | || [O.2] USE_C5    ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_C6    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::types::{                                                                                                  // | || [O.2] USE_T0    ||
    ExtractedMetadata, FrameworkGrain, METADATA_TYPES_SEALED, MetadataFileKind,                                      // | || [O.2] USE_T1    ||
    metadata_types_static_proof,                                                                                     // | || [O.2] USE_T2    ||
};                                                                                                                 // ==| || [O.2] USE_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Scanner Revision, Baton & Width Pins | Z=0 PINS ]--------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, `JSONC_OPEN_CEILING_COLS = 100` & scanner module identifier.        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps JSONC 100-col open-border and JSON 100-col pure-object bounds explicit and verifiable.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` calipers before any scan runs.                                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Scanner Revision, Baton & Width Constants ([MIN/REQ]) ]-------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-6A Scanner Identity & Column Bounds ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Rung-6A `metadata::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift blocks scan commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const METADATA_SCAN_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `metadata::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` combined with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Emitted inside `earned_baton` on valid run.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const METADATA_SCAN_BATON_BIT: u32 = 0x02;                                                                     // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical 100-column ceiling for pure JSON and inside-root JSONC open-border frames (`100`).
 *
 * # Value & Invariants
 * Fixed to `100` columns matching Open-Border `.adoc`/`.md` ceilings and pinned in Block 4.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Exceeding 100 cols flags drift.
 */                                                                                                                  // | || [O.3] DOC_JC    ||
pub const JSON_OPEN_CEILING_COLS: usize = 100;                                                                     // ==| || [PIN] JC=100    ||
/**
 * Canonical dot-separated Rung-6A scanner leaf module identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.auditors.framework.metadata.scan"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identifier halts commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const METADATA_SCAN_MODULE_ID: &str =                                                                            // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.metadata.scan";                                        // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Scanner Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MetadataScanStatus`, 12B `MetadataScanFlightCard` & 16B `MetadataScanProofSheet` PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for Block 1 multi-grain extraction readiness.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Scanner Status & Proof PODs ([STD]) ]-------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: MetadataScanStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `metadata::scan` Block 1 extraction (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Framed hull or `@metadata_contract` extracted cleanly with zero errors.
 * - `Await (0)`: Clean minimal Block 1 banner extracted without errors.
 * - `Rollback (-1)`: Missing banner, geometry drift, or empty tag caught.
 * - `Halt (-2)`: Lower-leaf interlock or scanner self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`) for stack PODs.
 *
 * # Invariants
 * Total ordering matches `Proceed > Await > Rollback > Halt` for monotone meet (`min`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Minimal banner standby.
 * - `[E-META-0101..0103 | Tryte5 244/249 | -1:ROLLBACK]`: Missing/geometry/empty tag fault.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit failure.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MetadataScanStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * Block 1 extracted with zero geometry or empty-tag errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Minimal banner extracted with zero errors awaiting STD chambers (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Geometry error, empty tag, or missing Block 1 anchor caught (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Self-audit or lower-leaf interlock tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `metadata::scan` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `tag_count`: Count of extracted Block 1 `@tag` or JSON metadata entries.
 * - `fault_count`: Count of geometry or empty-tag errors recorded during extraction.
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI clarity and micro verdict.
 * - `grain_id`: Detected [`FrameworkGrain`] numeric discriminant (`0..=3`).
 * - `reserved`: Explicit zero tail byte (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * `reserved` is always `0`; `macro_cpi <= 0` fails closed in Block 5 projectors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101..0103 | Tryte5 244/249 | -1:ROLLBACK]`: Non-zero `fault_count` blocks commit.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `macro_cpi <= 0` trips halt.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MetadataScanFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Extracted tag count (`0..=u32::MAX`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub tag_count: u32,                                                                                              // | || [POD] TAGS      ||
    /**
     * Geometry and empty-tag fault count (`0` when clean).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub fault_count: u32,                                                                                            // | || [POD] FAULTS    ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Detected grain discriminant (`FrameworkGrain as u8`).
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub grain_id: u8,                                                                                                // | || [POD] GRAIN     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `metadata::scan` Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x02 << 16` when valid, `0` on fault).
 * - `criteria_mask` / `escalation_code`: Four-section pass mask and DAR subcode (`102`/`108`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof cells.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * Interlocks downward on `METADATA_TYPES_SEALED == 1`; `earned_baton != 0` iff valid and `>= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Escalates `102` on fault.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `108` on halt.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MetadataScanProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`METADATA_SCAN_BATON_BIT = 0x02` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `102` geometry, `108` halt).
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
     * Section 3 extraction triad verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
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
// ||   : For Everyday Builders: Reads headers cleanly across code, Shell, pure JSON, JSONC, and plain text files.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps line scanning, pure JSON key extraction, and span geometry checks in one   : || [O.5] INTERMED  ||
// ||   :   leaf shared cleanly by `metadata::verify` and Blocks `2..5` (`opening`, `body`, `audit`, `closing`).        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x02`) zero-dep scanner interlocking downward on `types.rs`   : || [O.5] ENGINE    ||
// ||   :   (`0x01`) with exact 12B/16B `#[repr(C)]` proof PODs.                                                        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Multi-Grain Block 1 Extractor & Geometry  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Extractor | [B.2] JSON/JSONC/Shell | [B.3] Span Geometry | [B.4] WHY/Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Scanner Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Core Extractor     : `extract_metadata_with_rules` + `@tag`/AsciiDoc/Tablet parsers.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> New-Grain Scanners : Pure RFC-8259 JSON, Inside-Root JSONC & Bare-Line-1 Shell extractors.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Span Inspectors    : Shared `inspect_sovereign_140_span`, `open_border_*` & `framed_image`.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Multi-Grain Block 1 & Block 5 Metadata Extractor | Z=0 EXTRACT ]------------------------------+ || [B.1] EXTRACT   ||
// || | DOC: WHAT - Extracts Block 1 tags, M.0..M.9 chambers, Z-relief, vault geometry & Block 5 witness keys cleanly.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 16 `MetadataFileKind` skins behind one structured `ExtractedMetadata` output.           | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Dispatches pure JSON to `extract_json_metadata`, else runs single-pass line/tag/geometry scanning.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `extract_metadata_with_rules` & Tag Parsing Helpers ([MIN/REQ]) ]---------------------------------- | || [B.1.1] EXTRACT ||
// || | - - [ Group B.1.1.a: Main Extractor & Module/Tag Helpers ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Extracts Block 1 tags, `M.0..M.9` chambers, Z-markers, hull geometry, and Block 5 witness
 * lines cleanly across all 16 [`MetadataFileKind`] formats and 4 [`FrameworkGrain`] skins.
 *
 * # Arguments
 * - `text`: Full UTF-8 source contents of the target file.
 * - `kind`: Classified [`MetadataFileKind`] selecting JSON, JSONC, Shell, or Vault scanning.
 * - `rules`: Active [`RuleSet`] providing vault column width, standard modules, and tags.
 *
 * # Returns
 * Populated [`ExtractedMetadata`] snapshot consumed by `metadata::verify` and Blocks `2..5`.
 *
 * # Panics & Invariants
 * Pure read-only single-pass scanner; never panics on truncated, empty, or malformed input.
 *
 * # Diagnostic & DAR Codes
 * Recorded geometry faults and empty tags feed `[E-META-0101 | Tryte5 244/0xF4 Rollback]`,
 * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`, and `[E-META-0103 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_EXT   ||
#[must_use]                                                                                                          // | || [B.1] MU_EXT    ||
pub fn extract_metadata_with_rules(                                                                                  // | || [B.1] FN_EXT    ||
    text: &str,                                                                                                      // | || [B.1] EXT_A1    ||
    kind: MetadataFileKind,                                                                                          // | || [B.1] EXT_A2    ||
    rules: &RuleSet,                                                                                                 // | || [B.1] EXT_A3    ||
) -> ExtractedMetadata {                                                                                             // | || [B.1] EXT_SIG   ||
    let mut meta = ExtractedMetadata::default();                                                                     // | || [B.1] EXT_INIT  ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.1] EXT_LNS   ||
    if lines.first().is_some_and(|l| l.starts_with("#!")) {                                                          // | || [B.1] EXT_SHB   ||
        meta.has_shebang_line1 = true;                                                                               // | || [B.1] EXT_SHBT  ||
    }                                                                                                                // | || [B.1] EXT_SHBE  ||
    if kind == MetadataFileKind::Json {                                                                              // | || [B.1] EXT_JS0   ||
        extract_json_metadata(&lines, rules, &mut meta);                                                             // | || [B.1] EXT_JS1   ||
        return meta;                                                                                                 // | || [B.1] EXT_JSR   ||
    }                                                                                                                // | || [B.1] EXT_JSE   ||
    let block2_idx = lines                                                                                           // | || [B.1] EXT_B20   ||
        .iter()                                                                                                      // | || [B.1] EXT_B21   ||
        .position(|l| is_block_banner_line(l, "BLOCK 2:"))                                                           // | || [B.1] EXT_B22   ||
        .unwrap_or(lines.len());                                                                                     // | || [B.1] EXT_B23   ||
    let block5_opt = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 5:"));                                 // | || [B.1] EXT_B5O   ||
    let block5_idx = block5_opt.unwrap_or(lines.len());                                                              // | || [B.1] EXT_B5I   ||
    meta.has_block5_banner = block5_opt.is_some();                                                                   // | || [B.1] EXT_HB5   ||
    let block1_lines = &lines[..block2_idx];                                                                         // | || [B.1] EXT_B1S   ||
    meta.has_block1_banner = block1_lines                                                                            // | || [B.1] EXT_HB10  ||
        .iter()                                                                                                      // | || [B.1] EXT_HB11  ||
        .any(|l| is_block_banner_line(l, "BLOCK 1:"));                                                               // | || [B.1] EXT_HB12  ||
    if kind == MetadataFileKind::Jsonc {                                                                             // | || [B.1] EXT_JC0   ||
        inspect_jsonc_block1_geometry(&lines, block1_lines, &mut meta);                                              // | || [B.1] EXT_JC1   ||
    } else if matches!(kind, MetadataFileKind::Yaml | MetadataFileKind::Modelfile) {                                 // | || [B.1] EXT_HO0   ||
        inspect_hash_open_block1_geometry(block1_lines, kind, rules, &mut meta);                                     // | || [B.1] EXT_HO1   ||
    } else if kind.supports_vault_140() {                                                                            // | || [B.1] EXT_V0    ||
        inspect_block1_vault_geometry(block1_lines, kind, rules, &mut meta);                                         // | || [B.1] EXT_V1    ||
    }                                                                                                                // | || [B.1] EXT_VE    ||
    let (subs, grps, h_errs) = audit_subsection_group_hierarchy('M', block1_lines, 1);                               // | || [B.1] EXT_HR    ||
    meta.subsections_found = subs;                                                                                   // | || [B.1] EXT_SUB   ||
    meta.groups_found = grps;                                                                                        // | || [B.1] EXT_GRP   ||
    meta.vault_geometry_errors.extend(h_errs);                                                                       // | || [B.1] EXT_HERR  ||
    let mut has_purpose = false;                                                                                     // | || [B.1] EXT_HP    ||
    let mut has_everyday = false;                                                                                    // | || [B.1] EXT_HE    ||
    let mut has_intermediate = false;                                                                                // | || [B.1] EXT_HI    ||
    let mut has_systems = false;                                                                                     // | || [B.1] EXT_HS    ||
    let mut active_multiline_tag: Option<String> = None;                                                             // | || [B.1] EXT_MLT   ||
    let mut adoc_raw_attrs: BTreeMap<String, String> = BTreeMap::new();                                              // | || [B.1] EXT_ADA   ||
    let mut saw_adoc_title = false;                                                                                  // | || [B.1] EXT_ADT   ||
    let mut idx = 0usize;                                                                                            // | || [B.1] EXT_IDX   ||
    while idx < block1_lines.len() {                                                                                 // | || [B.1] EXT_WH    ||
        let raw_line = block1_lines[idx];                                                                            // | || [B.1] EXT_RL    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] EXT_LN    ||
        let trimmed_raw = raw_line.trim();                                                                           // | || [B.1] EXT_TR    ||
        let inner = strip_metadata_line_decor(raw_line, rules.vault_cols);                                           // | || [B.1] EXT_IN    ||
        if raw_line.contains("SKELETON") || raw_line.contains("MINIMAL SKELETON") {                                  // | || [B.1] EXT_SK0   ||
            meta.has_skeleton_marker = true;                                                                         // | || [B.1] EXT_SK1   ||
        }                                                                                                            // | || [B.1] EXT_SKE   ||
        expand_module_range_tokens(&inner, &rules.meta_standard_modules, &mut meta.modules_found);                   // | || [B.1] EXT_MR    ||
        for m in &rules.meta_standard_modules {                                                                      // | || [B.1] EXT_ML0   ||
            if contains_module_token(&inner, m) && !meta.modules_found.contains(m) {                                 // | || [B.1] EXT_ML1   ||
                meta.modules_found.push(m.clone());                                                                  // | || [B.1] EXT_ML2   ||
            }                                                                                                        // | || [B.1] EXT_ML3   ||
        }                                                                                                            // | || [B.1] EXT_MLE   ||
        if contains_module_token(&inner, "M.0") { meta.has_m0_index = true; }                                        // | || [B.1] EXT_M0    ||
        if contains_module_token(&inner, "M.9") { meta.has_m9_contract = true; }                                     // | || [B.1] EXT_M9    ||
        if raw_line.contains("METADATA --> OPENING") || inner.contains("METADATA --> OPENING") {                     // | || [B.1] EXT_FL0   ||
            meta.has_flow_arrow = true;                                                                              // | || [B.1] EXT_FL1   ||
        }                                                                                                            // | || [B.1] EXT_FLE   ||
        if let Some(ext_m) = extract_exploratory_module(&inner)                                                      // | || [B.1] EXT_XM0   ||
            && !meta.exploratory_modules.contains(&ext_m)                                                            // | || [B.1] EXT_XM1   ||
        {                                                                                                            // | || [B.1] EXT_XM2   ||
            meta.exploratory_modules.push(ext_m);                                                                    // | || [B.1] EXT_XM3   ||
        }                                                                                                            // | || [B.1] EXT_XME   ||
        for z in &rules.meta_z_markers {                                                                             // | || [B.1] EXT_Z0    ||
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))                                    // | || [B.1] EXT_Z1    ||
                && !meta.z_markers_found.contains(z)                                                                 // | || [B.1] EXT_Z2    ||
            {                                                                                                        // | || [B.1] EXT_Z3    ||
                meta.z_markers_found.push(z.clone());                                                                // | || [B.1] EXT_Z4    ||
            }                                                                                                        // | || [B.1] EXT_Z5    ||
        }                                                                                                            // | || [B.1] EXT_ZE    ||
        if inner.contains("PURPOSE & ARCHITECTURAL ROLE")                                                            // | || [B.1] EXT_P0    ||
            || inner.contains("DUAL-AUDIENCE PURPOSE")                                                               // | || [B.1] EXT_P1    ||
            || inner.contains("TRI-AUDIENCE")                                                                        // | || [B.1] EXT_P2    ||
        {                                                                                                            // | || [B.1] EXT_PB    ||
            has_purpose = true;                                                                                      // | || [B.1] EXT_PT    ||
        }                                                                                                            // | || [B.1] EXT_PE    ||
        if inner.contains("For Everyday") || inner.contains("Everyday:") { has_everyday = true; }                    // | || [B.1] EXT_EV    ||
        if inner.contains("For Intermediate") || inner.contains("Intermediate:") {                                   // | || [B.1] EXT_IN0   ||
            has_intermediate = true;                                                                                 // | || [B.1] EXT_IN1   ||
        }                                                                                                            // | || [B.1] EXT_INE   ||
        if inner.contains("For Systems") || inner.contains("For Senior") || inner.contains("CPI-SI")                 // | || [B.1] EXT_SY0   ||
            || inner.contains("Architect") || inner.contains("Systems:")                                             // | || [B.1] EXT_SY1   ||
            || inner.contains("Systems :")                                                                           // | || [B.1] EXT_SY1B  ||
        {                                                                                                            // | || [B.1] EXT_SYB   ||
            has_systems = true;                                                                                      // | || [B.1] EXT_SYT   ||
        }                                                                                                            // | || [B.1] EXT_SYE   ||
        if kind == MetadataFileKind::Adoc {                                                                          // | || [B.1] EXT_AD0   ||
            if trimmed_raw.starts_with("= ") && !saw_adoc_title {                                                    // | || [B.1] EXT_AD1   ||
                saw_adoc_title = true;                                                                               // | || [B.1] EXT_AD2   ||
                if idx + 1 < block1_lines.len() {                                                                    // | || [B.1] EXT_AD3   ||
                    let next_t = block1_lines[idx + 1].trim();                                                       // | || [B.1] EXT_AD4   ||
                    if !next_t.is_empty() && !next_t.starts_with("//") && !next_t.starts_with(':') {                 // | || [B.1] EXT_AD5   ||
                        meta.tags.entry("author".to_string()).or_insert_with(|| next_t.to_string());                 // | || [B.1] EXT_AD6   ||
                    }                                                                                                // | || [B.1] EXT_AD7   ||
                }                                                                                                    // | || [B.1] EXT_AD8   ||
            } else if let Some(after_colon) = trimmed_raw.strip_prefix(':')                                          // | || [B.1] EXT_AC0   ||
                && let Some((attr_raw, val_first)) = after_colon.split_once(':')                                     // | || [B.1] EXT_AC1   ||
            {                                                                                                        // | || [B.1] EXT_AC2   ||
                let attr_name = attr_raw.trim().to_ascii_lowercase();                                                // | || [B.1] EXT_AC3   ||
                if !attr_name.is_empty()                                                                             // | || [B.1] EXT_AC4   ||
                    && attr_name.bytes().all(|b| {                                                                   // | || [B.1] EXT_AC5   ||
                        b.is_ascii_alphanumeric() || b == b'-' || b == b'_'                                          // | || [B.1] EXT_AC5B  ||
                    })                                                                                               // | || [B.1] EXT_AC5C  ||
                {                                                                                                    // | || [B.1] EXT_AC6   ||
                    let mut val_joined = val_first.trim().to_string();                                               // | || [B.1] EXT_AC7   ||
                    while val_joined.ends_with(" \\") && idx + 1 < block1_lines.len() {                              // | || [B.1] EXT_AC8   ||
                        val_joined.truncate(val_joined.len() - 2);                                                   // | || [B.1] EXT_AC9   ||
                        idx += 1;                                                                                    // | || [B.1] EXT_ACA   ||
                        let cont = block1_lines[idx].trim();                                                         // | || [B.1] EXT_ACB   ||
                        if !val_joined.is_empty() && !cont.is_empty() { val_joined.push(' '); }                      // | || [B.1] EXT_ACC   ||
                        val_joined.push_str(cont);                                                                   // | || [B.1] EXT_ACD   ||
                    }                                                                                                // | || [B.1] EXT_ACE   ||
                    let expanded = resolve_adoc_attr_refs(&val_joined, &adoc_raw_attrs);                             // | || [B.1] EXT_ACF   ||
                    adoc_raw_attrs.insert(attr_name.clone(), expanded.clone());                                      // | || [B.1] EXT_ACG   ||
                    record_doc_attr_tag(                                                                             // | || [B.1] EXT_ACH   ||
                        &attr_name, &expanded, &mut meta, &mut has_purpose,                                          // | || [B.1] EXT_ACI   ||
                        &mut has_everyday, &mut has_intermediate, &mut has_systems,                                  // | || [B.1] EXT_ACJ   ||
                    );                                                                                               // | || [B.1] EXT_ACK   ||
                    active_multiline_tag = None;                                                                     // | || [B.1] EXT_ACL   ||
                    idx += 1;                                                                                        // | || [B.1] EXT_ACM   ||
                    continue;                                                                                        // | || [B.1] EXT_ACN   ||
                }                                                                                                    // | || [B.1] EXT_ACO   ||
            }                                                                                                        // | || [B.1] EXT_ACE2  ||
        }                                                                                                            // | || [B.1] EXT_ADE   ||
        if let Some(after_at) = inner.strip_prefix('@') {                                                            // | || [B.1] EXT_AT0   ||
            let parsed_key = parse_at_tag_line(after_at, line_no, kind, &mut meta);                                  // | || [B.1] EXT_AT1   ||
            if matches!(                                                                                             // | || [B.1] EXT_AT2   ||
                kind, MetadataFileKind::Adoc | MetadataFileKind::Md | MetadataFileKind::Jsonc                        // | || [B.1] EXT_AT2B  ||
                    | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                           // | || [B.1] EXT_AT2D  ||
            ) {                                                                                                      // | || [B.1] EXT_AT2C  ||
                if meta.tags.contains_key("purpose_layman") {                                                        // | || [B.1] EXT_AT3   ||
                    has_purpose = true; has_everyday = true;                                                         // | || [B.1] EXT_AT3B  ||
                }                                                                                                    // | || [B.1] EXT_AT3C  ||
                if meta.tags.contains_key("purpose_intermediate") {                                                  // | || [B.1] EXT_AT4   ||
                    has_purpose = true; has_intermediate = true;                                                     // | || [B.1] EXT_AT5   ||
                }                                                                                                    // | || [B.1] EXT_AT6   ||
                if meta.tags.contains_key("purpose_expert") {                                                        // | || [B.1] EXT_AT7   ||
                    has_purpose = true; has_systems = true;                                                          // | || [B.1] EXT_AT7B  ||
                }                                                                                                    // | || [B.1] EXT_AT7C  ||
            }                                                                                                        // | || [B.1] EXT_AT8   ||
            active_multiline_tag = parsed_key.filter(|k| is_multiline_metadata_key(k));                              // | || [B.1] EXT_AT9   ||
        } else if is_multiline_break_line(&inner) {                                                                  // | || [B.1] EXT_BR0   ||
            active_multiline_tag = None;                                                                             // | || [B.1] EXT_BR1   ||
        } else if let Some(ref key) = active_multiline_tag                                                           // | || [B.1] EXT_CT0   ||
            && let Some(existing) = meta.tags.get_mut(key)                                                           // | || [B.1] EXT_CT1   ||
        {                                                                                                            // | || [B.1] EXT_CT2   ||
            if !existing.is_empty() { existing.push(' '); }                                                          // | || [B.1] EXT_CT3   ||
            existing.push_str(&inner);                                                                               // | || [B.1] EXT_CT4   ||
        }                                                                                                            // | || [B.1] EXT_CTE   ||
        idx += 1;                                                                                                    // | || [B.1] EXT_INC   ||
    }                                                                                                                // | || [B.1] EXT_WHE   ||
    finalize_extracted_common(                                                                                       // | || [B.1] EXT_FIN0  ||
        kind, rules, &lines, block1_lines, block5_idx, has_purpose, has_everyday,                                    // | || [B.1] EXT_FIN0B ||
        has_intermediate, has_systems, &mut meta);                                                                   // | || [B.1] EXT_FIN1  ||
    meta                                                                                                           // ==| || [B.1] EXT_RET   ||
}                                                                                                                    // | || [B.1] FN_EXTE   ||
/**
 * Finalizes common Block 1 and Block 5 metadata fields after line-by-line tag extraction.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] enabling `.tablet` fallback tag extraction.
 * - `rules`: Active [`RuleSet`] supplying standard tag names and vault column width.
 * - `lines`: All source lines in the file for Block 5 witness scanning.
 * - `block1_lines`: Slice of lines preceding Block 2 for `.tablet` fallback parsing.
 * - `block5_idx`: Zero-based line index where Block 5 begins (or `lines.len()` if absent).
 * - `has_purpose`: Whether an M.8 purpose heading was detected.
 * - `has_everyday`: Whether everyday-builder audience prose was detected.
 * - `has_intermediate`: Whether intermediate-developer audience prose was detected.
 * - `has_systems`: Whether senior/systems-architect audience prose was detected.
 * - `meta`: Mutable [`ExtractedMetadata`] finalized in place with contract and Block 5 fields.
 *
 * # Returns
 * `()` after updating skeleton flags, custom tags, audience flags, and Block 5 witness state.
 *
 * # Panics & Invariants
 * Slices `lines[block5_idx..]` safely because callers bound `block5_idx <= lines.len()`.
 *
 * # Diagnostic & DAR Codes
 * Populates contract `no_leak` and Block 5 witness lines evaluated under
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
 */                                                                                                                  // | || [B.1] DOC_FIN   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.1] ALW_FIN   ||
fn finalize_extracted_common(                                                                                        // | || [B.1] FN_FIN    ||
    kind: MetadataFileKind,                                                                                          // | || [B.1] FIN_A1    ||
    rules: &RuleSet,                                                                                                 // | || [B.1] FIN_A2    ||
    lines: &[&str],                                                                                                  // | || [B.1] FIN_A3    ||
    block1_lines: &[&str],                                                                                           // | || [B.1] FIN_A4    ||
    block5_idx: usize,                                                                                               // | || [B.1] FIN_A5    ||
    has_purpose: bool,                                                                                               // | || [B.1] FIN_A6    ||
    has_everyday: bool,                                                                                              // | || [B.1] FIN_A7    ||
    has_intermediate: bool,                                                                                          // | || [B.1] FIN_A8    ||
    has_systems: bool,                                                                                               // | || [B.1] FIN_A9    ||
    meta: &mut ExtractedMetadata,                                                                                    // | || [B.1] FIN_A10   ||
) {                                                                                                                  // | || [B.1] FIN_SIG   ||
    for tag_key in ["archetype", "maturity"] {                                                                       // | || [B.1] FIN_SK0   ||
        if let Some(val) = meta.tags.get(tag_key) {                                                                  // | || [B.1] FIN_SK1   ||
            let low = val.to_ascii_lowercase();                                                                      // | || [B.1] FIN_SK2   ||
            if low.contains("skeleton") || low.contains("minimal") || low.contains("wireframe") {                    // | || [B.1] FIN_SK3   ||
                meta.has_skeleton_marker = true;                                                                     // | || [B.1] FIN_SK4   ||
            }                                                                                                        // | || [B.1] FIN_SK5   ||
        }                                                                                                            // | || [B.1] FIN_SK6   ||
    }                                                                                                                // | || [B.1] FIN_SKE   ||
    if kind == MetadataFileKind::Tablet { extract_tablet_fallback_tags(block1_lines, meta); }                        // | || [B.1] FIN_TB    ||
    if let Some(contract_raw) = meta.tags.get("metadata_contract") {                                                 // | || [B.1] FIN_MC0   ||
        let trimmed = contract_raw.trim().to_string();                                                               // | || [B.1] FIN_MC1   ||
        meta.has_metadata_contract_no_leak = parse_contract_kv_tokens(&trimmed)                                      // | || [B.1] FIN_MC2   ||
            .is_some_and(|pairs| pairs.iter().any(|(k, v)| *k == "no_leak" && *v == "true"));                        // | || [B.1] FIN_MC3   ||
        meta.metadata_contract_line = Some(trimmed);                                                                 // | || [B.1] FIN_MC4   ||
    }                                                                                                                // | || [B.1] FIN_MCE   ||
    let std_tags = rules.all_standard_metadata_tags();                                                               // | || [B.1] FIN_ST    ||
    meta.custom_tags = meta.tags.keys()                                                                              // | || [B.1] FIN_CT0   ||
        .filter(|k| k.as_str() != "metadata_contract" && !std_tags.contains(&k.as_str()))                            // | || [B.1] FIN_CT1   ||
        .cloned().collect();                                                                                         // | || [B.1] FIN_CT2   ||
    meta.has_purpose_dual_audience = has_purpose && has_everyday && has_systems;                                     // | || [B.1] FIN_DU    ||
    meta.has_tri_audience = has_purpose && has_everyday && has_intermediate && has_systems;                          // | || [B.1] FIN_TR    ||
    for raw_line in &lines[block5_idx..] {                                                                           // | || [B.1] FIN_B50   ||
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);                                           // | || [B.1] FIN_B51   ||
        if clean.starts_with("@scripture_third_key") || clean.starts_with("@scripture-third-key")                    // | || [B.1] FIN_B52   ||
            || clean.contains("[SCRIPTURE:THIRD:KEY]") || clean.starts_with("scripture_third_key")                   // | || [B.1] FIN_B53   ||
            || clean.starts_with("scripture-third-key")                                                              // | || [B.1] FIN_B54   ||
        {                                                                                                            // | || [B.1] FIN_B55   ||
            meta.has_block5_third_key = true;                                                                        // | || [B.1] FIN_B56   ||
            if meta.block5_third_key_line.is_empty() { meta.block5_third_key_line = clean; }                         // | || [B.1] FIN_B57   ||
        } else if clean.starts_with("@scripture_web_echo") || clean.contains("[SCRIPTURE:WEB:ECHO]")                 // | || [B.1] FIN_B58   ||
            || clean.starts_with("scripture_web_echo")                                                               // | || [B.1] FIN_B59   ||
        {                                                                                                            // | || [B.1] FIN_B5A   ||
            meta.has_block5_web_echo = true;                                                                         // | || [B.1] FIN_B5B   ||
            if meta.block5_echo_line.is_empty() { meta.block5_echo_line = clean; }                                   // | || [B.1] FIN_B5C   ||
        }                                                                                                            // | || [B.1] FIN_B5D   ||
    }                                                                                                                // | || [B.1] FIN_B5E   ||
}                                                                                                                    // | || [B.1] FN_FINE   ||
/**
 * Checks whether a cleaned Block 1 line references a specific `M.N` module identifier.
 *
 * # Arguments
 * - `line`: Decor-stripped Block 1 line text.
 * - `module_id`: Canonical module marker such as `"M.0"` or `"M.9"`.
 *
 * # Returns
 * `true` when `line` contains `{module_id}:`, `[{module_id}]`, or `{module_id} `.
 *
 * # Panics & Invariants
 * Pure string predicate; never panics.
 *
 * # Diagnostic & DAR Codes
 * Feeds Block 1 module gap checks mapped to `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.1] DOC_CMT   ||
fn contains_module_token(line: &str, module_id: &str) -> bool {                                                      // | || [B.1] FN_CMT    ||
    line.contains(&format!("{module_id}:")) || line.contains(&format!("[{module_id}]"))                              // | || [B.1] CMT_1     ||
        || line.contains(&format!("{module_id} "))                                                                   // | || [B.1] CMT_2     ||
}                                                                                                                    // | || [B.1] FN_CMTE   ||
/**
 * Extracts an exploratory Block 1 module label (`M.X` or `M.10+`) if present on a line.
 *
 * # Arguments
 * - `line`: Decor-stripped Block 1 line text to scan.
 *
 * # Returns
 * `Some("M.X")` or `Some("M.<n>")` (`n >= 10`) on the first word-bounded match, else `None`.
 *
 * # Panics & Invariants
 * Uses pure ASCII byte indexing bounded by `bytes.len()`; never panics on UTF-8 input.
 *
 * # Diagnostic & DAR Codes
 * Exploratory modules record cleanly without triggering
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` faults.
 */                                                                                                                  // | || [B.1] DOC_EXM   ||
fn extract_exploratory_module(line: &str) -> Option<String> {                                                        // | || [B.1] FN_EXM    ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] EXM_B     ||
    let mut i = 0usize;                                                                                              // | || [B.1] EXM_I     ||
    while i + 2 < bytes.len() {                                                                                      // | || [B.1] EXM_WH    ||
        if bytes[i] == b'M' && bytes[i + 1] == b'.' {                                                                // | || [B.1] EXM_M     ||
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');                 // | || [B.1] EXM_PV    ||
            let mut j = i + 2;                                                                                       // | || [B.1] EXM_J     ||
            if bytes[j] == b'X'                                                                                      // | || [B.1] EXM_X0    ||
                && (j + 1 >= bytes.len() || matches!(bytes[j + 1], b':' | b']' | b' '))                              // | || [B.1] EXM_X1    ||
            {                                                                                                        // | || [B.1] EXM_X2    ||
                if prev_ok { return Some("M.X".to_string()); }                                                       // | || [B.1] EXM_X3    ||
            } else {                                                                                                 // | || [B.1] EXM_D0    ||
                while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }                                       // | || [B.1] EXM_D1    ||
                if prev_ok && j > i + 2 && j < bytes.len() && matches!(bytes[j], b':' | b']' | b' ')                 // | || [B.1] EXM_D2    ||
                    && let Ok(n) = line[i + 2..j].parse::<usize>() && n >= 10                                        // | || [B.1] EXM_D3    ||
                {                                                                                                    // | || [B.1] EXM_D4    ||
                    return Some(format!("M.{n}"));                                                                   // | || [B.1] EXM_D5    ||
                }                                                                                                    // | || [B.1] EXM_D6    ||
            }                                                                                                        // | || [B.1] EXM_DE    ||
        }                                                                                                            // | || [B.1] EXM_ME    ||
        i += 1;                                                                                                      // | || [B.1] EXM_INC   ||
    }                                                                                                                // | || [B.1] EXM_WHE   ||
    None                                                                                                             // | || [B.1] EXM_NONE  ||
}                                                                                                                    // | || [B.1] FN_EXME   ||
/**
 * Reports whether a Block 1 `@key` accepts wrapped continuation lines in subsequent rows.
 *
 * # Arguments
 * - `key`: Normalized lowercase metadata tag key without leading `@`.
 *
 * # Returns
 * `false` for strictly single-line identity/seal/contract keys; `true` for prose/list keys.
 *
 * # Panics & Invariants
 * Pure table match with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents prose continuations from corrupting single-line seal or contract values checked
 * under `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.1] DOC_MLK   ||
fn is_multiline_metadata_key(key: &str) -> bool {                                                                    // | || [B.1] FN_MLK    ||
    !matches!(                                                                                                       // | || [B.1] MLK_MT    ||
        key,                                                                                                         // | || [B.1] MLK_0     ||
        "id" | "group" | "file" | "project" | "layer" | "archetype" | "ontology" | "version"                         // | || [B.1] MLK_1     ||
            | "coordinate" | "interface_rev" | "created" | "updated" | "repository" | "date"                         // | || [B.1] MLK_2     ||
            | "scripture_kjv" | "scripture_web" | "scripture_seal" | "wx_safe" | "stratum"                           // | || [B.1] MLK_3     ||
            | "schema_kind" | "generator" | "format" | "width_ladder" | "envelope"                                   // | || [B.1] MLK_4     ||
            | "metadata_contract"                                                                                    // | || [B.1] MLK_5     ||
    )                                                                                                                // | || [B.1] MLK_MTE   ||
}                                                                                                                    // | || [B.1] FN_MLKE   ||
/**
 * Reports whether a stripped Block 1 interior line terminates an active multi-line tag value.
 *
 * # Arguments
 * - `inner`: Decor-stripped interior text of the current Block 1 row.
 *
 * # Returns
 * `true` on blank rows, border rules, quotes, audience headings, or new room/module headers.
 *
 * # Panics & Invariants
 * Pure prefix predicate; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * Stops tag bleed across M.1..M.9 chambers before `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`
 * validation runs.
 */                                                                                                                  // | || [B.1] DOC_MLB   ||
fn is_multiline_break_line(inner: &str) -> bool {                                                                    // | || [B.1] FN_MLB    ||
    inner.is_empty() || inner.starts_with('+')                                                                       // | || [B.1] MLB_1     ||
        || inner.starts_with("- -") || inner.starts_with("---")                                                      // | || [B.1] MLB_1B    ||
        || inner.starts_with("===") || inner.starts_with('"') || inner.starts_with("Coordinates:")                   // | || [B.1] MLB_2     ||
        || inner.starts_with("PURPOSE") || inner.starts_with("For Everyday")                                         // | || [B.1] MLB_3     ||
        || inner.starts_with("For Intermediate") || inner.starts_with("For Senior")                                  // | || [B.1] MLB_4     ||
        || inner.starts_with("For Systems") || inner.starts_with("For Verifiers")                                    // | || [B.1] MLB_5     ||
        || inner.starts_with("ROOM ") || inner.starts_with("BLOCK ") || inner.starts_with("FILE:")                   // | || [B.1] MLB_6     ||
        || inner.starts_with("M.")                                                                                   // | || [B.1] MLB_7     ||
}                                                                                                                    // | || [B.1] FN_MLBE   ||
/**
 * Expands compact `M.a..M.b` module range tokens into individual standard module IDs.
 *
 * # Arguments
 * - `line`: Decor-stripped Block 1 line text to scan for `M.<d>..M.<d>` ranges.
 * - `std_mods`: Canonical list of standard module IDs permitted by [`RuleSet`].
 * - `out`: Mutable deduplicated vector receiving each expanded standard module token.
 *
 * # Returns
 * `()` after appending all matching standard module IDs in ascending range order.
 *
 * # Panics & Invariants
 * ASCII byte-index checks guarantee all offsets stay in bounds and `end >= start`.
 *
 * # Diagnostic & DAR Codes
 * Ensures range-grouped open-border headers satisfy Block 1 module checks without false
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` missing-module gaps.
 */                                                                                                                  // | || [B.1] DOC_EMR   ||
fn expand_module_range_tokens(line: &str, std_mods: &[String], out: &mut Vec<String>) {                              // | || [B.1] FN_EMR    ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] EMR_B     ||
    let mut i = 0usize;                                                                                              // | || [B.1] EMR_I     ||
    while i + 5 < bytes.len() {                                                                                      // | || [B.1] EMR_WH    ||
        if bytes[i] == b'M' && bytes[i + 1] == b'.' && bytes[i + 2].is_ascii_digit() {                               // | || [B.1] EMR_M     ||
            let start = (bytes[i + 2] - b'0') as usize;                                                              // | || [B.1] EMR_ST    ||
            if bytes[i + 3] == b'.' && bytes[i + 4] == b'.' && i + 7 < bytes.len()                                   // | || [B.1] EMR_R0    ||
                && bytes[i + 5] == b'M' && bytes[i + 6] == b'.' && bytes[i + 7].is_ascii_digit()                     // | || [B.1] EMR_R1    ||
            {                                                                                                        // | || [B.1] EMR_RB    ||
                let end = (bytes[i + 7] - b'0') as usize;                                                            // | || [B.1] EMR_EN    ||
                if end >= start {                                                                                    // | || [B.1] EMR_GE    ||
                    for n in start..=end {                                                                           // | || [B.1] EMR_LP    ||
                        let tok = format!("M.{n}");                                                                  // | || [B.1] EMR_TK    ||
                        if std_mods.contains(&tok) && !out.contains(&tok) { out.push(tok); }                         // | || [B.1] EMR_PS    ||
                    }                                                                                                // | || [B.1] EMR_LPE   ||
                }                                                                                                    // | || [B.1] EMR_GEE   ||
            }                                                                                                        // | || [B.1] EMR_RE    ||
        }                                                                                                            // | || [B.1] EMR_ME    ||
        i += 1;                                                                                                      // | || [B.1] EMR_INC   ||
    }                                                                                                                // | || [B.1] EMR_WHE   ||
}                                                                                                                    // | || [B.1] FN_EMRE   ||
/**
 * Normalizes a raw Block 1 tag or document attribute key into its canonical snake-case form.
 *
 * # Arguments
 * - `raw_key`: Raw lowercase tag key before prefix stripping or hyphen normalization.
 * - `kind`: Classified [`MetadataFileKind`] controlling `doc_` prefix mapping on doc grains.
 *
 * # Returns
 * Canonical normalized tag key (mapping `meta_contract` -> `metadata_contract` and
 * `scripture_principle` -> `principle` on `.adoc`, `.md`, and `.jsonc` files).
 *
 * # Panics & Invariants
 * Pure string transformation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns open-border `@doc-*` keys with closed-vault `@*` keys for uniform
 * `[E-META-0103 | Tryte5 244/0xF4 Rollback]` and `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`
 * checks.
 */                                                                                                                  // | || [B.1] DOC_NDK   ||
fn normalize_doc_meta_key(raw_key: &str, kind: MetadataFileKind) -> String {                                         // | || [B.1] FN_NDK    ||
    let norm = raw_key.trim_end_matches(':').replace('-', "_");                                                      // | || [B.1] NDK_0     ||
    if matches!(                                                                                                     // | || [B.1] NDK_1     ||
        kind, MetadataFileKind::Adoc | MetadataFileKind::Md | MetadataFileKind::Jsonc                                // | || [B.1] NDK_1B    ||
            | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                                   // | || [B.1] NDK_1C    ||
    ) {                                                                                                              // | || [B.1] NDK_1D    ||
        let mapped = norm.strip_prefix("doc_").unwrap_or(&norm);                                                     // | || [B.1] NDK_2     ||
        match mapped {                                                                                               // | || [B.1] NDK_3     ||
            "meta_contract" => "metadata_contract".to_string(),                                                      // | || [B.1] NDK_4     ||
            "scripture_principle" => "principle".to_string(),                                                        // | || [B.1] NDK_5     ||
            other => other.to_string(),                                                                              // | || [B.1] NDK_6     ||
        }                                                                                                            // | || [B.1] NDK_7     ||
    } else {                                                                                                         // | || [B.1] NDK_8     ||
        norm                                                                                                         // | || [B.1] NDK_9     ||
    }                                                                                                                // | || [B.1] NDK_E     ||
}                                                                                                                    // | || [B.1] FN_NDKE   ||
/**
 * Resolves single-pass `{attr}` AsciiDoc attribute interpolations inside a header value.
 *
 * # Arguments
 * - `val`: Raw AsciiDoc attribute value possibly containing `{name}` references.
 * - `attrs`: Map of previously parsed lowercase AsciiDoc attributes in Block 1.
 *
 * # Returns
 * Expanded string with known `{name}` references replaced and unknown references kept verbatim.
 *
 * # Panics & Invariants
 * Single forward slice pass with no recursion; never panics on unclosed `{` delimiters.
 *
 * # Diagnostic & DAR Codes
 * Prevents unresolved attribute tokens from tripping
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`
 * date or seal checks in `.adoc` documents.
 */                                                                                                                  // | || [B.1] DOC_RAR   ||
fn resolve_adoc_attr_refs(val: &str, attrs: &BTreeMap<String, String>) -> String {                                   // | || [B.1] FN_RAR    ||
    let mut out = String::with_capacity(val.len());                                                                  // | || [B.1] RAR_0     ||
    let mut rest = val;                                                                                              // | || [B.1] RAR_1     ||
    while let Some(open) = rest.find('{') {                                                                          // | || [B.1] RAR_2     ||
        out.push_str(&rest[..open]);                                                                                 // | || [B.1] RAR_3     ||
        let after = &rest[open + 1..];                                                                               // | || [B.1] RAR_4     ||
        if let Some(close) = after.find('}') {                                                                       // | || [B.1] RAR_5     ||
            let name = after[..close].trim().to_ascii_lowercase();                                                   // | || [B.1] RAR_6     ||
            if let Some(rep) = attrs.get(&name) { out.push_str(rep); }                                               // | || [B.1] RAR_7     ||
            else { out.push('{'); out.push_str(&after[..close]); out.push('}'); }                                    // | || [B.1] RAR_8     ||
            rest = &after[close + 1..];                                                                              // | || [B.1] RAR_9     ||
        } else {                                                                                                     // | || [B.1] RAR_A     ||
            out.push_str(&rest[open..]);                                                                             // | || [B.1] RAR_B     ||
            return out;                                                                                              // | || [B.1] RAR_C     ||
        }                                                                                                            // | || [B.1] RAR_D     ||
    }                                                                                                                // | || [B.1] RAR_E     ||
    out.push_str(rest);                                                                                              // | || [B.1] RAR_F     ||
    out                                                                                                              // | || [B.1] RAR_G     ||
}                                                                                                                    // | || [B.1] FN_RARE   ||
/**
 * Records one normalized AsciiDoc `:attr: value` entry into [`ExtractedMetadata`].
 *
 * # Arguments
 * - `attr_name`: Raw lowercase AsciiDoc attribute name.
 * - `val`: Expanded attribute value string.
 * - `meta`: Mutable [`ExtractedMetadata`] receiving normalized tags and optional `group`.
 * - `has_purpose`: Updated to `true` when any tri-audience purpose attribute is populated.
 * - `has_everyday`: Updated to `true` when `purpose_layman` is populated.
 * - `has_intermediate`: Updated to `true` when `purpose_intermediate` is populated.
 * - `has_systems`: Updated to `true` when `purpose_expert` is populated.
 *
 * # Returns
 * `()` after recording non-empty attribute values without overwriting earlier entries.
 *
 * # Panics & Invariants
 * Pure in-memory map insertion; never panics.
 *
 * # Diagnostic & DAR Codes
 * Supplies tri-audience and group fields checked under
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.1] DOC_RDT   ||
fn record_doc_attr_tag(                                                                                              // | || [B.1] FN_RDT    ||
    attr_name: &str, val: &str, meta: &mut ExtractedMetadata, has_purpose: &mut bool,                                // | || [B.1] RDT_A1    ||
    has_everyday: &mut bool, has_intermediate: &mut bool, has_systems: &mut bool,                                    // | || [B.1] RDT_A2    ||
) {                                                                                                                  // | || [B.1] RDT_SIG   ||
    let key = normalize_doc_meta_key(attr_name, MetadataFileKind::Adoc);                                             // | || [B.1] RDT_K     ||
    if key == "purpose_layman" && !val.is_empty() { *has_purpose = true; *has_everyday = true; }                     // | || [B.1] RDT_1     ||
    else if key == "purpose_intermediate" && !val.is_empty() {                                                       // | || [B.1] RDT_2     ||
        *has_purpose = true; *has_intermediate = true;                                                               // | || [B.1] RDT_2B    ||
    }                                                                                                                // | || [B.1] RDT_2C    ||
    else if key == "purpose_expert" && !val.is_empty() { *has_purpose = true; *has_systems = true; }                 // | || [B.1] RDT_3     ||
    if key == "group" && !val.is_empty() { meta.group = Some(val.to_string()); }                                     // | || [B.1] RDT_4     ||
    if !val.is_empty() { meta.tags.entry(key).or_insert_with(|| val.to_string()); }                                  // | || [B.1] RDT_5     ||
}                                                                                                                    // | || [B.1] FN_RDTE   ||
/**
 * Parses one `@key value` or `@metadata_contract+` continuation line inside Block 1.
 *
 * # Arguments
 * - `after_at`: Substring immediately following the leading `@` sigil.
 * - `line_no`: One-based source line number for empty-tag and legacy `@date` diagnostics.
 * - `kind`: Classified [`MetadataFileKind`] controlling doc-key normalization.
 * - `meta`: Mutable [`ExtractedMetadata`] receiving parsed tags, group, or `empty_tags`.
 *
 * # Returns
 * `Some(key)` when a new non-empty tag was inserted (eligible for multi-line continuation),
 * or `None` for `@metadata_contract+`, empty keys, or empty tag values.
 *
 * # Panics & Invariants
 * Handles `:`, `=`, `:=`, and `=>` separators and outer quotes safely; never panics.
 *
 * # Diagnostic & DAR Codes
 * Empty tag declarations push onto `meta.empty_tags` and emit
 * `[E-META-0103 | Tryte5 244/0xF4 Rollback]` (`DIAG_META_EMPTY_TAG`) during verification.
 */                                                                                                                  // | || [B.1] DOC_PAT   ||
fn parse_at_tag_line(                                                                                                // | || [B.1] FN_PAT    ||
    after_at: &str, line_no: usize, kind: MetadataFileKind, meta: &mut ExtractedMetadata,                            // | || [B.1] PAT_A1    ||
) -> Option<String> {                                                                                                // | || [B.1] PAT_SIG   ||
    if let Some(cont) = after_at.strip_prefix("metadata_contract+") {                                                // | || [B.1] PAT_C0    ||
        let rest = cont.trim().trim_end_matches('|').trim();                                                         // | || [B.1] PAT_C1    ||
        if !rest.is_empty() {                                                                                        // | || [B.1] PAT_C2    ||
            let entry = meta.tags.entry("metadata_contract".to_string()).or_default();                               // | || [B.1] PAT_C3    ||
            if !entry.is_empty() { entry.push_str(" | "); }                                                          // | || [B.1] PAT_C4    ||
            entry.push_str(rest);                                                                                    // | || [B.1] PAT_C5    ||
        }                                                                                                            // | || [B.1] PAT_C6    ||
        return None;                                                                                                 // | || [B.1] PAT_C7    ||
    }                                                                                                                // | || [B.1] PAT_CE    ||
    let mut split_at = after_at.len();                                                                               // | || [B.1] PAT_SP    ||
    for (idx, b) in after_at.bytes().enumerate() {                                                                   // | || [B.1] PAT_LP    ||
        if !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-') { split_at = idx; break; }                         // | || [B.1] PAT_BR    ||
    }                                                                                                                // | || [B.1] PAT_LPE   ||
    let raw_key = after_at[..split_at].to_ascii_lowercase();                                                         // | || [B.1] PAT_RK    ||
    let key = normalize_doc_meta_key(&raw_key, kind);                                                                // | || [B.1] PAT_K     ||
    if key.is_empty() { return None; }                                                                               // | || [B.1] PAT_KE    ||
    let mut val = after_at[split_at..].trim();                                                                       // | || [B.1] PAT_V0    ||
    for op in [":=", "=>", ":", "="] {                                                                               // | || [B.1] PAT_OP    ||
        if let Some(rest) = val.strip_prefix(op) { val = rest.trim(); break; }                                       // | || [B.1] PAT_OP1   ||
    }                                                                                                                // | || [B.1] PAT_OPE   ||
    if val.len() >= 2 && val.starts_with('"') && val.ends_with('"') {                                                // | || [B.1] PAT_QT    ||
        val = val[1..val.len() - 1].trim();                                                                          // | || [B.1] PAT_QTB   ||
    }                                                                                                                // | || [B.1] PAT_QTC   ||
    if key == "date" { meta.bare_date_line = Some(line_no); }                                                        // | || [B.1] PAT_DT    ||
    if val.is_empty() {                                                                                              // | || [B.1] PAT_EM0   ||
        if key != "invariants" { meta.empty_tags.push((line_no, key)); }                                             // | || [B.1] PAT_EM1   ||
        return None;                                                                                                 // | || [B.1] PAT_EM2   ||
    }                                                                                                                // | || [B.1] PAT_EME   ||
    if key == "metadata_contract" { val = val.trim_end_matches('|').trim(); }                                        // | || [B.1] PAT_MC    ||
    if key == "group" { meta.group = Some(val.to_string()); }                                                        // | || [B.1] PAT_GR    ||
    meta.tags.entry(key.clone()).or_insert_with(|| val.to_string());                                                 // | || [B.1] PAT_INS   ||
    Some(key)                                                                                                        // | || [B.1] PAT_RET   ||
}                                                                                                                    // | || [B.1] FN_PATE   ||
/**
 * Extracts fallback `key: value` metadata rows from legacy 100-column `.tablet` Block 1 cards.
 *
 * # Arguments
 * - `block1_lines`: Slice of lines belonging to Block 1.
 * - `meta`: Mutable [`ExtractedMetadata`] populated via `or_insert_with` (non-clobbering).
 *
 * # Returns
 * `()` after recording any non-empty `key: value` pairs found inside `| | ` 100-col rows.
 *
 * # Panics & Invariants
 * Guards `line.len() == 100` before slicing `line[4..74]`; never panics on short ASCII rows.
 *
 * # Diagnostic & DAR Codes
 * Prevents legacy `.tablet` cards from missing standard keys under
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.1] DOC_TAB   ||
fn extract_tablet_fallback_tags(block1_lines: &[&str], meta: &mut ExtractedMetadata) {                               // | || [B.1] FN_TAB    ||
    for line in block1_lines {                                                                                       // | || [B.1] TAB_0     ||
        if line.len() != 100 || !line.starts_with("| | ") { continue; }                                              // | || [B.1] TAB_1     ||
        let inner = line[4..74].trim();                                                                              // | || [B.1] TAB_2     ||
        if let Some((k, v)) = inner.split_once(':') {                                                                // | || [B.1] TAB_3     ||
            let key = k.trim().to_ascii_lowercase();                                                                 // | || [B.1] TAB_4     ||
            let val = v.trim();                                                                                      // | || [B.1] TAB_5     ||
            if !key.is_empty() && !val.is_empty() {                                                                  // | || [B.1] TAB_6     ||
                meta.tags.entry(key).or_insert_with(|| val.to_string());                                             // | || [B.1] TAB_6B    ||
            }                                                                                                        // | || [B.1] TAB_6C    ||
        }                                                                                                            // | || [B.1] TAB_7     ||
    }                                                                                                                // | || [B.1] TAB_E     ||
}                                                                                                                    // | || [B.1] FN_TABE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure JSON & Inside-Root JSONC Scanners | Z=0 NEW_GRAINS ]-----------------------------------+ || [B.2] NEW_GRN   ||
// || | DOC: WHAT - Extracts `"block_1_metadata"` pure RFC-8259 JSON objects & validates inside-root `//` JSONC beams.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Pure JSON forbids comments (`//`, `/*`, `#`), while JSONC forbids pre-root & `/*` block comments.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-dep line scanner extracting quoted `"key": "val"` pairs & verifying inside-root JSONC geometry.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure JSON Object & Inside-Root JSONC Geometry Scanners ([STD]) ]----------------------------------- | || [B.2.1] JSON    ||
// || | - - [ Group B.2.1.a: `extract_json_metadata` & `inspect_jsonc_block1_geometry` ] - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Extracts one `"key": value` property pair from a trimmed pure-JSON line.
 *
 * # Arguments
 * - `line`: Raw source line from a `.json` file.
 *
 * # Returns
 * `Some((lowercase_key, unquoted_value))` when the line starts with a quoted key and `:`,
 * or `None` for structural braces, arrays, or non-property lines.
 *
 * # Panics & Invariants
 * Zero-dep string slicing using `?` early exits; never panics on malformed JSON syntax.
 *
 * # Diagnostic & DAR Codes
 * Feeds pure JSON key presence and empty-value checks mapped to
 * `[E-META-0103 | Tryte5 244/0xF4 Rollback]` and `[I-META-0106 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.2] DOC_JKV   ||
fn parse_json_kv_line(line: &str) -> Option<(String, String)> {                                                      // | || [B.2] FN_JKV    ||
    let t = line.trim();                                                                                             // | || [B.2] JKV_T     ||
    let rest = t.strip_prefix('"')?;                                                                                 // | || [B.2] JKV_Q1    ||
    let (key, after_k) = rest.split_once('"')?;                                                                      // | || [B.2] JKV_SP    ||
    let after_c = after_k.trim_start().strip_prefix(':')?.trim();                                                    // | || [B.2] JKV_CL    ||
    let clean = after_c.trim_end_matches(',').trim();                                                                // | || [B.2] JKV_CM    ||
    let val = if clean.len() >= 2 && clean.starts_with('"') && clean.ends_with('"') {                                // | || [B.2] JKV_V0    ||
        clean[1..clean.len() - 1].to_string()                                                                        // | || [B.2] JKV_V1    ||
    } else {                                                                                                         // | || [B.2] JKV_V2    ||
        clean.to_string()                                                                                            // | || [B.2] JKV_V3    ||
    };                                                                                                               // | || [B.2] JKV_VE    ||
    Some((key.to_ascii_lowercase(), val))                                                                            // | || [B.2] JKV_RET   ||
}                                                                                                                    // | || [B.2] FN_JKVE   ||
/**
 * Extracts Block 1 and Block 5 metadata from a pure commentless RFC-8259 `.json` file.
 *
 * # Arguments
 * - `lines`: All source lines of the JSON file.
 * - `rules`: Active [`RuleSet`] (reserved for parity with the multi-grain entry signature).
 * - `meta`: Mutable [`ExtractedMetadata`] populated with `block_1_metadata`, contract keys,
 *   audience flags, comment violations, and Block 5 third-key witness fields.
 *
 * # Returns
 * `()` after scanning all lines and recording any forbidden comment syntax faults.
 *
 * # Panics & Invariants
 * Marks `meta.is_structured_json = true` and uses zero external JSON crates; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Comment lines (`//`, `#`, or C-style block comments) record
 *   `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`).
 * - Empty required JSON string keys record `[E-META-0103 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_EJM   ||
fn extract_json_metadata(lines: &[&str], rules: &RuleSet, meta: &mut ExtractedMetadata) {                            // | || [B.2] FN_EJM    ||
    meta.is_structured_json = true;                                                                                  // | || [B.2] EJM_FL    ||
    let mut b1_start: Option<usize> = None;                                                                          // | || [B.2] EJM_B1    ||
    let mut b2_start: Option<usize> = None;                                                                          // | || [B.2] EJM_B2    ||
    let mut b5_start: Option<usize> = None;                                                                          // | || [B.2] EJM_B5    ||
    for (i, raw) in lines.iter().enumerate() {                                                                       // | || [B.2] EJM_LP    ||
        let t = raw.trim();                                                                                          // | || [B.2] EJM_T     ||
        if t.starts_with("//") || t.starts_with("/*") || t.starts_with('#') {                                        // | || [B.2] EJM_CM    ||
            meta.vault_geometry_errors.push((                                                                        // | || [B.2] EJM_CE0   ||
                i + 1,                                                                                               // | || [B.2] EJM_CE1   ||
                concat!(                                                                                             // | || [B.2] EJM_CE2   ||
                    "Pure RFC-8259 JSON forbids comment lines ('//', '/*', '#'); ",                                  // | || [B.2] EJM_CE2B  ||
                    "use .jsonc instead",                                                                            // | || [B.2] EJM_CE2C  ||
                ).into(),                                                                                            // | || [B.2] EJM_CE2D  ||
            ));                                                                                                      // | || [B.2] EJM_CE3   ||
        }                                                                                                            // | || [B.2] EJM_CME   ||
        if b1_start.is_none() && t.starts_with("\"block_1_metadata\":") { b1_start = Some(i); }                      // | || [B.2] EJM_F1    ||
        if b2_start.is_none() && t.starts_with("\"block_2_opening\":") { b2_start = Some(i); }                       // | || [B.2] EJM_F2    ||
        if b5_start.is_none() && t.starts_with("\"block_5_closing\":") { b5_start = Some(i); }                       // | || [B.2] EJM_F5    ||
    }                                                                                                                // | || [B.2] EJM_LPE   ||
    meta.has_block1_banner = b1_start.is_some();                                                                     // | || [B.2] EJM_HB1   ||
    meta.has_block5_banner = b5_start.is_some();                                                                     // | || [B.2] EJM_HB5   ||
    let start = b1_start.unwrap_or(0);                                                                               // | || [B.2] EJM_ST    ||
    let end = b2_start.unwrap_or(lines.len());                                                                       // | || [B.2] EJM_EN    ||
    let mut has_doc = false;                                                                                         // | || [B.2] EJM_HD    ||
    let mut has_ev = false;                                                                                          // | || [B.2] EJM_HE    ||
    let mut has_in = false;                                                                                          // | || [B.2] EJM_HI    ||
    let mut has_sy = false;                                                                                          // | || [B.2] EJM_HS    ||
    let mut in_meta_contract = false;                                                                                // | || [B.2] EJM_IMC   ||
    let mut mc_parts: Vec<String> = Vec::new();                                                                      // | || [B.2] EJM_MCP   ||
    for (rel, raw) in lines[start..end].iter().enumerate() {                                                         // | || [B.2] EJM_S1    ||
        let line_no = start + rel + 1;                                                                               // | || [B.2] EJM_LN    ||
        let t = raw.trim();                                                                                          // | || [B.2] EJM_TR    ||
        if in_meta_contract {                                                                                        // | || [B.2] EJM_MC0   ||
            if t.starts_with('}') { in_meta_contract = false; continue; }                                            // | || [B.2] EJM_MC1   ||
            if let Some((k, v)) = parse_json_kv_line(t) {                                                            // | || [B.2] EJM_MC2   ||
                mc_parts.push(format!("{k}={v}"));                                                                   // | || [B.2] EJM_MC3   ||
                if k == "no_leak" && v == "true" { meta.has_metadata_contract_no_leak = true; }                      // | || [B.2] EJM_MC4   ||
            }                                                                                                        // | || [B.2] EJM_MC5   ||
            continue;                                                                                                // | || [B.2] EJM_MC6   ||
        }                                                                                                            // | || [B.2] EJM_MCE   ||
        if let Some((k, v)) = parse_json_kv_line(t) {                                                                // | || [B.2] EJM_KV    ||
            match k.as_str() {                                                                                       // | || [B.2] EJM_MT    ||
                "_doc" => has_doc = true,                                                                            // | || [B.2] EJM_K1    ||
                "m0_index" | "m0_json_grain_contract" => meta.has_m0_index = true,                                   // | || [B.2] EJM_K2    ||
                "metadata_contract" => { meta.has_m9_contract = true; in_meta_contract = true; }                     // | || [B.2] EJM_K3    ||
                "everyday_builders" => { has_doc = true; has_ev = true; }                                            // | || [B.2] EJM_K4    ||
                "intermediate_developers" => { has_doc = true; has_in = true; }                                      // | || [B.2] EJM_K5    ||
                "senior_engineers_and_agents" => { has_doc = true; has_sy = true; }                                  // | || [B.2] EJM_K6    ||
                "invariants" | "seams" => {                                                                          // | || [B.2] EJM_K7    ||
                    meta.tags.entry(k).or_insert_with(|| "present".to_string());                                     // | || [B.2] EJM_K7B   ||
                }                                                                                                    // | || [B.2] EJM_K7C   ||
                "project" | "file" | "id" | "group" | "layer" | "archetype"                                          // | || [B.2] EJM_K8    ||
                | "version" | "coordinate" | "interface_rev" | "created"                                             // | || [B.2] EJM_K9    ||
                | "updated" | "author" | "repository" | "system" | "role"                                            // | || [B.2] EJM_K9B   ||
                | "maturity" | "chassis" | "scale" | "wx_safe" | "scripture_kjv" | "scripture_web"                   // | || [B.2] EJM_KA    ||
                | "principle" | "scripture_seal" => {                                                                // | || [B.2] EJM_KB    ||
                    if v.is_empty() { meta.empty_tags.push((line_no, k)); }                                          // | || [B.2] EJM_KC    ||
                    else {                                                                                           // | || [B.2] EJM_KD    ||
                        if k == "group" { meta.group = Some(v.clone()); }                                            // | || [B.2] EJM_KE    ||
                        meta.tags.entry(k).or_insert(v);                                                             // | || [B.2] EJM_KF    ||
                    }                                                                                                // | || [B.2] EJM_KG    ||
                }                                                                                                    // | || [B.2] EJM_KH    ||
                _ => {}                                                                                              // | || [B.2] EJM_KO    ||
            }                                                                                                        // | || [B.2] EJM_MTE   ||
        }                                                                                                            // | || [B.2] EJM_KVE   ||
    }                                                                                                                // | || [B.2] EJM_S1E   ||
    if !mc_parts.is_empty() {                                                                                        // | || [B.2] EJM_MP0   ||
        let joined = mc_parts.join(" | ");                                                                           // | || [B.2] EJM_MP1   ||
        meta.tags.insert("metadata_contract".to_string(), joined.clone());                                           // | || [B.2] EJM_MP2   ||
        meta.metadata_contract_line = Some(joined);                                                                  // | || [B.2] EJM_MP3   ||
    }                                                                                                                // | || [B.2] EJM_MPE   ||
    meta.has_purpose_dual_audience = has_doc && (has_ev && has_sy || !has_ev);                                       // | || [B.2] EJM_DU    ||
    meta.has_tri_audience = has_doc && has_ev && has_in && has_sy;                                                   // | || [B.2] EJM_TR    ||
    if let Some(b5) = b5_start {                                                                                     // | || [B.2] EJM_50    ||
        for raw in &lines[b5..] {                                                                                    // | || [B.2] EJM_51    ||
            if let Some((k, v)) = parse_json_kv_line(raw) && k == "scripture_third_key" {                            // | || [B.2] EJM_52    ||
                meta.has_block5_third_key = true;                                                                    // | || [B.2] EJM_53    ||
                meta.block5_third_key_line = format!("@scripture_third_key {v}");                                    // | || [B.2] EJM_54    ||
            }                                                                                                        // | || [B.2] EJM_55    ||
        }                                                                                                            // | || [B.2] EJM_56    ||
    }                                                                                                                // | || [B.2] EJM_5E    ||
    let _ = rules;                                                                                                   // | || [B.2] EJM_RU    ||
}                                                                                                                    // | || [B.2] FN_EJME   ||
/**
 * Validates inside-root JSONC geometry and scans its `100`-col open-border Block 1 span.
 *
 * # Arguments
 * - `lines`: All source lines of the `.jsonc` file (checked for Line-1 `{` and block comments).
 * - `block1_lines`: Slice of lines belonging to Block 1.
 * - `meta`: Mutable [`ExtractedMetadata`] updated with hull flags and geometry violations.
 *
 * # Returns
 * `()` after checking Line-1 root opening, C-style block comments, and Block 1 span bounds.
 *
 * # Panics & Invariants
 * Pure slice inspection with zero mutation of input text; never panics.
 *
 * # Diagnostic & DAR Codes
 * Pre-root comments, C-style block comments, and over-wide lines record
 * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`).
 */                                                                                                                  // | || [B.2] DOC_IJC   ||
fn inspect_jsonc_block1_geometry(                                                                                    // | || [B.2] FN_IJC    ||
    lines: &[&str], block1_lines: &[&str], meta: &mut ExtractedMetadata,                                             // | || [B.2] FN_IJC1   ||
) {                                                                                                                  // | || [B.2] FN_IJC2   ||
    if let Some(first) = lines.iter().find(|l| !l.trim().is_empty())                                                 // | || [B.2] IJC_F0    ||
        && !first.trim_start().starts_with('{')                                                                      // | || [B.2] IJC_F1    ||
    {                                                                                                                // | || [B.2] IJC_F2    ||
        meta.vault_geometry_errors.push((                                                                            // | || [B.2] IJC_FE0   ||
            1,                                                                                                       // | || [B.2] IJC_FE1   ||
            "JSONC root `{` must open on Line 1 before any `//` comment beams".into(),                               // | || [B.2] IJC_FE2   ||
        ));                                                                                                          // | || [B.2] IJC_FE3   ||
    }                                                                                                                // | || [B.2] IJC_FE    ||
    for (i, raw) in lines.iter().enumerate() {                                                                       // | || [B.2] IJC_BC0   ||
        let t = raw.trim_start();                                                                                    // | || [B.2] IJC_BC1   ||
        if t.starts_with("/*") || t.starts_with("*/") {                                                              // | || [B.2] IJC_BC2   ||
            meta.vault_geometry_errors.push((                                                                        // | || [B.2] IJC_BC3   ||
                i + 1,                                                                                               // | || [B.2] IJC_BC4   ||
                "JSONC forbids `/* ... */` block comments (use single-line `//` beams only)".into(),                 // | || [B.2] IJC_BC5   ||
            ));                                                                                                      // | || [B.2] IJC_BC6   ||
        }                                                                                                            // | || [B.2] IJC_BC7   ||
    }                                                                                                                // | || [B.2] IJC_BCE   ||
    let open_pos = block1_lines.iter().position(|l| {                                                                // | || [B.2] IJC_OP0   ||
        let t = l.trim();                                                                                            // | || [B.2] IJC_OP1   ||
        t.starts_with("// ===[ BLOCK 1:") && t.contains("tag::block-1-metadata[]")                                   // | || [B.2] IJC_OP2   ||
    });                                                                                                              // | || [B.2] IJC_OPE   ||
    let close_pos = block1_lines.iter().position(|l| {                                                               // | || [B.2] IJC_CL0   ||
        let t = l.trim();                                                                                            // | || [B.2] IJC_CL1   ||
        t.starts_with("// ===") && t.contains("end::block-1-metadata[]")                                             // | || [B.2] IJC_CL2   ||
    });                                                                                                              // | || [B.2] IJC_CLE   ||
    if let (Some(op), Some(cl)) = (open_pos, close_pos) && cl > op {                                                 // | || [B.2] IJC_SP0   ||
        meta.has_140_vault_hull = true;                                                                              // | || [B.2] IJC_SP1   ||
        meta.is_open_border_doc = true;                                                                              // | || [B.2] IJC_SP2   ||
        meta.detected_vault_cols = JSON_OPEN_CEILING_COLS;                                                           // | || [B.2] IJC_SP3   ||
        meta.vault_geometry_errors.extend(inspect_open_border_jsonc_span(                                            // | || [B.2] IJC_SP4   ||
            &block1_lines[op..=cl], op + 1, "Vault", JSON_OPEN_CEILING_COLS,                                         // | || [B.2] IJC_SP5   ||
        ));                                                                                                          // | || [B.2] IJC_SP6   ||
    }                                                                                                                // | || [B.2] IJC_SPE   ||
}                                                                                                                    // | || [B.2] FN_IJCE   ||
/**
 * Validates an inside-root `100`-col open-border `//` JSONC block span cleanly.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines from the JSONC block's opening to closing beam.
 * - `start_ln`: One-based source line number corresponding to `span[0]`.
 * - `label`: Human-readable block label (`"Vault"`, `"Opening"`, etc.) for fault messages.
 * - `ceiling_cols`: Maximum allowed visible column width (normally `100`).
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` geometry faults (empty when compliant).
 *
 * # Panics & Invariants
 * Exempts single-line V2 seal tokens from width limits while forbidding double-pipe side walls;
 * never panics.
 *
 * # Diagnostic & DAR Codes
 * Returned faults map directly to `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`
 * (`DIAG_META_GEOMETRY_DRIFT`) and Blocks `2..5` geometry codes.
 */                                                                                                                  // | || [B.2] DOC_IJS   ||
pub(crate) fn inspect_open_border_jsonc_span(                                                                        // | || [B.2] FN_IJS    ||
    span: &[&str], start_ln: usize, label: &str, ceiling_cols: usize,                                                // | || [B.2] IJS_A1    ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.2] IJS_SIG   ||
    let mut errs = Vec::new();                                                                                       // | || [B.2] IJS_E     ||
    for (rel_idx, &raw_line) in span.iter().enumerate() {                                                            // | || [B.2] IJS_LP    ||
        let ln = start_ln + rel_idx;                                                                                 // | || [B.2] IJS_LN    ||
        let stripped = raw_line.trim().strip_prefix("//").unwrap_or(raw_line).trim();                                // | || [B.2] IJS_ST    ||
        if raw_line.len() > ceiling_cols && !is_md_v2_seal_exempt_line(stripped) {                                   // | || [B.2] IJS_W0    ||
            errs.push((ln, format!("{label} JSONC open-border line {} cols exceeds {ceiling_cols}",                  // | || [B.2] IJS_W1    ||
                raw_line.len())));                                                                                   // | || [B.2] IJS_W2    ||
        }                                                                                                            // | || [B.2] IJS_WE    ||
        let tr = raw_line.trim();                                                                                    // | || [B.2] IJS_TR    ||
        if tr.starts_with("||") || tr.ends_with("||") {                                                              // | || [B.2] IJS_WL0   ||
            errs.push((ln, format!("{label} JSONC open-border frame forbids vertical '||' walls")));                 // | || [B.2] IJS_WL1   ||
        }                                                                                                            // | || [B.2] IJS_WLE   ||
    }                                                                                                                // | || [B.2] IJS_LPE   ||
    errs                                                                                                             // | || [B.2] IJS_RET   ||
}                                                                                                                    // | || [B.2] FN_IJSE   ||
/**
 * Validates `#` 100-col open-border Block 1 spans on YAML and Ollama Modelfile buffers.
 *
 * # Arguments
 * - `block1_lines`: Slice of lines belonging to Block 1.
 * - `kind`: Classified [`MetadataFileKind`] (`Yaml` or `Modelfile`).
 * - `rules`: Active [`RuleSet`] supplying `yaml_max_line_cols` / `modelfile_max_line_cols`.
 * - `meta`: Mutable [`ExtractedMetadata`] updated with open-border flags and faults.
 *
 * # Returns
 * `()` after setting `has_140_vault_hull`, `is_open_border_doc`, and recording width/wall faults.
 *
 * # Diagnostic & DAR Codes
 * Faults map to `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`).
 */                                                                                                                  // | || [B.2] DOC_IHO   ||
fn inspect_hash_open_block1_geometry(                                                                                // | || [B.2] FN_IHO    ||
    block1_lines: &[&str], kind: MetadataFileKind, rules: &RuleSet, meta: &mut ExtractedMetadata,                    // | || [B.2] IHO_A1    ||
) {                                                                                                                  // | || [B.2] IHO_SIG   ||
    let ceil = if kind == MetadataFileKind::Yaml { rules.yaml_max_line_cols }                                        // | || [B.2] IHO_CL0   ||
        else { rules.modelfile_max_line_cols };                                                                      // | || [B.2] IHO_CL1   ||
    let open_pos = block1_lines.iter().position(|l| {                                                                // | || [B.2] IHO_OP0   ||
        let t = l.trim();                                                                                            // | || [B.2] IHO_OP1   ||
        t.starts_with("# ===[ BLOCK 1:") && t.contains("tag::block-1-metadata[]")                                    // | || [B.2] IHO_OP2   ||
    });                                                                                                              // | || [B.2] IHO_OPE   ||
    let close_pos = block1_lines.iter().position(|l| {                                                               // | || [B.2] IHO_CL2   ||
        let t = l.trim();                                                                                            // | || [B.2] IHO_CL3   ||
        t.starts_with("# ===") && t.contains("end::block-1-metadata[]")                                              // | || [B.2] IHO_CL4   ||
    });                                                                                                              // | || [B.2] IHO_CLE   ||
    if let (Some(op), Some(cl)) = (open_pos, close_pos) && cl > op {                                                 // | || [B.2] IHO_SP0   ||
        meta.has_140_vault_hull = true;                                                                              // | || [B.2] IHO_SP1   ||
        meta.is_open_border_doc = true;                                                                              // | || [B.2] IHO_SP2   ||
        meta.detected_vault_cols = ceil;                                                                             // | || [B.2] IHO_SP3   ||
        meta.vault_geometry_errors.extend(inspect_open_border_hash_span(                                             // | || [B.2] IHO_SP4   ||
            &block1_lines[op..=cl], op + 1, "Vault", ceil,                                                           // | || [B.2] IHO_SP5   ||
        ));                                                                                                          // | || [B.2] IHO_SP6   ||
    }                                                                                                                // | || [B.2] IHO_SPE   ||
}                                                                                                                    // | || [B.2] FN_IHOE   ||
/**
 * Validates a `100`-col `#` open-border block span for YAML and Ollama Modelfiles.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines from opening `# ===` beam to closing `# ===` floor.
 * - `start_ln`: One-based source line number for `span[0]`.
 * - `label`: Human-readable block label (`"Vault"`, `"Opening"`, etc.).
 * - `ceiling_cols`: Maximum visible column width (normally `100`).
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` faults (empty when compliant).
 *
 * # Diagnostic & DAR Codes
 * Faults map to `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` and Blocks `2..5` geometry codes.
 */                                                                                                                  // | || [B.2] DOC_IHS   ||
pub(crate) fn inspect_open_border_hash_span(                                                                         // | || [B.2] FN_IHS    ||
    span: &[&str], start_ln: usize, label: &str, ceiling_cols: usize,                                                // | || [B.2] IHS_A1    ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.2] IHS_SIG   ||
    let mut errs = Vec::new();                                                                                       // | || [B.2] IHS_E     ||
    for (rel_idx, &raw_line) in span.iter().enumerate() {                                                            // | || [B.2] IHS_LP    ||
        let ln = start_ln + rel_idx;                                                                                 // | || [B.2] IHS_LN    ||
        let stripped = raw_line.trim().strip_prefix('#').unwrap_or(raw_line).trim();                                 // | || [B.2] IHS_ST    ||
        if raw_line.len() > ceiling_cols && !is_md_v2_seal_exempt_line(stripped) {                                   // | || [B.2] IHS_W0    ||
            errs.push((ln, format!("{label} hash open-border line {} cols exceeds {ceiling_cols}",                   // | || [B.2] IHS_W1    ||
                raw_line.len())));                                                                                   // | || [B.2] IHS_W2    ||
        }                                                                                                            // | || [B.2] IHS_WE    ||
        let tr = raw_line.trim();                                                                                    // | || [B.2] IHS_TR    ||
        if tr.starts_with("||") || tr.ends_with("||") {                                                              // | || [B.2] IHS_WL0   ||
            errs.push((ln, format!("{label} hash open-border frame forbids vertical '||' walls")));                  // | || [B.2] IHS_WL1   ||
        }                                                                                                            // | || [B.2] IHS_WLE   ||
    }                                                                                                                // | || [B.2] IHS_LPE   ||
    errs                                                                                                             // | || [B.2] IHS_RET   ||
}                                                                                                                    // | || [B.2] FN_IHSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Shared Option A & Open-Border Span Geometry Inspectors | Z=0 GEOMETRY ]-----------------------+ || [B.3] GEOM      ||
// || | DOC: WHAT - Implements Block 1 Vault detection plus shared `inspect_sovereign_140_span` & `framed_image_span`.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Shared by Blocks `1..5` so every block enforces identical Option A `143`-col & Open-Border walls.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Respects bare Line-1 shebang on `MetadataFileKind::Shell` before validating `143`-col lines `2..N`. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Shared Vault, Doc & Framed-Image Geometry Inspectors ([MIN/REQ]) ]--------------------------------- | || [B.3.1] GEOM    ||
// || | - - [ Group B.3.1.a: `inspect_block1_vault_geometry`, `inspect_sovereign_140_span` & `inspect_framed_image` ] - | || [GRP] B.3.1.a   ||
/**
 * Detects and validates Block 1 Sovereign Vault (`143`-col) or Open-Border doc hull geometry.
 *
 * # Arguments
 * - `block1_lines`: Slice of lines belonging to Block 1.
 * - `kind`: Classified [`MetadataFileKind`] selecting Shell shebang, `.adoc`, `.md`, or Vault.
 * - `rules`: Active [`RuleSet`] providing vault column widths and open-border ceilings.
 * - `meta`: Mutable [`ExtractedMetadata`] updated with detected hull width and geometry errors.
 *
 * # Returns
 * `()` after populating `has_140_vault_hull`, `detected_vault_cols`, and geometry fault list.
 *
 * # Panics & Invariants
 * Respects bare Line-1 shebang (`<= 100` cols) on [`MetadataFileKind::Shell`] before scanning
 * closed `143`-col Vault caps; never panics on unclosed or truncated headers.
 *
 * # Diagnostic & DAR Codes
 * Unclosed caps, over-wide shebangs, and column drift record
 * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`).
 */                                                                                                                  // | || [B.3] DOC_IB1   ||
fn inspect_block1_vault_geometry(                                                                                    // | || [B.3] FN_IB1    ||
    block1_lines: &[&str], kind: MetadataFileKind, rules: &RuleSet, meta: &mut ExtractedMetadata,                    // | || [B.3] IB1_A1    ||
) {                                                                                                                  // | || [B.3] IB1_SIG   ||
    if kind == MetadataFileKind::Shell                                                                               // | || [B.3] IB1_SH0   ||
        && let Some(first) = block1_lines.first()                                                                    // | || [B.3] IB1_SH1   ||
        && first.starts_with("#!")                                                                                   // | || [B.3] IB1_SH2   ||
        && first.len() > MAX_LINE_COLS                                                                               // | || [B.3] IB1_SH3   ||
    {                                                                                                                // | || [B.3] IB1_SH4   ||
        meta.vault_geometry_errors.push((                                                                            // | || [B.3] IB1_SH5   ||
            1, format!("Shell Line-1 shebang {} cols exceeds {MAX_LINE_COLS} cols", first.len()),                    // | || [B.3] IB1_SH6   ||
        ));                                                                                                          // | || [B.3] IB1_SH7   ||
    }                                                                                                                // | || [B.3] IB1_SHE   ||
    let is_wide_cap = |l: &&str| -> bool {                                                                           // | || [B.3] IB1_WC0   ||
        let b = strip_vault_comment_prefix(l);                                                                       // | || [B.3] IB1_WC1   ||
        l.len() > rules.max_line_cols && b.starts_with("+===")                                                       // | || [B.3] IB1_WC2   ||
            && b.ends_with('+') && b.len() > rules.max_line_cols                                                     // | || [B.3] IB1_WC2B  ||
    };                                                                                                               // | || [B.3] IB1_WCE   ||
    let Some(open_idx) = block1_lines.iter().position(is_wide_cap) else {                                            // | || [B.3] IB1_OP    ||
        if kind == MetadataFileKind::Adoc {                                                                          // | || [B.3] IB1_AD0   ||
            let b1_ln = block1_lines.iter().position(|l| is_block_banner_line(l, "BLOCK 1:"))                        // | || [B.3] IB1_AD1   ||
                .map_or(usize::MAX, |i| i + 1);                                                                      // | || [B.3] IB1_AD2   ||
            if let Some((s, e)) = find_open_border_adoc_span(                                                        // | || [B.3] IB1_AD3   ||
                block1_lines, b1_ln, block1_lines.len() + 1,                                                         // | || [B.3] IB1_AD3B  ||
                rules.adoc_ceiling_cols)                                                                             // | || [B.3] IB1_AD4   ||
            {                                                                                                        // | || [B.3] IB1_AD5   ||
                meta.has_140_vault_hull = true;                                                                      // | || [B.3] IB1_AD6   ||
                meta.detected_vault_cols = block1_lines[s - 1].len();                                                // | || [B.3] IB1_AD7   ||
                meta.is_open_border_doc = is_tagged_open_border_adoc_open(block1_lines[s - 1],                       // | || [B.3] IB1_AD8   ||
                    rules.adoc_ceiling_cols);                                                                        // | || [B.3] IB1_AD9   ||
                let lim = if meta.is_open_border_doc { rules.adoc_max_line_cols }                                    // | || [B.3] IB1_ADA   ||
                    else { effective_adoc_max_line_cols(&block1_lines.join("\n"), rules) };                          // | || [B.3] IB1_ADB   ||
                meta.vault_geometry_errors.extend(inspect_open_border_adoc_span(                                     // | || [B.3] IB1_ADC   ||
                    &block1_lines[s - 1..e], s, "Vault", rules.adoc_ceiling_cols, lim,                               // | || [B.3] IB1_ADD   ||
                ));                                                                                                  // | || [B.3] IB1_ADE   ||
            } else if let Some((idx, _)) = block1_lines.iter().enumerate()                                           // | || [B.3] IB1_ADF   ||
                .find(|(_, l)| is_open_border_beam(l, rules.adoc_ceiling_cols))                                      // | || [B.3] IB1_ADG   ||
            {                                                                                                        // | || [B.3] IB1_ADH   ||
                meta.has_140_vault_hull = true;                                                                      // | || [B.3] IB1_ADI   ||
                meta.vault_geometry_errors.push((                                                                    // | || [B.3] IB1_ADJ   ||
                    idx + 1,                                                                                         // | || [B.3] IB1_ADK   ||
                    "Block 1 Open-Border Vault opens without closing `===...===` floor".into(),                      // | || [B.3] IB1_ADKB  ||
                ));                                                                                                  // | || [B.3] IB1_ADL   ||
            }                                                                                                        // | || [B.3] IB1_ADM   ||
        } else if kind == MetadataFileKind::Md {                                                                     // | || [B.3] IB1_MD0   ||
            let b1_ln = block1_lines.iter().position(|l| is_block_banner_line(l, "BLOCK 1:"))                        // | || [B.3] IB1_MD1   ||
                .map_or(usize::MAX, |i| i + 1);                                                                      // | || [B.3] IB1_MD2   ||
            if let Some((s, e)) = find_open_border_md_span(                                                          // | || [B.3] IB1_MD3   ||
                block1_lines, b1_ln, block1_lines.len() + 1,                                                         // | || [B.3] IB1_MD3B  ||
                rules.md_ceiling_cols)                                                                               // | || [B.3] IB1_MD4   ||
            {                                                                                                        // | || [B.3] IB1_MD5   ||
                meta.has_140_vault_hull = true;                                                                      // | || [B.3] IB1_MD6   ||
                meta.is_open_border_doc = true;                                                                      // | || [B.3] IB1_MD7   ||
                meta.detected_vault_cols = block1_lines[s - 1].len();                                                // | || [B.3] IB1_MD8   ||
                for (ri, &rl) in block1_lines[s - 1..e].iter().enumerate() {                                         // | || [B.3] IB1_MD9   ||
                    let ln = s + ri;                                                                                 // | || [B.3] IB1_MDA   ||
                    if rl.len() > rules.md_max_line_cols && !is_md_v2_seal_exempt_line(rl) {                         // | || [B.3] IB1_MDB   ||
                        meta.vault_geometry_errors.push((ln, format!(                                                // | || [B.3] IB1_MDC   ||
                            "Vault open-border line {} cols exceeds {} cols",                                        // | || [B.3] IB1_MDD   ||
                            rl.len(), rules.md_max_line_cols)));                                                     // | || [B.3] IB1_MDDB  ||
                    }                                                                                                // | || [B.3] IB1_MDE   ||
                    let tr = rl.trim();                                                                              // | || [B.3] IB1_MDF   ||
                    if tr.starts_with("||") || tr.ends_with("||") {                                                  // | || [B.3] IB1_MDG   ||
                        meta.vault_geometry_errors.push((                                                            // | || [B.3] IB1_MDH   ||
                            ln, "Vault open-border frame forbids vertical '||' side walls".into()));                 // | || [B.3] IB1_MDI   ||
                    }                                                                                                // | || [B.3] IB1_MDJ   ||
                }                                                                                                    // | || [B.3] IB1_MDK   ||
            }                                                                                                        // | || [B.3] IB1_MDL   ||
        }                                                                                                            // | || [B.3] IB1_MDE2  ||
        return;                                                                                                      // | || [B.3] IB1_RET1  ||
    };                                                                                                               // | || [B.3] IB1_OPE   ||
    meta.has_140_vault_hull = true;                                                                                  // | || [B.3] IB1_HL    ||
    let span_cols = if is_supported_vault_width(block1_lines[open_idx].len(), rules.vault_cols) {                    // | || [B.3] IB1_SC0   ||
        block1_lines[open_idx].len()                                                                                 // | || [B.3] IB1_SC1   ||
    } else {                                                                                                         // | || [B.3] IB1_SC2   ||
        rules.vault_cols                                                                                             // | || [B.3] IB1_SC3   ||
    };                                                                                                               // | || [B.3] IB1_SCE   ||
    meta.detected_vault_cols = span_cols;                                                                            // | || [B.3] IB1_DC    ||
    let mut close_idx = open_idx;                                                                                    // | || [B.3] IB1_CI    ||
    for (idx, raw_line) in block1_lines.iter().enumerate().skip(open_idx + 1) {                                      // | || [B.3] IB1_CL0   ||
        let b = strip_vault_comment_prefix(raw_line);                                                                // | || [B.3] IB1_CL1   ||
        if b.starts_with("+==[") { break; }                                                                          // | || [B.3] IB1_CL2   ||
        if is_wide_cap(raw_line) { close_idx = idx; }                                                                // | || [B.3] IB1_CL3   ||
        else {                                                                                                       // | || [B.3] IB1_CL4A  ||
            let ok_wall = b.starts_with("||") || b.starts_with('|') || b.starts_with('+');                           // | || [B.3] IB1_CL4B  ||
            let ok_omni = kind == MetadataFileKind::OmniTape                                                         // | || [B.3] IB1_CL4C  ||
                && inspect_framed_code_line(raw_line, span_cols).is_some();                                          // | || [B.3] IB1_CL4D  ||
            if !(ok_wall || ok_omni) { break; }                                                                      // | || [B.3] IB1_CL4   ||
        }                                                                                                            // | || [B.3] IB1_CL4E  ||
    }                                                                                                                // | || [B.3] IB1_CLE   ||
    if close_idx <= open_idx {                                                                                       // | || [B.3] IB1_NC0   ||
        meta.vault_geometry_errors.push((                                                                            // | || [B.3] IB1_NC1   ||
            open_idx + 1, "Block 1 Sovereign Vault opens without closing `+===...===+` cap".into(),                  // | || [B.3] IB1_NC2   ||
        ));                                                                                                          // | || [B.3] IB1_NC3   ||
        return;                                                                                                      // | || [B.3] IB1_NC4   ||
    }                                                                                                                // | || [B.3] IB1_NCE   ||
    meta.vault_geometry_errors.extend(inspect_sovereign_140_span(                                                    // | || [B.3] IB1_EX0   ||
        &block1_lines[open_idx..=close_idx], open_idx + 1, "Vault", span_cols,                                       // | || [B.3] IB1_EX1   ||
    ));                                                                                                              // | || [B.3] IB1_EXE   ||
}                                                                                                                    // | || [B.3] FN_IB1E   ||
/**
 * Validates exact `vault_cols` width (`143` or transitional `140`), gutter pillars, right
 * outer walls, and Multi-Line Docstring Windows across a Sovereign Vault span.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines inside one Sovereign framed block.
 * - `start_line_no`: One-based line number corresponding to `span[0]`.
 * - `label`: Human-readable block label (`"Vault"`, `"Opening"`, `"Body"`, etc.).
 * - `vault_cols`: Expected closed-frame width (`143` Option A or `140` transitional).
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` geometry faults (empty when spotless).
 *
 * # Panics & Invariants
 * Guards `raw_line.len() == vault_cols` before pillar byte indexing; detects unclosed docstring
 * windows cleanly without panicking.
 *
 * # Diagnostic & DAR Codes
 * Returned faults feed `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`,
 * `[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]`, `[E-BODY-0302 | Tryte5 249/0xF9 TrapBounds]`,
 * `[E-AUDT-0402 | Tryte5 249/0xF9 TrapBounds]`, and `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.3] DOC_S140  ||
pub(crate) fn inspect_sovereign_140_span(                                                                            // | || [B.3] FN_S140   ||
    span: &[&str], start_line_no: usize, label: &str, vault_cols: usize,                                             // | || [B.3] S140_A1   ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.3] S140_SIG  ||
    let mut errs = Vec::new();                                                                                       // | || [B.3] S140_E    ||
    let p = vault_pillar_idx_for_width(vault_cols);                                                                  // | || [B.3] S140_P    ||
    let mut in_doc = false;                                                                                          // | || [B.3] S140_DOC  ||
    for (rel_idx, raw_line) in span.iter().enumerate() {                                                             // | || [B.3] S140_LP   ||
        let line_no = start_line_no + rel_idx;                                                                       // | || [B.3] S140_LN   ||
        if !in_doc && is_multiline_doc_window_open(raw_line) {                                                       // | || [B.3] S140_DO0  ||
            if raw_line.len() > MAX_LINE_COLS {                                                                      // | || [B.3] S140_DO1  ||
                let msg = format!(                                                                                   // | || [B.3] S140_DO2A ||
                    "{label} multi-line docstring open line {} cols exceeds {MAX_LINE_COLS} cols",                   // | || [B.3] S140_DO2B ||
                    raw_line.len(),                                                                                  // | || [B.3] S140_DO2C ||
                );                                                                                                   // | || [B.3] S140_DO2D ||
                errs.push((line_no, msg));                                                                           // | || [B.3] S140_DO2E ||
            } else if raw_line.len() != raw_line.trim_end().len() {                                                  // | || [B.3] S140_DO3  ||
                errs.push((line_no, format!(                                                                         // | || [B.3] S140_DO4  ||
                    "{label} multi-line docstring line carries trailing whitespace")));                              // | || [B.3] S140_DO4B ||
            }                                                                                                        // | || [B.3] S140_DO5  ||
            in_doc = true;                                                                                           // | || [B.3] S140_DO6  ||
            continue;                                                                                                // | || [B.3] S140_DO7  ||
        }                                                                                                            // | || [B.3] S140_DOE  ||
        if in_doc {                                                                                                  // | || [B.3] S140_DI0  ||
            if raw_line.contains("*/") { in_doc = false; }                                                           // | || [B.3] S140_DI1  ||
            else if raw_line.contains("||") || raw_line.trim_start().starts_with("//") {                             // | || [B.3] S140_DI2  ||
                errs.push((line_no, format!(                                                                         // | || [B.3] S140_DI3  ||
                    "{label} unclosed multi-line docstring window collided with frame border")));                    // | || [B.3] S140_DI4  ||
                in_doc = false;                                                                                      // | || [B.3] S140_DI5  ||
                continue;                                                                                            // | || [B.3] S140_DI6  ||
            } else {                                                                                                 // | || [B.3] S140_DI7  ||
                if raw_line.len() > MAX_LINE_COLS {                                                                  // | || [B.3] S140_DI8  ||
                    let msg = format!(                                                                               // | || [B.3] S140_DI9A ||
                        "{label} multi-line docstring line {} cols exceeds {MAX_LINE_COLS} cols",                    // | || [B.3] S140_DI9B ||
                        raw_line.len(),                                                                              // | || [B.3] S140_DI9C ||
                    );                                                                                               // | || [B.3] S140_DI9D ||
                    errs.push((line_no, msg));                                                                       // | || [B.3] S140_DI9E ||
                } else if !raw_line.trim_start().starts_with('*') {                                                  // | || [B.3] S140_DIA  ||
                    errs.push((line_no, format!(                                                                     // | || [B.3] S140_DIB  ||
                        "{label} multi-line docstring interior line must begin with '*'")));                         // | || [B.3] S140_DIC  ||
                } else if raw_line.len() != raw_line.trim_end().len() {                                              // | || [B.3] S140_DID  ||
                    errs.push((line_no, format!(                                                                     // | || [B.3] S140_DIE  ||
                        "{label} multi-line docstring line carries trailing whitespace")));                          // | || [B.3] S140_DIF  ||
                }                                                                                                    // | || [B.3] S140_DIG  ||
                continue;                                                                                            // | || [B.3] S140_DIH  ||
            }                                                                                                        // | || [B.3] S140_DII  ||
        }                                                                                                            // | || [B.3] S140_DIE2 ||
        if raw_line.len() != vault_cols {                                                                            // | || [B.3] S140_W0   ||
            errs.push((line_no, format!(                                                                             // | || [B.3] S140_W1   ||
                "Sovereign {label} line width {} != canonical {vault_cols} cols", raw_line.len())));                 // | || [B.3] S140_W2   ||
            continue;                                                                                                // | || [B.3] S140_W3   ||
        }                                                                                                            // | || [B.3] S140_WE   ||
        let b = raw_line.as_bytes();                                                                                 // | || [B.3] S140_B    ||
        let trimmed = strip_vault_comment_prefix(raw_line);                                                          // | || [B.3] S140_TR   ||
        let is_cblock = raw_line.ends_with("|| */") || raw_line.ends_with("+ */");                                   // | || [B.3] S140_CB   ||
        let lp = if is_cblock { p.saturating_sub(3) } else { p };                                                    // | || [B.3] S140_LP2  ||
        let lp_col_1b = lp + 1;                                                                                      // | || [B.3] S140_L1B  ||
        if trimmed.starts_with("+==") {                                                                              // | || [B.3] S140_H0   ||
            if !(b[lp] == b'=' || b[lp] == b'+') {                                                                   // | || [B.3] S140_H1   ||
                errs.push((line_no, format!(                                                                         // | || [B.3] S140_H2   ||
                    "{label} horizontal hull malformed across col {lp_col_1b} pillar joint")));                      // | || [B.3] S140_H3   ||
            }                                                                                                        // | || [B.3] S140_H4   ||
            if !trimmed.ends_with('+') {                                                                             // | || [B.3] S140_H5   ||
                errs.push((line_no, format!(                                                                         // | || [B.3] S140_H6   ||
                    "{label} horizontal hull missing closing '+' at col {vault_cols}")));                            // | || [B.3] S140_H6B  ||
            }                                                                                                        // | || [B.3] S140_H7   ||
        } else {                                                                                                     // | || [B.3] S140_R0   ||
            let pillar = &raw_line[lp..lp + 2];                                                                      // | || [B.3] S140_R1   ||
            if pillar != "||" {                                                                                      // | || [B.3] S140_R2   ||
                let p2 = lp_col_1b + 1;                                                                              // | || [B.3] S140_R3A  ||
                let msg = format!(                                                                                   // | || [B.3] S140_R3B  ||
                    "{label} missing col {lp_col_1b}..{p2} gutter pillar `||` ('{pillar}')",                         // | || [B.3] S140_R3C  ||
                );                                                                                                   // | || [B.3] S140_R3D  ||
                errs.push((line_no, msg));                                                                           // | || [B.3] S140_R3E  ||
            }                                                                                                        // | || [B.3] S140_R4   ||
            let has_wall = if is_cblock { raw_line.ends_with("|| */") }                                              // | || [B.3] S140_R5A  ||
                else { trimmed.ends_with("||") };                                                                    // | || [B.3] S140_R5B  ||
            if !has_wall {                                                                                           // | || [B.3] S140_R5   ||
                errs.push((line_no, format!(                                                                         // | || [B.3] S140_R6   ||
                    "{label} row missing right Outer Gutter wall `||` at col {vault_cols}")));                       // | || [B.3] S140_R7   ||
            }                                                                                                        // | || [B.3] S140_R8   ||
        }                                                                                                            // | || [B.3] S140_RE   ||
    }                                                                                                                // | || [B.3] S140_LPE  ||
    if in_doc {                                                                                                      // | || [B.3] S140_UC0  ||
        errs.push((start_line_no + span.len().saturating_sub(1),                                                     // | || [B.3] S140_UC1  ||
            format!("{label} unclosed multi-line docstring window at end of Sovereign frame")));                     // | || [B.3] S140_UC2  ||
    }                                                                                                                // | || [B.3] S140_UCE  ||
    errs                                                                                                             // | || [B.3] S140_RET  ||
}                                                                                                                    // | || [B.3] FN_S140E  ||
/**
 * Validates open-border `.adoc` ceiling/floor beams, `<= max_adoc_cols` width, and zero
 * vertical double-pipe side walls across a single Block `1..5` span.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines from opening ceiling beam to closing floor beam.
 * - `start_ln`: One-based line number of `span[0]`.
 * - `label`: Human-readable block label for diagnostic messages.
 * - `ceiling_cols`: Canonical beam column width (normally `100`).
 * - `max_adoc_cols`: Effective line-width ceiling for interior prose lines.
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` geometry faults (empty when compliant).
 *
 * # Panics & Invariants
 * Checks `span.len() < 2` before indexing interior lines; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returned faults map onto `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`
 * (`DIAG_META_GEOMETRY_DRIFT`) and Blocks `2..5` `TrapBounds` codes.
 */                                                                                                                  // | || [B.3] DOC_OBAD  ||
pub(crate) fn inspect_open_border_adoc_span(                                                                         // | || [B.3] FN_OBAD   ||
    span: &[&str], start_ln: usize, label: &str, ceiling_cols: usize, max_adoc_cols: usize,                          // | || [B.3] OBAD_A1   ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.3] OBAD_SIG  ||
    let mut errs = Vec::new();                                                                                       // | || [B.3] OBAD_E    ||
    if span.len() < 2 {                                                                                              // | || [B.3] OBAD_S0   ||
        errs.push((start_ln, format!("{label} open-border frame missing closing floor beam")));                      // | || [B.3] OBAD_S1   ||
        return errs;                                                                                                 // | || [B.3] OBAD_S2   ||
    }                                                                                                                // | || [B.3] OBAD_SE   ||
    for (rel_idx, &raw_line) in span.iter().enumerate() {                                                            // | || [B.3] OBAD_LP   ||
        let ln = start_ln + rel_idx;                                                                                 // | || [B.3] OBAD_LN   ||
        if rel_idx == 0 || rel_idx + 1 == span.len() {                                                               // | || [B.3] OBAD_B0   ||
            if !is_open_border_beam(raw_line, ceiling_cols) {                                                        // | || [B.3] OBAD_B1   ||
                errs.push((ln, format!(                                                                              // | || [B.3] OBAD_B2   ||
                    "{label} open-border ceiling/floor beam must be {ceiling_cols} '=' chars")));                    // | || [B.3] OBAD_B3   ||
            }                                                                                                        // | || [B.3] OBAD_B4   ||
            continue;                                                                                                // | || [B.3] OBAD_B5   ||
        }                                                                                                            // | || [B.3] OBAD_BE   ||
        if raw_line.len() > max_adoc_cols {                                                                          // | || [B.3] OBAD_W0   ||
            errs.push((ln, format!("{label} open-border line {} cols exceeds {max_adoc_cols} cols",                  // | || [B.3] OBAD_W1   ||
                raw_line.len())));                                                                                   // | || [B.3] OBAD_W2   ||
        }                                                                                                            // | || [B.3] OBAD_WE   ||
        let tr = raw_line.trim();                                                                                    // | || [B.3] OBAD_TR   ||
        if tr.starts_with("||") || tr.ends_with("||") {                                                              // | || [B.3] OBAD_WL0  ||
            errs.push((ln, format!("{label} open-border frame forbids vertical '||' side walls")));                  // | || [B.3] OBAD_WL1  ||
        }                                                                                                            // | || [B.3] OBAD_WLE  ||
    }                                                                                                                // | || [B.3] OBAD_LPE  ||
    errs                                                                                                             // | || [B.3] OBAD_RET  ||
}                                                                                                                    // | || [B.3] FN_OBADE  ||
/**
 * Validates open-border `.md` tagged HTML ceiling/floor beams (`100` cols), `<= max_md_cols`
 * prose ceiling, and zero vertical double-pipe side walls across a Block `1..5` span.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines from opening HTML beam to closing HTML beam.
 * - `start_ln`: One-based line number of `span[0]`.
 * - `label`: Human-readable block label for diagnostic messages.
 * - `ceiling_cols`: Canonical HTML beam width (normally `100`).
 * - `max_md_cols`: Effective line-width ceiling for interior Markdown lines.
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` geometry faults (empty when compliant).
 *
 * # Panics & Invariants
 * Checks `span.len() < 2` before indexing endpoints; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returned faults map onto `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`
 * (`DIAG_META_GEOMETRY_DRIFT`) and Blocks `2..5` `TrapBounds` codes.
 */                                                                                                                  // | || [B.3] DOC_OBMD  ||
pub(crate) fn inspect_open_border_md_span(                                                                           // | || [B.3] FN_OBMD   ||
    span: &[&str], start_ln: usize, label: &str, ceiling_cols: usize, max_md_cols: usize,                            // | || [B.3] OBMD_A1   ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.3] OBMD_SIG  ||
    let mut errs = Vec::new();                                                                                       // | || [B.3] OBMD_E    ||
    if span.len() < 2 {                                                                                              // | || [B.3] OBMD_S0   ||
        errs.push((start_ln, format!("{label} open-border frame missing closing floor beam")));                      // | || [B.3] OBMD_S1   ||
        return errs;                                                                                                 // | || [B.3] OBMD_S2   ||
    }                                                                                                                // | || [B.3] OBMD_SE   ||
    for (rel_idx, &raw_line) in span.iter().enumerate() {                                                            // | || [B.3] OBMD_LP   ||
        let ln = start_ln + rel_idx;                                                                                 // | || [B.3] OBMD_LN   ||
        if rel_idx == 0 {                                                                                            // | || [B.3] OBMD_0    ||
            if !is_tagged_open_border_md_open(raw_line, ceiling_cols) {                                              // | || [B.3] OBMD_01   ||
                errs.push((ln, format!(                                                                              // | || [B.3] OBMD_02   ||
                    "{label} Markdown ceiling beam must be exact {ceiling_cols} cols")));                            // | || [B.3] OBMD_02B  ||
            }                                                                                                        // | || [B.3] OBMD_03   ||
            continue;                                                                                                // | || [B.3] OBMD_04   ||
        }                                                                                                            // | || [B.3] OBMD_0E   ||
        if rel_idx + 1 == span.len() {                                                                               // | || [B.3] OBMD_1    ||
            if !is_tagged_open_border_md_close(raw_line, ceiling_cols) {                                             // | || [B.3] OBMD_11   ||
                errs.push((ln, format!(                                                                              // | || [B.3] OBMD_12   ||
                    "{label} Markdown floor beam must be exact {ceiling_cols} cols")));                              // | || [B.3] OBMD_12B  ||
            }                                                                                                        // | || [B.3] OBMD_13   ||
            continue;                                                                                                // | || [B.3] OBMD_14   ||
        }                                                                                                            // | || [B.3] OBMD_1E   ||
        if raw_line.len() > max_md_cols {                                                                            // | || [B.3] OBMD_W0   ||
            errs.push((ln, format!("{label} open-border line {} cols exceeds {max_md_cols} cols",                    // | || [B.3] OBMD_W1   ||
                raw_line.len())));                                                                                   // | || [B.3] OBMD_W2   ||
        }                                                                                                            // | || [B.3] OBMD_WE   ||
        let tr = raw_line.trim();                                                                                    // | || [B.3] OBMD_TR   ||
        if tr.starts_with("||") || tr.ends_with("||") {                                                              // | || [B.3] OBMD_WL0  ||
            errs.push((ln, format!("{label} open-border frame forbids vertical '||' side walls")));                  // | || [B.3] OBMD_WL1  ||
        }                                                                                                            // | || [B.3] OBMD_WLE  ||
    }                                                                                                                // | || [B.3] OBMD_LPE  ||
    errs                                                                                                             // | || [B.3] OBMD_RET  ||
}                                                                                                                    // | || [B.3] FN_OBMDE  ||
/**
 * Validates any Option A (`143`-col) or transitional (`140`-col) Block `2..5` Terminal-Image
 * span, including Zone-4 gutter cuts, trailing `\` continuations, and Z-box closure balance.
 *
 * # Arguments
 * - `span`: Contiguous slice of lines inside one Block `2..5` framed region.
 * - `start_ln`: One-based line number of `span[0]`.
 * - `label`: Human-readable block label for diagnostic messages.
 * - `is_frame`: `true` for `.frame`/`.slate` interior rows, `false` for active code lanes.
 * - `rules`: Active [`RuleSet`] providing `vault_cols` and `max_line_cols` bounds.
 *
 * # Returns
 * `Vec<(usize, String)>` of `(line_no, message)` geometry and Z-box nesting faults.
 *
 * # Panics & Invariants
 * Uses `saturating_sub` on span endpoints and safe `.get(p..p + 2)` indexing; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returned faults feed Blocks `2..5` verifiers as `TrapBounds` geometry violations
 * (`[E-OPEN-0202 | Tryte5 249/0xF9 TrapBounds]` through
 * `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`).
 */                                                                                                                  // | || [B.3] DOC_FI    ||
pub(crate) fn inspect_framed_image_span(                                                                             // | || [B.3] FN_FI     ||
    span: &[&str], start_ln: usize, label: &str, is_frame: bool, rules: &RuleSet,                                    // | || [B.3] FI_A1     ||
) -> Vec<(usize, String)> {                                                                                          // | || [B.3] FI_SIG    ||
    let span_cols = span.first().copied()                                                                            // | || [B.3] FI_SC0    ||
        .filter(|l| is_supported_vault_width(l.len(), rules.vault_cols))                                             // | || [B.3] FI_SC0B   ||
        .map_or(rules.vault_cols, str::len);                                                                         // | || [B.3] FI_SC1    ||
    let p = vault_pillar_idx_for_width(span_cols);                                                                   // | || [B.3] FI_P      ||
    let room_right_1b = vault_room_right_idx_for_width(span_cols) + 1;                                               // | || [B.3] FI_RR     ||
    let mut errs = inspect_sovereign_140_span(span, start_ln, label, span_cols);                                     // | || [B.3] FI_ER     ||
    let mut z0_open = 0usize;                                                                                        // | || [B.3] FI_Z0     ||
    let mut z0_sub_open = 0usize;                                                                                    // | || [B.3] FI_ZS     ||
    let mut zm1_open = 0usize;                                                                                       // | || [B.3] FI_ZM     ||
    for (rel_idx, &raw_line) in span.iter().enumerate() {                                                            // | || [B.3] FI_LP     ||
        let line_no = start_ln + rel_idx;                                                                            // | || [B.3] FI_LN     ||
        let is_cblock = raw_line.ends_with("|| */") || raw_line.ends_with("+ */");                                   // | || [B.3] FI_CB     ||
        let lp = if is_cblock { p.saturating_sub(3) } else { p };                                                    // | || [B.3] FI_LP2    ||
        if raw_line.len() != span_cols || raw_line.get(lp..lp + 2) != Some("||") { continue; }                       // | || [B.3] FI_SK     ||
        let body = strip_vault_comment_prefix(raw_line);                                                             // | || [B.3] FI_BD     ||
        if !(body.starts_with("+==") || body.starts_with("||")) {                                                    // | || [B.3] FI_CD0    ||
            let mut handled = false;                                                                                 // | || [B.3] FI_CD1    ||
            if let Some((zone, marker, active_len, max_code)) =                                                      // | || [B.3] FI_CD2    ||
                inspect_framed_code_line(raw_line, span_cols)                                                        // | || [B.3] FI_CD2B   ||
            {                                                                                                        // | || [B.3] FI_CD2C   ||
                handled = true;                                                                                      // | || [B.3] FI_CD3    ||
                if matches!(zone, ColumnZone::GutterCut | ColumnZone::HullOverflow) {                                // | || [B.3] FI_CD4    ||
                    let mk = marker.as_str();                                                                        // | || [B.3] FI_CD5A   ||
                    let msg = format!(                                                                               // | || [B.3] FI_CD5B   ||
                        concat!(                                                                                     // | || [B.3] FI_CD5C   ||
                            "{} Zone4:GutterCut: active code ({} cols) cuts into ",                                  // | || [B.3] FI_CD5D   ||
                            "OmniCode hotlink gutter (max {} before '{}')",                                          // | || [B.3] FI_CD5E   ||
                        ),                                                                                           // | || [B.3] FI_CD5F   ||
                        label, active_len, max_code, mk,                                                             // | || [B.3] FI_CD5G   ||
                    );                                                                                               // | || [B.3] FI_CD5H   ||
                    errs.push((line_no, msg));                                                                       // | || [B.3] FI_CD5I   ||
                }                                                                                                    // | || [B.3] FI_CD6    ||
            }                                                                                                        // | || [B.3] FI_CD7    ||
            if !handled {                                                                                            // | || [B.3] FI_CD8    ||
                let note = if is_frame {                                                                             // | || [B.3] FI_CD9    ||
                    format!("frame interior row (<= {} payload closed by col-{room_right_1b} `|`)",                  // | || [B.3] FI_CDA    ||
                        rules.max_line_cols)                                                                         // | || [B.3] FI_CDB    ||
                } else {                                                                                             // | || [B.3] FI_CDC    ||
                    format!("active code lane (<= {} code closed by col-{room_right_1b} `# |`)",                     // | || [B.3] FI_CDD    ||
                        rules.max_line_cols)                                                                         // | || [B.3] FI_CDE    ||
                };                                                                                                   // | || [B.3] FI_CDF    ||
                errs.push((line_no, format!("{label} violates {note}")));                                            // | || [B.3] FI_CDG    ||
            }                                                                                                        // | || [B.3] FI_CDH    ||
            if !is_frame                                                                                             // | || [B.3] FI_BS0    ||
                && let Some((code_lane, _)) = raw_line.split_once("// | ||")                                         // | || [B.3] FI_BS1    ||
                    .or_else(|| raw_line.split_once("// ==| ||"))                                                    // | || [B.3] FI_BS2    ||
                    .or_else(|| raw_line.split_once("// =| ||"))                                                     // | || [B.3] FI_BS2B   ||
                && code_lane.trim_end().ends_with('\\')                                                              // | || [B.3] FI_BS3    ||
            {                                                                                                        // | || [B.3] FI_BS4    ||
                errs.push((line_no, format!(                                                                         // | || [B.3] FI_BS5    ||
                    "{label} uses trailing `\\` line continuation inside framed C code lane")));                     // | || [B.3] FI_BS6    ||
            }                                                                                                        // | || [B.3] FI_BSE    ||
            continue;                                                                                                // | || [B.3] FI_CDC2   ||
        }                                                                                                            // | || [B.3] FI_CDE2   ||
        let court = strip_vault_comment_prefix(&raw_line[..lp]).trim();                                              // | || [B.3] FI_CT     ||
        let inner = court.trim_start_matches("||").trim();                                                           // | || [B.3] FI_IN     ||
        let is_z0_fl = inner.starts_with("+---") && !inner.contains('[') && inner.ends_with('+')                     // | || [B.3] FI_FL0    ||
            && inner.len() >= 6 && inner[1..inner.len() - 1].bytes().all(|b| b == b'-');                             // | || [B.3] FI_FL1    ||
        let is_sub_fl = inner.starts_with("+---")                                                                    // | || [B.3] FI_SF0    ||
            && !inner.contains('[') && inner.ends_with("====+")                                                      // | || [B.3] FI_SF0B   ||
            && inner.len() >= 9 && inner[1..inner.len() - 5].bytes().all(|b| b == b'-');                             // | || [B.3] FI_SF1    ||
        if inner.starts_with("+---[") && inner.ends_with('+') { z0_open += 1; }                                      // | || [B.3] FI_B1     ||
        else if inner.starts_with("+--[") && inner.ends_with('+') { z0_sub_open += 1; }                              // | || [B.3] FI_B2     ||
        else if is_z0_fl {                                                                                           // | || [B.3] FI_B3     ||
            if z0_open == 0 { errs.push((line_no, format!(                                                           // | || [B.3] FI_B3A    ||
                "{label} closes Z=0 chamber box without matching `+---[ ... ]---+`"))); }                            // | || [B.3] FI_B3B    ||
            else { z0_open -= 1; }                                                                                   // | || [B.3] FI_B3C    ||
        } else if is_sub_fl {                                                                                        // | || [B.3] FI_B4     ||
            if z0_sub_open == 0 { errs.push((line_no, format!(                                                       // | || [B.3] FI_B4A    ||
                "{label} closes notched sub-box without matching `+--[ ... ]`"))); }                                 // | || [B.3] FI_B4B    ||
            else { z0_sub_open -= 1; }                                                                               // | || [B.3] FI_B4C    ||
        } else if inner.starts_with("+ - [") && inner.ends_with('+') { zm1_open += 1; }                              // | || [B.3] FI_B5     ||
        else if inner.starts_with("+ - -") && !inner.contains('[') && inner.ends_with('+') {                         // | || [B.3] FI_B6     ||
            if zm1_open == 0 { errs.push((line_no, format!(                                                          // | || [B.3] FI_B6A    ||
                "{label} closes Z=-1 sanctuary box without matching `+ - [ ... ]`"))); }                             // | || [B.3] FI_B6B    ||
            else { zm1_open -= 1; }                                                                                  // | || [B.3] FI_B6C    ||
        }                                                                                                            // | || [B.3] FI_B6E    ||
    }                                                                                                                // | || [B.3] FI_LPE    ||
    let end_ln = start_ln + span.len().saturating_sub(1);                                                            // | || [B.3] FI_ELN    ||
    if z0_open > 0 {                                                                                                 // | || [B.3] FI_U1     ||
        errs.push((end_ln, format!("{label} leaves {z0_open} unclosed Z=0 chamber box(es)")));                       // | || [B.3] FI_U1B    ||
    }                                                                                                                // | || [B.3] FI_U1C    ||
    if z0_sub_open > 0 {                                                                                             // | || [B.3] FI_U2A    ||
        errs.push((end_ln, format!("{label} leaves {z0_sub_open} unclosed notched sub-box(es)")));                   // | || [B.3] FI_U2B    ||
    }                                                                                                                // | || [B.3] FI_U2C    ||
    if zm1_open > 0 {                                                                                                // | || [B.3] FI_U3     ||
        errs.push((end_ln, format!("{label} leaves {zm1_open} unclosed Z=-1 sanctuary box(es)")));                   // | || [B.3] FI_U3B    ||
    }                                                                                                                // | || [B.3] FI_U3C    ||
    errs                                                                                                             // | || [B.3] FI_RET    ||
}                                                                                                                    // | || [B.3] FN_FIE    ||
/**
 * Evaluates extracted Block 1 [`ExtractedMetadata`] into [`MetadataScanStatus`].
 *
 * # Arguments
 * - `meta`: Completed Block 1 [`ExtractedMetadata`] snapshot produced by the scanner.
 *
 * # Returns
 * [`MetadataScanStatus::Rollback`] on missing banner, geometry faults, or empty tags;
 * [`MetadataScanStatus::Proceed`] when `M.9` contract or Vault hull is present; else `Await`.
 *
 * # Panics & Invariants
 * Pure read-only predicate with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Faulty extraction -> `Rollback` (`[E-META-0101 | Tryte5 244/0xF4 Rollback]`,
 *   `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`, `[E-META-0103 | Tryte5 244/0xF4 Rollback]`)
 * - Complete `M.9` contract or Vault hull -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - Clean minimal Block 1 banner -> `[I-META-0106 | Tryte5 245/0xF5 Await]`
 */                                                                                                                  // | || [B.3] DOC_EVS   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVS    ||
pub fn eval_metadata_scan_status(meta: &ExtractedMetadata) -> MetadataScanStatus {                                   // | || [B.3] FN_EVS    ||
    if !meta.has_block1_banner || !meta.vault_geometry_errors.is_empty()                                             // | || [B.3] EVS_RB    ||
        || !meta.empty_tags.is_empty()                                                                               // | || [B.3] EVS_RBB   ||
    {                                                                                                                // | || [B.3] EVS_RBC   ||
        return MetadataScanStatus::Rollback;                                                                         // | || [B.3] EVS_RBR   ||
    }                                                                                                                // | || [B.3] EVS_RBE   ||
    if meta.has_m9_contract || meta.has_140_vault_hull { MetadataScanStatus::Proceed }                               // | || [B.3] EVS_PR    ||
    else { MetadataScanStatus::Await }                                                                             // ==| || [B.3] EVS_AW    ||
}                                                                                                                    // | || [B.3] FN_EVSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Parses headers cleanly across code, scripts, pure JSON, JSONC, and plain text files.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates pure RFC-8259 JSON key parsing, inside-root JSONC open-border beams,   : || [B.4] INTERMED  ||
// ||   :   bare Line-1 Shell shebang handling, and shared Option A span geometry into one single-pass scanner leaf.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x02`) `rust_body.lib` leaf (`no_leak=true`) consumed by      : || [B.4] ENGINE    ||
// ||   :   `metadata::verify` and Blocks `2..5` with zero external crates or upward dependencies.                      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Metadata Scan 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Metadata Scanner DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-6A (`0x02`) multi-grain scanner calipers, self-audit, tests & 16B Proof Sheet.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `METADATA_TYPES_SEALED`, Rev 5 & 12B/16B.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `metadata_scan_self_audit` proving JSON, JSONC, Shell & Generic extraction.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `metadata_scan_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite testing all 4 structural grains.       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `metadata_scan_proof_sheet` (16B POD, 1x eval, baton `0x02`).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Minimal) | -1:ROLLBACK (E-META-0102/0103) | NULL:HALT (E-META-0108).        | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Scanner Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `METADATA_TYPES_SEALED`, Rev 5, baton `0x02`, `JSON_OPEN_CEILING_COLS == 100` & POD sizes.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers prevent scanner baton or layout drift before runtime.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions paired with `const fn metadata_scan_static_proof()`.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Ceiling & POD Assertions ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Rung-6A Scanner Calipers ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(METADATA_TYPES_SEALED == 1 && metadata_types_static_proof());                                // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(METADATA_SCAN_REV == 5 && METADATA_SCAN_BATON_BIT == 0x02);                                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(JSON_OPEN_CEILING_COLS == 100);                                                              // ==| || [A.1] JC_PIN    ||
const _: () = assert!(core::mem::size_of::<MetadataScanFlightCard>() == 12);                                       // ==| || [A.1] FC_PIN    ||
const _: () = assert!(core::mem::size_of::<MetadataScanProofSheet>() == 16);                                       // ==| || [A.1] PS_PIN    ||
/**
 * Returns `true` when all static Rung-6A `metadata::scan` invariants hold at compile time.
 *
 * # Arguments
 * None (evaluates compile-time constants, lower seal pin, and `size_of` calipers).
 *
 * # Returns
 * `true` when `METADATA_TYPES_SEALED == 1`, `Rev 5`, baton `0x02`, `JSON_OPEN_CEILING_COLS ==
 * 100`, and 12B/16B `#[repr(C)]` POD sizes all match.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation or disk access; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any failure maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` inside
 * [`metadata_scan_self_audit`] and [`metadata_scan_proof_sheet`].
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn metadata_scan_static_proof() -> bool {                                                                  // | || [A.1] FN_SP     ||
    METADATA_TYPES_SEALED == 1 && metadata_types_static_proof()                                                      // | || [A.1] SP_1      ||
        && METADATA_SCAN_REV == 5 && METADATA_SCAN_BATON_BIT == 0x02                                                 // | || [A.1] SP_2      ||
        && JSON_OPEN_CEILING_COLS == 100                                                                             // | || [A.1] SP_2B     ||
        && core::mem::size_of::<MetadataScanFlightCard>() == 12                                                      // | || [A.1] SP_3      ||
        && core::mem::size_of::<MetadataScanProofSheet>() == 16                                                    // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Multi-Grain Self-Audit) | Z=0 AUDIT ]---------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies pure JSON extraction, JSONC `/*` rejection, Shell Line-1 shebang & Generic banners.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 4 framework grains scan accurately in memory before `verify.rs` grades files.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `extract_metadata_with_rules` probes returning `Err("[E-META-0108] ...")` on drift.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Multi-Grain Scanner Self-Audit ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `metadata_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying multi-grain Block 1 extraction.
 *
 * # Arguments
 * None (probes pure JSON, invalid JSON comments, and Shell Line-1 shebang extraction in memory).
 *
 * # Returns
 * `Ok(())` when all static calipers and in-memory multi-grain probes pass cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` if any scanner invariant or grain probe drifts.
 *
 * # Panics & Invariants
 * Read-only in-memory validation with zero disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Self-audit failures escalate to `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn metadata_scan_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let js_ok = concat!(                                                                                             // | || [A.2] SA_JS     ||
        "{\n  \"block_1_metadata\": {\n    \"id\": \"test.json\"\n  },\n",                                           // | || [A.2] SA_JS1    ||
        "  \"block_5_closing\": {}\n}\n",                                                                            // | || [A.2] SA_JS2    ||
    );                                                                                                               // | || [A.2] SA_JS3    ||
    let js_bad = "{\n  // illegal\n  \"block_1_metadata\": {}\n}\n";                                                 // | || [A.2] SA_JSB    ||
    let m_ok = extract_metadata_with_rules(js_ok, MetadataFileKind::Json, &rules);                                   // | || [A.2] SA_M1     ||
    let m_bad = extract_metadata_with_rules(js_bad, MetadataFileKind::Json, &rules);                                 // | || [A.2] SA_M2     ||
    let sh = "#!/usr/bin/env bash\n# BLOCK 1:\n# @id test.sh\n# BLOCK 5:\n";                                         // | || [A.2] SA_SH     ||
    let m_sh = extract_metadata_with_rules(sh, MetadataFileKind::Shell, &rules);                                     // | || [A.2] SA_M3     ||
    if !metadata_scan_static_proof()                                                                                 // | || [A.2] SA_C0     ||
        || !m_ok.has_block1_banner || !m_ok.has_block5_banner                                                        // | || [A.2] SA_C1     ||
        || !m_ok.vault_geometry_errors.is_empty()                                                                    // | || [A.2] SA_C1B    ||
        || m_bad.vault_geometry_errors.is_empty()                                                                    // | || [A.2] SA_C2     ||
        || !m_sh.has_shebang_line1 || !m_sh.has_block1_banner                                                        // | || [A.2] SA_C3     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_ERR    ||
            "[E-META-0108] metadata::scan self-audit failed: ",                                                      // | || [A.2] SA_ERRB   ||
            "multi-grain extraction drifted"                                                                         // | || [A.2] SA_ERRC   ||
        ));                                                                                                          // | || [A.2] SA_ERRD   ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `metadata_scan_triad_gate` over `Option<&ExtractedMetadata>` & publishes `DAR_MAP`.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if scanner self-audit breaks before Block 5 commits extracted telemetry.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `metadata_scan_self_audit` + `eval_metadata_scan_status` cleanly.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `metadata_scan_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&ExtractedMetadata>` cleanly.
 *
 * # Arguments
 * - `meta`: Optional [`ExtractedMetadata`] snapshot (`None` checks standby readiness).
 *
 * # Returns
 * [`MetadataScanStatus::Halt`] on self-audit failure, [`eval_metadata_scan_status`] for
 * `Some(m)`, or [`MetadataScanStatus::Proceed`] for `None` standby.
 *
 * # Panics & Invariants
 * Fails closed before evaluating `meta` if [`metadata_scan_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * - Faulty extraction -> `[E-META-0101..0103]` (`Rollback`)
 * - Complete Vault / M.9 or `None` standby -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn metadata_scan_triad_gate(meta: Option<&ExtractedMetadata>) -> MetadataScanStatus {                            // | || [A.3] FN_TG     ||
    if metadata_scan_self_audit().is_err() { return MetadataScanStatus::Halt; }                                      // | || [A.3] TG_HL     ||
    match meta {                                                                                                     // | || [A.3] TG_MT     ||
        Some(m) => eval_metadata_scan_status(m),                                                                     // | || [A.3] TG_SM     ||
        None => MetadataScanStatus::Proceed,                                                                       // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Metadata Scanner Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying JSON, JSONC, Shell & Generic extraction + baton.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves scanner accuracy on every new grain before `verify.rs` applies policy rules.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Metadata Scanner Unit Tests ([STD]) ]------------------------------------------ | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying inside-root JSONC open-border scanning.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when valid JSONC sets Block 1/5 banners, `is_open_border_doc`, and zero faults.
     *
     * # Panics & Invariants
     * Panics via `assert!` if compliant JSONC extraction produces geometry errors.
     *
     * # Diagnostic & DAR Codes
     * Confirms zero spurious `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` on valid JSONC.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_metadata_scan_sec1_always_pass_json_and_jsonc() {                                                        // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let jc = concat!(                                                                                            // | || [A.4] T1_JC0    ||
            "{\n  // ===[ BLOCK 1: METADATA ]=== tag::block-1-metadata[]\n",                                         // | || [A.4] T1_JC1    ||
            "  // @id test.jsonc\n  // === end::block-1-metadata[]\n  // BLOCK 5: CLOSING\n}\n",                     // | || [A.4] T1_JC2    ||
        );                                                                                                           // | || [A.4] T1_JCE    ||
        let m = extract_metadata_with_rules(jc, MetadataFileKind::Jsonc, &rules);                                    // | || [A.4] T1_EX     ||
        assert!(m.has_block1_banner && m.has_block5_banner && m.is_open_border_doc);                                 // | || [A.4] T1_A1     ||
        assert!(m.vault_geometry_errors.is_empty(), "{:?}", m.vault_geometry_errors);                                // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test proving pure JSON comments and pre-root JSONC fail.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when comment lines in `.json` and pre-root or block comments in `.jsonc` fault.
     *
     * # Panics & Invariants
     * Panics via `assert!` if forbidden comment syntax ever passes unflagged.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` detection across JSON/JSONC grains.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_metadata_scan_sec2_never_fail_rejects_json_comments_and_preroot_jsonc() {                                // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let bad_js = "{\n  // comment\n  \"block_1_metadata\": {}\n}\n";                                             // | || [A.4] T2_BJS    ||
        let m_js = extract_metadata_with_rules(bad_js, MetadataFileKind::Json, &rules);                              // | || [A.4] T2_M1     ||
        assert!(!m_js.vault_geometry_errors.is_empty());                                                             // | || [A.4] T2_A1     ||
        let bad_jc = "// pre-root\n{\n  /* block */\n}\n";                                                           // | || [A.4] T2_BJC    ||
        let m_jc = extract_metadata_with_rules(bad_jc, MetadataFileKind::Jsonc, &rules);                             // | || [A.4] T2_M2     ||
        assert!(m_jc.vault_geometry_errors.len() >= 2);                                                              // | || [A.4] T2_A2     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test confirming bare Line-1 Shell shebang handling.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#!/usr/bin/env bash` sets `has_shebang_line1` with zero geometry errors.
     *
     * # Panics & Invariants
     * Panics via `assert!` if Shell shebang acceptance regresses.
     *
     * # Diagnostic & DAR Codes
     * Ensures valid Shell scripts clear `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_metadata_scan_sec3_invariants_shell_shebang_line1() {                                                    // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let sh = "#!/usr/bin/env bash\n# BLOCK 1: METADATA\n# @id test.sh\n# BLOCK 5: CLOSING\n";                    // | || [A.4] T3_SH     ||
        let m = extract_metadata_with_rules(sh, MetadataFileKind::Shell, &rules);                                    // | || [A.4] T3_M      ||
        assert!(m.has_shebang_line1 && m.has_block1_banner && m.vault_geometry_errors.is_empty());                   // | || [A.4] T3_A1     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying scanner Proof Sheet and `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `metadata_scan_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_metadata_scan_sec4_emergence_proof_sheet_and_commit() {                                                  // | || [A.4] T4_FN     ||
        let ps = metadata_scan_proof_sheet(None);                                                                    // | || [A.4] T4_PS     ||
        let card = metadata_scan_flight_card(None, FrameworkGrain::StructuredJsonObject);                            // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_metadata_scan_ready());                                                                           // | || [A.4] T4_RD     ||
        assert_eq!(commit_metadata_scan_baton(&card), Ok(METADATA_SCAN_BATON_BIT));                                  // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MetadataScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `metadata/mod.rs` verify `scan.rs` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `metadata_scan_flight_card` and `is_metadata_scan_ready`.                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `metadata_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `metadata::scan` criteria once (`1x`) and synthesizes a 16B
 * [`MetadataScanProofSheet`].
 *
 * # Arguments
 * - `meta`: Optional [`ExtractedMetadata`] snapshot evaluated for Section 3 live triad status.
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MetadataScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 108` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `102` (`[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn metadata_scan_proof_sheet(meta: Option<&ExtractedMetadata>) -> MetadataScanProofSheet {                       // | || [A.5] FN_PS     ||
    let s1: i8 = if metadata_scan_static_proof() { 1 } else { -2 };                                                  // | || [A.5] PS_S1     ||
    let s2: i8 = if metadata_scan_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S30    ||
        meta.map_or(1, |m| eval_metadata_scan_status(m) as i8)                                                       // | || [A.5] PS_S31    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S32    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && METADATA_SCAN_SEALED == 1 { s3 } else { -2 };                              // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 == -2 { 108 } else if t4 == -1 { 102 } else { 0 };                                          // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (METADATA_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                          // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_E2     ||
    MetadataScanProofSheet {                                                                                         // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms headers, JSON blocks, JSONC beams, and shell shebangs scan accurately.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, multi-grain self-audit & 16B Proof Sheet.         : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x02`) `rust_audit.lib` bench releasing `0x02` baton strictly : || [A.6] ENGINE    ||
// ||   :   when all 4 framework grains scan cleanly with zero leaks (`no_leak=true`).                                  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `metadata_scan_flight_card` & `is_metadata_scan_ready`.                    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_metadata_scan_rail` & `project_metadata_scan_tryte5`.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `METADATA_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_metadata_scan` & `commit_metadata_scan_baton`.                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MetadataScanFlightCard` via 1x `metadata_scan_proof_sheet` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and exposes tag & fault telemetry.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `metadata_scan_flight_card` & `is_metadata_scan_ready` ([MIN/REQ]) ]------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MetadataScanFlightCard`] by evaluating [`metadata_scan_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * - `meta`: Optional Block 1 [`ExtractedMetadata`] snapshot (`None` for standby probe).
 * - `grain`: Active [`FrameworkGrain`] recorded into `grain_id`.
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MetadataScanFlightCard`] capturing tag count, fault count,
 * `grain_id`, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass synthesis avoiding double evaluation of Block 4 checks; saturates counts cleanly.
 *
 * # Diagnostic & DAR Codes
 * - Faulty scan -> `micro_si = -1` (`[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`)
 * - Self-audit halt -> `macro_cpi = -2`, `micro_si = -2` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn metadata_scan_flight_card(                                                                                    // | || [C.1] FN_FC     ||
    meta: Option<&ExtractedMetadata>, grain: FrameworkGrain,                                                         // | || [C.1] FC_A1     ||
) -> MetadataScanFlightCard {                                                                                        // | || [C.1] FC_SIG    ||
    let ps = metadata_scan_proof_sheet(meta);                                                                        // | || [C.1] FC_PS     ||
    let tags = meta.map_or(0, |m| u32::try_from(m.tags.len()).unwrap_or(u32::MAX));                                  // | || [C.1] FC_TG     ||
    let faults = meta.map_or(0, |m| {                                                                                // | || [C.1] FC_FL0    ||
        u32::try_from(m.vault_geometry_errors.len() + m.empty_tags.len()).unwrap_or(u32::MAX)                        // | || [C.1] FC_FL1    ||
    });                                                                                                              // | || [C.1] FC_FLE    ||
    MetadataScanFlightCard {                                                                                         // | || [C.1] FC_0      ||
        tag_count: tags, fault_count: faults, macro_cpi: if ps.validity > 0 { 1 } else { -2 },                       // | || [C.1] FC_1      ||
        micro_si: ps.t4_verdict, grain_id: grain as u8, reserved: 0,                                                 // | || [C.1] FC_2      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `metadata::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `metadata_scan_proof_sheet(None)` in standby mode).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-META-0108 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_metadata_scan_ready() -> bool {                                                                            // | || [C.1] FN_RD     ||
    metadata_scan_proof_sheet(None).earned_baton != 0                                                              // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MetadataScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps scanner telemetry uniform with Track 0 Tryte5 (`243..246`) and CPI-SI Double-Rail labels.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_metadata_scan_rail` & `project_metadata_scan_tryte5` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MetadataScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`, `0` -> `[I-META-0106 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_metadata_scan_rail(card: &MetadataScanFlightCard) -> &'static str {                             // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MetadataScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataScanFlightCard`].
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
pub const fn project_metadata_scan_tryte5(card: &MetadataScanFlightCard) -> u8 {                                     // | || [C.2] FN_T5     ||
    match card.micro_si { 1 => 246, 0 => 245, -1 => 244, _ => 243 }                                                // ==| || [C.2] T5_RET    ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `METADATA_SCAN_SEALED = 1` consumed by `verify.rs` & `mod.rs`.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Rung 6A without recursive runtime re-scans.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `verify.rs` `A.1`.                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `METADATA_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Rung-6A `metadata::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify scanner invariants; read by
 * `metadata::verify` and `metadata/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const METADATA_SCAN_SEALED: u32 = 1;                                                                           // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `METADATA_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when geometry faults or self-audit halt states are present.              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_metadata_scan` pure predicate gating `commit_metadata_scan_baton`.                      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_metadata_scan` & `commit_metadata_scan_baton` ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `fault_count == 0`, `macro_cpi > 0`, `micro_si >= 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_metadata_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` in [`commit_metadata_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_metadata_scan(card: &MetadataScanFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    card.fault_count == 0 && card.macro_cpi > 0 && card.micro_si >= 0 && card.reserved == 0                        // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_metadata_scan`] before releasing `METADATA_SCAN_BATON_BIT`
 * (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(METADATA_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` whenever [`can_commit_metadata_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-META-0108 | Tryte5 243/0xF3 Halt]` (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_metadata_scan_baton(                                                                             // | || [C.4] FN_CMT    ||
    card: &MetadataScanFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if can_commit_metadata_scan(card) { Ok(METADATA_SCAN_BATON_BIT) }                                                // | || [C.4] CMT_OK    ||
    else { Err("[E-META-0108] metadata::scan commit law refused baton release") }                                  // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the Block 1 header scanner cleanly across code, Shell, JSON, JSONC & docs.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes multi-grain extraction and shared Option A/Open-Border span inspectors.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x02`) leaf closing with 12B/16B PODs & ALGO-02 V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Block 1 hull, tags, JSON/JSONC/Shell scan & `0x02` baton clear cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean minimal Block 1 banner extracted awaiting STD vault enrichment.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Vault geometry drift, illegal JSON comment, or empty `@tag` caught.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower-leaf interlock or scanner self-audit trip stops fail-closed (`0108`).: || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Joshua 12:19 (open:WEB) [C25.75[-++0-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "the king of Madon, one; the king of Hazor, one;"                                                           : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
