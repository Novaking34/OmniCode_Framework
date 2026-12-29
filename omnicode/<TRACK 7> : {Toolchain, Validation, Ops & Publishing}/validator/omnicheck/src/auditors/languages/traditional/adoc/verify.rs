// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B AsciiDoc Auditor Verify Leaf    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/adoc/verify.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.adoc.verify                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.adoc                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0040`) - AsciiDoc Verifier, Link Probe, Compiler Gate & DAR Emitter (`0x04`) | || [M.2] LAYER     ||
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
// || | @role          Verify AsciiDoc Framing, Borders, Disk Links, Optional `asciidoctor` & Emit `DIAG_LANG_ADOC_*`   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B AsciiDoc Verify Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) in-memory audit + disk link verification + optional `asciidoctor --failure-level=WARN`      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=In-Mem + Disk Links | MAX=Asciidoctor Render Gate     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: adoc/mod.rs | below: adoc/types.rs + adoc/scan.rs + Rungs 1..6 (`0x007F`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_LANG_ADOC_0701..0704` DAR tickets for seams, links, and tool render warns.  | || [M.6] INVAR 2   ||
// || |                3. Decouples optional `asciidoctor` subprocess execution so in-memory unit checks stay fast.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Acts 10:46                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "For they heard them speak with tongues, and magnify God. Then answered Peter,"                             : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Acts 2:11                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "Cretans and Arabians: we hear them speaking in our languages the mighty works of God!\""                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C112.89[0--++]] (Acts 10:46) | [C110.230[++00+]] (Acts 2:11) dual-witness coordinates         : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified AsciiDoc publishing speaks clearly to everyday readers and systems architects alike   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1cb725615fef2503b65404ec:799ef0ee5f7839413acb33d4f3f9a070150b36eb0aea0a24      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies `.adoc` manuals before publication -- checking clean 100-col open borders,  : || [M.8] HUMAN     ||
// ||   :     valid cross-file links, balanced listing blocks, and clean `asciidoctor` rendering when installed.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_adoc_content_with_rules`, `audit_adoc_file_with_rules`,      : || [M.8] INTERMED  ||
// ||   :     optional `asciidoctor` verification, and `adoc_self_audit()` backed by `DIAG_LANG_ADOC_0701..0704`.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc verify leaf (`0x04`) completing the 3-leaf capsule   : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, AsciiDoc verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | AsciiDoc Verifier & PODs          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `adoc::verify`.            | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `adoc::{types,scan}`, Rung 6 framework & `std::process::Command`.          | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `ADOC_VERIFY_INTERFACE_REV`, `ADOC_VERIFY_BATON_BIT` (`0x04`) & ID.        | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `AdocVerifyFlightCard` & 16B `AdocVerifyProofSheet`.                   | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining coded DAR AsciiDoc policy verification.    | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::adoc::verify`.                   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming public entrypoints, DAR codes (`0701..0704`), and Rung 6 dispatch.  | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `adoc::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * AsciiDoc policy verifier, local link/xref resolver, `asciidoctor` warning gate, and Rung-6
 * 5-Block dispatcher (`traditional::adoc::verify`, leaf baton `0x04`).
 *
 * # Purpose
 * Translates `AdocScanOutcome` into structured coded DAR tickets, verifies local
 * `link:` and `xref:` paths on disk, optionally invokes `asciidoctor --failure-level=WARN`, and
 * dispatches Rung-6 `MetadataFileKind::Adoc` 5-Block checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0701 | Tryte5 244/0xF4 Rollback]`: Line width, unclosed delimiter, scaffold, Block 1.
 * - `[E-LANG-0702 | Tryte5 244/0xF4 Rollback]`: Open-border pair/marker or broken local link/xref.
 * - `[E-LANG-0703 | Tryte5 244/0xF4 Rollback]`: External `asciidoctor` failure or unavailability.
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `adoc::{types,scan}`, Rung-6 5-Block auditors, `core` hygiene & `Command`.                  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan -> verify`) with zero upward coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `adoc::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use std::process::Command;                                                                                           // | || [O.2] USE_CMD   ||
use super::scan::{ADOC_SCAN_SEALED, scan_adoc_document};                                                             // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    ADOC_TYPES_SEALED, AdocLeafStatus, DIAG_LANG_ADOC_BORDER_OR_LINK, DIAG_LANG_ADOC_HEADER_OR_SEAM,                 // | || [O.2] USE_TY1   ||
    DIAG_LANG_ADOC_SELF_AUDIT_HALT, DIAG_LANG_ADOC_TOOL_RENDER, strip_inline_backticks,                              // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::framework::audit::audit_audit_scoped;                                                           // | || [O.2] USE_AU    ||
use crate::auditors::framework::body::audit_body_scoped;                                                             // | || [O.2] USE_BD    ||
use crate::auditors::framework::closing::audit_closing_scoped;                                                       // | || [O.2] USE_CL    ||
use crate::auditors::framework::metadata::{MetadataFileKind, audit_metadata_scoped};                                 // | || [O.2] USE_MT    ||
use crate::auditors::framework::opening::audit_opening_scoped;                                                       // | || [O.2] USE_OP    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                              // | || [O.2] USE_CR1   ||
    url_decode_ascii,                                                                                                // | || [O.2] USE_CR2   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `ADOC_VERIFY_MODULE_ID`.                                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`TYPES_SEALED & SCAN_SEALED`) and static ABI calipers in Block 4.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::adoc::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_adoc_verify_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ADOC_VERIFY_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::adoc::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` rolled by `adoc/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const ADOC_VERIFY_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identity constant for `adoc::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `adoc/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const ADOC_VERIFY_MODULE_ID: &str =                                                                              // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.adoc.verify";                              // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AdocVerifyFlightCard` (12B) and `AdocVerifyProofSheet` (16B) stack PODs.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) earned-baton telemetry to `adoc/mod.rs` capsule hub.                                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts statically pinned in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `AdocVerifyFlightCard` & 16B `AdocVerifyProofSheet` ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `adoc::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `704` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AdocVerifyFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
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
     * Leaf ordinal inside the AsciiDoc capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `adoc::verify` Block 4.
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
pub struct AdocVerifyProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Reports exact broken AsciiDoc links, unclosed fences, and `asciidoctor` warnings.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Translates `AdocScanOutcome` into coded `DIAG_LANG_ADOC_*` tickets, resolves     : || [O.5] INTERMED  ||
// ||   :   relative links/xrefs on disk, and dispatches Rung 6 5-Block checks for `MetadataFileKind::Adoc`.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc verify leaf (`0x04`) downward-interlocked on           : || [O.5] ENGINE    ||
// ||   :   `ADOC_TYPES_SEALED == 1 && ADOC_SCAN_SEALED == 1` with zero upward coupling (`no_leak=true`).               : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | AsciiDoc Policy & Link Verifier           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Link/Render Gates | [B.2] Scoped Auditor | [B.3] Wrappers/Gate | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Link & Render Gate : `verify_adoc_links_on_line` & `run_asciidoctor_warn_check`.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Scoped Auditor     : `audit_adoc_content_scoped` emitting `DIAG_LANG_ADOC_*`.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Wrappers & Gate    : `audit_adoc_content*` & `eval_adoc_verify_status`.            | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational AsciiDoc verifier boundary + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Local Link/Xref Resolver & `asciidoctor` Warning Gate | Z=0 GATES ]---------------------------+ || [B.1] GATES     ||
// || | DOC: WHAT - Verifies local `link:`/`xref:` targets on disk and invokes `asciidoctor --failure-level=WARN`.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves public `verify_adoc_links_on_line` while attaching coded `DIAG_LANG_ADOC_*` DAR tickets.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Strips inline backticks first, URL-decodes paths, and falls back to advisory warn offline.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Local Relative Link Resolver & Asciidoctor Runner ([MIN/REQ]) ]------------------------------------ | || [B.1.1] LNK_FNS ||
// || | - - [ Group B.1.1.a: `verify_adoc_links_on_line` & `run_asciidoctor_warn_check` ] - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Checks every `link:<target>[...]` and local file `xref:<target>[...]` macro on `line`.
 *
 * Strips inline backtick spans first so documentation syntax examples never trigger false
 * errors, skips external `http(s)://` URLs and intra-document `xref:` section anchors, and
 * emits coded errors on nonexistent local targets with exact 1-based line numbers.
 *
 * # Arguments
 * - `path`: Audited AsciiDoc file path (used as base directory for relative targets).
 * - `line_no`: 1-based source line number for accurate error reporting.
 * - `line`: Visible non-comment, non-listing AsciiDoc line to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded broken-link errors.
 *
 * # Returns
 * `()` after recording any missing local target on `report`.
 *
 * # Panics & Invariants
 * Never panics on malformed or truncated macro brackets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0702 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_ADOC_BORDER_OR_LINK`): Missing file.
 */                                                                                                                  // | || [B.1] DOC_VL    ||
pub fn verify_adoc_links_on_line(                                                                                    // | || [B.1] FN_VL     ||
    path: &Path, line_no: usize, line: &str, report: &mut CheckReport,                                               // | || [B.1] VL_A1     ||
) {                                                                                                                  // | || [B.1] VL_SIG    ||
    let parent = path.parent().unwrap_or_else(|| Path::new("."));                                                    // | || [B.1] VL_PAR    ||
    let scan = strip_inline_backticks(line);                                                                         // | || [B.1] VL_SC     ||
    for (macro_kw, is_xref) in [("link:", false), ("xref:", true)] {                                                 // | || [B.1] VL_FOR    ||
        let mut search_from = 0usize;                                                                                // | || [B.1] VL_SF     ||
        while let Some(rel) = scan[search_from..].find(macro_kw) {                                                   // | || [B.1] VL_WH     ||
            let start = search_from + rel;                                                                           // | || [B.1] VL_ST     ||
            if start > 0 {                                                                                           // | || [B.1] VL_PR0    ||
                let prev = scan.as_bytes()[start - 1];                                                               // | || [B.1] VL_PR1    ||
                if prev.is_ascii_alphanumeric() || prev == b'_' {                                                    // | || [B.1] VL_PR2    ||
                    search_from = start + macro_kw.len();                                                            // | || [B.1] VL_PR3    ||
                    continue;                                                                                        // | || [B.1] VL_PR4    ||
                }                                                                                                    // | || [B.1] VL_PR5    ||
            }                                                                                                        // | || [B.1] VL_PRE    ||
            let target_start = start + macro_kw.len();                                                               // | || [B.1] VL_TS     ||
            let Some(bracket_rel) = scan[target_start..].find('[') else { break; };                                  // | || [B.1] VL_BR     ||
            let raw_target = &scan[target_start..target_start + bracket_rel];                                        // | || [B.1] VL_RT     ||
            search_from = target_start + bracket_rel + 1;                                                            // | || [B.1] VL_NX     ||
            if raw_target.is_empty()                                                                                 // | || [B.1] VL_SK0    ||
                || raw_target.contains(' ')                                                                          // | || [B.1] VL_SK1    ||
                || raw_target.starts_with("http://")                                                                 // | || [B.1] VL_SK2    ||
                || raw_target.starts_with("https://")                                                                // | || [B.1] VL_SK3    ||
            { continue; }                                                                                            // | || [B.1] VL_SKE    ||
            if is_xref && !raw_target.contains(".adoc") && !raw_target.contains('/') { continue; }                   // | || [B.1] VL_XR     ||
            let no_frag = raw_target.split('#').next().unwrap_or(raw_target);                                        // | || [B.1] VL_NF     ||
            if no_frag.is_empty() { continue; }                                                                      // | || [B.1] VL_NE     ||
            let decoded = url_decode_ascii(no_frag);                                                                 // | || [B.1] VL_DC     ||
            let candidate = parent.join(&decoded);                                                                   // | || [B.1] VL_CD     ||
            if !candidate.exists() {                                                                                 // | || [B.1] VL_EX     ||
                let label = if is_xref { "xref" } else { "link" };                                                   // | || [B.1] VL_LB     ||
                report.push_coded_error(                                                                             // | || [B.1] VL_E0     ||
                    path, Some(line_no), DIAG_LANG_ADOC_BORDER_OR_LINK,                                              // | || [B.1] VL_E1     ||
                    format!(                                                                                         // | || [B.1] VL_E2     ||
                        "Broken AsciiDoc {label} target '{raw_target}' -> {}", candidate.display(),                  // | || [B.1] VL_E3     ||
                    ),                                                                                               // | || [B.1] VL_E4     ||
                );                                                                                                   // | || [B.1] VL_E5     ||
            }                                                                                                        // | || [B.1] VL_EXE    ||
        }                                                                                                            // | || [B.1] VL_EWH    ||
    }                                                                                                                // | || [B.1] VL_EFOR   ||
}                                                                                                                    // | || [B.1] FN_VLE    ||
/**
 * Invokes `asciidoctor --failure-level=WARN -o /dev/null` on a real `.adoc` file.
 *
 * Emits a non-blocking coded warning when `asciidoctor` is absent from `PATH` so offline rescue
 * environments can still execute structural checks cleanly.
 *
 * # Arguments
 * - `path`: Real on-disk `.adoc` file path passed to `asciidoctor`.
 * - `report`: Mutable [`CheckReport`] recording compiler errors or unavailability warnings.
 *
 * # Returns
 * `()` after checking subprocess exit status.
 *
 * # Panics & Invariants
 * Never panics when `asciidoctor` is absent or exits non-zero.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0703 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_ADOC_TOOL_RENDER`): Render fault/warn.
 */                                                                                                                  // | || [B.1] DOC_AS    ||
fn run_asciidoctor_warn_check(path: &Path, report: &mut CheckReport) {                                               // | || [B.1] FN_AS     ||
    let output = Command::new("asciidoctor")                                                                         // | || [B.1] AS_C0     ||
        .env("TMPDIR", std::env::temp_dir())                                                                         // | || [B.1] AS_C1     ||
        .arg("--failure-level=WARN")                                                                                 // | || [B.1] AS_C2     ||
        .arg("-o").arg("/dev/null").arg(path).output();                                                              // | || [B.1] AS_C3     ||
    match output {                                                                                                   // | || [B.1] AS_MT     ||
        Ok(out) if out.status.success() => {}                                                                        // | || [B.1] AS_OK     ||
        Ok(out) => {                                                                                                 // | || [B.1] AS_FL0    ||
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();                                    // | || [B.1] AS_FL1    ||
            report.push_coded_error(                                                                                 // | || [B.1] AS_FL2    ||
                path, None, DIAG_LANG_ADOC_TOOL_RENDER,                                                              // | || [B.1] AS_FL3    ||
                format!("asciidoctor --failure-level=WARN failed: {stderr}"),                                        // | || [B.1] AS_FL4    ||
            );                                                                                                       // | || [B.1] AS_FL5    ||
        }                                                                                                            // | || [B.1] AS_FLE    ||
        Err(e) => {                                                                                                  // | || [B.1] AS_WR0    ||
            report.push_coded_warn(                                                                                  // | || [B.1] AS_WR1    ||
                path, None, DIAG_LANG_ADOC_TOOL_RENDER,                                                              // | || [B.1] AS_WR2    ||
                format!("asciidoctor unavailable in PATH: {e}"),                                                     // | || [B.1] AS_WR3    ||
            );                                                                                                       // | || [B.1] AS_WR4    ||
        }                                                                                                            // | || [B.1] AS_WRE    ||
    }                                                                                                                // | || [B.1] AS_EMT    ||
}                                                                                                                    // | || [B.1] FN_ASE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Scoped AsciiDoc Content Verifier | Z=0 VERIFIER ]-----------------------------------+ || [B.2] VERIFIER  ||
// || | DOC: WHAT - Runs hygiene, `scan_adoc_document`, coded DAR emission, link resolution & Rung-6 5-Block checks.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact `audit_adoc_content_scoped` behavior while elevating all issues to coded tickets.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Emits `DIAG_LANG_ADOC_HEADER_OR_SEAM` (`0701`), `BORDER_OR_LINK` (`0702`), and `TOOL_RENDER`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Scoped AsciiDoc Content Verifier ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] VER_FN  ||
// || | - - [ Group B.2.1.a: `audit_adoc_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Audits an AsciiDoc document using a supplied [`RuleSet`] and explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Target `.adoc` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `run_compiler`: `true` to also run `asciidoctor --failure-level=WARN -o /dev/null`.
 * - `rules`: Active [`RuleSet`] governing AsciiDoc width and open-border policies.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto` vs `Whole` vs `BlockUnit`).
 * - `report`: Mutable [`CheckReport`] collecting coded DAR issues and traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and recording all applicable diagnostics.
 *
 * # Panics & Invariants
 * Never panics on invalid UTF-8, unclosed delimiters, or missing local link targets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0701 | Tryte5 244/0xF4 Rollback]`: Width, delimiter, scaffold, or Block 1 blank line.
 * - `[E-LANG-0702 | Tryte5 244/0xF4 Rollback]`: Open-border pair/marker or broken local link/xref.
 * - `[E-LANG-0703 | Tryte5 244/0xF4 Rollback]`: External `asciidoctor` warning/error.
 */                                                                                                                  // | || [B.2] DOC_AAS   ||
pub fn audit_adoc_content_scoped(                                                                                    // | || [B.2] FN_AAS    ||
    path: &Path, raw: &[u8], run_compiler: bool, rules: &RuleSet, scope_mode: ScopeMode,                             // | || [B.2] AAS_A1    ||
    report: &mut CheckReport,                                                                                        // | || [B.2] AAS_A2    ||
) {                                                                                                                  // | || [B.2] AAS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.2] AAS_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] AAS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.2] AAS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, false, rules, scope, report) else {                      // | || [B.2] AAS_HYG   ||
        return;                                                                                                      // | || [B.2] AAS_HYGR  ||
    };                                                                                                               // | || [B.2] AAS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.2] AAS_SC1   ||
    let scan = scan_adoc_document(&text, rules);                                                                     // | || [B.2] AAS_SCN   ||
    let max_c = scan.eff_adoc_max;                                                                                   // | || [B.2] AAS_MAX   ||
    for &(ln, len) in &scan.comment_over_lines {                                                                     // | || [B.2] AAS_C0    ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_C1    ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_C2    ||
            format!("Comment block line {len} > {max_c} cols"),                                                      // | || [B.2] AAS_C3    ||
        );                                                                                                           // | || [B.2] AAS_C4    ||
    }                                                                                                                // | || [B.2] AAS_CE    ||
    for &(ln, len) in &scan.prose_over_lines {                                                                       // | || [B.2] AAS_P0    ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_P1    ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_P2    ||
            format!("AsciiDoc line {len} > {max_c} cols"),                                                           // | || [B.2] AAS_P3    ||
        );                                                                                                           // | || [B.2] AAS_P4    ||
    }                                                                                                                // | || [B.2] AAS_PE    ||
    for (ln, head) in &scan.scaffold_headings {                                                                      // | || [B.2] AAS_H0    ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_H1    ||
            path, Some(*ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                          // | || [B.2] AAS_H2    ||
            format!("Exposed Block scaffold heading '{head}' (must be implicit)"),                                   // | || [B.2] AAS_H3    ||
        );                                                                                                           // | || [B.2] AAS_H4    ||
    }                                                                                                                // | || [B.2] AAS_HE    ||
    for (ln, line) in &scan.link_check_lines {                                                                       // | || [B.2] AAS_L0    ||
        verify_adoc_links_on_line(path, *ln, line, report);                                                          // | || [B.2] AAS_L1    ||
    }                                                                                                                // | || [B.2] AAS_LE    ||
    if let Some(ln) = scan.unclosed_comment_line {                                                                   // | || [B.2] AAS_UC0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_UC1   ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_UC2A  ||
            "Unclosed AsciiDoc comment delimiter '////'",                                                            // | || [B.2] AAS_UC2   ||
        );                                                                                                           // | || [B.2] AAS_UC3   ||
    }                                                                                                                // | || [B.2] AAS_UCE   ||
    if let Some(ln) = scan.unclosed_listing_line {                                                                   // | || [B.2] AAS_UL0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_UL1   ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_UL2A  ||
            "Unclosed AsciiDoc listing delimiter '----'",                                                            // | || [B.2] AAS_UL2   ||
        );                                                                                                           // | || [B.2] AAS_UL3   ||
    }                                                                                                                // | || [B.2] AAS_ULE   ||
    if let Some(ln) = scan.unclosed_literal_line {                                                                   // | || [B.2] AAS_UT0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_UT1   ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_UT2A  ||
            "Unclosed AsciiDoc literal delimiter '....'",                                                            // | || [B.2] AAS_UT2   ||
        );                                                                                                           // | || [B.2] AAS_UT3   ||
    }                                                                                                                // | || [B.2] AAS_UTE   ||
    for (ln, msg) in &scan.open_border_errors {                                                                      // | || [B.2] AAS_OB0   ||
        report.push_coded_error(path, Some(*ln), DIAG_LANG_ADOC_BORDER_OR_LINK, msg.clone());                        // | || [B.2] AAS_OB1   ||
    }                                                                                                                // | || [B.2] AAS_OBE   ||
    for &ln in &scan.block1_blank_lines {                                                                            // | || [B.2] AAS_B10   ||
        report.push_coded_error(                                                                                     // | || [B.2] AAS_B11   ||
            path, Some(ln), DIAG_LANG_ADOC_HEADER_OR_SEAM,                                                           // | || [B.2] AAS_B12   ||
            concat!(                                                                                                 // | || [B.2] AAS_B13A  ||
                "AsciiDoc Block 1 Header contains blank line ",                                                      // | || [B.2] AAS_B13B  ||
                "(attribute header must stay unbroken)",                                                             // | || [B.2] AAS_B13C  ||
            ),                                                                                                       // | || [B.2] AAS_B13D  ||
        );                                                                                                           // | || [B.2] AAS_B14   ||
    }                                                                                                                // | || [B.2] AAS_B1E   ||
    if run_compiler { run_asciidoctor_warn_check(path, report); }                                                    // | || [B.2] AAS_CMP   ||
    if scope.has_block(1) {                                                                                          // | || [B.2] AAS_FW1   ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Adoc, rules, scope, report);                            // | || [B.2] AAS_FW1C  ||
    }                                                                                                                // | || [B.2] AAS_FW1E  ||
    if scope.has_block(2) {                                                                                          // | || [B.2] AAS_FW2   ||
        audit_opening_scoped(path, &text, MetadataFileKind::Adoc, rules, scope, report);                             // | || [B.2] AAS_FW2C  ||
    }                                                                                                                // | || [B.2] AAS_FW2E  ||
    if scope.has_block(3) {                                                                                          // | || [B.2] AAS_FW3   ||
        audit_body_scoped(path, &text, MetadataFileKind::Adoc, rules, scope, report);                                // | || [B.2] AAS_FW3C  ||
    }                                                                                                                // | || [B.2] AAS_FW3E  ||
    if scope.has_block(4) {                                                                                          // | || [B.2] AAS_FW4   ||
        audit_audit_scoped(path, &text, MetadataFileKind::Adoc, rules, scope, report);                               // | || [B.2] AAS_FW4C  ||
    }                                                                                                                // | || [B.2] AAS_FW4E  ||
    if scope.has_block(5) {                                                                                          // | || [B.2] AAS_FW5   ||
        audit_closing_scoped(path, &text, MetadataFileKind::Adoc, rules, scope, report);                             // | || [B.2] AAS_FW5C  ||
    }                                                                                                                // | || [B.2] AAS_FW5E  ||
    let line_count = text.lines().count();                                                                           // | || [B.2] AAS_LC    ||
    let mode = if run_compiler {                                                                                     // | || [B.2] AAS_M0    ||
        "5-Block + ASCII + links + asciidoctor"                                                                      // | || [B.2] AAS_M1    ||
    } else { "5-Block + ASCII + links" };                                                                            // | || [B.2] AAS_ME    ||
    report.push_trace("adoc", path, format!("{line_count} lines; {mode}"));                                          // | || [B.2] AAS_TR    ||
}                                                                                                                    // | || [B.2] FN_AASE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Public AsciiDoc Wrappers & Pure Verifier Status Gate | Z=0 WRAPPERS ]-------------------------+ || [B.3] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_adoc_content_with_rules`, `audit_adoc_content` & `eval_adoc_verify_status`.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact legacy public call signatures and provides a pure T4 status evaluator for Block 4.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly to `audit_adoc_content_scoped` + `const fn` status gate.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public AsciiDoc Audit Wrappers & Pure Status Gate ([STD]) ]---------------------------------------- | || [B.3.1] WRP_FNS ||
// || | - - [ Group B.3.1.a: `audit_adoc_content*` & `eval_adoc_verify_status` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Audits an AsciiDoc document using a supplied [`RuleSet`] and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target `.adoc` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `run_compiler`: `true` to invoke `asciidoctor --failure-level=WARN`.
 * - `rules`: Active [`RuleSet`] governing AsciiDoc policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_adoc_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; auto-detects single-block templates vs whole AsciiDoc manuals.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ADOC_*` (`0701..0703`) via [`audit_adoc_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AAR   ||
pub fn audit_adoc_content_with_rules(                                                                                // | || [B.3] FN_AAR    ||
    path: &Path, raw: &[u8], run_compiler: bool, rules: &RuleSet, report: &mut CheckReport,                          // | || [B.3] AAR_A1    ||
) {                                                                                                                  // | || [B.3] AAR_SIG   ||
    audit_adoc_content_scoped(path, raw, run_compiler, rules, ScopeMode::Auto, report);                              // | || [B.3] AAR_CL    ||
}                                                                                                                    // | || [B.3] FN_AARE   ||
/**
 * Audits an AsciiDoc document using compiled Rev 5 default rules (`RuleSet::builtin_rev5()`).
 *
 * # Arguments
 * - `path`: Target `.adoc` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `run_compiler`: `true` to invoke `asciidoctor --failure-level=WARN`.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_adoc_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; zero disk reads unless `run_compiler` is `true` or local links resolve.
 *
 * # Diagnostic & DAR Codes
 * - Emits `DIAG_LANG_ADOC_*` (`0701..0703`) via [`audit_adoc_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AA    ||
pub fn audit_adoc_content(                                                                                           // | || [B.3] FN_AA     ||
    path: &Path, raw: &[u8], run_compiler: bool, report: &mut CheckReport,                                           // | || [B.3] AA_A1     ||
) {                                                                                                                  // | || [B.3] AA_SIG    ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.3] AA_DF     ||
    audit_adoc_content_with_rules(path, raw, run_compiler, &defaults, report);                                       // | || [B.3] AA_CL     ||
}                                                                                                                    // | || [B.3] FN_AAE    ||
/**
 * Evaluates [`AdocLeafStatus`] for `adoc::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward seals and `adoc_self_audit()` hold cleanly.
 *
 * # Returns
 * - [`AdocLeafStatus::Halt`] (`-2`) if lower seals fail or `rev != 5`.
 * - [`AdocLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`AdocLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_adoc_verify_status(rev: u32, ready: bool) -> AdocLeafStatus {                                      // | || [B.3] FN_EV     ||
    if ADOC_TYPES_SEALED != 1 || ADOC_SCAN_SEALED != 1 || rev != ADOC_VERIFY_INTERFACE_REV {                         // | || [B.3] EV_H0     ||
        AdocLeafStatus::Halt                                                                                         // | || [B.3] EV_H1     ||
    } else if !ready { AdocLeafStatus::Rollback }                                                                    // | || [B.3] EV_R      ||
    else { AdocLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Catches broken AsciiDoc links, unclosed fences, and compiler warnings clearly.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Translates `AdocScanOutcome` onto `DIAG_LANG_ADOC_*` tickets, checks local       : || [B.4] INTERMED  ||
// ||   :   links/xrefs, and dispatches Rung 6 5-Block checks while preserving every legacy public entrypoint verbatim. : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `ADOC_TYPES_SEALED == 1 && ADOC_SCAN_SEALED == 1` ahead of Block 4 self-audit and 16B Proof Sheet.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | AsciiDoc Verify 4x4 Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking `ADOC_TYPES_SEALED`, `SCAN` & PODs.          | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `adoc_self_audit()` verifying implicit doc, unclosed fence & heading catch.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `adoc_verify_triad_gate(rev)` + `DAR_MAP` escalation ledger (`0701..0704`).  | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): All migrated AsciiDoc unit tests + coded DAR & `0x04` baton commit.          | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `adoc_verify_proof_sheet()` (1x eval -> `0x04` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ADOC_TYPES_SEALED == 1`, `ADOC_SCAN_SEALED == 1`, Rev 5, baton `0x04` & 12B/16B PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower AsciiDoc seal, DAR code, or POD size drifts.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at compile time.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seals, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time AsciiDoc Verify Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ADOC_TYPES_SEALED == 1 && ADOC_SCAN_SEALED == 1);                                            // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(ADOC_VERIFY_INTERFACE_REV == 5 && ADOC_VERIFY_BATON_BIT == 0x04);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!ADOC_VERIFY_MODULE_ID.is_empty());                                                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_ADOC_HEADER_OR_SEAM.subcode == 701);                                               // ==| || [A.1] D701_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D702_0    ||
    DIAG_LANG_ADOC_BORDER_OR_LINK.subcode == 702                                                                     // | || [A.1] D702_1    ||
        && DIAG_LANG_ADOC_TOOL_RENDER.subcode == 703                                                                 // | || [A.1] D703_1    ||
        && DIAG_LANG_ADOC_SELF_AUDIT_HALT.subcode == 704,                                                            // | || [A.1] D704_1    ||
);                                                                                                                 // ==| || [A.1] D704_E    ||
const _: () = assert!(core::mem::size_of::<AdocVerifyFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AdocVerifyProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies implicit AsciiDoc approval and unclosed fence + exposed heading rejection in memory.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves canonical `adoc_self_audit()` exported verbatim by `adoc/mod.rs`.                         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `audit_adoc_content(..., false, ...)` on nominal and fault-injected fixtures without disk I/O. | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public In-Memory `adoc_self_audit` Probe ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `adoc_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes fast O(1) pure-memory self-checks for the AsciiDoc auditor.
 *
 * Verifies nominal implicit 5-Block acceptance (`run_compiler = false`) plus fault inversion
 * on unclosed `----` delimiters and exposed `== Block N` headings.
 *
 * # Arguments
 * None (evaluates compiled AsciiDoc verifier rules strictly in memory).
 *
 * # Returns
 * `Ok(())` when clean docs proceed and unclosed fences / exposed headings roll back.
 *
 * # Errors
 * Returns a static diagnostic reason if valid docs fail or broken fixtures pass.
 *
 * # Panics & Invariants
 * Never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * - Exercises `[E-LANG-0701]` and escalates failure under `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn adoc_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] FN_SA     ||
    let valid_doc = concat!(                                                                                         // | || [A.2] SA_V0     ||
        "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                            // | || [A.2] SA_V1     ||
        "= Probe Title\n\n== Purpose\n\nPlain body.\n",                                                              // | || [A.2] SA_V2     ||
    );                                                                                                               // | || [A.2] SA_VE     ||
    let mut ok_report = CheckReport::default();                                                                      // | || [A.2] SA_RO     ||
    let p_ok = Path::new("adoc.probe.ok.adoc");                                                                      // | || [A.2] SA_P1     ||
    audit_adoc_content(p_ok, valid_doc.as_bytes(), false, &mut ok_report);                                           // | || [A.2] SA_CO     ||
    if ok_report.verdict() != T4Verdict::Proceed {                                                                   // | || [A.2] SA_E10    ||
        return Err("adoc self-audit failed: valid implicit document rejected");                                      // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let unclosed = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n----\nx\n";                        // | || [A.2] SA_UC     ||
    let mut fence_report = CheckReport::default();                                                                   // | || [A.2] SA_RF     ||
    let p_fence = Path::new("adoc.probe.fence.adoc");                                                                // | || [A.2] SA_P2     ||
    audit_adoc_content(p_fence, unclosed.as_bytes(), false, &mut fence_report);                                      // | || [A.2] SA_CF     ||
    if fence_report.verdict() != T4Verdict::Rollback {                                                               // | || [A.2] SA_E20    ||
        return Err("adoc self-audit failed: unclosed listing fence escaped");                                        // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    let exposed = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n== Block 2\n";                      // | || [A.2] SA_EX0    ||
    let mut head_report = CheckReport::default();                                                                    // | || [A.2] SA_RH     ||
    let p_head = Path::new("adoc.probe.heading.adoc");                                                               // | || [A.2] SA_P3     ||
    audit_adoc_content(p_head, exposed.as_bytes(), false, &mut head_report);                                         // | || [A.2] SA_CH     ||
    if head_report.verdict() != T4Verdict::Rollback {                                                                // | || [A.2] SA_E30    ||
        return Err("adoc self-audit failed: exposed Block scaffold heading escaped");                                // | || [A.2] SA_E31    ||
    }                                                                                                                // | || [A.2] SA_E3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `adoc_verify_triad_gate(rev)` and pins the `DAR_MAP` for `DIAG_LANG_ADOC_*`.                   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `adoc_self_audit()` then `eval_adoc_verify_status(rev, true)`.                                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `adoc_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `adoc_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=adoc_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `adoc::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`AdocLeafStatus::Proceed`] when `adoc_self_audit()` passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0704 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn adoc_verify_triad_gate(rev: u32) -> AdocLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if adoc_self_audit().is_err() { return AdocLeafStatus::Halt; }                                                   // | || [A.3] TG_SA     ||
    eval_adoc_verify_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs all migrated AsciiDoc tests (implicit, fences, links, scaffolds, open-border & `0x04`).        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy AsciiDoc verification coverage plus coded `DIAG_LANG_ADOC_*` checks.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `adoc::verify` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying implicit AsciiDoc document & fenced links.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when links inside `----` listing blocks are ignored cleanly and verdict is `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if a clean implicit document triggers rollback.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` with zero `DIAG_LANG_ADOC_*` errors.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_adoc_sec1_always_pass_implicit_doc() {                                                                   // | || [A.4] T1_FN     ||
        let doc = concat!(                                                                                           // | || [A.4] T1_D0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T1_D1     ||
            "= Clean Title\n\n== Purpose\n\n[source,text]\n----\n",                                                  // | || [A.4] T1_D2     ||
            "link:nonexistent_inside_fence.adoc[ok]\n----\n",                                                        // | || [A.4] T1_D3     ||
        );                                                                                                           // | || [A.4] T1_DE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_RP     ||
        audit_adoc_content(Path::new("clean.adoc"), doc.as_bytes(), false, &mut r);                                  // | || [A.4] T1_CL     ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T1_A1     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test catching unclosed fences, missing links & xrefs.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when unclosed `----`/`....` emit `E-LANG-0701` and broken links/xrefs emit `0702`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if any injected fault escapes.
     *
     * # Diagnostic & DAR Codes
     * Asserts `DIAG_LANG_ADOC_HEADER_OR_SEAM` (`0701`) and `DIAG_LANG_ADOC_BORDER_OR_LINK`
     * (`0702`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_adoc_sec2_never_fail_catches_unclosed_fences_and_links() {                                               // | || [A.4] T2_FN     ||
        let broken = concat!(                                                                                        // | || [A.4] T2_B0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T2_B1     ||
            "----\nlink:missing_outside_check.adoc[broken]\n",                                                       // | || [A.4] T2_B2     ||
        );                                                                                                           // | || [A.4] T2_BE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2_R1     ||
        audit_adoc_content(Path::new("broken.adoc"), broken.as_bytes(), false, &mut r);                              // | || [A.4] T2_C1     ||
        assert!(r.error_count() >= 1);                                                                               // | || [A.4] T2_A1     ||
        assert!(r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ADOC_HEADER_OR_SEAM)));                        // | || [A.4] T2_A1C    ||
        let missing_link = concat!(                                                                                  // | || [A.4] T2_L0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T2_L1     ||
            "See link:definitely_missing_target.adoc[here].\n",                                                      // | || [A.4] T2_L2     ||
        );                                                                                                           // | || [A.4] T2_LE     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_adoc_content(Path::new("link.adoc"), missing_link.as_bytes(), false, &mut r2);                         // | || [A.4] T2_C2     ||
        assert_eq!(r2.error_count(), 1);                                                                             // | || [A.4] T2_A2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_ADOC_BORDER_OR_LINK)));                       // | || [A.4] T2_A2C    ||
        let missing_xref = concat!(                                                                                  // | || [A.4] T2_X0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T2_X1     ||
            "See xref:missing_sibling.adoc#sec[here] and <<local-sec>>.\n",                                          // | || [A.4] T2_X2     ||
        );                                                                                                           // | || [A.4] T2_XE     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        audit_adoc_content(Path::new("xref.adoc"), missing_xref.as_bytes(), false, &mut r3);                         // | || [A.4] T2_C3     ||
        assert_eq!(r3.error_count(), 1);                                                                             // | || [A.4] T2_A3     ||
        let lit = concat!(                                                                                           // | || [A.4] T2_T0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T2_T1     ||
            "....\nlink:not_checked_inside_literal.adoc[ok]\n",                                                      // | || [A.4] T2_T2     ||
        );                                                                                                           // | || [A.4] T2_TE     ||
        let mut r4 = CheckReport::default();                                                                         // | || [A.4] T2_R4     ||
        audit_adoc_content(Path::new("lit.adoc"), lit.as_bytes(), false, &mut r4);                                   // | || [A.4] T2_C4     ||
        assert!(r4.issues.iter().any(|i| i.message.contains("Unclosed AsciiDoc literal")));                          // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test rejecting exposed scaffold headings & shielding `//`/bt.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when exposed `== Block 2` rolls back while comments, backticks, and literals proceed.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on scaffold or backtick shield drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0701]` scaffold enforcement and `[E-LANG-0702]` precision.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_adoc_sec3_invariants_rejects_scaffold_heading() {                                                        // | || [A.4] T3_FN     ||
        let bad_head =                                                                                               // | || [A.4] T3_B0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n== Block 2 (Opening)\n";                  // | || [A.4] T3_B1     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3_R1     ||
        audit_adoc_content(Path::new("h.adoc"), bad_head.as_bytes(), false, &mut r);                                 // | || [A.4] T3_C1     ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T3_A1     ||
        let mut r_skip = CheckReport::default();                                                                     // | || [A.4] T3_R2     ||
        let cmt_bt = concat!(                                                                                        // | || [A.4] T3_S0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                        // | || [A.4] T3_S1     ||
            "// HOW : Example link:path/file.rs[f] in single-line comment\n",                                        // | || [A.4] T3_S2     ||
            "Inline `link:path/file.rs[bt]` and xref:same-file-anchor[ok].\n",                                       // | || [A.4] T3_S3     ||
            "....\nlink:literal_example.rs[lit]\n....\n",                                                            // | || [A.4] T3_S4     ||
        );                                                                                                           // | || [A.4] T3_SE     ||
        audit_adoc_content(Path::new("skip.adoc"), cmt_bt.as_bytes(), false, &mut r_skip);                           // | || [A.4] T3_C2     ||
        assert_eq!(r_skip.verdict(), T4Verdict::Proceed, "{:?}", r_skip.issues);                                     // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying legacy/modern width ceilings, beams & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when legacy/modern widths, side-wall rejection, open beams, Proof Sheet & `0x04` pass.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on width, open-border, or Commit Law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0701]` width walls and `+1:PROCEED` `0x04` baton release.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_adoc_sec4_emergence_width_open_borders_and_proof_commit() {                                              // | || [A.4] T4_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T4_RL     ||
        let over = format!(                                                                                          // | || [A.4] T4_OV0    ||
            "////\nBLOCK 1:\n{}\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                    // | || [A.4] T4_OV1    ||
            "x".repeat(crate::core::LEGACY_ADOC_MAX_LINE_COLS + 1),                                                  // | || [A.4] T4_OV2    ||
        );                                                                                                           // | || [A.4] T4_OVE    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T4_R1     ||
        audit_adoc_content(Path::new("wall.adoc"), over.as_bytes(), false, &mut r);                                  // | || [A.4] T4_C1     ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T4_A1     ||
        let mb1 = concat!(                                                                                           // | || [A.4] T4_M0     ||
            "// ===[ BLOCK 1: METADATA ]=================================================",                          // | || [A.4] T4_M1     ||
            " tag::block-1-metadata[]\n",                                                                            // | || [A.4] T4_M2     ||
        );                                                                                                           // | || [A.4] T4_ME     ||
        let m_over = format!(                                                                                        // | || [A.4] T4_MO0    ||
            "{mb1}{}\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                         // | || [A.4] T4_MO1    ||
            "x".repeat(rules.adoc_max_line_cols + 1),                                                                // | || [A.4] T4_MO2    ||
        );                                                                                                           // | || [A.4] T4_MOE    ||
        let mut rm = CheckReport::default();                                                                         // | || [A.4] T4_RM     ||
        audit_adoc_content(Path::new("modern_over.adoc"), m_over.as_bytes(), false, &mut rm);                        // | || [A.4] T4_CM     ||
        assert_eq!(rm.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T4_A2     ||
        let beam = "=".repeat(crate::core::SOVEREIGN_VAULT_COLS);                                                    // | || [A.4] T4_BM     ||
        let bad_w = format!(                                                                                         // | || [A.4] T4_BW0    ||
            concat!(                                                                                                 // | || [A.4] T4_BW1    ||
                "////\n{}\nBLOCK 1:\n|| illegal side wall ||\n{}\n////\n",                                           // | || [A.4] T4_BW2    ||
                "////\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",                                              // | || [A.4] T4_BW3    ||
            ),                                                                                                       // | || [A.4] T4_BW4    ||
            beam, beam,                                                                                              // | || [A.4] T4_BW5    ||
        );                                                                                                           // | || [A.4] T4_BWE    ||
        let mut rw = CheckReport::default();                                                                         // | || [A.4] T4_RW     ||
        audit_adoc_content(Path::new("open_bad_wall.adoc"), bad_w.as_bytes(), false, &mut rw);                       // | || [A.4] T4_CW     ||
        assert_eq!(rw.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T4_A3     ||
        assert!(rw.issues.iter().any(|i| i.message.contains("side walls")));                                         // | || [A.4] T4_A4     ||
        let prose_300 = format!(                                                                                     // | || [A.4] T4_P0     ||
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n= Open Guide\n\n{}\n",                    // | || [A.4] T4_P1     ||
            "word ".repeat(60),                                                                                      // | || [A.4] T4_P2     ||
        );                                                                                                           // | || [A.4] T4_PE     ||
        let mut rok = CheckReport::default();                                                                        // | || [A.4] T4_RO     ||
        audit_adoc_content(Path::new("open_long.adoc"), prose_300.as_bytes(), false, &mut rok);                      // | || [A.4] T4_CO     ||
        assert_eq!(rok.verdict(), T4Verdict::Proceed, "{:?}", rok.issues);                                           // | || [A.4] T4_A5     ||
        assert!(adoc_self_audit().is_ok());                                                                          // | || [A.4] T4_SA     ||
        let ps = adoc_verify_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = adoc_verify_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_adoc_verify_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_adoc_verify_baton(&card), Ok(ADOC_VERIFY_BATON_BIT));                                      // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AdocVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `adoc/mod.rs` verify `adoc::verify` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `adoc_verify_flight_card` and `is_adoc_verify_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `adoc_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `adoc::verify` criteria once (`1x`) and synthesizes a 16-byte [`AdocVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`adoc_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`AdocVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 704` (`[E-LANG-0704 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn adoc_verify_proof_sheet() -> AdocVerifyProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if ADOC_TYPES_SEALED == 1 && ADOC_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && ADOC_VERIFY_INTERFACE_REV == 5                                                                            // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if adoc_self_audit().is_ok() { 1 } else { -2 };                                                     // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_adoc_verify_status(ADOC_VERIFY_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && ADOC_VERIFY_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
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
        (ADOC_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    AdocVerifyProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every AsciiDoc fence, link & open-border check works honestly before launch.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `adoc_self_audit`, 4 tests & 16B Proof Sheet.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc verify leaf (`0x04`) `rust_audit.lib` bench releasing  : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `adoc_verify_flight_card` & `is_adoc_verify_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_adoc_verify_rail` & `project_adoc_verify_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `ADOC_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_adoc_verify` & `commit_adoc_verify_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `AdocVerifyFlightCard` via 1x `adoc_verify_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `adoc_verify_flight_card` & `is_adoc_verify_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`AdocVerifyFlightCard`] by evaluating [`adoc_verify_proof_sheet`]
 * once.
 *
 * # Arguments
 * None (evaluates Block 4 `adoc_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`AdocVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 704` (`[E-LANG-0704 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn adoc_verify_flight_card() -> AdocVerifyFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = adoc_verify_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    AdocVerifyFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { ADOC_VERIFY_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `adoc::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `adoc_verify_proof_sheet()` once).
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
pub fn is_adoc_verify_ready() -> bool { adoc_verify_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AdocVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B AsciiDoc verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_adoc_verify_rail` & `project_adoc_verify_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`AdocVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocVerifyFlightCard`].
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
pub const fn project_adoc_verify_rail(card: &AdocVerifyFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`AdocVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocVerifyFlightCard`].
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
pub const fn project_adoc_verify_tryte5(card: &AdocVerifyFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `ADOC_VERIFY_SEALED = 1` consumed by `adoc/mod.rs`.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `adoc/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `adoc/mod.rs` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `ADOC_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `adoc::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify `audit_adoc_*`, tool probes, and 12B/16B
 * PODs; read by `adoc/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-0704 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const ADOC_VERIFY_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `ADOC_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_adoc_verify` pure predicate gating `commit_adoc_verify_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_adoc_verify` & `commit_adoc_verify_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_adoc_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0704 | Tryte5 243/0xF3 Halt]` in [`commit_adoc_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_adoc_verify(card: &AdocVerifyFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    ADOC_VERIFY_SEALED == 1 && card.baton_mask == ADOC_VERIFY_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_adoc_verify`] before releasing `ADOC_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`AdocVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(ADOC_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0704")` whenever [`can_commit_adoc_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0704 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_ADOC_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_adoc_verify_baton(card: &AdocVerifyFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_adoc_verify(card) { Ok(ADOC_VERIFY_BATON_BIT) } else { Err("E-LANG-0704") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes AsciiDoc proofreading & PDF render checks cleanly under structured DAR tickets. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_adoc_*`, `probe_adoc_tools`, `adoc_self_audit` & `0x04` seal.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B AsciiDoc verify (`0x04`) leaf closing with 12B/16B PODs & seal. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : AsciiDoc verifier, link checks & self-audit clear `0x04` baton cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Optional tool probe resting calmly at `0:AWAIT` when CLI is absent.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Document width, border, link, or render fault emitted as `E-LANG-0701..03`.: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-0704`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Deuteronomy 4:37 (open:WEB) [C20.182[+-+-+]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Because he loved your fathers, therefore he chose their seed after them, and brought you out with his      : || [C.5] 3RD_TXT   ||
// ||   :    presence, with his great power, out of Egypt;"                                                             : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
