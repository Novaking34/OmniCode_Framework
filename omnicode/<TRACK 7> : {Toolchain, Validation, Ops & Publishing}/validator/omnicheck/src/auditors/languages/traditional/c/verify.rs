// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B C/C++ Auditor Verify Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/c/verify.rs                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.c.verify                      | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.c                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0001`) - C/C++ Policy Verifier, DAR Emitter & Block-Unit Auditor (`0x04`)    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B C/C++ Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Enforce C/C++ Guards, Freestanding Rules, Option A Framing & Emit Coded `DIAG_LANG_C_*` Tickets  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B C Verify Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit C/C++ audit + `c_self_audit()` in-memory fixture gate             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=Track 0 Bedrock Suite     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: c/mod.rs | below: c/types.rs + c/scan.rs + Rungs 1..6 (`0x007F`) | out: c/mod.rs         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_LANG_C_0101..0104` tickets while keeping classic fixtures warning-clean.    | || [M.6] INVAR 2   ||
// || |                3. Enforces `ALLOC_ZERO_HEAP`, include guards, `extern "C"`, and zero `\` in Option A headers.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:35                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And he brought me to the north gate, and measured it according to these measures;"                         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 42:17                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He measured on the north side five hundred reeds with the measuring reed round about."                     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C88.128[00+-+]] (Ezekiel 40:35) | [C88.185[+-+0+]] (Ezekiel 42:17) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every C/C++ gate is verified against exact freestanding measures before admitting silicon code : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a941c59fe45783de2dde1a72:2af9607124860fd17dc8bde1bebf7e651d57258b28c8bc36      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns raw C/C++ scan observations into clear pass/fail verdicts and step-by-step     : || [M.8] HUMAN     ||
// ||   :     repair hints for include guards, freestanding headers, and Option A header framing.                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_c_content_with_rules`, `audit_c_file_with_rules`,            : || [M.8] INTERMED  ||
// ||   :     `audit_c_block_unit_with_rules`, and `c_self_audit()` backed by `DIAG_LANG_C_0101..0104` DAR tickets.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B C verify leaf (`0x04`) completing the 3-leaf capsule DAG      : || [M.8] ENGINE    ||
// ||   :     (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, C/C++ verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C/C++ Policy Verifier Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C Verify Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B C/C++ verifier leaf (`0x04`) emitting coded `DIAG_LANG_C_*` diagnostics.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_LANG_C_0101..0104` emission.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `c::types` (`0x01`), `c::scan` (`0x02`) & Rung 1..6 blocks.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x04` & canonical `C_VERIFY_MODULE_ID`.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `CVerifyFlightCard` & 16B `CVerifyProofSheet` `#[repr(C)]` PODs. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B C/C++ verifier leaf (`0x04`), coded DAR emission & 5-Block framework dispatch.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates policy grading and `CheckReport` mutation cleanly in one downward leaf.                | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` header before `// | ||` rail (`<= 96` cols, zero rail pollution).      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Module Header & C/C++ Verifier Codes ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B (`0x0001`) C/C++ policy verifier, 5-Block dispatcher, and coded DAR ticket emitter.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]`: Missing header guard or C/C++ subclass drift.
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Hosted libc include or bedrock heap alloc call.
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]`: Missing extern-C, `using namespace`, or doc drift.
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`: Verifier self-audit or Proof Sheet failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Checks `.h`, `.c`, `.hpp`, and `.cpp` files against OmniCode's safety and framing rules and
 * prints clear, coded error messages with exact line numbers when anything needs repair.
 *
 * # For Systems Programmers & Crate Architects
 * Leaf `0x04` strictly downward over `c::types` (`0x01`), `c::scan` (`0x02`), and Rungs `1..6`
 * (`0x007F`), preserving 100% of whole-file, block-unit, and zero-byte header stub semantics.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Rung 1..6 framework auditors plus `c::types` (`0x01`) and `c::scan` (`0x02`).                | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees strict downward execution with zero upward calls into `c::mod`, `track`, or `cli`.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports across `core`, `rules`, `auditors::framework`, and `super::{types, scan}`.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Rules, Rung-6 Framework & Lower C Leaves ] - - - - - - - - - - - - - - - - - - - - - | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_B4    ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_B3    ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_B5    ||
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};                                            // | || [O.2] USE_B1    ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_B2    ||
use crate::core::{                                                                                                   // | || [O.2] USE_COR0  ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                  // | || [O.2] USE_COR1  ||
};                                                                                                                   // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::scan::{C_SCAN_SEALED, scan_c_option_a_docstrings, scan_c_source};                                         // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    C_TYPES_SEALED, CDocIssueKind, CLeafStatus, CSourceFlavor, DIAG_LANG_C_DOCSTRING_DRIFT,                          // | || [O.2] USE_TY1   ||
    DIAG_LANG_C_FORBIDDEN_CONSTRUCT, DIAG_LANG_C_HEADER_GUARD, Tryte5Trunk,                                          // | || [O.2] USE_TY2   ||
    classify_c_source_flavor, is_c_any_header,                                                                       // | || [O.2] USE_TY3   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and canonical `C_VERIFY_MODULE_ID`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies verifier leaf identity and baton bit for `c/mod.rs` 3-leaf rollup (`0x07`).               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `C_TYPES_SEALED` and `C_SCAN_SEALED`.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton 0x04 & Canonical Verify Module ID ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * C/C++ verifier leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts verifier leaf.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const C_VERIFY_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::c::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` rolled by `c/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bit blocks capsule baton.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const C_VERIFY_BATON_BIT: u32 = 0x04;                                                                          // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identity constant for `c::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `c/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const C_VERIFY_MODULE_ID: &str =                                                                                 // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.c.verify";                                 // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C Verifier Flight Card & Proof Sheet POD Ontology | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines fixed 12B `CVerifyFlightCard` and 16B `CVerifyProofSheet` `#[repr(C)]` PODs.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) zero-heap proof telemetry consumed 1x by `c/mod.rs` capsule rollup.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier Leaf 12B Flight Card & 16B Proof Sheet Records ([STD]) ]---------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `CVerifyFlightCard` (12B) & `CVerifyProofSheet` (16B) ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `c::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `104` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * `reserved == 0` enforced by Block 5 Commit Law.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CVerifyFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `104` on self-audit halt).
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
     * Leaf ordinal inside the C capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `c::verify` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `104` (`E-LANG-0104`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 4 `A.5` and rolled by `c/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 104`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CVerifyProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `104` (`E-LANG-0104`).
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
     * Section 3 coded-DAR & template gate verdict (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Turns C/C++ scanner findings into clear pass/fail verdicts and coded repair messages.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Combines `c::scan` observations, Rung 6 5-Block auditors, and coded              : || [O.5] INTERMED  ||
// ||   :   `DIAG_LANG_C_0101..0104` reporting cleanly inside `audit_c_content_scoped()`.                               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C verify leaf (`0x04`) completing the 3-leaf capsule DAG        : || [O.5] ENGINE    ||
// ||   :   (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | C/C++ Policy Grading & Coded DAR Emitter  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Option A Docs | [B.2] Scoped C Audit | [B.3] Wrappers & Gate | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Option A Doc Emitter: `audit_c_option_a_docstrings` emits `W-LANG-0103` tickets.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Scoped Policy Engine: `audit_c_content_scoped` grades guards, allocs & 5-Blocks.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Public Wrappers/Gate: `audit_c_content_with_rules`, `audit_c_content` & status.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Coded C/C++ verifier boundary + `@body_contract`.            | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Option A C/C++ Docstring Advisory Emitter | Z=0 DOC_AUDIT ]-----------------------------------+ || [B.1] DOC_AUDIT ||
// || | DOC: WHAT - Emits coded `W-LANG-0103` warnings for Option A rail-polluted, stacked, detached or missing docs.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact compiler-hoverable Doxygen/clangd warnings expected by C template unit tests.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Consumes `scan_c_option_a_docstrings` and maps each `CDocIssueKind` to `push_coded_warn`.           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Option A Docstring Diagnostic Emitter ([MIN/REQ]) ]------------------------------------------------ | || [B.1.1] DOC_EM  ||
// || | - - [ Group B.1.1.a: `audit_c_option_a_docstrings` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Emits coded Option A (`143`-col) C/C++ docstring hygiene advisories onto `report`.
 *
 * # Arguments
 * - `path`: Audited C or C++ file path attributed on emitted warnings.
 * - `text`: Full UTF-8 C/C++ text buffer.
 * - `rules`: Active [`RuleSet`] governing Option A vault width and AST docstring markers.
 * - `report`: Mutable [`CheckReport`] receiving `[W-LANG-0103]` advisories.
 *
 * # Returns
 * `()` after recording any Option A docstring advisories found by `c::scan`.
 *
 * # Panics & Invariants
 * No-ops cleanly on non-Option-A files; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]` (`DIAG_LANG_C_DOCSTRING_DRIFT`): Rail-polluted
 *   `///`/`//!`, consecutive block Doxygen docs, `#ifndef`-detached macro doc, or missing doc.
 */                                                                                                                  // | || [B.1] DOC_AOD   ||
pub fn audit_c_option_a_docstrings(                                                                                  // | || [B.1] FN_AOD    ||
    path: &Path, text: &str, rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.1] AOD_A1    ||
) {                                                                                                                  // | || [B.1] AOD_SIG   ||
    let (issues, missing_ast_doc) = scan_c_option_a_docstrings(text, rules);                                         // | || [B.1] AOD_SC    ||
    emit_c_option_a_doc_findings(path, &issues, missing_ast_doc, report);                                            // | || [B.1] AOD_EM    ||
}                                                                                                                    // | || [B.1] FN_AODE   ||
/**
 * Maps pre-scanned Option A C/C++ docstring findings onto coded `W-LANG-0103` warnings.
 *
 * # Arguments
 * - `path`: Target file path attributed on warnings.
 * - `issues`: Line-indexed [`CDocIssueKind`] observations from `c::scan`.
 * - `missing_ast_doc`: `true` when declarations exist with zero AST doc markers.
 * - `report`: Mutable [`CheckReport`] receiving coded warnings.
 *
 * # Returns
 * `()` after emitting one coded warning per finding.
 *
 * # Panics & Invariants
 * Preserves exact Doxygen/clangd diagnostic message wording across all four `CDocIssueKind` arms.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]` (`DIAG_LANG_C_DOCSTRING_DRIFT`).
 */                                                                                                                  // | || [B.1] DOC_EMH   ||
fn emit_c_option_a_doc_findings(                                                                                     // | || [B.1] FN_EMH    ||
    path: &Path, issues: &[(usize, CDocIssueKind)], missing_ast_doc: bool, report: &mut CheckReport,                 // | || [B.1] EMH_A1    ||
) {                                                                                                                  // | || [B.1] EMH_SIG   ||
    for &(line_no, kind) in issues {                                                                                 // | || [B.1] EMH_FOR   ||
        let msg = match kind {                                                                                       // | || [B.1] EMH_MT    ||
            CDocIssueKind::FramedLineDoc => concat!(                                                                 // | || [B.1] EMH_K1A   ||
                "Option A framed `///`/`//!` docstring ingests trailing `// | ||` rail into ",                       // | || [B.1] EMH_K1B   ||
                "Doxygen/clangd hover; close with `/** ... */` before the rail",                                     // | || [B.1] EMH_K1C   ||
            ),                                                                                                       // | || [B.1] EMH_K1E   ||
            CDocIssueKind::ConsecutiveMultiJavadoc => concat!(                                                       // | || [B.1] EMH_K2A   ||
                "Consecutive Option A `/** ... */` blocks separated by `// | ||` rails drop ",                       // | || [B.1] EMH_K2B   ||
                "earlier lines in Clang/clangd hover; merge into one multi-line `/** ... */` ",                      // | || [B.1] EMH_K2C   ||
                "window per declaration",                                                                            // | || [B.1] EMH_K2D   ||
            ),                                                                                                       // | || [B.1] EMH_K2E   ||
            CDocIssueKind::ConsecutiveSingleJavadoc => concat!(                                                      // | || [B.1] EMH_K3A   ||
                "Consecutive Option A `/** ... */` lines separated by `// | ||` rails drop ",                        // | || [B.1] EMH_K3B   ||
                "earlier lines in Clang/clangd hover; use room `DOC:` comments plus a single ",                      // | || [B.1] EMH_K3C   ||
                "closed `/** ... */` per declaration",                                                               // | || [B.1] EMH_K3D   ||
            ),                                                                                                       // | || [B.1] EMH_K3E   ||
            CDocIssueKind::DetachedMacroDoc => concat!(                                                              // | || [B.1] EMH_K4A   ||
                "Docstring placed outside `#ifndef` detaches from `#define` in ",                                    // | || [B.1] EMH_K4B   ||
                "Doxygen/clangd; place `/** ... */` inside `#ifndef` directly above `#define`",                      // | || [B.1] EMH_K4C   ||
            ),                                                                                                       // | || [B.1] EMH_K4E   ||
        };                                                                                                           // | || [B.1] EMH_MTE   ||
        report.push_coded_warn(path, Some(line_no), DIAG_LANG_C_DOCSTRING_DRIFT, msg);                               // | || [B.1] EMH_PW    ||
    }                                                                                                                // | || [B.1] EMH_EFOR  ||
    if missing_ast_doc {                                                                                             // | || [B.1] EMH_MS0   ||
        report.push_coded_warn(                                                                                      // | || [B.1] EMH_MS1   ||
            path, None, DIAG_LANG_C_DOCSTRING_DRIFT,                                                                 // | || [B.1] EMH_MS2   ||
            concat!(                                                                                                 // | || [B.1] EMH_MS3A  ||
                "Option A C/C++ file has code declarations but no real AST docstrings (`/**`, ",                     // | || [B.1] EMH_MS3B  ||
                "`/*!`, or `/**<`); Block 1 `@role` is not hoverable code documentation",                            // | || [B.1] EMH_MS3C  ||
            ),                                                                                                       // | || [B.1] EMH_MS3E  ||
        );                                                                                                           // | || [B.1] EMH_MS4   ||
    }                                                                                                                // | || [B.1] EMH_MSE   ||
}                                                                                                                    // | || [B.1] FN_EMHE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Scoped C/C++ Content Policy Verifier | Z=0 VERIFIER ]-------------------------------+ || [B.2] VERIFIER  ||
// || | DOC: WHAT - Runs hygiene, `c::scan`, coded DAR emission, 5-Block framework dispatch & telemetry trace.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of whole-file, block-unit, and zero-byte staged header semantics with DAR codes.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Consumes `CScanOutcome` cleanly and forwards scoped Blocks `1..5` to Rung 6 framework auditors.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Scoped C/C++ Content Auditor ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] AUDIT   ||
// || | - - [ Group B.2.1.a: `audit_c_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] B.2.1.a   ||
/**
 * Audits C/C++ `.h`, `.hpp`, `.c`, and `.cpp` files with explicit [`ScopeMode`] and [`RuleSet`].
 *
 * # Arguments
 * - `path`: Audited C or C++ file path (drives header vs source and bedrock layer detection).
 * - `raw`: Raw file bytes to inspect for UTF-8, ASCII, columns, guards, and 5-Block framing.
 * - `rules`: Active [`RuleSet`] governing zero-heap layers, forbidden symbols & column ceilings.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] receiving coded errors, warnings, and `[c-src]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR diagnostics.
 *
 * # Panics & Invariants
 * Zero-byte staged `.h`/`.hpp` headers emit a `[c-stub]` `0:AWAIT` trace and return cleanly.
 * Never panics on non-UTF-8 or malformed inputs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]`: Missing header guard or C/C++ subclass drift.
 * - `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`: Bedrock hosted `#include` or heap allocation.
 * - `[W-LANG-0103 | Tryte5 245/0xF5 Await]`: Missing extern-C, `using namespace`, or doc drift.
 */                                                                                                                  // | || [B.2] DOC_ACS   ||
pub fn audit_c_content_scoped(                                                                                       // | || [B.2] FN_ACS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] ACS_A1    ||
) {                                                                                                                  // | || [B.2] ACS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.2] ACS_CNT   ||
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");                                               // | || [B.2] ACS_EXT   ||
    let flavor = classify_c_source_flavor(path);                                                                     // | || [B.2] ACS_FLV   ||
    let is_c_header = flavor == CSourceFlavor::CHeader;                                                              // | || [B.2] ACS_CH    ||
    let is_any_header = is_c_any_header(flavor);                                                                     // | || [B.2] ACS_AH    ||
    if raw.is_empty() && is_any_header {                                                                             // | || [B.2] ACS_ST0   ||
        report.push_trace("c-stub", path, "0:AWAIT staged 0-byte placeholder header skipped");                       // | || [B.2] ACS_ST1   ||
        return;                                                                                                      // | || [B.2] ACS_ST2   ||
    }                                                                                                                // | || [B.2] ACS_STE   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] ACS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.2] ACS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.2] ACS_HYG   ||
        return;                                                                                                      // | || [B.2] ACS_HYGR  ||
    };                                                                                                               // | || [B.2] ACS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.2] ACS_SC1   ||
    let outcome = scan_c_source(path, &text, rules);                                                                 // | || [B.2] ACS_OUT   ||
    for (line_no, forbidden) in &outcome.forbidden_includes {                                                        // | || [B.2] ACS_FI0   ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_FI1   ||
            path, Some(*line_no), DIAG_LANG_C_FORBIDDEN_CONSTRUCT,                                                   // | || [B.2] ACS_FI2   ||
            format!("Bedrock C forbids hosted header '{forbidden}'"),                                                // | || [B.2] ACS_FI3   ||
        );                                                                                                           // | || [B.2] ACS_FI4   ||
    }                                                                                                                // | || [B.2] ACS_FIE   ||
    for (line_no, alloc) in &outcome.forbidden_allocs {                                                              // | || [B.2] ACS_FA0   ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_FA1   ||
            path, Some(*line_no), DIAG_LANG_C_FORBIDDEN_CONSTRUCT,                                                   // | || [B.2] ACS_FA2   ||
            format!("Bedrock C violates ALLOC_ZERO_HEAP via '{alloc}(...)'"),                                        // | || [B.2] ACS_FA3   ||
        );                                                                                                           // | || [B.2] ACS_FA4   ||
    }                                                                                                                // | || [B.2] ACS_FAE   ||
    if is_any_header && scope.has_block(2)                                                                           // | || [B.2] ACS_HG0   ||
        && !((outcome.saw_ifndef && outcome.saw_define) || outcome.saw_pragma_once)                                  // | || [B.2] ACS_HG1   ||
    {                                                                                                                // | || [B.2] ACS_HG2   ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_HG3   ||
            path, None, DIAG_LANG_C_HEADER_GUARD,                                                                    // | || [B.2] ACS_HG4   ||
            "Header missing include guard (#ifndef/#define or #pragma once)",                                        // | || [B.2] ACS_HG5   ||
        );                                                                                                           // | || [B.2] ACS_HG6   ||
    }                                                                                                                // | || [B.2] ACS_HGE   ||
    if is_c_header && (scope.has_block(2) || scope.has_block(5)) && !outcome.saw_cpp_guard {                         // | || [B.2] ACS_CG0   ||
        report.push_coded_warn(                                                                                      // | || [B.2] ACS_CG1   ||
            path, None, DIAG_LANG_C_DOCSTRING_DRIFT,                                                                 // | || [B.2] ACS_CG2   ||
            "Header missing #ifdef __cplusplus extern \"C\" polyglot guard",                                         // | || [B.2] ACS_CG3   ||
        );                                                                                                           // | || [B.2] ACS_CG4   ||
    }                                                                                                                // | || [B.2] ACS_CGE   ||
    if let Some(line_no) = outcome.using_ns_line {                                                                   // | || [B.2] ACS_UN0   ||
        report.push_coded_warn(                                                                                      // | || [B.2] ACS_UN1   ||
            path, Some(line_no), DIAG_LANG_C_DOCSTRING_DRIFT,                                                        // | || [B.2] ACS_UN2   ||
            concat!(                                                                                                 // | || [B.2] ACS_UN3A  ||
                "C/C++ header pollutes consumer namespace via `using namespace`; ",                                  // | || [B.2] ACS_UN3B  ||
                "use qualified names",                                                                               // | || [B.2] ACS_UN3C  ||
            ),                                                                                                       // | || [B.2] ACS_UN3E  ||
        );                                                                                                           // | || [B.2] ACS_UN4   ||
    }                                                                                                                // | || [B.2] ACS_UNE   ||
    if !outcome.has_docs {                                                                                           // | || [B.2] ACS_ND0   ||
        report.push_coded_warn(                                                                                      // | || [B.2] ACS_ND1   ||
            path, None, DIAG_LANG_C_DOCSTRING_DRIFT,                                                                 // | || [B.2] ACS_ND2   ||
            "C/C++ source contains no doc markers (`/**`, `///`, or `@role`)",                                       // | || [B.2] ACS_ND3   ||
        );                                                                                                           // | || [B.2] ACS_ND4   ||
    }                                                                                                                // | || [B.2] ACS_NDE   ||
    emit_c_option_a_doc_findings(                                                                                    // | || [B.2] ACS_OA0   ||
        path, &outcome.option_a_doc_issues, outcome.missing_option_a_ast_doc, report,                                // | || [B.2] ACS_OA1   ||
    );                                                                                                               // | || [B.2] ACS_OAE   ||
    if scope.has_block(1) {                                                                                          // | || [B.2] ACS_B1    ||
        audit_metadata_scoped(path, &text, MetadataFileKind::C, rules, scope, report);                               // | || [B.2] ACS_B1C   ||
    }                                                                                                                // | || [B.2] ACS_B1E   ||
    if scope.has_block(2) {                                                                                          // | || [B.2] ACS_B2    ||
        audit_opening_scoped(path, &text, MetadataFileKind::C, rules, scope, report);                                // | || [B.2] ACS_B2C   ||
    }                                                                                                                // | || [B.2] ACS_B2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.2] ACS_B3    ||
        audit_body_scoped(path, &text, MetadataFileKind::C, rules, scope, report);                                   // | || [B.2] ACS_B3C   ||
    }                                                                                                                // | || [B.2] ACS_B3E   ||
    if scope.has_block(4) {                                                                                          // | || [B.2] ACS_B4    ||
        audit_audit_scoped(path, &text, MetadataFileKind::C, rules, scope, report);                                  // | || [B.2] ACS_B4C   ||
    }                                                                                                                // | || [B.2] ACS_B4E   ||
    if scope.has_block(5) {                                                                                          // | || [B.2] ACS_B5    ||
        audit_closing_scoped(path, &text, MetadataFileKind::C, rules, scope, report);                                // | || [B.2] ACS_B5C   ||
    }                                                                                                                // | || [B.2] ACS_B5E   ||
    if matches!(scope, AuditScope::WholeFile)                                                                        // | || [B.2] ACS_SM0   ||
        && let Some((first_blk, first_sub, blk, sub)) = outcome.subclass_mismatch                                    // | || [B.2] ACS_SM1   ||
    {                                                                                                                // | || [B.2] ACS_SM2   ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_SM3   ||
            path, None, DIAG_LANG_C_HEADER_GUARD,                                                                    // | || [B.2] ACS_SM4   ||
            format!(                                                                                                 // | || [B.2] ACS_SM5A  ||
                concat!(                                                                                             // | || [B.2] ACS_SM5B  ||
                    "Cross-block C/C++ subclass mismatch: Block {} declares ",                                       // | || [B.2] ACS_SM5C  ||
                    "'.{}' while Block {} declares '.{}'",                                                           // | || [B.2] ACS_SM5D  ||
                ),                                                                                                   // | || [B.2] ACS_SM5E  ||
                first_blk, first_sub, blk, sub,                                                                      // | || [B.2] ACS_SM5F  ||
            ),                                                                                                       // | || [B.2] ACS_SM5G  ||
        );                                                                                                           // | || [B.2] ACS_SM6   ||
    }                                                                                                                // | || [B.2] ACS_SME   ||
    let scope_tag = match scope {                                                                                    // | || [B.2] ACS_STG0  ||
        AuditScope::WholeFile => "whole",                                                                            // | || [B.2] ACS_STG1  ||
        AuditScope::BlockUnit { .. } => "block",                                                                     // | || [B.2] ACS_STG2  ||
    };                                                                                                               // | || [B.2] ACS_STGE  ||
    report.push_trace(                                                                                               // | || [B.2] ACS_TR0   ||
        "c-src", path,                                                                                               // | || [B.2] ACS_TR1   ||
        format!(                                                                                                     // | || [B.2] ACS_TR2   ||
            concat!(                                                                                                 // | || [B.2] ACS_TR3A  ||
                "{} lines; 5-Block, <={} cols, kind=.{}, scope={}, ",                                                // | || [B.2] ACS_TR3B  ||
                "mask=0x{:02X}, bedrock={}",                                                                         // | || [B.2] ACS_TR3C  ||
            ),                                                                                                       // | || [B.2] ACS_TR3D  ||
            text.lines().count(), rules.max_line_cols, ext, scope_tag, scope.present_mask(),                         // | || [B.2] ACS_TR4   ||
            outcome.is_bedrock,                                                                                      // | || [B.2] ACS_TR4B  ||
        ),                                                                                                           // | || [B.2] ACS_TR5   ||
    );                                                                                                               // | || [B.2] ACS_TRE   ||
}                                                                                                                    // | || [B.2] FN_ACSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Convenience Audit Wrappers & Leaf Status Gate | Z=0 WRAPPERS ]--------------------------------+ || [B.3] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_c_content_with_rules`, `audit_c_content`, and `eval_c_verify_status`.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures across CLI, `track`, and unit test suites.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly into `audit_c_content_scoped` with `ScopeMode::Auto`.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public C/C++ Audit Wrappers & Pure Verifier Status Gate ([STD]) ]---------------------------------- | || [B.3.1] WRP_FNS ||
// || | - - [ Group B.3.1.a: `audit_c_content_with_rules`, `audit_c_content` & `eval_c_verify_status` ] - - - - - - - - | || [GRP] B.3.1.a   ||
/**
 * Audits C/C++ `.h`, `.hpp`, `.c`, and `.cpp` files using a [`RuleSet`] and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target C or C++ file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing freestanding and 5-Block policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_c_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; scores standalone living templates in `BlockUnit` and sources in `WholeFile`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101]`, `[E-LANG-0102]`, and `[W-LANG-0103]` emitted via [`audit_c_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_ACR   ||
pub fn audit_c_content_with_rules(                                                                                   // | || [B.3] FN_ACR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.3] ACR_A1    ||
) {                                                                                                                  // | || [B.3] ACR_SIG   ||
    audit_c_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                               // | || [B.3] ACR_CALL  ||
}                                                                                                                    // | || [B.3] FN_ACRE   ||
/**
 * Audits C/C++ `.h`, `.hpp`, `.c`, and `.cpp` files using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Target C or C++ file path.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after loading `RuleSet::builtin_rev5()` and delegating to
 * [`audit_c_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure convenience entrypoint matching all Wing-7B sibling auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0101]`, `[E-LANG-0102]`, and `[W-LANG-0103]` emitted via [`audit_c_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AC    ||
pub fn audit_c_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                          // | || [B.3] FN_AC     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.3] AC_DEF    ||
    audit_c_content_with_rules(path, raw, &defaults, report);                                                        // | || [B.3] AC_CALL   ||
}                                                                                                                    // | || [B.3] FN_ACE    ||
/**
 * Evaluates [`CLeafStatus`] for `c::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `C_VERIFY_INTERFACE_REV == 5`).
 * - `ready`: `true` when `c_src_self_audit()` passes cleanly.
 *
 * # Returns
 * [`CLeafStatus::Halt`] on revision mismatch, [`CLeafStatus::Proceed`] when ready, else `Rollback`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on revision mismatch.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn eval_c_verify_status(rev: u32, ready: bool) -> CLeafStatus {                                            // | || [B.3] FN_EV     ||
    if rev != C_VERIFY_INTERFACE_REV { return CLeafStatus::Halt; }                                                   // | || [B.3] EV_HALT   ||
    if ready { CLeafStatus::Proceed } else { CLeafStatus::Rollback }                                               // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns C/C++ scan observations into clear pass/fail verdicts and coded repair messages. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Implements `audit_c_content_scoped`, `audit_c_content_with_rules`,               : || [B.4] INTERMED  ||
// ||   :   `audit_c_content`, and `audit_c_option_a_docstrings` backed by `DIAG_LANG_C_0101..0104`.                    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C verify leaf (`0x04`) completing the 3-leaf capsule DAG        : || [B.4] ENGINE    ||
// ||   :   (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | C Verify 4x4 Bench      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & C Verify 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Wing-7B C/C++ verify leaf (`0x04`) 4x4 proof bench, 24 C templates & DAR map.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `C_TYPES_SEALED`, `C_SCAN_SEALED` & PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `c_src_self_audit` probing valid `.h`, unguarded `.h` & bedrock `<stdlib.h>`.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `c_verify_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section suite covering 24 templates, 5 families, Option A docs & DAR codes.| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `c_verify_proof_sheet` (16B POD, 1x eval -> `0x04`).              | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x04) | 0:AWAIT (Standby) | -1:ROLLBACK (Policy fault) | NULL:HALT (E-LANG-0104).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `C_TYPES_SEALED == 1`, `C_SCAN_SEALED == 1`, Rev 5, baton `0x04`, ID & exact 12B/16B PODs.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers interlock `c::verify` downward over `c::types` and `c::scan`.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions verified on every build.                                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton Bit & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time C Verify Calipers ] - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.1.1.a   ||
const _: () = assert!(C_TYPES_SEALED == 1 && C_SCAN_SEALED == 1);                                                  // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(C_VERIFY_INTERFACE_REV == 5 && C_VERIFY_BATON_BIT == 0x04);                                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!C_VERIFY_MODULE_ID.is_empty());                                                             // ==| || [A.1] MID_PIN   ||
const _: () = assert!(DIAG_LANG_C_HEADER_GUARD.subcode == 101);                                                    // ==| || [A.1] DAR_PIN1  ||
const _: () = assert!(DIAG_LANG_C_FORBIDDEN_CONSTRUCT.subcode == 102);                                             // ==| || [A.1] DAR_PIN2  ||
const _: () = assert!(core::mem::size_of::<CVerifyFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CVerifyProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Internal C/C++ Policy Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies clean polyglot `.h`, unguarded `.h` rollback, and bedrock `<stdlib.h>` rejection.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies C/C++ verifier enforcement in O(1) before `c/mod.rs` or `auditors/mod.rs` proceeds.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory fixture checks preserving canonical `c_src_self_audit()` signature.                  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive C/C++ Verifier Self-Audit ([MIN/REQ]) ]-------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `c_src_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks for the C/C++ source structural auditor.
 *
 * # Arguments
 * None (evaluates 3 built-in polyglot, unguarded, and bedrock-leak C header/source fixtures).
 *
 * # Returns
 * `Ok(())` when clean guarded polyglot `.h` proceeds with 1 trace, unguarded `.h` triggers
 * `Rollback`, and bedrock `<stdlib.h>` triggers `Rollback` with coded DAR diagnostics.
 *
 * # Errors
 * Returns a static diagnostic string if C/C++ header or bedrock gates drift.
 *
 * # Panics & Invariants
 * Pure in-memory validation with zero disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Exercises `[E-LANG-0101]` (`HEADER_GUARD`), `[E-LANG-0102]` (`FORBIDDEN_CONSTRUCT`), and
 * escalates drift under `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn c_src_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    let valid_h = concat!(                                                                                           // | || [A.2] SA_VH0    ||
        "/*\nBLOCK 1:\n@role Probe\nBLOCK 2:\n*/\n",                                                                 // | || [A.2] SA_VH1    ||
        "#ifndef PROBE_H\n#define PROBE_H\n",                                                                        // | || [A.2] SA_VH2    ||
        "#ifdef __cplusplus\nextern \"C\" {\n#endif\n",                                                              // | || [A.2] SA_VH3    ||
        "/* BLOCK 3: */\nint probe_fn(void);\n",                                                                     // | || [A.2] SA_VH4    ||
        "#ifdef __cplusplus\n}\n#endif\n/* BLOCK 4:\nBLOCK 5: */\n#endif\n",                                         // | || [A.2] SA_VH5    ||
    );                                                                                                               // | || [A.2] SA_VHE    ||
    let mut ok = CheckReport::default();                                                                             // | || [A.2] SA_OK0    ||
    audit_c_content(Path::new("bedrock/probe.h"), valid_h.as_bytes(), &mut ok);                                      // | || [A.2] SA_OK1    ||
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {                         // | || [A.2] SA_OK2    ||
        return Err("c_src self-audit failed: valid polyglot header rejected");                                       // | || [A.2] SA_OK3    ||
    }                                                                                                                // | || [A.2] SA_OKE    ||
    let unguarded = "/* BLOCK 1:\n@role Bad\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";                           // | || [A.2] SA_UG     ||
    let mut bad_h = CheckReport::default();                                                                          // | || [A.2] SA_BH0    ||
    audit_c_content(Path::new("noguard.h"), unguarded.as_bytes(), &mut bad_h);                                       // | || [A.2] SA_BH1    ||
    if bad_h.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_BH2    ||
        return Err("c_src self-audit failed: unguarded .h escaped");                                                 // | || [A.2] SA_BH3    ||
    }                                                                                                                // | || [A.2] SA_BHE    ||
    let leak = concat!(                                                                                              // | || [A.2] SA_LK0    ||
        "/* BLOCK 1:\n@role Leak\nBLOCK 2:\n*/\n",                                                                   // | || [A.2] SA_LK1    ||
        "#include <stdlib.h>\n/* BLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n",                                                 // | || [A.2] SA_LK2    ||
    );                                                                                                               // | || [A.2] SA_LKE    ||
    let mut bad_bedrock = CheckReport::default();                                                                    // | || [A.2] SA_BB0    ||
    audit_c_content(Path::new("bedrock/leak.c"), leak.as_bytes(), &mut bad_bedrock);                                 // | || [A.2] SA_BB1    ||
    if bad_bedrock.verdict() != T4Verdict::Rollback {                                                                // | || [A.2] SA_BB2    ||
        return Err("c_src self-audit failed: bedrock hosted header escaped");                                        // | || [A.2] SA_BB3    ||
    }                                                                                                                // | || [A.2] SA_BBE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `c_verify_triad_gate` over revision caliper and publishes 4-Signal Quad + O(1) `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever verifier self-audit breaks before releasing baton `0x04`.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `c_src_self_audit()` and `eval_c_verify_status(rev, ok)` cleanly.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `c_verify_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `c::verify` against ABI revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed leaf ABI revision (expected `C_VERIFY_INTERFACE_REV == 5`).
 *
 * # Returns
 * [`CLeafStatus::Halt`] when self-audit fails or `rev != 5`, else [`CLeafStatus::Proceed`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `rev` if [`c_src_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]` on self-audit or revision failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn c_verify_triad_gate(rev: u32) -> CLeafStatus {                                                                // | || [A.3] FN_TG     ||
    if c_src_self_audit().is_err() { return CLeafStatus::Halt; }                                                     // | || [A.3] TG_HL     ||
    eval_c_verify_status(rev, true)                                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State C Verify Signal Semantics                           | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=c_src_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological C/C++ Unit Suite | Z=0 UNIT_TESTS ]----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs full 4-section C/C++ suite covering polyglot headers, stubs, 24 templates, Option A & DAR.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `c_src` coverage while locking coded `DIAG_LANG_C_0101..0104` emission.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline C/C++ Verifier Unit Tests ([STD]) ]-------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    use crate::core::Severity;                                                                                       // | || [A.4] USE_SEV   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying polyglot header and `[c-src]` trace.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a clean guarded polyglot `.h` passes with zero issues and 1 trace.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if polyglot header grading or trace formatting drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` with zero `[E-LANG-0101..0104]` diagnostics.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_c_src_sec1_always_pass_polyglot_header_and_trace() {                                                     // | || [A.4] T1_FN     ||
        let h = concat!(                                                                                             // | || [A.4] T1_H0     ||
            "/*\nBLOCK 1:\n@role Test ABI\nBLOCK 2:\n*/\n",                                                          // | || [A.4] T1_H1     ||
            "#ifndef TEST_H\n#define TEST_H\n#ifdef __cplusplus\nextern \"C\" {\n#endif\n",                          // | || [A.4] T1_H2     ||
            "/* BLOCK 3: */\nint test_ok(void);\n#ifdef __cplusplus\n}\n#endif\n",                                   // | || [A.4] T1_H3     ||
            "/* BLOCK 4:\nBLOCK 5: */\n#endif\n",                                                                    // | || [A.4] T1_H4     ||
        );                                                                                                           // | || [A.4] T1_HE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_R      ||
        audit_c_content(Path::new("bedrock/test.h"), h.as_bytes(), &mut r);                                          // | || [A.4] T1_CALL   ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T1_1      ||
        assert!(r.issues.is_empty());                                                                                // | || [A.4] T1_2      ||
        assert_eq!(r.traces.len(), 1);                                                                               // | || [A.4] T1_3      ||
        assert!(r.traces[0].contains("[TRACE] [c-src] bedrock/test.h:"));                                            // | || [A.4] T1_4      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting unguarded headers and bedrock `malloc`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when unguarded `.h` emits `DIAG_LANG_C_HEADER_GUARD` and `malloc` emits `0102`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if coded diagnostics or rollbacks drop.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0101]` (`HEADER_GUARD`) and `[E-LANG-0102]` (`FORBIDDEN_CONSTRUCT`).
     */                                                                                                              // | || [A.4] DOC_T2A   ||
    #[test]                                                                                                          // | || [A.4] T2A_AT    ||
    fn test_c_src_sec2_never_fail_rejects_unguarded_h_and_bedrock_malloc() {                                         // | || [A.4] T2A_FN    ||
        let no_guard = "/* BLOCK 1:\n@role X\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n";                          // | || [A.4] T2A_NG    ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2A_R1    ||
        audit_c_content(Path::new("bad.h"), no_guard.as_bytes(), &mut r1);                                           // | || [A.4] T2A_C1    ||
        assert_eq!(r1.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2A_1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_C_HEADER_GUARD)));                            // | || [A.4] T2A_2     ||
        let heap_c = concat!(                                                                                        // | || [A.4] T2A_HC0   ||
            "/* BLOCK 1:\n@role X\nBLOCK 2:\nBLOCK 3: */\n",                                                         // | || [A.4] T2A_HC1   ||
            "void *p = malloc(16);\n/* BLOCK 4:\nBLOCK 5: */\n",                                                     // | || [A.4] T2A_HC2   ||
        );                                                                                                           // | || [A.4] T2A_HCE   ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2A_R2    ||
        audit_c_content(Path::new("bedrock/bad.c"), heap_c.as_bytes(), &mut r2);                                     // | || [A.4] T2A_C2    ||
        assert_eq!(r2.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2A_3     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_C_FORBIDDEN_CONSTRUCT)));                     // | || [A.4] T2A_4     ||
    }                                                                                                                // | || [A.4] T2A_END   ||
    /**
     * Section 2 (`Never Fail`) inline test skipping zero-byte staged `.h`/`.hpp` headers only.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when empty `.h`/`.hpp` headers emit `[c-stub]` trace while empty `.c` rolls back.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if staged header stub handling or empty `.c` rejection drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms `0:AWAIT` trace skip on header stubs and `-1:ROLLBACK` on empty `.c`.
     */                                                                                                              // | || [A.4] DOC_T2B   ||
    #[test]                                                                                                          // | || [A.4] T2B_AT    ||
    fn test_c_src_sec2_skips_zero_byte_placeholder_headers_only() {                                                  // | || [A.4] T2B_FN    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2B_RL    ||
        for stub in ["bedrock/prelude/bits.h", "bedrock/prelude/order.hpp"] {                                        // | || [A.4] T2B_FOR   ||
            let mut r = CheckReport::default();                                                                      // | || [A.4] T2B_R     ||
            audit_c_content_with_rules(Path::new(stub), b"", &rules, &mut r);                                        // | || [A.4] T2B_CL    ||
            assert_eq!(r.verdict(), T4Verdict::Proceed, "{stub}: {:?}", r.issues);                                   // | || [A.4] T2B_1     ||
            assert!(r.issues.is_empty(), "{stub}: {:?}", r.issues);                                                  // | || [A.4] T2B_2     ||
            let expect = "0:AWAIT staged 0-byte placeholder header skipped";                                         // | || [A.4] T2B_3M    ||
            assert!(                                                                                                 // | || [A.4] T2B_3A    ||
                r.traces.iter().any(|t| t.contains(expect)),                                                         // | || [A.4] T2B_3B    ||
                "{stub}: expected c-stub trace, got {:?}", r.traces,                                                 // | || [A.4] T2B_3C    ||
            );                                                                                                       // | || [A.4] T2B_3E    ||
        }                                                                                                            // | || [A.4] T2B_EFOR  ||
        let mut r_c = CheckReport::default();                                                                        // | || [A.4] T2B_RC    ||
        audit_c_content_with_rules(Path::new("bedrock/empty.c"), b"", &rules, &mut r_c);                             // | || [A.4] T2B_CLC   ||
        assert_eq!(r_c.verdict(), T4Verdict::Rollback);                                                              // | || [A.4] T2B_4     ||
    }                                                                                                                // | || [A.4] T2B_END   ||
    /**
     * Section 3 (`Invariants`) inline test checking comment immunity and missing-doc warning.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when prose mentions of `malloc` pass and missing docs emit 1 coded `W-LANG-0103`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if comment immunity breaks or warning count drifts.
     *
     * # Diagnostic & DAR Codes
     * Locks `[W-LANG-0103 | Tryte5 245/0xF5 Await]` (`DIAG_LANG_C_DOCSTRING_DRIFT`).
     */                                                                                                              // | || [A.4] DOC_T3A   ||
    #[test]                                                                                                          // | || [A.4] T3A_AT    ||
    fn test_c_src_sec3_invariants_ignores_comments_and_warns_nodocs() {                                              // | || [A.4] T3A_FN    ||
        let src = concat!(                                                                                           // | || [A.4] T3A_S0    ||
            "/* BLOCK 1:\nZero malloc or <stdio.h>.\nBLOCK 2:\nBLOCK 3: */\n",                                       // | || [A.4] T3A_S1    ||
            "int clean_fn(void) { return 0; }\n/* BLOCK 4:\nBLOCK 5: */\n",                                          // | || [A.4] T3A_S2    ||
        );                                                                                                           // | || [A.4] T3A_SE    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3A_R     ||
        audit_c_content(Path::new("bedrock/clean.c"), src.as_bytes(), &mut r);                                       // | || [A.4] T3A_CL    ||
        assert_eq!(r.verdict(), T4Verdict::Proceed);                                                                 // | || [A.4] T3A_1     ||
        assert_eq!(r.issues.len(), 1);                                                                               // | || [A.4] T3A_2     ||
        assert_eq!(r.issues[0].severity, Severity::Warn);                                                            // | || [A.4] T3A_3     ||
        assert_eq!(r.issues[0].diag_code, Some(DIAG_LANG_C_DOCSTRING_DRIFT));                                        // | || [A.4] T3A_4     ||
    }                                                                                                                // | || [A.4] T3A_END   ||
    /**
     * Section 3 (`Invariants`) inline test checking Option A docstring advisories & templates.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when 16 C/C++ code templates emit 0 warnings and all 4 hazard patterns warn.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on template warning drift or hazard miss.
     *
     * # Diagnostic & DAR Codes
     * Locks `[W-LANG-0103 | Tryte5 245/0xF5 Await]` across all Option A C/C++ hazards.
     */                                                                                                              // | || [A.4] DOC_T3B   ||
    #[test]                                                                                                          // | || [A.4] T3B_AT    ||
    fn test_c_src_sec3_invariants_option_a_docstring_advisories_and_clean_template() {                               // | || [A.4] T3B_FN    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3B_RL    ||
        let cap = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));                                            // | || [A.4] T3B_CAP   ||
        let framed = |src: &str, tag: &str| -> String { format!("{src:<117}// | || {tag:<16}||") };                  // | || [A.4] T3B_FRM   ||
        for (fname, src) in [                                                                                        // | || [A.4] T3B_FOR   ||
            ("opening_block.h", include_str!("../../../../../../templates/c/opening_block.h")),                      // | || [A.4] T3B_01    ||
            ("opening_block.c", include_str!("../../../../../../templates/c/opening_block.c")),                      // | || [A.4] T3B_02    ||
            ("opening_block.hpp", include_str!("../../../../../../templates/c/opening_block.hpp")),                  // | || [A.4] T3B_03    ||
            ("opening_block.cpp", include_str!("../../../../../../templates/c/opening_block.cpp")),                  // | || [A.4] T3B_04    ||
            ("body_block.h", include_str!("../../../../../../templates/c/body_block.h")),                            // | || [A.4] T3B_05    ||
            ("body_block.c", include_str!("../../../../../../templates/c/body_block.c")),                            // | || [A.4] T3B_06    ||
            ("body_block.hpp", include_str!("../../../../../../templates/c/body_block.hpp")),                        // | || [A.4] T3B_07    ||
            ("body_block.cpp", include_str!("../../../../../../templates/c/body_block.cpp")),                        // | || [A.4] T3B_08    ||
            ("audit_block.h", include_str!("../../../../../../templates/c/audit_block.h")),                          // | || [A.4] T3B_09    ||
            ("audit_block.c", include_str!("../../../../../../templates/c/audit_block.c")),                          // | || [A.4] T3B_10    ||
            ("audit_block.hpp", include_str!("../../../../../../templates/c/audit_block.hpp")),                      // | || [A.4] T3B_11    ||
            ("audit_block.cpp", include_str!("../../../../../../templates/c/audit_block.cpp")),                      // | || [A.4] T3B_12    ||
            ("closing_block.h", include_str!("../../../../../../templates/c/closing_block.h")),                      // | || [A.4] T3B_13    ||
            ("closing_block.c", include_str!("../../../../../../templates/c/closing_block.c")),                      // | || [A.4] T3B_14    ||
            ("closing_block.hpp", include_str!("../../../../../../templates/c/closing_block.hpp")),                  // | || [A.4] T3B_15    ||
            ("closing_block.cpp", include_str!("../../../../../../templates/c/closing_block.cpp")),                  // | || [A.4] T3B_16    ||
        ] {                                                                                                          // | || [A.4] T3B_BLK   ||
            let mut r_tmpl = CheckReport::default();                                                                 // | || [A.4] T3B_RT    ||
            audit_c_option_a_docstrings(Path::new(fname), src, &rules, &mut r_tmpl);                                 // | || [A.4] T3B_CL    ||
            assert_eq!(r_tmpl.warning_count(), 0, "c/{fname}: {:?}", r_tmpl.issues);                                 // | || [A.4] T3B_AS    ||
        }                                                                                                            // | || [A.4] T3B_EFOR  ||
        let valid_hpp = concat!(                                                                                     // | || [A.4] T3B_HP0   ||
            "/*\nBLOCK 1:\n@role Native C++ Header\nBLOCK 2:\n*/\n",                                                 // | || [A.4] T3B_HP1   ||
            "#ifndef NATIVE_PROBE_HPP\n#define NATIVE_PROBE_HPP\nnamespace omnicode::probe {\n",                     // | || [A.4] T3B_HP2   ||
            "/** @brief Probe rev. */\ninline constexpr unsigned kRev = 5U;\n",                                      // | || [A.4] T3B_HP3   ||
            "/* BLOCK 3: */\n/* BLOCK 4:\nBLOCK 5: */\n}\n#endif\n",                                                 // | || [A.4] T3B_HP4   ||
        );                                                                                                           // | || [A.4] T3B_HPE   ||
        let mut r_hpp = CheckReport::default();                                                                      // | || [A.4] T3B_RHP   ||
        audit_c_content_with_rules(                                                                                  // | || [A.4] T3B_CHP0  ||
            Path::new("bedrock/probe.hpp"), valid_hpp.as_bytes(), &rules, &mut r_hpp,                                // | || [A.4] T3B_CHP1  ||
        );                                                                                                           // | || [A.4] T3B_CHPE  ||
        assert_eq!(r_hpp.verdict(), T4Verdict::Proceed, "{:?}", r_hpp.issues);                                       // | || [A.4] T3B_AH1   ||
        assert_eq!(r_hpp.warning_count(), 0, "native .hpp: {:?}", r_hpp.issues);                                     // | || [A.4] T3B_AH2   ||
        let bad_hpp = concat!(                                                                                       // | || [A.4] T3B_BH0   ||
            "/* BLOCK 1:\n@role Unguarded C++\nBLOCK 2:\n*/\nusing namespace std;\n",                                // | || [A.4] T3B_BH1   ||
            "/* BLOCK 3:\nBLOCK 4:\nBLOCK 5: */\n",                                                                  // | || [A.4] T3B_BH2   ||
        );                                                                                                           // | || [A.4] T3B_BHE   ||
        let mut r_bhpp = CheckReport::default();                                                                     // | || [A.4] T3B_RBH   ||
        audit_c_content_with_rules(                                                                                  // | || [A.4] T3B_CBH0  ||
            Path::new("noguard.hpp"), bad_hpp.as_bytes(), &rules, &mut r_bhpp,                                       // | || [A.4] T3B_CBH1  ||
        );                                                                                                           // | || [A.4] T3B_CBHE  ||
        assert_eq!(r_bhpp.verdict(), T4Verdict::Rollback);                                                           // | || [A.4] T3B_AB1   ||
        assert!(r_bhpp.issues.iter().any(|i| i.message.contains("using namespace")));                                // | || [A.4] T3B_AB2   ||
        let polluted = format!(                                                                                      // | || [A.4] T3B_PL0   ||
            "{cap}\n{}\n{}\n{cap}\n", framed("/// @brief Polluted.", "[O.4] DOC_1"),                                 // | || [A.4] T3B_PL1   ||
            framed("int x = 1;", "[O.4] X"),                                                                         // | || [A.4] T3B_PL2   ||
        );                                                                                                           // | || [A.4] T3B_PLE   ||
        let mut r_poll = CheckReport::default();                                                                     // | || [A.4] T3B_RPL   ||
        audit_c_option_a_docstrings(Path::new("polluted.h"), &polluted, &rules, &mut r_poll);                        // | || [A.4] T3B_CPL   ||
        assert!(r_poll.issues.iter().any(|i| i.message.contains("ingests trailing")));                               // | || [A.4] T3B_APL   ||
        let stacked = format!(                                                                                       // | || [A.4] T3B_ST0   ||
            "{cap}\n{}\n{}\n{}\n{cap}\n", framed("/** @brief First. */", "[B.1] DOC_1"),                             // | || [A.4] T3B_ST1   ||
            framed("/** @param x Second. */", "[B.1] DOC_2"), framed("int f(int x);", "[B.1] FN"),                   // | || [A.4] T3B_ST2   ||
        );                                                                                                           // | || [A.4] T3B_STE   ||
        let mut r_stack = CheckReport::default();                                                                    // | || [A.4] T3B_RST   ||
        audit_c_option_a_docstrings(Path::new("stacked.h"), &stacked, &rules, &mut r_stack);                         // | || [A.4] T3B_CST   ||
        assert!(r_stack.issues.iter().any(|i| i.message.contains("Consecutive Option A")));                          // | || [A.4] T3B_AST   ||
        let detached = format!(                                                                                      // | || [A.4] T3B_DT0   ||
            "{cap}\n{}\n{}\n{}\n{}\n{cap}\n", framed("/** @brief Detached. */", "[O.4] DOC"),                        // | || [A.4] T3B_DT1   ||
            framed("#ifndef DEMO_CAP", "[O.4] IF"), framed("#define DEMO_CAP 64", "[O.4] DF"),                       // | || [A.4] T3B_DT2   ||
            framed("#endif", "[O.4] EN"),                                                                            // | || [A.4] T3B_DT3   ||
        );                                                                                                           // | || [A.4] T3B_DTE   ||
        let mut r_det = CheckReport::default();                                                                      // | || [A.4] T3B_RDT   ||
        audit_c_option_a_docstrings(Path::new("detached.h"), &detached, &rules, &mut r_det);                         // | || [A.4] T3B_CDT   ||
        assert!(r_det.issues.iter().any(|i| i.message.contains("outside `#ifndef`")));                               // | || [A.4] T3B_ADT   ||
        let no_ast = format!(                                                                                        // | || [A.4] T3B_NA0   ||
            "{cap}\n// || | @role Metadata only | || [M.4] ROLE        ||\n{}\n{cap}\n",                             // | || [A.4] T3B_NA1   ||
            framed("#define DEMO_ONLY 1", "[O.3] DEF"),                                                              // | || [A.4] T3B_NA2   ||
        );                                                                                                           // | || [A.4] T3B_NAE   ||
        let mut r_noast = CheckReport::default();                                                                    // | || [A.4] T3B_RNA   ||
        audit_c_option_a_docstrings(Path::new("no_ast.h"), &no_ast, &rules, &mut r_noast);                           // | || [A.4] T3B_CNA   ||
        assert!(r_noast.issues.iter().any(|i| i.message.contains("no real AST docstrings")));                        // | || [A.4] T3B_ANA   ||
    }                                                                                                                // | || [A.4] T3B_END   ||
    /**
     * Section 3 (`Invariants`) inline test verifying all 5 full-file C/C++ template families.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `.h`, sub-orchestrator `.h`, `.c`, `.hpp`, and `.cpp` grade `+1:STANDARD`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on any structural, geometry, or warning regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms 0 non-crypto errors and 0 `[W-LANG-0103]` warnings across all 5 C families.
     */                                                                                                              // | || [A.4] DOC_T3C   ||
    #[test]                                                                                                          // | || [A.4] T3C_AT    ||
    fn test_c_src_sec3_full_5block_templates_multiline_doc_span_zero_errors() {                                      // | || [A.4] T3C_FN    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3C_RL    ||
        let placeholder_seal = concat!(                                                                              // | || [A.4] T3C_PS0   ||
            "OMNI-SEAL-V2:<O|C>:<24-HEX-HMAC96>:<48-HEX-CAPSULE>",                                                   // | || [A.4] T3C_PS1   ||
            "                                     ",                                                                 // | || [A.4] T3C_PS2   ||
        );                                                                                                           // | || [A.4] T3C_PSE   ||
        let synth_seal = concat!(                                                                                    // | || [A.4] T3C_SS0   ||
            "OMNI-SEAL-V2:O:0123456789abcdef01234567:",                                                              // | || [A.4] T3C_SS1   ||
            "0123456789abcdef0123456789abcdef0123456789abcdef",                                                      // | || [A.4] T3C_SS2   ||
        );                                                                                                           // | || [A.4] T3C_SSE   ||
        assert_eq!(placeholder_seal.len(), synth_seal.len());                                                        // | || [A.4] T3C_SLN   ||
        let families: [(&str, [&str; 5]); 5] = [                                                                     // | || [A.4] T3C_FM0   ||
            ("bedrock/omni_template.h", [                                                                            // | || [A.4] T3C_F1A   ||
                include_str!("../../../../../../templates/c/metadata_block.h"),                                      // | || [A.4] T3C_F1B   ||
                include_str!("../../../../../../templates/c/opening_block.h"),                                       // | || [A.4] T3C_F1C   ||
                include_str!("../../../../../../templates/c/body_block.h"),                                          // | || [A.4] T3C_F1D   ||
                include_str!("../../../../../../templates/c/audit_block.h"),                                         // | || [A.4] T3C_F1E   ||
                include_str!("../../../../../../templates/c/closing_block.h"),                                       // | || [A.4] T3C_F1F   ||
            ]),                                                                                                      // | || [A.4] T3C_F1X   ||
            ("bedrock/omni_sub_orch.h", [                                                                            // | || [A.4] T3C_F2A   ||
                include_str!("../../../../../../templates/c/metadata_block.h"),                                      // | || [A.4] T3C_F2B   ||
                include_str!("../../../../../../templates/c/opening_block_sub_orchestrator.h"),                      // | || [A.4] T3C_F2C   ||
                include_str!("../../../../../../templates/c/body_block_sub_orchestrator.h"),                         // | || [A.4] T3C_F2D   ||
                include_str!("../../../../../../templates/c/audit_block_sub_orchestrator.h"),                        // | || [A.4] T3C_F2E   ||
                include_str!("../../../../../../templates/c/closing_block_sub_orchestrator.h"),                      // | || [A.4] T3C_F2F   ||
            ]),                                                                                                      // | || [A.4] T3C_F2X   ||
            ("bedrock/omni_template.c", [                                                                            // | || [A.4] T3C_F3A   ||
                include_str!("../../../../../../templates/c/metadata_block.c"),                                      // | || [A.4] T3C_F3B   ||
                include_str!("../../../../../../templates/c/opening_block.c"),                                       // | || [A.4] T3C_F3C   ||
                include_str!("../../../../../../templates/c/body_block.c"),                                          // | || [A.4] T3C_F3D   ||
                include_str!("../../../../../../templates/c/audit_block.c"),                                         // | || [A.4] T3C_F3E   ||
                include_str!("../../../../../../templates/c/closing_block.c"),                                       // | || [A.4] T3C_F3F   ||
            ]),                                                                                                      // | || [A.4] T3C_F3X   ||
            ("bedrock/omni_template.hpp", [                                                                          // | || [A.4] T3C_F4A   ||
                include_str!("../../../../../../templates/c/metadata_block.hpp"),                                    // | || [A.4] T3C_F4B   ||
                include_str!("../../../../../../templates/c/opening_block.hpp"),                                     // | || [A.4] T3C_F4C   ||
                include_str!("../../../../../../templates/c/body_block.hpp"),                                        // | || [A.4] T3C_F4D   ||
                include_str!("../../../../../../templates/c/audit_block.hpp"),                                       // | || [A.4] T3C_F4E   ||
                include_str!("../../../../../../templates/c/closing_block.hpp"),                                     // | || [A.4] T3C_F4F   ||
            ]),                                                                                                      // | || [A.4] T3C_F4X   ||
            ("bedrock/omni_template.cpp", [                                                                          // | || [A.4] T3C_F5A   ||
                include_str!("../../../../../../templates/c/metadata_block.cpp"),                                    // | || [A.4] T3C_F5B   ||
                include_str!("../../../../../../templates/c/opening_block.cpp"),                                     // | || [A.4] T3C_F5C   ||
                include_str!("../../../../../../templates/c/body_block.cpp"),                                        // | || [A.4] T3C_F5D   ||
                include_str!("../../../../../../templates/c/audit_block.cpp"),                                       // | || [A.4] T3C_F5E   ||
                include_str!("../../../../../../templates/c/closing_block.cpp"),                                     // | || [A.4] T3C_F5F   ||
            ]),                                                                                                      // | || [A.4] T3C_F5X   ||
        ];                                                                                                           // | || [A.4] T3C_FME   ||
        for (fname, blocks) in families {                                                                            // | || [A.4] T3C_FOR   ||
            let full = blocks.concat()                                                                               // | || [A.4] T3C_FL0   ||
                .replace("<YYYY-MM-DD>", "2026-12-05  ")                                                             // | || [A.4] T3C_FL1   ||
                .replace(                                                                                            // | || [A.4] T3C_FL2A  ||
                    "@scripture_kjv <Book Chapter:Verse>", "@scripture_kjv Proverbs 22:28      ",                    // | || [A.4] T3C_FL2B  ||
                )                                                                                                    // | || [A.4] T3C_FL2C  ||
                .replace(                                                                                            // | || [A.4] T3C_FL3A  ||
                    "@scripture_web <Book Chapter:Verse>", "@scripture_web Proverbs 24:3       ",                    // | || [A.4] T3C_FL3B  ||
                )                                                                                                    // | || [A.4] T3C_FL3C  ||
                .replace(                                                                                            // | || [A.4] T3C_FL4A  ||
                    "<Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]",                                   // | || [A.4] T3C_FL4B  ||
                    "Matthew 20:13 (open:WEB) [C97.242]                         ",                                   // | || [A.4] T3C_FL4C  ||
                )                                                                                                    // | || [A.4] T3C_FL4D  ||
                .replace(placeholder_seal, synth_seal);                                                              // | || [A.4] T3C_FL5   ||
            let mut rep = CheckReport::default();                                                                    // | || [A.4] T3C_RP    ||
            audit_c_content_with_rules(Path::new(fname), full.as_bytes(), &rules, &mut rep);                         // | || [A.4] T3C_CL    ||
            let non_crypto_errs: Vec<_> = rep.issues.iter().filter(|i| {                                             // | || [A.4] T3C_NC0   ||
                i.severity == Severity::Error && !i.message.contains("OMNI-SEAL-V2 HMAC-96")                         // | || [A.4] T3C_NC1   ||
            }).collect();                                                                                            // | || [A.4] T3C_NCE   ||
            assert!(non_crypto_errs.is_empty(), "{fname}: {:?}", non_crypto_errs);                                   // | || [A.4] T3C_A1    ||
            assert_eq!(rep.warning_count(), 0, "{fname}: {:?}", rep.issues);                                         // | || [A.4] T3C_A2    ||
            assert_eq!(rep.opening_standard, 1, "{fname} B2");                                                       // | || [A.4] T3C_A3    ||
            assert_eq!(rep.body_standard, 1, "{fname} B3");                                                          // | || [A.4] T3C_A4    ||
            assert_eq!(rep.audit_standard, 1, "{fname} B4");                                                         // | || [A.4] T3C_A5    ||
            assert_eq!(rep.closing_standard, 1, "{fname} B5");                                                       // | || [A.4] T3C_A6    ||
        }                                                                                                            // | || [A.4] T3C_EFOR  ||
    }                                                                                                                // | || [A.4] T3C_END   ||
    /**
     * Section 3 (`Invariants`) inline test checking all 24 C templates, v0.1.3 & subclass drift.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 24 templates grade `+1:STANDARD`, v0.1.3 degrades `-1:OUTDATED`, and bad
     * cross-block subclasses fail cleanly with `[E-LANG-0101]`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on template regression or subclass bypass.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on cross-block C/C++ subclass drift.
     */                                                                                                              // | || [A.4] DOC_T3D   ||
    #[test]                                                                                                          // | || [A.4] T3D_AT    ||
    fn test_c_src_sec3_block_unit_all_24_templates_and_v013_outdated() {                                             // | || [A.4] T3D_FN    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3D_RL    ||
        let tmpls: [(&str, &str); 24] = [                                                                            // | || [A.4] T3D_TM0   ||
            (                                                                                                        // | || [A.4] T3D_01A   ||
                "validator/templates/c/metadata_block.h",                                                            // | || [A.4] T3D_01B   ||
                include_str!("../../../../../../templates/c/metadata_block.h"),                                      // | || [A.4] T3D_01C   ||
            ),                                                                                                       // | || [A.4] T3D_01E   ||
            (                                                                                                        // | || [A.4] T3D_02A   ||
                "validator/templates/c/opening_block.h",                                                             // | || [A.4] T3D_02B   ||
                include_str!("../../../../../../templates/c/opening_block.h"),                                       // | || [A.4] T3D_02C   ||
            ),                                                                                                       // | || [A.4] T3D_02E   ||
            (                                                                                                        // | || [A.4] T3D_03A   ||
                "validator/templates/c/body_block.h",                                                                // | || [A.4] T3D_03B   ||
                include_str!("../../../../../../templates/c/body_block.h"),                                          // | || [A.4] T3D_03C   ||
            ),                                                                                                       // | || [A.4] T3D_03E   ||
            (                                                                                                        // | || [A.4] T3D_04A   ||
                "validator/templates/c/audit_block.h",                                                               // | || [A.4] T3D_04B   ||
                include_str!("../../../../../../templates/c/audit_block.h"),                                         // | || [A.4] T3D_04C   ||
            ),                                                                                                       // | || [A.4] T3D_04E   ||
            (                                                                                                        // | || [A.4] T3D_05A   ||
                "validator/templates/c/closing_block.h",                                                             // | || [A.4] T3D_05B   ||
                include_str!("../../../../../../templates/c/closing_block.h"),                                       // | || [A.4] T3D_05C   ||
            ),                                                                                                       // | || [A.4] T3D_05E   ||
            (                                                                                                        // | || [A.4] T3D_06A   ||
                "validator/templates/c/opening_block_sub_orchestrator.h",                                            // | || [A.4] T3D_06B   ||
                include_str!("../../../../../../templates/c/opening_block_sub_orchestrator.h"),                      // | || [A.4] T3D_06C   ||
            ),                                                                                                       // | || [A.4] T3D_06E   ||
            (                                                                                                        // | || [A.4] T3D_07A   ||
                "validator/templates/c/body_block_sub_orchestrator.h",                                               // | || [A.4] T3D_07B   ||
                include_str!("../../../../../../templates/c/body_block_sub_orchestrator.h"),                         // | || [A.4] T3D_07C   ||
            ),                                                                                                       // | || [A.4] T3D_07E   ||
            (                                                                                                        // | || [A.4] T3D_08A   ||
                "validator/templates/c/audit_block_sub_orchestrator.h",                                              // | || [A.4] T3D_08B   ||
                include_str!("../../../../../../templates/c/audit_block_sub_orchestrator.h"),                        // | || [A.4] T3D_08C   ||
            ),                                                                                                       // | || [A.4] T3D_08E   ||
            (                                                                                                        // | || [A.4] T3D_09A   ||
                "validator/templates/c/closing_block_sub_orchestrator.h",                                            // | || [A.4] T3D_09B   ||
                include_str!("../../../../../../templates/c/closing_block_sub_orchestrator.h"),                      // | || [A.4] T3D_09C   ||
            ),                                                                                                       // | || [A.4] T3D_09E   ||
            (                                                                                                        // | || [A.4] T3D_10A   ||
                "validator/templates/c/metadata_block.c",                                                            // | || [A.4] T3D_10B   ||
                include_str!("../../../../../../templates/c/metadata_block.c"),                                      // | || [A.4] T3D_10C   ||
            ),                                                                                                       // | || [A.4] T3D_10E   ||
            (                                                                                                        // | || [A.4] T3D_11A   ||
                "validator/templates/c/opening_block.c",                                                             // | || [A.4] T3D_11B   ||
                include_str!("../../../../../../templates/c/opening_block.c"),                                       // | || [A.4] T3D_11C   ||
            ),                                                                                                       // | || [A.4] T3D_11E   ||
            (                                                                                                        // | || [A.4] T3D_12A   ||
                "validator/templates/c/body_block.c",                                                                // | || [A.4] T3D_12B   ||
                include_str!("../../../../../../templates/c/body_block.c"),                                          // | || [A.4] T3D_12C   ||
            ),                                                                                                       // | || [A.4] T3D_12E   ||
            (                                                                                                        // | || [A.4] T3D_13A   ||
                "validator/templates/c/audit_block.c",                                                               // | || [A.4] T3D_13B   ||
                include_str!("../../../../../../templates/c/audit_block.c"),                                         // | || [A.4] T3D_13C   ||
            ),                                                                                                       // | || [A.4] T3D_13E   ||
            (                                                                                                        // | || [A.4] T3D_14A   ||
                "validator/templates/c/closing_block.c",                                                             // | || [A.4] T3D_14B   ||
                include_str!("../../../../../../templates/c/closing_block.c"),                                       // | || [A.4] T3D_14C   ||
            ),                                                                                                       // | || [A.4] T3D_14E   ||
            (                                                                                                        // | || [A.4] T3D_15A   ||
                "validator/templates/c/metadata_block.hpp",                                                          // | || [A.4] T3D_15B   ||
                include_str!("../../../../../../templates/c/metadata_block.hpp"),                                    // | || [A.4] T3D_15C   ||
            ),                                                                                                       // | || [A.4] T3D_15E   ||
            (                                                                                                        // | || [A.4] T3D_16A   ||
                "validator/templates/c/opening_block.hpp",                                                           // | || [A.4] T3D_16B   ||
                include_str!("../../../../../../templates/c/opening_block.hpp"),                                     // | || [A.4] T3D_16C   ||
            ),                                                                                                       // | || [A.4] T3D_16E   ||
            (                                                                                                        // | || [A.4] T3D_17A   ||
                "validator/templates/c/body_block.hpp",                                                              // | || [A.4] T3D_17B   ||
                include_str!("../../../../../../templates/c/body_block.hpp"),                                        // | || [A.4] T3D_17C   ||
            ),                                                                                                       // | || [A.4] T3D_17E   ||
            (                                                                                                        // | || [A.4] T3D_18A   ||
                "validator/templates/c/audit_block.hpp",                                                             // | || [A.4] T3D_18B   ||
                include_str!("../../../../../../templates/c/audit_block.hpp"),                                       // | || [A.4] T3D_18C   ||
            ),                                                                                                       // | || [A.4] T3D_18E   ||
            (                                                                                                        // | || [A.4] T3D_19A   ||
                "validator/templates/c/closing_block.hpp",                                                           // | || [A.4] T3D_19B   ||
                include_str!("../../../../../../templates/c/closing_block.hpp"),                                     // | || [A.4] T3D_19C   ||
            ),                                                                                                       // | || [A.4] T3D_19E   ||
            (                                                                                                        // | || [A.4] T3D_20A   ||
                "validator/templates/c/metadata_block.cpp",                                                          // | || [A.4] T3D_20B   ||
                include_str!("../../../../../../templates/c/metadata_block.cpp"),                                    // | || [A.4] T3D_20C   ||
            ),                                                                                                       // | || [A.4] T3D_20E   ||
            (                                                                                                        // | || [A.4] T3D_21A   ||
                "validator/templates/c/opening_block.cpp",                                                           // | || [A.4] T3D_21B   ||
                include_str!("../../../../../../templates/c/opening_block.cpp"),                                     // | || [A.4] T3D_21C   ||
            ),                                                                                                       // | || [A.4] T3D_21E   ||
            (                                                                                                        // | || [A.4] T3D_22A   ||
                "validator/templates/c/body_block.cpp",                                                              // | || [A.4] T3D_22B   ||
                include_str!("../../../../../../templates/c/body_block.cpp"),                                        // | || [A.4] T3D_22C   ||
            ),                                                                                                       // | || [A.4] T3D_22E   ||
            (                                                                                                        // | || [A.4] T3D_23A   ||
                "validator/templates/c/audit_block.cpp",                                                             // | || [A.4] T3D_23B   ||
                include_str!("../../../../../../templates/c/audit_block.cpp"),                                       // | || [A.4] T3D_23C   ||
            ),                                                                                                       // | || [A.4] T3D_23E   ||
            (                                                                                                        // | || [A.4] T3D_24A   ||
                "validator/templates/c/closing_block.cpp",                                                           // | || [A.4] T3D_24B   ||
                include_str!("../../../../../../templates/c/closing_block.cpp"),                                     // | || [A.4] T3D_24C   ||
            ),                                                                                                       // | || [A.4] T3D_24E   ||
        ];                                                                                                           // | || [A.4] T3D_TME   ||
        for (rel, src) in tmpls {                                                                                    // | || [A.4] T3D_FOR   ||
            let mut rep = CheckReport::default();                                                                    // | || [A.4] T3D_RP    ||
            audit_c_content_scoped(                                                                                  // | || [A.4] T3D_CL0   ||
                Path::new(rel), src.as_bytes(), &rules, ScopeMode::Auto, &mut rep,                                   // | || [A.4] T3D_CL1   ||
            );                                                                                                       // | || [A.4] T3D_CLE   ||
            assert_eq!(rep.error_count(), 0, "{rel}: {:?}", rep.issues);                                             // | || [A.4] T3D_A1    ||
            assert_eq!(rep.warning_count(), 0, "{rel}: {:?}", rep.issues);                                           // | || [A.4] T3D_A2    ||
            let std_n = rep.metadata_standard + rep.opening_standard + rep.body_standard                             // | || [A.4] T3D_S0    ||
                + rep.audit_standard + rep.closing_standard;                                                         // | || [A.4] T3D_S1    ||
            assert_eq!(std_n, 1, "{rel} must grade +1:STANDARD in BlockUnit mode");                                  // | || [A.4] T3D_A3    ||
        }                                                                                                            // | || [A.4] T3D_EFOR  ||
        let legacy_h = [                                                                                             // | || [A.4] T3D_LG0   ||
            "/* BLOCK 1:", "@project OmniCode", "@file include/bedrock/legacy.h",                                    // | || [A.4] T3D_LG1   ||
            "@id omnicode.track0.legacy", "@role Legacy v0.1.3 Header", "@created 2026-11-21",                       // | || [A.4] T3D_LG2   ||
            "@updated 2026-11-21", "BLOCK 2: */", "#ifndef OMNI_LEGACY_H", "#define OMNI_LEGACY_H",                  // | || [A.4] T3D_LG3   ||
            "#ifdef __cplusplus", "extern \"C\" {", "#endif",                                                        // | || [A.4] T3D_LG4   ||
            "/* @intake_posture class=c_header | zero_heap=true", "BLOCK 3:",                                        // | || [A.4] T3D_LG5   ||
            "@body_contract class=c_header | archetype=operational", "BLOCK 4:",                                     // | || [A.4] T3D_LG6   ||
            "@audit_contract class=c_header | archetype=c_header_abi", "BLOCK 5:",                                   // | || [A.4] T3D_LG7   ||
            "@closing_contract class=c_header | archetype=operational | role=atomic_trit_leaf_2 */",                 // | || [A.4] T3D_LG8   ||
            "#ifdef __cplusplus", "}", "#endif", "#endif",                                                           // | || [A.4] T3D_LG9   ||
        ].join("\n");                                                                                                // | || [A.4] T3D_LGE   ||
        let mut r_leg = CheckReport::default();                                                                      // | || [A.4] T3D_RLG   ||
        audit_c_content_scoped(                                                                                      // | || [A.4] T3D_CLG0  ||
            Path::new("include/bedrock/legacy.h"), legacy_h.as_bytes(), &rules, ScopeMode::Auto,                     // | || [A.4] T3D_CLG1  ||
            &mut r_leg,                                                                                              // | || [A.4] T3D_CLG2  ||
        );                                                                                                           // | || [A.4] T3D_CLGE  ||
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);                                       // | || [A.4] T3D_AL1   ||
        assert_eq!(r_leg.error_count(), 0, "{:?}", r_leg.issues);                                                    // | || [A.4] T3D_AL2   ||
        assert!(r_leg.opening_outdated >= 1 || r_leg.metadata_outdated >= 1);                                        // | || [A.4] T3D_AL3   ||
        let bad_cat = [                                                                                              // | || [A.4] T3D_BC0   ||
            "/* BLOCK 1:", "@project OmniCode", "@file include/bedrock/prelude/base.h",                              // | || [A.4] T3D_BC1   ||
            "@id omnicode.track0.prelude.base", "@role Common Base",                                                 // | || [A.4] T3D_BC2   ||
            "@archetype bedrock_base | atomic_trit_leaf_2",                                                          // | || [A.4] T3D_BC3   ||
            "@metadata_contract archetype=c_metadata.base | no_leak=true | schema_tier=standard",                    // | || [A.4] T3D_BC4   ||
            "BLOCK 2: */", "#ifndef OMNI_BASE_BAD_H", "#define OMNI_BASE_BAD_H",                                     // | || [A.4] T3D_BC5   ||
            "#ifdef __cplusplus", "extern \"C\" {", "#endif",                                                        // | || [A.4] T3D_BC6   ||
            "/* @intake_posture class=c_opening.base | zero_heap=true", "BLOCK 3:",                                  // | || [A.4] T3D_BC7   ||
            "@body_contract class=c_body.header | archetype=common_foundation", "BLOCK 4:",                          // | || [A.4] T3D_BC8   ||
            "@audit_contract class=c_audit.base | archetype=c_base_abi", "BLOCK 5:",                                 // | || [A.4] T3D_BC9   ||
            concat!(                                                                                                 // | || [A.4] T3D_BCA   ||
                "@closing_contract class=c_closing.base | archetype=c_closing_port | ",                              // | || [A.4] T3D_BCB   ||
                "role=atomic_trit_leaf_2 */",                                                                        // | || [A.4] T3D_BCC   ||
            ),                                                                                                       // | || [A.4] T3D_BCD   ||
            "#ifdef __cplusplus", "}", "#endif", "#endif",                                                           // | || [A.4] T3D_BCX   ||
        ].join("\n");                                                                                                // | || [A.4] T3D_BCE   ||
        let mut r_bad = CheckReport::default();                                                                      // | || [A.4] T3D_RBD   ||
        audit_c_content_scoped(                                                                                      // | || [A.4] T3D_CBD0  ||
            Path::new("include/bedrock/prelude/base.h"), bad_cat.as_bytes(),                                         // | || [A.4] T3D_CBD1  ||
            &rules, ScopeMode::Auto, &mut r_bad,                                                                     // | || [A.4] T3D_CBD2  ||
        );                                                                                                           // | || [A.4] T3D_CBDE  ||
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);                                                            // | || [A.4] T3D_AB1   ||
        assert!(r_bad.issues.iter().any(|i| i.message.contains("unbounded C/C++ token")));                           // | || [A.4] T3D_AB2   ||
        assert!(r_bad.issues.iter().any(|i| i.message.contains("unknown v0.2.0 C/C++ role")));                       // | || [A.4] T3D_AB3   ||
        assert!(r_bad.issues.iter().any(|i| i.message.contains("Cross-block C/C++ subclass")));                      // | || [A.4] T3D_AB4   ||
    }                                                                                                                // | || [A.4] T3D_END   ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x04` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `c_verify_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_c_verify_sec4_emergence_proof_sheet_and_commit() {                                                       // | || [A.4] T4_FN     ||
        let ps = c_verify_proof_sheet();                                                                             // | || [A.4] T4_PS     ||
        let card = c_verify_flight_card();                                                                           // | || [A.4] T4_FC     ||
        assert!(c_src_self_audit().is_ok());                                                                         // | || [A.4] T4_SA     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_c_verify_ready());                                                                                // | || [A.4] T4_RD     ||
        assert_eq!(commit_c_verify_baton(&card), Ok(C_VERIFY_BATON_BIT));                                            // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `c/mod.rs` verify `c::verify` in O(1) without cascading re-evaluations.                        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `c_verify_flight_card` and `is_c_verify_ready`.                              | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `c_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - - - | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `c::verify` criteria once (`1x`) and synthesizes a 16-byte [`CVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`c_src_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`CVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 104` (`[E-LANG-0104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn c_verify_proof_sheet() -> CVerifyProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let s1: i8 = if C_TYPES_SEALED == 1 && C_SCAN_SEALED == 1 && C_VERIFY_INTERFACE_REV == 5 {                       // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S1E    ||
    let s2: i8 = if c_src_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_c_verify_status(C_VERIFY_INTERFACE_REV, true) as i8                                                     // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && C_VERIFY_SEALED == 1 { s3 } else { -2 };                                   // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 104 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (C_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                               // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    CVerifyProofSheet {                                                                                              // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every C/C++ safety check and all 24 living templates pass cleanly.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, `c_src_self_audit`, 7 inline tests & 16B Proof.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C verify leaf (`0x04`) `rust_audit.lib` bench releasing `0x04`  : || [A.6] ENGINE    ||
// ||   :   strictly when downward `types|scan` seals and coded DAR tests hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `c_verify_flight_card` & `is_c_verify_ready`.                              | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_c_verify_rail` & `project_c_verify_tryte5`.                       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `C_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).                | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_c_verify` & `commit_c_verify_baton`.                           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `CVerifyFlightCard` via 1x `c_verify_proof_sheet` & exposes leaf readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `c_verify_flight_card` & `is_c_verify_ready` ([MIN/REQ]) ]----------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`CVerifyFlightCard`] by evaluating [`c_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `c_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`CVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 104` (`[E-LANG-0104 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn c_verify_flight_card() -> CVerifyFlightCard {                                                                 // | || [C.1] FN_FC     ||
    let ps = c_verify_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    CVerifyFlightCard {                                                                                              // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { C_VERIFY_BATON_BIT } else { 0 },                                       // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `c::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `c_verify_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_c_verify_ready() -> bool { c_verify_proof_sheet().earned_baton != 0 }                                    // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B C verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail posture.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_c_verify_rail` & `project_c_verify_tryte5` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`CVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0103 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_c_verify_rail(card: &CVerifyFlightCard) -> &'static str {                                       // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`CVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CVerifyFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_c_verify_tryte5(card: &CVerifyFlightCard) -> u8 {                                               // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `C_VERIFY_SEALED = 1` consumed by `c/mod.rs`.                   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `c/` without recursive runtime audits.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `c/mod.rs` `A.1`.                    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `C_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `c::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `C_TYPES_SEALED == 1`,
 * `C_SCAN_SEALED == 1`, and 12B/16B PODs; read by `c/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const C_VERIFY_SEALED: u32 = 1;                                                                                // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `C_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.           | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_c_verify` pure predicate gating `commit_c_verify_baton`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_c_verify` & `commit_c_verify_baton` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_c_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` in [`commit_c_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_c_verify(card: &CVerifyFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    C_VERIFY_SEALED == 1 && card.baton_mask == C_VERIFY_BATON_BIT && card.dar_code == 0                              // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_c_verify`] before releasing `C_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(C_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0104")` whenever [`can_commit_c_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_C_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_c_verify_baton(card: &CVerifyFlightCard) -> Result<u32, &'static str> {                          // | || [C.4] FN_CMT    ||
    if can_commit_c_verify(card) { Ok(C_VERIFY_BATON_BIT) } else { Err("E-LANG-0104") }                            // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes C/C++ auditing cleanly after verifying every guard, header & template check.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_c_file*`, `audit_c_content*`, `audit_c_block_unit*` & `0x04`.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B C verify (`0x04`) leaf closing with coded DAR & V2 witness.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All C/C++ guards, bedrock rules & 24 templates clear `0x04` baton cleanly. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Docstring or `__cplusplus` advisory holds cleanly at `0:AWAIT`.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing header guard or forbidden alloc routed cleanly via DAR ticket.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward seal or `c_src_self_audit` failure stops closed (`E-LANG-0104`).  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Acts 3:18 (open:WEB) [C111.49[-0+00]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "But the things which God announced by the mouth of all his prophets, that Christ should suffer, he thus    : || [C.5] 3RD_TXT   ||
// ||   :    fulfilled."                                                                                                : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
