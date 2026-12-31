// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Assembly Auditor Scan Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/asm/scan.rs                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.scan                      | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.asm                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0100`) - NASM/GAS Mode, W^X Stack, Zero-Heap & Docblock Scanner (`0x02`)     | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Assembly Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Scan NASM/GAS Assembly Files for Directives, W^X `.note.GNU-stack`, Heap Calls & Exported Docs   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Assembly Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass comment-safe scanner over NASM `.asm`/`.nasm`/`.inc` & GAS `.s`/`.S` sources    | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Comment-Safe Pass | MAX=All Track 0..7 ASM Files   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: asm/mod.rs | below: asm/types.rs + Rungs 1..6 (`0x007F`) | out: asm/verify.rs            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strips `;` and C-block comments + Option A right rails before inspecting active instructions. | || [M.6] INVAR 2   ||
// || |                3. Classifies 16-bit MBR boot sectors (`bits 16`/`0xaa55`) vs ELF64 modules cleanly.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 23:29                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Is not my word like as a fire? saith the LORD; and like a hammer that breaketh the rock in pieces?"        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 74:6                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Now they break all its carved work down with hatchet and hammers."                                         : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C80.73[-++-0]] (Jeremiah 23:29) | [C61.231[++0+-]] (Psalms 74:6) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Comment-safe assembly scanning separates real CPU directives from prose without false alarms   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a6a6aa7845389210504cd0d5:3af7500f69a46091cd6a6898a1be07b6645e31d69b8064af      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans assembly files line by line to confirm architecture mode, non-executable       : || [M.8] HUMAN     ||
// ||   :     stack protection, zero hidden heap allocations, and clean documentation above exported symbols.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_asm_source()` populating `AsmScanOutcome` with NASM/GAS       : || [M.8] INTERMED  ||
// ||   :     dialect, MBR vs ELF target kind, W^X `.note.GNU-stack` flags, heap call hits, and undocumented globals.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Assembly scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `asm::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `asm::verify`.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, NASM/GAS scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Assembly Scanner & PODs           | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `asm::scan`.               | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `asm::types` sealed leaf, `Path` & lexical helpers.                        | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `ASM_SCAN_INTERFACE_REV`, `ASM_SCAN_BATON_BIT` (`0x02`) & module ID.       | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `AsmScanFlightCard` & 16B `AsmScanProofSheet`.                         | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining pure read-only assembly scanning.          | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::asm::scan`.                      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming NASM/GAS scanning, DAR codes (`1301..1304`) & pure guarantees.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `asm::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Pure read-only NASM/GAS assembly source scanner leaf (`traditional::asm::scan`, baton `0x02`).
 *
 * # Purpose
 * Inspects NASM (`.asm`/`.nasm`/`.inc`) and GNU GAS (`.s`/`.S`) files for mode/section
 * directives, 16-bit MBR vs ELF target classification, `.note.GNU-stack` W^X flags, forbidden
 * dynamic heap allocator symbols, and exported global docblocks into [`AsmScanOutcome`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`: Feeds directive & mode/section checks.
 * - `[E-LANG-1302 | Tryte5 244/0xF4 Rollback]`: Feeds W^X stack & `ALLOC_ZERO_HEAP` checks.
 * - `[W-LANG-1303 | Tryte5 245/0xF5 Await]`: Feeds advisory exported global docblock checks.
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit or Commit Law fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `Path` and `asm::types` types, lexical helpers, and `ASM_TYPES_SEALED`.                     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan`) with zero lateral imports.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `asm::types` & `Path` Imports ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    ASM_TYPES_SEALED, AsmDialect, AsmLeafStatus, AsmScanOutcome, AsmTargetKind,                                      // | || [O.2] USE_TY1   ||
    classify_asm_dialect, extract_asm_global_symbol, has_forbidden_asm_heap_symbol,                                  // | || [O.2] USE_TY2   ||
    strip_asm_option_a_rail,                                                                                         // | || [O.2] USE_TY3   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `ASM_SCAN_MODULE_ID`.                                           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`ASM_TYPES_SEALED == 1`) and static ABI calipers in Block 4.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::asm::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_asm_scan_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ASM_SCAN_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::asm::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` rolled by `asm/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const ASM_SCAN_BATON_BIT: u32 = 0x02;                                                                          // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identity constant for `asm::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `asm/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const ASM_SCAN_MODULE_ID: &str =                                                                                 // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.asm.scan";                                 // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AsmScanFlightCard` (12B) and `AsmScanProofSheet` (16B) stack PODs.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `asm::verify` and `asm/mod.rs`.                             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `AsmScanFlightCard` & 16B `AsmScanProofSheet` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `asm::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1304` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AsmScanFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /** Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`). */                                      // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** DAR diagnostic subcode (`0` when clean, `1304` on self-audit halt). */                                       // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Leaf ordinal inside the Assembly capsule (`2` for `scan`). */                                                // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `asm::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `1304` (`E-LANG-1304`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 1304`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AsmScanProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass). */                                      // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR escalation subcode `1304` (`E-LANG-1304`). */                                      // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static ABI caliper verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 runtime self-audit verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`). */                                                  // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Reads NASM and GAS assembly cleanly without confusing comments or strings for code.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates mode/section, MBR vs ELF target, W^X stack, heap call & doc scanning   : || [O.5] INTERMED  ||
// ||   :   into pure functions ahead of `asm::verify` policy emission.                                                 : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly scan leaf (`0x02`) downward-interlocked on             : || [O.5] ENGINE    ||
// ||   :   `ASM_TYPES_SEALED == 1` with zero mutation (`no_leak=true`) and 12B/16B C-ABI PODs.                         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Assembly Pure Scanner Engine              | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Assembly Source Scanner | [B.2] Status Gate | [B.3] Tri-Aud WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Assembly Scanner   : `scan_asm_source` checks directives, W^X, heap & globals.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Leaf Status Gate   : `eval_asm_scan_status` pure T4 selector (`+1/0/-1/-2`).       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Assembly scan boundary + `@body_contract`.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Read-Only NASM & GNU GAS Source Scanner | Z=0 SCANNER ]----------------------------------+ || [B.1] SCANNER   ||
// || | DOC: WHAT - Scans NASM/GAS files for mode/section, 16-bit MBR vs ELF target, W^X stack, heap & global docs.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps observation cleanly decoupled from `CheckReport` emission inside `asm::verify`.               | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass line scan stripping Option A right rails and comments before inspecting directives.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Primary Read-Only Assembly Scanner ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] SCAN_FN ||
// || | - - [ Group B.1.1.a: `scan_asm_source` & Helper Predicates ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
fn is_nasm_mode_or_section_line(lower: &str) -> bool {                                                               // | || [B.1] FN_NM     ||
    lower.starts_with("[bits")                                                                                       // | || [B.1] NM_1      ||
        || lower.starts_with("bits ")                                                                                // | || [B.1] NM_2      ||
        || lower.starts_with("use16")                                                                                // | || [B.1] NM_3      ||
        || lower.starts_with("use32")                                                                                // | || [B.1] NM_4      ||
        || lower.starts_with("use64")                                                                                // | || [B.1] NM_5      ||
        || lower.starts_with("section ")                                                                             // | || [B.1] NM_6      ||
        || lower.starts_with("segment ")                                                                             // | || [B.1] NM_7      ||
        || lower.starts_with("global ")                                                                              // | || [B.1] NM_8      ||
        || lower.starts_with("extern ")                                                                              // | || [B.1] NM_9      ||
        || lower.starts_with("[org")                                                                                 // | || [B.1] NM_10     ||
        || lower.starts_with("org ")                                                                                 // | || [B.1] NM_11     ||
        || lower.starts_with("default ")                                                                             // | || [B.1] NM_12     ||
        || lower.starts_with("%define ")                                                                             // | || [B.1] NM_13     ||
        || lower.starts_with("%macro ")                                                                              // | || [B.1] NM_14     ||
        || lower.contains(" equ ")                                                                                   // | || [B.1] NM_15     ||
}                                                                                                                    // | || [B.1] FN_NME    ||
fn is_gas_mode_or_section_line(lower: &str) -> bool {                                                                // | || [B.1] FN_GM     ||
    lower.starts_with(".section")                                                                                    // | || [B.1] GM_1      ||
        || lower.starts_with(".text")                                                                                // | || [B.1] GM_2      ||
        || lower.starts_with(".data")                                                                                // | || [B.1] GM_3      ||
        || lower.starts_with(".rodata")                                                                              // | || [B.1] GM_4      ||
        || lower.starts_with(".bss")                                                                                 // | || [B.1] GM_5      ||
        || lower.starts_with(".globl ")                                                                              // | || [B.1] GM_6      ||
        || lower.starts_with(".global ")                                                                             // | || [B.1] GM_7      ||
        || lower.starts_with(".equ ")                                                                                // | || [B.1] GM_8      ||
        || lower.starts_with(".set ")                                                                                // | || [B.1] GM_9      ||
        || lower.starts_with(".code16")                                                                              // | || [B.1] GM_10     ||
        || lower.starts_with(".code32")                                                                              // | || [B.1] GM_11     ||
        || lower.starts_with(".code64")                                                                              // | || [B.1] GM_12     ||
        || lower.starts_with(".att_syntax")                                                                          // | || [B.1] GM_13     ||
        || lower.starts_with(".intel_syntax")                                                                        // | || [B.1] GM_14     ||
}                                                                                                                    // | || [B.1] FN_GME    ||
fn is_asm_doc_bridge_directive(lower: &str) -> bool {                                                                // | || [B.1] FN_DB     ||
    lower.starts_with("align ")                                                                                      // | || [B.1] DB_1      ||
        || lower.starts_with(".align ")                                                                              // | || [B.1] DB_2      ||
        || lower.starts_with(".balign ")                                                                             // | || [B.1] DB_3      ||
        || lower.starts_with(".p2align ")                                                                            // | || [B.1] DB_4      ||
        || lower.starts_with(".type ")                                                                               // | || [B.1] DB_5      ||
        || lower.starts_with("section ")                                                                             // | || [B.1] DB_6      ||
        || lower.starts_with(".section")                                                                             // | || [B.1] DB_7      ||
}                                                                                                                    // | || [B.1] FN_DBE    ||
/**
 * Scans NASM or GNU GAS assembly text into a pure read-only [`AsmScanOutcome`].
 *
 * # Arguments
 * - `path`: Target assembly file path (`.asm`, `.nasm`, `.inc`, `.s`, `.S`).
 * - `text`: Validated UTF-8 assembly source text (whole 5-Block file or block-unit template).
 *
 * # Returns
 * Populated [`AsmScanOutcome`] holding dialect, target classification (`ElfObject`,
 * `BootSector16`, `IncludeFragment`), directive presence, `.note.GNU-stack` W^X status,
 * forbidden heap hits, and undocumented exported globals.
 *
 * # Panics & Invariants
 * Pure read-only scanner with zero filesystem I/O and zero `CheckReport` mutation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Feeds `DIAG_LANG_ASM_DIRECTIVE_OR_BITS` (`1301`), `WX_STACK_OR_ALLOC` (`1302`), and
 *   `DOCBLOCK_WARN` (`1303`) in `asm::verify`.
 */                                                                                                                  // | || [B.1] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.1] MU_SC     ||
pub fn scan_asm_source(path: &Path, text: &str) -> AsmScanOutcome {                                                  // | || [B.1] FN_SC     ||
    let dialect = classify_asm_dialect(path);                                                                        // | || [B.1] SC_DIA    ||
    let is_inc = path.extension().and_then(|e| e.to_str())                                                           // | || [B.1] SC_INCA   ||
        .is_some_and(|e| e.eq_ignore_ascii_case("inc"));                                                             // | || [B.1] SC_INC    ||
    let mut out = AsmScanOutcome {                                                                                   // | || [B.1] SC_OUT0   ||
        dialect,                                                                                                     // | || [B.1] SC_OUT1   ||
        target_kind: if is_inc { AsmTargetKind::IncludeFragment } else { AsmTargetKind::ElfObject },                 // | || [B.1] SC_OUT2   ||
        has_mode_or_section: false, has_gnu_stack_wx: false, exec_stack_lines: Vec::new(),                           // | || [B.1] SC_OUT3   ||
        heap_call_lines: Vec::new(), undoc_global_lines: Vec::new(),                                                 // | || [B.1] SC_OUT4   ||
    };                                                                                                               // | || [B.1] SC_OUTE   ||
    let mut prev_was_comment = false;                                                                                // | || [B.1] SC_PC     ||
    let mut in_cblock = false;                                                                                       // | || [B.1] SC_CB     ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.1] SC_FOR    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] SC_LN     ||
        let active = strip_asm_option_a_rail(raw_line, dialect);                                                     // | || [B.1] SC_ACT    ||
        let trimmed = active.trim();                                                                                 // | || [B.1] SC_TR     ||
        if trimmed.is_empty() { prev_was_comment = false; continue; }                                                // | || [B.1] SC_EMP    ||
        if dialect == AsmDialect::Nasm && trimmed.starts_with(';') {                                                 // | || [B.1] SC_NC0    ||
            prev_was_comment = true;                                                                                 // | || [B.1] SC_NC1    ||
            continue;                                                                                                // | || [B.1] SC_NC2    ||
        }                                                                                                            // | || [B.1] SC_NCE    ||
        if dialect == AsmDialect::Gas {                                                                              // | || [B.1] SC_GC0    ||
            if in_cblock {                                                                                           // | || [B.1] SC_GC1    ||
                if trimmed.contains("*/") { in_cblock = false; }                                                     // | || [B.1] SC_GC2    ||
                prev_was_comment = true;                                                                             // | || [B.1] SC_GC3    ||
                continue;                                                                                            // | || [B.1] SC_GC4    ||
            }                                                                                                        // | || [B.1] SC_GC5    ||
            if trimmed.starts_with("/*") {                                                                           // | || [B.1] SC_GC6    ||
                if !trimmed.contains("*/") { in_cblock = true; }                                                     // | || [B.1] SC_GC7    ||
                prev_was_comment = true;                                                                             // | || [B.1] SC_GC8    ||
                continue;                                                                                            // | || [B.1] SC_GC9    ||
            }                                                                                                        // | || [B.1] SC_GCA    ||
            if trimmed.starts_with("//") || trimmed.starts_with("# ") {                                              // | || [B.1] SC_GCB    ||
                prev_was_comment = true;                                                                             // | || [B.1] SC_GCC    ||
                continue;                                                                                            // | || [B.1] SC_GCD    ||
            }                                                                                                        // | || [B.1] SC_GCE    ||
        }                                                                                                            // | || [B.1] SC_GCF    ||
        let lower = trimmed.to_ascii_lowercase();                                                                    // | || [B.1] SC_LW     ||
        let is_mode = match dialect {                                                                                // | || [B.1] SC_MD0    ||
            AsmDialect::Nasm => is_nasm_mode_or_section_line(&lower),                                                // | || [B.1] SC_MDN    ||
            AsmDialect::Gas => is_gas_mode_or_section_line(&lower),                                                  // | || [B.1] SC_MDG    ||
        };                                                                                                           // | || [B.1] SC_MDE    ||
        if is_mode { out.has_mode_or_section = true; }                                                               // | || [B.1] SC_MS     ||
        if out.target_kind == AsmTargetKind::ElfObject                                                               // | || [B.1] SC_BR0    ||
            && (lower.starts_with("[bits 16]")                                                                       // | || [B.1] SC_BR1    ||
                || lower.starts_with("bits 16")                                                                      // | || [B.1] SC_BR2    ||
                || lower.starts_with("use16")                                                                        // | || [B.1] SC_BR3    ||
                || lower.starts_with(".code16")                                                                      // | || [B.1] SC_BR4    ||
                || lower.starts_with("[org ")                                                                        // | || [B.1] SC_BR5    ||
                || lower.starts_with("org ")                                                                         // | || [B.1] SC_BR6    ||
                || lower.contains("0xaa55"))                                                                         // | || [B.1] SC_BR7    ||
        {                                                                                                            // | || [B.1] SC_BR8    ||
            out.target_kind = AsmTargetKind::BootSector16;                                                           // | || [B.1] SC_BR9    ||
        }                                                                                                            // | || [B.1] SC_BRE    ||
        if lower.contains(".note.gnu-stack") {                                                                       // | || [B.1] SC_WX0    ||
            let is_exec = match dialect {                                                                            // | || [B.1] SC_WX1    ||
                AsmDialect::Nasm => !lower.contains("noexec") && lower.contains("exec"),                             // | || [B.1] SC_WXN    ||
                AsmDialect::Gas => {                                                                                 // | || [B.1] SC_WXG0   ||
                    if let Some(q1) = lower.find('"')                                                                // | || [B.1] SC_WXG1   ||
                        && let Some(q2) = lower[q1 + 1..].find('"')                                                  // | || [B.1] SC_WXG2   ||
                    {                                                                                                // | || [B.1] SC_WXG3   ||
                        lower[q1 + 1..q1 + 1 + q2].contains('x')                                                     // | || [B.1] SC_WXG4   ||
                    } else { false }                                                                                 // | || [B.1] SC_WXG5   ||
                }                                                                                                    // | || [B.1] SC_WXGE   ||
            };                                                                                                       // | || [B.1] SC_WX2    ||
            if is_exec { out.exec_stack_lines.push(line_no); } else { out.has_gnu_stack_wx = true; }                 // | || [B.1] SC_WX3    ||
        }                                                                                                            // | || [B.1] SC_WXE    ||
        if let Some(sym) = has_forbidden_asm_heap_symbol(active, dialect) {                                          // | || [B.1] SC_HP0    ||
            out.heap_call_lines.push((line_no, sym));                                                                // | || [B.1] SC_HP1    ||
        }                                                                                                            // | || [B.1] SC_HPE    ||
        if let Some(sym) = extract_asm_global_symbol(active, dialect) && !prev_was_comment {                         // | || [B.1] SC_GL0    ||
            out.undoc_global_lines.push((line_no, sym.to_string()));                                                 // | || [B.1] SC_GL1    ||
        }                                                                                                            // | || [B.1] SC_GLE    ||
        if !is_asm_doc_bridge_directive(&lower) { prev_was_comment = false; }                                        // | || [B.1] SC_PC0    ||
    }                                                                                                                // | || [B.1] SC_EFOR   ||
    out                                                                                                            // ==| || [B.1] SC_RET    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Exposes `eval_asm_scan_status` evaluating Rev 5 and readiness into `AsmLeafStatus`.                 | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `ASM_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_asm_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`AsmLeafStatus`] for `asm::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `ASM_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * - [`AsmLeafStatus::Halt`] (`-2`) if `ASM_TYPES_SEALED != 1` or `rev != 5`.
 * - [`AsmLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`AsmLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_asm_scan_status(rev: u32, ready: bool) -> AsmLeafStatus {                                          // | || [B.2] FN_EV     ||
    if ASM_TYPES_SEALED != 1 || rev != ASM_SCAN_INTERFACE_REV { AsmLeafStatus::Halt }                                // | || [B.2] EV_H      ||
    else if !ready { AsmLeafStatus::Rollback }                                                                       // | || [B.2] EV_R      ||
    else { AsmLeafStatus::Proceed }                                                                                // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Scans NASM/GAS files cleanly so W^X stack seals and heap hazards stand out clearly.    : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_asm_source` returning a pure `AsmScanOutcome` for                 : || [B.3] INTERMED  ||
// ||   :   `asm::verify` and direct functional testing across NASM ELF64, 16-bit MBR, `.inc`, and GAS `.s`/`.S`.       : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x02`) downward-interlocked on                : || [B.3] ENGINE    ||
// ||   :   `ASM_TYPES_SEALED == 1` with zero side effects (`no_leak=true`).                                            : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Assembly Scan 4x4 Bench            | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `ASM_TYPES_SEALED == 1` & 12B/16B PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `asm_scan_self_audit()` verifying NASM/GAS directives, W^X, heap & globals.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `asm_scan_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1301..1304`).     | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving ELF64, 16-bit MBR, GAS & `0x02` commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `asm_scan_proof_sheet()` (1x eval -> `0x02` baton).           | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ASM_TYPES_SEALED == 1`, Rev 5, baton `0x02`, module ID & 12B/16B POD sizes.                  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if `asm::types` seal or scanner ABI drifts.                           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five zero-cost `const _: () = assert!(...)` assertions verified at compile time.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seal, Baton & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Assembly Scan Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(ASM_TYPES_SEALED == 1);                                                                      // ==| || [A.1] TY_PIN    ||
const _: () = assert!(ASM_SCAN_INTERFACE_REV == 5 && ASM_SCAN_BATON_BIT == 0x02);                                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!ASM_SCAN_MODULE_ID.is_empty());                                                             // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<AsmScanFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AsmScanProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean NASM ELF64 scan and exec-stack/heap/undoc-global fault capture in memory.            | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies pure read-only assembly scanning stays accurate before `asm::verify` runs.                | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `asm_scan_self_audit()` returning static `E-LANG-1304` messages on drift.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `asm_scan_self_audit` Probe ([MIN/REQ]) ]------------------------------------------ | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `asm_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `asm::scan::scan_asm_source`.
 *
 * # Arguments
 * None (validates compiled scanner against clean ELF64 and fault assembly fixtures in memory).
 *
 * # Returns
 * `Ok(())` when clean ELF64 scans green and exec-stack/heap/undoc-global faults are captured.
 *
 * # Errors
 * Returns a static `[E-LANG-1304]` reason if any scanner invariant fails.
 *
 * # Panics & Invariants
 * Never panics and never writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Emitted on scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn asm_scan_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    let ok = scan_asm_source(                                                                                        // | || [A.2] SA_OK0    ||
        Path::new("probe.asm"),                                                                                      // | || [A.2] SA_OK1    ||
        concat!(                                                                                                     // | || [A.2] SA_OK2    ||
            "bits 64\nsection .text\n; Doc\nglobal fn_ok\nfn_ok:\n  ret\n",                                          // | || [A.2] SA_OK3    ||
            "section .note.GNU-stack noalloc noexec nowrite progbits\n",                                             // | || [A.2] SA_OK4    ||
        ),                                                                                                           // | || [A.2] SA_OK5    ||
    );                                                                                                               // | || [A.2] SA_OKE    ||
    if !ok.has_mode_or_section || !ok.has_gnu_stack_wx || !ok.exec_stack_lines.is_empty()                            // | || [A.2] SA_C1A    ||
        || !ok.heap_call_lines.is_empty() || !ok.undoc_global_lines.is_empty()                                       // | || [A.2] SA_C1B    ||
    {                                                                                                                // | || [A.2] SA_C1C    ||
        return Err("[E-LANG-1304] asm::scan self-audit failed: clean ELF64 scan drifted");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad = scan_asm_source(                                                                                       // | || [A.2] SA_BD0    ||
        Path::new("bad.asm"),                                                                                        // | || [A.2] SA_BD1    ||
        "global bare_fn\ncall malloc\nsection .note.GNU-stack exec progbits\n",                                      // | || [A.2] SA_BD2    ||
    );                                                                                                               // | || [A.2] SA_BDE    ||
    if bad.heap_call_lines.len() != 1 || bad.exec_stack_lines != [3]                                                 // | || [A.2] SA_C2     ||
        || bad.undoc_global_lines.len() != 1                                                                         // | || [A.2] SA_C2B    ||
    {                                                                                                                // | || [A.2] SA_C2C    ||
        return Err("[E-LANG-1304] asm::scan self-audit failed: heap, exec-stack, or undoc missed");                  // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `asm_scan_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_ASM_*`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `asm_scan_self_audit()` then `eval_asm_scan_status(rev, true)`.                               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `asm_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `asm_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `asm::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`AsmLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`AsmLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn asm_scan_triad_gate(rev: u32) -> AsmLeafStatus {                                                              // | || [A.3] FN_TG     ||
    if asm_scan_self_audit().is_err() { return AsmLeafStatus::Halt; }                                                // | || [A.3] TG_SA     ||
    eval_asm_scan_status(rev, true)                                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies GAS doc-bridge, 16-bit MBR target, exec-stack/heap capture & `0x02` baton commit.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `asm::scan` classifies NASM & GAS silicon sources under `cargo test --lib`.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `asm::scan` Unit Suite ([STD]) ]------------------------------------------------------ | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying GAS `.S` doc-bridge & W^X `.note.GNU-stack`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when GAS C-block doc over `.balign 16` + `.globl` and W^X stack scan cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on scanner drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` GAS scan without `[E-LANG-1302]` or false `[W-LANG-1303]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_asm_scan_sec1_always_pass_gas_doc_bridge_and_wx() {                                                      // | || [A.4] T1_FN     ||
        let src = concat!(                                                                                           // | || [A.4] T1_S0     ||
            ".section .text\n/* Exported routine */\n.balign 16\n.globl boot_ok\nboot_ok:\n  ret\n",                 // | || [A.4] T1_S1     ||
            ".section .note.GNU-stack,\"\",@progbits\n",                                                             // | || [A.4] T1_S2     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let out = scan_asm_source(Path::new("boot.S"), src);                                                         // | || [A.4] T1_O      ||
        assert_eq!(out.dialect, AsmDialect::Gas);                                                                    // | || [A.4] T1_A1     ||
        assert_eq!(out.target_kind, AsmTargetKind::ElfObject);                                                       // | || [A.4] T1_A2     ||
        assert!(out.has_mode_or_section && out.has_gnu_stack_wx);                                                    // | || [A.4] T1_A3     ||
        assert!(out.undoc_global_lines.is_empty() && out.exec_stack_lines.is_empty());                               // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test capturing GAS exec stack, heap call & undoc `.globl`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when executable `.note.GNU-stack`, `malloc`, and bare `.globl` are all captured.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any injected fault escapes.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1302]` and `[W-LANG-1303]` observation fields cleanly.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_asm_scan_sec2_never_fail_captures_exec_stack_heap_and_undoc() {                                          // | || [A.4] T2_FN     ||
        let bad = ".globl bare_fn\ncallq malloc\n.section .note.GNU-stack,\"x\",@progbits\n";                        // | || [A.4] T2_S      ||
        let out = scan_asm_source(Path::new("bad.s"), bad);                                                          // | || [A.4] T2_O      ||
        assert_eq!(out.exec_stack_lines, vec![3]);                                                                   // | || [A.4] T2_A1     ||
        assert_eq!(out.heap_call_lines, vec![(2, "malloc")]);                                                        // | || [A.4] T2_A2     ||
        assert_eq!(out.undoc_global_lines, vec![(1, "bare_fn".to_string())]);                                        // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking 16-bit MBR & `.inc` target classification.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `[BITS 16]`/`[ORG 0x7C00]` classifies `BootSector16` and `.inc` `IncludeFragment`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on target classification or triad drift.
     *
     * # Diagnostic & DAR Codes
     * Protects Track 0 real-mode boot sectors from false ELF `[E-LANG-1302]` failures.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_asm_scan_sec3_invariants_mbr16_inc_and_triad() {                                                         // | || [A.4] T3_FN     ||
        let mbr = scan_asm_source(Path::new("mbr.asm"), "[BITS 16]\n[ORG 0x7C00]\ndw 0xAA55\n");                     // | || [A.4] T3_M      ||
        let inc = scan_asm_source(Path::new("defs.inc"), "%define MAGIC 0x4F4D\n");                                  // | || [A.4] T3_I      ||
        assert_eq!(mbr.target_kind, AsmTargetKind::BootSector16);                                                    // | || [A.4] T3_A1     ||
        assert_eq!(inc.target_kind, AsmTargetKind::IncludeFragment);                                                 // | || [A.4] T3_A2     ||
        assert_eq!(asm_scan_triad_gate(5), AsmLeafStatus::Proceed);                                                  // | || [A.4] T3_A3     ||
        assert_eq!(asm_scan_triad_gate(0), AsmLeafStatus::Halt);                                                     // | || [A.4] T3_A4     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `asm_scan_proof_sheet` packs `0x02` and `commit_asm_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_asm_scan_sec4_emergence_proof_sheet_and_commit() {                                                       // | || [A.4] T4_FN     ||
        let ps = asm_scan_proof_sheet();                                                                             // | || [A.4] T4_PS     ||
        let card = asm_scan_flight_card();                                                                           // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_asm_scan_ready());                                                                                // | || [A.4] T4_RD     ||
        assert_eq!(commit_asm_scan_baton(&card), Ok(ASM_SCAN_BATON_BIT));                                            // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AsmScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `asm/mod.rs` verify `asm::scan` in O(1) without cascading re-evaluations.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `asm_scan_flight_card` and `is_asm_scan_ready`.                              | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `asm_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `asm::scan` criteria once (`1x`) and synthesizes a 16-byte [`AsmScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `ASM_TYPES_SEALED` and [`asm_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`AsmScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn asm_scan_proof_sheet() -> AsmScanProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let s1: i8 = if ASM_TYPES_SEALED == 1 && ASM_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                          // | || [A.5] PS_S1     ||
    let s2: i8 = if asm_scan_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_asm_scan_status(ASM_SCAN_INTERFACE_REV, true) as i8                                                     // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && ASM_SCAN_SEALED == 1 { s3 } else { -2 };                                   // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 1304 } else { 0 };                                                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (ASM_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                               // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    AsmScanProofSheet {                                                                                              // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms NASM and GAS source scanning distinguishes comments from real CPU code.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly scan leaf (`0x02`) `rust_audit.lib` bench releasing    : || [A.6] ENGINE    ||
// ||   :   `0x02` strictly when downward `ASM_TYPES_SEALED` and scanner probes pass (`no_leak=true`).                  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `asm_scan_flight_card` & `is_asm_scan_ready`.                              | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_asm_scan_rail` & `project_asm_scan_tryte5`.                       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `ASM_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).                | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_asm_scan` & `commit_asm_scan_baton`.                           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `AsmScanFlightCard` via 1x `asm_scan_proof_sheet` & exposes leaf readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `asm_scan_flight_card` & `is_asm_scan_ready` ([MIN/REQ]) ]----------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`AsmScanFlightCard`] by evaluating [`asm_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `asm_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`AsmScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1304` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn asm_scan_flight_card() -> AsmScanFlightCard {                                                                 // | || [C.1] FN_FC     ||
    let ps = asm_scan_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    AsmScanFlightCard {                                                                                              // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { ASM_SCAN_BATON_BIT } else { 0 },                                       // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `asm::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `asm_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_asm_scan_ready() -> bool { asm_scan_proof_sheet().earned_baton != 0 }                                    // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AsmScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Assembly scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_asm_scan_rail` & `project_asm_scan_tryte5` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`AsmScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-1304 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-1301 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_asm_scan_rail(card: &AsmScanFlightCard) -> &'static str {                                       // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`AsmScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmScanFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `crate::error::Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_asm_scan_tryte5(card: &AsmScanFlightCard) -> u8 {                                               // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `ASM_SCAN_SEALED = 1` consumed by `verify` & hub.               | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `asm/` without recursive runtime audits.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `asm::verify` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `ASM_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `asm::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `ASM_TYPES_SEALED == 1` and
 * 12B/16B PODs; read by `asm::verify` and `asm/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1304 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const ASM_SCAN_SEALED: u32 = 1;                                                                                // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `ASM_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.           | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_asm_scan` pure predicate gating `commit_asm_scan_baton`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_asm_scan` & `commit_asm_scan_baton` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_asm_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` in [`commit_asm_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_asm_scan(card: &AsmScanFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    ASM_SCAN_SEALED == 1 && card.baton_mask == ASM_SCAN_BATON_BIT && card.dar_code == 0                              // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_asm_scan`] before releasing `ASM_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AsmScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(ASM_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1304")` whenever [`can_commit_asm_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1304 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_ASM_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_asm_scan_baton(card: &AsmScanFlightCard) -> Result<u32, &'static str> {                          // | || [C.4] FN_CMT    ||
    if can_commit_asm_scan(card) { Ok(ASM_SCAN_BATON_BIT) } else { Err("E-LANG-1304") }                            // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes NASM & GNU GAS scanning cleanly ahead of policy verification.                   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `scan_asm_source`, `ASM_SCAN_SEALED`, 12B/16B PODs & `0x02` baton.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Assembly scan (`0x02`) leaf closing with zero mutation.         : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Pure NASM/GAS scanner passes self-audit and commits `0x02` cleanly.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory scan state resting calmly at `0:AWAIT`.                           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner drift isolated before policy reporting runs.                       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward `ASM_TYPES_SEALED` or self-audit halt stops (`E-LANG-1304`).      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Proverbs 31:5 (open:WEB) [C71.40[-0000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
