// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Markdown Auditor Scan Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/md/scan.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.md.scan                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.md                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0080`) - Markdown GFM Fence, HTML Comment, Tag Seam & Link Scanner (`0x02`)  | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Markdown Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Scan `.md` Files With GFM Fence & HTML Comment FSM, YAML Frontmatter, Tag Seams & Link Parsing   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Markdown Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `.md` documents with zero external markdown crates            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Fence/HTML FSM | MAX=READMEs, AGENTS.md & Skills   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: md/mod.rs | below: md/types.rs + Rungs 1..6 (`0x007F`) | out: md/verify.rs               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Length-aware GFM backtick/tilde fence FSM prevents code examples from tripping HTML/link scan.| || [M.6] INVAR 2   ||
// || |                3. Extracts `[label](target)`, `[id]: target`, `tag::`/`end::` borders, and YAML frontmatter.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 17:15                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "And he saith unto me, The waters which thou sawest, where the whore sitteth, are peoples, and multitudes,  : || [Z:-1] KJV_TXT  ||
// ||   :    and nations, and tongues."                                                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Corinthians 13:1                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "If I speak with the languages of men and of angels, but don't have love, I have become sounding brass, or  : || [Z:-1] WEB_TXT  ||
// ||   :    a clanging cymbal."                                                                                        : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C127.129[00+0-]] (Revelation 17:15) | [C117.235[+++-0]] (1 Corinthians 13:1) dual-witness     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Careful Markdown fence and comment scanning keeps every storefront clear and leak-free         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:98a0a68a45381e9d3f1c078a:8603802d104feb3c41d3a204a7b10117f23b140ffea70587      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads `.md` files safely so code examples inside backticks never get mistaken for    : || [M.8] HUMAN     ||
// ||   :     broken HTML comments or missing relative links while real fence/link mistakes stand out immediately.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_md_content()` populating `MdScanOutcome` with balanced GFM    : || [M.8] INTERMED  ||
// ||   :     fences, HTML comments, YAML frontmatter bounds, `tag::`/`end::` borders, and extracted link targets.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Markdown scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `md::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure structural observations into `md::verify`. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Markdown scanner FSM contract, and ALGO-02 V2 witness locked; yielding Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Markdown Scanner & PODs           | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `md::scan`.                | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `md::types`, `core` open-border helpers & `RuleSet`.                       | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `MD_SCAN_INTERFACE_REV`, `MD_SCAN_BATON_BIT` (`0x02`) & module ID.         | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `MdScanFlightCard` & 16B `MdScanProofSheet`.                           | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining pure read-only Markdown scanning.          | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::md::scan`.                       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`0801..0804`), and pure read-only guarantees.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `md::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure read-only Markdown fence/comment FSM, inline backtick stripper, link target extractor,
 * and dual-posture structure scanner (`traditional::md::scan`, leaf baton `0x02`).
 *
 * # Purpose
 * Scans CommonMark/GFM documents into `MdScanOutcome` across both strict
 * `tagged-open100` and permissive `legacy-md` postures while keeping inline code spans immune
 * to HTML comment and link parsing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0801 | Tryte5 244/0xF4 Rollback]`: Feeds seam pair, marker & legacy 5-Block checks.
 * - `[E-LANG-0802 | Tryte5 244/0xF4 Rollback]`: Feeds line-width, fence, and HTML comment checks.
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Feeds scaffold-heading and link-target extraction.
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit or Commit Law fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `md::types`, `core` open-border/banner helpers, and `rules::RuleSet`.                       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan`) with zero lateral imports.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `md::types`, `core` & `RuleSet` Imports ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    MD_TYPES_SEALED, MdLeafStatus, MdPosture, MdScanOutcome, detect_opening_fence,                                   // | || [O.2] USE_TY1   ||
    extract_atx_heading_text, find_matching_backticks, is_closing_fence,                                             // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    audit_optional_page_markers, audit_tagged_open_border_pairs, is_block_banner_line,                               // | || [O.2] USE_CR1   ||
    is_md_v2_seal_exempt_line, is_scaffold_heading_with,                                                             // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `MD_SCAN_MODULE_ID`.                                            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`MD_TYPES_SEALED == 1`) and static ABI calipers in Block 4.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::md::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_md_scan_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MD_SCAN_INTERFACE_REV: u32 = 5;                                                                          // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::md::scan` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` rolled by `md/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MD_SCAN_BATON_BIT: u32 = 0x02;                                                                           // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical dot-separated module identity constant for `md::scan` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `md/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MD_SCAN_MODULE_ID: &str =                                                                                  // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.md.scan";                                  // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MdScanFlightCard` (12B) and `MdScanProofSheet` (16B) stack PODs.                           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `md::verify` and `md/mod.rs`.                               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `MdScanFlightCard` & 16B `MdScanProofSheet` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `md::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `804` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MdScanFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `804` on self-audit halt).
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
     * Leaf ordinal inside the Markdown capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `md::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `804` (`E-LANG-0804`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 804`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MdScanProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `804` (`E-LANG-0804`).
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
// ||   : For Everyday Builders: Walks Markdown files safely so inline code examples never trip comment/link checks.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates fence/HTML-comment FSM, backtick stripping, ref/inline link parsing,   : || [O.5] INTERMED  ||
// ||   :   and tagged vs legacy scanning cleanly from `CheckReport` emission inside `md::verify`.                      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown scan leaf (`0x02`) downward-interlocked on             : || [O.5] ENGINE    ||
// ||   :   `MD_TYPES_SEALED == 1` with zero mutation (`no_leak=true`) and 12B/16B C-ABI PODs.                          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Markdown Pure Scan & Fixture Engine       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Line/Link Helpers | [B.2] Document Scanner | [B.3] Fixture/Gate | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Line/Link Scanners : `extract_visible_md_line`, `strip_inline_backticks` & links.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Document Scanner   : `scan_md_document` across `TaggedOpen100` & `LegacyMd`.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Fixture & Gate     : `sample_clean_tagged_md` & `eval_md_scan_status`.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Markdown scan boundary + `@body_contract`.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Visible Line, Backtick Stripper & Link Target Parsers | Z=0 LEXICAL ]-------------------------+ || [B.1] LEXICAL   ||
// || | DOC: WHAT - Strips HTML comments outside inline backticks, strips backticks, and extracts ref/paren targets.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Markdown comment/link parsing accurate even with escaped chars, nested parens & inline code.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure string/byte scanners returning slices or owned strings with zero `CheckReport` side effects.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Comment Stripper, Backtick Stripper & Link Target Extractors ([MIN/REQ]) ]------------------------- | || [B.1.1] LEX_FNS ||
// || | - - [ Group B.1.1.a: `extract_visible_md_line`, `strip_inline_backticks` & Link Parsers ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Extracts visible Markdown content from `line`, stripping HTML comments outside inline backticks.
 *
 * # Arguments
 * - `line`: Raw Markdown source line.
 * - `line_no`: 1-based line number recorded when an HTML comment opens on this line.
 * - `comment_open_line`: Mutable tracker holding the opening line of an active `<!--` comment.
 *
 * # Returns
 * Owned `String` containing all visible (non-comment) segments of `line`.
 *
 * # Panics & Invariants
 * Never panics on multi-byte UTF-8 characters or unclosed `<!--` comments.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0802 | Tryte5 244/0xF4 Rollback]`: Tracks unclosed `<!--` across lines.
 */                                                                                                                  // | || [B.1] DOC_EVL   ||
#[must_use]                                                                                                          // | || [B.1] MU_EVL    ||
pub fn extract_visible_md_line(                                                                                      // | || [B.1] FN_EVL0   ||
    line: &str, line_no: usize, comment_open_line: &mut Option<usize>,                                               // | || [B.1] FN_EVL    ||
) -> String {                                                                                                        // | || [B.1] FN_EVL2   ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] EVL_B     ||
    let mut out = String::with_capacity(line.len());                                                                 // | || [B.1] EVL_O     ||
    let mut i = 0usize;                                                                                              // | || [B.1] EVL_I     ||
    while i < bytes.len() {                                                                                          // | || [B.1] EVL_WH    ||
        if comment_open_line.is_some() {                                                                             // | || [B.1] EVL_CM0   ||
            if let Some(end_rel) = line[i..].find("-->") {                                                           // | || [B.1] EVL_CM1   ||
                *comment_open_line = None;                                                                           // | || [B.1] EVL_CM2   ||
                i += end_rel + 3;                                                                                    // | || [B.1] EVL_CM3   ||
            } else { break; }                                                                                        // | || [B.1] EVL_CM4   ||
            continue;                                                                                                // | || [B.1] EVL_CM5   ||
        }                                                                                                            // | || [B.1] EVL_CME   ||
        if bytes[i] == b'\\' && i + 1 < bytes.len() {                                                                // | || [B.1] EVL_ES0   ||
            out.push(bytes[i] as char);                                                                              // | || [B.1] EVL_ES1   ||
            out.push(bytes[i + 1] as char);                                                                          // | || [B.1] EVL_ES2   ||
            i += 2;                                                                                                  // | || [B.1] EVL_ES3   ||
            continue;                                                                                                // | || [B.1] EVL_ES4   ||
        }                                                                                                            // | || [B.1] EVL_ESE   ||
        if bytes[i] == b'`' {                                                                                        // | || [B.1] EVL_BT0   ||
            let tick_len = bytes[i..].iter().take_while(|&&b| b == b'`').count();                                    // | || [B.1] EVL_BT1   ||
            if let Some(rel) = find_matching_backticks(&bytes[i + tick_len..], tick_len) {                           // | || [B.1] EVL_BT2   ||
                let end = i + tick_len + rel + tick_len;                                                             // | || [B.1] EVL_BT3   ||
                out.push_str(&line[i..end]);                                                                         // | || [B.1] EVL_BT4   ||
                i = end;                                                                                             // | || [B.1] EVL_BT5   ||
            } else {                                                                                                 // | || [B.1] EVL_BT6   ||
                out.push_str(&line[i..i + tick_len]);                                                                // | || [B.1] EVL_BT7   ||
                i += tick_len;                                                                                       // | || [B.1] EVL_BT8   ||
            }                                                                                                        // | || [B.1] EVL_BT9   ||
            continue;                                                                                                // | || [B.1] EVL_BTA   ||
        }                                                                                                            // | || [B.1] EVL_BTE   ||
        if line[i..].starts_with("<!--") {                                                                           // | || [B.1] EVL_OP0   ||
            *comment_open_line = Some(line_no);                                                                      // | || [B.1] EVL_OP1   ||
            i += 4;                                                                                                  // | || [B.1] EVL_OP2   ||
            continue;                                                                                                // | || [B.1] EVL_OP3   ||
        }                                                                                                            // | || [B.1] EVL_OPE   ||
        let ch = line[i..].chars().next().unwrap_or('\0');                                                           // | || [B.1] EVL_CH    ||
        out.push(ch);                                                                                                // | || [B.1] EVL_PSH   ||
        i += ch.len_utf8();                                                                                          // | || [B.1] EVL_INC   ||
    }                                                                                                                // | || [B.1] EVL_EWH   ||
    out                                                                                                            // ==| || [B.1] EVL_RET   ||
}                                                                                                                    // | || [B.1] FN_EVLE   ||
/**
 * Removes balanced CommonMark inline backtick code spans from a visible Markdown line.
 *
 * # Arguments
 * - `line`: Visible Markdown line to sanitize prior to link extraction.
 *
 * # Returns
 * Owned `String` with matched inline code spans excised cleanly.
 *
 * # Panics & Invariants
 * Never panics on multi-byte UTF-8 characters or unmatched backtick runs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Protects local Markdown link checks.
 */                                                                                                                  // | || [B.1] DOC_SB    ||
#[must_use]                                                                                                          // | || [B.1] MU_SB     ||
pub fn strip_inline_backticks(line: &str) -> String {                                                                // | || [B.1] FN_SB     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] SB_B      ||
    let mut out = String::with_capacity(line.len());                                                                 // | || [B.1] SB_O      ||
    let mut i = 0usize;                                                                                              // | || [B.1] SB_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] SB_WH     ||
        if bytes[i] == b'`' {                                                                                        // | || [B.1] SB_BT0    ||
            let run = bytes[i..].iter().take_while(|&&b| b == b'`').count();                                         // | || [B.1] SB_BT1    ||
            if let Some(rel) = find_matching_backticks(&bytes[i + run..], run) {                                     // | || [B.1] SB_BT2    ||
                i += run + rel + run;                                                                                // | || [B.1] SB_BT3    ||
                continue;                                                                                            // | || [B.1] SB_BT4    ||
            }                                                                                                        // | || [B.1] SB_BT5    ||
            out.push_str(&line[i..i + run]);                                                                         // | || [B.1] SB_BT6    ||
            i += run;                                                                                                // | || [B.1] SB_BT7    ||
            continue;                                                                                                // | || [B.1] SB_BT8    ||
        }                                                                                                            // | || [B.1] SB_BTE    ||
        let ch = line[i..].chars().next().unwrap_or('\0');                                                           // | || [B.1] SB_CH     ||
        out.push(ch);                                                                                                // | || [B.1] SB_PSH    ||
        i += ch.len_utf8();                                                                                          // | || [B.1] SB_INC    ||
    }                                                                                                                // | || [B.1] SB_EWH    ||
    out                                                                                                            // ==| || [B.1] SB_RET    ||
}                                                                                                                    // | || [B.1] FN_SBE    ||
/**
 * Extracts the destination slice from a reference-style Markdown link definition (`[id]: target`).
 *
 * # Arguments
 * - `line`: Backtick-stripped visible Markdown line.
 *
 * # Returns
 * `Some(target_tail)` for non-footnote `[id]: target` lines, else `None`.
 *
 * # Panics & Invariants
 * Pure zero-allocation slice parser skipping `[^footnote]` definitions; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Feeds reference-link existence verification.
 */                                                                                                                  // | || [B.1] DOC_RF    ||
#[must_use]                                                                                                          // | || [B.1] MU_RF     ||
pub fn parse_ref_link_target(line: &str) -> Option<&str> {                                                           // | || [B.1] FN_RF     ||
    let trimmed = line.trim_start();                                                                                 // | || [B.1] RF_TR     ||
    if !trimmed.starts_with('[') || trimmed.starts_with("[^") { return None; }                                       // | || [B.1] RF_PFX    ||
    let bytes = trimmed.as_bytes();                                                                                  // | || [B.1] RF_B      ||
    let mut i = 1usize;                                                                                              // | || [B.1] RF_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] RF_WH     ||
        if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 2; continue; }                                            // | || [B.1] RF_ESC    ||
        if bytes[i] == b']' {                                                                                        // | || [B.1] RF_CL0    ||
            if bytes.get(i + 1) == Some(&b':') {                                                                     // | || [B.1] RF_CL1    ||
                let after = trimmed[i + 2..].trim();                                                                 // | || [B.1] RF_CL2    ||
                return if after.is_empty() { None } else { Some(after) };                                            // | || [B.1] RF_CL3    ||
            }                                                                                                        // | || [B.1] RF_CL4    ||
            return None;                                                                                             // | || [B.1] RF_CL5    ||
        }                                                                                                            // | || [B.1] RF_CLE    ||
        i += 1;                                                                                                      // | || [B.1] RF_INC    ||
    }                                                                                                                // | || [B.1] RF_EWH    ||
    None                                                                                                           // ==| || [B.1] RF_RET    ||
}                                                                                                                    // | || [B.1] FN_RFE    ||
/**
 * Extracts a balanced parenthesized link destination slice starting at `open_end` after `(`.
 *
 * # Arguments
 * - `s`: Backtick-stripped visible Markdown line.
 * - `open_end`: Byte index immediately following the opening `'('`.
 *
 * # Returns
 * `Some((inner_slice, next_byte_index))` on balanced closure, else `None`.
 *
 * # Panics & Invariants
 * Handles escaped `\)` and nested `(...)` cleanly with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Feeds inline Markdown link verification.
 */                                                                                                                  // | || [B.1] DOC_PR    ||
#[must_use]                                                                                                          // | || [B.1] MU_PR     ||
pub fn extract_paren_target(s: &str, open_end: usize) -> Option<(&str, usize)> {                                     // | || [B.1] FN_PR     ||
    let bytes = s.as_bytes();                                                                                        // | || [B.1] PR_B      ||
    let mut depth = 1usize;                                                                                          // | || [B.1] PR_D      ||
    let mut i = open_end;                                                                                            // | || [B.1] PR_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] PR_WH     ||
        if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 2; continue; }                                            // | || [B.1] PR_ESC    ||
        if bytes[i] == b'(' { depth += 1; }                                                                          // | || [B.1] PR_OP     ||
        else if bytes[i] == b')' {                                                                                   // | || [B.1] PR_CL0    ||
            depth -= 1;                                                                                              // | || [B.1] PR_CL1    ||
            if depth == 0 { return Some((&s[open_end..i], i + 1)); }                                                 // | || [B.1] PR_CL2    ||
        }                                                                                                            // | || [B.1] PR_CLE    ||
        i += 1;                                                                                                      // | || [B.1] PR_INC    ||
    }                                                                                                                // | || [B.1] PR_EWH    ||
    None                                                                                                           // ==| || [B.1] PR_RET    ||
}                                                                                                                    // | || [B.1] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Dual-Posture Markdown Document Scanner | Z=0 SCANNER ]------------------------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Scans width, open-border seams, legacy 5-Block order, fences, comments, headings & visible lines.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Decouples all Markdown observation cleanly from `CheckReport` emission inside `md::verify`.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Runs posture-specific border/order checks followed by the unified fence/HTML-comment FSM.           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Read-Only Markdown Structure Scanner ([MIN/REQ]) ]----------------------------------------- | || [B.2.1] SCAN_FN ||
// || | - - [ Group B.2.1.a: `scan_md_document` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Scans a Markdown document under `posture` into a pure read-only [`MdScanOutcome`].
 *
 * # Arguments
 * - `text`: Validated UTF-8 Markdown document text.
 * - `posture`: Active [`MdPosture`] (`TaggedOpen100` strict vs `LegacyMd` permissive).
 * - `rules`: Active [`RuleSet`] governing `md_max_line_cols`, `md_ceiling_cols`, and scaffolds.
 *
 * # Returns
 * Populated [`MdScanOutcome`] holding width, seam, legacy banner, fence, comment, heading, and
 * visible link-line observations.
 *
 * # Panics & Invariants
 * Pure read-only scanner with zero filesystem I/O and zero `CheckReport` mutation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Feeds `DIAG_LANG_MD_FRONTMATTER_OR_SEAM` (`0801`), `BORDER_OR_FENCE` (`0802`), and
 *   `LINK_OR_LEAK` (`0803`) in `md::verify`.
 */                                                                                                                  // | || [B.2] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.2] MU_SC     ||
pub fn scan_md_document(text: &str, posture: MdPosture, rules: &RuleSet) -> MdScanOutcome {                          // | || [B.2] FN_SC     ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.2] SC_LNS    ||
    let strict = posture == MdPosture::TaggedOpen100;                                                                // | || [B.2] SC_STR    ||
    let mut out = MdScanOutcome {                                                                                    // | || [B.2] SC_OUT0   ||
        posture, width_over_lines: Vec::new(), seam_errors: Vec::new(),                                              // | || [B.2] SC_OUT1   ||
        legacy_banner_errors: Vec::new(), scaffold_headings: Vec::new(), visible_lines: Vec::new(),                  // | || [B.2] SC_OUT2   ||
        unclosed_fence: None, unclosed_comment_line: None,                                                           // | || [B.2] SC_OUT3   ||
    };                                                                                                               // | || [B.2] SC_OUTE   ||
    if strict {                                                                                                      // | || [B.2] SC_ST0    ||
        for (idx, line) in lines.iter().enumerate() {                                                                // | || [B.2] SC_WL0    ||
            if line.len() > rules.md_max_line_cols && !is_md_v2_seal_exempt_line(line) {                             // | || [B.2] SC_WL1    ||
                out.width_over_lines.push((idx + 1, line.len()));                                                    // | || [B.2] SC_WL2    ||
            }                                                                                                        // | || [B.2] SC_WL3    ||
        }                                                                                                            // | || [B.2] SC_WLE    ||
        out.seam_errors.extend(audit_tagged_open_border_pairs(&lines, true, rules.md_ceiling_cols));                 // | || [B.2] SC_SM1    ||
        out.seam_errors.extend(audit_optional_page_markers(&lines, true));                                           // | || [B.2] SC_SM2    ||
    } else {                                                                                                         // | || [B.2] SC_LG0    ||
        let markers = ["BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:"];                                  // | || [B.2] SC_MK     ||
        let mut seen = [false; 5];                                                                                   // | || [B.2] SC_SN     ||
        let mut max_seen = 0usize;                                                                                   // | || [B.2] SC_MX     ||
        for (idx, line) in lines.iter().enumerate() {                                                                // | || [B.2] SC_LF0    ||
            let line_no = idx + 1;                                                                                   // | || [B.2] SC_LN     ||
            for (m_idx, marker) in markers.iter().enumerate() {                                                      // | || [B.2] SC_LM0    ||
                if is_block_banner_line(line, marker) {                                                              // | || [B.2] SC_LB0    ||
                    if seen[m_idx] {                                                                                 // | || [B.2] SC_LD     ||
                        out.legacy_banner_errors.push((                                                              // | || [B.2] SC_LD1    ||
                            Some(line_no),                                                                           // | || [B.2] SC_LD2A   ||
                            format!("Duplicate Markdown structural banner '{marker}'"),                              // | || [B.2] SC_LD2    ||
                        ));                                                                                          // | || [B.2] SC_LD3    ||
                    } else if m_idx + 1 < max_seen {                                                                 // | || [B.2] SC_LO     ||
                        out.legacy_banner_errors.push((                                                              // | || [B.2] SC_LO1    ||
                            Some(line_no),                                                                           // | || [B.2] SC_LO2A   ||
                            format!("Out-of-order Markdown structural banner '{marker}'"),                           // | || [B.2] SC_LO2    ||
                        ));                                                                                          // | || [B.2] SC_LO3    ||
                    }                                                                                                // | || [B.2] SC_LOE    ||
                    seen[m_idx] = true;                                                                              // | || [B.2] SC_ST     ||
                    max_seen = max_seen.max(m_idx + 1);                                                              // | || [B.2] SC_MXU    ||
                    break;                                                                                           // | || [B.2] SC_BRK    ||
                }                                                                                                    // | || [B.2] SC_LBE    ||
            }                                                                                                        // | || [B.2] SC_LME    ||
        }                                                                                                            // | || [B.2] SC_LFE    ||
        for (m_idx, marker) in markers.iter().enumerate() {                                                          // | || [B.2] SC_MS0    ||
            if !seen[m_idx] {                                                                                        // | || [B.2] SC_MS1    ||
                out.legacy_banner_errors.push((                                                                      // | || [B.2] SC_MS2    ||
                    None, format!("Missing mandatory Markdown structural banner '{marker}'"),                        // | || [B.2] SC_MS3    ||
                ));                                                                                                  // | || [B.2] SC_MS4    ||
            }                                                                                                        // | || [B.2] SC_MS5    ||
        }                                                                                                            // | || [B.2] SC_MSE    ||
    }                                                                                                                // | || [B.2] SC_STE    ||
    let mut fence: Option<(u8, usize, usize)> = None;                                                                // | || [B.2] SC_FN     ||
    let mut cmt_open: Option<usize> = None;                                                                          // | || [B.2] SC_CM     ||
    for (idx, &raw_line) in lines.iter().enumerate() {                                                               // | || [B.2] SC_F0     ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SC_F1     ||
        if let Some((f_ch, f_len, _)) = fence {                                                                      // | || [B.2] SC_FC0    ||
            if is_closing_fence(raw_line, f_ch, f_len) { fence = None; }                                             // | || [B.2] SC_FC1    ||
            continue;                                                                                                // | || [B.2] SC_FC2    ||
        }                                                                                                            // | || [B.2] SC_FCE    ||
        if cmt_open.is_none() && let Some((f_ch, f_len)) = detect_opening_fence(raw_line) {                          // | || [B.2] SC_FO0    ||
            fence = Some((f_ch, f_len, line_no));                                                                    // | || [B.2] SC_FO1    ||
            continue;                                                                                                // | || [B.2] SC_FO2    ||
        }                                                                                                            // | || [B.2] SC_FOE    ||
        let visible = extract_visible_md_line(raw_line, line_no, &mut cmt_open);                                     // | || [B.2] SC_VIS    ||
        if visible.trim().is_empty() { continue; }                                                                   // | || [B.2] SC_VSK    ||
        if strict && let Some(h) = extract_atx_heading_text(&visible)                                                // | || [B.2] SC_SH0    ||
            && is_scaffold_heading_with(h, &rules.scaffold_heads)                                                    // | || [B.2] SC_SH1    ||
        { out.scaffold_headings.push((line_no, h.to_string())); }                                                    // | || [B.2] SC_SH2    ||
        out.visible_lines.push((line_no, visible));                                                                  // | || [B.2] SC_VPS    ||
    }                                                                                                                // | || [B.2] SC_FE     ||
    if let Some((ch, _, open_ln)) = fence { out.unclosed_fence = Some((ch, open_ln)); }                              // | || [B.2] SC_UF     ||
    out.unclosed_comment_line = cmt_open;                                                                            // | || [B.2] SC_UC     ||
    out                                                                                                            // ==| || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Clean Tagged Fixture Builder & Leaf Status Evaluator | Z=0 FIXTURE ]--------------------------+ || [B.3] FIXTURE   ||
// || | DOC: WHAT - Exposes `sample_clean_tagged_md()` fixture builder and pure `eval_md_scan_status`.                  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Shares the exact 100-col tagged open-border Markdown golden probe cleanly across `scan` & `verify`. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Constructs exact 100-col `<!-- === / --- ... tag::[] -->` lines paired 1:1 with `end::[]`.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Clean 100-Col Tagged Fixture Builder & Pure Status Gate ([STD]) ]---------------------------------- | || [B.3.1] FIX_FNS ||
// || | - - [ Group B.3.1.a: `sample_clean_tagged_md` & `eval_md_scan_status` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Formats a 100-column tagged open-border Markdown opening beam (`<!-- ... tag::[] -->`).
 *
 * # Arguments
 * - `prefix`: Opening comment prefix (e.g., `"<!-- ===[ BLOCK 1: METADATA ]"`).
 * - `fill_ch`: Beam fill character (`'='` or `'-'`).
 * - `tag`: AsciiDoc/Markdown tag identifier embedded in `tag::<tag>[]`.
 *
 * # Returns
 * Owned `String` padded cleanly to 100 ASCII columns.
 *
 * # Panics & Invariants
 * Uses `saturating_sub`; never panics on any tag length.
 *
 * # Diagnostic & DAR Codes
 * - Supports `[E-LANG-0801]` tagged open-border seam verification in self-audit & tests.
 */                                                                                                                  // | || [B.3] DOC_BO    ||
fn md_border_open(prefix: &str, fill_ch: char, tag: &str) -> String {                                                // | || [B.3] FN_BO     ||
    let suffix = format!(" tag::{tag}[] -->");                                                                       // | || [B.3] BO_SF     ||
    let fill_len = 100usize.saturating_sub(prefix.len() + suffix.len());                                             // | || [B.3] BO_FL     ||
    let fill: String = std::iter::repeat_n(fill_ch, fill_len).collect();                                             // | || [B.3] BO_CH     ||
    format!("{prefix}{fill}{suffix}")                                                                              // ==| || [B.3] BO_RET    ||
}                                                                                                                    // | || [B.3] FN_BOE    ||
/**
 * Formats a 100-column tagged open-border Markdown closing beam (`<!-- ... end::[] -->`).
 *
 * # Arguments
 * - `fill_ch`: Beam fill character (`'='` or `'-'`).
 * - `tag`: Matching tag identifier embedded in `end::<tag>[]`.
 *
 * # Returns
 * Owned `String` padded cleanly to 100 ASCII columns.
 *
 * # Panics & Invariants
 * Uses `saturating_sub`; never panics on any tag length.
 *
 * # Diagnostic & DAR Codes
 * - Supports `[E-LANG-0801]` tagged open-border seam verification in self-audit & tests.
 */                                                                                                                  // | || [B.3] DOC_BC    ||
fn md_border_close(fill_ch: char, tag: &str) -> String {                                                             // | || [B.3] FN_BC     ||
    let prefix = "<!-- ";                                                                                            // | || [B.3] BC_PF     ||
    let suffix = format!(" end::{tag}[] -->");                                                                       // | || [B.3] BC_SF     ||
    let fill_len = 100usize.saturating_sub(prefix.len() + suffix.len());                                             // | || [B.3] BC_FL     ||
    let fill: String = std::iter::repeat_n(fill_ch, fill_len).collect();                                             // | || [B.3] BC_CH     ||
    format!("{prefix}{fill}{suffix}")                                                                              // ==| || [B.3] BC_RET    ||
}                                                                                                                    // | || [B.3] FN_BCE    ||
/**
 * Builds a minimal, fully compliant 100-col tagged open-border 5-Block Markdown fixture string.
 *
 * # Arguments
 * None (pure deterministic golden probe constructor).
 *
 * # Returns
 * Owned `String` passing `audit_md_content` with `T4Verdict::Proceed` and zero errors.
 *
 * # Panics & Invariants
 * Pure in-memory fixture builder with zero disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Used by `md_scan_self_audit`, `md_self_audit`, and Block 4 Section `1..2` unit tests.
 */                                                                                                                  // | || [B.3] DOC_SMP   ||
#[must_use]                                                                                                          // | || [B.3] MU_SMP    ||
pub fn sample_clean_tagged_md() -> String {                                                                          // | || [B.3] FN_SMP    ||
    let mut lines = vec![                                                                                            // | || [B.3] SM_0      ||
        md_border_open("<!-- ===[ BLOCK 1: METADATA ]", '=', "b1"),                                                  // | || [B.3] SM_1      ||
        md_border_open("<!-- ---[ M.0: INDEX ]", '-', "m0"),                                                         // | || [B.3] SM_2      ||
        "<!-- M.1..M.9 -->".to_string(),                                                                             // | || [B.3] SM_3      ||
        md_border_close('-', "m0"),                                                                                  // | || [B.3] SM_4      ||
        md_border_open("<!-- ---[ M.1..M.3: IDENTITY ]", '-', "m1"),                                                 // | || [B.3] SM_5      ||
        concat!(                                                                                                     // | || [B.3] SM_6A     ||
            "<!--\n@doc-project: OmniCode\n@doc-file: sample.md\n@doc-id: demo.md\n",                                // | || [B.3] SM_6B     ||
            "@doc-group: track7.demo\n@doc-layer: demo\n@doc-archetype: demo\n",                                     // | || [B.3] SM_6C     ||
            "@doc-version: 0.1.3-dev\n@doc-coordinate: 16%\n@doc-interface-rev: Rev 5\n",                            // | || [B.3] SM_6D     ||
            "@doc-created: 2026-11-29\n@doc-updated: 2026-11-29\n",                                                  // | || [B.3] SM_6E     ||
            "@doc-repository: https://github.com/Novaking34/OmniCode_Framework\n-->",                                // | || [B.3] SM_6F     ||
        ).to_string(),                                                                                               // | || [B.3] SM_6G     ||
        md_border_close('-', "m1"),                                                                                  // | || [B.3] SM_7      ||
        md_border_open("<!-- ---[ M.4..M.6: PLACEMENT ]", '-', "m4"),                                                // | || [B.3] SM_8      ||
        concat!(                                                                                                     // | || [B.3] SM_9A     ||
            "<!--\n@doc-role: Demo\n@doc-maturity: Active\n@doc-seams: in: a | out: b\n",                            // | || [B.3] SM_9B     ||
            "@doc-invariants: <=100 cols; 7-bit ASCII; LF\n-->",                                                     // | || [B.3] SM_9C     ||
        ).to_string(),                                                                                               // | || [B.3] SM_9D     ||
        md_border_close('-', "m4"),                                                                                  // | || [B.3] SM_10     ||
        md_border_open("<!-- ---[ M.7: SCRIPTURE ]", '-', "m7"),                                                     // | || [B.3] SM_11     ||
        concat!(                                                                                                     // | || [B.3] SM_12A    ||
            "<!--\n@scripture-kjv: Proverbs 25:11\n@scripture-web: Habakkuk 2:2\n",                                  // | || [B.3] SM_12B    ||
            "@scripture-principle: Fit words framed cleanly.\n",                                                     // | || [B.3] SM_12C    ||
            "@scripture-seal: PENDING_SAMPLE_MD_SEAL\n-->",                                                          // | || [B.3] SM_12D    ||
        ).to_string(),                                                                                               // | || [B.3] SM_12E    ||
        md_border_close('-', "m7"),                                                                                  // | || [B.3] SM_13     ||
        md_border_open("<!-- ---[ M.8: PURPOSE ]", '-', "m8"),                                                       // | || [B.3] SM_14     ||
        concat!(                                                                                                     // | || [B.3] SM_15A    ||
            "<!--\n@purpose-layman: Plain English demo.\n",                                                          // | || [B.3] SM_15B    ||
            "@purpose-expert: Exact 5-Block sample for Systems Architects.\n-->",                                    // | || [B.3] SM_15C    ||
        ).to_string(),                                                                                               // | || [B.3] SM_15D    ||
        md_border_close('-', "m8"),                                                                                  // | || [B.3] SM_16     ||
        md_border_open("<!-- ---[ M.9: CONTRACT ]", '-', "m9"),                                                      // | || [B.3] SM_17     ||
        "<!-- @meta-contract: archetype=md_metadata|ceiling_cols=100|no_leak=true -->".to_string(),                  // | || [B.3] SM_18     ||
        md_border_close('-', "m9"),                                                                                  // | || [B.3] SM_19     ||
        md_border_close('=', "b1"),                                                                                  // | || [B.3] SM_20     ||
        md_border_open("<!-- ===[ BLOCK 2: OPENING ]", '=', "b2"),                                                   // | || [B.3] SM_21     ||
        md_border_open("<!-- ---[ O.1: PREAMBLE ]", '-', "o1"),                                                      // | || [B.3] SM_22     ||
        "# Sample\n\nPlain prose for Everyday Builders and Systems Architects.".to_string(),                         // | || [B.3] SM_23     ||
        md_border_close('-', "o1"),                                                                                  // | || [B.3] SM_24     ||
        md_border_open("<!-- ---[ O.2: OVERVIEW ]", '-', "o2"),                                                      // | || [B.3] SM_25     ||
        "Lead overview.".to_string(), md_border_close('-', "o2"),                                                    // | || [B.3] SM_26     ||
        md_border_open("<!-- ---[ O.3: BOUNDARY ]", '-', "o3"),                                                      // | || [B.3] SM_27     ||
        "Boundary note.".to_string(), md_border_close('-', "o3"),                                                    // | || [B.3] SM_28     ||
        md_border_open("<!-- ---[ O.4: SCOPE ]", '-', "o4"),                                                         // | || [B.3] SM_29     ||
        "Scope note.".to_string(), md_border_close('-', "o4"),                                                       // | || [B.3] SM_30     ||
        md_border_open("<!-- ---[ O.5: TERMS ]", '-', "o5"),                                                         // | || [B.3] SM_31     ||
        "Vocabulary note.".to_string(), md_border_close('-', "o5"),                                                  // | || [B.3] SM_32     ||
        md_border_open("<!-- ---[ O.6: BOUNDS ]", '-', "o6"),                                                        // | || [B.3] SM_33     ||
        "Bounds note.".to_string(), md_border_close('-', "o6"),                                                      // | || [B.3] SM_34     ||
        md_border_open("<!-- ---[ O.7: POSTURE ]", '-', "o7"),                                                       // | || [B.3] SM_35     ||
        "<!-- :intake-posture: archetype=axioms|ceiling_cols=100|no_leak=true -->".to_string(),                      // | || [B.3] SM_36     ||
        md_border_close('-', "o7"), md_border_close('=', "b2"),                                                      // | || [B.3] SM_37     ||
        md_border_open("<!-- ===[ BLOCK 3: BODY ]", '=', "b3"),                                                      // | || [B.3] SM_38     ||
        md_border_open("<!-- ---[ B.0: MAP ]", '-', "b0"),                                                           // | || [B.3] SM_39     ||
        "<!-- B.0 -> [B.1] | - [B.1] [Square] Core : Main section -->".to_string(),                                  // | || [B.3] SM_40     ||
        md_border_close('-', "b0"),                                                                                  // | || [B.3] SM_41     ||
        md_border_open("<!-- ---[ T.1: CORE CLAIM ]", '-', "c1"),                                                    // | || [B.3] SM_42     ||
        "## 1. Body\n\nPlain prose for everyday builders; systems architects verify `<!--`."                         // | || [B.3] SM_43A    ||
            .to_string(),                                                                                            // | || [B.3] SM_43     ||
        "<!-- :body-contract: archetype=documentation.theorem|no_leak=true -->".to_string(),                         // | || [B.3] SM_44     ||
        md_border_close('-', "c1"), md_border_close('=', "b3"),                                                      // | || [B.3] SM_45     ||
        md_border_open("<!-- ===[ BLOCK 4: AUDIT ]", '=', "b4"),                                                     // | || [B.3] SM_46     ||
        "## 2. Audit\n\nWHY: Plain checks for everyday readers and systems engineers.".to_string(),                  // | || [B.3] SM_47     ||
        "<!-- :audit-contract: archetype=proofs|ceiling_cols=100 -->".to_string(),                                   // | || [B.3] SM_48     ||
        md_border_close('=', "b4"),                                                                                  // | || [B.3] SM_49     ||
        md_border_open("<!-- ===[ BLOCK 5: CLOSING ]", '=', "b5"),                                                   // | || [B.3] SM_50     ||
        md_border_open("<!-- ---[ C.4: SEAL ]", '-', "c4"),                                                          // | || [B.3] SM_51     ||
        "## 3. Closing\n\nWHY: Plain outcome for everyday builders and systems consumers."                           // | || [B.3] SM_52A    ||
            .to_string(),                                                                                            // | || [B.3] SM_52     ||
        "<!-- :closing-contract: archetype=statement|third_key=pending -->".to_string(),                             // | || [B.3] SM_53     ||
        md_border_close('-', "c4"), md_border_close('=', "b5"),                                                      // | || [B.3] SM_54     ||
    ];                                                                                                               // | || [B.3] SM_E      ||
    lines.push(String::new());                                                                                       // | || [B.3] SM_NL     ||
    lines.join("\n")                                                                                               // ==| || [B.3] SM_RET    ||
}                                                                                                                    // | || [B.3] FN_SMPE   ||
/**
 * Evaluates [`MdLeafStatus`] for `md::scan` from ABI revision and scanner self-check state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `MD_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * - [`MdLeafStatus::Halt`] (`-2`) if `MD_TYPES_SEALED != 1` or `rev != 5`.
 * - [`MdLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`MdLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_md_scan_status(rev: u32, ready: bool) -> MdLeafStatus {                                            // | || [B.3] FN_EV     ||
    if MD_TYPES_SEALED != 1 || rev != MD_SCAN_INTERFACE_REV { MdLeafStatus::Halt }                                   // | || [B.3] EV_H      ||
    else if !ready { MdLeafStatus::Rollback }                                                                        // | || [B.3] EV_R      ||
    else { MdLeafStatus::Proceed }                                                                                 // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Walks Markdown files safely so inline code never triggers fake comment or link errors. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_md_document`, `extract_visible_md_line`, link target extractors,  : || [B.4] INTERMED  ||
// ||   :   and `sample_clean_tagged_md` cleanly for `md::verify`.                                                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x02`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `MD_TYPES_SEALED == 1` with zero side effects (`no_leak=true`).                                             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Markdown Scan 4x4 Bench            | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `MD_TYPES_SEALED == 1` & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `md_scan_self_audit()` verifying tagged sample, fences & link parsers.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `md_scan_triad_gate(rev)` + `DAR_MAP` escalation ledger (`0801..0804`).      | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving FSM, links & `0x02` baton commit.        | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `md_scan_proof_sheet()` (1x eval -> `0x02` baton).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `MD_TYPES_SEALED == 1`, Rev 5, baton `0x02`, module ID & 12B/16B POD sizes.                   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if `md::types` seal or scanner ABI drifts.                            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five zero-cost `const _: () = assert!(...)` assertions verified at compile time.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seal, Baton & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Markdown Scan Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(MD_TYPES_SEALED == 1);                                                                       // ==| || [A.1] TY_PIN    ||
const _: () = assert!(MD_SCAN_INTERFACE_REV == 5 && MD_SCAN_BATON_BIT == 0x02);                                    // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MD_SCAN_MODULE_ID.is_empty());                                                              // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<MdScanFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MdScanProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean `sample_clean_tagged_md` scan and unclosed fence / link extraction in memory.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies pure read-only Markdown scanning stays accurate before `md::verify` runs.                 | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `md_scan_self_audit()` returning static `E-LANG-0804` messages on drift.            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `md_scan_self_audit` Probe ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `md_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `md::scan` pure scanners and link parsers.
 *
 * # Arguments
 * None (validates `scan_md_document`, `parse_ref_link_target`, and `extract_paren_target`).
 *
 * # Returns
 * `Ok(())` when `sample_clean_tagged_md` scans clean and fault/link probes pass.
 *
 * # Errors
 * Returns a static `[E-LANG-0804]` reason if any scanner invariant fails.
 *
 * # Panics & Invariants
 * Never panics and never writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`: Emitted on scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn md_scan_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok = scan_md_document(&sample_clean_tagged_md(), MdPosture::TaggedOpen100, &rules);                          // | || [A.2] SA_OK     ||
    if !ok.width_over_lines.is_empty() || !ok.seam_errors.is_empty()                                                 // | || [A.2] SA_C1A    ||
        || ok.unclosed_fence.is_some() || ok.unclosed_comment_line.is_some()                                         // | || [A.2] SA_C1B    ||
    {                                                                                                                // | || [A.2] SA_C1C    ||
        return Err("[E-LANG-0804] md::scan self-audit failed: clean tagged sample failed");                          // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if parse_ref_link_target("[id]: docs/a.md") != Some("docs/a.md")                                                 // | || [A.2] SA_C2A    ||
        || extract_paren_target("(a(b).md)", 1) != Some(("a(b).md", 9))                                              // | || [A.2] SA_C2B    ||
    {                                                                                                                // | || [A.2] SA_C2C    ||
        return Err("[E-LANG-0804] md::scan self-audit failed: link target parser drifted");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `md_scan_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_MD_*`.                             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `md_scan_self_audit()` then `eval_md_scan_status(rev, true)`.                                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `md_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `md_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `md::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`MdLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`MdLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn md_scan_triad_gate(rev: u32) -> MdLeafStatus {                                                                // | || [A.3] FN_TG     ||
    if md_scan_self_audit().is_err() { return MdLeafStatus::Halt; }                                                  // | || [A.3] TG_SA     ||
    eval_md_scan_status(rev, true)                                                                                 // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies comment shielding, legacy order errors, backtick stripping & `0x02` baton commit.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `md::scan` handles CommonMark edge cases under `cargo test --lib`.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `md::scan` Unit Suite ([STD]) ]------------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying inline backticks shield `<!--` comments.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `<!--` inside inline code does not open a dangling HTML comment.
     *
     * # Panics & Invariants
     * Panics via `assert!` if inline backtick shielding regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` comment shielding without false `[E-LANG-0802]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_md_scan_sec1_always_pass_backtick_shields_comment() {                                                    // | || [A.4] T1_FN     ||
        let mut open = None;                                                                                         // | || [A.4] T1_OP     ||
        let vis = extract_visible_md_line("Inline `<!-- safe` <!-- hidden --> ok", 1, &mut open);                    // | || [A.4] T1_V      ||
        assert!(open.is_none());                                                                                     // | || [A.4] T1_A1     ||
        assert!(vis.contains("`<!-- safe`") && !vis.contains("hidden") && vis.contains("ok"));                       // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test capturing unclosed fence, comment & out-of-order.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when unclosed `~~~`, unclosed `<!--`, and out-of-order banners are captured cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if any defect escapes observation.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-0801]` and `[E-LANG-0802]` scanner capture paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_md_scan_sec2_never_fail_captures_fence_comment_and_order() {                                             // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let ooo = "<!-- BLOCK 2: -->\n<!-- BLOCK 1: -->\n";                                                          // | || [A.4] T2_S1     ||
        let o1 = scan_md_document(ooo, MdPosture::LegacyMd, &rules);                                                 // | || [A.4] T2_O1     ||
        assert!(!o1.legacy_banner_errors.is_empty());                                                                // | || [A.4] T2_A1     ||
        let o2 = scan_md_document("~~~sh\necho hi\n", MdPosture::LegacyMd, &rules);                                  // | || [A.4] T2_O2     ||
        assert_eq!(o2.unclosed_fence, Some((b'~', 1)));                                                              // | || [A.4] T2_A2     ||
        let o3 = scan_md_document("<!-- dangling\n", MdPosture::LegacyMd, &rules);                                   // | || [A.4] T2_O3     ||
        assert_eq!(o3.unclosed_comment_line, Some(1));                                                               // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking backtick stripping, footnotes & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when footnotes are ignored, backticks excised cleanly, and triad gate clears at Rev 5.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on parser or triad drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms `[E-LANG-0803]` precision and `[E-LANG-0804]` fail-closed gate.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_md_scan_sec3_invariants_footnotes_backticks_and_triad() {                                                // | || [A.4] T3_FN     ||
        assert_eq!(parse_ref_link_target("[^note]: footnote text"), None);                                           // | || [A.4] T3_A1     ||
        assert_eq!(strip_inline_backticks("a `[x](y)` b"), "a  b");                                                  // | || [A.4] T3_A2     ||
        assert_eq!(md_scan_triad_gate(5), MdLeafStatus::Proceed);                                                    // | || [A.4] T3_A3     ||
        assert_eq!(md_scan_triad_gate(0), MdLeafStatus::Halt);                                                       // | || [A.4] T3_A4     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `md_scan_proof_sheet` packs `0x02` and `commit_md_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_md_scan_sec4_emergence_proof_sheet_and_commit() {                                                        // | || [A.4] T4_FN     ||
        let ps = md_scan_proof_sheet();                                                                              // | || [A.4] T4_PS     ||
        let card = md_scan_flight_card();                                                                            // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_md_scan_ready());                                                                                 // | || [A.4] T4_RD     ||
        assert_eq!(commit_md_scan_baton(&card), Ok(MD_SCAN_BATON_BIT));                                              // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MdScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `md/mod.rs` verify `md::scan` in O(1) without cascading re-evaluations.                        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `md_scan_flight_card` and `is_md_scan_ready`.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `md_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `md::scan` criteria once (`1x`) and synthesizes a 16-byte [`MdScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `MD_TYPES_SEALED` and [`md_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MdScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 804` (`[E-LANG-0804 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn md_scan_proof_sheet() -> MdScanProofSheet {                                                                   // | || [A.5] FN_PS     ||
    let s1: i8 = if MD_TYPES_SEALED == 1 && MD_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                            // | || [A.5] PS_S1     ||
    let s2: i8 = if md_scan_self_audit().is_ok() { 1 } else { -2 };                                                  // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_md_scan_status(MD_SCAN_INTERFACE_REV, true) as i8                                                       // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MD_SCAN_SEALED == 1 { s3 } else { -2 };                                    // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 804 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (MD_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                                // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    MdScanProofSheet {                                                                                               // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms Markdown fence, comment, and link scanning stays accurate before checks run.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown scan leaf (`0x02`) `rust_audit.lib` bench releasing    : || [A.6] ENGINE    ||
// ||   :   `0x02` strictly when downward `MD_TYPES_SEALED == 1` and scanner checks hold (`no_leak=true`).              : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `md_scan_flight_card` & `is_md_scan_ready`.                                | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_md_scan_rail` & `project_md_scan_tryte5`.                         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MD_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).                 | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_md_scan` & `commit_md_scan_baton`.                             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MdScanFlightCard` via 1x `md_scan_proof_sheet` & exposes leaf readiness.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `md_scan_flight_card` & `is_md_scan_ready` ([MIN/REQ]) ]------------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MdScanFlightCard`] by evaluating [`md_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `md_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MdScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 804` (`[E-LANG-0804 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn md_scan_flight_card() -> MdScanFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = md_scan_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    MdScanFlightCard {                                                                                               // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MD_SCAN_BATON_BIT } else { 0 },                                        // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `md::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `md_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0804 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_md_scan_ready() -> bool { md_scan_proof_sheet().earned_baton != 0 }                                      // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MdScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.                | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Markdown scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_md_scan_rail` & `project_md_scan_tryte5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MdScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0801 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_md_scan_rail(card: &MdScanFlightCard) -> &'static str {                                         // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MdScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdScanFlightCard`].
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
pub const fn project_md_scan_tryte5(card: &MdScanFlightCard) -> u8 {                                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MD_SCAN_SEALED = 1` consumed by `md::verify` & hub.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `md/` without recursive runtime audits.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `md::verify` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MD_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `md::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify the pure Markdown scanner and 12B/16B PODs;
 * read by `md::verify` and `md/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-0804 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MD_SCAN_SEALED: u32 = 1;                                                                                 // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MD_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_md_scan` pure predicate gating `commit_md_scan_baton`.                                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_md_scan` & `commit_md_scan_baton` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_md_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0804 | Tryte5 243/0xF3 Halt]` in [`commit_md_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_md_scan(card: &MdScanFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    MD_SCAN_SEALED == 1 && card.baton_mask == MD_SCAN_BATON_BIT && card.dar_code == 0                                // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_md_scan`] before releasing `MD_SCAN_BATON_BIT` (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MD_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0804")` whenever [`can_commit_md_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0804 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MD_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_md_scan_baton(card: &MdScanFlightCard) -> Result<u32, &'static str> {                            // | || [C.4] FN_CMT    ||
    if can_commit_md_scan(card) { Ok(MD_SCAN_BATON_BIT) } else { Err("E-LANG-0804") }                              // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes pure Markdown line scanning cleanly before emitting proofreading verdicts.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_md_content`, HTML/fence/heading/link scanners & `0x02` seal.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown scan (`0x02`) leaf closing with 12B/16B PODs & seal.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Markdown fences, seams, headings & link scans clear `0x02` baton cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory Markdown scan posture resting calmly at `0:AWAIT`.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner drift isolated before `md::verify` builds `CheckReport`.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-0804`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Philippians 1:16 (open:WEB) [C120.226[++0-0]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "The former insincerely preach Christ from selfish ambition, thinking that they add affliction to my        : || [C.5] 3RD_TXT   ||
// ||   :    chains;"                                                                                                   : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
