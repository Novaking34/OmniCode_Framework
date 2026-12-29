// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Makefile Auditor Scan Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/makefile/scan.rs                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.makefile.scan                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.makefile                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0020`) - Makefile Recipe, Tab, Backslash, Phony & Shell Scanner (`0x02`)     | || [M.2] LAYER     ||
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
// || | @role          Scan GNU Makefiles for `.RECIPEPREFIX`, `.ONESHELL`, Tabs, Backslashes, Targets & Python Calls   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Makefile Scan Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scanner over `Makefile`, `GNUmakefile` and `*.mk` templates                | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Active-Line Pass | MAX=Hub + Forwarder Suites      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: makefile/mod.rs | below: makefile/types.rs + Rungs 1..6 (`0x007F`) | out: verify.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strips Option A `# | ||` right rails cleanly before checking targets, tabs, and backslashes.  | || [M.6] INVAR 2   ||
// || |                3. Tracks `.PHONY` declarations, defined targets, `.RECIPEPREFIX`, `.ONESHELL`, and shell calls. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:39                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "Wherefore, brethren, covet to prophesy, and forbid not to speak with tongues."                             : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 55:9                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Confuse them, Lord, and confound their language, for I have seen violence and strife in the city."         : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C118.43[-00+0]] (1 Corinthians 14:39) | [C60.161[0++++]] (Psalms 55:9) dual-witness anchor    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact Makefile active-line scanning separates genuine recipes from comment rails without strife: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a0bc57d37d412dbf07a1b90e:2e655eb9e5d1c2e84467ba67a0846c6daec1bce775e236c1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads Makefiles line by line to spot stray TAB bytes, trailing backslashes, Python   : || [M.8] HUMAN     ||
// ||   :     invocations, and mismatches between `.PHONY` lists and actual command verbs cleanly.                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_makefile_content()` populating `MakefileScanOutcome` with     : || [M.8] INTERMED  ||
// ||   :     recipe-prefix state, `.ONESHELL`, target sets, `.PHONY` sets, forwarder markers, and shell hygiene hits.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Makefile scan leaf (`0x02`) strictly downward over            : || [M.8] ENGINE    ||
// ||   :     `makefile::types` (`0x01`) and Rungs `1..6` (`0x007F`), feeding pure observations into `makefile::verify`.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Makefile scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Makefile Scanner Leaf Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Makefile Scan Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B Makefile scanner leaf (`0x02`) observing tabs, targets, Python & blocks.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping pure read-only Makefile scans.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `makefile::types` (`0x01`), `common::paths`, `core`, `rules`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x02` & canonical `MAKEFILE_SCAN_MODULE_ID`.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `MakefileScanFlightCard` & 16B `MakefileScanProofSheet` PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B Makefile scanner leaf (`0x02`) observing tabs, backslashes, Python & targets.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure read-only scanning decoupled from `CheckReport` emission inside `makefile::verify`.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `makefile::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B Makefile scanner leaf (`0x02`) performing single-pass observation of tabs, trailing
 * backslashes, active Python calls, colon `<TRACK N>` targets, `.RECIPEPREFIX`, `.ONESHELL`,
 * `.PHONY` sets, and Hub vs Forwarder classification.
 *
 * # Architectural Role
 * Consumes `makefile::types` (`0x01`) and supplies pure read-only [`MakefileScanOutcome`]
 * records to `makefile::verify` (`0x04`) with zero `CheckReport` mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601 | Tryte5 244/0xF4 Rollback]`: Tabs, backslashes, `.RECIPEPREFIX`, `.ONESHELL`.
 * - `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]`: Forwarder delegation and target duplication.
 * - `[E-LANG-0603 | Tryte5 244/0xF4 Rollback]`: Python calls, `.PHONY` orphans, colon `<TRACK>`.
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Scanner self-audit failure.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (`makefile::types` + Common/Core/Rules) | Z=0 FIREWALL ]---------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `Path`, `is_makefile_forwarder_path`, `core`, `RuleSet`, and `makefile::types`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`types -> scan -> verify -> mod`) with zero `CheckReport` coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly from `std::path`, `crate::common`, `crate::core`, `crate::rules` & `types`.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `makefile::types` & RuleSet Imports ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::paths::is_makefile_forwarder_path;                                                                // | || [O.2] USE_MFP   ||
use crate::core::{is_block_banner_line, strip_unquoted_hash};                                                        // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    MAKEFILE_TYPES_SEALED, MakefileLeafStatus, MakefileScanOutcome, Tryte5Trunk,                                     // | || [O.2] USE_TY1   ||
    extract_literal_make_target, has_active_python_call,                                                             // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and canonical `MAKEFILE_SCAN_MODULE_ID`.                            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies scanner leaf identity and baton bit for `makefile/mod.rs` 3-leaf rollup (`0x07`).         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `MAKEFILE_TYPES_SEALED == 1`.                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `makefile::scan`.
 *
 * # Value & Invariants
 * Fixed at `5`; checked by Block 3 status gate and Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf baton commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MAKEFILE_SCAN_INTERFACE_REV: u32 = 5;                                                                    // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `makefile::scan` (`0x02`) within `0x07` Makefile closure.
 *
 * # Value & Invariants
 * Bit `0x02` OR-combined with `makefile::types` (`0x01`) and `makefile::verify` (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MAKEFILE_SCAN_BATON_BIT: u32 = 0x02;                                                                     // ==| || [PIN] BIT=0x02  ||
/**
 * Canonical module identifier for the Wing-7B Makefile scanner leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MAKEFILE_SCAN_MODULE_ID: &str =                                                                            // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.makefile.scan";                                                  // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines zero-padding 12B `MakefileScanFlightCard` and 16B `MakefileScanProofSheet`.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `makefile/mod.rs` O(1) stack-only proof of scanner health without heap allocation.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `MakefileScanFlightCard` & 16B `MakefileScanProofSheet` ] - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `makefile::scan` readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `604` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MakefileScanFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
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
     * Leaf ordinal inside the Makefile capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `makefile::scan`.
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
pub struct MakefileScanProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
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
     * Section 3 (`Invariants`) scanner triad verdict (`+1/0/-1/-2`).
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
// ||   : For Everyday Builders: Reads GNU Makefiles cleanly to spot tabs, Python calls & target definitions early.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_makefile_source` observing Hub vs Forwarder posture, `.PHONY`,    : || [O.5] INTERMED  ||
// ||   :   `.RECIPEPREFIX`, `.ONESHELL`, and block-scoped targets cleanly ahead of `makefile::verify`.                 : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x02`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `MAKEFILE_TYPES_SEALED == 1` interlock inside Static Hemisphere X ahead of Block 3 scanners.                : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=scan_leaf | zero_deps=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Makefile Pure Scan Engine                | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Source Scanner | [B.2] Status Gate | [B.3] Contract                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.3 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Single-Pass Scan: `scan_makefile_source` observing tabs, Python, `.PHONY` & targets.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Leaf Status Gate: `eval_makefile_scan_status` pure quad-state evaluator.                     | || [B.0] ITEM_2    ||
// || | - [B.3] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Single-Pass GNU Makefile Source Scanner | Z=0 SCAN ]------------------------------------------+ || [B.1] SCAN      ||
// || | DOC: WHAT - Scans GNU Makefile text into `MakefileScanOutcome` without touching `CheckReport`.                  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Decouples line observation from coded DAR report emission inside `makefile::verify`.                | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Tracks `active_block` (1..5), tabs, backslashes, Python, `<TRACK N>`, `.PHONY` & literal targets.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Primary Read-Only Makefile Scanner ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] SCAN_FN ||
// || | - - [ Group B.1.1.a: `scan_makefile_source` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Scans a GNU `Makefile` or `*.mk` template into a pure read-only [`MakefileScanOutcome`].
 *
 * # Arguments
 * - `path`: Target Makefile path used for Class A Hub vs Class B Forwarder classification.
 * - `text`: UTF-8 Makefile text.
 * - `rules`: Active [`RuleSet`] governing shebang, tab, backslash, and Python policy flags.
 *
 * # Returns
 * [`MakefileScanOutcome`] capturing every observed defect line, block flag, and target set.
 *
 * # Panics & Invariants
 * Pure single-pass read-only scanner with zero side effects on `CheckReport`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0601]`: Tabs, `\` continuations, shebang, `.RECIPEPREFIX`, `.ONESHELL`.
 * - `[E-LANG-0602]`: Forwarder delegation and Block 3 literal target capture.
 * - `[E-LANG-0603]`: Active Python calls, colon `<TRACK N>` targets, and `.PHONY` sets.
 */                                                                                                                  // | || [B.1] DOC_SC    ||
#[must_use]                                                                                                          // | || [B.1] MU_SC     ||
pub fn scan_makefile_source(path: &Path, text: &str, rules: &RuleSet) -> MakefileScanOutcome {                       // | || [B.1] FN_SC     ||
    let mut out = MakefileScanOutcome {                                                                              // | || [B.1] SC_O0     ||
        is_forwarder: is_makefile_forwarder_path(path, text),                                                        // | || [B.1] SC_O1     ||
        has_shebang: rules.forbid_shebang && text.starts_with("#!"),                                                 // | || [B.1] SC_O2     ||
        ..Default::default()                                                                                         // | || [B.1] SC_O3     ||
    };                                                                                                               // | || [B.1] SC_OE     ||
    let mut active_block = 0usize;                                                                                   // | || [B.1] SC_BLK    ||
    for (idx, line) in text.lines().enumerate() {                                                                    // | || [B.1] SC_FOR    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] SC_LN     ||
        if is_block_banner_line(line, "BLOCK 1:") { active_block = 1; }                                              // | || [B.1] SC_B1     ||
        else if is_block_banner_line(line, "BLOCK 2:") { active_block = 2; }                                         // | || [B.1] SC_B2     ||
        else if is_block_banner_line(line, "BLOCK 3:") { active_block = 3; }                                         // | || [B.1] SC_B3     ||
        else if is_block_banner_line(line, "BLOCK 4:") { active_block = 4; }                                         // | || [B.1] SC_B4     ||
        else if is_block_banner_line(line, "BLOCK 5:") { active_block = 5; }                                         // | || [B.1] SC_B5     ||
        if rules.makefile_forbid_tabs && line.contains('\t') { out.tab_lines.push(line_no); }                        // | || [B.1] SC_TAB    ||
        let active = strip_unquoted_hash(line).trim();                                                               // | || [B.1] SC_ACT    ||
        if active.is_empty() { continue; }                                                                           // | || [B.1] SC_EMP    ||
        if rules.makefile_forbid_backslashes && active.ends_with('\\') {                                             // | || [B.1] SC_BS0    ||
            out.backslash_lines.push(line_no);                                                                       // | || [B.1] SC_BS1    ||
        }                                                                                                            // | || [B.1] SC_BSE    ||
        if rules.makefile_forbid_python && has_active_python_call(active) {                                          // | || [B.1] SC_PY0    ||
            out.python_lines.push(line_no);                                                                          // | || [B.1] SC_PY1    ||
        }                                                                                                            // | || [B.1] SC_PYE    ||
        let is_assign = active.contains(":=") || active.contains("?=")                                               // | || [B.1] SC_AS0    ||
            || active.contains("+=") || active.contains("::=");                                                      // | || [B.1] SC_AS1    ||
        if !active.starts_with('>') && !is_assign && active.contains("<TRACK ") {                                    // | || [B.1] SC_TK0    ||
            out.track_colon_lines.push(line_no);                                                                     // | || [B.1] SC_TK1    ||
        }                                                                                                            // | || [B.1] SC_TKE    ||
        if active_block == 2 {                                                                                       // | || [B.1] SC_B2D0   ||
            if active.contains(".RECIPEPREFIX") { out.saw_recipeprefix = true; }                                     // | || [B.1] SC_B2D1   ||
            if active.starts_with(".ONESHELL") || active.contains(".ONESHELL:") {                                    // | || [B.1] SC_B2D2   ||
                out.saw_oneshell = true;                                                                             // | || [B.1] SC_B2D3   ||
            }                                                                                                        // | || [B.1] SC_B2D4   ||
        }                                                                                                            // | || [B.1] SC_B2DE   ||
        if let Some(rest) = active.strip_prefix(".PHONY:") {                                                         // | || [B.1] SC_PH0    ||
            for tok in rest.split_whitespace() {                                                                     // | || [B.1] SC_PH1    ||
                if !tok.starts_with('$') { out.phony_targets.insert(tok.to_string()); }                              // | || [B.1] SC_PH2    ||
            }                                                                                                        // | || [B.1] SC_PH1E   ||
        }                                                                                                            // | || [B.1] SC_PHE    ||
        if active.contains("$(MAKE)") && active.contains("-C") {                                                     // | || [B.1] SC_FW0    ||
            out.saw_forwarder_delegation = true;                                                                     // | || [B.1] SC_FW1    ||
        }                                                                                                            // | || [B.1] SC_FWE    ||
        if let Some(target) = extract_literal_make_target(active) {                                                  // | || [B.1] SC_TG0    ||
            out.defined_targets.insert(target.to_string());                                                          // | || [B.1] SC_TG1    ||
            if active_block == 3 { out.block3_literal_targets.insert(target.to_string()); }                          // | || [B.1] SC_TG2    ||
            if target == "makefile-audit" { out.saw_makefile_audit = true; }                                         // | || [B.1] SC_TG3    ||
            if target == "makefile-ready" { out.saw_makefile_ready = true; }                                         // | || [B.1] SC_TG4    ||
        }                                                                                                            // | || [B.1] SC_TGE    ||
    }                                                                                                                // | || [B.1] SC_EFOR   ||
    out                                                                                                            // ==| || [B.1] SC_RET    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Exposes `eval_makefile_scan_status` evaluating Rev 5 and readiness into `MakefileLeafStatus`.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `MAKEFILE_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_makefile_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`MakefileLeafStatus`] for `makefile::scan` from ABI revision and scanner state.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward `MAKEFILE_TYPES_SEALED` and scanner probes hold cleanly.
 *
 * # Returns
 * - [`MakefileLeafStatus::Halt`] (`-2`) if `MAKEFILE_TYPES_SEALED != 1` or `rev != 5`.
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
pub const fn eval_makefile_scan_status(rev: u32, ready: bool) -> MakefileLeafStatus {                                // | || [B.2] FN_EV     ||
    if MAKEFILE_TYPES_SEALED != 1 || rev != MAKEFILE_SCAN_INTERFACE_REV { MakefileLeafStatus::Halt }                 // | || [B.2] EV_H      ||
    else if !ready { MakefileLeafStatus::Rollback }                                                                  // | || [B.2] EV_R      ||
    else { MakefileLeafStatus::Proceed }                                                                           // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.3] WHY       ||
// ||   : For Everyday Builders: Scans Makefiles cleanly in one pass so every tab, target & guard is easy to inspect.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `scan_makefile_source` separating observation from `CheckReport`        : || [B.3] INTERMED  ||
// ||   :   emission inside `makefile::verify`.                                                                         : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x02`) downward-interlocked on                : || [B.3] ENGINE    ||
// ||   :   `MAKEFILE_TYPES_SEALED == 1` ahead of Block 4 scanner self-audit and 16B Proof Sheet.                       : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `MAKEFILE_TYPES_SEALED == 1` & 12B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `makefile_scan_self_audit()` verifying Hub/Forwarder, tabs, Python & phony.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `makefile_scan_triad_gate(rev)` + Tryte5 DAR escalation ledger.              | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving Makefile scanning & `0x02` commit.       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `makefile_scan_proof_sheet()` (1x eval -> `0x02` baton).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `MAKEFILE_TYPES_SEALED == 1`, Rev 5, baton `0x02`, module ID & 12B/16B POD sizes.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if `makefile::types` seal or scanner ABI drifts.                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five zero-cost `const _: () = assert!(...)` assertions verified at compile time.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seal, Baton & C-ABI Layout Assertions ([MIN/REQ]) ]-------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Makefile Scan Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(MAKEFILE_TYPES_SEALED == 1);                                                                 // ==| || [A.1] TY_PIN    ||
const _: () = assert!(MAKEFILE_SCAN_INTERFACE_REV == 5 && MAKEFILE_SCAN_BATON_BIT == 0x02);                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MAKEFILE_SCAN_MODULE_ID.is_empty());                                                        // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<MakefileScanFlightCard>() == 12);                                       // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<MakefileScanProofSheet>() == 16);                                       // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `scan_makefile_source` captures `.RECIPEPREFIX`, `.ONESHELL`, tabs & literal targets.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies pure read-only scanning stays accurate before `makefile::verify` grades rules.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `makefile_scan_self_audit()` returning static `E-LANG-0604` diagnostics on drift.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `makefile_scan_self_audit` Probe ([MIN/REQ]) ]------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `makefile_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `makefile::scan::scan_makefile_source`.
 *
 * # Arguments
 * None (validates compiled scanner against in-memory nominal and tab-fault Makefile fixtures).
 *
 * # Returns
 * `Ok(())` when Block 2 flags, `.PHONY` targets, and tab detection all match expectations.
 *
 * # Errors
 * Returns a static `[E-LANG-0604]` reason if any scanner invariant fails.
 *
 * # Panics & Invariants
 * Never panics and never writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Emitted on scanner self-audit failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn makefile_scan_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let src = concat!(                                                                                               // | || [A.2] SA_S0     ||
        "# BLOCK 1:\n# BLOCK 2:\n$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n",                                          // | || [A.2] SA_S1     ||
        "# BLOCK 3:\n.PHONY: status\nstatus:\n> @echo ok\n",                                                         // | || [A.2] SA_S2     ||
        "# BLOCK 4:\nmakefile-audit:\n> @echo a\n# BLOCK 5:\nmakefile-ready:\n> @echo r\n",                          // | || [A.2] SA_S3     ||
    );                                                                                                               // | || [A.2] SA_SE     ||
    let ok = scan_makefile_source(Path::new("Makefile"), src, &rules);                                               // | || [A.2] SA_OK     ||
    if !ok.saw_recipeprefix || !ok.saw_oneshell || !ok.saw_makefile_audit || !ok.saw_makefile_ready                  // | || [A.2] SA_C1     ||
        || !ok.tab_lines.is_empty()                                                                                  // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-LANG-0604] makefile::scan self-audit failed: nominal hub scan drifted");                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    let bad = scan_makefile_source(Path::new("Makefile"), "\t@echo bad\n", &rules);                                  // | || [A.2] SA_BD     ||
    if bad.tab_lines != [1] {                                                                                        // | || [A.2] SA_BK     ||
        return Err("[E-LANG-0604] makefile::scan self-audit failed: literal TAB missed");                            // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_BE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `makefile_scan_triad_gate(rev)` and maps scanner findings onto `DIAG_LANG_MAKE_*` DAR codes.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `makefile_scan_self_audit()` then `eval_makefile_scan_status(rev, true)`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `makefile_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------ | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `makefile_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Wing-7B `makefile::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`MakefileLeafStatus::Proceed`] when self-audit passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn makefile_scan_triad_gate(rev: u32) -> MakefileLeafStatus {                                                    // | || [A.3] FN_TG     ||
    if makefile_scan_self_audit().is_err() { return MakefileLeafStatus::Halt; }                                      // | || [A.3] TG_SA     ||
    eval_makefile_scan_status(rev, true)                                                                           // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | DAR_LEDGER : E-LANG-0601 (Tab/BS/RP) | E-LANG-0602 (Hub/Fwd) | E-LANG-0603 (Py/Track/Phony) | E-LANG-0604       | || [A.3] DAR_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Forwarder detection, tab/backslash/Python/Track capture & 16B Proof Sheet `0x02` commit.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `makefile::scan` detects every GNU Make rule pattern under `cargo test --lib`.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `makefile::scan` Unit Suite ([STD]) ]------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying Class B forwarder delegation detection.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when forwarder posture and `$(MAKE) -C` delegation are observed cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` if forwarder detection drifts.
     *
     * # Diagnostic & DAR Codes
     * Supports `[E-LANG-0602 | Tryte5 244/0xF4 Rollback]` Class A/B separation.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_makefile_scan_sec1_always_pass_forwarder_delegation() {                                                  // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let fwd = concat!(                                                                                           // | || [A.4] T1_S0     ||
            "# BLOCK 2:\n# @intake_posture class=makefile_opening.forwarder\n",                                      // | || [A.4] T1_S1     ||
            "$(eval .RECIPEPREFIX := >)\n.ONESHELL:\n# BLOCK 3:\n",                                                  // | || [A.4] T1_S2     ||
            "$(TARGETS):\n> @$(MAKE) -C omnicode $@\n",                                                              // | || [A.4] T1_S3     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let out = scan_makefile_source(Path::new("Makefile"), fwd, &rules);                                          // | || [A.4] T1_OUT    ||
        assert!(out.is_forwarder && out.saw_forwarder_delegation);                                                   // | || [A.4] T1_A1     ||
        assert!(out.block3_literal_targets.is_empty());                                                              // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test capturing shebang, tab, backslash, Python & `<TRACK>`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all five injected GNU Make faults populate their exact outcome fields.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if any defect escapes observation.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-0601]` and `[E-LANG-0603]` observation fields.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_makefile_scan_sec2_never_fail_captures_all_fault_lines() {                                               // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let bad = "#!/usr/bin/make\n\t@echo tab\n> echo bs \\\n> python3 x.py\nbad: <TRACK 0>/a\n";                  // | || [A.4] T2_B      ||
        let out = scan_makefile_source(Path::new("Makefile"), bad, &rules);                                          // | || [A.4] T2_OUT    ||
        assert!(out.has_shebang);                                                                                    // | || [A.4] T2_A1     ||
        assert_eq!(out.tab_lines, vec![2]);                                                                          // | || [A.4] T2_A2     ||
        assert_eq!(out.backslash_lines, vec![3]);                                                                    // | || [A.4] T2_A3     ||
        assert_eq!(out.python_lines, vec![4]);                                                                       // | || [A.4] T2_A4     ||
        assert_eq!(out.track_colon_lines, vec![5]);                                                                  // | || [A.4] T2_A5     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying quoted Python safety and `.PHONY` parsing.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when quoted `'python3'` stays clean and `.PHONY` skips `$(VAR)` tokens.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on scanner invariant drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `[E-LANG-0603]` precision and `+1:PROCEED` triad gate.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_makefile_scan_sec3_invariants_quoted_python_and_phony_vars() {                                           // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let ok = "# BLOCK 3:\n.PHONY: status $(DYN)\nstatus:\n> grep -q 'python3' /dev/null\n";                      // | || [A.4] T3_S      ||
        let out = scan_makefile_source(Path::new("Makefile"), ok, &rules);                                           // | || [A.4] T3_OUT    ||
        assert!(out.python_lines.is_empty());                                                                        // | || [A.4] T3_A1     ||
        assert!(out.phony_targets.contains("status") && !out.phony_targets.contains("$(DYN)"));                      // | || [A.4] T3_A2     ||
        assert_eq!(makefile_scan_triad_gate(5), MakefileLeafStatus::Proceed);                                        // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `makefile_scan_proof_sheet` packs `0x02` and `commit_makefile_scan_baton` works.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_makefile_scan_sec4_emergence_proof_sheet_and_commit() {                                                  // | || [A.4] T4_FN     ||
        let ps = makefile_scan_proof_sheet();                                                                        // | || [A.4] T4_PS     ||
        let card = makefile_scan_flight_card();                                                                      // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_makefile_scan_ready());                                                                           // | || [A.4] T4_RD     ||
        assert_eq!(commit_makefile_scan_baton(&card), Ok(MAKEFILE_SCAN_BATON_BIT));                                  // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MakefileScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `makefile/mod.rs` verify `makefile::scan` in O(1) without cascading re-evaluations.            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `makefile_scan_flight_card` and `is_makefile_scan_ready`.                    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `makefile_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `makefile::scan` criteria once (`1x`) and synthesizes a 16-byte
 * [`MakefileScanProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `MAKEFILE_TYPES_SEALED` and [`makefile_scan_self_audit`] once).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MakefileScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn makefile_scan_proof_sheet() -> MakefileScanProofSheet {                                                       // | || [A.5] FN_PS     ||
    let s1: i8 = if MAKEFILE_TYPES_SEALED == 1 && MAKEFILE_SCAN_INTERFACE_REV == 5 {                                 // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S1     ||
    let s2: i8 = if makefile_scan_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_makefile_scan_status(MAKEFILE_SCAN_INTERFACE_REV, true) as i8                                           // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MAKEFILE_SCAN_SEALED == 1 { s3 } else { -2 };                              // | || [A.5] PS_S4     ||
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
        (MAKEFILE_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                          // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    MakefileScanProofSheet {                                                                                         // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms GNU Makefile scanning spots tabs & targets cleanly before verdicts run.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile scan leaf (`0x02`) `rust_audit.lib` bench releasing    : || [A.6] ENGINE    ||
// ||   :   `0x02` strictly when downward `MAKEFILE_TYPES_SEALED == 1` and scanner checks hold (`no_leak=true`).        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `makefile_scan_flight_card` & `is_makefile_scan_ready`.                    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_makefile_scan_rail` & `project_makefile_scan_tryte5`.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MAKEFILE_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_makefile_scan` & `commit_makefile_scan_baton`.                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MakefileScanFlightCard` via 1x `makefile_scan_proof_sheet` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `makefile_scan_flight_card` & `is_makefile_scan_ready` ([MIN/REQ]) ]------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MakefileScanFlightCard`] by evaluating [`makefile_scan_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `makefile_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MakefileScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 604` (`[E-LANG-0604 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn makefile_scan_flight_card() -> MakefileScanFlightCard {                                                       // | || [C.1] FN_FC     ||
    let ps = makefile_scan_proof_sheet();                                                                            // | || [C.1] FC_PS     ||
    MakefileScanFlightCard {                                                                                         // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MAKEFILE_SCAN_BATON_BIT } else { 0 },                                  // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `makefile::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `makefile_scan_proof_sheet()` once).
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
pub fn is_makefile_scan_ready() -> bool { makefile_scan_proof_sheet().earned_baton != 0 }                          // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MakefileScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Makefile scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_makefile_scan_rail` & `project_makefile_scan_tryte5` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MakefileScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileScanFlightCard`].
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
pub const fn project_makefile_scan_rail(card: &MakefileScanFlightCard) -> &'static str {                             // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MakefileScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileScanFlightCard`].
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
pub const fn project_makefile_scan_tryte5(card: &MakefileScanFlightCard) -> u8 {                                     // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MAKEFILE_SCAN_SEALED = 1` consumed by `verify.rs` & hub.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `makefile/` without recursive runtime audits. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `makefile::verify` `A.1`.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MAKEFILE_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `makefile::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `MAKEFILE_TYPES_SEALED == 1` and
 * 12B/16B PODs; read by `makefile::verify` and `makefile/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MAKEFILE_SCAN_SEALED: u32 = 1;                                                                           // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MAKEFILE_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_makefile_scan` pure predicate gating `commit_makefile_scan_baton`.                      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_makefile_scan` & `commit_makefile_scan_baton` ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_makefile_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` in [`commit_makefile_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_makefile_scan(card: &MakefileScanFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    MAKEFILE_SCAN_SEALED == 1 && card.baton_mask == MAKEFILE_SCAN_BATON_BIT && card.dar_code == 0                    // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_makefile_scan`] before releasing `MAKEFILE_SCAN_BATON_BIT`
 * (`0x02`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MakefileScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MAKEFILE_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0604")` whenever [`can_commit_makefile_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0604 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MAKE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_makefile_scan_baton(                                                                             // | || [C.4] FN_CMT0   ||
    card: &MakefileScanFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_makefile_scan(card) { Ok(MAKEFILE_SCAN_BATON_BIT) } else { Err("E-LANG-0604") }                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes GNU Makefile scanning cleanly so tabs and targets are spotted in one pass.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `scan_makefile_source` & `0x02` baton seal cleanly.                      : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Makefile scan (`0x02`) leaf closing with 12B/16B PODs.          : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Tabs, Python, `.PHONY` & Hub/Forwarder scan clear `0x02` baton cleanly.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby Makefile scan posture resting calmly at `0:AWAIT`.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Scanner defect isolated cleanly before verifier policy runs.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower seal or self-audit trip stops fail-closed (`E-LANG-0604`).           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Deuteronomy 4:39 (open:WEB) [C20.184[+-+00]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Know therefore this day, and lay it to your heart, that Yahweh he is God in heaven above and on the earth  : || [C.5] 3RD_TXT   ||
// ||   :    beneath; there is none else."                                                                              : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
