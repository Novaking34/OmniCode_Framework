// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6E Closing Chamber Scanner         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/closing/scan.rs                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.closing.scan                              | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6E - Block 5 Multi-Grain Closing Span, Witness States, 3rd Key & Contract Scanner   | || [M.2] LAYER     ||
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
// || | @role          Scan Block 5 Closing Chambers (C.0..C.5), 4-State Witnesses, Shell/JSON/JSONC & Generic Seals    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6E Scanner Leaf)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass scan over Block 5 span across all 4 structural framework grains                 | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Closing Banner | IDEAL=C.0..C.5 + Witness | MAX=Full Multi-Grain Scan       | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: closing/mod.rs | below: closing/types, metadata, common, core, rules | out: verify.rs    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Scans C.0..C.5, 4-state witnesses, `"block_5_closing"` JSON, JSONC & Shell closing gates.     | || [M.6] INVAR 2   ||
// || |                3. Preserves exact Block 5 extraction semantics for all Track 0..7 languages & doc wireframes.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 32:44                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Men shall buy fields for money, and subscribe evidences, and seal them, and take witnesses in the land of  : || [Z:-1] KJV_TXT  ||
// ||   :    Benjamin..."                                                                                               : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 20:3                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "and cast him into the abyss, and shut it, and sealed it over him..."                                       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C81.92[0-0-+]] (Jeremiah 32:44) | [C127.180[+-+--]] (Revelation 20:3) dual-witness coords     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Subscribed evidences and witnesses seal every Block 5 closing chamber truthfully               : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ba4b045b4559b0a18d39d128:cbc1621dec7491e5a21ad4830e4a4a57d3ef3cdccfd889de      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads each file's Closing section to verify clear readiness exits, four witness      : || [M.8] HUMAN     ||
// ||   :     states, and a clean wrap-up contract across every file format.                                            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Scans `C.0..C.5`, `witness_proceed..witness_halt`, `@closing_contract`, pure   : || [M.8] INTERMED  ||
// ||   :     JSON `"block_5_closing"`, inside-root JSONC closing beams & Shell `main`/`exec` closing gates cleanly.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6E (`0x02`) scanner leaf decoupling Block 5 closing extraction   : || [M.8] ENGINE    ||
// ||   :     from coded DAR reporting (`verify.rs`) with 16B `ClosingScanProofSheet` verification.                     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Block 5 scanner scope, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Closing Scanner Imports & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports | O.3 Pins | O.4 Scan PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Block 5 Scanner Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-6E (`0x02`) multi-grain Block 5 Closing, T4 witness & contract scanner.      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping 4 grains & `DIAG_CLOS_0501..0506`.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports    : Strictly downward over `common`, `core`, `rules`, `meta`, `closing`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Pins      : Rev 5, baton `0x02` and canonical Rung-6E scanner leaf ID.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Scanner PODs        : `ClosingScanStatus`, 12B FlightCard & 16B `ClosingScanProofSheet`.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] DOC_STD   ||
// || | DOC: WHAT - Documents Rung-6E (`0x02`) Block 5 multi-grain scanner across Code, Shell, JSON, JSONC & Docs.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps C.0..C.5, 4-state witnesses, Commit Law & 3rd-key extraction decoupled from `verify.rs`.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` window (`<= 96` interior cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_HDR ||
// || | - - [ Group O.1.1.a: Tri-Audience Closing Scanner Overview & Four-Grain Extraction ] - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung-6E (`0x02`) multi-grain Block 5 Closing port, 4-state witness & `@closing_contract` scanner.
 *
 * # Four-Grain Block 5 Coverage
 * - `ClosedOptionAVault`: `143+1` Option A & transitional `140` Closing Frames across Code & Shell.
 * - `OpenTaggedBorder`: `100`-col `.adoc`, `.md`, and inside-root `//` `.jsonc` Closing spans.
 * - `StructuredJsonObject`: pure RFC-8259 commentless `"block_5_closing"` JSON objects.
 * - `GenericFiveBlockBanner`: lightweight `BLOCK 5:` / `@closing_contract` checks on plain text.
 *
 * # Diagnostic & DAR Codes Fed Downstream
 * - Missing Block 5 banner/key -> `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`
 * - Closing port, C.0 order, or JSON comment drift -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`
 * - `@closing_contract` contradiction -> `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`
 * - Block 1..4 leakage or Commit Law breach -> `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`
 * - Scanner self-audit failure -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits downward `common`, `core`, `rules`, `metadata`, and `closing::types` symbols strictly.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves acyclic Rung-6E layering (`types 0x01 -> scan 0x02 -> verify 0x04`) with zero crates.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports; zero glob imports and zero upward references.                               | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Common, Core, Rules, Metadata & Closing-Types Seams ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_MAP   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::auditors::framework::metadata::{                                                                          // | || [O.2] USE_MT0   ||
    JSON_OPEN_CEILING_COLS, METADATA_SEALED, MetadataFileKind, inspect_framed_image_span,                            // | || [O.2] USE_MT1   ||
    inspect_open_border_adoc_span, inspect_open_border_jsonc_span, inspect_open_border_md_span,                      // | || [O.2] USE_MT2   ||
};                                                                                                                   // | || [O.2] USE_MTE   ||
use crate::common::lex::{                                                                                            // | || [O.2] USE_LX0   ||
    has_c_call_token, has_rust_heap_alloc, strip_c_comments_on_line, strip_rust_comments_on_line,                    // | || [O.2] USE_LX1   ||
};                                                                                                                   // | || [O.2] USE_LXE   ||
use crate::common::paths::{                                                                                          // | || [O.2] USE_PT0   ||
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cmake_module_path,                                    // | || [O.2] USE_PT1   ||
};                                                                                                                   // | || [O.2] USE_PTE   ||
use crate::common::vault::{contains_z_compact, strip_metadata_line_decor};                                           // | || [O.2] USE_VLT   ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    SOVEREIGN_VAULT_COLS, audit_subsection_group_hierarchy, effective_adoc_max_line_cols,                            // | || [O.2] USE_CR1   ||
    find_closing_frame_span, find_open_border_adoc_span, find_open_border_md_span,                                   // | || [O.2] USE_CR2   ||
    is_block_banner_line,                                                                                            // | || [O.2] USE_CR2B  ||
    is_open_border_beam, is_supported_vault_width, is_tagged_open_border_adoc_open,                                  // | || [O.2] USE_CR3   ||
    is_tagged_open_border_adoc_seam, is_tagged_open_border_md_open, is_tagged_open_border_md_seam,                   // | || [O.2] USE_CR4   ||
    is_valid_schema_tier, split_class_and_subclass, strip_unquoted_hash, vault_pillar_idx_for_width,                 // | || [O.2] USE_CR5   ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_CR6   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use super::types::{CLOSING_TYPES_SEALED, ClosingContractProfile, closing_types_static_proof};                      // ==| || [O.2] USE_TY    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Scanner Revision & Baton Pins | Z=0 PINS ]---------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02` and canonical Rung-6E scanner module identifier.                     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup inside `closing/mod.rs`.                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` const assertions.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Scanner Module Identity, Revision & Baton Constants ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `CLOSING_SCAN_MODULE_ID`, `CLOSING_SCAN_REV` & `CLOSING_SCAN_BATON_BIT` ] - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Canonical dot-separated leaf identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.auditors.framework.closing.scan"`; guaranteed non-empty
 * and verified at compile time in Block 4 `A.1` (`closing_scan_static_proof`) and Block 5 `C.3`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier trips `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_ID    ||
pub const CLOSING_SCAN_MODULE_ID: &str =                                                                             // | || [O.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.auditors.framework.closing.scan";                                         // ==| || [PIN] MOD_ID    ||
/**
 * Interface revision pin for `closing::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` matching Block 1 `@rev` and asserted at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Any revision drift trips `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLOSING_SCAN_REV: u32 = 5;                                                                               // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `closing::scan` (`0x02`).
 *
 * # Value & Invariants
 * Bit `1` (`0x02`) of `CLOSING_FULL_MASK` (`0x01 | 0x02 | 0x04 == 0x07`), packed into the high
 * 16 bits of [`ClosingScanProofSheet::earned_baton`] and returned by [`commit_closing_scan_baton`].
 *
 * # Diagnostic & DAR Codes
 * Released on `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`; withheld on
 * `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` and `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const CLOSING_SCAN_BATON_BIT: u32 = 0x02;                                                                      // ==| || [PIN] BIT=0x02  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Scanner Quad-State Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]----------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ClosingScanStatus`, 12B `ClosingScanFlightCard` & 16B `ClosingScanProofSheet`.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes zero-heap closing room/witness telemetry and 1x proof baton `0x02` to `closing/mod.rs`.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Fixed `#[repr(C)]` PODs pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Scanner T4 Status, 12B Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `ClosingScanStatus`, `ClosingScanFlightCard` & `ClosingScanProofSheet` ] - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `closing::scan` Block 5 extraction (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Block 5 banner plus Closing Frame or `@closing_contract` extracted cleanly.
 * - `Await (0)`: clean minimal Block 5 banner extracted with zero faults.
 * - `Rollback (-1)`: missing banner, port drift, contradiction, or leakage detected.
 * - `Halt (-2)`: lower-leaf interlock or scanner self-audit failure.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`) matching Track 0 T4 quad-state discriminants.
 *
 * # Invariants
 * Monotone meet across `Halt (-2) < Rollback (-1) < Await (0) < Proceed (+1)`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `[Tryte5 246/0xF6 Proceed]` | `Await` -> `[Tryte5 245/0xF5 Await]`.
 * - `Rollback` -> `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`,
 *   `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`, `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`,
 *   or `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `Halt` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ClosingScanStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /**
     * Block 5 extracted cleanly with zero geometry, contract, or leakage faults (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Clean minimal Block 5 banner awaiting STD chambers or `@closing_contract` (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Missing Block 5 banner, port drift, contradiction, or leak caught (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Lower-leaf interlock or scanner self-audit failure (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `closing::scan` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `room_count`: count of `C.1..C.N` rooms extracted from Block 5.
 * - `fault_count`: total geometry, contradiction, leakage, and C++ exception/RTTI faults.
 * - `macro_cpi`: Macro CPI- rail clarity (`+1` clear, `-2` trip).
 * - `micro_si`: Micro -SI rail verdict (`+1/0/-1/-2`).
 * - `witness_count`: count (`0..=4`) of `witness_proceed..witness_halt` statements observed.
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero hidden padding):
 * `room_count (4B) + fault_count (4B) + macro_cpi (1B) + micro_si (1B) + witness_count (1B) +`
 * `reserved (1B) = 12B` (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * `reserved` is always `0`; `can_commit_closing_scan` requires `fault_count == 0`,
 * `macro_cpi > 0`, and `micro_si >= 0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_closing_scan_diag_tag` into `"CLEAR"`,
 * `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`, or `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ClosingScanFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Count of `C.1..C.N` rooms extracted from Block 5.
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub room_count: u32,                                                                                             // | || [POD] ROOMS     ||
    /**
     * Total geometry, contradiction, and leakage faults observed.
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
     * Count (`0..=4`) of `witness_proceed..witness_halt` statements observed.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub witness_count: u8,                                                                                           // | || [POD] WITS      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `closing::scan` Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * - `earned_baton`: packed baton word (`0x02 << 16` when valid and `t4_verdict >= 0`, else `0`).
 * - `criteria_mask`: 4-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass).
 * - `escalation_code`: DAR escalation subcode (`0`, `502`, or `506`).
 * - `sec1_verify..sec4_emerge`: individual Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity`: formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
 * - `soundness`: live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
 * - `t4_verdict`: monotone meet (`min`) across `sec1_verify..sec4_emerge`.
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero hidden padding; pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Interlocks downward on `CLOSING_TYPES_SEALED == 1` and locks `earned_baton` non-zero strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 0` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `escalation_code == 502` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 * - `escalation_code == 506` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ClosingScanProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`CLOSING_SCAN_BATON_BIT = 0x02` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `502` rollback, `506` halt).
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
     * Section 3 triad gate verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Reads each file's Block 5 shipping dock across code, Shell, JSON, JSONC & docs.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps C.0..C.5 room parsing, 4-state witness detection, Commit Law & 4-grain     : || [O.5] INTERMED  ||
// ||   :   `@closing_contract` honesty unified inside one scanner leaf cleanly beneath `closing::verify` (`0x04`).     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6E (`0x02`) zero-dep scanner leaf interlocking downward on         : || [O.5] ENGINE    ||
// ||   :   `closing::types` (`0x01`) and `metadata::scan` with fixed 12B/16B `#[repr(C)]` proof PODs.                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Multi-Grain Closing Scanner & Honesty     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Core Extractor | [B.2] Language & New Grains | [B.3] Honesty/Eval | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Scanner Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Core Extractor     : `extract_closing_profile_with_rules`, Closing Frame & JSON/JSONC scan.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Language & 4 Grains: C/Rust/Go/CMake/TOML/Slate/Frame/Tablet/Shell/JSON/JSONC port scanners. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Honesty & Eval     : `verify_closing_contract_consistency` + `eval_closing_scan_status`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Multi-Grain Block 5 Profile Extractor & Frame Geometry | Z=0 EXTRACT ]------------------------+ || [B.1] EXTRACT   ||
// || | DOC: WHAT - Extracts Block 5 `C.0..C.N` rooms, Closing Frame geometry, 4-state witnesses & contract honesty.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 16 file kinds and 4 grains behind one deterministic `ClosingContractProfile` pass.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Dispatches pure RFC-8259 JSON to `extract_json_closing`, else scans Block 5 span & checks honesty.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `extract_closing_profile_with_rules`, `extract_closing_profile_inner` & Geometry ([MIN/REQ]) ]----- | || [B.1.1] EXTRACT ||
// || | - - [ Group B.1.1.a: Main Extractor & Multi-Grain Frame Geometry ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Extracts Block 5 Closing rooms (`C.0..C.N`), Sovereign/Open-Border Closing Frame geometry,
 * 4-position `T4` switches, profiles, closing witnesses, and [`ClosingContractProfile`] honesty
 * signals across all 16 file formats and 4 structural grains.
 *
 * # Arguments
 * - `text`: Full UTF-8 source or document text to scan.
 * - `kind`: Classified [`MetadataFileKind`] governing four-grain Block 5 extraction.
 * - `rules`: Active [`RuleSet`] configuration governing widths, classes, and markers.
 *
 * # Returns
 * A populated [`ClosingContractProfile`] capturing rooms, geometry faults, witnesses, and
 * `@closing_contract` contradictions.
 *
 * # Panics & Invariants
 * Never panics; path-agnostic entrypoint delegating to `extract_closing_profile_inner` (`None`).
 *
 * # Diagnostic & DAR Codes
 * Populates profile fault vectors mapped downstream by `closing::verify` to:
 * - `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]` (missing Block 5 banner or JSON key).
 * - `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` (Closing Frame, `C.0` order, or JSON drift).
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` (`@closing_contract` contradiction).
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` (Block 1..4 leakage or Commit Law breach).
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` (unknown or conflicting Block 5 class/subclass).
 */                                                                                                                  // | || [B.1] DOC_EXT   ||
#[must_use]                                                                                                          // | || [B.1] MU_EXT    ||
pub fn extract_closing_profile_with_rules(                                                                           // | || [B.1] FN_EXT    ||
    text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                             // | || [B.1] EXT_A1    ||
) -> ClosingContractProfile {                                                                                        // | || [B.1] EXT_SIG   ||
    extract_closing_profile_inner(None, text, kind, rules)                                                         // ==| || [B.1] EXT_RET   ||
}                                                                                                                    // | || [B.1] FN_EXTE   ||
/**
 * Path-aware Block 5 extraction seam shared internally by `closing::verify`.
 *
 * # Arguments
 * - `path`: Optional filesystem path enabling manifest, CMake module, and C++ extension checks.
 * - `text`: Full UTF-8 file text to extract.
 * - `kind`: Classified [`MetadataFileKind`] selecting JSON, open-border, framed, or generic path.
 * - `rules`: Active [`RuleSet`] governing frame geometry, class lists, and flow markers.
 *
 * # Returns
 * A populated [`ClosingContractProfile`] ready for `closing::verify` tier grading.
 *
 * # Panics & Invariants
 * Never panics; locates the final `BLOCK 5:` banner (or JSON `"block_5_closing":` key), scans
 * pre-Block-5 context, audits `C.x.y` hierarchy, extracts Block 5 signals, and validates honesty.
 *
 * # Diagnostic & DAR Codes
 * Feeds `DIAG_CLOS_0501..0505` fault vectors downstream into `closing::verify`.
 */                                                                                                                  // | || [B.1] DOC_INN   ||
pub(crate) fn extract_closing_profile_inner(                                                                         // | || [B.1] FN_INN    ||
    path: Option<&Path>, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                        // | || [B.1] INN_A1    ||
) -> ClosingContractProfile {                                                                                        // | || [B.1] INN_SIG   ||
    let mut prof = ClosingContractProfile::default();                                                                // | || [B.1] INN_INIT  ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.1] INN_LNS   ||
    if kind == MetadataFileKind::Json {                                                                              // | || [B.1] INN_JS0   ||
        extract_json_closing(&lines, &mut prof);                                                                     // | || [B.1] INN_JS1   ||
        verify_closing_contract_consistency(kind, path, None, rules, &mut prof);                                     // | || [B.1] INN_JS2   ||
        return prof;                                                                                                 // | || [B.1] INN_JSR   ||
    }                                                                                                                // | || [B.1] INN_JSE   ||
    let Some(b5_idx) = lines.iter()                                                                                  // | || [B.1] INN_B5    ||
        .rposition(|l| is_block_banner_line(l, "BLOCK 5:")) else { return prof; };                                   // | || [B.1] INN_B5B   ||
    prof.has_block5_banner = true;                                                                                   // | || [B.1] INN_HB5   ||
    let b5_line = b5_idx + 1;                                                                                        // | || [B.1] INN_B5L   ||
    scan_closing_frame_geometry(&lines, text, b5_line, kind, rules, &mut prof);                                      // | || [B.1] INN_GEO   ||
    scan_pre_block5_context(&lines[..b5_idx], kind, rules.vault_cols, &mut prof);                                    // | || [B.1] INN_PRE   ||
    let cmake_mod = (kind == MetadataFileKind::Cmake)                                                                // | || [B.1] INN_CM    ||
        .then(|| path.map(is_cmake_module_path)).flatten();                                                          // | || [B.1] INN_CMB   ||
    let is_cpp = path.and_then(|p| p.extension()).and_then(|e| e.to_str()).is_some_and(|e| {                         // | || [B.1] INN_CP0   ||
        matches!(e.to_ascii_lowercase().as_str(), "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx")                       // | || [B.1] INN_CP1   ||
    });                                                                                                              // | || [B.1] INN_CPE   ||
    let slice = &lines[b5_idx..];                                                                                    // | || [B.1] INN_SL    ||
    let (h_subs, h_grps, h_errs) = audit_subsection_group_hierarchy('C', slice, b5_line);                            // | || [B.1] INN_HR    ||
    prof.subsections_found = h_subs;                                                                                 // | || [B.1] INN_HS    ||
    prof.groups_found = h_grps;                                                                                      // | || [B.1] INN_HG    ||
    prof.subroom_count = prof.subroom_count.max(prof.subsections_found.len());                                       // | || [B.1] INN_SR    ||
    prof.frame_geometry_errors.extend(h_errs);                                                                       // | || [B.1] INN_HE    ||
    scan_block5_slice(slice, b5_line, kind, is_cpp, rules, &mut prof);                                               // | || [B.1] INN_SC    ||
    verify_closing_contract_consistency(kind, path, cmake_mod, rules, &mut prof);                                    // | || [B.1] INN_VR    ||
    prof                                                                                                           // ==| || [B.1] INN_RET   ||
}                                                                                                                    // | || [B.1] FN_INNE   ||
/**
 * Inspects Block 5 Closing Frame or Open-Border geometry across JSONC, framed code/schema,
 * AsciiDoc, and Markdown files.
 *
 * # Arguments
 * - `lines`: All source lines of the file.
 * - `text`: Full UTF-8 source text for span search.
 * - `b5_line`: 1-based line number of the `BLOCK 5:` banner.
 * - `kind`: Classified [`MetadataFileKind`] selecting the border inspector.
 * - `rules`: Active [`RuleSet`] providing vault and open-border column ceilings.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with frame flags, width, and faults.
 *
 * # Returns
 * `()`; populates `has_140_frame`, `is_open_border_doc`, `detected_vault_cols`, and
 * `frame_geometry_errors`.
 *
 * # Panics & Invariants
 * Never panics; uses saturating index arithmetic and skips non-vaulted `Generic` files cleanly.
 *
 * # Diagnostic & DAR Codes
 * Appends geometry faults routed downstream to `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.1] DOC_CFG   ||
fn scan_closing_frame_geometry(                                                                                      // | || [B.1] FN_CFG    ||
    lines: &[&str], text: &str, b5_line: usize, kind: MetadataFileKind, rules: &RuleSet,                             // | || [B.1] CFG_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.1] CFG_A2    ||
) {                                                                                                                  // | || [B.1] CFG_SIG   ||
    if kind == MetadataFileKind::Jsonc {                                                                             // | || [B.1] CFG_JC0   ||
        let b5_idx = b5_line.saturating_sub(1);                                                                      // | || [B.1] CFG_JC1   ||
        if let Some(end_rel) = lines[b5_idx..].iter()                                                                // | || [B.1] CFG_JC2   ||
            .position(|l| l.contains("end::block-5-closing[]"))                                                      // | || [B.1] CFG_JC2B  ||
        {                                                                                                            // | || [B.1] CFG_JC2C  ||
            let span = &lines[b5_idx..=b5_idx + end_rel];                                                            // | || [B.1] CFG_JC3   ||
            prof.has_140_frame = true; prof.is_open_border_doc = true;                                               // | || [B.1] CFG_JC4   ||
            prof.observed_jsonc_open_border = true;                                                                  // | || [B.1] CFG_JC4B  ||
            prof.detected_vault_cols = JSON_OPEN_CEILING_COLS;                                                       // | || [B.1] CFG_JC5   ||
            prof.frame_geometry_errors = inspect_open_border_jsonc_span(                                             // | || [B.1] CFG_JC6   ||
                span, b5_line, "BLOCK 5 (Closing Frame)", JSON_OPEN_CEILING_COLS);                                   // | || [B.1] CFG_JC7   ||
        } else if lines.get(b5_idx).is_some_and(|l| l.contains("tag::block-5-closing[]")) {                          // | || [B.1] CFG_JC8   ||
            prof.has_140_frame = true; prof.is_open_border_doc = true;                                               // | || [B.1] CFG_JC9   ||
            prof.observed_jsonc_open_border = true;                                                                  // | || [B.1] CFG_JC9B  ||
            prof.frame_geometry_errors.push((b5_line, concat!(                                                       // | || [B.1] CFG_JCA   ||
                "Block 5 JSONC Closing opens without closing ",                                                      // | || [B.1] CFG_JCB   ||
                "`// ===...=== end::block-5-closing[]` floor").into()));                                             // | || [B.1] CFG_JCB2  ||
        }                                                                                                            // | || [B.1] CFG_JCE   ||
        return;                                                                                                      // | || [B.1] CFG_JCR   ||
    }                                                                                                                // | || [B.1] CFG_JCF   ||
    if matches!(kind, MetadataFileKind::Yaml | MetadataFileKind::Modelfile) {                                        // | || [B.1] CFG_HO0   ||
        let b5_idx = b5_line.saturating_sub(1);                                                                      // | || [B.1] CFG_HO1   ||
        let ceil = if kind == MetadataFileKind::Yaml { rules.yaml_max_line_cols }                                    // | || [B.1] CFG_HO2   ||
            else { rules.modelfile_max_line_cols };                                                                  // | || [B.1] CFG_HO3   ||
        if let Some(end_rel) = lines[b5_idx..].iter()                                                                // | || [B.1] CFG_HO4   ||
            .position(|l| l.contains("end::block-5-closing[]"))                                                      // | || [B.1] CFG_HO5   ||
        {                                                                                                            // | || [B.1] CFG_HO6   ||
            let span = &lines[b5_idx..=b5_idx + end_rel];                                                            // | || [B.1] CFG_HO7   ||
            prof.has_140_frame = true; prof.is_open_border_doc = true;                                               // | || [B.1] CFG_HO8   ||
            prof.detected_vault_cols = ceil;                                                                         // | || [B.1] CFG_HO9   ||
            prof.frame_geometry_errors =                                                                             // | || [B.1] CFG_HOA   ||
                crate::auditors::framework::metadata::scan::inspect_open_border_hash_span(                           // | || [B.1] CFG_HOB   ||
                    span, b5_line, "BLOCK 5 (Closing Frame)", ceil,                                                  // | || [B.1] CFG_HOC   ||
                );                                                                                                   // | || [B.1] CFG_HOD   ||
        }                                                                                                            // | || [B.1] CFG_HOE   ||
        return;                                                                                                      // | || [B.1] CFG_HOR   ||
    }                                                                                                                // | || [B.1] CFG_HOF   ||
    if !kind.supports_vault_140() { return; }                                                                        // | || [B.1] CFG_SK    ||
    let total = lines.len();                                                                                         // | || [B.1] CFG_TL    ||
    if let Some((s, e)) = find_closing_frame_span(                                                                   // | || [B.1] CFG_F0    ||
        text, b5_line, total, rules.max_line_cols, rules.vault_cols)                                                 // | || [B.1] CFG_F0B   ||
    {                                                                                                                // | || [B.1] CFG_F0C   ||
        prof.has_140_frame = true;                                                                                   // | || [B.1] CFG_F1    ||
        let span = &lines[s.saturating_sub(1)..e.min(total)];                                                        // | || [B.1] CFG_F2    ||
        prof.detected_vault_cols = span.first().copied().map_or(rules.vault_cols, str::len);                         // | || [B.1] CFG_F3    ||
        prof.frame_geometry_errors = inspect_framed_image_span(span, s, "BLOCK 5 (Closing Frame)",                   // | || [B.1] CFG_F4    ||
            matches!(kind, MetadataFileKind::Frame | MetadataFileKind::Tablet), rules);                              // | || [B.1] CFG_F5    ||
    } else if kind == MetadataFileKind::Adoc {                                                                       // | || [B.1] CFG_AD0   ||
        if let Some((s, e)) = find_open_border_adoc_span(lines, b5_line, total.saturating_add(1),                    // | || [B.1] CFG_AD1   ||
            rules.adoc_ceiling_cols)                                                                                 // | || [B.1] CFG_AD2   ||
        {                                                                                                            // | || [B.1] CFG_AD3   ||
            prof.has_140_frame = true;                                                                               // | || [B.1] CFG_AD4   ||
            let span = &lines[s.saturating_sub(1)..e.min(total)];                                                    // | || [B.1] CFG_AD5   ||
            prof.detected_vault_cols = span.first().copied()                                                         // | || [B.1] CFG_AD6   ||
                .map_or(rules.adoc_ceiling_cols, str::len);                                                          // | || [B.1] CFG_AD6B  ||
            prof.is_open_border_doc = is_tagged_open_border_adoc_open(lines[s.saturating_sub(1)],                    // | || [B.1] CFG_AD7   ||
                rules.adoc_ceiling_cols);                                                                            // | || [B.1] CFG_AD8   ||
            let max_c = if prof.is_open_border_doc { rules.adoc_max_line_cols }                                      // | || [B.1] CFG_AD9   ||
                else { effective_adoc_max_line_cols(text, rules) };                                                  // | || [B.1] CFG_ADA   ||
            prof.frame_geometry_errors = inspect_open_border_adoc_span(                                              // | || [B.1] CFG_ADB   ||
                span, s, "BLOCK 5 (Closing Frame)", rules.adoc_ceiling_cols, max_c);                                 // | || [B.1] CFG_ADC   ||
        } else {                                                                                                     // | || [B.1] CFG_ADD   ||
            let lo = b5_line.saturating_sub(2); let hi = (b5_line + 1).min(total);                                   // | || [B.1] CFG_ADE   ||
            if let Some((idx, _)) = lines.iter().enumerate().take(hi).skip(lo)                                       // | || [B.1] CFG_ADF   ||
                .find(|(_, l)| is_open_border_beam(l, rules.adoc_ceiling_cols))                                      // | || [B.1] CFG_ADG   ||
            {                                                                                                        // | || [B.1] CFG_ADH   ||
                prof.has_140_frame = true;                                                                           // | || [B.1] CFG_ADI   ||
                prof.frame_geometry_errors.push((idx + 1,                                                            // | || [B.1] CFG_ADJ   ||
                    "Block 5 Open-Border Closing opens without closing `===...===` floor".into()));                  // | || [B.1] CFG_ADK   ||
            }                                                                                                        // | || [B.1] CFG_ADL   ||
        }                                                                                                            // | || [B.1] CFG_ADM   ||
    } else if kind == MetadataFileKind::Md {                                                                         // | || [B.1] CFG_MD0   ||
        if let Some((s, e)) = find_open_border_md_span(lines, b5_line, total.saturating_add(1),                      // | || [B.1] CFG_MD1   ||
            rules.md_ceiling_cols)                                                                                   // | || [B.1] CFG_MD2   ||
        {                                                                                                            // | || [B.1] CFG_MD3   ||
            prof.has_140_frame = true; prof.is_open_border_doc = true;                                               // | || [B.1] CFG_MD4   ||
            let span = &lines[s.saturating_sub(1)..e.min(total)];                                                    // | || [B.1] CFG_MD5   ||
            prof.detected_vault_cols = span.first().copied()                                                         // | || [B.1] CFG_MD6   ||
                .map_or(rules.md_ceiling_cols, str::len);                                                            // | || [B.1] CFG_MD6B  ||
            prof.frame_geometry_errors = inspect_open_border_md_span(                                                // | || [B.1] CFG_MD7   ||
                span, s, "BLOCK 5 (Closing Frame)", rules.md_ceiling_cols, rules.md_max_line_cols);                  // | || [B.1] CFG_MD8   ||
        } else if b5_line >= 1 && b5_line <= total                                                                   // | || [B.1] CFG_MD9   ||
            && is_tagged_open_border_md_open(lines[b5_line - 1], rules.md_ceiling_cols)                              // | || [B.1] CFG_MDA   ||
        {                                                                                                            // | || [B.1] CFG_MDB   ||
            prof.has_140_frame = true; prof.is_open_border_doc = true;                                               // | || [B.1] CFG_MDC   ||
            prof.frame_geometry_errors.push((b5_line,                                                                // | || [B.1] CFG_MDD   ||
                "Block 5 Open-Border Closing opens without closing HTML floor".into()));                             // | || [B.1] CFG_MDE   ||
        }                                                                                                            // | || [B.1] CFG_MDF   ||
    }                                                                                                                // | || [B.1] CFG_END   ||
}                                                                                                                    // | || [B.1] FN_CFGE   ||
/**
 * Scans lines preceding Block 5 for skeleton markers and the Block 4 `t4_verdict` proof anchor.
 *
 * # Arguments
 * - `pre`: Slice of file lines strictly preceding `BLOCK 5:`.
 * - `kind`: Classified [`MetadataFileKind`] governing active-line extraction in Block 4.
 * - `vault_cols`: Configured Option A vault width for comment-rail stripping.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving `has_skeleton_marker` and
 *   `block4_t4_verdict`.
 *
 * # Returns
 * `()`; updates `prof` in place.
 *
 * # Panics & Invariants
 * Never panics; reads strictly from `pre` without mutating or reallocating input lines.
 *
 * # Diagnostic & DAR Codes
 * Supplies Block 4 `t4_verdict` for Commit Law cross-checks under
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_PRE   ||
fn scan_pre_block5_context(                                                                                          // | || [B.1] FN_PRE    ||
    pre: &[&str], kind: MetadataFileKind, vault_cols: usize, prof: &mut ClosingContractProfile,                      // | || [B.1] PRE_A1    ||
) {                                                                                                                  // | || [B.1] PRE_SIG   ||
    if pre.iter().any(|l| {                                                                                          // | || [B.1] PRE_SK0   ||
        let lw = l.to_ascii_lowercase();                                                                             // | || [B.1] PRE_SK1   ||
        (lw.contains("@archetype") && lw.contains("skeleton")) || lw.contains("@closing_skeleton")                   // | || [B.1] PRE_SK2   ||
    }) { prof.has_skeleton_marker = true; }                                                                          // | || [B.1] PRE_SKE   ||
    if let Some(b4_idx) = pre.iter().rposition(|l| is_block_banner_line(l, "BLOCK 4:")) {                            // | || [B.1] PRE_B40   ||
        for &raw in &pre[b4_idx..] {                                                                                 // | || [B.1] PRE_B41   ||
            if let Some(act) = extract_active_closing_line(raw, kind)                                                // | || [B.1] PRE_B42   ||
                && let Some((lhs, rhs)) = split_closing_kv(act) && lhs == "t4_verdict"                               // | || [B.1] PRE_B43   ||
            {                                                                                                        // | || [B.1] PRE_B44   ||
                let val = rhs.trim().trim_matches('"').to_string();                                                  // | || [B.1] PRE_B45   ||
                if !val.is_empty() { prof.block4_t4_verdict = Some(val); }                                           // | || [B.1] PRE_B46   ||
            } else if prof.block4_t4_verdict.is_none() {                                                             // | || [B.1] PRE_B47   ||
                let cl = strip_metadata_line_decor(raw, vault_cols);                                                 // | || [B.1] PRE_B48   ||
                if (cl.contains("PROOF_SHEET") || cl.contains("T4_VERDICT"))                                         // | || [B.1] PRE_B49   ||
                    && let Some(val) = extract_comment_kv(&cl, "T4_VERDICT")                                         // | || [B.1] PRE_B4A   ||
                { prof.block4_t4_verdict = Some(val); }                                                              // | || [B.1] PRE_B4B   ||
            }                                                                                                        // | || [B.1] PRE_B4C   ||
        }                                                                                                            // | || [B.1] PRE_B4D   ||
    }                                                                                                                // | || [B.1] PRE_B4E   ||
}                                                                                                                    // | || [B.1] FN_PREE   ||
/**
 * Extracts structured `"block_5_closing"` rooms, witnesses, T4 exits, and `closing_contract`
 * fields from pure RFC-8259 commentless JSON files.
 *
 * # Arguments
 * - `lines`: All lines of the JSON document.
 * - `prof`: Mutable [`ClosingContractProfile`] populated with JSON Block 5 findings.
 *
 * # Returns
 * `()`; returns early with `has_block5_banner == false` if `"block_5_closing":` is absent.
 *
 * # Panics & Invariants
 * Never panics; tracks brace depth deterministically and rejects illegal `//`, slash-star, or
 * `#` comment lines inside pure JSON.
 *
 * # Diagnostic & DAR Codes
 * - Missing key -> `[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`.
 * - Illegal JSON comment syntax -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.1] DOC_EJC   ||
fn extract_json_closing(lines: &[&str], prof: &mut ClosingContractProfile) {                                         // | || [B.1] FN_EJC    ||
    let Some(start) = lines.iter()                                                                                   // | || [B.1] EJC_ST    ||
        .position(|l| l.contains("\"block_5_closing\":")) else { return; };                                          // | || [B.1] EJC_STB   ||
    prof.has_block5_banner = true; prof.is_structured_json = true;                                                   // | || [B.1] EJC_FL    ||
    prof.detected_vault_cols = JSON_OPEN_CEILING_COLS;                                                               // | || [B.1] EJC_COL   ||
    let mut depth: i32 = 0; let mut started = false;                                                                 // | || [B.1] EJC_VAR   ||
    let mut in_contract = false; let mut has_doc = false;                                                            // | || [B.1] EJC_VAR2  ||
    for (idx, &raw) in lines.iter().enumerate().skip(start) {                                                        // | || [B.1] EJC_LP    ||
        let ln = idx + 1; let tr = raw.trim(); let low = tr.to_ascii_lowercase();                                    // | || [B.1] EJC_TR    ||
        if tr.starts_with("//") || tr.starts_with("/*") || tr.starts_with('#') {                                     // | || [B.1] EJC_CM0   ||
            prof.frame_geometry_errors.push((ln, concat!(                                                            // | || [B.1] EJC_CM1   ||
                "Pure RFC-8259 JSON Block 5 forbids comment syntax; ",                                               // | || [B.1] EJC_CM2   ||
                "use `_doc` keys or `.jsonc`").into()));                                                             // | || [B.1] EJC_CM2B  ||
        }                                                                                                            // | || [B.1] EJC_CME   ||
        if tr.contains("\"_doc\"") { has_doc = true; }                                                               // | || [B.1] EJC_K0    ||
        if tr.contains("\"c0_closing_ledger\"") { prof.has_closing_map = true; }                                     // | || [B.1] EJC_K1    ||
        if tr.contains("\"c1_readiness\"") {                                                                         // | || [B.1] EJC_K2    ||
            prof.rooms_found.push("C.1".into()); prof.room_numbers.push(1);                                          // | || [B.1] EJC_K2B   ||
        }                                                                                                            // | || [B.1] EJC_K2E   ||
        if tr.contains("\"c2_quad_state_verdicts\"") {                                                               // | || [B.1] EJC_K3A   ||
            prof.rooms_found.push("C.2".into()); prof.room_numbers.push(2);                                          // | || [B.1] EJC_K3B   ||
        }                                                                                                            // | || [B.1] EJC_K3E   ||
        if tr.contains("\"c3_earned_baton\"") {                                                                      // | || [B.1] EJC_K4    ||
            prof.rooms_found.push("C.3".into()); prof.room_numbers.push(3);                                          // | || [B.1] EJC_K4B   ||
        }                                                                                                            // | || [B.1] EJC_K4E   ||
        if tr.contains("\"c4_commit_gate\"") {                                                                       // | || [B.1] EJC_K5    ||
            prof.rooms_found.push("C.4".into()); prof.room_numbers.push(4);                                          // | || [B.1] EJC_K5B   ||
        }                                                                                                            // | || [B.1] EJC_K5E   ||
        if tr.contains("\"c5_triadic_witness\"") {                                                                   // | || [B.1] EJC_K6    ||
            prof.rooms_found.push("C.5".into()); prof.room_numbers.push(5);                                          // | || [B.1] EJC_K6B   ||
        }                                                                                                            // | || [B.1] EJC_K6E   ||
        if tr.contains("\"proof_bound\"") || tr.contains("block_4_audit") {                                          // | || [B.1] EJC_PB    ||
            prof.has_proof_sheet_binding = true;                                                                     // | || [B.1] EJC_PB2   ||
        }                                                                                                            // | || [B.1] EJC_PBE   ||
        if low.contains("witness_proceed") { prof.observed_witness_states.insert("proceed"); }                       // | || [B.1] EJC_W1    ||
        if low.contains("witness_await") { prof.observed_witness_states.insert("await"); }                           // | || [B.1] EJC_W2    ||
        if low.contains("witness_rollback") { prof.observed_witness_states.insert("rollback"); }                     // | || [B.1] EJC_W3    ||
        if low.contains("witness_halt") { prof.observed_witness_states.insert("halt"); }                             // | || [B.1] EJC_W4    ||
        if low.contains("scripture_third_key") { prof.has_third_key = true; }                                        // | || [B.1] EJC_3K    ||
        collect_t4_position_tokens(&tr.to_ascii_uppercase(), &mut prof.observed_t4_positions);                       // | || [B.1] EJC_T4    ||
        if tr.contains("\"closing_contract\"") {                                                                     // | || [B.1] EJC_CT0   ||
            if let Some(op) = tr.find('{') && let Some(cl) = tr[op + 1..].find('}') {                                // | || [B.1] EJC_CT1   ||
                for part in tr[op + 1..op + 1 + cl].split(',') {                                                     // | || [B.1] EJC_CT2   ||
                    if let Some((k, v)) = parse_json_kv_line(part.trim()) {                                          // | || [B.1] EJC_CT3   ||
                        if k == "t4_state" {                                                                         // | || [B.1] EJC_CT4   ||
                            prof.observed_t4_state = Some(v.to_ascii_uppercase());                                   // | || [B.1] EJC_CT4B  ||
                        }                                                                                            // | || [B.1] EJC_CT4E  ||
                        prof.declared_contract.insert(k, v);                                                         // | || [B.1] EJC_CT5   ||
                    }                                                                                                // | || [B.1] EJC_CT6   ||
                }                                                                                                    // | || [B.1] EJC_CT7   ||
            } else { in_contract = true; }                                                                           // | || [B.1] EJC_CT8   ||
        } else if in_contract {                                                                                      // | || [B.1] EJC_IN0   ||
            if tr.starts_with('}') { in_contract = false; }                                                          // | || [B.1] EJC_IN1   ||
            else if let Some((k, v)) = parse_json_kv_line(tr) {                                                      // | || [B.1] EJC_IN2   ||
                if k == "t4_state" { prof.observed_t4_state = Some(v.to_ascii_uppercase()); }                        // | || [B.1] EJC_IN3   ||
                prof.declared_contract.insert(k, v);                                                                 // | || [B.1] EJC_IN4   ||
            }                                                                                                        // | || [B.1] EJC_IN5   ||
        }                                                                                                            // | || [B.1] EJC_INE   ||
        for ch in raw.chars() {                                                                                      // | || [B.1] EJC_BR    ||
            if ch == '{' { depth += 1; started = true; } else if ch == '}' { depth -= 1; }                           // | || [B.1] EJC_BR1   ||
        }                                                                                                            // | || [B.1] EJC_BRE   ||
        if started && depth <= 0 { break; }                                                                          // | || [B.1] EJC_BK    ||
    }                                                                                                                // | || [B.1] EJC_LPE   ||
    prof.has_content = !prof.rooms_found.is_empty() || !prof.observed_witness_states.is_empty();                     // | || [B.1] EJC_HC    ||
    prof.has_flow_gate = prof.has_closing_map;                                                                       // | || [B.1] EJC_FG    ||
    if has_doc && prof.has_content { prof.has_dual_audience = true; prof.has_tri_audience = true; }                  // | || [B.1] EJC_AU    ||
}                                                                                                                    // | || [B.1] FN_EJCE   ||
/**
 * Parses a single flat JSON `"key": value` property line into normalized lowercase key and string
 * value, rejecting nested objects or arrays.
 *
 * # Arguments
 * - `tr`: Trimmed single JSON line or comma-separated inline property fragment.
 *
 * # Returns
 * `Some((key, value))` for scalar string/number/boolean properties, or `None` when malformed or
 * composite (`{` / `[`).
 *
 * # Panics & Invariants
 * Never panics; allocates only for non-empty scalar key-value pairs.
 *
 * # Diagnostic & DAR Codes
 * Pure parser helper feeding `closing_contract` honesty checks (`[Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.1] DOC_PJKV  ||
fn parse_json_kv_line(tr: &str) -> Option<(String, String)> {                                                        // | || [B.1] FN_PJKV   ||
    let (lhs, rhs) = tr.split_once(':')?;                                                                            // | || [B.1] PJKV_SP   ||
    let k = lhs.trim().trim_matches('"').to_ascii_lowercase();                                                       // | || [B.1] PJKV_K    ||
    let v = rhs.trim().trim_end_matches(',').trim().trim_matches('"').to_string();                                   // | || [B.1] PJKV_V    ||
    if k.is_empty() || v.is_empty() || v.starts_with('{') || v.starts_with('[') {                                    // | || [B.1] PJKV_R    ||
        None                                                                                                         // | || [B.1] PJKV_RN   ||
    } else { Some((k, v)) }                                                                                          // | || [B.1] PJKV_RS   ||
}                                                                                                                    // | || [B.1] FN_PJKVE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Block 5 Slice, Language & New-Grain Scanners | Z=0 SCAN ]-----------------------------------+ || [B.2] SCAN      ||
// || | DOC: WHAT - Scans C.0..C.N rooms, 4 T4 switches, witness states, profiles, Shell/JSONC/C/Rust/Go port code.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Captures 100% of original Block 5 extraction rules plus Shell closing gates & JSONC `//` beams.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single linear pass across Block 5 slice with zero upward dependencies and clean helper factoring.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Block 5 Room, Witness & Language Line Scanners ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_block5_slice`, `inspect_*_block5_line` & `detect_closing_room_and_markers` ] - - -   | || [GRP] B.2.1.a   ||
/**
 * Per-line lexical accumulator tracking C/C++ Block 5 guard closure, probes, and safety checks.
 *
 * # Fields
 * - `in_blk`: whether a C block comment spans across the current line boundary.
 * - `saw_cpp_guard`: whether `#ifdef __cplusplus` appeared inside Block 5.
 * - `saw_close_brace`: whether a closing `}` for `extern "C"` appeared inside Block 5.
 * - `brace_opens`: count of `{` tokens observed outside string/char literals.
 * - `brace_closes`: count of `}` tokens observed outside string/char literals.
 * - `saw_ready_fn`: whether an `is_ready(` or `_is_ready(` probe was observed.
 * - `saw_flight_card`: whether a `flight_card(` or `FlightCard` symbol was observed.
 * - `saw_cpp_module_id`: whether a C++ `constexpr` module-ID constant was observed.
 * - `saw_raw_null`: whether raw `NULL` appeared in active Block 5 C/C++ code.
 * - `saw_cpp_bad`: whether C++ exceptions or RTTI (`throw`/`try`/`catch`/`dynamic_cast`/`typeid`)
 *   appeared inside Block 5.
 *
 * # Invariants
 * Initialized via `Default::default()` at the start of `scan_block5_slice` and rolled into
 * [`ClosingContractProfile`] at slice completion.
 *
 * # Diagnostic & DAR Codes
 * Feeds `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` and
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` C/C++ honesty checks.
 */                                                                                                                  // | || [B.2] DOC_CS    ||
#[derive(Default)]                                                                                                   // | || [B.2] CS_DRV    ||
struct CBlock5State {                                                                                                // | || [B.2] CS_DEF    ||
    /**
     * Multi-line C block-comment continuation state across consecutive Block 5 lines.
     */                                                                                                              // | || [B.2] CS_D1     ||
    in_blk: bool,                                                                                                    // | || [B.2] CS_F1A    ||
    /**
     * Set when `__cplusplus` guard closure appears inside Block 5.
     */                                                                                                              // | || [B.2] CS_D2     ||
    saw_cpp_guard: bool,                                                                                             // | || [B.2] CS_F1B    ||
    /**
     * Set when an `extern "C"` closing brace line appears inside Block 5.
     */                                                                                                              // | || [B.2] CS_D3     ||
    saw_close_brace: bool,                                                                                           // | || [B.2] CS_F1C    ||
    /**
     * Count of unquoted `{` braces observed in active C/C++ Block 5 code.
     */                                                                                                              // | || [B.2] CS_D4     ||
    brace_opens: usize,                                                                                              // | || [B.2] CS_F1D    ||
    /**
     * Count of unquoted `}` braces observed in active C/C++ Block 5 code.
     */                                                                                                              // | || [B.2] CS_D5     ||
    brace_closes: usize,                                                                                             // | || [B.2] CS_F2A    ||
    /**
     * Set when an `is_ready(` or `_is_ready(` readiness probe appears in Block 5.
     */                                                                                                              // | || [B.2] CS_D6     ||
    saw_ready_fn: bool,                                                                                              // | || [B.2] CS_F2B    ||
    /**
     * Set when `flight_card(` or `FlightCard` synthesis appears in Block 5.
     */                                                                                                              // | || [B.2] CS_D7     ||
    saw_flight_card: bool,                                                                                           // | || [B.2] CS_F2C    ||
    /**
     * Set when a `constexpr` C++ module identifier constant appears in Block 5.
     */                                                                                                              // | || [B.2] CS_D8     ||
    saw_cpp_module_id: bool,                                                                                         // | || [B.2] CS_F3A    ||
    /**
     * Set when raw `NULL` appears in active Block 5 C/C++ code (`omni_null=true` tripwire).
     */                                                                                                              // | || [B.2] CS_D9     ||
    saw_raw_null: bool,                                                                                              // | || [B.2] CS_F3B    ||
    /**
     * Set when C++ exceptions or RTTI tokens appear in Block 5 (`-fno-exceptions/-fno-rtti`).
     */                                                                                                              // | || [B.2] CS_D10    ||
    saw_cpp_bad: bool,                                                                                               // | || [B.2] CS_F3C    ||
}                                                                                                                    // | || [B.2] CS_END    ||
/**
 * Per-line lexical accumulator tracking Rust Block 5 readiness probes, Flight Cards, and leaks.
 *
 * # Fields
 * - `block_depth`: nested Rust block-comment depth carried across lines.
 * - `saw_ready_fn`: whether `fn is_*_ready(` appeared in active Rust Block 5 code.
 * - `saw_status_fn`: whether `fn *_status(` appeared in active Rust Block 5 code.
 * - `saw_fc`: whether `flight_card(` or `FlightCard` appeared in active Rust Block 5 code.
 * - `saw_lk`: whether upstream Block 4 test macros or static assertions leaked into Block 5.
 *
 * # Invariants
 * Initialized via `Default::default()` per file scan and folded into [`ClosingContractProfile`].
 *
 * # Diagnostic & DAR Codes
 * Feeds `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` and
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_RS    ||
#[derive(Default)]                                                                                                   // | || [B.2] RS_DRV    ||
struct RustBlock5State {                                                                                             // | || [B.2] RS_DEF    ||
    /**
     * Nested Rust block-comment depth tracked across consecutive Block 5 lines.
     */                                                                                                              // | || [B.2] RS_D1     ||
    block_depth: usize,                                                                                              // | || [B.2] RS_F1A    ||
    /**
     * Set when a `fn is_*_ready(` readiness probe appears in Block 5.
     */                                                                                                              // | || [B.2] RS_D2     ||
    saw_ready_fn: bool,                                                                                              // | || [B.2] RS_F1B    ||
    /**
     * Set when a `fn *_status(` status telemetry function appears in Block 5.
     */                                                                                                              // | || [B.2] RS_D3     ||
    saw_status_fn: bool,                                                                                             // | || [B.2] RS_F1C    ||
    /**
     * Set when `flight_card(` or `FlightCard` synthesis appears in Block 5.
     */                                                                                                              // | || [B.2] RS_D4     ||
    saw_fc: bool,                                                                                                    // | || [B.2] RS_F1D    ||
    /**
     * Set when Block 4 test attributes or compile-time static assertions leak into Block 5.
     */                                                                                                              // | || [B.2] RS_D5     ||
    saw_lk: bool,                                                                                                    // | || [B.2] RS_F1E    ||
}                                                                                                                    // | || [B.2] RS_END    ||
/**
 * Per-line lexical accumulator tracking Go Block 5 readiness probes, Flight Cards, and leaks.
 *
 * # Fields
 * - `in_blk`: whether a Go block comment spans across the current line boundary.
 * - `saw_ready_fn`: whether `func Is*Ready(` or `func is*Ready(` appeared in Block 5.
 * - `saw_status_fn`: whether `func *Status(` appeared in Block 5.
 * - `saw_fc`: whether `FlightCard` or `flightCard(` appeared in Block 5.
 * - `saw_lk`: whether `func Test*` or `func Benchmark*` leaked into Block 5.
 *
 * # Invariants
 * Initialized via `Default::default()` per file scan and folded into [`ClosingContractProfile`].
 *
 * # Diagnostic & DAR Codes
 * Feeds `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` and
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_GS    ||
#[derive(Default)]                                                                                                   // | || [B.2] GS_DRV    ||
struct GoBlock5State {                                                                                               // | || [B.2] GS_DEF    ||
    /**
     * Multi-line Go block-comment continuation state across consecutive Block 5 lines.
     */                                                                                                              // | || [B.2] GS_D1     ||
    in_blk: bool,                                                                                                    // | || [B.2] GS_F1A    ||
    /**
     * Set when a Go `Is*Ready(` / `is*Ready(` readiness probe appears in Block 5.
     */                                                                                                              // | || [B.2] GS_D2     ||
    saw_ready_fn: bool,                                                                                              // | || [B.2] GS_F1B    ||
    /**
     * Set when a Go `*Status(` status function appears in Block 5.
     */                                                                                                              // | || [B.2] GS_D3     ||
    saw_status_fn: bool,                                                                                             // | || [B.2] GS_F1C    ||
    /**
     * Set when `FlightCard` or `flightCard(` synthesis appears in Block 5.
     */                                                                                                              // | || [B.2] GS_D4     ||
    saw_fc: bool,                                                                                                    // | || [B.2] GS_F1D    ||
    /**
     * Set when `func Test*` or `func Benchmark*` leaks into Block 5.
     */                                                                                                              // | || [B.2] GS_D5     ||
    saw_lk: bool,                                                                                                    // | || [B.2] GS_F1E    ||
}                                                                                                                    // | || [B.2] GS_END    ||
/**
 * Parses JSONC inside-root `[ C.<lo>..C.<hi>:` or `[ C.<n>:` closing seam headers and expands
 * them into `prof.rooms_found` while checking monotonic chamber order.
 *
 * # Arguments
 * - `raw_line`: Raw JSONC seam line containing `[ C.`.
 * - `line_no`: 1-based line number for out-of-order diagnostic attribution.
 * - `last_room`: Mutable high-water mark of the last observed Block 5 chamber number.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with rooms, closing map, and order faults.
 *
 * # Returns
 * `()`; ignores lines lacking a well-formed `[ C.<range>:` prefix cleanly.
 *
 * # Panics & Invariants
 * Never panics; enforces `b >= a` and monotonic chamber progression.
 *
 * # Diagnostic & DAR Codes
 * Out-of-order `C.n` ranges push geometry errors mapped to
 * `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.2] DOC_PJC   ||
fn push_jsonc_closing_rooms(                                                                                         // | || [B.2] FN_PJC0   ||
    raw_line: &str, line_no: usize, last_room: &mut usize, prof: &mut ClosingContractProfile,                        // | || [B.2] FN_PJC1   ||
) {                                                                                                                  // | || [B.2] FN_PJC2   ||
    let Some(pos) = raw_line.find("[ C.") else { return; };                                                          // | || [B.2] PJC_0     ||
    let rest = &raw_line[pos + 4..];                                                                                 // | || [B.2] PJC_1     ||
    let Some(colon) = rest.find(':') else { return; };                                                               // | || [B.2] PJC_2     ||
    let tok = rest[..colon].trim();                                                                                  // | || [B.2] PJC_3     ||
    let (lo, hi) = if let Some((a, b)) = tok.split_once("..C.") {                                                    // | || [B.2] PJC_RG0   ||
        (a.trim().parse::<usize>().ok(), b.trim().parse::<usize>().ok())                                             // | || [B.2] PJC_RG1   ||
    } else { let n = tok.parse::<usize>().ok(); (n, n) };                                                            // | || [B.2] PJC_RG2   ||
    if let (Some(a), Some(b)) = (lo, hi) && b >= a {                                                                 // | || [B.2] PJC_LP0   ||
        if a == 0 { prof.has_closing_map = true; }                                                                   // | || [B.2] PJC_C0    ||
        let start = a.max(1);                                                                                        // | || [B.2] PJC_ST    ||
        if b >= 1 {                                                                                                  // | || [B.2] PJC_B1    ||
            if start < *last_room {                                                                                  // | || [B.2] PJC_OO0   ||
                prof.frame_geometry_errors.push((line_no,                                                            // | || [B.2] PJC_OO1   ||
                    format!("Out-of-order Block 5 chambers: C.{last_room} before C.{start}")));                      // | || [B.2] PJC_OO2   ||
            } else { *last_room = b; }                                                                               // | || [B.2] PJC_OO3   ||
            for n in start..=b {                                                                                     // | || [B.2] PJC_LP1   ||
                let tag = format!("C.{n}");                                                                          // | || [B.2] PJC_TG    ||
                if !prof.rooms_found.contains(&tag) {                                                                // | || [B.2] PJC_RF    ||
                    prof.rooms_found.push(tag); prof.room_numbers.push(n);                                           // | || [B.2] PJC_RF2   ||
                }                                                                                                    // | || [B.2] PJC_RFE   ||
            }                                                                                                        // | || [B.2] PJC_LP2   ||
            prof.has_content = true;                                                                                 // | || [B.2] PJC_HC    ||
        }                                                                                                            // | || [B.2] PJC_B1E   ||
    }                                                                                                                // | || [B.2] PJC_LPE   ||
}                                                                                                                    // | || [B.2] FN_PJCE   ||
/**
 * Runs a single linear pass over the Block 5 slice extracting rooms, T4 switches, witness states,
 * closing contracts, audience prose, language port probes, and upstream leakage signals.
 *
 * # Arguments
 * - `block_slice`: Lines starting at `BLOCK 5:` through EOF.
 * - `b5_line`: 1-based line number of `block_slice[0]`.
 * - `kind`: Classified [`MetadataFileKind`] dispatching language-specific line scanners.
 * - `is_cpp`: `true` when path extension identifies a C++ header or translation unit.
 * - `rules`: Active [`RuleSet`] governing vault width, flow markers, and forbidden tokens.
 * - `prof`: Mutable [`ClosingContractProfile`] populated with all Block 5 observations.
 *
 * # Returns
 * `()`; mutates `prof` deterministically in one pass.
 *
 * # Panics & Invariants
 * Never panics; folds C/Rust/Go lexical accumulators into `prof` cleanly at loop exit.
 *
 * # Diagnostic & DAR Codes
 * Populates fault flags consumed downstream by `DIAG_CLOS_0502..0505` rules.
 */                                                                                                                  // | || [B.2] DOC_SB5   ||
#[allow(clippy::too_many_lines)]                                                                                     // | || [B.2] SB5_AL    ||
fn scan_block5_slice(                                                                                                // | || [B.2] FN_SB5    ||
    block_slice: &[&str], b5_line: usize, kind: MetadataFileKind, is_cpp: bool, rules: &RuleSet,                     // | || [B.2] SB5_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.2] SB5_A2    ||
) {                                                                                                                  // | || [B.2] SB5_SIG   ||
    let (mut has_why, mut has_everyday) = (false, false);                                                            // | || [B.2] SB5_V0    ||
    let (mut has_intermediate, mut has_systems) = (false, false);                                                    // | || [B.2] SB5_V0B   ||
    let (mut has_arrow, mut last_room, mut in_c0_box, mut in_baton) = (false, 0usize, false, false);                 // | || [B.2] SB5_V1    ||
    let mut flow_seen: BTreeSet<String> = BTreeSet::new();                                                           // | || [B.2] SB5_V2    ||
    let mut c_st = CBlock5State::default();                                                                          // | || [B.2] SB5_V3A   ||
    let (mut r_st, mut g_st) = (RustBlock5State::default(), GoBlock5State::default());                               // | || [B.2] SB5_V3B   ||
    let (mut baton_buf, mut cur_sec) = (String::new(), String::new());                                               // | || [B.2] SB5_V4    ||
    if prof.observed_jsonc_open_border && prof.block4_t4_verdict.is_some() {                                         // | || [B.2] SB5_JCP   ||
        prof.has_proof_sheet_binding = true;                                                                         // | || [B.2] SB5_JCP2  ||
    }                                                                                                                // | || [B.2] SB5_JCPE  ||
    for (rel_idx, &raw_line) in block_slice.iter().enumerate() {                                                     // | || [B.2] SB5_LP    ||
        let line_no = b5_line + rel_idx;                                                                             // | || [B.2] SB5_LN    ||
        if kind == MetadataFileKind::Adoc && raw_line.trim() == "////" {                                             // | || [B.2] SB5_AD    ||
            last_room = 0; in_c0_box = false;                                                                        // | || [B.2] SB5_AD2   ||
        }                                                                                                            // | || [B.2] SB5_ADE   ||
        let is_open_seam = prof.is_open_border_doc && ((kind == MetadataFileKind::Adoc                               // | || [B.2] SB5_OS0   ||
            && is_tagged_open_border_adoc_seam(raw_line, rules.adoc_ceiling_cols))                                   // | || [B.2] SB5_OS1   ||
            || (kind == MetadataFileKind::Md                                                                         // | || [B.2] SB5_OS2   ||
                && is_tagged_open_border_md_seam(raw_line, rules.md_ceiling_cols))                                   // | || [B.2] SB5_OS2B  ||
            || (kind == MetadataFileKind::Jsonc && raw_line.trim_start().starts_with("// ---["))                     // | || [B.2] SB5_OS3   ||
            || (matches!(kind, MetadataFileKind::Yaml | MetadataFileKind::Modelfile)                                 // | || [B.2] SB5_OS4   ||
                && raw_line.trim_start().starts_with("# ---[")));                                                    // | || [B.2] SB5_OS5   ||
        if is_open_seam && raw_line.contains(" end::") { in_c0_box = false; }                                        // | || [B.2] SB5_OSE   ||
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);                                           // | || [B.2] SB5_CL    ||
        parse_closing_contract_directives(raw_line, &clean, &mut prof.declared_contract);                            // | || [B.2] SB5_CD    ||
        if prof.detected_vault_cols == rules.vault_cols                                                              // | || [B.2] SB5_BG    ||
            && (raw_line.ends_with("||                 ||")                                                          // | || [B.2] SB5_BG0   ||
                || raw_line.ends_with("||                 || */"))                                                   // | || [B.2] SB5_BG0B  ||
        {                                                                                                            // | || [B.2] SB5_BGB   ||
            prof.blank_gutter_lines += 1;                                                                            // | || [B.2] SB5_BG1   ||
        }                                                                                                            // | || [B.2] SB5_BGE   ||
        if clean.starts_with("+ - [ DOC:") || clean.starts_with("+---[ DOC:") {                                      // | || [B.2] SB5_DD    ||
            prof.has_detached_doc_box = true;                                                                        // | || [B.2] SB5_DD1   ||
        }                                                                                                            // | || [B.2] SB5_DDE   ||
        if clean.contains("DOC: WHAT") || clean.contains("DOC: WHY") || clean.contains("DOC: HOW") {                 // | || [B.2] SB5_RD    ||
            prof.has_room_doc = true;                                                                                // | || [B.2] SB5_RD1   ||
        }                                                                                                            // | || [B.2] SB5_RDE   ||
        if clean.contains("---[ C.") { prof.subroom_count += 1; }                                                    // | || [B.2] SB5_SR    ||
        if prof.observed_t4_state.is_none() && clean.contains("PROOF_CARD")                                          // | || [B.2] SB5_PC0   ||
            && let Some(val) = extract_comment_kv(&clean, "T4_STATE")                                                // | || [B.2] SB5_PC1   ||
        { prof.observed_t4_state = Some(val); }                                                                      // | || [B.2] SB5_PC2   ||
        for z in ["Z=+1", "Z=0", "Z=-1"] {                                                                           // | || [B.2] SB5_Z0    ||
            if contains_z_compact(raw_line, z) && !prof.z_markers_found.iter().any(|x| x == z) {                     // | || [B.2] SB5_Z1    ||
                prof.z_markers_found.push(z.to_string());                                                            // | || [B.2] SB5_Z2    ||
            }                                                                                                        // | || [B.2] SB5_Z3    ||
        }                                                                                                            // | || [B.2] SB5_ZE    ||
        if clean.starts_with("@scripture_third_key") || clean.starts_with("@scripture-third-key")                    // | || [B.2] SB5_3K0   ||
            || clean.contains("[SCRIPTURE:THIRD:KEY]") || clean.starts_with("scripture_third_key")                   // | || [B.2] SB5_3K1   ||
            || clean.starts_with("scripture-third-key")                                                              // | || [B.2] SB5_3K2   ||
        { prof.has_third_key = true; }                                                                               // | || [B.2] SB5_3KE   ||
        if clean.starts_with("@scripture_web_echo") || clean.contains("[SCRIPTURE:WEB:ECHO]")                        // | || [B.2] SB5_WE0   ||
            || clean.starts_with("scripture_web_echo")                                                               // | || [B.2] SB5_WE1   ||
        { prof.has_web_echo = true; }                                                                                // | || [B.2] SB5_WEE   ||
        let clow = clean.to_ascii_lowercase();                                                                       // | || [B.2] SB5_CLW   ||
        if clean.contains("[OMITTED]") || clean.contains("[RESERVED]") || clow.contains("omit=") {                   // | || [B.2] SB5_OM    ||
            prof.has_omitted_marker = true;                                                                          // | || [B.2] SB5_OM1   ||
        }                                                                                                            // | || [B.2] SB5_OME   ||
        if prof.is_open_border_doc {                                                                                 // | || [B.2] SB5_OB0   ||
            if matches!(                                                                                             // | || [B.2] SB5_OB1   ||
                kind, MetadataFileKind::Jsonc | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                 // | || [B.2] SB5_OB1B  ||
            ) && is_open_seam {                                                                                      // | || [B.2] SB5_OB1C  ||
                push_jsonc_closing_rooms(raw_line, line_no, &mut last_room, prof);                                   // | || [B.2] SB5_OB2   ||
            } else if is_open_seam {                                                                                 // | || [B.2] SB5_OB3   ||
                detect_closing_room_and_markers(                                                                     // | || [B.2] SB5_OB4   ||
                    &clean, line_no, &mut last_room, &mut in_c0_box, prof);                                          // | || [B.2] SB5_OB4B  ||
            }                                                                                                        // | || [B.2] SB5_OB5   ||
        } else {                                                                                                     // | || [B.2] SB5_OBE   ||
            detect_closing_room_and_markers(&clean, line_no, &mut last_room, &mut in_c0_box, prof);                  // | || [B.2] SB5_OBE1  ||
        }                                                                                                            // | || [B.2] SB5_OBE2  ||
        let upper = clean.to_ascii_uppercase();                                                                      // | || [B.2] SB5_UP    ||
        if upper.contains("WHY")                                                                                     // | || [B.2] SB5_WHY   ||
            || (prof.observed_jsonc_open_border && upper.contains("FOR EVERYDAY"))                                   // | || [B.2] SB5_WHY0  ||
        {                                                                                                            // | || [B.2] SB5_WHYB  ||
            has_why = true;                                                                                          // | || [B.2] SB5_WHY1  ||
        }                                                                                                            // | || [B.2] SB5_WHYE  ||
        if upper.contains("EVERYDAY") || upper.contains("NON-PROGRAMMER")                                            // | || [B.2] SB5_EV0   ||
            || upper.contains("LAYMAN") || upper.contains("PLAIN")                                                   // | || [B.2] SB5_EV1   ||
        { has_everyday = true; }                                                                                     // | || [B.2] SB5_EVE   ||
        if upper.contains("FOR INTERMEDIATE") || upper.contains("INTERMEDIATE:") {                                   // | || [B.2] SB5_INT   ||
            has_intermediate = true;                                                                                 // | || [B.2] SB5_INT1  ||
        }                                                                                                            // | || [B.2] SB5_INTE  ||
        if upper.contains("SYSTEMS") || upper.contains("SENIOR") || upper.contains("CPI-SI")                         // | || [B.2] SB5_SY0   ||
            || upper.contains("ARCHITECT") || upper.contains("CONSUMER")                                             // | || [B.2] SB5_SY1   ||
            || upper.contains("EXPERT") || upper.contains("ENGINEER")                                                // | || [B.2] SB5_SY2   ||
        { has_systems = true; }                                                                                      // | || [B.2] SB5_SYE   ||
        if clean.contains("-->") || upper.contains("GATE") || upper.contains("HANDOFF") {                            // | || [B.2] SB5_AR    ||
            has_arrow = true;                                                                                        // | || [B.2] SB5_AR1   ||
        }                                                                                                            // | || [B.2] SB5_ARE   ||
        for m in &rules.closing_flow_markers {                                                                       // | || [B.2] SB5_FM    ||
            if upper.contains(&m.to_ascii_uppercase()) { flow_seen.insert(m.clone()); }                              // | || [B.2] SB5_FM1   ||
        }                                                                                                            // | || [B.2] SB5_FME   ||
        collect_t4_position_tokens(&upper, &mut prof.observed_t4_positions);                                         // | || [B.2] SB5_T4    ||
        if !clow.contains("@closing_contract") {                                                                     // | || [B.2] SB5_NC0   ||
            if clow.contains("double_rail") || clow.contains("reverse_walk")                                         // | || [B.2] SB5_DR0   ||
                || clow.contains("double_halt") || clean.contains("<--")                                             // | || [B.2] SB5_DR1   ||
                || (kind == MetadataFileKind::Shell && (clow.contains("project_verdict")                             // | || [B.2] SB5_DR2   ||
                    || clean.contains("PROOF_CARD")))                                                                // | || [B.2] SB5_DR3   ||
            { prof.has_double_rail_reverse_walk = true; }                                                            // | || [B.2] SB5_DRE   ||
            if clow.contains("triple_rail") || clow.contains("triple-rail")                                          // | || [B.2] SB5_TR0   ||
                || clow.contains("<--body") || clow.contains("<-- body")                                             // | || [B.2] SB5_TR1   ||
            { prof.has_triple_rail_reverse_walk = true; }                                                            // | || [B.2] SB5_TRE   ||
            if clow.contains("proof_sheet_ref") || clow.contains("audit.proof_sheet")                                // | || [B.2] SB5_PS0   ||
                || clow.contains("proof_sheet") || upper.contains("[PROOF]")                                         // | || [B.2] SB5_PS1   ||
            { prof.has_proof_sheet_binding = true; }                                                                 // | || [B.2] SB5_PSE   ||
            if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate                                       // | || [B.2] SB5_FC0   ||
                | MetadataFileKind::Frame | MetadataFileKind::Tablet)                                                // | || [B.2] SB5_FC0B  ||
                && clow.contains("flight_card")                                                                      // | || [B.2] SB5_FC1   ||
            { prof.observed_flight_card = true; }                                                                    // | || [B.2] SB5_FCE   ||
        }                                                                                                            // | || [B.2] SB5_NCE   ||
        if clow.contains("witness_proceed") { prof.observed_witness_states.insert("proceed"); }                      // | || [B.2] SB5_W1    ||
        if clow.contains("witness_await") { prof.observed_witness_states.insert("await"); }                          // | || [B.2] SB5_W2    ||
        if clow.contains("witness_rollback") { prof.observed_witness_states.insert("rollback"); }                    // | || [B.2] SB5_W3    ||
        if clow.contains("witness_halt") { prof.observed_witness_states.insert("halt"); }                            // | || [B.2] SB5_W4    ||
        if kind == MetadataFileKind::C {                                                                             // | || [B.2] SB5_C     ||
            inspect_c_block5_line(raw_line, is_cpp, rules, &mut c_st, prof);                                         // | || [B.2] SB5_C1    ||
        } else if kind == MetadataFileKind::Rust {                                                                   // | || [B.2] SB5_RS    ||
            inspect_rust_block5_line(raw_line, &mut r_st, prof);                                                     // | || [B.2] SB5_RS1   ||
        } else if kind == MetadataFileKind::Go {                                                                     // | || [B.2] SB5_GO    ||
            inspect_go_block5_line(raw_line, &mut g_st, prof);                                                       // | || [B.2] SB5_GO1   ||
        }                                                                                                            // | || [B.2] SB5_GOE   ||
        if kind == MetadataFileKind::Frame && let Some(r) = raw_line.trim().strip_prefix("+==[")                     // | || [B.2] SB5_FR0   ||
            && let Some(e) = r.find(']')                                                                             // | || [B.2] SB5_FR1   ||
        {                                                                                                            // | || [B.2] SB5_FR2   ||
            let sl = r[..e].trim().to_ascii_lowercase();                                                             // | || [B.2] SB5_FR3   ||
            cur_sec = sl.clone();                                                                                    // | || [B.2] SB5_FR4   ||
            if sl == "closing" || sl.starts_with("closing.") { prof.has_closing_table = true; }                      // | || [B.2] SB5_FR5   ||
        }                                                                                                            // | || [B.2] SB5_FRE   ||
        let Some(active) = extract_active_closing_line(raw_line, kind) else { continue; };                           // | || [B.2] SB5_AC    ||
        if active.is_empty() { continue; }                                                                           // | || [B.2] SB5_AE    ||
        prof.has_content = true;                                                                                     // | || [B.2] SB5_HC    ||
        if !prof.has_140_frame { prof.has_legacy_active_code = true; }                                               // | || [B.2] SB5_LG    ||
        let alow = active.to_ascii_lowercase();                                                                      // | || [B.2] SB5_ALW   ||
        if matches!(kind, MetadataFileKind::Asm | MetadataFileKind::Ld)                                              // | || [B.2] SB5_AL0   ||
            && (alow.contains("flight_card") || alow.contains("_fc_"))                                               // | || [B.2] SB5_AL1   ||
        { prof.observed_flight_card = true; }                                                                        // | || [B.2] SB5_AL2   ||
        if kind == MetadataFileKind::Shell { inspect_shell_block5_line(active, prof); }                              // | || [B.2] SB5_SH    ||
        if has_closing_block_leak(&alow, kind) { prof.has_block_leakage = true; }                                    // | || [B.2] SB5_LK    ||
        scan_closing_profiles_and_state(                                                                             // | || [B.2] SB5_PF    ||
            active, &alow, &mut cur_sec, &mut in_baton, &mut baton_buf, prof);                                       // | || [B.2] SB5_PF1   ||
    }                                                                                                                // | || [B.2] SB5_LPE   ||
    prof.has_dual_audience = has_why && has_everyday && has_systems;                                                 // | || [B.2] SB5_DA    ||
    prof.has_tri_audience = has_why && has_everyday && has_intermediate && has_systems;                              // | || [B.2] SB5_TA    ||
    prof.has_flow_gate = has_arrow                                                                                   // | || [B.2] SB5_FG    ||
        && rules.closing_flow_markers.iter().all(|m| flow_seen.contains(m));                                         // | || [B.2] SB5_FG1   ||
    prof.observed_c_extern_c_close = c_st.saw_cpp_guard && c_st.saw_close_brace;                                     // | || [B.2] SB5_CE    ||
    prof.observed_c_readiness_probe = c_st.saw_ready_fn;                                                             // | || [B.2] SB5_CR    ||
    prof.observed_cpp_namespace_close = c_st.brace_closes > c_st.brace_opens;                                        // | || [B.2] SB5_CN    ||
    prof.observed_cpp_module_id = c_st.saw_cpp_module_id;                                                            // | || [B.2] SB5_CM    ||
    prof.observed_c_raw_null = c_st.saw_raw_null;                                                                    // | || [B.2] SB5_CNL   ||
    prof.observed_cpp_exception_or_rtti = c_st.saw_cpp_bad;                                                          // | || [B.2] SB5_CB    ||
    prof.observed_rust_readiness_probe = r_st.saw_ready_fn && r_st.saw_status_fn;                                    // | || [B.2] SB5_RR    ||
    prof.observed_go_readiness_probe = g_st.saw_ready_fn && g_st.saw_status_fn;                                      // | || [B.2] SB5_GR    ||
    if kind == MetadataFileKind::C { prof.observed_flight_card = c_st.saw_flight_card; }                             // | || [B.2] SB5_FC_C  ||
    else if kind == MetadataFileKind::Rust { prof.observed_flight_card = r_st.saw_fc; }                              // | || [B.2] SB5_FC_R  ||
    else if kind == MetadataFileKind::Go { prof.observed_flight_card = g_st.saw_fc; }                                // | || [B.2] SB5_FC_G  ||
    let enforce_nl = prof.has_140_frame                                                                              // | || [B.2] SB5_NL0   ||
        || prof.declared_contract.get("no_leak").map(String::as_str) == Some("true");                                // | || [B.2] SB5_NL1   ||
    if kind == MetadataFileKind::Rust && r_st.saw_lk && enforce_nl {                                                 // | || [B.2] SB5_RLK   ||
        prof.has_block_leakage = true;                                                                               // | || [B.2] SB5_RLK1  ||
    }                                                                                                                // | || [B.2] SB5_RLKE  ||
    if kind == MetadataFileKind::Go && g_st.saw_lk && enforce_nl { prof.has_block_leakage = true; }                  // | || [B.2] SB5_GLK   ||
    if !prof.rooms_found.is_empty() { prof.has_content = true; }                                                     // | || [B.2] SB5_RF    ||
}                                                                                                                    // | || [B.2] FN_SB5E   ||
/**
 * Inspects one active Shell Block 5 line for readiness probes, `main`/`exec` entrypoints, and
 * leaked Block 4 `*_self_audit() {` functions.
 *
 * # Arguments
 * - `active`: Stripped non-comment active Shell line inside Block 5.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with Shell readiness and leakage flags.
 *
 * # Returns
 * `()`; mutates `prof` in place.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Block 4 `*_self_audit() {` leakage inside Block 5 trips
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_ISH5  ||
fn inspect_shell_block5_line(active: &str, prof: &mut ClosingContractProfile) {                                      // | || [B.2] FN_ISH5   ||
    if active.contains("_is_ready()") && active.ends_with('{') {                                                     // | || [B.2] ISH5_RD   ||
        prof.observed_shell_readiness_probe = true;                                                                  // | || [B.2] ISH5_RD1  ||
    }                                                                                                                // | || [B.2] ISH5_RDE  ||
    if active.starts_with("main()") || active.starts_with("main ")                                                   // | || [B.2] ISH5_MN0  ||
        || active.starts_with("runner_main()") || active.starts_with("exec ")                                        // | || [B.2] ISH5_MN1  ||
    {                                                                                                                // | || [B.2] ISH5_MN2  ||
        prof.observed_shell_main_or_exec = true;                                                                     // | || [B.2] ISH5_M1   ||
    }                                                                                                                // | || [B.2] ISH5_MNE  ||
    if active.contains("_self_audit()") && active.ends_with('{') { prof.has_block_leakage = true; }                  // | || [B.2] ISH5_LK   ||
}                                                                                                                    // | || [B.2] FN_ISH5E  ||
/**
 * Replaces C/C++ double-quoted string and single-quoted char literals with spaces while
 * preserving backslash escapes so brace and keyword scans ignore literal text.
 *
 * # Arguments
 * - `active`: Active C/C++ line with comments already stripped.
 *
 * # Returns
 * Newly allocated `String` of equal byte length with literal contents blanked to ASCII spaces.
 *
 * # Panics & Invariants
 * Never panics; handles escaped quotes and unterminated literals safely without out-of-bounds.
 *
 * # Diagnostic & DAR Codes
 * Pure lexical helper preventing false positives in
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.2] DOC_SCL   ||
fn strip_c_string_and_char_literals(active: &str) -> String {                                                        // | || [B.2] FN_SCL    ||
    let bytes = active.as_bytes(); let mut out = String::with_capacity(bytes.len());                                 // | || [B.2] SCL_0     ||
    let mut i = 0usize; let mut quote: Option<u8> = None;                                                            // | || [B.2] SCL_1     ||
    while i < bytes.len() {                                                                                          // | || [B.2] SCL_WH    ||
        let b = bytes[i];                                                                                            // | || [B.2] SCL_B     ||
        if let Some(q) = quote {                                                                                     // | || [B.2] SCL_Q     ||
            if b == b'\\' && i + 1 < bytes.len() { i += 2; continue; }                                               // | || [B.2] SCL_ES    ||
            if b == q { quote = None; }                                                                              // | || [B.2] SCL_CL    ||
            out.push(' '); i += 1;                                                                                   // | || [B.2] SCL_SP    ||
        } else if b == b'"' || b == b'\'' { quote = Some(b); out.push(' '); i += 1; }                                // | || [B.2] SCL_OP    ||
        else { out.push(b as char); i += 1; }                                                                        // | || [B.2] SCL_CH    ||
    }                                                                                                                // | || [B.2] SCL_WHE   ||
    out                                                                                                              // | || [B.2] SCL_RET   ||
}                                                                                                                    // | || [B.2] FN_SCLE   ||
/**
 * Checks whether `token` appears in `text` as a standalone C/C++ identifier bounded by non-word
 * characters on both sides.
 *
 * # Arguments
 * - `text`: Unquoted C/C++ active line to search.
 * - `token`: Target identifier token (such as `"NULL"`, `"throw"`, or `"typeid"`).
 *
 * # Returns
 * `true` if `token` appears with non-alphanumeric/non-underscore boundaries on both sides.
 *
 * # Panics & Invariants
 * Never panics; advances monotonically through `text` with zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Pure token predicate guarding `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` C/C++ laws.
 */                                                                                                                  // | || [B.2] DOC_HCI   ||
fn has_c_ident_token(text: &str, token: &str) -> bool {                                                              // | || [B.2] FN_HCI    ||
    let bytes = text.as_bytes(); let tlen = token.len(); let mut start = 0usize;                                     // | || [B.2] HCI_0     ||
    while let Some(rel) = text[start..].find(token) {                                                                // | || [B.2] HCI_WH    ||
        let idx = start + rel;                                                                                       // | || [B.2] HCI_I     ||
        let pok = idx == 0 || (!bytes[idx - 1].is_ascii_alphanumeric() && bytes[idx - 1] != b'_');                   // | || [B.2] HCI_P     ||
        let end = idx + tlen;                                                                                        // | || [B.2] HCI_E     ||
        let nok = end == bytes.len() || (!bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_');                 // | || [B.2] HCI_N     ||
        if pok && nok { return true; }                                                                               // | || [B.2] HCI_OK    ||
        start = end;                                                                                                 // | || [B.2] HCI_ST    ||
    }                                                                                                                // | || [B.2] HCI_WHE   ||
    false                                                                                                            // | || [B.2] HCI_FL    ||
}                                                                                                                    // | || [B.2] FN_HCIE   ||
/**
 * Extracts a `KEY=VALUE` entry from a pipe-delimited comment metadata line (`PROOF_SHEET` or
 * `PROOF_CARD`) matching `key_upper` case-insensitively.
 *
 * # Arguments
 * - `clean`: Rail-stripped comment line text.
 * - `key_upper`: Expected uppercase key name (for example `"T4_VERDICT"` or `"T4_STATE"`).
 *
 * # Returns
 * `Some(value)` trimmed of surrounding whitespace and quotes when found and non-empty, else `None`.
 *
 * # Panics & Invariants
 * Never panics; splits cleanly on `:` and pipe separators.
 *
 * # Diagnostic & DAR Codes
 * Pure metadata helper feeding Commit Law cross-checks under
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_EKV   ||
fn extract_comment_kv(clean: &str, key_upper: &str) -> Option<String> {                                              // | || [B.2] FN_EKV    ||
    let tail = clean.split_once(':').map_or(clean, |(_, r)| r);                                                      // | || [B.2] EKV_T     ||
    for seg in tail.split('|') {                                                                                     // | || [B.2] EKV_LP    ||
        if let Some((lhs, rhs)) = seg.trim().split_once('=')                                                         // | || [B.2] EKV_MT    ||
            && lhs.trim().eq_ignore_ascii_case(key_upper)                                                            // | || [B.2] EKV_MT1   ||
        {                                                                                                            // | || [B.2] EKV_MTB   ||
            let val = rhs.trim().trim_matches('"').to_string();                                                      // | || [B.2] EKV_V     ||
            if !val.is_empty() { return Some(val); }                                                                 // | || [B.2] EKV_OK    ||
        }                                                                                                            // | || [B.2] EKV_MTE   ||
    }                                                                                                                // | || [B.2] EKV_LPE   ||
    None                                                                                                             // | || [B.2] EKV_NN    ||
}                                                                                                                    // | || [B.2] FN_EKVE   ||
/**
 * Inspects one C/C++ Block 5 line for header guard closure, `extern "C"`, seal macros,
 * readiness/Flight Card probes, raw `NULL`, heap allocators, static-assert leaks, and C++ RTTI.
 *
 * # Arguments
 * - `raw_line`: Raw line from the Block 5 slice.
 * - `is_cpp`: `true` when scanning a C++ header or source file.
 * - `rules`: Active [`RuleSet`] providing `forbidden_includes` and `forbidden_allocs`.
 * - `st`: Mutable [`CBlock5State`] accumulating multi-line comment and brace balance state.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with leakage and macro flags.
 *
 * # Returns
 * `()`; mutates `st` and `prof` cleanly.
 *
 * # Panics & Invariants
 * Never panics; strips comments and literals before inspecting braces and C++ keywords.
 *
 * # Diagnostic & DAR Codes
 * Detects C/C++ leaks (`[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`) and `-fno-exceptions`/
 * `omni_null` contract violations (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 */                                                                                                                  // | || [B.2] DOC_IC5   ||
fn inspect_c_block5_line(                                                                                            // | || [B.2] FN_IC5    ||
    raw_line: &str, is_cpp: bool, rules: &RuleSet,                                                                   // | || [B.2] IC5_A1    ||
    st: &mut CBlock5State, prof: &mut ClosingContractProfile,                                                        // | || [B.2] IC5_A2    ||
) {                                                                                                                  // | || [B.2] IC5_SIG   ||
    let code = strip_c_comments_on_line(raw_line, &mut st.in_blk);                                                   // | || [B.2] IC5_CD    ||
    let active = code.trim();                                                                                        // | || [B.2] IC5_AC    ||
    if active.is_empty() { return; }                                                                                 // | || [B.2] IC5_EM    ||
    prof.has_content = true;                                                                                         // | || [B.2] IC5_HC    ||
    let unlit = strip_c_string_and_char_literals(active);                                                            // | || [B.2] IC5_UL    ||
    st.brace_opens += unlit.bytes().filter(|&b| b == b'{').count();                                                  // | || [B.2] IC5_BO    ||
    st.brace_closes += unlit.bytes().filter(|&b| b == b'}').count();                                                 // | || [B.2] IC5_BC    ||
    if active.starts_with("#include")                                                                                // | || [B.2] IC5_IN    ||
        && rules.forbidden_includes.iter().any(|i| active.contains(i.as_str()))                                      // | || [B.2] IC5_IN0   ||
    {                                                                                                                // | || [B.2] IC5_INB   ||
        prof.has_block_leakage = true;                                                                               // | || [B.2] IC5_IN1   ||
    }                                                                                                                // | || [B.2] IC5_INE   ||
    if rules.forbidden_allocs.iter().any(|a| has_c_call_token(active, a)) {                                          // | || [B.2] IC5_AL    ||
        prof.observed_has_heap_alloc = true; prof.has_block_leakage = true;                                          // | || [B.2] IC5_AL1   ||
    }                                                                                                                // | || [B.2] IC5_ALE   ||
    if has_c_call_token(active, "OMNI_STATIC_ASSERT") || has_c_call_token(active, "OMNI_TRIPWIRE")                   // | || [B.2] IC5_SA0   ||
        || has_c_call_token(active, "static_assert") || has_c_call_token(active, "_Static_assert")                   // | || [B.2] IC5_SA1   ||
    { prof.has_block_leakage = true; }                                                                               // | || [B.2] IC5_SAE   ||
    if active.starts_with("#define OMNI_") || active.starts_with("#define OMNICODE_") {                              // | || [B.2] IC5_SM    ||
        prof.observed_c_seal_macro = true;                                                                           // | || [B.2] IC5_SM1   ||
    }                                                                                                                // | || [B.2] IC5_SME   ||
    if active.starts_with("#endif") { prof.observed_c_guard_close = true; }                                          // | || [B.2] IC5_GD    ||
    if active.contains("__cplusplus") { st.saw_cpp_guard = true; }                                                   // | || [B.2] IC5_CG    ||
    if active == "}" || active.starts_with('}') { st.saw_close_brace = true; }                                       // | || [B.2] IC5_CB    ||
    if unlit.contains("is_ready(") || unlit.contains("_is_ready(") { st.saw_ready_fn = true; }                       // | || [B.2] IC5_RD    ||
    if unlit.contains("flight_card(") || unlit.contains("_flight_card(")                                             // | || [B.2] IC5_FC    ||
        || unlit.contains("FlightCard")                                                                              // | || [B.2] IC5_FC0   ||
    {                                                                                                                // | || [B.2] IC5_FCB   ||
        st.saw_flight_card = true;                                                                                   // | || [B.2] IC5_FC1   ||
    }                                                                                                                // | || [B.2] IC5_FCE   ||
    if unlit.contains("constexpr") && (unlit.contains("kModuleId") || unlit.contains("kHeaderId")                    // | || [B.2] IC5_MI0   ||
        || unlit.contains("kUnitId") || unlit.contains("_ID"))                                                       // | || [B.2] IC5_MI1   ||
    { st.saw_cpp_module_id = true; }                                                                                 // | || [B.2] IC5_MIE   ||
    if has_c_ident_token(&unlit, "NULL") { st.saw_raw_null = true; }                                                 // | || [B.2] IC5_NL    ||
    if is_cpp && (has_c_ident_token(&unlit, "throw") || has_c_ident_token(&unlit, "try")                             // | || [B.2] IC5_EX0   ||
        || has_c_ident_token(&unlit, "catch") || has_c_ident_token(&unlit, "dynamic_cast")                           // | || [B.2] IC5_EX1   ||
        || has_c_ident_token(&unlit, "typeid"))                                                                      // | || [B.2] IC5_EX2   ||
    { st.saw_cpp_bad = true; }                                                                                       // | || [B.2] IC5_EXE   ||
}                                                                                                                    // | || [B.2] FN_IC5E   ||
/**
 * Inspects one Rust Block 5 line for readiness/status probes, Flight Card synthesis, module ID
 * constants, heap allocators, and leaked Block 4 test/assert constructs.
 *
 * # Arguments
 * - `raw_line`: Raw line from the Rust Block 5 slice.
 * - `st`: Mutable [`RustBlock5State`] carrying nested comment depth and probe flags.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with heap and module-ID observations.
 *
 * # Returns
 * `()`; ignores empty or comment-only lines cleanly.
 *
 * # Panics & Invariants
 * Never panics; preserves nested Rust block-comment depth accurately across lines.
 *
 * # Diagnostic & DAR Codes
 * Detects Block 4 leakage (`[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`) and `zero_heap` /
 * `readiness_probe` / `module_id` claims (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 */                                                                                                                  // | || [B.2] DOC_IR5   ||
fn inspect_rust_block5_line(                                                                                         // | || [B.2] FN_IR5    ||
    raw_line: &str, st: &mut RustBlock5State, prof: &mut ClosingContractProfile,                                     // | || [B.2] IR5_A1    ||
) {                                                                                                                  // | || [B.2] IR5_SIG   ||
    let code = strip_rust_comments_on_line(raw_line, &mut st.block_depth);                                           // | || [B.2] IR5_CD    ||
    let active = code.trim();                                                                                        // | || [B.2] IR5_AC    ||
    if active.is_empty() { return; }                                                                                 // | || [B.2] IR5_EM    ||
    prof.has_content = true;                                                                                         // | || [B.2] IR5_HC    ||
    if active.contains(concat!("#[", "test]")) || active.contains(concat!("#[cfg(", "test)]"))                       // | || [B.2] IR5_LK    ||
        || active.contains(concat!("const _: () = ", "assert!("))                                                    // | || [B.2] IR5_LK0   ||
    { st.saw_lk = true; }                                                                                            // | || [B.2] IR5_LK1   ||
    if has_rust_heap_alloc(active) { prof.observed_has_heap_alloc = true; }                                          // | || [B.2] IR5_HP    ||
    if active.contains("fn is_") && active.contains("_ready(") { st.saw_ready_fn = true; }                           // | || [B.2] IR5_RD    ||
    if active.contains("fn ") && active.contains("_status(") { st.saw_status_fn = true; }                            // | || [B.2] IR5_ST    ||
    if active.contains("flight_card(") || active.contains("FlightCard") { st.saw_fc = true; }                        // | || [B.2] IR5_FC    ||
    if active.contains("pub const ")                                                                                 // | || [B.2] IR5_ID    ||
        && (active.contains("_MODULE_ID:") || active.contains("_ID:"))                                               // | || [B.2] IR5_ID0   ||
    {                                                                                                                // | || [B.2] IR5_IDB   ||
        prof.observed_rust_module_id = true;                                                                         // | || [B.2] IR5_ID1   ||
    }                                                                                                                // | || [B.2] IR5_IDE   ||
}                                                                                                                    // | || [B.2] FN_IR5E   ||
/**
 * Inspects one Go Block 5 line for readiness/status probes, Flight Card synthesis, module-ID
 * constants, and leaked `func Test*` / `func Benchmark*` definitions.
 *
 * # Arguments
 * - `raw_line`: Raw line from the Go Block 5 slice.
 * - `st`: Mutable [`GoBlock5State`] carrying comment continuation and probe flags.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with Go module-ID observations.
 *
 * # Returns
 * `()`; ignores empty or comment-only lines cleanly.
 *
 * # Panics & Invariants
 * Never panics; strips Go line and block comments before keyword checks.
 *
 * # Diagnostic & DAR Codes
 * Detects Block 4 test leakage (`[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`) and Go closing
 * contract honesty (`[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`).
 */                                                                                                                  // | || [B.2] DOC_IG5   ||
fn inspect_go_block5_line(                                                                                           // | || [B.2] FN_IG5    ||
    raw_line: &str, st: &mut GoBlock5State, prof: &mut ClosingContractProfile,                                       // | || [B.2] IG5_A1    ||
) {                                                                                                                  // | || [B.2] IG5_SIG   ||
    let code = strip_c_comments_on_line(raw_line, &mut st.in_blk);                                                   // | || [B.2] IG5_CD    ||
    let active = code.trim();                                                                                        // | || [B.2] IG5_AC    ||
    if active.is_empty() { return; }                                                                                 // | || [B.2] IG5_EM    ||
    prof.has_content = true;                                                                                         // | || [B.2] IG5_HC    ||
    if active.starts_with("func Test") || active.starts_with("func Benchmark") {                                     // | || [B.2] IG5_LK    ||
        st.saw_lk = true;                                                                                            // | || [B.2] IG5_LK1   ||
    }                                                                                                                // | || [B.2] IG5_LKE   ||
    if (active.starts_with("func Is") || active.starts_with("func is"))                                              // | || [B.2] IG5_RD    ||
        && active.contains("Ready(")                                                                                 // | || [B.2] IG5_RD0   ||
    {                                                                                                                // | || [B.2] IG5_RDB   ||
        st.saw_ready_fn = true;                                                                                      // | || [B.2] IG5_RD1   ||
    }                                                                                                                // | || [B.2] IG5_RDE   ||
    if active.starts_with("func ") && active.contains("Status") && active.contains('(') {                            // | || [B.2] IG5_ST    ||
        st.saw_status_fn = true;                                                                                     // | || [B.2] IG5_ST1   ||
    }                                                                                                                // | || [B.2] IG5_STE   ||
    if active.contains("FlightCard") || active.contains("flightCard(") { st.saw_fc = true; }                         // | || [B.2] IG5_FC    ||
    if active.starts_with("const ") && (active.contains("ModuleID") || active.contains("_ID")) {                     // | || [B.2] IG5_ID    ||
        prof.observed_go_module_id = true;                                                                           // | || [B.2] IG5_ID1   ||
    }                                                                                                                // | || [B.2] IG5_IDE   ||
}                                                                                                                    // | || [B.2] FN_IG5E   ||
/**
 * Detects canonical T4 quad-state exit position tokens (`proceed`, `await`, `rollback`, `halt`)
 * in an uppercased Block 5 line and inserts them into `out`.
 *
 * # Arguments
 * - `upper`: Uppercased Block 5 text line.
 * - `out`: Mutable `BTreeSet` accumulating canonical position names.
 *
 * # Returns
 * `()`; inserts any matched T4 position tags idempotently.
 *
 * # Panics & Invariants
 * Never panics; recognizes Track 0 C constants, colon labels, and prose position forms.
 *
 * # Diagnostic & DAR Codes
 * Supplies observed `t4_positions` cardinality checked under
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.2] DOC_CT4P  ||
fn collect_t4_position_tokens(upper: &str, out: &mut BTreeSet<&'static str>) {                                       // | || [B.2] FN_CT4P   ||
    if upper.contains("PROCEED_POS1") || upper.contains("+1:PROCEED")                                                // | || [B.2] CT4_P0    ||
        || upper.contains("+1 : PROCEED") || upper.contains("OMNI_TRACK0_POS_PROCEED")                               // | || [B.2] CT4_P1    ||
        || upper.contains("PROCEED POSITION")                                                                        // | || [B.2] CT4_P2    ||
    { out.insert("proceed"); }                                                                                       // | || [B.2] CT4_PE    ||
    if upper.contains("AWAIT_0") || upper.contains("0:AWAIT") || upper.contains("0 : AWAIT")                         // | || [B.2] CT4_A0    ||
        || upper.contains("OMNI_TRACK0_POS_AWAIT") || upper.contains("AWAIT POSITION")                               // | || [B.2] CT4_A1    ||
        || upper.contains("AWAITING POSITION")                                                                       // | || [B.2] CT4_A2    ||
    { out.insert("await"); }                                                                                         // | || [B.2] CT4_AE    ||
    if upper.contains("ROLLBACK_NEG1") || upper.contains("-1:ROLLBACK")                                              // | || [B.2] CT4_R0    ||
        || upper.contains("-1 : ROLLBACK") || upper.contains("OMNI_TRACK0_POS_ROLLBACK")                             // | || [B.2] CT4_R1    ||
        || upper.contains("ROLLBACK POSITION")                                                                       // | || [B.2] CT4_R2    ||
    { out.insert("rollback"); }                                                                                      // | || [B.2] CT4_RE    ||
    if upper.contains("HALT_NULL") || upper.contains("NULL:HALT") || upper.contains("NULL : HALT")                   // | || [B.2] CT4_H0    ||
        || upper.contains("OMNI_TRACK0_POS_HALT") || upper.contains("HALTED POSITION")                               // | || [B.2] CT4_H1    ||
    { out.insert("halt"); }                                                                                          // | || [B.2] CT4_HE    ||
}                                                                                                                    // | || [B.2] FN_CT4PE  ||
/**
 * Parses `@closing_contract`, `@closing_contract+`, and `:closing-contract:` directives from a
 * raw/cleaned Block 5 line into lowercase key-value pairs in `out`.
 *
 * # Arguments
 * - `raw_line`: Original unstripped Block 5 line (handles HTML/AsciiDoc/comment prefixes).
 * - `clean`: Rail-stripped Block 5 line text.
 * - `out`: Mutable `BTreeMap` accumulating declared `@closing_contract` attributes.
 *
 * # Returns
 * `()`; ignores lines that do not start a closing contract directive.
 *
 * # Panics & Invariants
 * Never panics; trims trailing frame delimiters and normalizes keys to ASCII lowercase.
 *
 * # Diagnostic & DAR Codes
 * Feeds `verify_closing_contract_consistency` under
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` and `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_PCC   ||
fn parse_closing_contract_directives(                                                                                // | || [B.2] FN_PCC    ||
    raw_line: &str, clean: &str, out: &mut BTreeMap<String, String>,                                                 // | || [B.2] PCC_A1    ||
) {                                                                                                                  // | || [B.2] PCC_SIG   ||
    let tr = raw_line.trim().strip_suffix("-->").unwrap_or(raw_line.trim()).trim();                                  // | || [B.2] PCC_TR    ||
    let html = tr.strip_prefix("<!-- ").unwrap_or("");                                                               // | || [B.2] PCC_HT    ||
    let payload = clean.strip_prefix("@closing_contract+")                                                           // | || [B.2] PCC_0     ||
        .or_else(|| clean.strip_prefix("@closing_contract"))                                                         // | || [B.2] PCC_0B    ||
        .or_else(|| tr.strip_prefix("# @closing_contract+"))                                                         // | || [B.2] PCC_1     ||
        .or_else(|| tr.strip_prefix("# @closing_contract"))                                                          // | || [B.2] PCC_1B    ||
        .or_else(|| tr.strip_prefix("// @closing_contract+"))                                                        // | || [B.2] PCC_2     ||
        .or_else(|| tr.strip_prefix("// @closing_contract"))                                                         // | || [B.2] PCC_2B    ||
        .or_else(|| tr.strip_prefix(": @closing_contract+"))                                                         // | || [B.2] PCC_3     ||
        .or_else(|| tr.strip_prefix(": @closing_contract"))                                                          // | || [B.2] PCC_3B    ||
        .or_else(|| tr.strip_prefix("// :closing-contract:"))                                                        // | || [B.2] PCC_4     ||
        .or_else(|| html.strip_prefix(":closing-contract:"))                                                         // | || [B.2] PCC_4B    ||
        .or_else(|| html.strip_prefix("@closing_contract:"));                                                        // | || [B.2] PCC_5     ||
    let Some(rest) = payload else { return; };                                                                       // | || [B.2] PCC_NN    ||
    let tail = rest.trim().trim_end_matches(':').trim_end_matches('|').trim();                                       // | || [B.2] PCC_TL    ||
    for pair in tail.split('|') {                                                                                    // | || [B.2] PCC_LP    ||
        if let Some((k, v)) = pair.split_once('=') {                                                                 // | || [B.2] PCC_KV    ||
            let key = k.trim().to_ascii_lowercase();                                                                 // | || [B.2] PCC_K     ||
            let val = v.trim().trim_end_matches(':').trim().to_string();                                             // | || [B.2] PCC_V     ||
            if !key.is_empty() { out.insert(key, val); }                                                             // | || [B.2] PCC_IN    ||
        }                                                                                                            // | || [B.2] PCC_KVE   ||
    }                                                                                                                // | || [B.2] PCC_LPE   ||
}                                                                                                                    // | || [B.2] FN_PCCE   ||
/**
 * Extracts positive `C.<n>` chamber numbers from a Block 5 header or `C.0` index line while
 * excluding range spans (`C.1..C.4`) and path/identifier collisions.
 *
 * # Arguments
 * - `s`: Cleaned Block 5 text line.
 * - `accept_brackets`: `true` inside `C.0` index boxes to allow `[C.n]` tokens.
 * - `accept_space`: `true` inside `C.0` index boxes to allow `C.n ` space-terminated tokens.
 *
 * # Returns
 * Deduplicated `Vec<usize>` of parsed positive chamber numbers (`n >= 1`) in appearance order.
 *
 * # Panics & Invariants
 * Never panics; verifies byte boundaries cleanly before ASCII slice parsing.
 *
 * # Diagnostic & DAR Codes
 * Feeds monotonic Block 5 chamber order validation (`[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`).
 */                                                                                                                  // | || [B.2] DOC_ECN   ||
fn extract_c_numbers(s: &str, accept_brackets: bool, accept_space: bool) -> Vec<usize> {                             // | || [B.2] FN_ECN    ||
    let mut out = Vec::new(); let bytes = s.as_bytes(); let mut i = 0usize;                                          // | || [B.2] ECN_0     ||
    while i + 2 < bytes.len() {                                                                                      // | || [B.2] ECN_WH    ||
        if bytes[i] == b'C' && bytes[i + 1] == b'.' {                                                                // | || [B.2] ECN_C     ||
            let pok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric()                                               // | || [B.2] ECN_P0    ||
                && !matches!(bytes[i - 1], b'.' | b'/' | b'_'));                                                     // | || [B.2] ECN_P1    ||
            let mut j = i + 2; while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }                        // | || [B.2] ECN_J     ||
            if pok && j > i + 2 {                                                                                    // | || [B.2] ECN_K     ||
                let is_rng = j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1] == b'.';                        // | || [B.2] ECN_RG    ||
                let nok = !is_rng && j < bytes.len() && (bytes[j] == b':' || bytes[j] == b')'                        // | || [B.2] ECN_N0    ||
                    || (bytes[j] == b'`' && j + 1 < bytes.len() && bytes[j + 1] == b')')                             // | || [B.2] ECN_N1    ||
                    || (accept_brackets && bytes[j] == b']') || (accept_space && bytes[j] == b' '));                 // | || [B.2] ECN_N2    ||
                if nok && let Ok(n) = s[i + 2..j].parse::<usize>()                                                   // | || [B.2] ECN_OK    ||
                    && n >= 1 && !out.contains(&n)                                                                   // | || [B.2] ECN_OK1   ||
                { out.push(n); }                                                                                     // | || [B.2] ECN_OK2   ||
            }                                                                                                        // | || [B.2] ECN_KE    ||
            i = j;                                                                                                   // | || [B.2] ECN_IJ    ||
        } else { i += 1; }                                                                                           // | || [B.2] ECN_I1    ||
    }                                                                                                                // | || [B.2] ECN_WHE   ||
    out                                                                                                              // | || [B.2] ECN_RET   ||
}                                                                                                                    // | || [B.2] FN_ECNE   ||
/**
 * Detects Block 5 `C.0` Closing Index boundaries and `C.1..C.N` chambers, recording monotonic
 * order violations on framed Block 5 spans.
 *
 * # Arguments
 * - `clean`: Rail-stripped Block 5 line text.
 * - `line_no`: 1-based line number for order-violation reporting.
 * - `last_room`: Mutable high-water mark of the previous `C.n` room number.
 * - `in_c0_box`: Mutable state tracking whether the scanner is currently inside `C.0`.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with rooms, index entries, and faults.
 *
 * # Returns
 * `()`; mutates `last_room`, `in_c0_box`, and `prof` in place.
 *
 * # Panics & Invariants
 * Never panics; ignores `BLOCK 5:` banner and `Level 2` overview lines cleanly.
 *
 * # Diagnostic & DAR Codes
 * Out-of-order chambers emit geometry faults under `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.2] DOC_DCR   ||
fn detect_closing_room_and_markers(                                                                                  // | || [B.2] FN_DCR    ||
    clean: &str, line_no: usize, last_room: &mut usize, in_c0_box: &mut bool,                                        // | || [B.2] DCR_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.2] DCR_A2    ||
) {                                                                                                                  // | || [B.2] DCR_SIG   ||
    if !clean.contains("BLOCK 5:") && !clean.contains("Level 2 ")                                                    // | || [B.2] DCR_C00   ||
        && (clean.contains("C.0:") || clean.contains("[C.0]") || clean.contains("(C.0)"))                            // | || [B.2] DCR_C01   ||
    { prof.has_closing_map = true; *in_c0_box = true; return; }                                                      // | || [B.2] DCR_C02   ||
    if *in_c0_box {                                                                                                  // | || [B.2] DCR_IN0   ||
        let closes = clean.starts_with("+===")                                                                       // | || [B.2] DCR_IN1   ||
            || ((clean.starts_with("+---") || clean.starts_with("+-")) && !clean.contains('['));                     // | || [B.2] DCR_IN2   ||
        if closes { *in_c0_box = false; } else {                                                                     // | || [B.2] DCR_IN3   ||
            for n in extract_c_numbers(clean, true, true) {                                                          // | || [B.2] DCR_IN4   ||
                if !prof.closing_index_rooms.contains(&n) { prof.closing_index_rooms.push(n); }                      // | || [B.2] DCR_IN5   ||
            }                                                                                                        // | || [B.2] DCR_IN6   ||
            return;                                                                                                  // | || [B.2] DCR_IN7   ||
        }                                                                                                            // | || [B.2] DCR_IN8   ||
    }                                                                                                                // | || [B.2] DCR_INE   ||
    if !clean.contains("BLOCK 5:") && !clean.contains("Level 2 ") {                                                  // | || [B.2] DCR_RM0   ||
        for n in extract_c_numbers(clean, false, false) {                                                            // | || [B.2] DCR_RM1   ||
            let tag = format!("C.{n}");                                                                              // | || [B.2] DCR_RM2   ||
            if !prof.rooms_found.iter().any(|r| r == &tag) {                                                         // | || [B.2] DCR_RM3   ||
                prof.rooms_found.push(tag.clone()); prof.room_numbers.push(n);                                       // | || [B.2] DCR_RM4   ||
            }                                                                                                        // | || [B.2] DCR_RM5   ||
            if prof.has_140_frame && n < *last_room {                                                                // | || [B.2] DCR_RM6   ||
                prof.frame_geometry_errors.push((line_no,                                                            // | || [B.2] DCR_RM7   ||
                    format!("Out-of-order Block 5 chambers: C.{last_room} declared before {tag}")));                 // | || [B.2] DCR_RM8   ||
            } else { *last_room = n; }                                                                               // | || [B.2] DCR_RM9   ||
        }                                                                                                            // | || [B.2] DCR_RMA   ||
    }                                                                                                                // | || [B.2] DCR_RME   ||
    if clean.contains("CLOSING INDEX") || clean.contains("CLOSING MAP") {                                            // | || [B.2] DCR_CM    ||
        prof.has_closing_map = true;                                                                                 // | || [B.2] DCR_CM1   ||
    }                                                                                                                // | || [B.2] DCR_CME   ||
}                                                                                                                    // | || [B.2] FN_DCRE   ||
/**
 * Strips Option A right-wall rails and line comments from one Block 5 line to isolate active
 * payload text for TOML, Slate, Frame, Tablet, Shell, and code formats.
 *
 * # Arguments
 * - `raw_line`: Original line from Block 5.
 * - `kind`: Classified [`MetadataFileKind`] selecting comment and frame-strip syntax.
 *
 * # Returns
 * `Some(slice)` containing active non-comment payload text, or `None` for pure docs/comments.
 *
 * # Panics & Invariants
 * Never panics; returns `None` unconditionally for `Adoc`, `Md`, and `Jsonc`.
 *
 * # Diagnostic & DAR Codes
 * Pure slicer feeding Block 5 leakage and state scanners (`[Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.2] DOC_EAC   ||
fn extract_active_closing_line(raw_line: &str, kind: MetadataFileKind) -> Option<&str> {                             // | || [B.2] FN_EAC    ||
    if matches!(                                                                                                     // | || [B.2] EAC_DC    ||
        kind, MetadataFileKind::Adoc | MetadataFileKind::Md | MetadataFileKind::Jsonc                                // | || [B.2] EAC_DC0   ||
            | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                                   // | || [B.2] EAC_DC0B  ||
    ) {                                                                                                              // | || [B.2] EAC_DC0C  ||
        return None;                                                                                                 // | || [B.2] EAC_DC1   ||
    }                                                                                                                // | || [B.2] EAC_DCE   ||
    if kind == MetadataFileKind::Tablet {                                                                            // | || [B.2] EAC_TB0   ||
        if is_supported_vault_width(raw_line.len(), SOVEREIGN_VAULT_COLS)                                            // | || [B.2] EAC_TB1   ||
            && raw_line.starts_with("|| | ")                                                                         // | || [B.2] EAC_TB1B  ||
        {                                                                                                            // | || [B.2] EAC_TB1C  ||
            let p = vault_pillar_idx_for_width(raw_line.len());                                                      // | || [B.2] EAC_TB2   ||
            let r = vault_room_right_idx_for_width(raw_line.len());                                                  // | || [B.2] EAC_TB3   ||
            if raw_line.get(p..p + 2) == Some("||") { return Some(raw_line[4..r].trim()); }                          // | || [B.2] EAC_TB4   ||
        }                                                                                                            // | || [B.2] EAC_TB5   ||
        return None;                                                                                                 // | || [B.2] EAC_TB6   ||
    }                                                                                                                // | || [B.2] EAC_TBE   ||
    if kind == MetadataFileKind::Frame {                                                                             // | || [B.2] EAC_FR0   ||
        if raw_line.starts_with('|') && !raw_line.starts_with("||") {                                                // | || [B.2] EAC_FR1   ||
            let (l, _) = raw_line.split_once("| ||").unwrap_or((raw_line, ""));                                      // | || [B.2] EAC_FR2   ||
            return Some(l.trim_start_matches('|').trim());                                                           // | || [B.2] EAC_FR3   ||
        }                                                                                                            // | || [B.2] EAC_FR4   ||
        return None;                                                                                                 // | || [B.2] EAC_FR5   ||
    }                                                                                                                // | || [B.2] EAC_FRE   ||
    if matches!(kind, MetadataFileKind::Rust | MetadataFileKind::C | MetadataFileKind::Go) {                         // | || [B.2] EAC_CD0   ||
        let c = raw_line.split_once("// | ||").map_or(raw_line, |(l, _)| l).trim();                                  // | || [B.2] EAC_CD1   ||
        if c.is_empty() || c.starts_with("//") || c.starts_with("/*") || c.starts_with('*') {                        // | || [B.2] EAC_CD2   ||
            return None;                                                                                             // | || [B.2] EAC_CD2B  ||
        }                                                                                                            // | || [B.2] EAC_CD2E  ||
        return Some(c);                                                                                              // | || [B.2] EAC_CD3   ||
    }                                                                                                                // | || [B.2] EAC_CDE   ||
    if matches!(kind, MetadataFileKind::Asm | MetadataFileKind::Ld) {                                                // | || [B.2] EAC_AL0   ||
        let mut c = raw_line;                                                                                        // | || [B.2] EAC_AL1   ||
        for sep in ["; ==| ||", "; | ||", "/* ==| ||", "/* | ||", "// | ||"] {                                       // | || [B.2] EAC_AL2   ||
            if let Some((l, _)) = c.split_once(sep) { c = l; break; }                                                // | || [B.2] EAC_AL3   ||
        }                                                                                                            // | || [B.2] EAC_AL4   ||
        let c = c.trim();                                                                                            // | || [B.2] EAC_AL5   ||
        let is_cpp = c.starts_with("#include") || c.starts_with("#define")                                           // | || [B.2] EAC_AL6   ||
            || c.starts_with("#if") || c.starts_with("#endif");                                                      // | || [B.2] EAC_AL7   ||
        let is_asm_hash = kind == MetadataFileKind::Asm && c.starts_with('#') && !is_cpp;                            // | || [B.2] EAC_AL7B  ||
        if c.is_empty() || c.starts_with(';') || c.starts_with("/*") || c.starts_with('*')                           // | || [B.2] EAC_AL8   ||
            || c.starts_with("//") || is_asm_hash                                                                    // | || [B.2] EAC_AL9   ||
        { return None; }                                                                                             // | || [B.2] EAC_ALA   ||
        return Some(c);                                                                                              // | || [B.2] EAC_ALB   ||
    }                                                                                                                // | || [B.2] EAC_ALE   ||
    let c = raw_line.split_once("# | ||").map_or(raw_line, |(l, _)| l).trim();                                       // | || [B.2] EAC_HS0   ||
    if c.is_empty() || c.starts_with('#') { return None; }                                                           // | || [B.2] EAC_HS1   ||
    let act = strip_unquoted_hash(c).trim();                                                                         // | || [B.2] EAC_HS2   ||
    if act.is_empty() { None } else { Some(act) }                                                                    // | || [B.2] EAC_HS3   ||
}                                                                                                                    // | || [B.2] FN_EACE   ||
/**
 * Checks whether an active lowercase Block 5 line leaks upstream Block 1..4 TOML/Slate tables or
 * CMake setup/test commands into Block 5.
 *
 * # Arguments
 * - `alow`: Lowercased active Block 5 line text.
 * - `kind`: Classified [`MetadataFileKind`] (`Toml`, `Slate`, `Cmake`, or other).
 *
 * # Returns
 * `true` if forbidden upstream declarations appear in Block 5, else `false`.
 *
 * # Panics & Invariants
 * Never panics; strips whitespace inside TOML/Slate table headers before prefix matching.
 *
 * # Diagnostic & DAR Codes
 * `true` sets `has_block_leakage`, routed downstream to
 * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_HCL   ||
fn has_closing_block_leak(alow: &str, kind: MetadataFileKind) -> bool {                                              // | || [B.2] FN_HCL    ||
    let tr = alow.trim();                                                                                            // | || [B.2] HCL_TR    ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate) {                                            // | || [B.2] HCL_TS0   ||
        let n: String = tr.chars().filter(|c| !c.is_whitespace()).collect();                                         // | || [B.2] HCL_TS1   ||
        return n.starts_with("[schema]") || n.starts_with("[package]")                                               // | || [B.2] HCL_TS2   ||
            || n.starts_with("[dependencies]") || n.starts_with("[dev-dependencies]")                                // | || [B.2] HCL_TS3   ||
            || n.starts_with("[features]") || n.starts_with("[lib]")                                                 // | || [B.2] HCL_TS3B  ||
            || n.starts_with("[[layers]]") || n.starts_with("[surfaces]")                                            // | || [B.2] HCL_TS4   ||
            || n.starts_with("[seams]") || n.starts_with("[audit.")                                                  // | || [B.2] HCL_TS5   ||
            || n.starts_with("[package.metadata.audit]")                                                             // | || [B.2] HCL_TS5B  ||
            || n.starts_with("[package.metadata.audit.") || n.starts_with("[[cmake.audit]]");                        // | || [B.2] HCL_TS6   ||
    }                                                                                                                // | || [B.2] HCL_TSE   ||
    if kind == MetadataFileKind::Cmake {                                                                             // | || [B.2] HCL_CM0   ||
        return tr.starts_with("project(") || tr.starts_with("include_guard(")                                        // | || [B.2] HCL_CM1   ||
            || tr.starts_with("add_library(") || tr.starts_with("function(")                                         // | || [B.2] HCL_CM2   ||
            || tr.starts_with("add_test(")                                                                           // | || [B.2] HCL_CM2B  ||
            || (tr.starts_with("omnicode_add_") && tr.contains("_probe("));                                          // | || [B.2] HCL_CM3   ||
    }                                                                                                                // | || [B.2] HCL_CME   ||
    if kind == MetadataFileKind::Asm {                                                                               // | || [B.2] HCL_AS0   ||
        return tr.starts_with("%error") || tr.starts_with(".error")                                                  // | || [B.2] HCL_AS1   ||
            || tr.ends_with("_self_audit:");                                                                         // | || [B.2] HCL_AS2   ||
    }                                                                                                                // | || [B.2] HCL_ASE   ||
    false                                                                                                            // | || [B.2] HCL_FL    ||
}                                                                                                                    // | || [B.2] FN_HCLE   ||
/**
 * Scans active TOML, Slate, Frame, and Tablet Block 5 lines for Cargo profiles, closing tables,
 * `t4_state`, closing `role`, and single/multi-line `baton_consumers` lists.
 *
 * # Arguments
 * - `active`: Stripped active payload line.
 * - `alow`: Lowercased copy of `active`.
 * - `cur_sec`: Mutable current table/section name.
 * - `in_baton`: Mutable continuation flag for multi-line bracketed `baton_consumers` arrays.
 * - `baton_buf`: Mutable accumulator buffer for multi-line bracketed arrays.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with observed tables and key values.
 *
 * # Returns
 * `()`; mutates cursor state and `prof` in place.
 *
 * # Panics & Invariants
 * Never panics; clears `baton_buf` immediately upon matching closing `]`.
 *
 * # Diagnostic & DAR Codes
 * Populates observed Block 5 state cross-checked under
 * `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.2] DOC_SCP   ||
fn scan_closing_profiles_and_state(                                                                                  // | || [B.2] FN_SCP    ||
    active: &str, alow: &str, cur_sec: &mut String, in_baton: &mut bool, baton_buf: &mut String,                     // | || [B.2] SCP_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.2] SCP_A2    ||
) {                                                                                                                  // | || [B.2] SCP_SIG   ||
    let norm: String = alow.chars().filter(|c| !c.is_whitespace()).collect();                                        // | || [B.2] SCP_NM    ||
    let is_hdr = norm.starts_with('[') && norm.ends_with(']') && !norm.contains('=');                                // | || [B.2] SCP_HD    ||
    let sec = if is_hdr { norm.trim_matches(|c| c == '[' || c == ']') } else { "" };                                 // | || [B.2] SCP_SC    ||
    if sec == "profile.dev" { prof.has_profile_dev = true; }                                                         // | || [B.2] SCP_PD    ||
    else if sec == "profile.release" { prof.has_profile_release = true; }                                            // | || [B.2] SCP_PR    ||
    else if sec == "profile.bench" { prof.has_profile_bench = true; }                                                // | || [B.2] SCP_PB    ||
    if sec == "closing" || sec.starts_with("closing.") { prof.has_closing_table = true; }                            // | || [B.2] SCP_CL    ||
    if sec == "package.metadata.closing" || sec.starts_with("package.metadata.closing.") {                           // | || [B.2] SCP_PK    ||
        prof.has_pkg_closing_table = true;                                                                           // | || [B.2] SCP_PK1   ||
    }                                                                                                                // | || [B.2] SCP_PKE   ||
    if sec == "term" { prof.has_cargo_term_table = true; }                                                           // | || [B.2] SCP_TM    ||
    if *in_baton {                                                                                                   // | || [B.2] SCP_BA0   ||
        baton_buf.push(' '); baton_buf.push_str(active);                                                             // | || [B.2] SCP_BA1   ||
        if active.contains(']') {                                                                                    // | || [B.2] SCP_BA2   ||
            prof.observed_baton_consumers = Some(count_bracket_items(baton_buf));                                    // | || [B.2] SCP_BA3   ||
            *in_baton = false; baton_buf.clear();                                                                    // | || [B.2] SCP_BA4   ||
        }                                                                                                            // | || [B.2] SCP_BA5   ||
        return;                                                                                                      // | || [B.2] SCP_BA6   ||
    }                                                                                                                // | || [B.2] SCP_BAE   ||
    if is_hdr { *cur_sec = sec.to_string(); }                                                                        // | || [B.2] SCP_CS    ||
    let uw = active.strip_prefix('[').and_then(|s| s.strip_suffix(']'))                                              // | || [B.2] SCP_UW0   ||
        .filter(|i| i.contains(":=") || i.contains("=>")).map_or(active, str::trim);                                 // | || [B.2] SCP_UW1   ||
    for so in uw.split("::") {                                                                                       // | || [B.2] SCP_LP1   ||
        for seg in so.split('|') {                                                                                   // | || [B.2] SCP_LP2   ||
            let st = seg.trim().trim_start_matches(['[', '<', '{', ' '])                                             // | || [B.2] SCP_ST    ||
                .trim_end_matches(['>', '}', ' ']);                                                                  // | || [B.2] SCP_ST1   ||
            let Some((lhs, rhs)) = split_closing_kv(st) else { continue; };                                          // | || [B.2] SCP_KV    ||
            if lhs == "t4_state" {                                                                                   // | || [B.2] SCP_T40   ||
                let cl = rhs.trim().trim_end_matches(']').trim().trim_matches('"').to_string();                      // | || [B.2] SCP_T41   ||
                if !cl.is_empty() { prof.observed_t4_state = Some(cl); }                                             // | || [B.2] SCP_T42   ||
            } else if lhs == "role"                                                                                  // | || [B.2] SCP_RL0   ||
                && matches!(cur_sec.as_str(), "closing.handoff" | "package.metadata.closing")                        // | || [B.2] SCP_RL0B  ||
            {                                                                                                        // | || [B.2] SCP_RL0C  ||
                let cl = rhs.trim().trim_end_matches(']').trim().trim_matches('"').to_string();                      // | || [B.2] SCP_RL1   ||
                if !cl.is_empty() { prof.observed_closing_role = Some(cl); }                                         // | || [B.2] SCP_RL2   ||
            } else if (lhs == "baton_consumers" || lhs == "downstream_consumers") && !*in_baton {                    // | || [B.2] SCP_BC0   ||
                if rhs.contains('[') {                                                                               // | || [B.2] SCP_BC1   ||
                    baton_buf.clear(); baton_buf.push_str(rhs);                                                      // | || [B.2] SCP_BC2   ||
                    if rhs.contains(']') {                                                                           // | || [B.2] SCP_BC3   ||
                        prof.observed_baton_consumers = Some(count_bracket_items(baton_buf));                        // | || [B.2] SCP_BC4   ||
                        baton_buf.clear();                                                                           // | || [B.2] SCP_BC5   ||
                    } else { *in_baton = true; }                                                                     // | || [B.2] SCP_BC6   ||
                } else {                                                                                             // | || [B.2] SCP_BC7   ||
                    let csv = rhs.trim().trim_end_matches(',').trim();                                               // | || [B.2] SCP_BC8   ||
                    let cnt = csv.split(',').map(str::trim).filter(|s| !s.is_empty()).count();                       // | || [B.2] SCP_BC9   ||
                    if cnt > 0 { prof.observed_baton_consumers = Some(cnt); }                                        // | || [B.2] SCP_BCA   ||
                }                                                                                                    // | || [B.2] SCP_BCB   ||
            }                                                                                                        // | || [B.2] SCP_BCE   ||
        }                                                                                                            // | || [B.2] SCP_LP2E  ||
    }                                                                                                                // | || [B.2] SCP_LP1E  ||
}                                                                                                                    // | || [B.2] FN_SCPE   ||
/**
 * Splits a closing key-value segment across `:=`, `=>`, `=`, or whitelisted `:` operators.
 *
 * # Arguments
 * - `line`: Trimmed active key-value segment from Block 5 or Block 4.
 *
 * # Returns
 * `Some((key, value))` trimmed slices when a recognized operator is present, else `None`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; restricts `:` splitting to `t4_state` and consumer keys.
 *
 * # Diagnostic & DAR Codes
 * Pure parser helper feeding Block 5 honesty validation (`[Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.2] DOC_SKV   ||
fn split_closing_kv(line: &str) -> Option<(&str, &str)> {                                                            // | || [B.2] FN_SKV    ||
    for op in [":=", "=>", "="] {                                                                                    // | || [B.2] SKV_OP    ||
        if let Some((l, r)) = line.split_once(op) { return Some((l.trim(), r.trim())); }                             // | || [B.2] SKV_OP1   ||
    }                                                                                                                // | || [B.2] SKV_OPE   ||
    let (lhs, rhs) = line.split_once(':')?;                                                                          // | || [B.2] SKV_CL    ||
    let k = lhs.trim();                                                                                              // | || [B.2] SKV_K     ||
    if matches!(k, "t4_state" | "baton_consumers" | "downstream_consumers") {                                        // | || [B.2] SKV_OK    ||
        Some((k, rhs.trim()))                                                                                        // | || [B.2] SKV_OK1   ||
    } else { None }                                                                                                  // | || [B.2] SKV_OK2   ||
}                                                                                                                    // | || [B.2] FN_SKVE   ||
/**
 * Counts non-empty comma-separated items enclosed between the first `[` and last `]` in `buf`.
 *
 * # Arguments
 * - `buf`: Single- or multi-line bracketed array string (for example `baton_consumers`).
 *
 * # Returns
 * Number of non-empty trimmed items inside `[...]`, or `0` when brackets are absent or empty.
 *
 * # Panics & Invariants
 * Never panics; guards `end <= start + 1` before slicing; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Feeds `check_baton_consumers_honesty` under `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.2] DOC_CBI   ||
fn count_bracket_items(buf: &str) -> usize {                                                                         // | || [B.2] FN_CBI    ||
    let Some(start) = buf.find('[') else { return 0; };                                                              // | || [B.2] CBI_S     ||
    let end = buf.rfind(']').unwrap_or(buf.len());                                                                   // | || [B.2] CBI_E     ||
    if end <= start + 1 { return 0; }                                                                                // | || [B.2] CBI_EM    ||
    buf[start + 1..end].split(',').map(str::trim).filter(|s| !s.is_empty()).count()                                  // | || [B.2] CBI_CNT   ||
}                                                                                                                    // | || [B.2] FN_CBIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Closing Contract Honesty & Scanner T4 Evaluator | Z=0 HONESTY ]-------------------------------+ || [B.3] HONESTY   ||
// || | DOC: WHAT - Cross-checks `@closing_contract` against live Block 5 state and maps profile to `ClosingScanStatus`.| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Catches Commit Law breaches, fake witnesses, Shell/JSON/JSONC drift & class mismatches instantly.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Modular class validator + key-value honesty checks + `eval_closing_scan_status` pure evaluator.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `verify_closing_contract_consistency` & `eval_closing_scan_status` ([MIN/REQ]) ]------------------- | || [B.3.1] HONESTY ||
// || | - - [ Group B.3.1.a: Class Honesty, Commit Law Honesty & T4 Status Evaluator ] - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Validates the `@closing_contract` `class=<root>[.<subclass>]` value against `kind`, path
 * conventions, and `rules`, recording contradictions on `prof`.
 *
 * # Arguments
 * - `v`: Declared `class` attribute value from `@closing_contract`.
 * - `path`: Optional target file path for filename and extension cross-checks.
 * - `kind`: Classified [`MetadataFileKind`] selecting the format-specific class validator.
 * - `cmake_mod`: Precomputed CMake module-vs-orchestrator flag when `kind == Cmake`.
 * - `rules`: Active [`RuleSet`] holding allowed class and subclass rosters.
 * - `prof`: Mutable [`ClosingContractProfile`] collecting class contradictions.
 *
 * # Returns
 * `()`; dispatches cleanly across all 16 file kinds.
 *
 * # Panics & Invariants
 * Never panics; uses `split_class_and_subclass` to reject malformed dotted syntax first.
 *
 * # Diagnostic & DAR Codes
 * Contradictions map downstream in `closing::verify` to
 * `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VCC   ||
#[allow(clippy::too_many_lines)]                                                                                     // | || [B.3] VCC_AL    ||
fn validate_closing_class_value(                                                                                     // | || [B.3] FN_VCC    ||
    v: &str, path: Option<&Path>, kind: MetadataFileKind, cmake_mod: Option<bool>, rules: &RuleSet,                  // | || [B.3] VCC_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] VCC_A2    ||
) {                                                                                                                  // | || [B.3] VCC_SIG   ||
    let (root, sub) = match split_class_and_subclass(v) {                                                            // | || [B.3] VCC_SP    ||
        Ok(p) => p,                                                                                                  // | || [B.3] VCC_OK    ||
        Err(m) => { prof.contradictions.push(format!("@closing_contract {m}")); return; }                            // | || [B.3] VCC_ERR   ||
    };                                                                                                               // | || [B.3] VCC_SPE   ||
    let fname = path.and_then(|p| p.file_name()).and_then(|s| s.to_str()).unwrap_or("");                             // | || [B.3] VCC_FN    ||
    let ext = path.and_then(|p| p.extension())                                                                       // | || [B.3] VCC_EX    ||
        .and_then(|s| s.to_str()).map(str::to_ascii_lowercase);                                                      // | || [B.3] VCC_EX1   ||
    match kind {                                                                                                     // | || [B.3] VCC_MT    ||
        MetadataFileKind::Shell => {                                                                                 // | || [B.3] VCC_SH0   ||
            if matches!(v, "bash_script" | "bash_runner") { return; }                                                // | || [B.3] VCC_SHL   ||
            if root != "shell_closing" {                                                                             // | || [B.3] VCC_SH1   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_SH2A  ||
                    "@closing_contract declares unknown Shell class '{}' ",                                          // | || [B.3] VCC_SH2B  ||
                    "(expected shell_closing.<script|runner>)"), v));                                                // | || [B.3] VCC_SH2C  ||
            } else if let Some(s) = sub && !matches!(s, "script" | "runner") {                                       // | || [B.3] VCC_SH3   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_SH4A  ||
                    "@closing_contract declares unknown Shell subclass '{}' ",                                       // | || [B.3] VCC_SH4B  ||
                    "(allowed: [\"script\", \"runner\"])"), s));                                                     // | || [B.3] VCC_SH4C  ||
            }                                                                                                        // | || [B.3] VCC_SH5   ||
        }                                                                                                            // | || [B.3] VCC_SHE   ||
        MetadataFileKind::Json => {                                                                                  // | || [B.3] VCC_JS0   ||
            if root != "json_closing" {                                                                              // | || [B.3] VCC_JS1   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_JS2A  ||
                    "@closing_contract declares unknown JSON class '{}' ",                                           // | || [B.3] VCC_JS2B  ||
                    "(expected json_closing.<contract|registry>)"), v));                                             // | || [B.3] VCC_JS2C  ||
            } else if let Some(s) = sub && !matches!(s, "contract" | "registry") {                                   // | || [B.3] VCC_JS3   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_JS4A  ||
                    "@closing_contract declares unknown JSON subclass '{}' ",                                        // | || [B.3] VCC_JS4B  ||
                    "(allowed: [\"contract\", \"registry\"])"), s));                                                 // | || [B.3] VCC_JS4C  ||
            }                                                                                                        // | || [B.3] VCC_JS5   ||
        }                                                                                                            // | || [B.3] VCC_JSE   ||
        MetadataFileKind::Jsonc => {                                                                                 // | || [B.3] VCC_JC0   ||
            if root != "jsonc_closing" {                                                                             // | || [B.3] VCC_JC1   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_JC2A  ||
                    "@closing_contract declares unknown JSONC class '{}' ",                                          // | || [B.3] VCC_JC2B  ||
                    "(expected jsonc_closing.<config|tooling>)"), v));                                               // | || [B.3] VCC_JC2C  ||
            } else if let Some(s) = sub && !matches!(s, "config" | "tooling") {                                      // | || [B.3] VCC_JC3   ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCC_JC4A  ||
                    "@closing_contract declares unknown JSONC subclass '{}' ",                                       // | || [B.3] VCC_JC4B  ||
                    "(allowed: [\"config\", \"tooling\"])"), s));                                                    // | || [B.3] VCC_JC4C  ||
            }                                                                                                        // | || [B.3] VCC_JC5   ||
        }                                                                                                            // | || [B.3] VCC_JCE   ||
        MetadataFileKind::Asm => {                                                                                   // | || [B.3] VCC_AS0   ||
            let subs = &["nasm", "gas", "boot", "probe", "include"][..];                                             // | || [B.3] VCC_AS1   ||
            if root != "asm_closing" {                                                                               // | || [B.3] VCC_AS2   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_AS3   ||
                    "@closing_contract declares unknown ASM class '{v}' (expected asm_closing.*)"));                 // | || [B.3] VCC_AS4   ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.3] VCC_AS5   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_AS6   ||
                    "@closing_contract declares unknown ASM subclass '{s}' ({subs:?})"));                            // | || [B.3] VCC_AS7   ||
            }                                                                                                        // | || [B.3] VCC_AS8   ||
        }                                                                                                            // | || [B.3] VCC_ASE   ||
        MetadataFileKind::Ld => {                                                                                    // | || [B.3] VCC_LD0   ||
            let subs = &["linker", "kernel", "firmware", "script"][..];                                              // | || [B.3] VCC_LD1   ||
            if root != "ld_closing" {                                                                                // | || [B.3] VCC_LD2   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_LD3   ||
                    "@closing_contract declares unknown LD class '{v}' (expected ld_closing.*)"));                   // | || [B.3] VCC_LD4   ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.3] VCC_LD5   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_LD6   ||
                    "@closing_contract declares unknown LD subclass '{s}' ({subs:?})"));                             // | || [B.3] VCC_LD7   ||
            }                                                                                                        // | || [B.3] VCC_LD8   ||
        }                                                                                                            // | || [B.3] VCC_LDE   ||
        MetadataFileKind::Systemd => {                                                                               // | || [B.3] VCC_SY0   ||
            let subs = &["service", "timer", "socket", "target", "path", "mount"][..];                               // | || [B.3] VCC_SY1   ||
            if root != "systemd_closing" {                                                                           // | || [B.3] VCC_SY2   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_SY3   ||
                    "@closing_contract declares unknown Systemd class '{v}'"));                                      // | || [B.3] VCC_SY4   ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.3] VCC_SY5   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_SY6   ||
                    "@closing_contract declares unknown Systemd subclass '{s}' ({subs:?})"));                        // | || [B.3] VCC_SY7   ||
            }                                                                                                        // | || [B.3] VCC_SY8   ||
        }                                                                                                            // | || [B.3] VCC_SYE   ||
        MetadataFileKind::Yaml => {                                                                                  // | || [B.3] VCC_YM0   ||
            let subs = &["config", "workflow", "schema"][..];                                                        // | || [B.3] VCC_YM1   ||
            if root != "yaml_closing" {                                                                              // | || [B.3] VCC_YM2   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_YM3   ||
                    "@closing_contract declares unknown YAML class '{v}'"));                                         // | || [B.3] VCC_YM4   ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.3] VCC_YM5   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_YM6   ||
                    "@closing_contract declares unknown YAML subclass '{s}' ({subs:?})"));                           // | || [B.3] VCC_YM7   ||
            }                                                                                                        // | || [B.3] VCC_YM8   ||
        }                                                                                                            // | || [B.3] VCC_YME   ||
        MetadataFileKind::Modelfile => {                                                                             // | || [B.3] VCC_MF0   ||
            let subs = &["vocal_organ", "verifier", "agent"][..];                                                    // | || [B.3] VCC_MF1   ||
            if root != "modelfile_closing" {                                                                         // | || [B.3] VCC_MF2   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_MF3   ||
                    "@closing_contract declares unknown Modelfile class '{v}'"));                                    // | || [B.3] VCC_MF4   ||
            } else if let Some(s) = sub && !subs.contains(&s) {                                                      // | || [B.3] VCC_MF5   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCC_MF6   ||
                    "@closing_contract declares unknown Modelfile subclass '{s}' ({subs:?})"));                      // | || [B.3] VCC_MF7   ||
            }                                                                                                        // | || [B.3] VCC_MF8   ||
        }                                                                                                            // | || [B.3] VCC_MFE   ||
        MetadataFileKind::Generic | MetadataFileKind::Adoc | MetadataFileKind::Md => {}                              // | || [B.3] VCC_GN    ||
        MetadataFileKind::Cmake => validate_cmake_closing_class(                                                     // | || [B.3] VCC_CM    ||
            v, root, sub, cmake_mod, rules, prof),                                                                   // | || [B.3] VCC_CM1   ||
        MetadataFileKind::Slate => validate_slate_closing_class(v, root, sub, fname, rules, prof),                   // | || [B.3] VCC_SL    ||
        MetadataFileKind::Frame => validate_frame_closing_class(v, root, sub, fname, prof),                          // | || [B.3] VCC_FR    ||
        MetadataFileKind::Tablet => validate_tablet_closing_class(v, root, sub, rules, prof),                        // | || [B.3] VCC_TB    ||
        MetadataFileKind::Toml => validate_toml_closing_class(                                                       // | || [B.3] VCC_TM    ||
            v, root, sub, path, fname, rules, prof),                                                                 // | || [B.3] VCC_TM1   ||
        MetadataFileKind::Makefile => validate_makefile_closing_class(                                               // | || [B.3] VCC_MK    ||
            v, root, sub, fname, rules, prof),                                                                       // | || [B.3] VCC_MK1   ||
        MetadataFileKind::C => validate_c_closing_class(                                                             // | || [B.3] VCC_C     ||
            v, root, sub, ext.as_deref(), fname, rules, prof),                                                       // | || [B.3] VCC_C1    ||
        MetadataFileKind::Rust => validate_rg_closing_class(                                                         // | || [B.3] VCC_RS0   ||
            v, root, sub, &rules.closing_rust_classes, &rules.rust_subclasses,                                       // | || [B.3] VCC_RS1   ||
            "rust_closing", "Rust", prof),                                                                           // | || [B.3] VCC_RS2   ||
        MetadataFileKind::Go => validate_rg_closing_class(v, root, sub, &rules.closing_go_classes,                   // | || [B.3] VCC_GO0   ||
            &rules.go_subclasses, "go_closing", "Go", prof),                                                         // | || [B.3] VCC_GO1   ||
        _ => {}                                                                                                      // | || [B.3] VCC_DF    ||
    }                                                                                                                // | || [B.3] VCC_MTE   ||
}                                                                                                                    // | || [B.3] FN_VCCE   ||
/**
 * Validates CMake Block 5 `class` (`cmake_closing.<orchestrator|module>` and legacy equivalents)
 * against `CMakeLists.txt` vs `*.cmake` file paths.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `cmake_mod`: `Some(true)` for `*.cmake`, `Some(false)` for `CMakeLists.txt`, or `None`.
 * - `rules`: Active [`RuleSet`] holding `closing_cmake_classes`.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; appends contradictions onto `prof.contradictions` when mismatched.
 *
 * # Panics & Invariants
 * Never panics; rejects subclass suffixes on legacy bare CMake classes cleanly.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VCM   ||
fn validate_cmake_closing_class(                                                                                     // | || [B.3] FN_VCM    ||
    v: &str, root: &str, sub: Option<&str>, cmake_mod: Option<bool>, rules: &RuleSet,                                // | || [B.3] VCM_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] VCM_A2    ||
) {                                                                                                                  // | || [B.3] VCM_SIG   ||
    const SUBS: &[&str] = &["orchestrator", "module"];                                                               // | || [B.3] VCM_SB    ||
    if !rules.closing_cmake_classes.iter().any(|c| c == root) {                                                      // | || [B.3] VCM_0     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VCM_1     ||
            "@closing_contract declares unknown CMake class '{v}' (allowed: {:?})",                                  // | || [B.3] VCM_2     ||
            rules.closing_cmake_classes));                                                                           // | || [B.3] VCM_2B    ||
    } else if root == "cmake_closing" {                                                                              // | || [B.3] VCM_3     ||
        if let Some(s) = sub {                                                                                       // | || [B.3] VCM_4     ||
            if !SUBS.contains(&s) {                                                                                  // | || [B.3] VCM_5     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VCM_6     ||
                    "@closing_contract declares unknown CMake subclass '{s}' (allowed: {SUBS:?})"));                 // | || [B.3] VCM_7     ||
            } else if cmake_mod == Some(true) && s != "module" {                                                     // | || [B.3] VCM_8     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCM_9A    ||
                    "@closing_contract declares class={} on CMake module (*.cmake); ",                               // | || [B.3] VCM_9B    ||
                    "expected class=cmake_closing.module or legacy class=cmake_module"), v));                        // | || [B.3] VCM_9C    ||
            } else if cmake_mod == Some(false) && s != "orchestrator" {                                              // | || [B.3] VCM_A     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VCM_BA    ||
                    "@closing_contract declares class={} on CMakeLists.txt; ",                                       // | || [B.3] VCM_BB    ||
                    "expected class=cmake_closing.orchestrator or legacy ",                                          // | || [B.3] VCM_BC    ||
                    "class=cmake_orchestrator"), v));                                                                // | || [B.3] VCM_BD    ||
            }                                                                                                        // | || [B.3] VCM_C     ||
        }                                                                                                            // | || [B.3] VCM_D     ||
    } else if sub.is_some() {                                                                                        // | || [B.3] VCM_E     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VCM_FA    ||
            "@closing_contract legacy class={} cannot take subclass ",                                               // | || [B.3] VCM_FB    ||
            "(use class=cmake_closing.<orchestrator|module>)"), v));                                                 // | || [B.3] VCM_FC    ||
    } else if cmake_mod == Some(true) && root != "cmake_module" {                                                    // | || [B.3] VCM_G     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VCM_HA    ||
            "@closing_contract declares class={} on CMake module (*.cmake); ",                                       // | || [B.3] VCM_HB    ||
            "expected class=cmake_closing.module or legacy class=cmake_module"), v));                                // | || [B.3] VCM_HC    ||
    } else if cmake_mod == Some(false) && root != "cmake_orchestrator" {                                             // | || [B.3] VCM_I     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VCM_JA    ||
            "@closing_contract declares class={} on CMakeLists.txt; ",                                               // | || [B.3] VCM_JB    ||
            "expected class=cmake_closing.orchestrator or legacy ",                                                  // | || [B.3] VCM_JC    ||
            "class=cmake_orchestrator"), v));                                                                        // | || [B.3] VCM_JD    ||
    }                                                                                                                // | || [B.3] VCM_K     ||
}                                                                                                                    // | || [B.3] FN_VCME   ||
/**
 * Validates Slate Block 5 `class` (`slate_closing.*` or supported TOML/Cargo closing aliases)
 * against `cargo.slate`, `config.slate`, `cmake.slate`, and live closing tables.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `fname`: Target file basename for filename-to-subclass verification.
 * - `rules`: Active [`RuleSet`] holding Slate, TOML, and Cargo closing rosters.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; mutates `prof.contradictions` on mismatch.
 *
 * # Panics & Invariants
 * Never panics; verifies table presence (`closing*`, `package.metadata.closing*`, `term`).
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VSL   ||
fn validate_slate_closing_class(                                                                                     // | || [B.3] FN_VSL    ||
    v: &str, root: &str, sub: Option<&str>, fname: &str,                                                             // | || [B.3] VSL_A1    ||
    rules: &RuleSet, prof: &mut ClosingContractProfile,                                                              // | || [B.3] VSL_A2    ||
) {                                                                                                                  // | || [B.3] VSL_SIG   ||
    if rules.closing_slate_classes.iter().any(|c| c == root) {                                                       // | || [B.3] VSL_0     ||
        if let Some(s) = sub {                                                                                       // | || [B.3] VSL_1     ||
            if !rules.closing_slate_subclasses.iter().any(|c| c == s) {                                              // | || [B.3] VSL_2     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VSL_3     ||
                    "@closing_contract declares unknown Slate subclass '{s}' (allowed: {:?})",                       // | || [B.3] VSL_4     ||
                    rules.closing_slate_subclasses));                                                                // | || [B.3] VSL_5     ||
            } else if fname.eq_ignore_ascii_case("cargo.slate") && s != "cargo_manifest" {                           // | || [B.3] VSL_6     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VSL_7A    ||
                    "@closing_contract class={} conflicts with cargo.slate ",                                        // | || [B.3] VSL_7B    ||
                    "(expected class=slate_closing.cargo_manifest)"), v));                                           // | || [B.3] VSL_7C    ||
            } else if fname.eq_ignore_ascii_case("config.slate") && s != "cargo_config" {                            // | || [B.3] VSL_8     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VSL_9A    ||
                    "@closing_contract class={} conflicts with config.slate ",                                       // | || [B.3] VSL_9B    ||
                    "(expected class=slate_closing.cargo_config)"), v));                                             // | || [B.3] VSL_9C    ||
            } else if fname.eq_ignore_ascii_case("cmake.slate") && s != "cmake" {                                    // | || [B.3] VSL_A     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VSL_B     ||
                    "@closing_contract class={} conflicts with cmake.slate ",                                        // | || [B.3] VSL_C     ||
                    "(expected class=slate_closing.cmake)"), v));                                                    // | || [B.3] VSL_CB    ||
            } else if s == "cargo_manifest" && !prof.has_pkg_closing_table {                                         // | || [B.3] VSL_D     ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VSL_EA    ||
                    "@closing_contract claims class=slate_closing.cargo_manifest ",                                  // | || [B.3] VSL_EB    ||
                    "without [ [package.metadata.closing*] ]").into());                                              // | || [B.3] VSL_EC    ||
            } else if s == "cargo_config" && !prof.has_cargo_term_table && !prof.has_closing_table {                 // | || [B.3] VSL_F     ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VSL_GA    ||
                    "@closing_contract claims class=slate_closing.cargo_config ",                                    // | || [B.3] VSL_GB    ||
                    "without [ [term] ] or [ [closing.*] ]").into());                                                // | || [B.3] VSL_GC    ||
            }                                                                                                        // | || [B.3] VSL_H     ||
        } else if !prof.has_closing_table && !prof.has_pkg_closing_table                                             // | || [B.3] VSL_I     ||
            && !prof.has_cargo_term_table                                                                            // | || [B.3] VSL_I1    ||
        {                                                                                                            // | || [B.3] VSL_IB    ||
            prof.contradictions.push(concat!(                                                                        // | || [B.3] VSL_J     ||
                "@closing_contract claims class=slate_closing ",                                                     // | || [B.3] VSL_K     ||
                "without closing/term slate tables").into());                                                        // | || [B.3] VSL_K1    ||
        }                                                                                                            // | || [B.3] VSL_L     ||
    } else if rules.closing_toml_classes.iter().any(|c| c == root) {                                                 // | || [B.3] VSL_M     ||
        let al = if root == "cargo_closing" { &rules.closing_cargo_subclasses }                                      // | || [B.3] VSL_N     ||
            else { &rules.closing_toml_subclasses };                                                                 // | || [B.3] VSL_O     ||
        if let Some(s) = sub && !al.iter().any(|c| c == s) {                                                         // | || [B.3] VSL_P     ||
            prof.contradictions.push(format!(concat!(                                                                // | || [B.3] VSL_Q     ||
                "@closing_contract declares unknown subclass '{}' for '{}' ",                                        // | || [B.3] VSL_R     ||
                "(allowed: {:?})"), s, root, al));                                                                   // | || [B.3] VSL_RB    ||
        } else if root == "toml_closing" && !prof.has_closing_table {                                                // | || [B.3] VSL_S     ||
            prof.contradictions.push(concat!("@closing_contract claims class=toml_closing ",                         // | || [B.3] VSL_TA    ||
                "without [closing.*] tables").into());                                                               // | || [B.3] VSL_TB    ||
        } else if root == "cargo_closing"                                                                            // | || [B.3] VSL_U     ||
            && !prof.has_pkg_closing_table && !prof.has_cargo_term_table                                             // | || [B.3] VSL_U1    ||
        {                                                                                                            // | || [B.3] VSL_UB    ||
            prof.contradictions.push(concat!(                                                                        // | || [B.3] VSL_VA    ||
                "@closing_contract claims class=cargo_closing without ",                                             // | || [B.3] VSL_VB    ||
                "[package.metadata.closing*] or [term]").into());                                                    // | || [B.3] VSL_VC    ||
        }                                                                                                            // | || [B.3] VSL_W     ||
    } else {                                                                                                         // | || [B.3] VSL_X     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VSL_Y     ||
            "@closing_contract key 'class={v}' unsupported for Slate Closing"));                                     // | || [B.3] VSL_YB    ||
    }                                                                                                                // | || [B.3] VSL_Z     ||
}                                                                                                                    // | || [B.3] FN_VSLE   ||
/**
 * Validates `.frame` Block 5 `class` (`frame_closing.<track|module|house>`) against `track.frame`
 * and presence of `+==[ closing.* ]==+` sections.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `fname`: Target file basename (`track.frame` check).
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; mutates `prof.contradictions` on unsupported class, subclass, or missing closing table.
 *
 * # Panics & Invariants
 * Never panics; pins allowed Frame subclasses strictly to `track`, `module`, and `house`.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VFR   ||
fn validate_frame_closing_class(                                                                                     // | || [B.3] FN_VFR    ||
    v: &str, root: &str, sub: Option<&str>, fname: &str, prof: &mut ClosingContractProfile,                          // | || [B.3] VFR_A1    ||
) {                                                                                                                  // | || [B.3] VFR_SIG   ||
    const SUBS: &[&str] = &["track", "module", "house"];                                                             // | || [B.3] VFR_SB    ||
    if root == "frame_closing" {                                                                                     // | || [B.3] VFR_0     ||
        if let Some(s) = sub {                                                                                       // | || [B.3] VFR_1     ||
            if !SUBS.contains(&s) {                                                                                  // | || [B.3] VFR_2     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VFR_3     ||
                    "@closing_contract declares unknown Frame subclass '{s}' (allowed: {SUBS:?})"));                 // | || [B.3] VFR_4     ||
            } else if fname.eq_ignore_ascii_case("track.frame") && s != "track" {                                    // | || [B.3] VFR_5     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VFR_6A    ||
                    "@closing_contract class={} conflicts with track.frame ",                                        // | || [B.3] VFR_6B    ||
                    "(expected class=frame_closing.track)"), v));                                                    // | || [B.3] VFR_6C    ||
            }                                                                                                        // | || [B.3] VFR_7     ||
        }                                                                                                            // | || [B.3] VFR_8     ||
        if !prof.has_closing_table {                                                                                 // | || [B.3] VFR_9     ||
            prof.contradictions.push(concat!(                                                                        // | || [B.3] VFR_A     ||
                "@closing_contract claims class=frame_closing ",                                                     // | || [B.3] VFR_B     ||
                "without +==[ closing.* ]==+ sections").into());                                                     // | || [B.3] VFR_BB    ||
        }                                                                                                            // | || [B.3] VFR_C     ||
    } else {                                                                                                         // | || [B.3] VFR_D     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VFR_EA    ||
            "@closing_contract key 'class={}' unsupported for Frame Closing ",                                       // | || [B.3] VFR_EB    ||
            "(expected frame_closing.<track|module|house>)"), v));                                                   // | || [B.3] VFR_EC    ||
    }                                                                                                                // | || [B.3] VFR_F     ||
}                                                                                                                    // | || [B.3] FN_VFRE   ||
/**
 * Validates `.tablet` Block 5 `class` (`tablet_closing.<subclass>` and legacy `toml_closing.*`)
 * against allowed Tablet and TOML subclass tables.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `rules`: Active [`RuleSet`] holding `closing_toml_subclasses`.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; appends contradictions onto `prof.contradictions` on unknown class or subclass.
 *
 * # Panics & Invariants
 * Never panics; enforces exact canonical Tablet subclass whitelist.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VTB   ||
fn validate_tablet_closing_class(                                                                                    // | || [B.3] FN_VTB    ||
    v: &str, root: &str, sub: Option<&str>, rules: &RuleSet, prof: &mut ClosingContractProfile,                      // | || [B.3] VTB_A1    ||
) {                                                                                                                  // | || [B.3] VTB_SIG   ||
    const SUBS: &[&str] = &["abi", "data", "error_codes", "profile", "config", "rules", "rule"];                     // | || [B.3] VTB_SB    ||
    if root == "tablet_closing" {                                                                                    // | || [B.3] VTB_0     ||
        if let Some(s) = sub && !SUBS.contains(&s) {                                                                 // | || [B.3] VTB_1     ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] VTB_2     ||
                "@closing_contract declares unknown Tablet subclass '{s}' (allowed: {SUBS:?})"));                    // | || [B.3] VTB_3     ||
        }                                                                                                            // | || [B.3] VTB_4     ||
    } else if root == "toml_closing" {                                                                               // | || [B.3] VTB_5     ||
        if let Some(s) = sub && !rules.closing_toml_subclasses.iter().any(|c| c == s) {                              // | || [B.3] VTB_6     ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] VTB_7     ||
                "@closing_contract declares unknown legacy Tablet subclass '{s}' (allowed: {:?})",                   // | || [B.3] VTB_8     ||
                rules.closing_toml_subclasses));                                                                     // | || [B.3] VTB_9     ||
        }                                                                                                            // | || [B.3] VTB_A     ||
    } else {                                                                                                         // | || [B.3] VTB_B     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VTB_CA    ||
            "@closing_contract key 'class={}' unsupported for Tablet Closing ",                                      // | || [B.3] VTB_CB    ||
            "(expected tablet_closing.<subclass>)"), v));                                                            // | || [B.3] VTB_CC    ||
    }                                                                                                                // | || [B.3] VTB_D     ||
}                                                                                                                    // | || [B.3] FN_VTBE   ||
/**
 * Validates TOML Block 5 `class` (`toml_closing.*` vs `cargo_closing.<manifest|config>`) against
 * `Cargo.toml`, `.cargo/config.toml`, `track.toml`, hash ledger paths, and live Block 5 tables.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `path`: Optional filesystem path for Cargo manifest/config discrimination.
 * - `fname`: Target file basename (`track.toml` and `scripture_hash_ledger.toml` checks).
 * - `rules`: Active [`RuleSet`] holding TOML and Cargo closing class/subclass rosters.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; appends contradictions onto `prof.contradictions` on conflict.
 *
 * # Panics & Invariants
 * Never panics; enforces strict `cargo_closing.config` ban on `[package.metadata.closing*]`.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VTM   ||
fn validate_toml_closing_class(                                                                                      // | || [B.3] FN_VTM    ||
    v: &str, root: &str, sub: Option<&str>, path: Option<&Path>, fname: &str, rules: &RuleSet,                       // | || [B.3] VTM_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] VTM_A2    ||
) {                                                                                                                  // | || [B.3] VTM_SIG   ||
    let cm = path.is_some_and(is_cargo_manifest_toml_path);                                                          // | || [B.3] VTM_CM    ||
    let cc = path.is_some_and(is_cargo_config_toml_path);                                                            // | || [B.3] VTM_CC    ||
    let cs = cm || cc;                                                                                               // | || [B.3] VTM_CS    ||
    if !rules.closing_toml_classes.iter().any(|c| c == root) {                                                       // | || [B.3] VTM_0     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VTM_1     ||
            "@closing_contract key 'class={v}' unsupported for TOML Closing"));                                      // | || [B.3] VTM_1B    ||
    } else if root == "toml_closing" {                                                                               // | || [B.3] VTM_2     ||
        if cs {                                                                                                      // | || [B.3] VTM_3     ||
            let exp = if cc { "config" } else { "manifest" };                                                        // | || [B.3] VTM_4     ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] VTM_5     ||
                concat!("@closing_contract class={} conflicts with Cargo-strict TOML ",                              // | || [B.3] VTM_6A    ||
                    "(expected class=cargo_closing.{})"), v, exp));                                                  // | || [B.3] VTM_6B    ||
        } else if let Some(s) = sub {                                                                                // | || [B.3] VTM_7     ||
            if !rules.closing_toml_subclasses.iter().any(|c| c == s) {                                               // | || [B.3] VTM_8     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VTM_9     ||
                    "@closing_contract declares unknown TOML subclass '{s}' (allowed: {:?})",                        // | || [B.3] VTM_A     ||
                    rules.closing_toml_subclasses));                                                                 // | || [B.3] VTM_B     ||
            } else if fname.eq_ignore_ascii_case("track.toml") && s != "track" {                                     // | || [B.3] VTM_C     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VTM_D     ||
                    "@closing_contract class={} conflicts with track.toml ",                                         // | || [B.3] VTM_E     ||
                    "(expected class=toml_closing.track)"), v));                                                     // | || [B.3] VTM_EB    ||
            } else if fname.eq_ignore_ascii_case("scripture_hash_ledger.toml") && s != "ledger" {                    // | || [B.3] VTM_F     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VTM_GA    ||
                    "@closing_contract class={} conflicts with hash ledger ",                                        // | || [B.3] VTM_GB    ||
                    "(expected class=toml_closing.ledger)"), v));                                                    // | || [B.3] VTM_GC    ||
            }                                                                                                        // | || [B.3] VTM_H     ||
        }                                                                                                            // | || [B.3] VTM_I     ||
        if !prof.has_closing_table {                                                                                 // | || [B.3] VTM_J     ||
            prof.contradictions.push(concat!("@closing_contract claims class=toml_closing ",                         // | || [B.3] VTM_KA    ||
                "without [closing.*] tables").into());                                                               // | || [B.3] VTM_KB    ||
        }                                                                                                            // | || [B.3] VTM_L     ||
    } else if root == "cargo_closing" {                                                                              // | || [B.3] VTM_M     ||
        if path.is_some() && !cs {                                                                                   // | || [B.3] VTM_N     ||
            prof.contradictions.push(format!(concat!(                                                                // | || [B.3] VTM_O     ||
                "@closing_contract class={} used on non-Cargo TOML ",                                                // | || [B.3] VTM_P     ||
                "(expected class=toml_closing)"), v));                                                               // | || [B.3] VTM_PB    ||
        } else if let Some(s) = sub {                                                                                // | || [B.3] VTM_Q     ||
            if !rules.closing_cargo_subclasses.iter().any(|c| c == s) {                                              // | || [B.3] VTM_R     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VTM_S     ||
                    "@closing_contract declares unknown Cargo subclass '{s}' (allowed: {:?})",                       // | || [B.3] VTM_T     ||
                    rules.closing_cargo_subclasses));                                                                // | || [B.3] VTM_U     ||
            } else if cm && s != "manifest" {                                                                        // | || [B.3] VTM_V     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VTM_WA    ||
                    "@closing_contract class={} conflicts with Cargo.toml ",                                         // | || [B.3] VTM_WB    ||
                    "(expected class=cargo_closing.manifest)"), v));                                                 // | || [B.3] VTM_WC    ||
            } else if cc && s != "config" {                                                                          // | || [B.3] VTM_X     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VTM_YA    ||
                    "@closing_contract class={} conflicts with .cargo/config.toml ",                                 // | || [B.3] VTM_YB    ||
                    "(expected class=cargo_closing.config)"), v));                                                   // | || [B.3] VTM_YC    ||
            } else if s == "manifest" && !prof.has_pkg_closing_table {                                               // | || [B.3] VTM_Z0    ||
                prof.contradictions.push(                                                                            // | || [B.3] VTM_Z1    ||
                    concat!("@closing_contract claims class=cargo_closing.manifest ",                                // | || [B.3] VTM_Z2A   ||
                        "without [package.metadata.closing*]").into());                                              // | || [B.3] VTM_Z2B   ||
            } else if s == "config" {                                                                                // | || [B.3] VTM_Z3    ||
                if !prof.has_cargo_term_table {                                                                      // | || [B.3] VTM_Z4    ||
                    prof.contradictions.push(concat!(                                                                // | || [B.3] VTM_Z5    ||
                        "@closing_contract claims class=cargo_closing.config ",                                      // | || [B.3] VTM_Z6    ||
                        "without [term]").into());                                                                   // | || [B.3] VTM_Z6B   ||
                }                                                                                                    // | || [B.3] VTM_Z7    ||
                if prof.has_pkg_closing_table {                                                                      // | || [B.3] VTM_Z8    ||
                    prof.contradictions.push(concat!(                                                                // | || [B.3] VTM_Z9A   ||
                        "@closing_contract class=cargo_closing.config forbids ",                                     // | || [B.3] VTM_Z9B   ||
                        "[package.metadata.closing*] (keep C.2..C.3 [RESERVED])").into());                           // | || [B.3] VTM_Z9C   ||
                }                                                                                                    // | || [B.3] VTM_ZA    ||
            }                                                                                                        // | || [B.3] VTM_ZB    ||
        } else if !prof.has_pkg_closing_table && !prof.has_cargo_term_table {                                        // | || [B.3] VTM_ZC    ||
            prof.contradictions.push(concat!(                                                                        // | || [B.3] VTM_ZDA   ||
                "@closing_contract claims class=cargo_closing without ",                                             // | || [B.3] VTM_ZDB   ||
                "[package.metadata.closing*] or [term]").into());                                                    // | || [B.3] VTM_ZDC   ||
        }                                                                                                            // | || [B.3] VTM_ZE    ||
    }                                                                                                                // | || [B.3] VTM_END   ||
}                                                                                                                    // | || [B.3] FN_VTME   ||
/**
 * Validates Makefile Block 5 `class` (`makefile_closing.<hub|forwarder>` and legacy aliases)
 * against forwarder template naming and allowed Makefile subclasses.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `fname`: Target file basename for forwarder conflict detection.
 * - `rules`: Active [`RuleSet`] holding `closing_makefile_classes` and `makefile_subclasses`.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; mutates `prof.contradictions` on mismatch.
 *
 * # Panics & Invariants
 * Never panics; rejects subclass suffixes on legacy bare Makefile classes.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VMK   ||
fn validate_makefile_closing_class(                                                                                  // | || [B.3] FN_VMK    ||
    v: &str, root: &str, sub: Option<&str>, fname: &str,                                                             // | || [B.3] VMK_A1    ||
    rules: &RuleSet, prof: &mut ClosingContractProfile,                                                              // | || [B.3] VMK_A2    ||
) {                                                                                                                  // | || [B.3] VMK_SIG   ||
    let is_fwd = fname.to_ascii_lowercase().contains("forwarder");                                                   // | || [B.3] VMK_FW    ||
    if !rules.closing_makefile_classes.iter().any(|c| c == root) {                                                   // | || [B.3] VMK_0     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VMK_1A    ||
            "@closing_contract declares unknown Makefile class '{}' ",                                               // | || [B.3] VMK_1B    ||
            "(expected makefile_closing.<hub|forwarder>)"), v));                                                     // | || [B.3] VMK_1C    ||
    } else if root == "makefile_closing" {                                                                           // | || [B.3] VMK_2     ||
        if let Some(s) = sub {                                                                                       // | || [B.3] VMK_3     ||
            if !rules.makefile_subclasses.iter().any(|c| c == s) {                                                   // | || [B.3] VMK_4     ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VMK_5     ||
                    "@closing_contract declares unknown Makefile subclass '{s}' (allowed: {:?})",                    // | || [B.3] VMK_6     ||
                    rules.makefile_subclasses));                                                                     // | || [B.3] VMK_7     ||
            } else if is_fwd && s != "forwarder" {                                                                   // | || [B.3] VMK_8     ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VMK_9A    ||
                    "@closing_contract class={} conflicts with forwarder ",                                          // | || [B.3] VMK_9B    ||
                    "template (expected class=makefile_closing.forwarder)"), v));                                    // | || [B.3] VMK_9C    ||
            }                                                                                                        // | || [B.3] VMK_A     ||
        }                                                                                                            // | || [B.3] VMK_B     ||
    } else if sub.is_some() {                                                                                        // | || [B.3] VMK_C     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VMK_D     ||
            "@closing_contract legacy class={} cannot take subclass ",                                               // | || [B.3] VMK_E     ||
            "(use makefile_closing.<hub|forwarder>)"), v));                                                          // | || [B.3] VMK_EB    ||
    }                                                                                                                // | || [B.3] VMK_F     ||
}                                                                                                                    // | || [B.3] FN_VMKE   ||
/**
 * Validates C/C++ Block 5 `class` (`c_closing.*`, `cpp_closing.*`, and legacy bare classes)
 * against `.h`/`.c`/`.hpp`/`.cpp` extensions and sub-orchestrator naming.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `ext`: Optional lowercased file extension for C vs C++ and header vs unit verification.
 * - `fname`: Target file basename (`_sub_orchestrator.` check).
 * - `rules`: Active [`RuleSet`] holding `closing_c_classes` and `c_subclasses`.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; mutates `prof.contradictions` on extension, class, or subclass conflict.
 *
 * # Panics & Invariants
 * Never panics; forbids C++ classes on `.h`/`.c` files and C classes on C++ extensions.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VC    ||
fn validate_c_closing_class(                                                                                         // | || [B.3] FN_VC     ||
    v: &str, root: &str, sub: Option<&str>, ext: Option<&str>, fname: &str, rules: &RuleSet,                         // | || [B.3] VC_A1     ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] VC_A2     ||
) {                                                                                                                  // | || [B.3] VC_SIG    ||
    let is_so = fname.to_ascii_lowercase().contains("_sub_orchestrator.");                                           // | || [B.3] VC_SO     ||
    if !rules.closing_c_classes.iter().any(|c| c == root) {                                                          // | || [B.3] VC_0      ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VC_1      ||
            "@closing_contract declares unknown C/C++ class '{v}' (allowed: {:?})",                                  // | || [B.3] VC_2      ||
            rules.closing_c_classes));                                                                               // | || [B.3] VC_2B     ||
    } else if matches!(root, "c_closing" | "cpp_closing") {                                                          // | || [B.3] VC_3      ||
        let is_cr = root == "cpp_closing";                                                                           // | || [B.3] VC_CR     ||
        let mismatch = match ext {                                                                                   // | || [B.3] VC_MM0    ||
            Some("h" | "c") => is_cr,                                                                                // | || [B.3] VC_MM1    ||
            Some("hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx") => !is_cr,                                             // | || [B.3] VC_MM2    ||
            _ => false,                                                                                              // | || [B.3] VC_MM3    ||
        };                                                                                                           // | || [B.3] VC_MM4    ||
        if mismatch && let Some(e) = ext {                                                                           // | || [B.3] VC_MM5    ||
            let exp = if is_cr { "c_closing" } else { "cpp_closing" };                                               // | || [B.3] VC_MM6    ||
            prof.contradictions.push(format!(concat!(                                                                // | || [B.3] VC_MM7    ||
                "@closing_contract class={} conflicts with .{} file ",                                               // | || [B.3] VC_MM8    ||
                "(expected class={}.<subclass>)"), v, e, exp));                                                      // | || [B.3] VC_MM8B   ||
        } else if let Some(s) = sub {                                                                                // | || [B.3] VC_SB0    ||
            let lang = if is_cr { "C++" } else { "C" };                                                              // | || [B.3] VC_SB1    ||
            if !rules.c_subclasses.iter().any(|c| c == s) {                                                          // | || [B.3] VC_SB2    ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VC_SB3    ||
                    concat!("@closing_contract declares unknown {} subclass '{}' ",                                  // | || [B.3] VC_SB4A   ||
                        "(allowed: {:?})"), lang, s, rules.c_subclasses));                                           // | || [B.3] VC_SB4B   ||
            } else if is_so && s != "sub_orchestrator" {                                                             // | || [B.3] VC_SB5    ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VC_SB6A   ||
                    "@closing_contract class={} conflicts with sub-orchestrator ",                                   // | || [B.3] VC_SB6B   ||
                    "template (expected class={}.sub_orchestrator)"), v, root));                                     // | || [B.3] VC_SB6C   ||
            } else if matches!(ext, Some("h" | "hpp" | "hh" | "hxx"))                                                // | || [B.3] VC_SB7    ||
                && !matches!(s, "base" | "header" | "sub_orchestrator"                                               // | || [B.3] VC_SB8    ||
                    | "orchestrator" | "reader" | "abi")                                                             // | || [B.3] VC_SB8B   ||
            {                                                                                                        // | || [B.3] VC_SB9    ||
                prof.contradictions.push(format!(concat!(                                                            // | || [B.3] VC_SBAA   ||
                    "@closing_contract declares class={} on header ",                                                // | || [B.3] VC_SBAB   ||
                    "(expected base|header|sub_orchestrator|orchestrator|",                                          // | || [B.3] VC_SBAC   ||
                    "reader|abi)"), v));                                                                             // | || [B.3] VC_SBAD   ||
            } else if matches!(ext, Some("c" | "cpp" | "cc" | "cxx"))                                                // | || [B.3] VC_SBB    ||
                && !matches!(s, "unit" | "entry" | "probe")                                                          // | || [B.3] VC_SBB2   ||
            {                                                                                                        // | || [B.3] VC_SBB3   ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] VC_SBC    ||
                    "@closing_contract declares class={v} on unit (expected unit|entry|probe)"));                    // | || [B.3] VC_SBD    ||
            }                                                                                                        // | || [B.3] VC_SBE    ||
        }                                                                                                            // | || [B.3] VC_SBF    ||
    } else if sub.is_some() {                                                                                        // | || [B.3] VC_LG0    ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] VC_LG1A   ||
            "@closing_contract legacy class={} cannot take subclass ",                                               // | || [B.3] VC_LG1B   ||
            "(use c_closing.<subclass> or cpp_closing.<subclass>)"), v));                                            // | || [B.3] VC_LG1C   ||
    } else if let Some(e) = ext {                                                                                    // | || [B.3] VC_EX0    ||
        let al: &[&str] = match e {                                                                                  // | || [B.3] VC_EX1    ||
            "h" => &["c_header", "c_sub_orchestrator"], "c" => &["c_unit", "c_probe"],                               // | || [B.3] VC_EX2    ||
            "hpp" | "hh" | "hxx" => &["cpp_header", "cpp_sub_orchestrator"],                                         // | || [B.3] VC_EX3    ||
            "cpp" | "cc" | "cxx" => &["cpp_unit", "cpp_probe"], _ => &[],                                            // | || [B.3] VC_EX4    ||
        };                                                                                                           // | || [B.3] VC_EX5    ||
        if !al.is_empty() && !al.contains(&root) {                                                                   // | || [B.3] VC_EX6    ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] VC_EX7    ||
                "@closing_contract declares class={v} on .{e} file (expected one of {al:?})"));                      // | || [B.3] VC_EX8    ||
        }                                                                                                            // | || [B.3] VC_EX9    ||
    }                                                                                                                // | || [B.3] VC_END    ||
}                                                                                                                    // | || [B.3] FN_VCE    ||
/**
 * Validates Rust or Go Block 5 `class` (`rust_closing.<sub|...>` / `go_closing.<sub|...>`)
 * against the configured class and subclass allowlists.
 *
 * # Arguments
 * - `v`: Full raw `class` string.
 * - `root`: Root class prefix before any `.`.
 * - `sub`: Optional subclass suffix after `.`.
 * - `classes`: Allowed root classes from `RuleSet`.
 * - `subs`: Allowed subclasses for `canon` from `RuleSet`.
 * - `canon`: Canonical dotted root (`"rust_closing"` or `"go_closing"`).
 * - `label`: Human language label (`"Rust"` or `"Go"`) for diagnostic clarity.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; appends contradictions onto `prof.contradictions` when unknown or mismatched.
 *
 * # Panics & Invariants
 * Never panics; rejects subclass suffixes attached to legacy bare class names.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_VRG   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.3] ALW_VRG   ||
fn validate_rg_closing_class(                                                                                        // | || [B.3] FN_VRG    ||
    v: &str, root: &str, sub: Option<&str>, classes: &[String], subs: &[String],                                     // | || [B.3] VRG_A1    ||
    canon: &str, label: &str, prof: &mut ClosingContractProfile,                                                     // | || [B.3] VRG_A2    ||
) {                                                                                                                  // | || [B.3] VRG_SIG   ||
    if !classes.iter().any(|c| c == root) {                                                                          // | || [B.3] VRG_0     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VRG_1     ||
            "@closing_contract declares unknown {label} class '{v}' (allowed: {classes:?})"));                       // | || [B.3] VRG_2     ||
    } else if root == canon {                                                                                        // | || [B.3] VRG_3     ||
        if let Some(s) = sub && !subs.iter().any(|c| c == s) {                                                       // | || [B.3] VRG_4     ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] VRG_5     ||
                "@closing_contract declares unknown {label} subclass '{s}' (allowed: {subs:?})"));                   // | || [B.3] VRG_6     ||
        }                                                                                                            // | || [B.3] VRG_7     ||
    } else if sub.is_some() {                                                                                        // | || [B.3] VRG_8     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] VRG_9     ||
            "@closing_contract legacy class={v} cannot take subclass (use {canon}.<subclass>)"));                    // | || [B.3] VRG_A     ||
    }                                                                                                                // | || [B.3] VRG_B     ||
}                                                                                                                    // | || [B.3] FN_VRGE   ||
/**
 * Cross-checks every declared `@closing_contract` key against live observed Block 5 state,
 * witnesses, Commit Law, class/subclass rules, and C++ `-fno-exceptions/-fno-rtti` discipline.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] governing language-specific honesty checks.
 * - `path`: Optional target file path for class/subclass path cross-checks.
 * - `cmake_mod`: Optional CMake module flag when `kind == Cmake`.
 * - `rules`: Active [`RuleSet`] holding enum, class, and subclass allowlists.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with all detected contradictions.
 *
 * # Returns
 * `()`; populates `prof.contradictions` in deterministic `BTreeMap` key order.
 *
 * # Panics & Invariants
 * Never panics; checks C++ exception/RTTI ban even when `declared_contract` is empty.
 *
 * # Diagnostic & DAR Codes
 * Contradictions map downstream in `closing::verify` to:
 * - `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]` (general contract honesty drift).
 * - `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` (`commit_mode` / `proof_bound` breach).
 * - `[E-CLOS-0505 | Tryte5 244/0xF4 Rollback]` (`class` / `subclass` conflict).
 */                                                                                                                  // | || [B.3] DOC_VHC   ||
#[allow(clippy::too_many_lines)]                                                                                     // | || [B.3] VHC_AL    ||
fn verify_closing_contract_consistency(                                                                              // | || [B.3] FN_VHC    ||
    kind: MetadataFileKind, path: Option<&Path>, cmake_mod: Option<bool>, rules: &RuleSet,                           // | || [B.3] VHC_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] VHC_A2    ||
) {                                                                                                                  // | || [B.3] VHC_SIG   ||
    if prof.observed_cpp_exception_or_rtti {                                                                         // | || [B.3] VHC_CP    ||
        prof.contradictions.push(concat!(                                                                            // | || [B.3] VHC_CP1   ||
            "C++ Block 5 violates -fno-exceptions/-fno-rtti discipline ",                                            // | || [B.3] VHC_CP2   ||
            "(throw/try/catch/RTTI)").into());                                                                       // | || [B.3] VHC_CP2B  ||
    }                                                                                                                // | || [B.3] VHC_CPE   ||
    if prof.declared_contract.is_empty() { return; }                                                                 // | || [B.3] VHC_EM    ||
    let entries: Vec<(String, String)> = prof.declared_contract.iter()                                               // | || [B.3] VHC_EN0   ||
        .map(|(k, v)| (k.clone(), v.clone())).collect();                                                             // | || [B.3] VHC_EN    ||
    for (k, v) in entries {                                                                                          // | || [B.3] VHC_LP    ||
        if v.is_empty() {                                                                                            // | || [B.3] VHC_VEM   ||
            prof.contradictions.push(format!("@closing_contract key '{k}' has empty value"));                        // | || [B.3] VHC_VEM1  ||
            continue;                                                                                                // | || [B.3] VHC_VEM2  ||
        }                                                                                                            // | || [B.3] VHC_VEME  ||
        match k.as_str() {                                                                                           // | || [B.3] VHC_MT    ||
            "archetype" => check_closing_enum(                                                                       // | || [B.3] VHC_AR0   ||
                &v, kind, &rules.closing_c_archetypes, &rules.closing_rust_archetypes,                               // | || [B.3] VHC_AR0B  ||
                &rules.closing_go_archetypes, "archetype", prof),                                                    // | || [B.3] VHC_AR1   ||
            "lifecycle" => check_closing_enum(                                                                       // | || [B.3] VHC_LC0   ||
                &v, kind, &rules.closing_c_lifecycles, &rules.closing_rust_lifecycles,                               // | || [B.3] VHC_LC0B  ||
                &rules.closing_go_lifecycles, "lifecycle", prof),                                                    // | || [B.3] VHC_LC1   ||
            "role" => {                                                                                              // | || [B.3] VHC_RL0   ||
                if let Some(ref obs) = prof.observed_closing_role && obs != &v {                                     // | || [B.3] VHC_RL1   ||
                    prof.contradictions.push(format!(concat!(                                                        // | || [B.3] VHC_RL2   ||
                        "@closing_contract claims role={} while closing table ",                                     // | || [B.3] VHC_RL3   ||
                        "declares role=\"{}\""), v, obs));                                                           // | || [B.3] VHC_RL3B  ||
                }                                                                                                    // | || [B.3] VHC_RL4   ||
                check_closing_enum(&v, kind, &rules.closing_c_roles, &rules.closing_rust_roles,                      // | || [B.3] VHC_RL5   ||
                    &rules.closing_go_roles, "role", prof);                                                          // | || [B.3] VHC_RL6   ||
            }                                                                                                        // | || [B.3] VHC_RLE   ||
            "class" => validate_closing_class_value(&v, path, kind, cmake_mod, rules, prof),                         // | || [B.3] VHC_CLS   ||
            "no_leak" if v == "true" && prof.has_block_leakage => prof.contradictions.push(concat!(                  // | || [B.3] VHC_NL0   ||
                "@closing_contract claims no_leak=true while upstream items ",                                       // | || [B.3] VHC_NL1   ||
                "leaked into Block 5").into()),                                                                      // | || [B.3] VHC_NL1B  ||
            "third_key" if v == "true" && !prof.has_third_key => prof.contradictions.push(                           // | || [B.3] VHC_3K    ||
                "@closing_contract claims third_key=true without @scripture_third_key".into()),                      // | || [B.3] VHC_3K1   ||
            "web_echo" if v == "true" && !prof.has_web_echo => prof.contradictions.push(                             // | || [B.3] VHC_WE    ||
                "@closing_contract claims web_echo=true without @scripture_web_echo".into()),                        // | || [B.3] VHC_WE1   ||
            "profiles" if v == "dev+release"                                                                         // | || [B.3] VHC_P20   ||
                && (!prof.has_profile_dev || !prof.has_profile_release) =>                                           // | || [B.3] VHC_P20B  ||
                prof.contradictions.push(                                                                            // | || [B.3] VHC_P21   ||
                    "@closing_contract claims profiles=dev+release without both profiles".into()),                   // | || [B.3] VHC_P22   ||
            "profiles" if v == "dev+release+bench"                                                                   // | || [B.3] VHC_P30   ||
                && (!prof.has_profile_dev || !prof.has_profile_release                                               // | || [B.3] VHC_P31   ||
                    || !prof.has_profile_bench) =>                                                                   // | || [B.3] VHC_P31B  ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_P32   ||
                    "@closing_contract claims profiles=dev+release+bench ",                                          // | || [B.3] VHC_P33   ||
                    "without all three profiles").into()),                                                           // | || [B.3] VHC_P33B  ||
            "double_rail" if v == "true" && !prof.has_double_rail_reverse_walk =>                                    // | || [B.3] VHC_DR0   ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_DR0B  ||
                    "@closing_contract claims double_rail=true without ",                                            // | || [B.3] VHC_DR1   ||
                    "Double-Rail reverse-walk diagnostics").into()),                                                 // | || [B.3] VHC_DR1B  ||
            "triple_rail" if v == "true" && !prof.has_triple_rail_reverse_walk =>                                    // | || [B.3] VHC_TR0   ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_TR1   ||
                    "@closing_contract claims triple_rail=true without ",                                            // | || [B.3] VHC_TR1B  ||
                    "Triple-Rail reverse-walk diagnostics (<--Body / triple_rail)").into()),                         // | || [B.3] VHC_TR2   ||
            "proof_bound" if v == "true" => check_proof_bound_honesty(prof),                                         // | || [B.3] VHC_PB    ||
            "commit_mode" => check_commit_mode_honesty(&v, prof),                                                    // | || [B.3] VHC_CM    ||
            "witness_states" => check_closing_min_count(&v, prof.observed_witness_states.len(),                      // | || [B.3] VHC_WS0   ||
                "witness_states", &prof.observed_witness_states, &mut prof.contradictions),                          // | || [B.3] VHC_WS1   ||
            "baton_consumers" => check_baton_consumers_honesty(&v, kind, prof),                                      // | || [B.3] VHC_BC    ||
            "t4_state" => check_t4_state_honesty(&v, kind, prof),                                                    // | || [B.3] VHC_T4S   ||
            "t4_positions" if !(kind == MetadataFileKind::Shell                                                      // | || [B.3] VHC_T4P0A ||
                && prof.declared_contract.get("fail_open").map(String::as_str) == Some("true")                       // | || [B.3] VHC_T4P0B ||
                && prof.declared_contract.get("class").map(String::as_str) == Some("bash_runner")                    // | || [B.3] VHC_T4P0C ||
                && prof.observed_t4_positions.len() >= 2) =>                                                         // | || [B.3] VHC_T4P0D ||
                check_closing_min_count(&v, prof.observed_t4_positions.len(),                                        // | || [B.3] VHC_T4P0  ||
                    "t4_positions", &prof.observed_t4_positions, &mut prof.contradictions),                          // | || [B.3] VHC_T4P1  ||
            "seal_macro" if v == "true" && kind == MetadataFileKind::C                                               // | || [B.3] VHC_SM    ||
                && !prof.observed_c_seal_macro => prof.contradictions.push(                                          // | || [B.3] VHC_SM0   ||
                    "@closing_contract claims seal_macro=true without #define OMNI_*".into()),                       // | || [B.3] VHC_SM1   ||
            "guard_close" if v == "true" && kind == MetadataFileKind::C                                              // | || [B.3] VHC_GC    ||
                && !prof.observed_c_guard_close => prof.contradictions.push(                                         // | || [B.3] VHC_GC0   ||
                    "@closing_contract claims guard_close=true without #endif closure".into()),                      // | || [B.3] VHC_GC1   ||
            "extern_c_close" if v == "true" && kind == MetadataFileKind::C                                           // | || [B.3] VHC_EC    ||
                && !prof.observed_c_extern_c_close => prof.contradictions.push(                                      // | || [B.3] VHC_EC1   ||
                    "@closing_contract claims extern_c_close=true without __cplusplus }".into()),                    // | || [B.3] VHC_EC2   ||
            "namespace_close" if v == "true" && kind == MetadataFileKind::C                                          // | || [B.3] VHC_NC    ||
                && !prof.observed_cpp_namespace_close => prof.contradictions.push(concat!(                           // | || [B.3] VHC_NC1   ||
                    "@closing_contract claims namespace_close=true ",                                                // | || [B.3] VHC_NC2   ||
                    "without unmatched closing `}`").into()),                                                        // | || [B.3] VHC_NC2B  ||
            "omni_null" if v == "true" && kind == MetadataFileKind::C && prof.observed_c_raw_null =>                 // | || [B.3] VHC_ON    ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_ON1   ||
                    "@closing_contract claims omni_null=true ",                                                      // | || [B.3] VHC_ON2   ||
                    "while raw `NULL` appeared in Block 5").into()),                                                 // | || [B.3] VHC_ON2B  ||
            "zero_heap" if v == "true" && prof.observed_has_heap_alloc => prof.contradictions.push(                  // | || [B.3] VHC_ZH    ||
                "@closing_contract claims zero_heap=true while heap allocator appeared".into()),                     // | || [B.3] VHC_ZH1   ||
            "readiness_probe" if v == "true"                                                                         // | || [B.3] VHC_RP0   ||
                && ((kind == MetadataFileKind::C && !prof.observed_c_readiness_probe)                                // | || [B.3] VHC_RP0B  ||
                || (kind == MetadataFileKind::Rust && !prof.observed_rust_readiness_probe)                           // | || [B.3] VHC_RP1   ||
                || (kind == MetadataFileKind::Go && !prof.observed_go_readiness_probe)                               // | || [B.3] VHC_RP2   ||
                || (kind == MetadataFileKind::Shell && !prof.observed_shell_readiness_probe)) =>                     // | || [B.3] VHC_RP3   ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_RP4   ||
                    "@closing_contract claims readiness_probe=true ",                                                // | || [B.3] VHC_RP5   ||
                    "without Ready/Status probes").into()),                                                          // | || [B.3] VHC_RP5B  ||
            "flight_card" if v == "true" && !prof.observed_flight_card =>                                            // | || [B.3] VHC_FC    ||
                prof.contradictions.push(concat!(                                                                    // | || [B.3] VHC_FC1   ||
                    "@closing_contract claims flight_card=true ",                                                    // | || [B.3] VHC_FC1B  ||
                    "without active Block 5 flight_card synthesis").into()),                                         // | || [B.3] VHC_FC1C  ||
            "module_id" if v == "true"                                                                               // | || [B.3] VHC_MI0   ||
                && ((kind == MetadataFileKind::C                                                                     // | || [B.3] VHC_MI1   ||
                    && !prof.observed_cpp_module_id && !prof.observed_c_seal_macro)                                  // | || [B.3] VHC_MI1B  ||
                    || (kind == MetadataFileKind::Rust && !prof.observed_rust_module_id)                             // | || [B.3] VHC_MI2   ||
                    || (kind == MetadataFileKind::Go && !prof.observed_go_module_id)) =>                             // | || [B.3] VHC_MI3   ||
                prof.contradictions.push(                                                                            // | || [B.3] VHC_MI4   ||
                    "@closing_contract claims module_id=true without ModuleID / *_ID const".into()),                 // | || [B.3] VHC_MI5   ||
            "audience" => check_closing_audience(&v, prof),                                                          // | || [B.3] VHC_AU    ||
            "schema_tier" if !is_valid_schema_tier(&v) => prof.contradictions.push(format!(concat!(                  // | || [B.3] VHC_ST0   ||
                "@closing_contract declares unknown schema_tier='{}' ",                                              // | || [B.3] VHC_ST1   ||
                "(minimum|standard|extended|template_schema)"), v)),                                                 // | || [B.3] VHC_ST2   ||
            "subsections" => check_closing_exact_count(                                                              // | || [B.3] VHC_SS0   ||
                &v, prof.subsections_found.len(), "subsections", &mut prof.contradictions),                          // | || [B.3] VHC_SS1   ||
            "groups" => check_closing_exact_count(                                                                   // | || [B.3] VHC_GP    ||
                &v, prof.groups_found.len(), "groups", &mut prof.contradictions),                                    // | || [B.3] VHC_GP1   ||
            _ => {}                                                                                                  // | || [B.3] VHC_DF    ||
        }                                                                                                            // | || [B.3] VHC_MTE   ||
    }                                                                                                                // | || [B.3] VHC_LPE   ||
}                                                                                                                    // | || [B.3] FN_VHCE   ||
/**
 * Validates v0.2.0 `archetype`, `lifecycle`, or `role` enum claims on C/C++, Rust, and Go
 * `@closing_contract` declarations.
 *
 * # Arguments
 * - `v`: Declared enum value string.
 * - `kind`: Classified [`MetadataFileKind`] selecting C/C++, Rust, or Go allowlist.
 * - `c_l`: Allowed C/C++ values from `RuleSet`.
 * - `r_l`: Allowed Rust values from `RuleSet`.
 * - `g_l`: Allowed Go values from `RuleSet`.
 * - `key`: Contract key name (`"archetype"`, `"lifecycle"`, or `"role"`).
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; skips non-v0.2.0 legacy contracts and non-C/Rust/Go file kinds cleanly.
 *
 * # Panics & Invariants
 * Never panics; enforces v0.2.0 enums only when `schema_tier` or dotted `class` is present.
 *
 * # Diagnostic & DAR Codes
 * Unknown enum values emit contradictions under `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CCE   ||
fn check_closing_enum(                                                                                               // | || [B.3] FN_CCE    ||
    v: &str, kind: MetadataFileKind, c_l: &[String], r_l: &[String], g_l: &[String], key: &str,                      // | || [B.3] CCE_A1    ||
    prof: &mut ClosingContractProfile,                                                                               // | || [B.3] CCE_A2    ||
) {                                                                                                                  // | || [B.3] CCE_SIG   ||
    let is_v02 = prof.declared_contract.contains_key("schema_tier")                                                  // | || [B.3] CCE_0     ||
        || prof.declared_contract.get("class").is_some_and(|c| c.contains('.'));                                     // | || [B.3] CCE_1     ||
    if !is_v02 { return; }                                                                                           // | || [B.3] CCE_2     ||
    let (al, lbl) = match kind {                                                                                     // | || [B.3] CCE_MT    ||
        MetadataFileKind::C => (c_l, "C/C++"), MetadataFileKind::Rust => (r_l, "Rust"),                              // | || [B.3] CCE_CR    ||
        MetadataFileKind::Go => (g_l, "Go"), _ => return,                                                            // | || [B.3] CCE_G     ||
    };                                                                                                               // | || [B.3] CCE_MTE   ||
    if !al.is_empty() && !al.iter().any(|x| x == v) {                                                                // | || [B.3] CCE_CH    ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] CCE_ER    ||
            "@closing_contract declares unknown v0.2.0 {lbl} {key} '{v}' (allowed: {al:?})"));                       // | || [B.3] CCE_ER1   ||
    }                                                                                                                // | || [B.3] CCE_CHE   ||
}                                                                                                                    // | || [B.3] FN_CCEE   ||
/**
 * Verifies `proof_bound=true` honesty: requires a Block 5 Proof Sheet reference in `C.3` and
 * forbids claiming `+1:PROCEED` over a non-proceed Block 4 `t4_verdict`.
 *
 * # Arguments
 * - `prof`: Mutable [`ClosingContractProfile`] inspected and updated with contradictions.
 *
 * # Returns
 * `()`; pushes contradictions onto `prof.contradictions` when Commit Law proof binding fails.
 *
 * # Panics & Invariants
 * Never panics; cross-checks `observed_t4_state` against `block4_t4_verdict` honestly.
 *
 * # Diagnostic & DAR Codes
 * Proof-bound breaches route downstream to `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_CPB   ||
fn check_proof_bound_honesty(prof: &mut ClosingContractProfile) {                                                    // | || [B.3] FN_CPB    ||
    if !prof.has_proof_sheet_binding {                                                                               // | || [B.3] CPB_0     ||
        prof.contradictions.push(                                                                                    // | || [B.3] CPB_1     ||
            "@closing_contract claims proof_bound=true without Proof Sheet binding in C.3".into());                  // | || [B.3] CPB_2     ||
    }                                                                                                                // | || [B.3] CPB_3     ||
    if prof.observed_t4_state.as_deref() == Some("+1:PROCEED")                                                       // | || [B.3] CPB_4     ||
        && matches!(                                                                                                 // | || [B.3] CPB_5     ||
            prof.block4_t4_verdict.as_deref(), Some("0:AWAIT" | "-1:ROLLBACK" | "NULL:HALT"))                        // | || [B.3] CPB_5B    ||
    {                                                                                                                // | || [B.3] CPB_6     ||
        let b4 = prof.block4_t4_verdict.as_deref().unwrap_or("unknown");                                             // | || [B.3] CPB_7     ||
        prof.contradictions.push(format!(concat!(                                                                    // | || [B.3] CPB_8A    ||
            "@closing_contract claims proof_bound=true & t4_state=+1:PROCEED ",                                      // | || [B.3] CPB_8B    ||
            "while Block 4 t4_verdict is {}"), b4));                                                                 // | || [B.3] CPB_8C    ||
    }                                                                                                                // | || [B.3] CPB_9     ||
}                                                                                                                    // | || [B.3] FN_CPBE   ||
/**
 * Verifies `commit_mode` (`pass_on`, `rest`, or `refused`) agrees with observed Block 5
 * `t4_state` and any proof-bound Block 4 `t4_verdict`.
 *
 * # Arguments
 * - `v`: Declared `commit_mode` string from `@closing_contract`.
 * - `prof`: Mutable [`ClosingContractProfile`] updated with Commit Law contradictions.
 *
 * # Returns
 * `()`; rejects invalid mode tokens or state/verdict mismatches.
 *
 * # Panics & Invariants
 * Never panics; enforces exact alignment (`pass_on` -> `+1:PROCEED`, `rest` -> `0:AWAIT`,
 * `refused` -> `-1:ROLLBACK` or `NULL:HALT`).
 *
 * # Diagnostic & DAR Codes
 * Commit Law breaches route downstream to `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_CCM   ||
fn check_commit_mode_honesty(v: &str, prof: &mut ClosingContractProfile) {                                           // | || [B.3] FN_CCM    ||
    match v {                                                                                                        // | || [B.3] CCM_MT    ||
        "pass_on" => {                                                                                               // | || [B.3] CCM_P0    ||
            if let Some(ref obs) = prof.observed_t4_state && obs != "+1:PROCEED" {                                   // | || [B.3] CCM_P1    ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] CCM_P2    ||
                    "@closing_contract claims commit_mode=pass_on while t4_state is {obs}"));                        // | || [B.3] CCM_P3    ||
            }                                                                                                        // | || [B.3] CCM_P4    ||
            if prof.declared_contract.get("proof_bound").map(String::as_str) == Some("true")                         // | || [B.3] CCM_P5    ||
                && matches!(                                                                                         // | || [B.3] CCM_P6    ||
                    prof.block4_t4_verdict.as_deref(),                                                               // | || [B.3] CCM_P6B   ||
                    Some("0:AWAIT" | "-1:ROLLBACK" | "NULL:HALT"))                                                   // | || [B.3] CCM_P6C   ||
            {                                                                                                        // | || [B.3] CCM_P7    ||
                let b4 = prof.block4_t4_verdict.as_deref().unwrap_or("unknown");                                     // | || [B.3] CCM_P8    ||
                prof.contradictions.push(format!(                                                                    // | || [B.3] CCM_P9    ||
                    "@closing_contract claims commit_mode=pass_on over Block 4 t4_verdict={b4}"));                   // | || [B.3] CCM_PA    ||
            }                                                                                                        // | || [B.3] CCM_PB    ||
        }                                                                                                            // | || [B.3] CCM_PE    ||
        "rest" => if let Some(ref obs) = prof.observed_t4_state && obs != "0:AWAIT" {                                // | || [B.3] CCM_R0    ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] CCM_R1    ||
                "@closing_contract claims commit_mode=rest while t4_state is {obs}"));                               // | || [B.3] CCM_R1B   ||
        },                                                                                                           // | || [B.3] CCM_RE    ||
        "refused" => if let Some(ref obs) = prof.observed_t4_state                                                   // | || [B.3] CCM_F0    ||
            && obs != "-1:ROLLBACK" && obs != "NULL:HALT"                                                            // | || [B.3] CCM_F0B   ||
        {                                                                                                            // | || [B.3] CCM_F0C   ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] CCM_F1    ||
                "@closing_contract claims commit_mode=refused while t4_state is {obs}"));                            // | || [B.3] CCM_F2    ||
        },                                                                                                           // | || [B.3] CCM_FE    ||
        _ => prof.contradictions.push(format!(                                                                       // | || [B.3] CCM_ER    ||
            "@closing_contract key 'commit_mode={v}' must be pass_on|rest|refused")),                                // | || [B.3] CCM_ER1   ||
    }                                                                                                                // | || [B.3] CCM_MTE   ||
}                                                                                                                    // | || [B.3] FN_CCME   ||
/**
 * Verifies that an unsigned integer minimum count claim (`witness_states` or `t4_positions`)
 * parses cleanly and does not exceed the observed count.
 *
 * # Arguments
 * - `v`: Declared unsigned integer claim string.
 * - `obs`: Observed cardinality from Block 5 scanning.
 * - `key`: Contract key name for diagnostic formatting.
 * - `set`: Observed tag set printed in mismatch diagnostics.
 * - `out`: Mutable contradiction vector receiving any error message.
 *
 * # Returns
 * `()`; pushes a contradiction on parse failure or `obs < exp`.
 *
 * # Panics & Invariants
 * Never panics; zero unsafe code.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CMC   ||
fn check_closing_min_count(                                                                                          // | || [B.3] FN_CMC    ||
    v: &str, obs: usize, key: &str, set: &BTreeSet<&'static str>, out: &mut Vec<String>,                             // | || [B.3] CMC_A1    ||
) {                                                                                                                  // | || [B.3] CMC_SIG   ||
    match v.parse::<usize>() {                                                                                       // | || [B.3] CMC_MT    ||
        Ok(exp) if obs < exp => out.push(format!(                                                                    // | || [B.3] CMC_LT    ||
            "@closing_contract claims {key}={exp}, observed {obs} ({set:?})")),                                      // | || [B.3] CMC_LT1   ||
        Err(_) => out.push(format!("@closing_contract key '{key}={v}' is not an unsigned integer")),                 // | || [B.3] CMC_ER    ||
        _ => {}                                                                                                      // | || [B.3] CMC_OK    ||
    }                                                                                                                // | || [B.3] CMC_MTE   ||
}                                                                                                                    // | || [B.3] FN_CMCE   ||
/**
 * Verifies `baton_consumers` parses as an unsigned integer and matches the live `baton_consumers`
 * list count on TOML, Slate, Frame, and Tablet files.
 *
 * # Arguments
 * - `v`: Declared `baton_consumers` integer string.
 * - `kind`: Classified [`MetadataFileKind`] governing exact-count enforcement.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; pushes contradictions on non-integer strings or observed count mismatches.
 *
 * # Panics & Invariants
 * Never panics; checks parse validity across all formats and exact match on data schemas.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CBC   ||
fn check_baton_consumers_honesty(                                                                                    // | || [B.3] FN_CBC    ||
    v: &str, kind: MetadataFileKind, prof: &mut ClosingContractProfile,                                              // | || [B.3] CBC_A1    ||
) {                                                                                                                  // | || [B.3] CBC_SIG   ||
    match v.parse::<usize>() {                                                                                       // | || [B.3] CBC_MT    ||
        Ok(exp) if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate                                   // | || [B.3] CBC_0     ||
            | MetadataFileKind::Frame | MetadataFileKind::Tablet) =>                                                 // | || [B.3] CBC_1     ||
            match prof.observed_baton_consumers                                                                      // | || [B.3] CBC_1B    ||
        {                                                                                                            // | || [B.3] CBC_2     ||
            Some(act) if act != exp => prof.contradictions.push(format!(                                             // | || [B.3] CBC_NE    ||
                "@closing_contract claims baton_consumers={exp}, found {act}")),                                     // | || [B.3] CBC_NE1   ||
            None => prof.contradictions.push(format!(                                                                // | || [B.3] CBC_NN    ||
                "@closing_contract claims baton_consumers={exp}, found none")),                                      // | || [B.3] CBC_NN1   ||
            _ => {}                                                                                                  // | || [B.3] CBC_OK    ||
        },                                                                                                           // | || [B.3] CBC_3     ||
        Err(_) => prof.contradictions.push(format!(                                                                  // | || [B.3] CBC_ER    ||
            "@closing_contract key 'baton_consumers={v}' is not an unsigned integer")),                              // | || [B.3] CBC_ER1   ||
        _ => {}                                                                                                      // | || [B.3] CBC_DF    ||
    }                                                                                                                // | || [B.3] CBC_MTE   ||
}                                                                                                                    // | || [B.3] FN_CBCE   ||
/**
 * Verifies `@closing_contract` `t4_state` agrees with live observed Block 5 `t4_state` values on
 * TOML, Slate, Frame, Tablet, and C/C++ files.
 *
 * # Arguments
 * - `v`: Declared `t4_state` string from `@closing_contract`.
 * - `kind`: Classified [`MetadataFileKind`] controlling strict vs observed comparison.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; mutates `prof.contradictions` when declared and observed `t4_state` diverge.
 *
 * # Panics & Invariants
 * Never panics; ignores kinds without active `t4_state` bindings cleanly.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CT4S  ||
fn check_t4_state_honesty(v: &str, kind: MetadataFileKind, prof: &mut ClosingContractProfile) {                      // | || [B.3] FN_CT4S   ||
    if matches!(kind, MetadataFileKind::Toml | MetadataFileKind::Slate | MetadataFileKind::Frame                     // | || [B.3] CT4S_0    ||
        | MetadataFileKind::Tablet)                                                                                  // | || [B.3] CT4S_1    ||
    {                                                                                                                // | || [B.3] CT4S_2    ||
        if prof.observed_t4_state.as_deref() != Some(v) {                                                            // | || [B.3] CT4S_3    ||
            prof.contradictions.push(format!(                                                                        // | || [B.3] CT4S_4    ||
                "@closing_contract claims t4_state={v}, observed {:?}", prof.observed_t4_state));                    // | || [B.3] CT4S_5    ||
        }                                                                                                            // | || [B.3] CT4S_6    ||
    } else if kind == MetadataFileKind::C                                                                            // | || [B.3] CT4S_7    ||
        && let Some(ref obs) = prof.observed_t4_state && obs != v                                                    // | || [B.3] CT4S_7B   ||
    {                                                                                                                // | || [B.3] CT4S_7C   ||
        prof.contradictions.push(format!("@closing_contract claims t4_state={v}, observed {obs}"));                  // | || [B.3] CT4S_8    ||
    }                                                                                                                // | || [B.3] CT4S_E    ||
}                                                                                                                    // | || [B.3] FN_CT4SE  ||
/**
 * Verifies `@closing_contract` `audience` is `dual` or `tri` and that `tri` is backed by live
 * Everyday, Intermediate, and Senior/Systems WHY prose inside Block 5.
 *
 * # Arguments
 * - `v`: Declared `audience` attribute value.
 * - `prof`: Mutable [`ClosingContractProfile`] receiving contradiction diagnostics.
 *
 * # Returns
 * `()`; appends contradictions onto `prof.contradictions` when invalid or unsupported by prose.
 *
 * # Panics & Invariants
 * Never panics; guards exact `dual` / `tri` vocabulary.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CAU   ||
fn check_closing_audience(v: &str, prof: &mut ClosingContractProfile) {                                              // | || [B.3] FN_CAU    ||
    if v == "tri" && !prof.has_tri_audience {                                                                        // | || [B.3] CAU_0     ||
        prof.contradictions.push(concat!(                                                                            // | || [B.3] CAU_1     ||
            "@closing_contract claims audience=tri without WHY + Everyday + ",                                       // | || [B.3] CAU_1B    ||
            "Intermediate + Senior/Systems prose in Block 5").into());                                               // | || [B.3] CAU_2     ||
    } else if !matches!(v, "dual" | "tri") {                                                                         // | || [B.3] CAU_3     ||
        prof.contradictions.push(format!(                                                                            // | || [B.3] CAU_4     ||
            "@closing_contract declares unknown audience='{v}' (expected dual|tri)"));                               // | || [B.3] CAU_5     ||
    }                                                                                                                // | || [B.3] CAU_E     ||
}                                                                                                                    // | || [B.3] FN_CAUE   ||
/**
 * Verifies that an exact-count `@closing_contract` claim (`subsections` or `groups`) parses as an
 * unsigned integer and equals the live observed Block 5 hierarchy count.
 *
 * # Arguments
 * - `v`: Declared unsigned integer claim string.
 * - `obs`: Observed subsection or group count in Block 5.
 * - `key`: Contract key name (`"subsections"` or `"groups"`).
 * - `out`: Mutable contradiction vector receiving any mismatch or parse error.
 *
 * # Returns
 * `()`; appends to `out` on parse error or `exp != obs`.
 *
 * # Panics & Invariants
 * Never panics; pure numeric equality check.
 *
 * # Diagnostic & DAR Codes
 * Mismatches route downstream to `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [B.3] DOC_CEC   ||
fn check_closing_exact_count(v: &str, obs: usize, key: &str, out: &mut Vec<String>) {                                // | || [B.3] FN_CEC    ||
    match v.parse::<usize>() {                                                                                       // | || [B.3] CEC_MT    ||
        Ok(exp) if exp != obs => out.push(format!(                                                                   // | || [B.3] CEC_NE    ||
            "@closing_contract claims {key}={exp} while Block 5 declares {obs}")),                                   // | || [B.3] CEC_NE1   ||
        Err(_) => out.push(format!("@closing_contract key '{key}={v}' is not a valid uint")),                        // | || [B.3] CEC_ER    ||
        _ => {}                                                                                                      // | || [B.3] CEC_OK    ||
    }                                                                                                                // | || [B.3] CEC_MTE   ||
}                                                                                                                    // | || [B.3] FN_CECE   ||
/**
 * Evaluates an extracted [`ClosingContractProfile`] into [`ClosingScanStatus`].
 *
 * # Arguments
 * - `prof`: Reference to an extracted [`ClosingContractProfile`].
 *
 * # Returns
 * [`ClosingScanStatus::Rollback`] on missing banner or hard scan faults,
 * [`ClosingScanStatus::Proceed`] on framed or contract-backed clean profiles, or
 * [`ClosingScanStatus::Await`] on clean minimal Block 5 banners.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; deterministic pure classification.
 *
 * # Diagnostic & DAR Codes
 * - Missing banner, port drift, contradiction, or leakage -> `Rollback`
 *   (`[E-CLOS-0501 | Tryte5 244/0xF4 Rollback]`, `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`,
 *   `[E-CLOS-0503 | Tryte5 251/0xFB TrapParityCrc]`, or
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`).
 * - Framed Closing Frame or non-empty `@closing_contract` with zero faults -> `Proceed`
 *   (`[Tryte5 246/0xF6 Proceed]`).
 * - Clean minimal Block 5 banner awaiting enrichment -> `Await` (`[Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.3] DOC_EVS   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVS    ||
pub fn eval_closing_scan_status(prof: &ClosingContractProfile) -> ClosingScanStatus {                                // | || [B.3] FN_EVS    ||
    if !prof.has_block5_banner || prof.has_hard_scan_faults() {                                                      // | || [B.3] EVS_RB    ||
        return ClosingScanStatus::Rollback;                                                                          // | || [B.3] EVS_RB1   ||
    }                                                                                                                // | || [B.3] EVS_RBE   ||
    if prof.has_140_frame || !prof.declared_contract.is_empty() { ClosingScanStatus::Proceed }                       // | || [B.3] EVS_PR    ||
    else { ClosingScanStatus::Await }                                                                              // ==| || [B.3] EVS_AW    ||
}                                                                                                                    // | || [B.3] FN_EVSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Reads Block 5 shipping docks fairly across code, Shell, JSON, JSONC & plain text.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Unifies C.0..C.5 room parsing, 4-state witness detection, Commit Law checks &    : || [B.4] INTERMED  ||
// ||   :   `@closing_contract` honesty across all 16 file kinds inside one leaf cleanly beneath `closing::verify`.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6E (`0x02`) `rust_body.lib` leaf (`no_leak=true`) extending        : || [B.4] ENGINE    ||
// ||   :   Block 5 scanning to Shell `*_is_ready`/`main`/`exec`, pure JSON & inside-root `//` JSONC closing beams.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Closing Scanner Proof & Self-Audit  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.lib  : Rung-6E (`0x02`) static ABI calipers, 4-grain scanner self-audit & 16B Proof Sheet. | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x02` & seals.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `closing_scan_self_audit` over pure JSON & Shell leak traps.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad Gate & DAR : `closing_scan_triad_gate` + 4-row DAR fault routing table.      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` tests for JSON, JSONC, Shell & Generic grains.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `closing_scan_proof_sheet` releasing leaf baton `0x02`.         | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Downward Interlock Calipers | Z=0 STATIC ]---------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B FlightCard, 16B ProofSheet, Rev 5, baton `0x02`, `METADATA_SEALED` & `CLOSING_TYPES_SEALED`| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures scanner cannot drift in size or bypass lower-leaf seals at compile time.                    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn closing_scan_static_proof() -> bool`.               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: POD Size, Rev 5, Baton `0x02` & Downward Interlocks ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<ClosingScanFlightCard>() == 12);                                          // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<ClosingScanFlightCard>() == 4);                                          // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<ClosingScanProofSheet>() == 16);                                          // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<ClosingScanProofSheet>() == 4);                                          // | || [A.1] AL_PS     ||
const _: () = assert!(CLOSING_SCAN_REV == 5 && CLOSING_SCAN_BATON_BIT == 0x02);                                      // | || [A.1] PIN_REV   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_DWN0  ||
    METADATA_SEALED == 1 && CLOSING_TYPES_SEALED == 1 && closing_types_static_proof()                                // | || [A.1] PIN_DWN   ||
);                                                                                                                   // | || [A.1] PIN_DWN1  ||
/**
 * Compile-time `const` proof certifying Rung-6E (`0x02`) `closing::scan` ABI sizes and downward
 * interlock on `METADATA_SEALED` and `CLOSING_TYPES_SEALED`.
 *
 * # Arguments
 * Takes no arguments; evaluates compile-time POD and downward seal constants exclusively.
 *
 * # Returns
 * `true` when `ClosingScanFlightCard` (`12` B), `ClosingScanProofSheet` (`16` B),
 * `CLOSING_SCAN_REV` (`5`), `CLOSING_SCAN_BATON_BIT` (`0x02`), downward seals, and
 * `CLOSING_SCAN_MODULE_ID` all hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap). Any mismatch trips Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - All pins verified -> `[Tryte5 246/0xF6 Proceed]`.
 * - Any pin broken -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn closing_scan_static_proof() -> bool {                                                                   // | || [A.1] FN_SP     ||
    core::mem::size_of::<ClosingScanFlightCard>() == 12                                                              // | || [A.1] SP_FC     ||
        && core::mem::size_of::<ClosingScanProofSheet>() == 16                                                       // | || [A.1] SP_PS     ||
        && CLOSING_SCAN_REV == 5                                                                                     // | || [A.1] SP_REV    ||
        && CLOSING_SCAN_BATON_BIT == 0x02                                                                            // | || [A.1] SP_BTN    ||
        && METADATA_SEALED == 1                                                                                      // | || [A.1] SP_MT     ||
        && CLOSING_TYPES_SEALED == 1                                                                                 // | || [A.1] SP_TY     ||
        && closing_types_static_proof()                                                                              // | || [A.1] SP_TSP    ||
        && !CLOSING_SCAN_MODULE_ID.is_empty()                                                                      // ==| || [A.1] SP_ID     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Live Four-Grain Scanner Self-Audit Probe | Z=0 VALIDATE ]-----------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs in-memory Block 5 probes over pure RFC-8259 JSON and Shell Block 4 leak trapping.              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies both pure-JSON closing extraction and Shell Block-4 leak isolation before grading.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-I/O calls to `extract_closing_profile_with_rules` + `eval_closing_scan_status`.                | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Four-Grain Scanner Self-Audit ([STD]) ]---------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `closing_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a zero-I/O self-audit over `closing::scan` verifying pure RFC-8259 JSON `"block_5_closing"`,
 * 4-state witness counting, and Shell Block-4 `*_self_audit() {` leakage trapping cleanly.
 *
 * # Arguments
 * Takes no arguments; runs deterministic in-memory JSON and Shell fixtures under default rules.
 *
 * # Returns
 * `Ok(())` when static calipers, clean JSON extraction, and Shell leak trapping all agree.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")` if any ABI pin, clean probe, or leakage probe misclassifies.
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O and non-destructive across all in-memory probes.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit green -> `[Tryte5 246/0xF6 Proceed]`.
 * - Self-audit fault -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn closing_scan_self_audit() -> Result<(), &'static str> {                                                       // | || [A.2] FN_SA     ||
    if !closing_scan_static_proof() { return Err("E-CLOS-0506"); }                                                   // | || [A.2] SA_SP     ||
    let rules = RuleSet::default();                                                                                  // | || [A.2] SA_RUL    ||
    let ok_json = concat!(                                                                                           // | || [A.2] SA_JS0    ||
        "{\n  \"block_5_closing\": {\n    \"_doc\": { \"why\": \"p\" },\n",                                          // | || [A.2] SA_JS1    ||
        "    \"c0_closing_ledger\": {},\n",                                                                          // | || [A.2] SA_JS1B   ||
        "    \"c1_readiness\": { \"status\": \"READY\" },\n    \"c2_t4_exits\": {\n",                                // | || [A.2] SA_JS2    ||
        "      \"proceed\": \"+1:PROCEED\", \"await\": \"0:AWAIT\", \"rollback\": \"-1:ROLLBACK\",",                 // | || [A.2] SA_JS3    ||
        " \"halt\": \"NULL:HALT\"\n    },\n    \"c5_witnesses\": {\n",                                               // | || [A.2] SA_JS4    ||
        "      \"witness_proceed\": \"a\", ",                                                                        // | || [A.2] SA_JS4B   ||
        "\"witness_await\": \"b\", \"witness_rollback\": \"c\", \"witness_halt\": \"d\"\n    },\n",                  // | || [A.2] SA_JS5    ||
        "    \"closing_contract\": { \"class\": \"json_closing.contract\", ",                                        // | || [A.2] SA_JS6    ||
        "\"t4_positions\": 4 }\n  }\n}\n"                                                                            // | || [A.2] SA_JS6B   ||
    );                                                                                                               // | || [A.2] SA_JSE    ||
    let pj = extract_closing_profile_with_rules(ok_json, MetadataFileKind::Json, &rules);                            // | || [A.2] SA_PJ     ||
    if !pj.has_block5_banner || !pj.is_structured_json || pj.has_hard_scan_faults()                                  // | || [A.2] SA_J0     ||
        || pj.observed_t4_positions.len() < 4 || pj.observed_witness_states.len() < 4                                // | || [A.2] SA_J1     ||
        || eval_closing_scan_status(&pj) != ClosingScanStatus::Proceed                                               // | || [A.2] SA_J2     ||
    { return Err("E-CLOS-0506"); }                                                                                   // | || [A.2] SA_JE     ||
    let bad_sh = "# BLOCK 5: CLOSING BLOCK\nshell_self_audit() {\n  return 0\n}\n";                                  // | || [A.2] SA_SH     ||
    let ps = extract_closing_profile_with_rules(bad_sh, MetadataFileKind::Shell, &rules);                            // | || [A.2] SA_PS     ||
    if !ps.has_block_leakage || eval_closing_scan_status(&ps) != ClosingScanStatus::Rollback {                       // | || [A.2] SA_S0     ||
        return Err("E-CLOS-0506");                                                                                   // | || [A.2] SA_S1     ||
    }                                                                                                                // | || [A.2] SA_SE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Triad Gate & DAR Diagnostic Table | Z=0 ASSERT ]----------------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Enforces `closing_scan_triad_gate` over an optional extracted profile and pins DAR fault routes.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `closing::scan` O(1) proof-sheet triage before releasing leaf baton `0x02`.                   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Verifies static proof then delegates `Some(prof)` to `eval_closing_scan_status` (`None`->`Proceed`).| || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Fault Routing Table ([STD]) ]----------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `closing_scan_triad_gate` & 4-Row DAR Table ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | Clean Block 5 port/contract extracted (0 faults).   | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | CLEAR       | Clean minimal Block 5 banner awaiting STD rooms.    | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-CLOS-0502 | Missing banner, port drift, lie, or leak caught.    | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-CLOS-0506 | Broken ABI pin or scanner self-audit halts leaf.    | || [A.3] DAR_4     ||
/**
 * Triad gate pairing [`closing_scan_static_proof`] with [`eval_closing_scan_status`].
 *
 * # Arguments
 * - `prof`: Optional extracted [`ClosingContractProfile`] to classify (`None` evaluates standby).
 *
 * # Returns
 * [`ClosingScanStatus::Halt`] on caliper failure, [`eval_closing_scan_status`] for `Some(prof)`,
 * or [`ClosingScanStatus::Proceed`] when `prof` is `None` and static calipers hold.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation and deterministic across identical profile inputs.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `[Tryte5 246/0xF6 Proceed]` | `Await` -> `[Tryte5 245/0xF5 Await]`.
 * - `Rollback` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` or
 *   `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`.
 * - `Halt` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn closing_scan_triad_gate(prof: Option<&ClosingContractProfile>) -> ClosingScanStatus {                         // | || [A.3] FN_TG     ||
    if !closing_scan_static_proof() { return ClosingScanStatus::Halt; }                                              // | || [A.3] TG_H      ||
    match prof {                                                                                                     // | || [A.3] TG_MT     ||
        Some(p) => eval_closing_scan_status(p),                                                                      // | || [A.3] TG_SM     ||
        None => ClosingScanStatus::Proceed,                                                                        // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Unit Tests | Z=0 EMERGE ]----------------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline tests covering JSON, JSONC, Shell closing ports, Generic & ProofSheet/FlightCard.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 4 grains stay regression-free whenever Block 5 scanner rules evolve.                   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms inside-root `100`-col JSONC open-border Block 5 extraction
     * captures `C.0` map, 4 T4 switches, 4 witness states, third-key seal, Proof Sheet ref, and
     * `@closing_contract` class cleanly.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if JSONC Block 5 extraction or class parsing drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `[Tryte5 246/0xF6 Proceed]` extraction with zero
     * `DIAG_CLOS_0501..0505` faults.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_closing_scan_sec1_always_pass_jsonc_and_shell_port() {                                                   // | || [A.4] SEC1_PASS ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T1_R      ||
        let jc = concat!(                                                                                            // | || [A.4] T1_JC0    ||
            "{\n  // ===[ BLOCK 5: CLOSING ]============================",                                           // | || [A.4] T1_JC1    ||
            "============ tag::block-5-closing[]\n",                                                                 // | || [A.4] T1_JC1B   ||
            "  // ---[ C.0..C.4: SWITCH & CONTRACT ]--------------------",                                           // | || [A.4] T1_JC2    ||
            "------------ tag::closing-port[]\n",                                                                    // | || [A.4] T1_JC2B   ||
            "  //   +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT | ",                                              // | || [A.4] T1_JC3    ||
            "proof_sheet_ref: Block 4 A.5\n",                                                                        // | || [A.4] T1_JC3B   ||
            "  // ---[ C.5: WITNESSES ]---------------------------------",                                           // | || [A.4] T1_JC4    ||
            "------------ tag::closing-witness[]\n",                                                                 // | || [A.4] T1_JC4B   ||
            "  //   witness_proceed | witness_await | witness_rollback | witness_halt\n",                            // | || [A.4] T1_JC5    ||
            "  //   @scripture_third_key Joel 2:21 (open:WEB)\n",                                                    // | || [A.4] T1_JC6    ||
            "  // @closing_contract class=jsonc_closing.config | t4_positions=4\n",                                  // | || [A.4] T1_JC7A   ||
            "  // @closing_contract+ witness_states=4 | third_key=true\n",                                           // | || [A.4] T1_JC7B   ||
            "  // =====================================================",                                            // | || [A.4] T1_JC8    ||
            "============= end::block-5-closing[]\n}\n"                                                              // | || [A.4] T1_JC8B   ||
        );                                                                                                           // | || [A.4] T1_JCE    ||
        let p = extract_closing_profile_with_rules(jc, MetadataFileKind::Jsonc, &rules);                             // | || [A.4] T1_P      ||
        assert!(p.has_block5_banner && p.observed_jsonc_open_border && p.has_closing_map);                           // | || [A.4] T1_OB     ||
        assert_eq!(p.observed_t4_positions.len(), 4);                                                                // | || [A.4] T1_T4     ||
        assert_eq!(p.observed_witness_states.len(), 4);                                                              // | || [A.4] T1_WT     ||
        assert!(p.has_third_key && p.has_proof_sheet_binding);                                                       // | || [A.4] T1_3K     ||
        assert_eq!(p.declared_class(), Some("jsonc_closing.config"));                                                // | || [A.4] T1_CLS    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies pure JSON rejects `//` comments and Shell traps Block 4
     * `*_self_audit() {` leakage inside Block 5.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` if JSON comment drift or Shell Block 4 leakage escapes detection.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` and
     * `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]` fault detection paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_closing_scan_sec2_never_fail_rejects_json_comments_and_audit_leak() {                                    // | || [A.4] SEC2_FAIL ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T2_R      ||
        let bad_j = concat!(                                                                                         // | || [A.4] T2_BJ     ||
            "{\n  \"block_5_closing\": {\n    // illegal comment\n",                                                 // | || [A.4] T2_BJ1    ||
            "    \"c0_closing_ledger\": {}\n  }\n}\n",                                                               // | || [A.4] T2_BJ2    ||
        );                                                                                                           // | || [A.4] T2_BJ3    ||
        let pj = extract_closing_profile_with_rules(bad_j, MetadataFileKind::Json, &rules);                          // | || [A.4] T2_PJ     ||
        assert!(!pj.frame_geometry_errors.is_empty());                                                               // | || [A.4] T2_JERR   ||
        let bad_sh = "# BLOCK 5: CLOSING BLOCK\nshell_self_audit() {\n  return 0\n}\n";                              // | || [A.4] T2_BS     ||
        let ps = extract_closing_profile_with_rules(bad_sh, MetadataFileKind::Shell, &rules);                        // | || [A.4] T2_PS     ||
        assert!(ps.has_block_leakage);                                                                               // | || [A.4] T2_SERR   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): confirms clean Shell `*_is_ready()` plus `main "$@"` passes leak checks
     * and minimal `Generic` Block 5 files evaluate cleanly to [`ClosingScanStatus::Await`].
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Shell closing probes or Generic `Await` status drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[Tryte5 245/0xF5 Await]` non-blocking routing for clean minimal Generic files.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_closing_scan_sec3_invariants_shell_port_and_generic() {                                                  // | || [A.4] SEC3_INV  ||
        let rules = RuleSet::default();                                                                              // | || [A.4] T3_R      ||
        let sh = "# BLOCK 5: CLOSING BLOCK\nshell_is_ready() {\n  return 0\n}\nmain \"$@\"\n";                       // | || [A.4] T3_SH     ||
        let ps = extract_closing_profile_with_rules(sh, MetadataFileKind::Shell, &rules);                            // | || [A.4] T3_PS     ||
        assert!(                                                                                                     // | || [A.4] T3_OK0    ||
            ps.observed_shell_readiness_probe && ps.observed_shell_main_or_exec                                      // | || [A.4] T3_OK     ||
                && !ps.has_block_leakage                                                                             // | || [A.4] T3_OK1    ||
        );                                                                                                           // | || [A.4] T3_OK2    ||
        let gtx = "# BLOCK 5: CLOSING BLOCK\n# plain handoff\n";                                                     // | || [A.4] T3_GN     ||
        let pg = extract_closing_profile_with_rules(gtx, MetadataFileKind::Generic, &rules);                         // | || [A.4] T3_PG     ||
        assert_eq!(eval_closing_scan_status(&pg), ClosingScanStatus::Await);                                         // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): proves [`closing_scan_proof_sheet`], [`closing_scan_flight_card`], and
     * [`commit_closing_scan_baton`] synthesize and release leaf baton `0x02` end-to-end.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if proof validity, soundness, or baton `0x02` drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` baton `0x02` release under `[Tryte5 246/0xF6 Proceed]` (`escalation_code = 0`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_closing_scan_sec4_emergence_proof_sheet_and_commit() {                                                   // | || [A.4] SEC4_EMER ||
        let ps = closing_scan_proof_sheet(None);                                                                     // | || [A.4] T4_PS     ||
        let card = closing_scan_flight_card(None);                                                                   // | || [A.4] T4_FC     ||
        assert!(closing_scan_self_audit().is_ok());                                                                  // | || [A.4] T4_SA     ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_V      ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_S      ||
        assert_eq!(ps.earned_baton >> 16, CLOSING_SCAN_BATON_BIT);                                                   // | || [A.4] T4_BTN    ||
        assert_eq!(commit_closing_scan_baton(&card), Ok(CLOSING_SCAN_BATON_BIT));                                    // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Closing Scanner Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ClosingScanProofSheet` once (`1x`) releasing leaf baton `0x02`.                    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `closing/mod.rs` O(1) earned-baton rollup for Rung-6E leaf 2 cleanly.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 meet-semilattice and packs `CLOSING_SCAN_BATON_BIT` into high 16 bits.           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `closing_scan_proof_sheet` & Baton `0x02` ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Rung-6E (`0x02`) `closing::scan` calipers and self-audit once (`1x`), returning a
 * fixed 16-byte [`ClosingScanProofSheet`] packing `CLOSING_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `prof`: Optional extracted [`ClosingContractProfile`] evaluated by Section 3 triad gate.
 *
 * # Returns
 * A 16-byte [`ClosingScanProofSheet`] carrying section verdicts, validity/soundness, escalation
 * code (`0`, `502`, or `506`), and `earned_baton` (`0x02 << 16` when valid and `t4_verdict >= 0`).
 *
 * # Panics & Invariants
 * Never panics; runs `closing_scan_self_audit` strictly once (`1x`) with `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Valid and clear -> `escalation_code = 0` (`[Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`).
 * - Profile rollback -> `escalation_code = 502` (`[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`).
 * - Caliper or self-audit halt -> `escalation_code = 506`
 *   (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn closing_scan_proof_sheet(prof: Option<&ClosingContractProfile>) -> ClosingScanProofSheet {                    // | || [A.5] FN_PS     ||
    let sec1: i8 = if closing_scan_static_proof() { 1 } else { -2 };                                                 // | || [A.5] PS_S1     ||
    let sec2: i8 = if closing_scan_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 { closing_scan_triad_gate(prof) as i8 } else { -2 };                      // | || [A.5] PS_S3     ||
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
    let esc: u16 = if validity > 0 && t4 >= 0 { 0 } else if t4 == -1 { 502 } else { 506 };                           // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (CLOSING_SCAN_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    ClosingScanProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies Block 5 scanner reads code, Shell, pure JSON & JSONC shipping docks cleanly.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 12B/16B POD sizes, runs zero-I/O JSON/Shell leak self-audits & tests all 4  : || [A.6] INTERMED  ||
// ||   :   grains cleanly inside Block 4 without leaking test code into Block 3.                                       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-6E (`0x02`) `rust_audit.lib` bench downward over          : || [A.6] ENGINE    ||
// ||   :   `metadata` & `closing::types`, synthesizing `0x02` baton cleanly into `closing::verify` & `closing/mod.rs`. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_auditor_qa | domain=toolchain | verify=true             : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ t4_tripwires=true | four_sections=true | live_assertions=true | proof_sheet=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ dar_table=true | non_destructive=true | zero_heap=false | no_leak=true | audience=tri        : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ validate=true | schema_tier=standard | subsections=5 | groups=5                              : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Closing Scanner Leaf Port           | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [C.0] INDEX     ||
// || | - [class] rust_closing.lib : Rung-6E (`0x02`) Block 5 scanner closing port (PLAY..WITNESS).                     | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Flight & Ready: `closing_scan_flight_card` & `is_closing_scan_ready`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Rail/Diag/Tryte5   : Zero-heap `const fn` projectors over `ClosingScanFlightCard`.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Joint Baton Pin    : Compile-time `CLOSING_SCAN_SEALED = 1` pin.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Leaf Gate   : `can_commit_closing_scan` & `commit_closing_scan_baton`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `ClosingScanFlightCard` from `closing_scan_proof_sheet` once (`1x`) & ready.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `closing/mod.rs` zero-heap room/witness telemetry for Rung-6E (`0x02`) without double-scan.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `closing_scan_proof_sheet(prof)` once and packs room, fault & witness counts into 12B POD.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Leaf Flight Card & Readiness Probe ([MIN/REQ]) ]---------------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `closing_scan_flight_card` & `is_closing_scan_ready` ] - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`ClosingScanFlightCard`] from [`closing_scan_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `prof`: Optional extracted [`ClosingContractProfile`] forwarded once to
 *   [`closing_scan_proof_sheet`] and summarized into room, fault, and witness counts.
 *
 * # Returns
 * A fixed 12-byte [`ClosingScanFlightCard`] packing `room_count`, `fault_count`, `macro_cpi`,
 * `micro_si`, `witness_count` (`0..=4`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; invokes [`closing_scan_proof_sheet`] strictly once (`1x`) with `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Clean Block 5 extraction -> `macro_cpi = +1`, `micro_si = +1` (`[Tryte5 246/0xF6 Proceed]`).
 * - Clean minimal Block 5 banner -> `micro_si = 0` (`[Tryte5 245/0xF5 Await]`).
 * - Missing banner, port drift, lie, or leak -> `micro_si = -1`
 *   (`[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` / `[E-CLOS-0504 | Tryte5 244/0xF4 Rollback]`).
 * - Self-audit or caliper failure -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn closing_scan_flight_card(prof: Option<&ClosingContractProfile>) -> ClosingScanFlightCard {                    // | || [C.1] FN_FC     ||
    let ps = closing_scan_proof_sheet(prof);                                                                         // | || [C.1] FC_PS     ||
    let (rooms, faults, wits) = match prof {                                                                         // | || [C.1] FC_MT     ||
        Some(p) => (                                                                                                 // | || [C.1] FC_SM0    ||
            p.rooms_found.len() as u32,                                                                              // | || [C.1] FC_SM1    ||
            (p.frame_geometry_errors.len() + p.contradictions.len()                                                  // | || [C.1] FC_SM2    ||
                + usize::from(p.has_block_leakage)                                                                   // | || [C.1] FC_SM3    ||
                + usize::from(p.observed_cpp_exception_or_rtti)) as u32,                                             // | || [C.1] FC_SM3B   ||
            p.observed_witness_states.len() as u8,                                                                   // | || [C.1] FC_SM4    ||
        ),                                                                                                           // | || [C.1] FC_SME    ||
        None => (0, 0, 4),                                                                                           // | || [C.1] FC_NN     ||
    };                                                                                                               // | || [C.1] FC_MTE    ||
    ClosingScanFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        room_count: rooms,                                                                                           // | || [C.1] FC_L1     ||
        fault_count: faults,                                                                                         // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        witness_count: wits,                                                                                         // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `closing::scan` passes its static calipers and four-grain self-audit.
 *
 * # Arguments
 * Takes no arguments; delegates directly to [`closing_scan_self_audit`].
 *
 * # Returns
 * `true` when [`closing_scan_self_audit`] yields `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O and non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `false` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_closing_scan_ready() -> bool { closing_scan_self_audit().is_ok() }                                       // ==| || [C.1] FN_RDY    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Rung-6E `closing::scan` leaf readiness telemetry.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_closing_scan_ready`].
 *
 * # Returns
 * Static ASCII status label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation for the returned string slice.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn closing_scan_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_closing_scan_ready() { "READY" } else { "UNAVAILABLE" }                                                  // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ClosingScanFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies O(1) zero-heap fault routing from `closing::scan` into `closing/mod.rs` and `framework/`.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const functions inspecting `macro_cpi`, `micro_si` & `fault_count`.                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Zero-Heap Const Projectors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Clean Block 5 port/contract extracted; leaf baton 0x02 released )                   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean minimal Block 5 banner rests calmly at Tryte5 245 )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing banner, port drift, lie, or leak isolated E-CLOS-0502/0504 )                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken ABI pin or scanner self-audit E-CLOS-0506 locks leaf closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`ClosingScanFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingScanFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence before Rollback, Await, Proceed.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR:PROCEED"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"CLEAR:AWAIT"` -> `[Tryte5 245/0xF5 Await]`.
 * - `"THROW:ROLLBACK"` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 * - `"TRIP:HALT"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_closing_scan_rail(card: &ClosingScanFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects [`ClosingScanFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingScanFlightCard`].
 *
 * # Returns
 * `"E-CLOS-0506"` on halt, `"E-CLOS-0502"` on rollback or non-zero `fault_count`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_closing_scan_rail` safe-stop order.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR"` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `"E-CLOS-0502"` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 * - `"E-CLOS-0506"` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_closing_scan_diag_tag(card: &ClosingScanFlightCard) -> &'static str {                           // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-CLOS-0506" }                                                  // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 || card.fault_count > 0 { "E-CLOS-0502" }                                            // | || [C.2] TAG_2     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`ClosingScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingScanFlightCard`].
 *
 * # Returns
 * Raw Track 0 Tryte5 byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`
 * (`Proceed`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); return value is strictly bounded in `243..=246`.
 *
 * # Diagnostic & DAR Codes
 * - `246` (`0xF6`) -> `Proceed` | `245` (`0xF5`) -> `Await`.
 * - `244` (`0xF4`) -> `Rollback`.
 * - `243` (`0xF3`) -> `Halt` (`[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_closing_scan_tryte5(card: &ClosingScanFlightCard) -> u8 {                                       // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Compile-Time Joint Baton Seal | Z=0 RECORD ]--------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLOSING_SCAN_SEALED = 1` proving Block 5 scanner closure at compile time.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Consumed in `const` assertions by `closing::verify` & `closing/mod.rs`.                             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Scalar `pub const u32 = 1` anchored alongside `CLOSING_SCAN_MODULE_ID` from Block 2 `O.3`.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Leaf Seal Pin ([MIN/REQ]) ]----------------------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: `CLOSING_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Earned compile-time joint baton certifying Rung-6E leaf 2 (`closing::scan`) closure (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1`; asserted at compile time by `closing::verify` and `closing/mod.rs`
 * before Rung-6E capsule baton `0x10` compiles.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLOSING_SCAN_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED    ||
/**
 * Block 5 closing alias pinning `CLOSING_SCAN_MODULE_ID` for `@closing_contract` `module_id=true`.
 *
 * # Value & Invariants
 * Aliases [`CLOSING_SCAN_MODULE_ID`]
 * (`"omnicode.track7.validator.omnicheck.auditors.framework.closing.scan"`) so Block 5 `[C.3]`
 * identity checks stay synchronized with Block 2 `[O.3]`.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_CID   ||
pub const CLOSING_SCAN_CLOSING_ID: &str = CLOSING_SCAN_MODULE_ID;                                                  // ==| || [C.3] CLOSE_ID  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Baton Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_closing_scan` & `commit_closing_scan_baton`).        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf baton `0x02` ONLY when `macro_cpi > 0`, `micro_si >= 0` & zero faults hold.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checks over `ClosingScanFlightCard` returning `Result<u32, &'static str>`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Releaser ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_closing_scan` & `commit_closing_scan_baton` ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLOSING_SCAN_SEALED == 1`, `fault_count == 0`, `macro_cpi > 0`,
 * `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); enforces Commit Law refusal for `-1:ROLLBACK` and
 * `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> baton `0x02` eligible under `[Tryte5 246/0xF6 Proceed]` or `245/0xF5 Await`.
 * - `false` -> rejected under `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]` or
 *   `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_closing_scan(card: &ClosingScanFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    CLOSING_SCAN_SEALED == 1                                                                                         // | || [C.4] CAN_SLD   ||
        && !CLOSING_SCAN_MODULE_ID.is_empty()                                                                        // | || [C.4] CAN_ID    ||
        && card.fault_count == 0                                                                                     // | || [C.4] CAN_FLT   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (ClosingScanStatus::Await as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_closing_scan`] before releasing leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`ClosingScanFlightCard`].
 *
 * # Returns
 * `Ok(CLOSING_SCAN_BATON_BIT)` (`0x02`) when [`can_commit_closing_scan`] holds.
 *
 * # Errors
 * Returns `Err("E-CLOS-0506")` or `Err("E-CLOS-0502")` from [`project_closing_scan_diag_tag`]
 * whenever Commit Law refuses baton release.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject gate with no partial release.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x02)` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
 * - `Err("E-CLOS-0502")` -> `[E-CLOS-0502 | Tryte5 249/0xF9 TrapBounds]`.
 * - `Err("E-CLOS-0506")` -> `[E-CLOS-0506 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_closing_scan_baton(card: &ClosingScanFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if !can_commit_closing_scan(card) { return Err(project_closing_scan_diag_tag(card)); }                           // | || [C.4] CMT_CHK   ||
    Ok(CLOSING_SCAN_BATON_BIT)                                                                                     // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=operational | lifecycle=fn_exec | flight_card=true         | || [C.4] CONTRACT  ||
// || | @closing_contract+ readiness_probe=true | module_id=true | t4_state=+1:PROCEED | t4_positions=4                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ double_rail=true | triple_rail=true | proof_bound=true | commit_mode=pass_on                 | || [C.4] CONTR_3   ||
// || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri             | || [C.4] CONTR_4   ||
// || | @closing_contract+ schema_tier=standard | subsections=4 | groups=4                                              | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms Block 5 scanning reads every closing dock cleanly before grading starts.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `closing_scan_flight_card`, `CLOSING_SCAN_SEALED = 1` & `0x02` gate    : || [C.5] INTERMED  ||
// ||   :   delivering verified C.0..C.N, 4-state witness & Commit Law signals cleanly into `closing::verify`.          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-6E (`0x02`) closing port bridging 12B/16B C-ABI PODs     : || [C.5] ENGINE    ||
// ||   :   into `closing/mod.rs` with O(1) `CLOSING_SCAN_SEALED == 1` & ALGO-02 V2 3rd key witness.                    : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Clean Block 5 port/contract extracted; leaf baton 0x02 released.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean minimal Block 5 banner rests calmly at 0:AWAIT.                      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Port drift, lie, or leak isolated E-CLOS-0502/0504 -> Closing <-- Audit.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken ABI caliper or self-audit E-CLOS-0506 locks leaf closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 41:27 (open:WEB) [C57.67[-+000]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "He counts iron as straw; and brass as rotten wood."                                                        : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+