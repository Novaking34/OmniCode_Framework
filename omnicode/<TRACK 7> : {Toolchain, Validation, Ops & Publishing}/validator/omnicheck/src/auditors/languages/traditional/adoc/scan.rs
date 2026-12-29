// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B AsciiDoc Auditor Scan Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/adoc/scan.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.adoc.scan                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.adoc                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0040`) - AsciiDoc Delimiter FSM, Tag Seams & Link Extractor (`0x02`)         | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B AsciiDoc Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Scan `.adoc` Documents With Orthogonal `////`/`----` FSM, `tag::[]` Pairs, Headings & Links      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B AsciiDoc Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `.adoc` documents with zero external subprocesses             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Delimiter FSM | MAX=55-Chapter OmniCode Library    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: adoc/mod.rs | below: adoc/types.rs + Rungs 1..6 (`0x007F`) | out: adoc/verify.rs         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Tracks `////` comments independently from `----` listing blocks to prevent false positives.   | || [M.6] INVAR 2   ||
// || |                3. Extracts `link:<target>` references, `tag::`/`end::` seams, and forbidden scaffold headings.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:14                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "For if I pray in an unknown tongue, my spirit prayeth, but my understanding is unfruitful."                : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Micah 6:12                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Her rich men are full of violence, her inhabitants speak lies, and their tongue is deceitful in their      : || [Z:-1] WEB_TXT  ||
// ||   :    speech."                                                                                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C118.18[--+--]] (1 Corinthians 14:14) | [C93.61[-+-+0]] (Micah 6:12) dual-witness coordinates : || [Z:-1] ANCHOR   ||
// ||   : @principle     Disciplined AsciiDoc scanning keeps prose clear, links real, and every code fence closed       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:75d7831ff4ecef18dcc56038:53bf30460530a0121cc098e8f7db174974b9089591f6e8b9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Scans `.adoc` chapters line by line to catch unclosed comment or listing boxes,      : || [M.8] HUMAN     ||
// ||   :     accidental scaffold headings, and broken `link:` targets cleanly in memory.                               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_adoc_content()` populating `AdocScanOutcome` with balanced    : || [M.8] INTERMED  ||
// ||   :     `////`/`----` state, `tag::[]`/`end::[]` pairs, visible heading hits, and local `link:` targets.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `adoc::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `adoc::verify`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, AsciiDoc scanner FSM contract, and ALGO-02 V2 witness locked; yielding Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | AsciiDoc Scanner & PODs           | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `adoc::scan`.              | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `adoc::types`, `core` open-border helpers & `RuleSet`.                     | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `ADOC_SCAN_INTERFACE_REV`, `ADOC_SCAN_BATON_BIT` (`0x02`) & module ID.     | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `AdocScanFlightCard` & 16B `AdocScanProofSheet`.                       | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining pure read-only AsciiDoc scanning.          | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::adoc::scan`.                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`0701..0704`), and pure read-only guarantees.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `adoc::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure read-only AsciiDoc delimiter, line-width, scaffold-heading, and tagged open-border
 * scanner leaf (`traditional::adoc::scan`, leaf baton `0x02`).
 *
 * # Purpose
 * Tracks `////`, `----`, and `....` delimiters independently, collects width overflows, exposed
 * scaffold headings, link-check lines, tagged open-border errors, and Block 1 blank lines into
 * `AdocScanOutcome` without mutating any `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0701 | Tryte5 244/0xF4 Rollback]`: Feeds width, delimiter, scaffold & Block 1 checks.
 * - `[E-LANG-0702 | Tryte5 244/0xF4 Rollback]`: Feeds open-border pair and link-macro checks.
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit or Commit Law fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `adoc::types`, `core` AsciiDoc/open-border helpers, and `rules::RuleSet`.                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan`) with zero lateral imports.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `adoc::types`, `core` & `RuleSet` Imports ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::types::{ADOC_TYPES_SEALED, AdocLeafStatus, AdocScanOutcome};                                              // | || [O.2] USE_TY    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    audit_optional_page_markers, audit_tagged_open_border_pairs, effective_adoc_max_line_cols,                       // | || [O.2] USE_CR1   ||
    find_open_border_adoc_span, is_block_banner_line, is_open_border_beam, is_scaffold_heading_with,                 // | || [O.2] USE_CR2   ||
    is_sovereign_vault_line, is_tagged_open_border_adoc_doc,                                                         // | || [O.2] USE_CR3   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `ADOC_SCAN_MODULE_ID`.                                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`ADOC_TYPES_SEALED == 1`) and static ABI calipers in Block 4.           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::adoc::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_adoc_scan_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ADOC_SCAN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::adoc::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` rolled by `adoc/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const ADOC_SCAN_BATON_BIT: u32 = 0x02;                                                                         // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identity constant for `adoc::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `adoc/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const ADOC_SCAN_MODULE_ID: &str =                                                                                // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.adoc.scan";                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AdocScanFlightCard` (12B) and `AdocScanProofSheet` (16B) stack PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `adoc::verify` and `adoc/mod.rs`.                           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `AdocScanFlightCard` & 16B `AdocScanProofSheet` ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `adoc::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `704` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AdocScanFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `704` on self-audit halt).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Leaf ordinal inside the AsciiDoc capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `adoc::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `704` (`E-LANG-0704`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 704`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AdocScanProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `704` (`E-LANG-0704`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static ABI caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Walks `.adoc` documents carefully so code blocks never trigger fake errors.            : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `////`/`----`/`....` state tracking, open-border pairs, and Block 1    : || [O.5] INTERMED  ||
// ||   :   header blank-line scans into pure functions before `adoc::verify` emits DAR tickets.                        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc scan leaf (`0x02`) downward-interlocked on             : || [O.5] ENGINE    ||
// ||   :   `ADOC_TYPES_SEALED == 1` with zero mutation (`no_leak=true`) and 12B/16B C-ABI PODs.                        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | AsciiDoc Pure Scanner Engine              | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Delimiter/Line FSM | [B.2] Status Gate | [B.3] Tri-Aud WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] AsciiDoc Scanner   : `scan_adoc_document` tracks `////`/`----`/`....` & borders.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Leaf Status Gate   : `eval_adoc_scan_status` pure T4 selector (`+1/0/-1/-2`).      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational AsciiDoc scan boundary + `@body_contract`.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Read-Only AsciiDoc Delimiter & Border Scanner | Z=0 SCANNER ]----------------------------+ || [B.1] SCANNER   ||
// || | DOC: WHAT - Tracks `////`, `----`, `....`, width overflow, scaffold headings, open-border pairs & Block 1 gap.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Decouples pure document inspection from `CheckReport` mutation and external `asciidoctor` runs.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass line FSM plus tagged open-border & Block 1 span inspection into `AdocScanOutcome`.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Primary Read-Only AsciiDoc Scanner ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] SCAN_FN ||
// || | - - [ Group B.1.1.a: `scan_adoc_document` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Scans an AsciiDoc document text into a pure read-only [`AdocScanOutcome`].
 *
 * Tracks `////` comment blocks, `----` listing blocks, and `....` literal blocks independently
 * so embedded examples never toggle outer comment parsing, measures line lengths against
 * `effective_adoc_max_line_cols`, flags exposed `=..======` Block scaffold headings, collects
 * visible non-comment lines for link checking, and inspects 100-col tagged open-border pairs
 * and Block 1 header continuity.
 *
 * # Arguments
 * - `text`: Validated UTF-8 AsciiDoc document text.
 * - `rules`: Active [`RuleSet`] providing `vault_cols`, `adoc_ceiling_cols`, and `scaffold_heads`.
 *
 * # Returns
 * Populated [`AdocScanOutcome`] containing all structural findings and visible link lines.
 *
 * # Panics & Invariants
 * Pure read-only scanner with zero filesystem I/O and zero `CheckReport` mutation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Feeds `[E-LANG-0701]` (`DIAG_LANG_ADOC_HEADER_OR_SEAM`) and `[E-LANG-0702]`
 *   (`DIAG_LANG_ADOC_BORDER_OR_LINK`) in `adoc::verify`.
 */                                                                                                                  // | || [B.1] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.1] MU_SC     ||
pub fn scan_adoc_document(text: &str, rules: &RuleSet) -> AdocScanOutcome {                                          // | || [B.1] FN_SC     ||
    let eff_adoc_max = effective_adoc_max_line_cols(text, rules);                                                    // | || [B.1] SC_MAX    ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.1] SC_LNS    ||
    let mut out = AdocScanOutcome { eff_adoc_max, ..Default::default() };                                            // | || [B.1] SC_OUT    ||
    let mut in_comment = false;                                                                                      // | || [B.1] SC_IC     ||
    let mut in_listing = false;                                                                                      // | || [B.1] SC_IL     ||
    let mut in_literal = false;                                                                                      // | || [B.1] SC_IT     ||
    let mut cmt_open = 0usize;                                                                                       // | || [B.1] SC_CO     ||
    let mut lst_open = 0usize;                                                                                       // | || [B.1] SC_LO     ||
    let mut lit_open = 0usize;                                                                                       // | || [B.1] SC_TO     ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.1] SC_FOR    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] SC_LN     ||
        let trimmed = line.trim();                                                                                   // | || [B.1] SC_TR     ||
        if trimmed == "////" && !in_listing && !in_literal {                                                         // | || [B.1] SC_D1     ||
            in_comment = !in_comment;                                                                                // | || [B.1] SC_D1T    ||
            if in_comment { cmt_open = line_no; }                                                                    // | || [B.1] SC_D1L    ||
            continue;                                                                                                // | || [B.1] SC_D1C    ||
        }                                                                                                            // | || [B.1] SC_D1E    ||
        if trimmed == "----" && !in_comment && !in_literal {                                                         // | || [B.1] SC_D2     ||
            in_listing = !in_listing;                                                                                // | || [B.1] SC_D2T    ||
            if in_listing { lst_open = line_no; }                                                                    // | || [B.1] SC_D2L    ||
            continue;                                                                                                // | || [B.1] SC_D2C    ||
        }                                                                                                            // | || [B.1] SC_D2E    ||
        if trimmed == "...." && !in_comment && !in_listing {                                                         // | || [B.1] SC_D3     ||
            in_literal = !in_literal;                                                                                // | || [B.1] SC_D3T    ||
            if in_literal { lit_open = line_no; }                                                                    // | || [B.1] SC_D3L    ||
            continue;                                                                                                // | || [B.1] SC_D3C    ||
        }                                                                                                            // | || [B.1] SC_D3E    ||
        if in_comment {                                                                                              // | || [B.1] SC_CM0    ||
            let closed = is_sovereign_vault_line(line, rules.vault_cols);                                            // | || [B.1] SC_CM1    ||
            let beam = is_open_border_beam(line, rules.adoc_ceiling_cols);                                           // | || [B.1] SC_CM2    ||
            if !closed && !beam && line.len() > eff_adoc_max {                                                       // | || [B.1] SC_CM3    ||
                out.comment_over_lines.push((line_no, line.len()));                                                  // | || [B.1] SC_CM4    ||
            }                                                                                                        // | || [B.1] SC_CM5    ||
            continue;                                                                                                // | || [B.1] SC_CM6    ||
        }                                                                                                            // | || [B.1] SC_CME    ||
        if line.len() > eff_adoc_max { out.prose_over_lines.push((line_no, line.len())); }                           // | || [B.1] SC_PRS    ||
        if !in_listing && !in_literal && trimmed.starts_with('=') {                                                  // | || [B.1] SC_HD0    ||
            let eqs = trimmed.bytes().take_while(|&b| b == b'=').count();                                            // | || [B.1] SC_HD1    ||
            let rest = &trimmed[eqs..];                                                                              // | || [B.1] SC_HD2    ||
            if eqs <= 6 && rest.starts_with(' ')                                                                     // | || [B.1] SC_HD3    ||
                && is_scaffold_heading_with(rest.trim(), &rules.scaffold_heads)                                      // | || [B.1] SC_HD4    ||
            {                                                                                                        // | || [B.1] SC_HD5    ||
                out.scaffold_headings.push((line_no, trimmed.to_string()));                                          // | || [B.1] SC_HD6    ||
            }                                                                                                        // | || [B.1] SC_HD7    ||
        }                                                                                                            // | || [B.1] SC_HDE    ||
        if !in_listing && !in_literal && !trimmed.starts_with("//") {                                                // | || [B.1] SC_LK0    ||
            out.link_check_lines.push((line_no, (*line).to_string()));                                               // | || [B.1] SC_LK1    ||
        }                                                                                                            // | || [B.1] SC_LKE    ||
    }                                                                                                                // | || [B.1] SC_EFOR   ||
    if in_comment { out.unclosed_comment_line = Some(cmt_open); }                                                    // | || [B.1] SC_UC     ||
    if in_listing { out.unclosed_listing_line = Some(lst_open); }                                                    // | || [B.1] SC_UL     ||
    if in_literal { out.unclosed_literal_line = Some(lit_open); }                                                    // | || [B.1] SC_UT     ||
    if is_tagged_open_border_adoc_doc(text) {                                                                        // | || [B.1] SC_TB0    ||
        out.is_tagged_open_border = true;                                                                            // | || [B.1] SC_TB1    ||
        out.open_border_errors                                                                                       // | || [B.1] SC_TB2A   ||
            .extend(audit_tagged_open_border_pairs(&lines, false, rules.adoc_ceiling_cols));                         // | || [B.1] SC_TB2B   ||
        out.open_border_errors.extend(audit_optional_page_markers(&lines, false));                                   // | || [B.1] SC_TB3    ||
        let b1 = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 1:"))                                      // | || [B.1] SC_B1A    ||
            .map_or(usize::MAX, |i| i + 1);                                                                          // | || [B.1] SC_B1     ||
        let b2 = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 2:"))                                      // | || [B.1] SC_B2A    ||
            .map_or(lines.len() + 1, |i| i + 1);                                                                     // | || [B.1] SC_B2     ||
        if let Some((s, e)) = find_open_border_adoc_span(&lines, b1, b2, rules.adoc_ceiling_cols) {                  // | || [B.1] SC_SP0    ||
            for (rel, &bline) in lines[s - 1..e].iter().enumerate() {                                                // | || [B.1] SC_SP1    ||
                if bline.trim().is_empty() { out.block1_blank_lines.push(s + rel); }                                 // | || [B.1] SC_SP2    ||
            }                                                                                                        // | || [B.1] SC_SP3    ||
        }                                                                                                            // | || [B.1] SC_SPE    ||
    }                                                                                                                // | || [B.1] SC_TBE    ||
    out                                                                                                            // ==| || [B.1] SC_RET    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Exposes `eval_adoc_scan_status` evaluating Rev 5 and readiness into `AdocLeafStatus`.               | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `ADOC_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_adoc_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`AdocLeafStatus`] for `adoc::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `ADOC_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * - [`AdocLeafStatus::Halt`] (`-2`) if `ADOC_TYPES_SEALED != 1` or `rev != 5`.
 * - [`AdocLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`AdocLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_adoc_scan_status(rev: u32, ready: bool) -> AdocLeafStatus {                                        // | || [B.2] FN_EV     ||
    if ADOC_TYPES_SEALED != 1 || rev != ADOC_SCAN_INTERFACE_REV { AdocLeafStatus::Halt }                             // | || [B.2] EV_H      ||
    else if !ready { AdocLeafStatus::Rollback }                                                                      // | || [B.2] EV_R      ||
    else { AdocLeafStatus::Proceed }                                                                               // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Walks AsciiDoc files safely so code blocks never trigger fake syntax or link errors.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_adoc_document` returning a pure `AdocScanOutcome` for             : || [B.3] INTERMED  ||
// ||   :   `adoc::verify` and direct functional testing.                                                               : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x02`) downward-interlocked on                : || [B.3] ENGINE    ||
// ||   :   `ADOC_TYPES_SEALED == 1` with zero side effects (`no_leak=true`).                                           : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | AsciiDoc Scan 4x4 Bench            | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `ADOC_TYPES_SEALED == 1` & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `adoc_scan_self_audit()` verifying delimiters, headings & open borders.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `adoc_scan_triad_gate(rev)` + `DAR_MAP` escalation ledger (`0701..0704`).    | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving FSM, borders & `0x02` baton commit.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `adoc_scan_proof_sheet()` (1x eval -> `0x02` baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ADOC_TYPES_SEALED == 1`, Rev 5, baton `0x02`, module ID & 12B/16B POD sizes.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if `adoc::types` seal or scanner ABI drifts.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five zero-cost `const _: () = assert!(...)` assertions verified at compile time.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seal, Baton & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time AsciiDoc Scan Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(ADOC_TYPES_SEALED == 1);                                                                     // ==| || [A.1] TY_PIN    ||
const _: () = assert!(ADOC_SCAN_INTERFACE_REV == 5 && ADOC_SCAN_BATON_BIT == 0x02);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!ADOC_SCAN_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<AdocScanFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AdocScanProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean delimiter pairing and unclosed fence / scaffold capture in memory.                   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies pure read-only AsciiDoc scanning stays accurate before `adoc::verify` runs.               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `adoc_scan_self_audit()` returning static `E-LANG-0704` messages on drift.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `adoc_scan_self_audit` Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `adoc_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `adoc::scan::scan_adoc_document`.
 *
 * # Arguments
 * None (validates compiled scanner against nominal and fault AsciiDoc fixtures in memory).
 *
 * # Returns
 * `Ok(())` when clean docs report zero findings and unclosed fences + scaffolds are caught.
 *
 * # Errors
 * Returns a static `[E-LANG-0704]` reason if any scanner invariant fails.
 *
 * # Panics & Invariants
 * Never panics and never writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`: Emitted on scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn adoc_scan_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok = scan_adoc_document("////\nBLOCK 1:\n////\n= Title\n\n----\ncode\n----\n", &rules);                      // | || [A.2] SA_OK     ||
    if !ok.is_clean() {                                                                                              // | || [A.2] SA_C1     ||
        return Err("[E-LANG-0704] adoc::scan self-audit failed: clean doc rejected");                                // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad = scan_adoc_document("== Block 2\n----\nunclosed\n", &rules);                                            // | || [A.2] SA_BD     ||
    if bad.scaffold_headings.len() != 1 || bad.unclosed_listing_line != Some(2) {                                    // | || [A.2] SA_C2     ||
        return Err("[E-LANG-0704] adoc::scan self-audit failed: scaffold or fence missed");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `adoc_scan_triad_gate(rev)` and pins the `DAR_MAP` for `DIAG_LANG_ADOC_*`.                     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `adoc_scan_self_audit()` then `eval_adoc_scan_status(rev, true)`.                             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `adoc_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `adoc_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `adoc::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`AdocLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`AdocLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn adoc_scan_triad_gate(rev: u32) -> AdocLeafStatus {                                                            // | || [A.3] FN_TG     ||
    if adoc_scan_self_audit().is_err() { return AdocLeafStatus::Halt; }                                              // | || [A.3] TG_SA     ||
    eval_adoc_scan_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies delimiter independence, width & scaffold capture, Block 1 blanks & `0x02` commit.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `adoc::scan` handles all AsciiDoc block states under `cargo test --lib`.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `adoc::scan` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying nested delimiter isolation inside listings.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `////` inside `----` does not toggle comment mode and lines stay clean.
     *
     * # Panics & Invariants
     * Panics via `assert!` if delimiter isolation regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` scan without false `[E-LANG-0701]` delimiter hits.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_adoc_scan_sec1_always_pass_nested_delimiter_isolation() {                                                // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let doc = "----\n////\nlink:inside_code.adoc[x]\n----\nVisible text.\n";                                     // | || [A.4] T1_D      ||
        let out = scan_adoc_document(doc, &rules);                                                                   // | || [A.4] T1_O      ||
        assert!(out.is_clean());                                                                                     // | || [A.4] T1_A1     ||
        assert_eq!(out.link_check_lines.len(), 1);                                                                   // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test capturing unclosed `////`, `----`, `....` & scaffolds.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when unclosed comment, listing, literal, and exposed scaffold heading are captured.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any defect escapes observation.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-0701]` observation fields cleanly.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_adoc_scan_sec2_never_fail_captures_unclosed_delims_and_scaffolds() {                                     // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        assert_eq!(scan_adoc_document("////\nopen", &rules).unclosed_comment_line, Some(1));                         // | || [A.4] T2_A1     ||
        assert_eq!(scan_adoc_document("....\nopen", &rules).unclosed_literal_line, Some(1));                         // | || [A.4] T2_A2     ||
        let bad_h = scan_adoc_document("== Block 3: Body\n", &rules);                                                // | || [A.4] T2_H      ||
        assert_eq!(bad_h.scaffold_headings.len(), 1);                                                                // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking single-line comment skip & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `//` lines are excluded from `link_check_lines` and triad gate clears at Rev 5.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on invariant drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms precision of `[E-LANG-0702]` and `[E-LANG-0704]` triad checks.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_adoc_scan_sec3_invariants_comment_skip_and_triad() {                                                     // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let out = scan_adoc_document("// link:ignored.adoc[x]\n", &rules);                                           // | || [A.4] T3_O      ||
        assert!(out.link_check_lines.is_empty());                                                                    // | || [A.4] T3_A1     ||
        assert_eq!(adoc_scan_triad_gate(5), AdocLeafStatus::Proceed);                                                // | || [A.4] T3_A2     ||
        assert_eq!(adoc_scan_triad_gate(0), AdocLeafStatus::Halt);                                                   // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `adoc_scan_proof_sheet` packs `0x02` and `commit_adoc_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_adoc_scan_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = adoc_scan_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = adoc_scan_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_adoc_scan_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_adoc_scan_baton(&card), Ok(ADOC_SCAN_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AdocScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `adoc/mod.rs` verify `adoc::scan` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `adoc_scan_flight_card` and `is_adoc_scan_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `adoc_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `adoc::scan` criteria once (`1x`) and synthesizes a 16-byte [`AdocScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `ADOC_TYPES_SEALED` and [`adoc_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`AdocScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 704` (`[E-LANG-0704 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn adoc_scan_proof_sheet() -> AdocScanProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if ADOC_TYPES_SEALED == 1 && ADOC_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if adoc_scan_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_adoc_scan_status(ADOC_SCAN_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && ADOC_SCAN_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 704 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (ADOC_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    AdocScanProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms AsciiDoc fence and open-border scanning stays accurate before verdicts run.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc scan leaf (`0x02`) `rust_audit.lib` bench releasing    : || [A.6] ENGINE    ||
// ||   :   `0x02` strictly when downward `ADOC_TYPES_SEALED == 1` and scanner checks hold (`no_leak=true`).            : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `adoc_scan_flight_card` & `is_adoc_scan_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_adoc_scan_rail` & `project_adoc_scan_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `ADOC_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_adoc_scan` & `commit_adoc_scan_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `AdocScanFlightCard` via 1x `adoc_scan_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `adoc_scan_flight_card` & `is_adoc_scan_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`AdocScanFlightCard`] by evaluating [`adoc_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `adoc_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`AdocScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 704` (`[E-LANG-0704 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn adoc_scan_flight_card() -> AdocScanFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = adoc_scan_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    AdocScanFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { ADOC_SCAN_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `adoc::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `adoc_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0704 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_adoc_scan_ready() -> bool { adoc_scan_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AdocScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B AsciiDoc scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_adoc_scan_rail` & `project_adoc_scan_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`AdocScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0701 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_adoc_scan_rail(card: &AdocScanFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`AdocScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocScanFlightCard`].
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
pub const fn project_adoc_scan_tryte5(card: &AdocScanFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `ADOC_SCAN_SEALED = 1` consumed by `adoc::verify` & hub.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `adoc/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `adoc::verify` `A.1`.                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `ADOC_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `adoc::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify the pure AsciiDoc scanner and 12B/16B
 * PODs; read by `adoc::verify` and `adoc/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-0704 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const ADOC_SCAN_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `ADOC_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_adoc_scan` pure predicate gating `commit_adoc_scan_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_adoc_scan` & `commit_adoc_scan_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_adoc_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0704 | Tryte5 243/0xF3 Halt]` in [`commit_adoc_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_adoc_scan(card: &AdocScanFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    ADOC_SCAN_SEALED == 1 && card.baton_mask == ADOC_SCAN_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_adoc_scan`] before releasing `ADOC_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(ADOC_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0704")` whenever [`can_commit_adoc_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0704 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_ADOC_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_adoc_scan_baton(card: &AdocScanFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_adoc_scan(card) { Ok(ADOC_SCAN_BATON_BIT) } else { Err("E-LANG-0704") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes pure AsciiDoc line scanning cleanly before emitting any proofreading verdicts.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_adoc_content`, fence/tag/link scanners, and `0x02` baton seal.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc scan (`0x02`) leaf closing with 12B/16B PODs & seal.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : AsciiDoc fences, seams, widths & link scans clear `0x02` baton cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory AsciiDoc scan posture resting calmly at `0:AWAIT`.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner drift isolated before `adoc::verify` builds `CheckReport`.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-0704`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 45:28 (open:WEB) [C5.171[+-0--]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Israel said, "It is enough. Joseph my son is still alive. I will go and see him before I die.""            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
