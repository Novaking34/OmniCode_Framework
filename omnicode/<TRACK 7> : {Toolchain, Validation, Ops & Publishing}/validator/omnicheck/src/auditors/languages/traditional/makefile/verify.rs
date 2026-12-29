// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Makefile Auditor Verify Leaf    | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/makefile/verify.rs                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.makefile.verify               | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.makefile                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0020`) - Makefile Policy Verifier, 2-Class Parity & DAR Emitter (`0x04`)     | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Makefile Capsule)                     | || [M.4] SYSTEM    ||
// || | @role          Enforce Zero-Tab/Zero-Python/2-Class Hub-Forwarder Policy & Emit Coded `DIAG_LANG_MAKE_*`        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Makefile Verify Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit Makefile audit + `makefile_self_audit()` in-memory gate           | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=V2-Sealed Workspace Make  | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: makefile/mod.rs | below: makefile/types.rs + makefile/scan.rs + Rungs 1..6 (`0x007F`)    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces `.RECIPEPREFIX := >` + `.ONESHELL:`, Hub `.PHONY` parity, and Forwarder thinness.    | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_MAKE_0601..0604` while grading legacy `gnu_makefile` `-1:OUTDATED`.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 28:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "For with stammering lips and another tongue will he speak to this people."                                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Corinthians 14:13                                                                            : || [Z:-1] WEB (+1) ||
// ||   :   "Therefore let him who speaks in another language pray that he may interpret."                              : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C74.193[+0-00]] (Isaiah 28:11) | [C118.17[--0++]] (1 Corinthians 14:13) dual-witness anchor   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Makefile policy verification interprets every verb clearly so builders never hit tab traps     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:82c62f3bd84e42bdaa7596b7:a7c59812db9abb8002914164d8ae68995af1854887816018      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns Makefile scan results into clear verdicts confirming zero literal tabs, zero   : || [M.8] HUMAN     ||
// ||   :     Python calls, and matched one-word verbs between the root forwarder and `omnicode/Makefile` hub.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_makefile_content_with_rules`, `audit_makefile_file*`,        : || [M.8] INTERMED  ||
// ||   :     `audit_makefile_block_unit_with_rules`, and `makefile_self_audit()` backed by `DIAG_LANG_MAKE_0601..0604`.: || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Makefile verify leaf (`0x04`) completing the 3-leaf capsule   : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Makefile verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Makefile Policy Verifier Intake   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Makefile Verify Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Makefile verifier leaf (`0x04`) grading Hub/Forwarder & 5-Block gates.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping GNU Make rules & DAR codes.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `makefile::{types,scan}`, Rung 6 framework & Rung 3/4 core.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x04` & canonical `MAKEFILE_VERIFY_MODULE_ID`.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `MakefileVerifyFlightCard` & 16B `MakefileVerifyProofSheet`.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Makefile verifier leaf (`0x04`), Zero-Tab, Zero-Python & Hub/Forwarder rules.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates all `CheckReport` emissions and coded `DIAG_LANG_MAKE_*` tickets into one clean leaf.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `makefile::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B Makefile verifier leaf (`0x04`) enforcing Zero-Tab `.RECIPEPREFIX := >`, `.ONESHELL:`,
 * Zero-Python Four-Language discipline, Class A Hub vs Class B Forwarder separation, `.PHONY`
 * coverage, and Rung 6 5-Block dispatch.
 *
 * # Architectural Role
 * Consumes `makefile::types` (`0x01`) and `makefile::scan` (`0x02`) downward, dispatching Rung 6
 * framework auditors (`metadata..closing`) and emitting structured `DIAG_LANG_MAKE_*` tickets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`: Tabs, `\` continuations, `.RECIPEPREFIX`, shebang.
 * - `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]`: Forwarder delegation or Hub target duplication.
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Python calls, colon `<TRACK>`, `.PHONY` orphans.
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Self-audit failure (`makefile_self_audit`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (`makefile::{types,scan}` + Rungs 1..6) | Z=0 FIREWALL ]---------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung 6 framework auditors, `core`, `rules`, `makefile::scan`, and `makefile::types`.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees acyclic downward verification with zero sibling language imports.                        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports locked by Block 4 `A.1` assertions (`MAKEFILE_TYPES_SEALED && MAKEFILE_SCAN_SEALED`). | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `makefile::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_AUD   ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_BDY   ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_CLS   ||
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};                                            // | || [O.2] USE_META  ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_OPN   ||
use crate::core::{                                                                                                   // | || [O.2] USE_COR0  ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                  // | || [O.2] USE_COR1  ||
};                                                                                                                   // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::scan::{MAKEFILE_SCAN_SEALED, scan_makefile_source};                                                       // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD, DIAG_LANG_MAKE_PHONY_OR_SHELL, DIAG_LANG_MAKE_RECIPE_OR_TAB,                    // | || [O.2] USE_TY1   ||
    MAKEFILE_TYPES_SEALED, MakefileLeafStatus, Tryte5Trunk,                                                          // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and canonical `MAKEFILE_VERIFY_MODULE_ID`.                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies verifier leaf identity and baton bit for `makefile/mod.rs` 3-leaf rollup (`0x07`).        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `MAKEFILE_TYPES_SEALED` & `SCAN_SEALED`.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `makefile::verify`.
 *
 * # Value & Invariants
 * Fixed at `5`; checked by Block 3 status gate and Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf baton commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MAKEFILE_VERIFY_INTERFACE_REV: u32 = 5;                                                                  // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `makefile::verify` (`0x04`) within `0x07` Makefile closure.
 *
 * # Value & Invariants
 * Bit `0x04` OR-combined with `makefile::types` (`0x01`) and `makefile::scan` (`0x02`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MAKEFILE_VERIFY_BATON_BIT: u32 = 0x04;                                                                   // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical module identifier for the Wing-7B Makefile verifier leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MAKEFILE_VERIFY_MODULE_ID: &str =                                                                          // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.makefile.verify";                                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines zero-padding 12B `MakefileVerifyFlightCard` and 16B `MakefileVerifyProofSheet`.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `makefile/mod.rs` O(1) stack-only proof of verifier health without heap allocation.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `MakefileVerifyFlightCard` & 16B `MakefileVerifyProofSheet` ] - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `makefile::verify` readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `604` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MakefileVerifyFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `604` on self-audit halt).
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
     * Leaf ordinal inside the Makefile capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `makefile::verify`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `604` (`E-LANG-0604`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 604`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MakefileVerifyProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `604` (`E-LANG-0604`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`Always Pass`) static pin verification verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`Never Fail`) self-audit validation verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`Invariants`) verifier triad verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 (`Emergence`) earned-seal emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity bit (`+1` valid, `-2` halted).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Formal soundness bit (`+1` sound, `0` await, `-1` unsound).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Collapsed minimum quad-state T4 verdict across Sections 1..4.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model | O.6: Intake Posture Gate (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - + || [O.5..6] MODEL  ||
// ||   : For Everyday Builders: Verifies GNU Makefiles cleanly so one-word `make` verbs stay safe across every OS.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces `.RECIPEPREFIX := >`, `.ONESHELL:`, Zero-Python, Hub vs Forwarder &     : || [O.5] INTERMED  ||
// ||   :   `.PHONY` coverage using coded `DIAG_LANG_MAKE_*` DAR tickets (`0601..0604`).                                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x04`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `MAKEFILE_TYPES_SEALED == 1 && MAKEFILE_SCAN_SEALED == 1` interlock inside Static Hemisphere X.             : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=verify_leaf | zero_deps=true | no_leak=true  : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Makefile Policy Engine                   | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Scoped Verifier | [B.2] Wrappers & Gate | [B.3] Contract                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.3 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Scoped Verifier : `audit_makefile_content_scoped` emitting coded `DIAG_LANG_MAKE_*`.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Wrappers & Gate : `audit_makefile_content_with_rules`, `audit_makefile_content`, `eval_*`.   | || [B.0] ITEM_2    ||
// || | - [B.3] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Primary Scoped GNU Makefile Policy Verifier | Z=0 MAKEFILE_VERIFY ]---------------------------+ || [B.1] MAKE_VER  ||
// || | DOC: WHAT - Audits GNU Makefiles (`Makefile`, `omnicode/Makefile`, `*.mk`) with explicit `ScopeMode`.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Zero-Tab, Zero-Backslash, Zero-Python, Hub/Forwarder split, `.PHONY` & Rung 6 5-Block.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Grades `scan_makefile_source` findings onto `DIAG_LANG_MAKE_*` (`0601..0603`) + 5-Block dispatch.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Primary Scoped GNU Makefile Auditor ([MIN/REQ]) ]-------------------------------------------------- | || [B.1.1] VER_FN  ||
// || | - - [ Group B.1.1.a: `audit_makefile_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits a GNU `Makefile` or `*.mk` template with explicit [`ScopeMode`], emitting coded
 * `DIAG_LANG_MAKE_*` DAR tickets across Zero-Tab, Zero-Python, Hub/Forwarder, and 5-Block gates.
 *
 * # Arguments
 * - `path`: Target Makefile or `.mk` template path.
 * - `raw`: Raw file bytes to inspect for UTF-8, ASCII, framing, recipes, and targets.
 * - `rules`: Active [`RuleSet`] governing GNU Make policy flags.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and `[makefile]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR tickets.
 *
 * # Panics & Invariants
 * Never panics on non-UTF-8 bytes, malformed targets, or single-block prefabs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`: Tabs, `\` continuations, shebang, Block 2 flags.
 * - `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]`: Class A Hub / Class B Forwarder & Block 4/5 hooks.
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Python calls, colon `<TRACK>`, `.PHONY` orphans.
 */                                                                                                                  // | || [B.1] DOC_AMS   ||
pub fn audit_makefile_content_scoped(                                                                                // | || [B.1] FN_AMS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] AMS_A1    ||
) {                                                                                                                  // | || [B.1] AMS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] AMS_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.1] AMS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.1] AMS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.1] AMS_HYG   ||
        return;                                                                                                      // | || [B.1] AMS_HYGR  ||
    };                                                                                                               // | || [B.1] AMS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.1] AMS_SC1   ||
    let out = scan_makefile_source(path, &text, rules);                                                              // | || [B.1] AMS_OUT   ||
    if out.has_shebang {                                                                                             // | || [B.1] AMS_SH0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_SH1   ||
            path, Some(1), DIAG_LANG_MAKE_RECIPE_OR_TAB,                                                             // | || [B.1] AMS_SH2   ||
            "Makefile must remain W^X passive (`#!` shebang forbidden)",                                             // | || [B.1] AMS_SH3   ||
        );                                                                                                           // | || [B.1] AMS_SH4   ||
    }                                                                                                                // | || [B.1] AMS_SHE   ||
    for &ln in &out.tab_lines {                                                                                      // | || [B.1] AMS_TB0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_TB1   ||
            path, Some(ln), DIAG_LANG_MAKE_RECIPE_OR_TAB,                                                            // | || [B.1] AMS_TB2   ||
            "Makefile contains forbidden literal TAB (0x09); use `.RECIPEPREFIX := >`",                              // | || [B.1] AMS_TB3   ||
        );                                                                                                           // | || [B.1] AMS_TB4   ||
    }                                                                                                                // | || [B.1] AMS_TBE   ||
    for &ln in &out.backslash_lines {                                                                                // | || [B.1] AMS_BS0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_BS1   ||
            path, Some(ln), DIAG_LANG_MAKE_RECIPE_OR_TAB,                                                            // | || [B.1] AMS_BS2   ||
            "Makefile active line uses forbidden `\\` continuation inside Option A frame",                           // | || [B.1] AMS_BS3   ||
        );                                                                                                           // | || [B.1] AMS_BS4   ||
    }                                                                                                                // | || [B.1] AMS_BSE   ||
    for &ln in &out.python_lines {                                                                                   // | || [B.1] AMS_PY0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_PY1   ||
            path, Some(ln), DIAG_LANG_MAKE_PHONY_OR_SHELL,                                                           // | || [B.1] AMS_PY2   ||
            "Makefile invokes forbidden Python command (Four-Language Line in the Sand)",                            // | || [B.1] AMS_PY3   ||
        );                                                                                                           // | || [B.1] AMS_PY4   ||
    }                                                                                                                // | || [B.1] AMS_PYE   ||
    for &ln in &out.track_colon_lines {                                                                              // | || [B.1] AMS_TK0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_TK1   ||
            path, Some(ln), DIAG_LANG_MAKE_PHONY_OR_SHELL,                                                           // | || [B.1] AMS_TK2   ||
            concat!(                                                                                                 // | || [B.1] AMS_TK3A  ||
                "Colon-bearing `<TRACK N>` path forbidden in GNU Make target/prerequisite; ",                        // | || [B.1] AMS_TK3B  ||
                "route via `target/.aliases/`",                                                                      // | || [B.1] AMS_TK3C  ||
            ),                                                                                                       // | || [B.1] AMS_TK3D  ||
        );                                                                                                           // | || [B.1] AMS_TK4   ||
    }                                                                                                                // | || [B.1] AMS_TKE   ||
    if scope.has_block(2) {                                                                                          // | || [B.1] AMS_B2    ||
        if rules.makefile_require_recipeprefix && !out.saw_recipeprefix {                                            // | || [B.1] AMS_RP0   ||
            report.push_coded_error(                                                                                 // | || [B.1] AMS_RP1   ||
                path, None, DIAG_LANG_MAKE_RECIPE_OR_TAB,                                                            // | || [B.1] AMS_RP2   ||
                "Makefile Block 2 missing `$(eval .RECIPEPREFIX := >)` / `.RECIPEPREFIX`",                           // | || [B.1] AMS_RP3   ||
            );                                                                                                       // | || [B.1] AMS_RP4   ||
        }                                                                                                            // | || [B.1] AMS_RPE   ||
        if rules.makefile_require_oneshell && !out.saw_oneshell {                                                    // | || [B.1] AMS_OS0   ||
            report.push_coded_error(                                                                                 // | || [B.1] AMS_OS1   ||
                path, None, DIAG_LANG_MAKE_RECIPE_OR_TAB,                                                            // | || [B.1] AMS_OS2   ||
                "Makefile Block 2 missing `.ONESHELL:` declaration",                                                 // | || [B.1] AMS_OS3   ||
            );                                                                                                       // | || [B.1] AMS_OS4   ||
        }                                                                                                            // | || [B.1] AMS_OSE   ||
    }                                                                                                                // | || [B.1] AMS_B2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.1] AMS_B3    ||
        if out.is_forwarder {                                                                                        // | || [B.1] AMS_FW0   ||
            if !out.saw_forwarder_delegation {                                                                       // | || [B.1] AMS_FW1   ||
                report.push_coded_error(                                                                             // | || [B.1] AMS_FW1A  ||
                    path, None, DIAG_LANG_MAKE_CLASS_OR_FORWARD,                                                     // | || [B.1] AMS_FW1B  ||
                    "Class B Makefile forwarder Block 3 missing `$(MAKE) -C ...` delegation",                        // | || [B.1] AMS_FW1C  ||
                );                                                                                                   // | || [B.1] AMS_FW1E  ||
            }                                                                                                        // | || [B.1] AMS_FW1X  ||
            let non_gw: Vec<&String> = out.block3_literal_targets.iter()                                             // | || [B.1] AMS_NG0   ||
                .filter(|t| !matches!(t.as_str(), "default" | "help")).collect();                                    // | || [B.1] AMS_NG1   ||
            if !non_gw.is_empty() {                                                                                  // | || [B.1] AMS_NG2   ||
                report.push_coded_error(                                                                             // | || [B.1] AMS_NG3A  ||
                    path, None, DIAG_LANG_MAKE_CLASS_OR_FORWARD,                                                     // | || [B.1] AMS_NG3B  ||
                    format!(                                                                                         // | || [B.1] AMS_NG3C  ||
                        "Class B Makefile forwarder duplicates Hub target(s) in Block 3: {:?}",                      // | || [B.1] AMS_NG3D  ||
                        non_gw,                                                                                      // | || [B.1] AMS_NG3E  ||
                    ),                                                                                               // | || [B.1] AMS_NG3F  ||
                );                                                                                                   // | || [B.1] AMS_NG3G  ||
            }                                                                                                        // | || [B.1] AMS_NGE   ||
        } else {                                                                                                     // | || [B.1] AMS_HB0   ||
            if out.defined_targets.is_empty() && !scope.is_template_schema() {                                       // | || [B.1] AMS_HB1   ||
                report.push_coded_error(                                                                             // | || [B.1] AMS_HB1A  ||
                    path, None, DIAG_LANG_MAKE_CLASS_OR_FORWARD,                                                     // | || [B.1] AMS_HB1B  ||
                    "Class A Makefile hub Block 3 defines zero recipe targets",                                      // | || [B.1] AMS_HB1C  ||
                );                                                                                                   // | || [B.1] AMS_HB1E  ||
            }                                                                                                        // | || [B.1] AMS_HB1X  ||
            for phony in &out.phony_targets {                                                                        // | || [B.1] AMS_PH0   ||
                let absent = (phony == "makefile-audit" && !scope.has_block(4))                                      // | || [B.1] AMS_PH1   ||
                    || (phony == "makefile-ready" && !scope.has_block(5));                                           // | || [B.1] AMS_PH2   ||
                if !absent && !out.defined_targets.contains(phony) {                                                 // | || [B.1] AMS_PH3   ||
                    report.push_coded_error(                                                                         // | || [B.1] AMS_PH4A  ||
                        path, None, DIAG_LANG_MAKE_PHONY_OR_SHELL,                                                   // | || [B.1] AMS_PH4B  ||
                        format!(                                                                                     // | || [B.1] AMS_PH4C  ||
                            "Makefile `.PHONY` target '{}' has no matching rule definition", phony,                  // | || [B.1] AMS_PH4D  ||
                        ),                                                                                           // | || [B.1] AMS_PH4E  ||
                    );                                                                                               // | || [B.1] AMS_PH4F  ||
                }                                                                                                    // | || [B.1] AMS_PH3E  ||
            }                                                                                                        // | || [B.1] AMS_PHE   ||
        }                                                                                                            // | || [B.1] AMS_HBE   ||
    }                                                                                                                // | || [B.1] AMS_B3E   ||
    if scope.has_block(4) && !out.saw_makefile_audit && !text.contains("makefile-audit") {                           // | || [B.1] AMS_B4    ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_B4A   ||
            path, None, DIAG_LANG_MAKE_CLASS_OR_FORWARD,                                                             // | || [B.1] AMS_B4B   ||
            "Makefile Block 4 missing live `makefile-audit` verification gate",                                      // | || [B.1] AMS_B4C   ||
        );                                                                                                           // | || [B.1] AMS_B4E   ||
    }                                                                                                                // | || [B.1] AMS_B4X   ||
    if scope.has_block(5) && !out.saw_makefile_ready && !text.contains("makefile-ready") {                           // | || [B.1] AMS_B5    ||
        report.push_coded_error(                                                                                     // | || [B.1] AMS_B5A   ||
            path, None, DIAG_LANG_MAKE_CLASS_OR_FORWARD,                                                             // | || [B.1] AMS_B5B   ||
            "Makefile Block 5 missing live `makefile-ready` readiness probe",                                        // | || [B.1] AMS_B5C   ||
        );                                                                                                           // | || [B.1] AMS_B5E   ||
    }                                                                                                                // | || [B.1] AMS_B5X   ||
    if scope.has_block(1) {                                                                                          // | || [B.1] AMS_FWB1  ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);                        // | || [B.1] AMS_FWB1C ||
    }                                                                                                                // | || [B.1] AMS_FWB1E ||
    if scope.has_block(2) {                                                                                          // | || [B.1] AMS_FWB2  ||
        audit_opening_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);                         // | || [B.1] AMS_FWB2C ||
    }                                                                                                                // | || [B.1] AMS_FWB2E ||
    if scope.has_block(3) {                                                                                          // | || [B.1] AMS_FWB3  ||
        audit_body_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);                            // | || [B.1] AMS_FWB3C ||
    }                                                                                                                // | || [B.1] AMS_FWB3E ||
    if scope.has_block(4) {                                                                                          // | || [B.1] AMS_FWB4  ||
        audit_audit_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);                           // | || [B.1] AMS_FWB4C ||
    }                                                                                                                // | || [B.1] AMS_FWB4E ||
    if scope.has_block(5) {                                                                                          // | || [B.1] AMS_FWB5  ||
        audit_closing_scoped(path, &text, MetadataFileKind::Makefile, rules, scope, report);                         // | || [B.1] AMS_FWB5C ||
    }                                                                                                                // | || [B.1] AMS_FWB5E ||
    let role_tag = if out.is_forwarder { "forwarder" } else { "hub" };                                               // | || [B.1] AMS_RTG   ||
    let scope_tag = match scope {                                                                                    // | || [B.1] AMS_STG0  ||
        AuditScope::WholeFile => "whole",                                                                            // | || [B.1] AMS_STG1  ||
        AuditScope::BlockUnit { .. } => "block",                                                                     // | || [B.1] AMS_STG2  ||
    };                                                                                                               // | || [B.1] AMS_STGE  ||
    report.push_trace(                                                                                               // | || [B.1] AMS_TR0   ||
        "makefile", path,                                                                                            // | || [B.1] AMS_TR1   ||
        format!(                                                                                                     // | || [B.1] AMS_TR2   ||
            "{} lines ({role_tag}, scope={scope_tag}, mask=0x{:02X}, targets={})",                                   // | || [B.1] AMS_TR3   ||
            text.lines().count(), scope.present_mask(), out.defined_targets.len(),                                   // | || [B.1] AMS_TR4   ||
        ),                                                                                                           // | || [B.1] AMS_TR5   ||
    );                                                                                                               // | || [B.1] AMS_TRE   ||
}                                                                                                                    // | || [B.1] FN_AMSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Convenience Wrappers & Leaf Status Gate | Z=0 WRAPPERS ]------------------------------------+ || [B.2] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_makefile_content_with_rules`, `audit_makefile_content`, and `eval_makefile_verify*`. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of existing caller signatures across CLI, `track`, and tests.                        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers delegating cleanly into `audit_makefile_content_scoped` with `ScopeMode::Auto`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Public Makefile Audit Wrappers & Pure Verifier Status Gate ([STD]) ]------------------------------- | || [B.2.1] WRP_FNS ||
// || | - - [ Group B.2.1.a: `audit_makefile_content*` & `eval_makefile_verify_status` ] - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Audits a GNU `Makefile` or `*.mk` file using loaded `rules` and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target Makefile or `.mk` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing GNU Make policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_makefile_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; auto-detects single-block template prefabs vs full 5-Block Makefiles.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601]`, `[E-LANG-0602]`, and `[E-LANG-0603]` emitted via scoped audit.
 */                                                                                                                  // | || [B.2] DOC_AMR   ||
pub fn audit_makefile_content_with_rules(                                                                            // | || [B.2] FN_AMR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.2] AMR_A1    ||
) {                                                                                                                  // | || [B.2] AMR_SIG   ||
    audit_makefile_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                        // | || [B.2] AMR_CL    ||
}                                                                                                                    // | || [B.2] FN_AMRE   ||
/**
 * Audits a GNU `Makefile` or `*.mk` file using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Target Makefile or `.mk` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after loading `RuleSet::builtin_rev5()` and delegating to
 * [`audit_makefile_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; pure convenience entrypoint matching all Wing-7B sibling auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601]`, `[E-LANG-0602]`, and `[E-LANG-0603]` emitted via scoped audit.
 */                                                                                                                  // | || [B.2] DOC_AM    ||
pub fn audit_makefile_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                   // | || [B.2] FN_AM     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.2] AM_DEF    ||
    audit_makefile_content_with_rules(path, raw, &defaults, report);                                                 // | || [B.2] AM_CL     ||
}                                                                                                                    // | || [B.2] FN_AME    ||
/**
 * Evaluates [`MakefileLeafStatus`] for `makefile::verify` from ABI revision and self-audit state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward seals and `makefile_self_audit()` hold cleanly.
 *
 * # Returns
 * - [`MakefileLeafStatus::Halt`] (`-2`) if lower seals fail or `rev != 5`.
 * - [`MakefileLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`MakefileLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_makefile_verify_status(rev: u32, ready: bool) -> MakefileLeafStatus {                              // | || [B.2] FN_EV     ||
    if MAKEFILE_TYPES_SEALED != 1 || MAKEFILE_SCAN_SEALED != 1                                                       // | || [B.2] EV_H0     ||
        || rev != MAKEFILE_VERIFY_INTERFACE_REV                                                                      // | || [B.2] EV_H1     ||
    { MakefileLeafStatus::Halt }                                                                                     // | || [B.2] EV_H2     ||
    else if !ready { MakefileLeafStatus::Rollback }                                                                  // | || [B.2] EV_R      ||
    else { MakefileLeafStatus::Proceed }                                                                           // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.3] WHY       ||
// ||   : For Everyday Builders: Enforces clear GNU Make rules so root & `omnicode/` Makefiles never break silently.    : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Routes `scan_makefile_source` findings & Rung 6 5-Block checks onto structured   : || [B.3] INTERMED  ||
// ||   :   `DIAG_LANG_MAKE_*` DAR tickets while preserving every legacy public entrypoint verbatim.                    : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) downward-interlocked on                : || [B.3] ENGINE    ||
// ||   :   `MAKEFILE_TYPES_SEALED == 1 && MAKEFILE_SCAN_SEALED == 1` ahead of Block 4 self-audit and 16B Proof Sheet.  : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking `MAKEFILE_TYPES_SEALED`, `SCAN` & PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `makefile_self_audit()` verifying nominal Hub & TAB fault inversion.         | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `makefile_verify_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving Hub, Forwarder, faults & `0x04` commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `makefile_verify_proof_sheet()` (1x eval -> `0x04` baton).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `MAKEFILE_TYPES_SEALED`, `MAKEFILE_SCAN_SEALED`, Rev 5, baton `0x04` & 12B/16B PODs.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower Makefile seal, DAR code, or POD size drifts.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at compile time.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seals, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Makefile Verify Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(MAKEFILE_TYPES_SEALED == 1 && MAKEFILE_SCAN_SEALED == 1);                                    // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(MAKEFILE_VERIFY_INTERFACE_REV == 5 && MAKEFILE_VERIFY_BATON_BIT == 0x04);                    // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MAKEFILE_VERIFY_MODULE_ID.is_empty());                                                      // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_MAKE_RECIPE_OR_TAB.subcode == 601);                                                // ==| || [A.1] D601_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D602_0    ||
    DIAG_LANG_MAKE_CLASS_OR_FORWARD.subcode == 602                                                                   // | || [A.1] D602_1    ||
        && DIAG_LANG_MAKE_PHONY_OR_SHELL.subcode == 603                                                              // | || [A.1] D603_1    ||
        && super::types::DIAG_LANG_MAKE_SELF_AUDIT_HALT.subcode == 604,                                              // | || [A.1] D604_1    ||
);                                                                                                                 // ==| || [A.1] D604_E    ||
const _: () = assert!(core::mem::size_of::<MakefileVerifyFlightCard>() == 12);                                     // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MakefileVerifyProofSheet>() == 16);                                     // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean Hub approval and literal TAB rejection strictly in memory without disk I/O.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves canonical `makefile_self_audit()` exported verbatim by `makefile/mod.rs`.                 | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `audit_makefile_content_with_rules` on nominal Hub and TAB-injected fixture in memory.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public In-Memory `makefile_self_audit` Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `makefile_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies nominal Hub/Forwarder grading and zero-tab/backslash/Python fault inversion strictly in
 * memory without touching disk.
 *
 * # Arguments
 * None (validates compiled Makefile verifier rules against nominal and TAB-injected fixtures).
 *
 * # Returns
 * `Ok(())` when the nominal Hub returns `Proceed` and TAB injection returns `Rollback`.
 *
 * # Errors
 * Returns a static `[E-LANG-0604]` diagnostic string if nominal or fault checks fail.
 *
 * # Panics & Invariants
 * Pure in-memory self-audit with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`: Tested via literal TAB (`0x09`) injection.
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Returned if self-audit invariants drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn makefile_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok_hub = concat!(                                                                                            // | || [A.2] SA_H0     ||
        "# BLOCK 1:\n# BLOCK 2:\n$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n",                                          // | || [A.2] SA_H1     ||
        "# BLOCK 3:\n.PHONY: status\nstatus:\n> @echo ok\n",                                                         // | || [A.2] SA_H2     ||
        "# BLOCK 4:\n.PHONY: makefile-audit\nmakefile-audit:\n> @echo audit\n",                                      // | || [A.2] SA_H3     ||
        "# BLOCK 5:\n.PHONY: makefile-ready\nmakefile-ready:\n> @echo READY\n",                                      // | || [A.2] SA_H4     ||
    );                                                                                                               // | || [A.2] SA_HE     ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_ROK    ||
    audit_makefile_content_with_rules(                                                                               // | || [A.2] SA_C1     ||
        Path::new("Makefile"), ok_hub.as_bytes(), &rules, &mut r_ok,                                                 // | || [A.2] SA_C2     ||
    );                                                                                                               // | || [A.2] SA_C3     ||
    if r_ok.verdict() != T4Verdict::Proceed {                                                                        // | || [A.2] SA_E10    ||
        return Err("[E-LANG-0604] makefile self-audit failed: nominal hub rejected");                                // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let bad_tab = ok_hub.replace("> @echo ok", "\t@echo ok");                                                        // | || [A.2] SA_BT     ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RBD    ||
    audit_makefile_content_with_rules(                                                                               // | || [A.2] SA_C4     ||
        Path::new("Makefile"), bad_tab.as_bytes(), &rules, &mut r_bad,                                               // | || [A.2] SA_C5     ||
    );                                                                                                               // | || [A.2] SA_C6     ||
    let coded = r_bad.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MAKE_RECIPE_OR_TAB));                      // | || [A.2] SA_CD     ||
    if r_bad.verdict() != T4Verdict::Rollback || !coded {                                                            // | || [A.2] SA_E20    ||
        return Err("[E-LANG-0604] makefile self-audit failed: literal TAB escaped");                                 // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `makefile_verify_triad_gate(rev)` and pins the 4-row `DIAG_LANG_MAKE_*` DAR ledger.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `makefile_self_audit()` then `eval_makefile_verify_status(rev, true)`.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `makefile_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `makefile_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Wing-7B `makefile::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`MakefileLeafStatus::Proceed`] when `makefile_self_audit()` passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn makefile_verify_triad_gate(rev: u32) -> MakefileLeafStatus {                                                  // | || [A.3] FN_TG     ||
    if makefile_self_audit().is_err() { return MakefileLeafStatus::Halt; }                                           // | || [A.3] TG_SA     ||
    eval_makefile_verify_status(rev, true)                                                                         // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | DAR_LEDGER : E-LANG-0601 (Tab/BS/RP) | E-LANG-0602 (Hub/Fwd) | E-LANG-0603 (Py/Track/Phony) | E-LANG-0604       | || [A.3] DAR_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs all migrated Makefile tests (Hub, Forwarder, faults, quoted grep, scope guard & 0x04 commit).  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy Makefile verification coverage plus coded `DIAG_LANG_MAKE_*` assertions.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `makefile::verify` Unit Suite ([STD]) ]----------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Returns a minimal compliant Class A Hub Makefile fixture for unit verification.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * Static string containing Blocks `1..5`, `.RECIPEPREFIX := >`, `.ONESHELL:`, and hooks.
     *
     * # Panics & Invariants
     * Pure static fixture constructor; never panics.
     *
     * # Diagnostic & DAR Codes
     * Baseline nominal `+1:PROCEED` Hub fixture for Section `1..3` tests.
     */                                                                                                              // | || [A.4] DOC_HUB   ||
    fn sample_clean_hub() -> &'static str {                                                                          // | || [A.4] FN_HUB    ||
        concat!(                                                                                                     // | || [A.4] HB_0      ||
            "# BLOCK 1:\n# BLOCK 2:\n$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n",                                      // | || [A.4] HB_1      ||
            "# BLOCK 3:\n.PHONY: status\nstatus:\n> @echo ok\n",                                                     // | || [A.4] HB_2      ||
            "# BLOCK 4:\n.PHONY: makefile-audit\nmakefile-audit:\n> @echo audit\n",                                  // | || [A.4] HB_3      ||
            "# BLOCK 5:\n.PHONY: makefile-ready\nmakefile-ready:\n> @echo READY\n",                                  // | || [A.4] HB_4      ||
        )                                                                                                          // ==| || [A.4] HB_E      ||
    }                                                                                                                // | || [A.4] FN_HUBE   ||
    /**
     * Returns a minimal compliant Class B root Forwarder Makefile fixture for unit verification.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * Static string declaring `makefile_opening.forwarder` and `$(MAKE) -C omnicode` delegation.
     *
     * # Panics & Invariants
     * Pure static fixture constructor; never panics.
     *
     * # Diagnostic & DAR Codes
     * Baseline nominal `+1:PROCEED` Forwarder fixture for Section 1 tests.
     */                                                                                                              // | || [A.4] DOC_FWD   ||
    fn sample_clean_forwarder() -> &'static str {                                                                    // | || [A.4] FN_FWD    ||
        concat!(                                                                                                     // | || [A.4] FW_0      ||
            "# BLOCK 1:\n# BLOCK 2:\n",                                                                              // | || [A.4] FW_1      ||
            "# @intake_posture class=makefile_opening.forwarder | zero_tab=true\n",                                  // | || [A.4] FW_2      ||
            "$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n# BLOCK 3:\n$(OMNI_TARGETS):\n",                                // | || [A.4] FW_3      ||
            "> @$(MAKE) -C omnicode --no-print-directory $@\n",                                                      // | || [A.4] FW_4      ||
            "# BLOCK 4:\n# makefile-audit delegated via omnicode/Makefile\n",                                        // | || [A.4] FW_5      ||
            "# BLOCK 5:\n# makefile-ready delegated via omnicode/Makefile\n",                                        // | || [A.4] FW_6      ||
        )                                                                                                          // ==| || [A.4] FW_E      ||
    }                                                                                                                // | || [A.4] FN_FWDE   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying nominal Class A Hub and Class B Forwarder.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when both Hub and Forwarder fixtures evaluate to `T4Verdict::Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if either nominal fixture reports unexpected errors.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` with zero `DIAG_LANG_MAKE_*` issues.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_makefile_sec1_always_pass_hub_and_forwarder() {                                                          // | || [A.4] T1_FN     ||
        let mut r_hub = CheckReport::default();                                                                      // | || [A.4] T1_RH     ||
        audit_makefile_content(Path::new("Makefile"), sample_clean_hub().as_bytes(), &mut r_hub);                    // | || [A.4] T1_CH     ||
        assert_eq!(r_hub.verdict(), T4Verdict::Proceed, "{:?}", r_hub.issues);                                       // | || [A.4] T1_A1     ||
        let mut r_fwd = CheckReport::default();                                                                      // | || [A.4] T1_RF     ||
        audit_makefile_content(                                                                                      // | || [A.4] T1_CF0    ||
            Path::new("Makefile"), sample_clean_forwarder().as_bytes(), &mut r_fwd,                                  // | || [A.4] T1_CF1    ||
        );                                                                                                           // | || [A.4] T1_CFE    ||
        assert_eq!(r_fwd.verdict(), T4Verdict::Proceed, "{:?}", r_fwd.issues);                                       // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting tabs, backslashes, Python & `<TRACK N>`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all four fault injections roll back with coded `DIAG_LANG_MAKE_*` tickets.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if any injected defect escapes detection.
     *
     * # Diagnostic & DAR Codes
     * Asserts `DIAG_LANG_MAKE_RECIPE_OR_TAB` (`0601`) and `DIAG_LANG_MAKE_PHONY_OR_SHELL` (`0603`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_makefile_sec2_never_fail_rejects_tabs_backslash_python_and_track() {                                     // | || [A.4] T2_FN     ||
        let mut r_tab = CheckReport::default();                                                                      // | || [A.4] T2_RT     ||
        let bad_tab = sample_clean_hub().replace("> @echo ok", "\t@echo ok");                                        // | || [A.4] T2_BT     ||
        audit_makefile_content(Path::new("Makefile"), bad_tab.as_bytes(), &mut r_tab);                               // | || [A.4] T2_CT     ||
        assert_eq!(r_tab.verdict(), T4Verdict::Rollback);                                                            // | || [A.4] T2_A1     ||
        assert!(r_tab.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MAKE_RECIPE_OR_TAB)));                     // | || [A.4] T2_A1C    ||
        let mut r_bs = CheckReport::default();                                                                       // | || [A.4] T2_RB     ||
        let bad_bs = sample_clean_hub().replace("> @echo ok", "> @echo ok \\");                                      // | || [A.4] T2_BB     ||
        audit_makefile_content(Path::new("Makefile"), bad_bs.as_bytes(), &mut r_bs);                                 // | || [A.4] T2_CB     ||
        assert_eq!(r_bs.verdict(), T4Verdict::Rollback);                                                             // | || [A.4] T2_A2     ||
        assert!(r_bs.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MAKE_RECIPE_OR_TAB)));                      // | || [A.4] T2_A2C    ||
        let mut r_py = CheckReport::default();                                                                       // | || [A.4] T2_RP     ||
        let bad_py = sample_clean_hub().replace("> @echo ok", "> python3 script.py");                                // | || [A.4] T2_BP     ||
        audit_makefile_content(Path::new("Makefile"), bad_py.as_bytes(), &mut r_py);                                 // | || [A.4] T2_CP     ||
        assert_eq!(r_py.verdict(), T4Verdict::Rollback);                                                             // | || [A.4] T2_A3     ||
        assert!(r_py.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MAKE_PHONY_OR_SHELL)));                     // | || [A.4] T2_A3C    ||
        let mut r_trk = CheckReport::default();                                                                      // | || [A.4] T2_RK     ||
        let bad_trk = sample_clean_hub().replace("status:", "status: <TRACK 0>/foo.c");                              // | || [A.4] T2_BK     ||
        audit_makefile_content(Path::new("Makefile"), bad_trk.as_bytes(), &mut r_trk);                               // | || [A.4] T2_CK     ||
        assert_eq!(r_trk.verdict(), T4Verdict::Rollback);                                                            // | || [A.4] T2_A4     ||
        assert!(r_trk.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_MAKE_PHONY_OR_SHELL)));                    // | || [A.4] T2_A4C    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying quoted grep safety & single-block `ScopeMode`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when quoted `'python3'` passes, `ScopeMode::Auto` accepts block 2, and `Whole` rejects.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on quote exemption or scope guard drift.
     *
     * # Diagnostic & DAR Codes
     * Guards precision of `[E-LANG-0601]` and `[E-LANG-0603]` across `.mk` template prefabs.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_makefile_sec3_invariants_quoted_grep_safe_and_scope_guard() {                                            // | || [A.4] T3_FN     ||
        let mut r_q = CheckReport::default();                                                                        // | || [A.4] T3_RQ     ||
        let safe_grep = sample_clean_hub().replace("> @echo ok", "> grep -q 'python3' /dev/null");                   // | || [A.4] T3_SG     ||
        audit_makefile_content(Path::new("Makefile"), safe_grep.as_bytes(), &mut r_q);                               // | || [A.4] T3_CQ     ||
        assert_eq!(r_q.verdict(), T4Verdict::Proceed, "{:?}", r_q.issues);                                           // | || [A.4] T3_A1     ||
        let single_b2 = concat!(                                                                                     // | || [A.4] T3_B0     ||
            "# BLOCK 2:\n",                                                                                          // | || [A.4] T3_B1     ||
            "# @intake_posture class=makefile_opening.hub | schema_tier=template_schema\n",                          // | || [A.4] T3_B2     ||
            "$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n",                                                              // | || [A.4] T3_B3     ||
        );                                                                                                           // | || [A.4] T3_BE     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let mut r_blk = CheckReport::default();                                                                      // | || [A.4] T3_RB     ||
        audit_makefile_content_scoped(                                                                               // | || [A.4] T3_CB0    ||
            Path::new("opening_block.mk"), single_b2.as_bytes(), &rules,                                             // | || [A.4] T3_CB1A   ||
            ScopeMode::Auto, &mut r_blk,                                                                             // | || [A.4] T3_CB1    ||
        );                                                                                                           // | || [A.4] T3_CBE    ||
        assert_eq!(r_blk.verdict(), T4Verdict::Proceed, "{:?}", r_blk.issues);                                       // | || [A.4] T3_A2     ||
        let mut r_whole = CheckReport::default();                                                                    // | || [A.4] T3_RW     ||
        audit_makefile_content_scoped(                                                                               // | || [A.4] T3_CW0    ||
            Path::new("opening_block.mk"), single_b2.as_bytes(), &rules,                                             // | || [A.4] T3_CW1    ||
            ScopeMode::Whole, &mut r_whole,                                                                          // | || [A.4] T3_CW2    ||
        );                                                                                                           // | || [A.4] T3_CWE    ||
        assert_eq!(r_whole.verdict(), T4Verdict::Rollback);                                                          // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying `makefile_self_audit`, 16B Proof & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `makefile_verify_proof_sheet` packs `0x04` and commit gate returns `Ok(0x04)`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_makefile_verify_sec4_emergence_proof_sheet_and_commit() {                                                // | || [A.4] T4_FN     ||
        assert!(makefile_self_audit().is_ok());                                                                      // | || [A.4] T4_SA     ||
        assert_eq!(makefile_verify_triad_gate(5), MakefileLeafStatus::Proceed);                                      // | || [A.4] T4_TG     ||
        let ps = makefile_verify_proof_sheet();                                                                      // | || [A.4] T4_PS     ||
        let card = makefile_verify_flight_card();                                                                    // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_makefile_verify_ready());                                                                         // | || [A.4] T4_RD     ||
        assert_eq!(commit_makefile_verify_baton(&card), Ok(MAKEFILE_VERIFY_BATON_BIT));                              // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MakefileVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `makefile/mod.rs` verify `makefile::verify` in O(1) without cascading re-evaluations.          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `makefile_verify_flight_card` and `is_makefile_verify_ready`.                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `makefile_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `makefile::verify` criteria once (`1x`) and synthesizes a 16-byte
 * [`MakefileVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`makefile_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MakefileVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn makefile_verify_proof_sheet() -> MakefileVerifyProofSheet {                                                   // | || [A.5] FN_PS     ||
    let s1: i8 = if MAKEFILE_TYPES_SEALED == 1 && MAKEFILE_SCAN_SEALED == 1                                          // | || [A.5] PS_S1A    ||
        && MAKEFILE_VERIFY_INTERFACE_REV == 5                                                                        // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if makefile_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_makefile_verify_status(MAKEFILE_VERIFY_INTERFACE_REV, true) as i8                                       // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MAKEFILE_VERIFY_SEALED == 1 { s3 } else { -2 };                            // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 604 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (MAKEFILE_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                        // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    MakefileVerifyProofSheet {                                                                                       // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves GNU Make Hub/Forwarder, Zero-Tab & Zero-Python checks work cleanly every time.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `makefile_self_audit`, 4 inline tests & Proof.    : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile verify leaf (`0x04`) `rust_audit.lib` bench releasing  : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `makefile_verify_flight_card` & `is_makefile_verify_ready`.                | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_makefile_verify_rail` & `project_makefile_verify_tryte5`.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MAKEFILE_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_makefile_verify` & `commit_makefile_verify_baton`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MakefileVerifyFlightCard` via 1x `makefile_verify_proof_sheet` & exposes readiness.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `makefile_verify_flight_card` & `is_makefile_verify_ready` ([MIN/REQ]) ]--------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MakefileVerifyFlightCard`] by evaluating
 * [`makefile_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `makefile_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MakefileVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn makefile_verify_flight_card() -> MakefileVerifyFlightCard {                                                   // | || [C.1] FN_FC     ||
    let ps = makefile_verify_proof_sheet();                                                                          // | || [C.1] FC_PS     ||
    MakefileVerifyFlightCard {                                                                                       // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MAKEFILE_VERIFY_BATON_BIT } else { 0 },                                // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `makefile::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `makefile_verify_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_makefile_verify_ready() -> bool { makefile_verify_proof_sheet().earned_baton != 0 }                      // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MakefileVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Makefile verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_makefile_verify_rail` & `project_makefile_verify_tryte5` ] - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MakefileVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_makefile_verify_rail(card: &MakefileVerifyFlightCard) -> &'static str {                         // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MakefileVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileVerifyFlightCard`].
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
pub const fn project_makefile_verify_tryte5(card: &MakefileVerifyFlightCard) -> u8 {                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MAKEFILE_VERIFY_SEALED = 1` consumed by `makefile/mod.rs`.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `makefile/` without recursive runtime audits. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `makefile/mod.rs` `A.1`.             | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MAKEFILE_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `makefile::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `MAKEFILE_TYPES_SEALED == 1`,
 * `MAKEFILE_SCAN_SEALED == 1`, and 12B/16B PODs; read by `makefile/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MAKEFILE_VERIFY_SEALED: u32 = 1;                                                                         // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MAKEFILE_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_makefile_verify` pure predicate gating `commit_makefile_verify_baton`.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_makefile_verify` & `commit_makefile_verify_baton` ] - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_makefile_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` in [`commit_makefile_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_makefile_verify(card: &MakefileVerifyFlightCard) -> bool {                                   // | || [C.4] FN_CAN    ||
    MAKEFILE_VERIFY_SEALED == 1 && card.baton_mask == MAKEFILE_VERIFY_BATON_BIT                                      // | || [C.4] CAN_1A    ||
        && card.dar_code == 0 && card.macro_cpi > 0 && card.micro_si >= 0                                            // | || [C.4] CAN_1     ||
        && card.leaf_index == 3 && card.reserved == 0                                                              // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_makefile_verify`] before releasing `MAKEFILE_VERIFY_BATON_BIT`
 * (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MAKEFILE_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0604")` whenever [`can_commit_makefile_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MAKE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_makefile_verify_baton(                                                                           // | || [C.4] FN_CMT0   ||
    card: &MakefileVerifyFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_makefile_verify(card) {                                                                            // | || [C.4] CMT_0     ||
        Ok(MAKEFILE_VERIFY_BATON_BIT)                                                                              // ==| || [C.4] CMT_OK    ||
    } else { Err("E-LANG-0604") }                                                                                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes GNU Makefile verification cleanly so root and `omnicode/` verbs stay healthy.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_makefile_content*`, `makefile_self_audit` & `0x04` baton seal.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile verify (`0x04`) leaf closing with 12B/16B PODs.        : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Zero-Tab, Hub/Forwarder & 5-Block checks clear `0x04` baton cleanly.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby Makefile verifier posture resting calmly at `0:AWAIT`.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Tab, backslash, Python, or `.PHONY` defect isolated cleanly.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower seal or self-audit trip stops fail-closed (`E-LANG-0604`).           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 89:43 (open:WEB) [C63.64[-+0-0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Yes, you turn back the edge of his sword, and haven't supported him in battle."                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
