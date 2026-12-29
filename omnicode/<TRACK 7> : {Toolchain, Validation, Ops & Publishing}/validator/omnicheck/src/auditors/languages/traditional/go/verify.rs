// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Go Auditor Verify Leaf          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/go/verify.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.go.verify                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.go                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0004`) - Go Policy Verifier, DAR Emitter & Block-Unit Auditor (`0x04`)       | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Go Capsule)                           | || [M.4] SYSTEM    ||
// || | @role          Enforce Pure-Go, Zero-CGO, Zero-Dep `go.mod` & Emit Coded `DIAG_LANG_GO_*` DAR Tickets           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Go Verify Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit Go audit + `go_self_audit()` in-memory fixture gate               | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=All Track Go Suites       | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: go/mod.rs | below: go/types.rs + go/scan.rs + Rungs 1..6 (`0x007F`) | out: go/mod.rs     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Rejects `import "C"`, dotted external packages, and `go.mod` `require` blocks with DAR codes. | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_GO_0301..0304` while keeping classic Option A Go templates green.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:28                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And he brought me to the inner court by the south gate: and he measured the south gate according to these  : || [Z:-1] KJV_TXT  ||
// ||   :    measures;"                                                                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 11:2                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "Leave out the court which is outside of the temple, and don't measure it, for it has been given to the     : || [Z:-1] WEB_TXT  ||
// ||   :    nations. They will tread the holy city under foot for forty-two months."                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C88.121[00000]] (Ezekiel 40:28) | [C127.13[--000]] (Revelation 11:2) dual-witness coordinates : || [Z:-1] ANCHOR   ||
// ||   : @principle     Zero-dependency Go enforcement guards the inner stdlib court from external module drift        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f6fc5daf754d3dc4784fae3b:cefaa135734820fa1c5cbc7e3afc34813d45e357d0d4e93e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns Go scan results into clear verdicts guaranteeing every Go CLI and network tool : || [M.8] HUMAN     ||
// ||   :     builds purely from Go's standard library with zero surprise third-party packages or C compilers.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_go_content_with_rules`, `audit_go_file_with_rules`,          : || [M.8] INTERMED  ||
// ||   :     `audit_go_block_unit_with_rules`, and `go_self_audit()` backed by `DIAG_LANG_GO_0301..0304` DAR tickets.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Go verify leaf (`0x04`) completing the 3-leaf capsule DAG     : || [M.8] ENGINE    ||
// ||   :     (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, pure-Go verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Go Policy Verifier Intake         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Verify Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Go verifier leaf (`0x04`) emitting coded `DIAG_LANG_GO_*` tickets.        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed `/*! ... */` docs mapping `DIAG_LANG_GO_0301..0304`.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `go::types` (`0x01`), `go::scan` (`0x02`) & Rungs 1..6.       | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x04` & canonical `GO_VERIFY_MODULE_ID`.          | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `GoVerifyFlightCard` & 16B `GoVerifyProofSheet` PODs.            | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Go verifier leaf (`0x04`), coded DAR emission & 5-Block framework dispatch.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates policy grading and `CheckReport` mutation cleanly in one downward leaf.                | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` header before `// | ||` rail (`<= 96` cols, zero rail pollution).      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Module Header & Go Verifier Codes ] - - - - - - - - - - - - - - - - - - - - - | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B (`0x0004`) pure-Go & `go.mod` policy verifier, 5-Block dispatcher & DAR emitter.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`: CGO `import "C"`, external dep, or `require`.
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Hard tabs, bad `go.mod` directives, or class.
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Missing explanatory GoDoc or `//` comments.
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`: Verifier self-audit or Proof Sheet failure.
 *
 * # For Everyday Builders & Non-Programmers
 * Checks `.go` source files and `go.mod` manifests so zero external dependencies, zero CGO,
 * clean 4-space Option A framing, and clear GoDoc comments hold across every Go tool.
 *
 * # For Systems Programmers & Crate Architects
 * Leaf `0x04` strictly downward over `go::types` (`0x01`), `go::scan` (`0x02`), and Rungs
 * `1..6` (`0x007F`), preserving 100% of `audit_go_*`, `audit_go_mod_*` & template contracts.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Rung 1..6 framework auditors plus `go::types` (`0x01`) and `go::scan` (`0x02`).              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees strict downward execution with zero upward calls into `go::mod`, `track`, or `cli`.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports across `core`, `rules`, `auditors::framework`, and `super::{types, scan}`.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Rules, Rung-6 Framework & Lower Go Leaves ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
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
use super::scan::{GO_SCAN_SEALED, scan_go_mod, scan_go_source};                                                      // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_LANG_GO_CGO_OR_EXT_DEP, DIAG_LANG_GO_DOCSTRING_WARN, DIAG_LANG_GO_PACKAGE_OR_LEAK,                          // | || [O.2] USE_TY1   ||
    GO_TYPES_SEALED, GoLeafStatus, Tryte5Trunk, is_go_mod_target, parse_go_major_minor,                              // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and canonical `GO_VERIFY_MODULE_ID`.                                | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies verifier leaf identity and baton bit for `go/mod.rs` 3-leaf rollup (`0x07`).              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `GO_TYPES_SEALED` and `GO_SCAN_SEALED`.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton 0x04 & Canonical Verify Module ID ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Go verifier leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified statically in Block 4 `A.1` calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift halts verifier leaf.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const GO_VERIFY_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::go::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` rolled by `go/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Missing bit blocks capsule baton.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const GO_VERIFY_BATON_BIT: u32 = 0x04;                                                                         // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identity constant for `go::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `go/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const GO_VERIFY_MODULE_ID: &str =                                                                                // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.go.verify";                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Go Verifier Flight Card & Proof Sheet POD Ontology | Z=0 ONTOLOGY ]------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines fixed 12B `GoVerifyFlightCard` and 16B `GoVerifyProofSheet` `#[repr(C)]` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides O(1) zero-heap proof telemetry consumed 1x by `go/mod.rs` capsule rollup.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier Leaf 12B Flight Card & 16B Proof Sheet Records ([STD]) ]---------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `GoVerifyFlightCard` (12B) & `GoVerifyProofSheet` (16B) ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `go::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `304` halt).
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
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct GoVerifyFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `304` on self-audit halt).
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
     * Leaf ordinal inside the Go capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `go::verify` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `304` (`E-LANG-0304`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 4 `A.5` and rolled by `go/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 304`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct GoVerifyProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `304` (`E-LANG-0304`).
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
// ||   : For Everyday Builders: Turns Go & `go.mod` scan findings into clear pass/fail verdicts and coded repair hints.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Combines `go::scan` observations, Rung 6 5-Block auditors, and coded             : || [O.5] INTERMED  ||
// ||   :   `DIAG_LANG_GO_0301..0304` reporting cleanly inside `audit_go_content_scoped()`.                             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go verify leaf (`0x04`) completing the 3-leaf capsule DAG       : || [O.5] ENGINE    ||
// ||   :   (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Go & `go.mod` Policy Verifier             | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] `go.mod` Gate | [B.2] `.go` Source Gate | [B.3] Wrappers & Gate | [B.4] Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] `go.mod` Policy Gate: `audit_go_mod_content_scoped` & `_with_rules` emitter.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] `.go` Policy Gate   : `audit_go_content_scoped` emitting `DIAG_LANG_GO_0301..0303`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Wrappers & Status   : `audit_go_content_with_rules`, `audit_go_content` & gate.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate    : Coded pure-Go verifier boundary + `@body_contract`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] `go.mod` Zero-Dependency Manifest Policy Gate | Z=0 GOMOD ]-----------------------------------+ || [B.1] GOMOD     ||
// || | DOC: WHAT - Audits `go.mod` manifests and `*_gomod.go` templates for zero deps, Go version, and 5-Block framing.| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces the Four-Language zero-external-dep Go law across Track 7 `infra/omni` & BIOS tools.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Consumes `scan_go_mod` and emits coded `DIAG_LANG_GO_0301..0303` tickets with 5-Block dispatch.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Scoped & Rule-Driven `go.mod` Auditors ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] MOD_FNS ||
// || | - - [ Group B.1.1.a: `audit_go_mod_content_scoped` & `audit_go_mod_content_with_rules` ] - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits a `go.mod` manifest (or `*_gomod.go` living template) with explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Audited `go.mod` or `*_gomod.go` file path.
 * - `raw`: Raw manifest bytes checked for UTF-8, ASCII, 4-space Option A framing & directives.
 * - `rules`: Active [`RuleSet`] supplying `go_min_version`, `go_max_external_deps` & doc prefixes.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] receiving coded diagnostics and `[go-src]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR diagnostics.
 *
 * # Panics & Invariants
 * Never panics; enforces `module <path>`, `go <ver> >= go_min_version`, and zero `require`/
 * `replace` directives when `rules.go_max_external_deps == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`: `require` or `replace` external dependency.
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Hard tab, missing/old directive, or subclass.
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Missing explanatory `//` Go comments.
 */                                                                                                                  // | || [B.1] DOC_AGM   ||
pub fn audit_go_mod_content_scoped(                                                                                  // | || [B.1] FN_AGM    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] AGM_A1    ||
) {                                                                                                                  // | || [B.1] AGM_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] AGM_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.1] AGM_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.1] AGM_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.1] AGM_HYG   ||
        return;                                                                                                      // | || [B.1] AGM_HYGR  ||
    };                                                                                                               // | || [B.1] AGM_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.1] AGM_SC1   ||
    let outcome = scan_go_mod(&text, rules);                                                                         // | || [B.1] AGM_OUT   ||
    for &line_no in &outcome.tab_lines {                                                                             // | || [B.1] AGM_TB0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AGM_TB1   ||
            path, Some(line_no), DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                       // | || [B.1] AGM_TB2   ||
            "Hard tab character forbidden under 4-space Option A go.mod framing",                                    // | || [B.1] AGM_TB3   ||
        );                                                                                                           // | || [B.1] AGM_TB4   ||
    }                                                                                                                // | || [B.1] AGM_TBE   ||
    if rules.go_max_external_deps == 0 {                                                                             // | || [B.1] AGM_DP0   ||
        for (line_no, head) in &outcome.dep_directives {                                                             // | || [B.1] AGM_DP1   ||
            report.push_coded_error(                                                                                 // | || [B.1] AGM_DP2   ||
                path, Some(*line_no), DIAG_LANG_GO_CGO_OR_EXT_DEP,                                                   // | || [B.1] AGM_DP3   ||
                format!("go.mod violates zero-external-dep law: '{head}' forbidden"),                                // | || [B.1] AGM_DP4   ||
            );                                                                                                       // | || [B.1] AGM_DP5   ||
        }                                                                                                            // | || [B.1] AGM_DP6   ||
    }                                                                                                                // | || [B.1] AGM_DPE   ||
    if scope.has_block(2) {                                                                                          // | || [B.1] AGM_B20   ||
        if !outcome.saw_module {                                                                                     // | || [B.1] AGM_MD0   ||
            report.push_coded_error(                                                                                 // | || [B.1] AGM_MD1   ||
                path, None, DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                            // | || [B.1] AGM_MD2   ||
                "go.mod missing mandatory 'module <path>' line",                                                     // | || [B.1] AGM_MD3   ||
            );                                                                                                       // | || [B.1] AGM_MD4   ||
        }                                                                                                            // | || [B.1] AGM_MDE   ||
        match outcome.go_version.as_deref() {                                                                        // | || [B.1] AGM_GV0   ||
            None => report.push_coded_error(                                                                         // | || [B.1] AGM_GV1   ||
                path, None, DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                            // | || [B.1] AGM_GV2   ||
                "go.mod missing mandatory 'go <ver>' directive",                                                     // | || [B.1] AGM_GV3   ||
            ),                                                                                                       // | || [B.1] AGM_GV4   ||
            Some(ver) => {                                                                                           // | || [B.1] AGM_GV5   ||
                let parsed = parse_go_major_minor(ver);                                                              // | || [B.1] AGM_GV6   ||
                let min_parsed = parse_go_major_minor(&rules.go_min_version);                                        // | || [B.1] AGM_GV7   ||
                match (parsed, min_parsed) {                                                                         // | || [B.1] AGM_GV8   ||
                    (Some(actual), Some(min_req)) if actual < min_req => report.push_coded_error(                    // | || [B.1] AGM_GV9   ||
                        path, None, DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                    // | || [B.1] AGM_GVA   ||
                        format!(                                                                                     // | || [B.1] AGM_GVB   ||
                            "go.mod Go version '{}' below policy minimum '{}'",                                      // | || [B.1] AGM_GVC   ||
                            ver, rules.go_min_version,                                                               // | || [B.1] AGM_GVD   ||
                        ),                                                                                           // | || [B.1] AGM_GVE   ||
                    ),                                                                                               // | || [B.1] AGM_GVF   ||
                    (None, _) => report.push_coded_error(                                                            // | || [B.1] AGM_GVG   ||
                        path, None, DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                    // | || [B.1] AGM_GVH   ||
                        format!("go.mod invalid Go version '{ver}'"),                                                // | || [B.1] AGM_GVI   ||
                    ),                                                                                               // | || [B.1] AGM_GVJ   ||
                    _ => {}                                                                                          // | || [B.1] AGM_GVK   ||
                }                                                                                                    // | || [B.1] AGM_GVL   ||
            }                                                                                                        // | || [B.1] AGM_GVM   ||
        }                                                                                                            // | || [B.1] AGM_GVN   ||
    }                                                                                                                // | || [B.1] AGM_B2E   ||
    if !outcome.has_docs {                                                                                           // | || [B.1] AGM_ND0   ||
        report.push_coded_warn(                                                                                      // | || [B.1] AGM_ND1   ||
            path, None, DIAG_LANG_GO_DOCSTRING_WARN,                                                                 // | || [B.1] AGM_ND2   ||
            "go.mod contains no explanatory Go comments (`// ...`)",                                                 // | || [B.1] AGM_ND3   ||
        );                                                                                                           // | || [B.1] AGM_ND4   ||
    }                                                                                                                // | || [B.1] AGM_NDE   ||
    dispatch_go_framework_blocks(path, &text, rules, scope, outcome.subclass_mismatch, report);                      // | || [B.1] AGM_FW    ||
    let scope_tag = match scope {                                                                                    // | || [B.1] AGM_STG0  ||
        AuditScope::WholeFile => "whole",                                                                            // | || [B.1] AGM_STG1  ||
        AuditScope::BlockUnit { .. } => "block",                                                                     // | || [B.1] AGM_STG2  ||
    };                                                                                                               // | || [B.1] AGM_STGE  ||
    report.push_trace(                                                                                               // | || [B.1] AGM_TR0   ||
        "go-src", path,                                                                                              // | || [B.1] AGM_TR1   ||
        format!(                                                                                                     // | || [B.1] AGM_TR2   ||
            "{} lines; 5-Block go.mod, min_go={}, zero_deps={}, scope={scope_tag}, mask=0x{:02X}",                   // | || [B.1] AGM_TR3   ||
            text.lines().count(), rules.go_min_version, rules.go_max_external_deps == 0,                             // | || [B.1] AGM_TR4   ||
            scope.present_mask(),                                                                                    // | || [B.1] AGM_TR5   ||
        ),                                                                                                           // | || [B.1] AGM_TR6   ||
    );                                                                                                               // | || [B.1] AGM_TRE   ||
}                                                                                                                    // | || [B.1] FN_AGME   ||
/**
 * Audits a `go.mod` manifest using a [`RuleSet`] and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target `go.mod` or `*_gomod.go` file path.
 * - `raw`: Raw manifest bytes.
 * - `rules`: Active [`RuleSet`] governing Go version and dependency caps.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_go_mod_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; preserves backward-compatible rule-driven `go.mod` entrypoint.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301]`, `[E-LANG-0302]`, and `[W-LANG-0303]` emitted via
 *   [`audit_go_mod_content_scoped`].
 */                                                                                                                  // | || [B.1] DOC_AGMR  ||
pub fn audit_go_mod_content_with_rules(                                                                              // | || [B.1] FN_AGMR   ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.1] AGMR_A1   ||
) {                                                                                                                  // | || [B.1] AGMR_SIG  ||
    audit_go_mod_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                          // | || [B.1] AGMR_CL   ||
}                                                                                                                    // | || [B.1] FN_AGMRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Primary Scoped `.go` Source Policy Verifier | Z=0 GO_VERIFY ]-------------------------------+ || [B.2] GO_VERIFY ||
// || | DOC: WHAT - Audits `.go` source files (or delegates `go.mod` targets) and dispatches 5-Block framework checks.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces pure-Go zero-CGO zero-external-dep discipline with structured `DIAG_LANG_GO_*` codes.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Routes `is_go_mod_target` to `audit_go_mod_content_scoped`, else grades `scan_go_source` findings.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Primary Scoped Go Source Auditor & Shared 5-Block Dispatcher ([MIN/REQ]) ]------------------------- | || [B.2.1] SRC_FNS ||
// || | - - [ Group B.2.1.a: `audit_go_content_scoped` & `dispatch_go_framework_blocks` ] - - - - - - - - - - - - - - - | || [GRP] B.2.1.a   ||
/**
 * Dispatches Rung 6 5-Block framework auditors and cross-block subclass check for Go targets.
 *
 * # Arguments
 * - `path`: Audited `.go` or `go.mod` file path.
 * - `text`: Verified UTF-8 source text.
 * - `rules`: Active [`RuleSet`].
 * - `scope`: Resolved [`AuditScope`] governing which blocks `1..=5` execute.
 * - `mismatch`: Optional `(first_blk, first_sub, blk, sub)` cross-block mismatch from `go::scan`.
 * - `report`: Mutable [`CheckReport`] receiving framework and subclass diagnostics.
 *
 * # Returns
 * `()` after running all present blocks in `1..=5` order and checking whole-file coherence.
 *
 * # Panics & Invariants
 * Never panics; checks cross-block coherence strictly when `scope` is `AuditScope::WholeFile`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Cross-block Go dotted subclass mismatch.
 */                                                                                                                  // | || [B.2] DOC_DFW   ||
fn dispatch_go_framework_blocks(                                                                                     // | || [B.2] FN_DFW    ||
    path: &Path, text: &str, rules: &RuleSet, scope: AuditScope,                                                     // | || [B.2] DFW_A1    ||
    mismatch: Option<(u8, String, u8, String)>, report: &mut CheckReport,                                            // | || [B.2] DFW_A2    ||
) {                                                                                                                  // | || [B.2] DFW_SIG   ||
    if scope.has_block(1) {                                                                                          // | || [B.2] DFW_B1    ||
        audit_metadata_scoped(path, text, MetadataFileKind::Go, rules, scope, report);                               // | || [B.2] DFW_B1C   ||
    }                                                                                                                // | || [B.2] DFW_B1E   ||
    if scope.has_block(2) {                                                                                          // | || [B.2] DFW_B2    ||
        audit_opening_scoped(path, text, MetadataFileKind::Go, rules, scope, report);                                // | || [B.2] DFW_B2C   ||
    }                                                                                                                // | || [B.2] DFW_B2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.2] DFW_B3    ||
        audit_body_scoped(path, text, MetadataFileKind::Go, rules, scope, report);                                   // | || [B.2] DFW_B3C   ||
    }                                                                                                                // | || [B.2] DFW_B3E   ||
    if scope.has_block(4) {                                                                                          // | || [B.2] DFW_B4    ||
        audit_audit_scoped(path, text, MetadataFileKind::Go, rules, scope, report);                                  // | || [B.2] DFW_B4C   ||
    }                                                                                                                // | || [B.2] DFW_B4E   ||
    if scope.has_block(5) {                                                                                          // | || [B.2] DFW_B5    ||
        audit_closing_scoped(path, text, MetadataFileKind::Go, rules, scope, report);                                // | || [B.2] DFW_B5C   ||
    }                                                                                                                // | || [B.2] DFW_B5E   ||
    if matches!(scope, AuditScope::WholeFile)                                                                        // | || [B.2] DFW_SM0   ||
        && let Some((first_blk, first_sub, blk, sub)) = mismatch                                                     // | || [B.2] DFW_SM1   ||
    {                                                                                                                // | || [B.2] DFW_SM2   ||
        report.push_coded_error(                                                                                     // | || [B.2] DFW_SM3   ||
            path, None, DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                                // | || [B.2] DFW_SM4   ||
            format!(                                                                                                 // | || [B.2] DFW_SM5A  ||
                concat!(                                                                                             // | || [B.2] DFW_SM5B  ||
                    "Cross-block Go subclass mismatch: Block {} declares ",                                          // | || [B.2] DFW_SM5C  ||
                    "'.{}' while Block {} declares '.{}'",                                                           // | || [B.2] DFW_SM5D  ||
                ),                                                                                                   // | || [B.2] DFW_SM5E  ||
                first_blk, first_sub, blk, sub,                                                                      // | || [B.2] DFW_SM5F  ||
            ),                                                                                                       // | || [B.2] DFW_SM5G  ||
        );                                                                                                           // | || [B.2] DFW_SM6   ||
    }                                                                                                                // | || [B.2] DFW_SME   ||
}                                                                                                                    // | || [B.2] FN_DFWE   ||
/**
 * Audits Go `.go` source files (and routes `go.mod` manifests) with explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Target `.go` or `go.mod` file path.
 * - `raw`: Raw file bytes to inspect for UTF-8, ASCII, framing, CGO, imports, and GoDoc.
 * - `rules`: Active [`RuleSet`] governing pure-Go policy and column limits.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] receiving coded diagnostics and `[go-src]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR diagnostics.
 *
 * # Panics & Invariants
 * Never panics; automatically routes `is_go_mod_target(path)` into [`audit_go_mod_content_scoped`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`: CGO `import "C"` or dotted external import.
 * - `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]`: Hard tabs or cross-block Go subclass mismatch.
 * - `[W-LANG-0303 | Tryte5 245/0xF5 Await]`: Missing explanatory GoDoc comments.
 */                                                                                                                  // | || [B.2] DOC_AGS   ||
pub fn audit_go_content_scoped(                                                                                      // | || [B.2] FN_AGS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] AGS_A1    ||
) {                                                                                                                  // | || [B.2] AGS_SIG   ||
    if is_go_mod_target(path) {                                                                                      // | || [B.2] AGS_MOD0  ||
        audit_go_mod_content_scoped(path, raw, rules, scope_mode, report);                                           // | || [B.2] AGS_MOD1  ||
        return;                                                                                                      // | || [B.2] AGS_MOD2  ||
    }                                                                                                                // | || [B.2] AGS_MODE  ||
    report.items_checked += 1;                                                                                       // | || [B.2] AGS_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] AGS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.2] AGS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.2] AGS_HYG   ||
        return;                                                                                                      // | || [B.2] AGS_HYGR  ||
    };                                                                                                               // | || [B.2] AGS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.2] AGS_SC1   ||
    let outcome = scan_go_source(&text, rules);                                                                      // | || [B.2] AGS_OUT   ||
    for &line_no in &outcome.tab_lines {                                                                             // | || [B.2] AGS_TB0   ||
        report.push_coded_error(                                                                                     // | || [B.2] AGS_TB1   ||
            path, Some(line_no), DIAG_LANG_GO_PACKAGE_OR_LEAK,                                                       // | || [B.2] AGS_TB2   ||
            "Hard tab character forbidden under 4-space Option A Go framing",                                        // | || [B.2] AGS_TB3   ||
        );                                                                                                           // | || [B.2] AGS_TB4   ||
    }                                                                                                                // | || [B.2] AGS_TBE   ||
    if rules.go_forbid_cgo {                                                                                         // | || [B.2] AGS_CG0   ||
        for &line_no in &outcome.cgo_lines {                                                                         // | || [B.2] AGS_CG1   ||
            report.push_coded_error(                                                                                 // | || [B.2] AGS_CG2   ||
                path, Some(line_no), DIAG_LANG_GO_CGO_OR_EXT_DEP,                                                    // | || [B.2] AGS_CG3   ||
                "Go source forbids CGO ('import \"C\"') under pure-Go policy",                                       // | || [B.2] AGS_CG4   ||
            );                                                                                                       // | || [B.2] AGS_CG5   ||
        }                                                                                                            // | || [B.2] AGS_CG6   ||
    }                                                                                                                // | || [B.2] AGS_CGE   ||
    if rules.go_max_external_deps == 0 {                                                                             // | || [B.2] AGS_EX0   ||
        for &line_no in &outcome.ext_import_lines {                                                                  // | || [B.2] AGS_EX1   ||
            report.push_coded_error(                                                                                 // | || [B.2] AGS_EX2   ||
                path, Some(line_no), DIAG_LANG_GO_CGO_OR_EXT_DEP,                                                    // | || [B.2] AGS_EX3   ||
                "Go source violates zero-external-dep law (non-stdlib dotted import)",                               // | || [B.2] AGS_EX4   ||
            );                                                                                                       // | || [B.2] AGS_EX5   ||
        }                                                                                                            // | || [B.2] AGS_EX6   ||
    }                                                                                                                // | || [B.2] AGS_EXE   ||
    if !outcome.has_docs {                                                                                           // | || [B.2] AGS_ND0   ||
        report.push_coded_warn(                                                                                      // | || [B.2] AGS_ND1   ||
            path, None, DIAG_LANG_GO_DOCSTRING_WARN,                                                                 // | || [B.2] AGS_ND2   ||
            "Go source contains no explanatory GoDoc comments (`// ...`)",                                           // | || [B.2] AGS_ND3   ||
        );                                                                                                           // | || [B.2] AGS_ND4   ||
    }                                                                                                                // | || [B.2] AGS_NDE   ||
    dispatch_go_framework_blocks(path, &text, rules, scope, outcome.subclass_mismatch, report);                      // | || [B.2] AGS_FW    ||
    let scope_tag = match scope {                                                                                    // | || [B.2] AGS_STG0  ||
        AuditScope::WholeFile => "whole",                                                                            // | || [B.2] AGS_STG1  ||
        AuditScope::BlockUnit { .. } => "block",                                                                     // | || [B.2] AGS_STG2  ||
    };                                                                                                               // | || [B.2] AGS_STGE  ||
    report.push_trace(                                                                                               // | || [B.2] AGS_TR0   ||
        "go-src", path,                                                                                              // | || [B.2] AGS_TR1   ||
        format!(                                                                                                     // | || [B.2] AGS_TR2   ||
            concat!(                                                                                                 // | || [B.2] AGS_TR3A  ||
                "{} lines; 5-Block, <={} cols, pure_go={}, zero_deps={}, ",                                          // | || [B.2] AGS_TR3B  ||
                "scope={}, mask=0x{:02X}",                                                                           // | || [B.2] AGS_TR3C  ||
            ),                                                                                                       // | || [B.2] AGS_TR3D  ||
            text.lines().count(), rules.max_line_cols, rules.go_forbid_cgo,                                          // | || [B.2] AGS_TR4   ||
            rules.go_max_external_deps == 0, scope_tag, scope.present_mask(),                                        // | || [B.2] AGS_TR5   ||
        ),                                                                                                           // | || [B.2] AGS_TR6   ||
    );                                                                                                               // | || [B.2] AGS_TRE   ||
}                                                                                                                    // | || [B.2] FN_AGSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Convenience Audit Wrappers & Leaf Status Gate | Z=0 WRAPPERS ]--------------------------------+ || [B.3] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_go_content_with_rules`, `audit_go_content`, and `eval_go_verify_status`.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures across CLI, `track`, and unit test suites.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly into `audit_go_content_scoped` with `ScopeMode::Auto`.             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Public Go Content Wrappers & Pure Verifier Status Gate ([STD]) ]----------------------------------- | || [B.3.1] WRP_FNS ||
// || | - - [ Group B.3.1.a: `audit_go_content_with_rules`, `audit_go_content` & `eval_go_verify_status` ] - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Audits Go `.go` source files (and `go.mod` manifests) using [`RuleSet`] and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target `.go` or `go.mod` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing pure-Go and zero-dep rules.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_go_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; scores living templates in `BlockUnit` and modules in `WholeFile`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301]`, `[E-LANG-0302]`, and `[W-LANG-0303]` emitted via [`audit_go_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AGR   ||
pub fn audit_go_content_with_rules(                                                                                  // | || [B.3] FN_AGR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.3] AGR_A1    ||
) {                                                                                                                  // | || [B.3] AGR_SIG   ||
    audit_go_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                              // | || [B.3] AGR_CALL  ||
}                                                                                                                    // | || [B.3] FN_AGRE   ||
/**
 * Audits Go `.go` source files or `go.mod` manifests using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Target `.go` or `go.mod` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after loading `RuleSet::builtin_rev5()` and delegating to [`audit_go_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure convenience entrypoint matching all Wing-7B sibling auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0301]`, `[E-LANG-0302]`, and `[W-LANG-0303]` emitted via [`audit_go_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_AG    ||
pub fn audit_go_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                         // | || [B.3] FN_AG     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.3] AG_DEF    ||
    audit_go_content_with_rules(path, raw, &defaults, report);                                                       // | || [B.3] AG_CALL   ||
}                                                                                                                    // | || [B.3] FN_AGE    ||
/**
 * Evaluates [`GoLeafStatus`] for `go::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `GO_VERIFY_INTERFACE_REV == 5`).
 * - `ready`: `true` when `go_self_audit()` passes cleanly.
 *
 * # Returns
 * [`GoLeafStatus::Halt`] on revision mismatch, [`GoLeafStatus::Proceed`] when ready, else
 * [`GoLeafStatus::Rollback`].
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Returned on revision mismatch.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn eval_go_verify_status(rev: u32, ready: bool) -> GoLeafStatus {                                          // | || [B.3] FN_EV     ||
    if rev != GO_VERIFY_INTERFACE_REV { return GoLeafStatus::Halt; }                                                 // | || [B.3] EV_HALT   ||
    if ready { GoLeafStatus::Proceed } else { GoLeafStatus::Rollback }                                             // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns Go & `go.mod` scan findings into clear pass/fail verdicts and repair hints.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Implements `audit_go_mod_content_scoped`, `audit_go_content_scoped`, and         : || [B.4] INTERMED  ||
// ||   :   rule/default wrappers backed by `DIAG_LANG_GO_0301..0304` while keeping templates warning-free.             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go verify leaf (`0x04`) completing the 3-leaf capsule DAG       : || [B.4] ENGINE    ||
// ||   :   (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Go Verify 4x4 Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Go Verify 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Wing-7B Go verify leaf (`0x04`) 4x4 proof bench, 3 Go template suites & DAR map.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `GO_TYPES_SEALED`, `GO_SCAN_SEALED` & PODs.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `go_self_audit` probing pure Go, CGO, external deps & 5-Block `go.mod`.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `go_verify_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section suite covering pure Go, `go.mod`, 3 template suites & DAR codes.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `go_verify_proof_sheet` (16B POD, 1x eval -> `0x04`).             | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0x04) | 0:AWAIT (Standby) | -1:ROLLBACK (Policy fault) | NULL:HALT (E-LANG-0304).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time ABI Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `GO_TYPES_SEALED == 1`, `GO_SCAN_SEALED == 1`, Rev 5, baton `0x04`, ID & exact 12B/16B PODs.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers interlock `go::verify` downward over `go::types` and `go::scan`.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` assertions verified on every build.                                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton Bit & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Go Verify Calipers ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(GO_TYPES_SEALED == 1 && GO_SCAN_SEALED == 1);                                                // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(GO_VERIFY_INTERFACE_REV == 5 && GO_VERIFY_BATON_BIT == 0x04);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!GO_VERIFY_MODULE_ID.is_empty());                                                            // ==| || [A.1] MID_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DAR_0     ||
    DIAG_LANG_GO_CGO_OR_EXT_DEP.subcode == 301 && DIAG_LANG_GO_PACKAGE_OR_LEAK.subcode == 302,                       // | || [A.1] DAR_1     ||
);                                                                                                                 // ==| || [A.1] DAR_PIN   ||
const _: () = assert!(core::mem::size_of::<GoVerifyFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<GoVerifyProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Internal Go Policy Self-Audit) | Z=0 RUNTIME PROBE ]----------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies clean pure Go + `go.mod`, while CGO, external imports, bare `go.mod` & `require` fail.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Go verifier enforcement in O(1) before `go/mod.rs` or `auditors/mod.rs` proceeds.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory fixture checks preserving canonical `go_self_audit()` signature.                     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Go Verifier Self-Audit ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `go_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory preflight checks for the Go source and `go.mod` auditor.
 *
 * # Arguments
 * None (evaluates 6 built-in pure-Go, CGO, external-import, and `go.mod` fixtures).
 *
 * # Returns
 * `Ok(())` when clean pure Go and 5-Block `go.mod` proceed cleanly while CGO, external imports,
 * bare `go.mod`, and `require` blocks return `T4Verdict::Rollback`.
 *
 * # Errors
 * Returns a static diagnostic string if Go or `go.mod` policy gates drift.
 *
 * # Panics & Invariants
 * Pure in-memory validation with zero disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Exercises `[E-LANG-0301]`, `[E-LANG-0302]`, and escalates drift under `[E-LANG-0304]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn go_self_audit() -> Result<(), &'static str> {                                                                 // | || [A.2] FN_SA     ||
    let valid_go = concat!(                                                                                          // | || [A.2] SA_VG0    ||
        "// BLOCK 1:\n// @role Probe\n// BLOCK 2:\n// Package main probes omnicheck Go rules.\n",                    // | || [A.2] SA_VG1    ||
        "package main\nimport \"fmt\"\n// BLOCK 3:\nfunc run() { fmt.Println(\"ok\") }\n",                           // | || [A.2] SA_VG2    ||
        "// BLOCK 4:\n// BLOCK 5:\n",                                                                                // | || [A.2] SA_VG3    ||
    );                                                                                                               // | || [A.2] SA_VGE    ||
    let mut ok = CheckReport::default();                                                                             // | || [A.2] SA_OK0    ||
    audit_go_content(Path::new("probe.go"), valid_go.as_bytes(), &mut ok);                                           // | || [A.2] SA_OK1    ||
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {                         // | || [A.2] SA_OK2    ||
        return Err("go_src self-audit failed: valid pure Go rejected");                                              // | || [A.2] SA_OK3    ||
    }                                                                                                                // | || [A.2] SA_OKE    ||
    let cgo_go = concat!(                                                                                            // | || [A.2] SA_CG0    ||
        "// BLOCK 1:\n// @role BadCgo\n// BLOCK 2:\n// Package bad uses CGO.\n",                                     // | || [A.2] SA_CG1    ||
        "package main\nimport \"C\"\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                       // | || [A.2] SA_CG2    ||
    );                                                                                                               // | || [A.2] SA_CGE    ||
    let mut bad_cgo = CheckReport::default();                                                                        // | || [A.2] SA_BC0    ||
    audit_go_content(Path::new("cgo.go"), cgo_go.as_bytes(), &mut bad_cgo);                                          // | || [A.2] SA_BC1    ||
    if bad_cgo.verdict() != T4Verdict::Rollback {                                                                    // | || [A.2] SA_BC2    ||
        return Err("go_src self-audit failed: import \"C\" escaped");                                                // | || [A.2] SA_BC3    ||
    }                                                                                                                // | || [A.2] SA_BCE    ||
    let ext_go = concat!(                                                                                            // | || [A.2] SA_EX0    ||
        "// BLOCK 1:\n// @role BadExt\n// BLOCK 2:\n// Package bad uses external dep.\n",                            // | || [A.2] SA_EX1    ||
        "package main\nimport \"github.com/pkg/errors\"\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                   // | || [A.2] SA_EX2    ||
    );                                                                                                               // | || [A.2] SA_EXE    ||
    let mut bad_ext = CheckReport::default();                                                                        // | || [A.2] SA_BE0    ||
    audit_go_content(Path::new("ext.go"), ext_go.as_bytes(), &mut bad_ext);                                          // | || [A.2] SA_BE1    ||
    if bad_ext.verdict() != T4Verdict::Rollback {                                                                    // | || [A.2] SA_BE2    ||
        return Err("go_src self-audit failed: external dotted import escaped");                                      // | || [A.2] SA_BE3    ||
    }                                                                                                                // | || [A.2] SA_BEE    ||
    let valid_mod = concat!(                                                                                         // | || [A.2] SA_VM0    ||
        "// BLOCK 1:\n// @role ModuleManifest\n// BLOCK 2:\n// Module omnicode pins zero deps.\n",                   // | || [A.2] SA_VM1    ||
        "module omnicode/track7/infra/omni\ngo 1.26.0\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                     // | || [A.2] SA_VM2    ||
    );                                                                                                               // | || [A.2] SA_VME    ||
    let mut mod_ok = CheckReport::default();                                                                         // | || [A.2] SA_MO0    ||
    audit_go_content(Path::new("go.mod"), valid_mod.as_bytes(), &mut mod_ok);                                        // | || [A.2] SA_MO1    ||
    if mod_ok.verdict() != T4Verdict::Proceed || !mod_ok.issues.is_empty() {                                         // | || [A.2] SA_MO2    ||
        return Err("go_src self-audit failed: clean 5-block go.mod rejected");                                       // | || [A.2] SA_MO3    ||
    }                                                                                                                // | || [A.2] SA_MOE    ||
    let mut bare_mod = CheckReport::default();                                                                       // | || [A.2] SA_BM0    ||
    let bare_b = b"module omnicode/track7/infra/omni\n\ngo 1.26.0\n";                                                // | || [A.2] SA_BM0B   ||
    audit_go_content(Path::new("go.mod"), bare_b, &mut bare_mod);                                                    // | || [A.2] SA_BM1    ||
    if bare_mod.verdict() != T4Verdict::Rollback {                                                                   // | || [A.2] SA_BM2    ||
        return Err("go_src self-audit failed: bare unframed go.mod escaped");                                        // | || [A.2] SA_BM3    ||
    }                                                                                                                // | || [A.2] SA_BME    ||
    let req_mod = concat!(                                                                                           // | || [A.2] SA_RM0    ||
        "// BLOCK 1:\n// BLOCK 2:\n// Doc.\nmodule x\ngo 1.26.0\n",                                                  // | || [A.2] SA_RM1    ||
        "require github.com/foo/bar v1.0.0\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                // | || [A.2] SA_RM2    ||
    );                                                                                                               // | || [A.2] SA_RME    ||
    let mut mod_bad = CheckReport::default();                                                                        // | || [A.2] SA_MB0    ||
    audit_go_content(Path::new("go.mod"), req_mod.as_bytes(), &mut mod_bad);                                         // | || [A.2] SA_MB1    ||
    if mod_bad.verdict() != T4Verdict::Rollback {                                                                    // | || [A.2] SA_MB2    ||
        return Err("go_src self-audit failed: go.mod require escaped");                                              // | || [A.2] SA_MB3    ||
    }                                                                                                                // | || [A.2] SA_MBE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `go_verify_triad_gate` over revision caliper and publishes 4-Signal Quad + O(1) `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) whenever verifier self-audit breaks before releasing baton `0x04`.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `go_self_audit()` and `eval_go_verify_status(rev, ok)` cleanly.                            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `go_verify_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `go::verify` against ABI revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed leaf ABI revision (expected `GO_VERIFY_INTERFACE_REV == 5`).
 *
 * # Returns
 * [`GoLeafStatus::Halt`] when self-audit fails or `rev != 5`, else [`GoLeafStatus::Proceed`].
 *
 * # Panics & Invariants
 * Fails closed before classifying `rev` if [`go_self_audit`] fails; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]` on self-audit or revision failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn go_verify_triad_gate(rev: u32) -> GoLeafStatus {                                                              // | || [A.3] FN_TG     ||
    if go_self_audit().is_err() { return GoLeafStatus::Halt; }                                                       // | || [A.3] TG_HL     ||
    eval_go_verify_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Go Verify Signal Semantics                          | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=go_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Go Unit Suite | Z=0 UNIT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs full 4-section Go suite covering pure Go, CGO, tabs, `go.mod`, 3 template suites & DAR codes.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `go_src` coverage while locking coded `DIAG_LANG_GO_0301..0304`.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Go Verifier Unit Tests ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    use crate::core::Severity;                                                                                       // | || [A.4] USE_SEV   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying pure stdlib Go and `[go-src]` trace.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when clean pure-Go source passes with zero issues and 1 `[go-src]` trace.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if pure-Go grading or trace formatting drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms `+1:PROCEED` with zero `[E-LANG-0301..0304]` issues.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_go_src_sec1_always_pass_pure_go_and_gomod() {                                                            // | || [A.4] T1_FN     ||
        let src = concat!(                                                                                           // | || [A.4] T1_S0     ||
            "// BLOCK 1:\n// @role Conductor\n// BLOCK 2:\n// Package main runs pure stdlib.\n",                     // | || [A.4] T1_S1     ||
            "package main\nimport (\n    \"fmt\"\n    \"os\"\n)\n// BLOCK 3:\n",                                     // | || [A.4] T1_S2     ||
            "func main() { _, _ = fmt.Println(len(os.Args)) }\n// BLOCK 4:\n// BLOCK 5:\n",                          // | || [A.4] T1_S3     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_R      ||
        audit_go_content(Path::new("cmd/omni/main.go"), src.as_bytes(), &mut r);                                     // | || [A.4] T1_CL     ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);                                               // | || [A.4] T1_1      ||
        assert!(r.issues.is_empty());                                                                                // | || [A.4] T1_2      ||
        assert_eq!(r.traces.len(), 1);                                                                               // | || [A.4] T1_3      ||
        assert!(r.traces[0].contains("[TRACE] [go-src] cmd/omni/main.go:"));                                         // | || [A.4] T1_4      ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting CGO, external deps, hard tabs & old `go.mod`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 5 forbidden Go/`go.mod` fault cases roll back with coded DAR diagnostics.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on any policy bypass.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0301]` (`CGO_OR_EXT_DEP`) and `[E-LANG-0302]` (`PACKAGE_OR_LEAK`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_go_src_sec2_never_fail_rejects_cgo_external_tabs_and_old_gomod() {                                       // | || [A.4] T2_FN     ||
        let cgo_src = concat!(                                                                                       // | || [A.4] T2_S1A    ||
            "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\nimport \"C\"\n",                                          // | || [A.4] T2_S1B    ||
            "// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                                               // | || [A.4] T2_S1C    ||
        );                                                                                                           // | || [A.4] T2_S1E    ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_go_content(Path::new("bad_cgo.go"), cgo_src.as_bytes(), &mut r1);                                      // | || [A.4] T2_C1     ||
        assert_eq!(r1.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_GO_CGO_OR_EXT_DEP)));                         // | || [A.4] T2_A1B    ||
        let ext_src = concat!(                                                                                       // | || [A.4] T2_S2A    ||
            "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\nimport \"golang.org/x/sys\"\n",                           // | || [A.4] T2_S2B    ||
            "// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                                               // | || [A.4] T2_S2C    ||
        );                                                                                                           // | || [A.4] T2_S2E    ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_go_content(Path::new("bad_ext.go"), ext_src.as_bytes(), &mut r2);                                      // | || [A.4] T2_C2     ||
        assert_eq!(r2.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A2     ||
        let tab_src = concat!(                                                                                       // | || [A.4] T2_S3A    ||
            "// BLOCK 1:\n// BLOCK 2:\n// Doc.\npackage p\n// BLOCK 3:\n",                                           // | || [A.4] T2_S3B    ||
            "\tfunc x() {}\n// BLOCK 4:\n// BLOCK 5:\n",                                                             // | || [A.4] T2_S3C    ||
        );                                                                                                           // | || [A.4] T2_S3E    ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        audit_go_content(Path::new("tab.go"), tab_src.as_bytes(), &mut r3);                                          // | || [A.4] T2_C3     ||
        assert_eq!(r3.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A3     ||
        assert!(r3.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_GO_PACKAGE_OR_LEAK)));                        // | || [A.4] T2_A3B    ||
        let mut r4 = CheckReport::default();                                                                         // | || [A.4] T2_R4     ||
        audit_go_content(Path::new("go.mod"), b"module x\n\ngo 1.26.0\n", &mut r4);                                  // | || [A.4] T2_C4     ||
        assert_eq!(r4.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A4     ||
        let old_mod = concat!(                                                                                       // | || [A.4] T2_S5A    ||
            "// BLOCK 1:\n// BLOCK 2:\n// Doc.\nmodule x\ngo 1.21\n",                                                // | || [A.4] T2_S5B    ||
            "// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                                               // | || [A.4] T2_S5C    ||
        );                                                                                                           // | || [A.4] T2_S5E    ||
        let mut r5 = CheckReport::default();                                                                         // | || [A.4] T2_R5     ||
        audit_go_content(Path::new("go.mod"), old_mod.as_bytes(), &mut r5);                                          // | || [A.4] T2_C5     ||
        assert_eq!(r5.verdict(), T4Verdict::Rollback);                                                               // | || [A.4] T2_A5     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking comment immunity and missing GoDoc warning.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when prose mentions of CGO pass and `nodoc.go` emits 1 coded `W-LANG-0303` warning.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if comment immunity breaks or warning code drifts.
     *
     * # Diagnostic & DAR Codes
     * Locks `[W-LANG-0303 | Tryte5 245/0xF5 Await]` (`DIAG_LANG_GO_DOCSTRING_WARN`).
     */                                                                                                              // | || [A.4] DOC_T3A   ||
    #[test]                                                                                                          // | || [A.4] T3A_AT    ||
    fn test_go_src_sec3_invariants_comment_immunity_and_godoc_warn() {                                               // | || [A.4] T3A_FN    ||
        let prose = concat!(                                                                                         // | || [A.4] T3A_P0    ||
            "// BLOCK 1:\n// import \"C\" or github.com/x forbidden.\n// BLOCK 2:\n",                                // | || [A.4] T3A_P1    ||
            "// Package p is pure.\npackage p\n// BLOCK 3:\n",                                                       // | || [A.4] T3A_P2A   ||
            "func f() {}\n// BLOCK 4:\n// BLOCK 5:\n",                                                               // | || [A.4] T3A_P2B   ||
        );                                                                                                           // | || [A.4] T3A_PE    ||
        let mut r_clean = CheckReport::default();                                                                    // | || [A.4] T3A_RC    ||
        audit_go_content(Path::new("clean.go"), prose.as_bytes(), &mut r_clean);                                     // | || [A.4] T3A_CC    ||
        assert_eq!(r_clean.verdict(), T4Verdict::Proceed, "{:?}", r_clean.issues);                                   // | || [A.4] T3A_A1    ||
        assert!(r_clean.issues.is_empty());                                                                          // | || [A.4] T3A_A2    ||
        let nodoc = concat!(                                                                                         // | || [A.4] T3A_ND0   ||
            "// BLOCK 1:\n// BLOCK 2:\npackage p\n// BLOCK 3:\n",                                                    // | || [A.4] T3A_ND1   ||
            "func f() {}\n// BLOCK 4:\n// BLOCK 5:\n",                                                               // | || [A.4] T3A_ND2   ||
        );                                                                                                           // | || [A.4] T3A_NDE   ||
        let mut r_warn = CheckReport::default();                                                                     // | || [A.4] T3A_RW    ||
        audit_go_content(Path::new("nodoc.go"), nodoc.as_bytes(), &mut r_warn);                                      // | || [A.4] T3A_CW    ||
        assert_eq!(r_warn.verdict(), T4Verdict::Proceed);                                                            // | || [A.4] T3A_A3    ||
        assert_eq!(r_warn.issues.len(), 1);                                                                          // | || [A.4] T3A_A4    ||
        assert_eq!(r_warn.issues[0].severity, Severity::Warn);                                                       // | || [A.4] T3A_A5    ||
        assert_eq!(r_warn.issues[0].diag_code, Some(DIAG_LANG_GO_DOCSTRING_WARN));                                   // | || [A.4] T3A_A6    ||
    }                                                                                                                // | || [A.4] T3A_END   ||
    /**
     * Section 3 (`Invariants`) inline test checking all 3 Go template suites & subclass drift.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `pkg`, `gomod`, and `cmd` suites pass with 0 non-crypto errors and mixed
     * subclasses emit coded `DIAG_LANG_GO_PACKAGE_OR_LEAK`.
     *
     * # Panics & Invariants
     * Panics via `assert!` on any template error or subclass bypass.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-0302 | Tryte5 244/0xF4 Rollback]` on cross-block Go subclass mismatch.
     */                                                                                                              // | || [A.4] DOC_T3B   ||
    #[test]                                                                                                          // | || [A.4] T3B_AT    ||
    fn test_go_src_sec3_v020_templates_whole_file_and_subclass_coherence() {                                         // | || [A.4] T3B_FN    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3B_RL    ||
        let meta = include_str!("../../../../../../templates/go/metadata_block.go");                                 // | || [A.4] T3B_MT    ||
        let suites: [(&str, &str, [&str; 4]); 3] = [                                                                 // | || [A.4] T3B_SU0   ||
            ("pkg_block.go", "pkg", [                                                                                // | || [A.4] T3B_S1A   ||
                include_str!("../../../../../../templates/go/opening_block.go"),                                     // | || [A.4] T3B_S1B   ||
                include_str!("../../../../../../templates/go/body_block.go"),                                        // | || [A.4] T3B_S1C   ||
                include_str!("../../../../../../templates/go/audit_block.go"),                                       // | || [A.4] T3B_S1D   ||
                include_str!("../../../../../../templates/go/closing_block.go"),                                     // | || [A.4] T3B_S1E   ||
            ]),                                                                                                      // | || [A.4] T3B_S1X   ||
            ("block_gomod.go", "gomod", [                                                                            // | || [A.4] T3B_S2A   ||
                include_str!("../../../../../../templates/go/opening_block_gomod.go"),                               // | || [A.4] T3B_S2B   ||
                include_str!("../../../../../../templates/go/body_block_gomod.go"),                                  // | || [A.4] T3B_S2C   ||
                include_str!("../../../../../../templates/go/audit_block_gomod.go"),                                 // | || [A.4] T3B_S2D   ||
                include_str!("../../../../../../templates/go/closing_block_gomod.go"),                               // | || [A.4] T3B_S2E   ||
            ]),                                                                                                      // | || [A.4] T3B_S2X   ||
            ("block_cmd.go", "cmd", [                                                                                // | || [A.4] T3B_S3A   ||
                include_str!("../../../../../../templates/go/opening_block_cmd.go"),                                 // | || [A.4] T3B_S3B   ||
                include_str!("../../../../../../templates/go/body_block_cmd.go"),                                    // | || [A.4] T3B_S3C   ||
                include_str!("../../../../../../templates/go/audit_block_cmd.go"),                                   // | || [A.4] T3B_S3D   ||
                include_str!("../../../../../../templates/go/closing_block_cmd.go"),                                 // | || [A.4] T3B_S3E   ||
            ]),                                                                                                      // | || [A.4] T3B_S3X   ||
        ];                                                                                                           // | || [A.4] T3B_SUE   ||
        let placeholder_seal = concat!(                                                                              // | || [A.4] T3B_PS0   ||
            "OMNI-SEAL-V2:<O|C>:<24-HEX-HMAC96>:<48-HEX-CAPSULE>",                                                   // | || [A.4] T3B_PS1   ||
            "                                     ",                                                                 // | || [A.4] T3B_PS2   ||
        );                                                                                                           // | || [A.4] T3B_PSE   ||
        let synth_seal = concat!(                                                                                    // | || [A.4] T3B_SS0   ||
            "OMNI-SEAL-V2:O:0123456789abcdef01234567:",                                                              // | || [A.4] T3B_SS1   ||
            "0123456789abcdef0123456789abcdef0123456789abcdef",                                                      // | || [A.4] T3B_SS2   ||
        );                                                                                                           // | || [A.4] T3B_SSE   ||
        for (name, sub, rest) in suites {                                                                            // | || [A.4] T3B_FOR   ||
            let mut full = meta.replace("<YYYY-MM-DD>", "2026-12-24  ")                                              // | || [A.4] T3B_FL0   ||
                .replace(                                                                                            // | || [A.4] T3B_FL1A  ||
                    "@scripture_kjv <Book Chapter:Verse>", "@scripture_kjv Proverbs 22:28      ",                    // | || [A.4] T3B_FL1B  ||
                )                                                                                                    // | || [A.4] T3B_FL1C  ||
                .replace(                                                                                            // | || [A.4] T3B_FL2A  ||
                    "@scripture_web <Book Chapter:Verse>", "@scripture_web Proverbs 24:3       ",                    // | || [A.4] T3B_FL2B  ||
                )                                                                                                    // | || [A.4] T3B_FL2C  ||
                .replace(placeholder_seal, synth_seal);                                                              // | || [A.4] T3B_FL3   ||
            let dom = match sub { "gomod" => "workspace", "cmd" => "cli", _ => "toolchain" };                        // | || [A.4] T3B_DOM   ||
            if sub != "pkg" {                                                                                        // | || [A.4] T3B_SB0   ||
                let target_a = format!(                                                                              // | || [A.4] T3B_TA0   ||
                    "archetype=go_metadata.{sub} | modules=10 | tags=24 | seal=V2 | no_leak=true",                   // | || [A.4] T3B_TA1   ||
                );                                                                                                   // | || [A.4] T3B_TAE   ||
                let old_a = concat!(                                                                                 // | || [A.4] T3B_OA0   ||
                    "archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true",                     // | || [A.4] T3B_OA1   ||
                    "                  :",                                                                           // | || [A.4] T3B_OA2   ||
                );                                                                                                   // | || [A.4] T3B_OAE   ||
                let pad_a = old_a.len() - 1 - target_a.len();                                                        // | || [A.4] T3B_PA    ||
                full = full.replace(old_a, &format!("{target_a}{}:", " ".repeat(pad_a)));                            // | || [A.4] T3B_RA    ||
                let target_t = format!(                                                                              // | || [A.4] T3B_TT0   ||
                    "domain:{dom} class:go_metadata.{sub} schema_tier:template_schema",                              // | || [A.4] T3B_TT1   ||
                );                                                                                                   // | || [A.4] T3B_TTE   ||
                let old_t = concat!(                                                                                 // | || [A.4] T3B_OT0   ||
                    "domain:toolchain class:go_metadata.pkg schema_tier:template_schema",                            // | || [A.4] T3B_OT1   ||
                    "                               |",                                                              // | || [A.4] T3B_OT2   ||
                );                                                                                                   // | || [A.4] T3B_OTE   ||
                let pad_t = old_t.len() - 1 - target_t.len();                                                        // | || [A.4] T3B_PT    ||
                full = full.replace(old_t, &format!("{target_t}{}|", " ".repeat(pad_t)));                            // | || [A.4] T3B_RT    ||
            }                                                                                                        // | || [A.4] T3B_SBE   ||
            for blk in rest {                                                                                        // | || [A.4] T3B_BF    ||
                full.push('\n');                                                                                     // | || [A.4] T3B_BN    ||
                full.push_str(&blk.replace(                                                                          // | || [A.4] T3B_BR0   ||
                    "<Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]",                                   // | || [A.4] T3B_BR1   ||
                    "Matthew 20:13 (open:WEB) [C97.242]                         ",                                   // | || [A.4] T3B_BR2   ||
                ));                                                                                                  // | || [A.4] T3B_BRE   ||
            }                                                                                                        // | || [A.4] T3B_BFE   ||
            let tpl_path = format!("validator/templates/go/{name}");                                                 // | || [A.4] T3B_TP    ||
            let mut r = CheckReport::default();                                                                      // | || [A.4] T3B_R     ||
            audit_go_content_scoped(                                                                                 // | || [A.4] T3B_CL0   ||
                Path::new(&tpl_path), full.as_bytes(), &rules, ScopeMode::Whole, &mut r,                             // | || [A.4] T3B_CL1   ||
            );                                                                                                       // | || [A.4] T3B_CLE   ||
            let non_crypto_errs: Vec<_> = r.issues.iter().filter(|i| {                                               // | || [A.4] T3B_NC0   ||
                i.severity == Severity::Error && !i.message.contains("OMNI-SEAL-V2 HMAC-96")                         // | || [A.4] T3B_NC1   ||
            }).collect();                                                                                            // | || [A.4] T3B_NCE   ||
            assert!(non_crypto_errs.is_empty(), "{name} WholeFile errors: {non_crypto_errs:?}");                     // | || [A.4] T3B_AS    ||
        }                                                                                                            // | || [A.4] T3B_EFOR  ||
        let mismatched = format!(                                                                                    // | || [A.4] T3B_MM0   ||
            "{}\n{}\n{}\n{}\n{}", meta,                                                                              // | || [A.4] T3B_MM1   ||
            include_str!("../../../../../../templates/go/opening_block_cmd.go"),                                     // | || [A.4] T3B_MM2   ||
            include_str!("../../../../../../templates/go/body_block.go"),                                            // | || [A.4] T3B_MM3   ||
            include_str!("../../../../../../templates/go/audit_block.go"),                                           // | || [A.4] T3B_MM4   ||
            include_str!("../../../../../../templates/go/closing_block.go"),                                         // | || [A.4] T3B_MM5   ||
        );                                                                                                           // | || [A.4] T3B_MME   ||
        let mut r_bad = CheckReport::default();                                                                      // | || [A.4] T3B_RB    ||
        audit_go_content_scoped(                                                                                     // | || [A.4] T3B_CB0   ||
            Path::new("mismatch.go"), mismatched.as_bytes(), &rules, ScopeMode::Whole, &mut r_bad,                   // | || [A.4] T3B_CB1   ||
        );                                                                                                           // | || [A.4] T3B_CBE   ||
        assert!(r_bad.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_GO_PACKAGE_OR_LEAK)));                     // | || [A.4] T3B_AB    ||
    }                                                                                                                // | || [A.4] T3B_END   ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet and `0x04` commit gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `go_verify_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_go_verify_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = go_verify_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = go_verify_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert!(go_self_audit().is_ok());                                                                            // | || [A.4] T4_SA     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_go_verify_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_go_verify_baton(&card), Ok(GO_VERIFY_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `GoVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `go/mod.rs` verify `go::verify` in O(1) without cascading re-evaluations.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `go_verify_flight_card` and `is_go_verify_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `go_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `go::verify` criteria once (`1x`) and synthesizes a 16-byte [`GoVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`go_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`GoVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 304` (`[E-LANG-0304 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn go_verify_proof_sheet() -> GoVerifyProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if GO_TYPES_SEALED == 1 && GO_SCAN_SEALED == 1 && GO_VERIFY_INTERFACE_REV == 5 {                    // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S1E    ||
    let s2: i8 = if go_self_audit().is_ok() { 1 } else { -2 };                                                       // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_go_verify_status(GO_VERIFY_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && GO_VERIFY_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 304 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (GO_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    GoVerifyProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every pure-Go safety check and all 3 living template suites pass cleanly.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, `go_self_audit`, 5 inline tests & 16B Proof.      : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go verify leaf (`0x04`) `rust_audit.lib` bench releasing `0x04` : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `go_verify_flight_card` & `is_go_verify_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_go_verify_rail` & `project_go_verify_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `GO_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_go_verify` & `commit_go_verify_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `GoVerifyFlightCard` via 1x `go_verify_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `go_verify_flight_card` & `is_go_verify_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`GoVerifyFlightCard`] by evaluating [`go_verify_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `go_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`GoVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 304` (`[E-LANG-0304 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn go_verify_flight_card() -> GoVerifyFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = go_verify_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    GoVerifyFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { GO_VERIFY_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `go::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `go_verify_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_go_verify_ready() -> bool { go_verify_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `GoVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Go verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail posture. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_go_verify_rail` & `project_go_verify_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`GoVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0301 | Tryte5 244/0xF4 Rollback]`, `0` -> `[W-LANG-0303 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_go_verify_rail(card: &GoVerifyFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`GoVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoVerifyFlightCard`].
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
pub const fn project_go_verify_tryte5(card: &GoVerifyFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `GO_VERIFY_SEALED = 1` consumed by `go/mod.rs`.                 | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `go/` without recursive runtime audits.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `go/mod.rs` `A.1`.                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `GO_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `go::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `GO_TYPES_SEALED == 1`,
 * `GO_SCAN_SEALED == 1`, and 12B/16B PODs; read by `go/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const GO_VERIFY_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `GO_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_go_verify` pure predicate gating `commit_go_verify_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_go_verify` & `commit_go_verify_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_go_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` in [`commit_go_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_go_verify(card: &GoVerifyFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    GO_VERIFY_SEALED == 1 && card.baton_mask == GO_VERIFY_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_go_verify`] before releasing `GO_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`GoVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(GO_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0304")` whenever [`can_commit_go_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0304 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_GO_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_go_verify_baton(card: &GoVerifyFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_go_verify(card) { Ok(GO_VERIFY_BATON_BIT) } else { Err("E-LANG-0304") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes pure-Go auditing cleanly after verifying 0-dep, tab & Go 1.26 checks.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_go_file*`, `audit_go_content*`, `go_self_audit` & `0x04` baton.   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Go verify (`0x04`) leaf closing with coded DAR & V2 witness.    : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All pure-Go rules, `go.mod` & templates clear `0x04` baton cleanly.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Docstring warning advisory holds cleanly at `0:AWAIT`.                     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : CGO, external import, or tab fault routed cleanly via coded DAR ticket.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Downward seal or `go_self_audit` failure stops closed (`E-LANG-0304`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Judges 21:6 (open:WEB) [C29.62[-+-++]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "The children of Israel grieved for Benjamin their brother, and said, There is one tribe cut off from       : || [C.5] 3RD_TXT   ||
// ||   :    Israel this day."                                                                                          : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
