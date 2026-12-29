// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Markdown Auditor Verify Leaf    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/md/verify.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.md.verify                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.md                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0080`) - Markdown Policy Verifier, Link Probe & DAR Emitter (`0x04`)         | || [M.2] LAYER     ||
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
// || | @role          Enforce Dual-Tier Markdown Borders, Balanced Fences, Disk Links & Emit Coded `DIAG_LANG_MD_*`    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Markdown Verify Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) in-memory + disk-link Markdown verification + `md_self_audit()` gate                        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=Tagged 100-Col + Legacy | MAX=All Storefronts/Skills  | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: md/mod.rs | below: md/types.rs + md/scan.rs + Rungs 1..6 (`0x007F`)                      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Dispatches unified 5-Block framework checks (`MetadataFileKind::Md`) cleanly.                 | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_MD_0801..0804` DAR tickets while preserving legacy 80-col BIOS `.md`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:5                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "I would that ye all spake with tongues but rather that ye prophesied: for greater is he that prophesieth   : || [Z:-1] KJV_TXT  ||
// ||   :    than he that speaketh with tongues, except he interpret, that the church may receive edifying."            : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Mark 16:17                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "These signs will accompany those who believe: in my name they will cast out demons; they will speak with   : || [Z:-1] WEB_TXT  ||
// ||   :    new languages;"                                                                                            : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C118.9[--0--]] (1 Corinthians 14:5) | [C102.104[0-+0+]] (Mark 16:17) dual-witness coordinates : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified Markdown builds up every reader with live links, closed fences, and clean borders     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:50d4957105fb70db55037894:d79dbdf47a61f89d3262bebc16290e8cf225d6a609237517      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies Markdown storefronts, `AGENTS.md`, and `SKILL.md` files for balanced code   : || [M.8] HUMAN     ||
// ||   :     boxes, working local links, clean HTML comments, and tidy 100-column borders.                             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_md_content_with_rules`, `audit_md_file_with_rules`, and      : || [M.8] INTERMED  ||
// ||   :     `md_self_audit()` backed by `DIAG_LANG_MD_0801..0804` DAR tickets and `MetadataFileKind::Md`.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Markdown verify leaf (`0x04`) completing the 3-leaf capsule   : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Markdown verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Markdown Verifier & PODs          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `md::verify`.              | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `md::{types,scan}`, Rung 6 framework & `core` hygiene.                     | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `MD_VERIFY_INTERFACE_REV`, `MD_VERIFY_BATON_BIT` (`0x04`) & ID.            | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `MdVerifyFlightCard` & 16B `MdVerifyProofSheet`.                       | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining dual-posture coded DAR Markdown auditing.  | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::md::verify`.                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming public entrypoints, DAR codes (`0801..0804`), and Rung 6 dispatch.  | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `md::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Markdown dual-posture policy verifier, inline/reference local link resolver, and Rung-6 5-Block
 * dispatcher (`traditional::md::verify`, leaf baton `0x04`).
 *
 * # Purpose
 * Translates `MdScanOutcome` into structured coded DAR tickets, verifies local
 * Markdown links on disk via [`verify_md_links_on_line`], and dispatches Rung-6
 * `MetadataFileKind::Md` 5-Block checks across both `tagged-open100` and `legacy-md` documents.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0801 | Tryte5 244/0xF4 Rollback]`: UTF-8/LF, 5-Block banner, or open-border seam.
 * - `[E-LANG-0802 | Tryte5 244/0xF4 Rollback]`: Width > 100, unclosed fence, or unclosed comment.
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Exposed scaffold heading or broken local MD link.
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `md::{types,scan}`, Rung-6 5-Block auditors & `core` hygiene/border predicates.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan -> verify`) with zero upward coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `md::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{                                                                                                   // | || [O.2] USE_SC0   ||
    MD_SCAN_SEALED, extract_paren_target, parse_ref_link_target, sample_clean_tagged_md,                             // | || [O.2] USE_SC1   ||
    scan_md_document, strip_inline_backticks,                                                                        // | || [O.2] USE_SC2   ||
};                                                                                                                   // | || [O.2] USE_SCE   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_LANG_MD_BORDER_OR_FENCE, DIAG_LANG_MD_FRONTMATTER_OR_SEAM, DIAG_LANG_MD_LINK_OR_LEAK,                       // | || [O.2] USE_TY1   ||
    DIAG_LANG_MD_SELF_AUDIT_HALT, MD_TYPES_SEALED, MdLeafStatus, MdPosture,                                          // | || [O.2] USE_TY2   ||
    is_placeholder_target,                                                                                           // | || [O.2] USE_TY3   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::framework::audit::audit_audit_scoped;                                                           // | || [O.2] USE_AU    ||
use crate::auditors::framework::body::audit_body_scoped;                                                             // | || [O.2] USE_BD    ||
use crate::auditors::framework::closing::audit_closing_scoped;                                                       // | || [O.2] USE_CL    ||
use crate::auditors::framework::metadata::{MetadataFileKind, audit_metadata_scoped};                                 // | || [O.2] USE_MT    ||
use crate::auditors::framework::opening::audit_opening_scoped;                                                       // | || [O.2] USE_OP    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                              // | || [O.2] USE_CR1   ||
    is_tagged_open_border_md_open, url_decode_ascii,                                                                 // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `MD_VERIFY_MODULE_ID`.                                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`TYPES_SEALED & SCAN_SEALED`) and static ABI calipers in Block 4.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::md::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_md_verify_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MD_VERIFY_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::md::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` rolled by `md/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MD_VERIFY_BATON_BIT: u32 = 0x04;                                                                         // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identity constant for `md::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `md/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MD_VERIFY_MODULE_ID: &str =                                                                                // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.md.verify";                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MdVerifyFlightCard` (12B) and `MdVerifyProofSheet` (16B) stack PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `md/mod.rs` capsule hub.                                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `MdVerifyFlightCard` & 16B `MdVerifyProofSheet` ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `md::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `804` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MdVerifyFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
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
     * Leaf ordinal inside the Markdown capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `md::verify` Block 4.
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
pub struct MdVerifyProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Keeps Markdown READMEs, `AGENTS.md`, and guides free of dead links & unclosed fences.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Translates `MdScanOutcome` into coded `DIAG_LANG_MD_*` tickets, resolves         : || [O.5] INTERMED  ||
// ||   :   relative inline/ref links on disk, and dispatches Rung 6 5-Block checks for `MetadataFileKind::Md`.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown verify leaf (`0x04`) downward-interlocked on           : || [O.5] ENGINE    ||
// ||   :   `MD_TYPES_SEALED == 1 && MD_SCAN_SEALED == 1` with zero upward coupling (`no_leak=true`).                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Markdown Policy & Link Verifier           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Link Verifier | [B.2] Scoped Auditor | [B.3] Wrappers/Gate | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Local Link Gate    : `verify_md_links_on_line` & `check_local_target` resolver.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Scoped Auditor     : `audit_md_content_scoped` emitting `DIAG_LANG_MD_*`.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Wrappers & Gate    : `audit_md_content*` & `eval_md_verify_status`.                | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Markdown verifier boundary + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Inline & Reference Local Markdown Link Resolver | Z=0 LINKS ]---------------------------------+ || [B.1] LINKS     ||
// || | DOC: WHAT - Extracts inline `[label](target)` and reference `[id]: target` local links and verifies files.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact `(path, line, line_no, report)` signature while attaching `DIAG_LANG_MD_LINK`.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Strips inline backticks, skips URLs/anchors/placeholders, URL-decodes paths, and checks disk.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Public `verify_md_links_on_line` & Target Checker ([MIN/REQ]) ]------------------------------------ | || [B.1.1] LNK_FNS ||
// || | - - [ Group B.1.1.a: `check_local_target` & `verify_md_links_on_line` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Resolves a single extracted Markdown link destination relative to `parent` and reports misses.
 *
 * # Arguments
 * - `path`: Audited Markdown file path for error attribution.
 * - `parent`: Base directory used to resolve relative workspace targets.
 * - `line_no`: 1-based line number of the link.
 * - `raw_dest`: Raw extracted destination slice (possibly angle-bracketed or titled).
 * - `report`: Mutable [`CheckReport`] collecting coded broken-link diagnostics.
 *
 * # Returns
 * `()` after checking existence for local relative file targets.
 *
 * # Panics & Invariants
 * Skips external schemes, `#anchors`, and documentation placeholders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_MD_LINK_OR_LEAK`): Missing local file.
 */                                                                                                                  // | || [B.1] DOC_CLT   ||
fn check_local_target(                                                                                               // | || [B.1] FN_CLT    ||
    path: &Path, parent: &Path, line_no: usize, raw_dest: &str, report: &mut CheckReport,                            // | || [B.1] CLT_A1    ||
) {                                                                                                                  // | || [B.1] CLT_SIG   ||
    let mut dest = raw_dest.trim();                                                                                  // | || [B.1] CLT_D0    ||
    if dest.is_empty() { return; }                                                                                   // | || [B.1] CLT_EMP   ||
    if dest.starts_with('<') {                                                                                       // | || [B.1] CLT_AN0   ||
        let Some(end_angle) = dest.find('>') else { return; };                                                       // | || [B.1] CLT_AN1   ||
        let inner = dest[1..end_angle].trim();                                                                       // | || [B.1] CLT_AN2   ||
        if is_placeholder_target(inner) { return; }                                                                  // | || [B.1] CLT_AN3   ||
        dest = inner;                                                                                                // | || [B.1] CLT_AN4   ||
    } else {                                                                                                         // | || [B.1] CLT_EL0   ||
        dest = dest.split_whitespace().next().unwrap_or("");                                                         // | || [B.1] CLT_EL1   ||
        if dest.starts_with('<') && dest.ends_with('>') { return; }                                                  // | || [B.1] CLT_EL2   ||
    }                                                                                                                // | || [B.1] CLT_ANE   ||
    if dest.is_empty()                                                                                               // | || [B.1] CLT_SK0   ||
        || dest.starts_with('#')                                                                                     // | || [B.1] CLT_SK1   ||
        || dest.starts_with("http://")                                                                               // | || [B.1] CLT_SK2   ||
        || dest.starts_with("https://")                                                                              // | || [B.1] CLT_SK3   ||
        || dest.starts_with("mailto:")                                                                               // | || [B.1] CLT_SK4   ||
        || dest.starts_with("file://")                                                                               // | || [B.1] CLT_SK5   ||
        || is_placeholder_target(dest)                                                                               // | || [B.1] CLT_SK6   ||
    { return; }                                                                                                      // | || [B.1] CLT_SKE   ||
    let no_frag = dest.split('#').next().unwrap_or(dest);                                                            // | || [B.1] CLT_NF    ||
    let no_query = no_frag.split('?').next().unwrap_or(no_frag);                                                     // | || [B.1] CLT_NQ    ||
    if no_query.is_empty() { return; }                                                                               // | || [B.1] CLT_NE    ||
    let decoded = url_decode_ascii(no_query);                                                                        // | || [B.1] CLT_DC    ||
    let candidate = parent.join(&decoded);                                                                           // | || [B.1] CLT_CD    ||
    if !candidate.exists() {                                                                                         // | || [B.1] CLT_EX    ||
        report.push_coded_error(                                                                                     // | || [B.1] CLT_E0    ||
            path, Some(line_no), DIAG_LANG_MD_LINK_OR_LEAK,                                                          // | || [B.1] CLT_E1    ||
            format!("Broken local Markdown link target: '{dest}'"),                                                  // | || [B.1] CLT_E2    ||
        );                                                                                                           // | || [B.1] CLT_E3    ||
    }                                                                                                                // | || [B.1] CLT_EXE   ||
}                                                                                                                    // | || [B.1] FN_CLTE   ||
/**
 * Extracts inline `[label](target)` and reference `[id]: target` local links outside inline code
 * spans and verifies referenced workspace files exist.
 *
 * # Arguments
 * - `path`: Audited Markdown file path.
 * - `line`: Visible (comment-stripped) Markdown source line.
 * - `line_no`: 1-based line number for error reporting.
 * - `report`: Mutable [`CheckReport`] collecting coded broken-link errors.
 *
 * # Returns
 * `()` after checking every extracted local link target on `line`.
 *
 * # Panics & Invariants
 * Handles escaped brackets and nested badge syntax cleanly; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_MD_LINK_OR_LEAK`): Missing file.
 */                                                                                                                  // | || [B.1] DOC_VL    ||
pub fn verify_md_links_on_line(                                                                                      // | || [B.1] FN_VL     ||
    path: &Path, line: &str, line_no: usize, report: &mut CheckReport,                                               // | || [B.1] VL_A1     ||
) {                                                                                                                  // | || [B.1] VL_SIG    ||
    let parent = path.parent().unwrap_or_else(|| Path::new("."));                                                    // | || [B.1] VL_PAR    ||
    let scan = strip_inline_backticks(line);                                                                         // | || [B.1] VL_SC     ||
    if let Some(ref_target) = parse_ref_link_target(&scan) {                                                         // | || [B.1] VL_RF0    ||
        check_local_target(path, parent, line_no, ref_target, report);                                               // | || [B.1] VL_RF1    ||
    }                                                                                                                // | || [B.1] VL_RFE    ||
    let bytes = scan.as_bytes();                                                                                     // | || [B.1] VL_B      ||
    let mut bracket_stack = 0usize;                                                                                  // | || [B.1] VL_BS     ||
    let mut i = 0usize;                                                                                              // | || [B.1] VL_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] VL_WH     ||
        if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 2; continue; }                                            // | || [B.1] VL_ESC    ||
        if bytes[i] == b'[' { bracket_stack += 1; i += 1; continue; }                                                // | || [B.1] VL_OP     ||
        if bytes[i] == b']' && bracket_stack > 0 {                                                                   // | || [B.1] VL_CL0    ||
            bracket_stack -= 1;                                                                                      // | || [B.1] VL_CL1    ||
            if bytes.get(i + 1) == Some(&b'(')                                                                       // | || [B.1] VL_CL2    ||
                && let Some((raw_inner, next_i)) = extract_paren_target(&scan, i + 2)                                // | || [B.1] VL_CL3    ||
            {                                                                                                        // | || [B.1] VL_CL4    ||
                check_local_target(path, parent, line_no, raw_inner, report);                                        // | || [B.1] VL_CL5    ||
                i = next_i;                                                                                          // | || [B.1] VL_CL6    ||
                continue;                                                                                            // | || [B.1] VL_CL7    ||
            }                                                                                                        // | || [B.1] VL_CL8    ||
        }                                                                                                            // | || [B.1] VL_CLE    ||
        i += 1;                                                                                                      // | || [B.1] VL_INC    ||
    }                                                                                                                // | || [B.1] VL_EWH    ||
}                                                                                                                    // | || [B.1] FN_VLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Dual-Posture Scoped Markdown Auditor | Z=0 VERIFIER ]-------------------------------+ || [B.2] VERIFIER  ||
// || | DOC: WHAT - Classifies posture, runs hygiene + `scan_md_document`, emits `DIAG_LANG_MD_*` & Rung-6 5-Block.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves dual `tagged-open100` vs `legacy-md` behavior verbatim with coded DAR diagnostics.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Emits `0801` (seam/banner), `0802` (width/fence/comment), and `0803` (scaffold/link) tickets.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Scoped Markdown Content Verifier ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] VER_FN  ||
// || | - - [ Group B.2.1.a: `audit_md_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Audits a Markdown document under explicit [`RuleSet`] configuration and [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Target `.md` file path.
 * - `content`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing `md_ceiling_cols`, `md_max_line_cols`, and legacy mode.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto` vs `Whole` vs `BlockUnit`).
 * - `report`: Mutable [`CheckReport`] collecting coded DAR issues and traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable diagnostics.
 *
 * # Panics & Invariants
 * Never panics on invalid UTF-8, unclosed fences/comments, or broken local links.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0801 | Tryte5 244/0xF4 Rollback]`: UTF-8/LF, legacy 5-Block order, or border seam.
 * - `[E-LANG-0802 | Tryte5 244/0xF4 Rollback]`: Line width > 100, unclosed fence, or HTML comment.
 * - `[E-LANG-0803 | Tryte5 244/0xF4 Rollback]`: Exposed scaffold heading or broken local link.
 */                                                                                                                  // | || [B.2] DOC_AMS   ||
pub fn audit_md_content_scoped(                                                                                      // | || [B.2] FN_AMS    ||
    path: &Path, content: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                   // | || [B.2] AMS_A1    ||
) {                                                                                                                  // | || [B.2] AMS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.2] AMS_CNT   ||
    let Ok(preview) = std::str::from_utf8(content) else {                                                            // | || [B.2] AMS_UT0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AMS_UT1   ||
            path, None, DIAG_LANG_MD_FRONTMATTER_OR_SEAM, "Markdown file is not valid UTF-8",                        // | || [B.2] AMS_UT2   ||
        );                                                                                                           // | || [B.2] AMS_UT3   ||
        return;                                                                                                      // | || [B.2] AMS_UT4   ||
    };                                                                                                               // | || [B.2] AMS_UTE   ||
    let ceil = rules.md_ceiling_cols;                                                                                // | || [B.2] AMS_CL    ||
    let is_tagged = preview.lines().any(|l| is_tagged_open_border_md_open(l, ceil));                                 // | || [B.2] AMS_TAG   ||
    let strict_posture = is_tagged || !rules.md_allow_80_col_legacy;                                                 // | || [B.2] AMS_STR   ||
    let posture = if strict_posture { MdPosture::TaggedOpen100 } else { MdPosture::LegacyMd };                       // | || [B.2] AMS_POS   ||
    let scope = detect_audit_scope(path, preview, scope_mode);                                                       // | || [B.2] AMS_SC    ||
    let text = if strict_posture {                                                                                   // | || [B.2] AMS_TX0   ||
        let Some(checked) = audit_common_hygiene_scoped(                                                             // | || [B.2] AMS_TX1A  ||
            path, content, false, rules, scope, report,                                                              // | || [B.2] AMS_TX1   ||
        ) else {                                                                                                     // | || [B.2] AMS_TX1B  ||
            return;                                                                                                  // | || [B.2] AMS_TX2   ||
        };                                                                                                           // | || [B.2] AMS_TX3   ||
        checked                                                                                                      // | || [B.2] AMS_TX4   ||
    } else {                                                                                                         // | || [B.2] AMS_TX5   ||
        if content.contains(&b'\r') {                                                                                // | || [B.2] AMS_CR0   ||
            report.push_coded_error(                                                                                 // | || [B.2] AMS_CR1   ||
                path, None, DIAG_LANG_MD_FRONTMATTER_OR_SEAM,                                                        // | || [B.2] AMS_CR2A  ||
                "CR (\\r) byte found; Unix LF required",                                                             // | || [B.2] AMS_CR2   ||
            );                                                                                                       // | || [B.2] AMS_CR3   ||
            return;                                                                                                  // | || [B.2] AMS_CR4   ||
        }                                                                                                            // | || [B.2] AMS_CRE   ||
        preview.to_string()                                                                                          // | || [B.2] AMS_TX6   ||
    };                                                                                                               // | || [B.2] AMS_TXE   ||
    let scan = scan_md_document(&text, posture, rules);                                                              // | || [B.2] AMS_SCN   ||
    let max_c = rules.md_max_line_cols;                                                                              // | || [B.2] AMS_MC    ||
    for &(ln, len) in &scan.width_over_lines {                                                                       // | || [B.2] AMS_W0    ||
        report.push_coded_error(                                                                                     // | || [B.2] AMS_W1    ||
            path, Some(ln), DIAG_LANG_MD_BORDER_OR_FENCE,                                                            // | || [B.2] AMS_W2    ||
            format!("Line length {len} cols exceeds {max_c} cols Markdown ceiling"),                                 // | || [B.2] AMS_W3    ||
        );                                                                                                           // | || [B.2] AMS_W4    ||
    }                                                                                                                // | || [B.2] AMS_WE    ||
    for (ln, msg) in &scan.seam_errors {                                                                             // | || [B.2] AMS_S0    ||
        report.push_coded_error(path, Some(*ln), DIAG_LANG_MD_FRONTMATTER_OR_SEAM, msg.clone());                     // | || [B.2] AMS_S1    ||
    }                                                                                                                // | || [B.2] AMS_SE    ||
    for (ln_opt, msg) in &scan.legacy_banner_errors {                                                                // | || [B.2] AMS_L0    ||
        report.push_coded_error(path, *ln_opt, DIAG_LANG_MD_FRONTMATTER_OR_SEAM, msg.clone());                       // | || [B.2] AMS_L1    ||
    }                                                                                                                // | || [B.2] AMS_LE    ||
    for (ln, head) in &scan.scaffold_headings {                                                                      // | || [B.2] AMS_H0    ||
        report.push_coded_error(                                                                                     // | || [B.2] AMS_H1    ||
            path, Some(*ln), DIAG_LANG_MD_LINK_OR_LEAK,                                                              // | || [B.2] AMS_H2    ||
            format!("Exposed scaffold heading in tagged Markdown: '{head}'"),                                        // | || [B.2] AMS_H3    ||
        );                                                                                                           // | || [B.2] AMS_H4    ||
    }                                                                                                                // | || [B.2] AMS_HE    ||
    for (ln, vis) in &scan.visible_lines {                                                                           // | || [B.2] AMS_V0    ||
        verify_md_links_on_line(path, vis, *ln, report);                                                             // | || [B.2] AMS_V1    ||
    }                                                                                                                // | || [B.2] AMS_VE    ||
    if let Some((ch, open_ln)) = scan.unclosed_fence {                                                               // | || [B.2] AMS_UF0   ||
        let tok = if ch == b'`' { "```" } else { "~~~" };                                                            // | || [B.2] AMS_UF1   ||
        report.push_coded_error(                                                                                     // | || [B.2] AMS_UF2   ||
            path, Some(open_ln), DIAG_LANG_MD_BORDER_OR_FENCE,                                                       // | || [B.2] AMS_UF3   ||
            format!("Unclosed fenced code block '{tok}' opened at line {open_ln}"),                                  // | || [B.2] AMS_UF4   ||
        );                                                                                                           // | || [B.2] AMS_UF5   ||
    }                                                                                                                // | || [B.2] AMS_UFE   ||
    if let Some(open_ln) = scan.unclosed_comment_line {                                                              // | || [B.2] AMS_UC0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AMS_UC1   ||
            path, Some(open_ln), DIAG_LANG_MD_BORDER_OR_FENCE,                                                       // | || [B.2] AMS_UC2   ||
            format!("Unclosed HTML comment '<!--' opened at line {open_ln}"),                                        // | || [B.2] AMS_UC3   ||
        );                                                                                                           // | || [B.2] AMS_UC4   ||
    }                                                                                                                // | || [B.2] AMS_UCE   ||
    if scope.has_block(1) {                                                                                          // | || [B.2] AMS_FW1   ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);                              // | || [B.2] AMS_FW1C  ||
    }                                                                                                                // | || [B.2] AMS_FW1E  ||
    if scope.has_block(2) {                                                                                          // | || [B.2] AMS_FW2   ||
        audit_opening_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);                               // | || [B.2] AMS_FW2C  ||
    }                                                                                                                // | || [B.2] AMS_FW2E  ||
    if scope.has_block(3) {                                                                                          // | || [B.2] AMS_FW3   ||
        audit_body_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);                                  // | || [B.2] AMS_FW3C  ||
    }                                                                                                                // | || [B.2] AMS_FW3E  ||
    if scope.has_block(4) {                                                                                          // | || [B.2] AMS_FW4   ||
        audit_audit_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);                                 // | || [B.2] AMS_FW4C  ||
    }                                                                                                                // | || [B.2] AMS_FW4E  ||
    if scope.has_block(5) {                                                                                          // | || [B.2] AMS_FW5   ||
        audit_closing_scoped(path, &text, MetadataFileKind::Md, rules, scope, report);                               // | || [B.2] AMS_FW5C  ||
    }                                                                                                                // | || [B.2] AMS_FW5E  ||
    let mode = if strict_posture { "tagged-open100" } else { "legacy-md" };                                          // | || [B.2] AMS_MD    ||
    let line_count = text.lines().count();                                                                           // | || [B.2] AMS_LC    ||
    report.push_trace("md", path, format!("{line_count} lines; 5-Block + fences + links ({mode})"));                 // | || [B.2] AMS_TR    ||
}                                                                                                                    // | || [B.2] FN_AMSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Public Markdown Wrappers & Pure Verifier Status Gate | Z=0 WRAPPERS ]-------------------------+ || [B.3] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_md_content_with_rules`, `audit_md_content` & `eval_md_verify_status`.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact legacy public call signatures and provides a pure T4 status evaluator for Block 4.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly to `audit_md_content_scoped` + `const fn` status gate.             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public Markdown Audit Wrappers & Pure Status Gate ([STD]) ]---------------------------------------- | || [B.3.1] WRP_FNS ||
// || | - - [ Group B.3.1.a: `audit_md_content*` & `eval_md_verify_status` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Audits a Markdown document under explicit [`RuleSet`] configuration and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target `.md` file path.
 * - `content`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing Markdown policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_md_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; auto-detects single-block templates vs full Markdown documents.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_MD_*` (`0801..0803`) via [`audit_md_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AMR   ||
pub fn audit_md_content_with_rules(                                                                                  // | || [B.3] FN_AMR    ||
    path: &Path, content: &[u8], rules: &RuleSet, report: &mut CheckReport,                                          // | || [B.3] AMR_A1    ||
) {                                                                                                                  // | || [B.3] AMR_SIG   ||
    audit_md_content_scoped(path, content, rules, ScopeMode::Auto, report);                                          // | || [B.3] AMR_CL    ||
}                                                                                                                    // | || [B.3] FN_AMRE   ||
/**
 * Audits a Markdown document using default [`RuleSet::builtin_rev5`].
 *
 * # Arguments
 * - `path`: Target `.md` file path.
 * - `content`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_md_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; zero disk writes.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_MD_*` (`0801..0803`) via [`audit_md_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AM    ||
pub fn audit_md_content(path: &Path, content: &[u8], report: &mut CheckReport) {                                     // | || [B.3] FN_AM     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.3] AM_RL     ||
    audit_md_content_with_rules(path, content, &rules, report);                                                      // | || [B.3] AM_CL     ||
}                                                                                                                    // | || [B.3] FN_AME    ||
/**
 * Evaluates [`MdLeafStatus`] for `md::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward seals and `md_self_audit()` hold cleanly.
 *
 * # Returns
 * - [`MdLeafStatus::Halt`] (`-2`) if lower seals fail or `rev != 5`.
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
pub const fn eval_md_verify_status(rev: u32, ready: bool) -> MdLeafStatus {                                          // | || [B.3] FN_EV     ||
    if MD_TYPES_SEALED != 1 || MD_SCAN_SEALED != 1 || rev != MD_VERIFY_INTERFACE_REV {                               // | || [B.3] EV_H0     ||
        MdLeafStatus::Halt                                                                                           // | || [B.3] EV_H1     ||
    } else if !ready { MdLeafStatus::Rollback }                                                                      // | || [B.3] EV_R      ||
    else { MdLeafStatus::Proceed }                                                                                 // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps Markdown READMEs, `AGENTS.md`, and skills free of broken links & unclosed code.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Translates `MdScanOutcome` onto `DIAG_LANG_MD_*` tickets, checks inline & ref    : || [B.4] INTERMED  ||
// ||   :   links, and dispatches Rung 6 5-Block checks while preserving every legacy public entrypoint verbatim.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `MD_TYPES_SEALED == 1 && MD_SCAN_SEALED == 1` ahead of Block 4 self-audit and 16B Proof Sheet.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Markdown Verify 4x4 Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking `MD_TYPES_SEALED`, `SCAN` & PODs.            | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `md_self_audit()` verifying tagged sample & unclosed code fence catch.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `md_verify_triad_gate(rev)` + `DAR_MAP` escalation ledger (`0801..0804`).    | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): All migrated Markdown unit tests (wireframe, legacy, links) & `0x04`.        | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `md_verify_proof_sheet()` (1x eval -> `0x04` baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `MD_TYPES_SEALED == 1`, `MD_SCAN_SEALED == 1`, Rev 5, baton `0x04` & 12B/16B PODs.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower Markdown seal, DAR code, or POD size drifts.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at compile time.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seals, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Markdown Verify Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(MD_TYPES_SEALED == 1 && MD_SCAN_SEALED == 1);                                                // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(MD_VERIFY_INTERFACE_REV == 5 && MD_VERIFY_BATON_BIT == 0x04);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MD_VERIFY_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_MD_FRONTMATTER_OR_SEAM.subcode == 801);                                            // ==| || [A.1] D801_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D802_0    ||
    DIAG_LANG_MD_BORDER_OR_FENCE.subcode == 802                                                                      // | || [A.1] D802_1    ||
        && DIAG_LANG_MD_LINK_OR_LEAK.subcode == 803                                                                  // | || [A.1] D803_1    ||
        && DIAG_LANG_MD_SELF_AUDIT_HALT.subcode == 804,                                                              // | || [A.1] D804_1    ||
);                                                                                                                 // ==| || [A.1] D804_E    ||
const _: () = assert!(core::mem::size_of::<MdVerifyFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MdVerifyProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean tagged Markdown approval and unclosed code fence rejection strictly in memory.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves canonical `md_self_audit()` exported verbatim by `md/mod.rs`.                             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `audit_md_content` on `sample_clean_tagged_md()` and an unclosed fence fixture.                | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public In-Memory `md_self_audit` Probe ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `md_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs in-memory self-audit checks on the Markdown auditor.
 *
 * # Arguments
 * None (validates compiled Markdown verifier rules on clean tagged and unclosed-fence probes).
 *
 * # Returns
 * `Ok(())` when `sample_clean_tagged_md` proceeds and unclosed fences roll back cleanly.
 *
 * # Errors
 * Returns a static diagnostic string if clean samples fail or unclosed fences escape.
 *
 * # Panics & Invariants
 * Pure in-memory self-audit with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-LANG-0802]` and escalates failure under `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn md_self_audit() -> Result<(), &'static str> {                                                                 // | || [A.2] FN_SA     ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_RO     ||
    let sample = sample_clean_tagged_md();                                                                           // | || [A.2] SA_SM     ||
    audit_md_content(Path::new("sample.md"), sample.as_bytes(), &mut r_ok);                                          // | || [A.2] SA_CO     ||
    if r_ok.verdict() != T4Verdict::Proceed {                                                                        // | || [A.2] SA_E10    ||
        return Err("md self-audit failed on clean tagged 5-Block sample");                                           // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RB     ||
    let bad = concat!(                                                                                               // | || [A.2] SA_B0     ||
        "<!-- BLOCK 1: METADATA -->\n<!-- BLOCK 2: OPENING -->\n<!-- BLOCK 3: BODY -->\n",                           // | || [A.2] SA_B1     ||
        "```rust\nlet x = 1;\n<!-- BLOCK 4: AUDIT -->\n<!-- BLOCK 5: CLOSING -->\n",                                 // | || [A.2] SA_B2     ||
    );                                                                                                               // | || [A.2] SA_BE     ||
    audit_md_content(Path::new("unclosed.md"), bad.as_bytes(), &mut r_bad);                                          // | || [A.2] SA_CB     ||
    if r_bad.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_E20    ||
        return Err("md self-audit did not reject unclosed code fence");                                              // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `md_verify_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_MD_*`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `md_self_audit()` then `eval_md_verify_status(rev, true)`.                                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `md_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `md_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=md_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `md::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`MdLeafStatus::Proceed`] when `md_self_audit()` passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn md_verify_triad_gate(rev: u32) -> MdLeafStatus {                                                              // | || [A.3] FN_TG     ||
    if md_self_audit().is_err() { return MdLeafStatus::Halt; }                                                       // | || [A.3] TG_SA     ||
    eval_md_verify_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs all migrated Markdown tests (live wireframe, legacy BIOS, faults, nested badges & `0x04`).     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy Markdown verification coverage plus coded `DIAG_LANG_MD_*` checks.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `md::verify` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying live `document_wireframe.md` & legacy BIOS.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when live wireframe, golden tagged fixture, and legacy UTF-8 BIOS MD all proceed.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any clean Markdown posture triggers errors.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` across both `tagged-open100` and `legacy-md` postures.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_md_sec1_always_pass_wireframe_and_legacy_bios_md() {                                                     // | || [A.4] T1_FN     ||
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));                                                    // | || [A.4] T1_MD     ||
        let wf_path = manifest_dir.join("../templates/md/document_wireframe.md");                                    // | || [A.4] T1_WP     ||
        let wf_raw = std::fs::read(&wf_path).expect("read document_wireframe.md");                                   // | || [A.4] T1_WR     ||
        let mut r_wf = CheckReport::default();                                                                       // | || [A.4] T1_RF     ||
        audit_md_content(&wf_path, &wf_raw, &mut r_wf);                                                              // | || [A.4] T1_CF     ||
        assert_eq!(r_wf.verdict(), T4Verdict::Proceed, "{:?}", r_wf.issues);                                         // | || [A.4] T1_A1     ||
        assert_eq!(r_wf.error_count(), 0);                                                                           // | || [A.4] T1_A2     ||
        let fixture = sample_clean_tagged_md();                                                                      // | || [A.4] T1_FX     ||
        let mut r_fix = CheckReport::default();                                                                      // | || [A.4] T1_RX     ||
        audit_md_content(Path::new("fixture.md"), fixture.as_bytes(), &mut r_fix);                                   // | || [A.4] T1_CX     ||
        assert_eq!(r_fix.verdict(), T4Verdict::Proceed, "{:?}", r_fix.issues);                                       // | || [A.4] T1_A3     ||
        let long_prose = "x".repeat(120);                                                                            // | || [A.4] T1_LP     ||
        let eq72 = "=".repeat(72);                                                                                   // | || [A.4] T1_EQ     ||
        let legacy_bios = format!(                                                                                   // | || [A.4] T1_LB0    ||
            concat!(                                                                                                 // | || [A.4] T1_LB1    ||
                "<!-- {}\nBLOCK 1: METADATA\n{}\n-->\n",                                                             // | || [A.4] T1_LB2    ||
                "<!-- BLOCK 2: OPENING -->\n## Block 2: Opening\n{}\n",                                              // | || [A.4] T1_LB3    ||
                "<!-- BLOCK 3: BODY -->\n## Body\n{}\n",                                                             // | || [A.4] T1_LB4    ||
                "<!-- BLOCK 4: AUDIT -->\n## Block 4 (Audit)\n",                                                     // | || [A.4] T1_LB5    ||
                "<!-- BLOCK 5: CLOSING -->\n### PLAY\n- em-dash \u{2014} valid UTF-8.\n",                            // | || [A.4] T1_LB6    ||
            ),                                                                                                       // | || [A.4] T1_LB7    ||
            eq72, eq72, long_prose, "`<!-- example -->` inline backticks stay safe.",                                // | || [A.4] T1_LB8    ||
        );                                                                                                           // | || [A.4] T1_LBE    ||
        let mut r_leg = CheckReport::default();                                                                      // | || [A.4] T1_RL     ||
        audit_md_content(Path::new("bios_note.md"), legacy_bios.as_bytes(), &mut r_leg);                             // | || [A.4] T1_CL     ||
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);                                       // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting fences, comments, links, order & scaffolds.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all five fault injections roll back with exact `DIAG_LANG_MD_*` codes.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any defect escapes detection.
     *
     * # Diagnostic & DAR Codes
     * Asserts `0801`, `0802`, and `0803` (`FRONTMATTER_OR_SEAM`, `BORDER_OR_FENCE`, `LINK`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_md_sec2_never_fail_rejects_fences_comments_links_order_scaffold() {                                      // | || [A.4] T2_FN     ||
        let unclosed_fence = concat!(                                                                                // | || [A.4] T2_F0     ||
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",                                       // | || [A.4] T2_F1     ||
            "~~~bash\necho hi\n<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n",                                          // | || [A.4] T2_F2     ||
        );                                                                                                           // | || [A.4] T2_FE     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_md_content(Path::new("f.md"), unclosed_fence.as_bytes(), &mut r1);                                     // | || [A.4] T2_C1     ||
        assert_eq!(r1.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MD_BORDER_OR_FENCE)));                        // | || [A.4] T2_A1C    ||
        let unclosed_cmt = concat!(                                                                                  // | || [A.4] T2_U0     ||
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",                                       // | || [A.4] T2_U1     ||
            "<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n<!-- dangling unclosed\n",                                    // | || [A.4] T2_U2     ||
        );                                                                                                           // | || [A.4] T2_UE     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_md_content(Path::new("c.md"), unclosed_cmt.as_bytes(), &mut r2);                                       // | || [A.4] T2_C2     ||
        assert_eq!(r2.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A2     ||
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));                                                    // | || [A.4] T2_MD     ||
        let broken_path = manifest_dir.join("../templates/md/broken_probe.md");                                      // | || [A.4] T2_BP     ||
        let broken_link = concat!(                                                                                   // | || [A.4] T2_L0     ||
            "<!-- BLOCK 1: A -->\n<!-- BLOCK 2: B -->\n<!-- BLOCK 3: C -->\n",                                       // | || [A.4] T2_L1     ||
            "See [missing](./does_not_exist_999.md).\n",                                                             // | || [A.4] T2_L2     ||
            "<!-- BLOCK 4: D -->\n<!-- BLOCK 5: E -->\n",                                                            // | || [A.4] T2_L3     ||
        );                                                                                                           // | || [A.4] T2_LE     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        audit_md_content(&broken_path, broken_link.as_bytes(), &mut r3);                                             // | || [A.4] T2_C3     ||
        assert_eq!(r3.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A3     ||
        assert!(r3.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MD_LINK_OR_LEAK)));                           // | || [A.4] T2_A3C    ||
        let ooo = "<!-- BLOCK 2: A -->\n<!-- BLOCK 1: B -->\n<!-- BLOCK 3: C -->\n";                                 // | || [A.4] T2_OO     ||
        let mut r4 = CheckReport::default();                                                                         // | || [A.4] T2_R4     ||
        audit_md_content(Path::new("o.md"), ooo.as_bytes(), &mut r4);                                                // | || [A.4] T2_C4     ||
        assert_eq!(r4.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A4     ||
        assert!(r4.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MD_FRONTMATTER_OR_SEAM)));                    // | || [A.4] T2_A4C    ||
        let scaf = sample_clean_tagged_md().replace("## 1. Body", "## Block 3: Exposed Scaffold");                   // | || [A.4] T2_SC     ||
        let mut r5 = CheckReport::default();                                                                         // | || [A.4] T2_R5     ||
        audit_md_content(Path::new("scaffold.md"), scaf.as_bytes(), &mut r5);                                        // | || [A.4] T2_C5     ||
        assert_eq!(r5.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A5     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking backticks, nested badges & V2 seal exempt.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when inline code links skip cleanly, nested badge resolves, and 105-col V2 seal exempts.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on link or V2 exemption drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms `[E-LANG-0802]` V2 seal exemption and `[E-LANG-0803]` nested-badge precision.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_md_sec3_invariants_backticks_nested_badges_and_v2_seal_exempt() {                                        // | || [A.4] T3_FN     ||
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));                                                    // | || [A.4] T3_MD     ||
        let wf_path = manifest_dir.join("../templates/md/document_wireframe.md");                                    // | || [A.4] T3_WP     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T3_RP     ||
        verify_md_links_on_line(                                                                                     // | || [A.4] T3_CL0    ||
            &wf_path,                                                                                                // | || [A.4] T3_CL1    ||
            "`[ghost](nope.md)` and [![ok](document_wireframe.md)](document_wireframe.md)",                          // | || [A.4] T3_CL2    ||
            12, &mut rep,                                                                                            // | || [A.4] T3_CL3    ||
        );                                                                                                           // | || [A.4] T3_CLE    ||
        assert_eq!(rep.error_count(), 0, "{:?}", rep.issues);                                                        // | || [A.4] T3_A1     ||
        let seal = concat!(                                                                                          // | || [A.4] T3_SL0    ||
            "@scripture-seal: OMNI-SEAL-V2:O:0123456789abcdef01234567:",                                             // | || [A.4] T3_SL1    ||
            "0123456789abcdef0123456789abcdef0123456789abcdef",                                                      // | || [A.4] T3_SL2    ||
        );                                                                                                           // | || [A.4] T3_SLE    ||
        assert_eq!(seal.len(), 105);                                                                                 // | || [A.4] T3_A2     ||
        assert!(crate::core::is_md_v2_seal_exempt_line(seal));                                                       // | || [A.4] T3_A3     ||
        assert!(!crate::core::is_md_v2_seal_exempt_line(&"x".repeat(105)));                                          // | || [A.4] T3_A4     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying `md_self_audit`, 16B Proof Sheet & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `md_verify_proof_sheet` packs `0x04` and `commit_md_verify_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-0804 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_md_verify_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        assert!(md_self_audit().is_ok());                                                                            // | || [A.4] T4_SA     ||
        assert_eq!(md_verify_triad_gate(5), MdLeafStatus::Proceed);                                                  // | || [A.4] T4_TG     ||
        let ps = md_verify_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = md_verify_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_md_verify_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_md_verify_baton(&card), Ok(MD_VERIFY_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MdVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `md/mod.rs` verify `md::verify` in O(1) without cascading re-evaluations.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `md_verify_flight_card` and `is_md_verify_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `md_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `md::verify` criteria once (`1x`) and synthesizes a 16-byte [`MdVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`md_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MdVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 804` (`[E-LANG-0804 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn md_verify_proof_sheet() -> MdVerifyProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if MD_TYPES_SEALED == 1 && MD_SCAN_SEALED == 1                                                      // | || [A.5] PS_S1A    ||
        && MD_VERIFY_INTERFACE_REV == 5                                                                              // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if md_self_audit().is_ok() { 1 } else { -2 };                                                       // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_md_verify_status(MD_VERIFY_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MD_VERIFY_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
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
        (MD_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    MdVerifyProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every Markdown fence, comment & link check works honestly before launch.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `md_self_audit`, 4 tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown verify leaf (`0x04`) `rust_audit.lib` bench releasing  : || [A.6] ENGINE    ||
// ||   :   `0x04` strictly when downward `types|scan` seals and coded DAR tests hold (`no_leak=true`).                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `md_verify_flight_card` & `is_md_verify_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_md_verify_rail` & `project_md_verify_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MD_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_md_verify` & `commit_md_verify_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MdVerifyFlightCard` via 1x `md_verify_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `md_verify_flight_card` & `is_md_verify_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MdVerifyFlightCard`] by evaluating [`md_verify_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `md_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MdVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 804` (`[E-LANG-0804 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn md_verify_flight_card() -> MdVerifyFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = md_verify_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    MdVerifyFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MD_VERIFY_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `md::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `md_verify_proof_sheet()` once).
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
pub fn is_md_verify_ready() -> bool { md_verify_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MdVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Markdown verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_md_verify_rail` & `project_md_verify_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MdVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdVerifyFlightCard`].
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
pub const fn project_md_verify_rail(card: &MdVerifyFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MdVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdVerifyFlightCard`].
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
pub const fn project_md_verify_tryte5(card: &MdVerifyFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MD_VERIFY_SEALED = 1` consumed by `md/mod.rs`.                 | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `md/` without recursive runtime audits.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `md/mod.rs` `A.1`.                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MD_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `md::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify `audit_md_*`, link resolution, and 12B/16B
 * PODs; read by `md/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-0804 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MD_VERIFY_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MD_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_md_verify` pure predicate gating `commit_md_verify_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_md_verify` & `commit_md_verify_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_md_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0804 | Tryte5 243/0xF3 Halt]` in [`commit_md_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_md_verify(card: &MdVerifyFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    MD_VERIFY_SEALED == 1 && card.baton_mask == MD_VERIFY_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_md_verify`] before releasing `MD_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MdVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MD_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0804")` whenever [`can_commit_md_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0804 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MD_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_md_verify_baton(card: &MdVerifyFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_md_verify(card) { Ok(MD_VERIFY_BATON_BIT) } else { Err("E-LANG-0804") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Markdown proofreading & link checks cleanly under structured DAR tickets.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_md_*`, `md_self_audit`, and `0x04` baton seal cleanly.            : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Markdown verify (`0x04`) leaf closing with 12B/16B PODs & seal. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Markdown verifier, link checks & self-audit clear `0x04` baton cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory Markdown alert/style note rests calmly at `0:AWAIT`.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Document width, border, link, or header fault emitted as `E-LANG-0801..03`.: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-0804`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Leviticus 4:1 (open:WEB) [C11.123[000+-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh spoke to Moses, saying,"                                                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
