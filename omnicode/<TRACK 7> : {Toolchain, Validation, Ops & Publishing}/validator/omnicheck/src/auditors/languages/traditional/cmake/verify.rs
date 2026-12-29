// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B CMake Auditor Verify Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/cmake/verify.rs                           | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.cmake.verify                  | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.cmake                                  | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0010`) - CMake Floor DAG, Class A/B Verifier & DAR Emitter (`0x04`)          | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B CMake Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Enforce CMake Class A/B, Live T4 Routing, Floor DAG Parity & Emit Coded `DIAG_LANG_CMAKE_*`      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B CMake Verify Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file/block-unit CMake audit + O(M+E) `audit_cmake_registry()` DAG gate                | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + Registry DAG | MAX=8-Floor CMake House    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cmake/mod.rs | below: cmake/types.rs + cmake/scan.rs + Rungs 1..6 (`0x007F`)             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces `rank(dep) < rank(module)`, `include_guard(GLOBAL)`, and Block 5 live T4 routing.    | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_CMAKE_0501..0504` DAR tickets with zero false positives on gutters.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 11:1                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the whole earth was of one language, and of one speech."                                               : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Nehemiah 13:24                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "and their children spoke half in the speech of Ashdod, and could not speak in the Jews' language, but      : || [Z:-1] WEB_TXT  ||
// ||   :    according to the language of each people."                                                                 : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C1.24[--++-]] (Genesis 11:1) | [C52.59[-+-0+]] (Nehemiah 13:24) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Unified CMake floor-rank verification keeps every build module speaking one clean DAG order    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:678a0f839f5a7c283ffdceaa:0b8e5cd60f18e7f7da347639789d89d9edf567bf6e898463      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies `CMakeLists.txt`, `cmake/*.cmake`, and `cmake/registry.toml` so builds      : || [M.8] HUMAN     ||
// ||   :     never break from unbalanced parentheses, missing guards, or out-of-order floor dependencies.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_cmake_content_with_rules`, `audit_cmake_file_with_rules`,    : || [M.8] INTERMED  ||
// ||   :     `audit_cmake_registry_file_with_rules`, `audit_cmake_block_unit_with_rules`, and `cmake_self_audit()`.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B CMake verify leaf (`0x04`) completing the 3-leaf capsule DAG  : || [M.8] ENGINE    ||
// ||   :     (`0x01|0x02|0x04 == 0x07`) with coded `DIAG_LANG_CMAKE_0501..0504` DAR tickets.                           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, CMake verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CMake Policy Verifier Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & CMake Verify Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B CMake verifier leaf (`0x04`) grading parens, T4, 8-Floor DAG & 5-Block.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping CMake policy & DAR tickets.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits `cmake::{types,scan}`, Rung 6 framework, `common`, `core`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x04` & canonical `CMAKE_VERIFY_MODULE_ID`.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Leaf Flight & Proof : 12B `CmakeVerifyFlightCard` & 16B `CmakeVerifyProofSheet` PODs.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B CMake verifier leaf (`0x04`), paren checks, T4 routing & registry DAG parity.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates all `CheckReport` emissions and coded `DIAG_LANG_CMAKE_*` tickets into one clean leaf. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `cmake::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B CMake verifier leaf (`0x04`) enforcing parenthesis balance, Class A/B module guards,
 * live Block 5 T4 routing, 8-Floor `cmake/registry.toml` DAG monotonicity, and 5-Block dispatch.
 *
 * # Architectural Role
 * Consumes `cmake::types` (`0x01`) and `cmake::scan` (`0x02`) downward, dispatching Rung 6
 * framework auditors (`metadata..closing`) and emitting structured `DIAG_LANG_CMAKE_*` tickets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: Paren/quote defects, shebang, guard/project drift.
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Registry DAG rank inversion or disk/frame drift.
 * - `[E-LANG-0503 | Tryte5 244/0xF4 Rollback]`: Hardcoded Block 5 `+1:PROCEED` without live branch.
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Self-audit failure (`cmake_self_audit`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (`cmake::{types,scan}` + Rungs 1..6) | Z=0 FIREWALL ]------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `BTreeMap`/`BTreeSet`/`fs`/`Path`, Rung 6 framework, `common`, `core`, `rules`, `cmake::*`. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees acyclic downward verification with zero sibling language imports.                        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports locked by Block 4 `A.1` assertions (`CMAKE_TYPES_SEALED == 1 && CMAKE_SCAN_SEALED`).  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `cmake::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.2] USE_COL   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_AUD   ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_BDY   ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_CLS   ||
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};                                            // | || [O.2] USE_META  ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_OPN   ||
use crate::common::paths::is_cmake_module_path;                                                                      // | || [O.2] USE_CMP   ||
use crate::core::{CheckReport, ScopeMode, audit_common_hygiene_scoped, detect_audit_scope};                          // | || [O.2] USE_CORE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RULE  ||
use super::scan::{                                                                                                   // | || [O.2] USE_SC0   ||
    CMAKE_SCAN_SEALED, collect_direct_cmake_files, parse_cmake_registry, scan_cmake_module_guards,                   // | || [O.2] USE_SC1   ||
    scan_cmake_parentheses, scan_cmake_t4_hardcoded_proceed,                                                         // | || [O.2] USE_SC2   ||
};                                                                                                                   // | || [O.2] USE_SCE   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    CMAKE_TYPES_SEALED, CmakeLeafStatus, DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                             // | || [O.2] USE_TY1   ||
    DIAG_LANG_CMAKE_FORBIDDEN_CALL, DIAG_LANG_CMAKE_REGISTRY_PARITY, Tryte5Trunk,                                    // | || [O.2] USE_TY2   ||
};                                                                                                                 // ==| || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and canonical `CMAKE_VERIFY_MODULE_ID`.                             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies verifier leaf identity and baton bit for `cmake/mod.rs` 3-leaf rollup (`0x07`).           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` calipers alongside `CMAKE_TYPES_SEALED` and `CMAKE_SCAN_SEALED`. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `cmake::verify`.
 *
 * # Value & Invariants
 * Fixed at `5`; checked by Block 3 status gate and Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf baton commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CMAKE_VERIFY_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `cmake::verify` (`0x04`) within `0x07` CMake closure.
 *
 * # Value & Invariants
 * Bit `0x04` OR-combined with `cmake::types` (`0x01`) and `cmake::scan` (`0x02`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CMAKE_VERIFY_BATON_BIT: u32 = 0x04;                                                                      // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical module identifier for the Wing-7B CMake verifier leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const CMAKE_VERIFY_MODULE_ID: &str =                                                                             // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.cmake.verify";                                                   // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines zero-padding 12B `CmakeVerifyFlightCard` and 16B `CmakeVerifyProofSheet`.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cmake/mod.rs` O(1) stack-only proof of verifier health without heap allocation.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1`.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet Records ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B `CmakeVerifyFlightCard` & 16B `CmakeVerifyProofSheet` ] - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `cmake::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `504` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CmakeVerifyFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `504` on self-audit halt).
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
     * Leaf ordinal inside the CMake capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `cmake::verify` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `504` (`E-LANG-0504`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 504`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CmakeVerifyProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `504` (`E-LANG-0504`).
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
// ||   : For Everyday Builders: Checks CMake build files and the 8-Floor registry so builds never break silently.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Enforces paren balance, Class A/B guards, live Block 5 T4 branches, and strict   : || [O.5] INTERMED  ||
// ||   :   registry DAG monotonicity using coded `DIAG_LANG_CMAKE_*` DAR tickets (`0501..0504`).                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x04`) pinning 12B/16B PODs & downward     : || [O.5] ENGINE    ||
// ||   :   `CMAKE_TYPES_SEALED == 1 && CMAKE_SCAN_SEALED == 1` interlock inside Static Hemisphere X.                   : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=verify_leaf | zero_deps=true | no_leak=true  : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | CMake Policy Engine                      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] Paren & T4 | [B.2] Registry DAG | [B.3] Primary & Gate | [B.4] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   Paren & T4 Gates: `audit_cmake_parentheses` & `audit_cmake_t4_decisions`.                    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 8-Floor DAG Gate: `audit_cmake_registry_parity` (ranks, disk parity & `registry.frame`).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Primary & Gate  : `audit_cmake_content_scoped`, `audit_cmake_content_with_rules`, `eval_*`.  | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Parenthesis Balance & Executable Block 5 T4 Verifiers | Z=0 GATES ]---------------------------+ || [B.1] GATES     ||
// || | DOC: WHAT - Emits coded `DIAG_LANG_CMAKE_*` diagnostics for paren/quote defects and hardcoded Block 5 T4.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact public `audit_cmake_parentheses` & `audit_cmake_t4_decisions` entrypoints.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Consumes `cmake::scan` outcomes and reports coded errors via `report.push_coded_error`.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Public Parenthesis & Live T4 Decision Auditors ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] GAT_FNS ||
// || | - - [ Group B.1.1.a: `audit_cmake_parentheses` & `audit_cmake_t4_decisions` ] - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits CMake script parentheses outside `"..."` string literals and `#` line comments, emitting
 * coded `DIAG_LANG_CMAKE_FLOOR_OR_GUARD` diagnostics for any mismatch.
 *
 * # Arguments
 * - `path`: Target CMake file path for diagnostic attribution.
 * - `text`: UTF-8 CMake source text.
 * - `report`: Mutable [`CheckReport`] collecting coded paren and string errors.
 *
 * # Returns
 * `()` after checking unmatched `)`, unclosed `"`, and unclosed `(`.
 *
 * # Panics & Invariants
 * Never panics; delegates scanning to [`scan_cmake_parentheses`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_FLOOR_OR_GUARD`.
 */                                                                                                                  // | || [B.1] DOC_AP    ||
pub fn audit_cmake_parentheses(path: &Path, text: &str, report: &mut CheckReport) {                                  // | || [B.1] FN_AP     ||
    let out = scan_cmake_parentheses(text);                                                                          // | || [B.1] AP_SC     ||
    for line_no in out.unmatched_close_lines {                                                                       // | || [B.1] AP_FOR    ||
        report.push_coded_error(                                                                                     // | || [B.1] AP_E1A    ||
            path, Some(line_no), DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                     // | || [B.1] AP_E1B    ||
            format!("Unmatched closing CMake parenthesis ')' at line {line_no}"),                                    // | || [B.1] AP_E1C    ||
        );                                                                                                           // | || [B.1] AP_E1E    ||
    }                                                                                                                // | || [B.1] AP_EFOR   ||
    if out.unclosed_string {                                                                                         // | || [B.1] AP_US0    ||
        report.push_coded_error(                                                                                     // | || [B.1] AP_US1    ||
            path, None, DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                              // | || [B.1] AP_US2    ||
            "Unclosed CMake string literal (`\"`)",                                                                  // | || [B.1] AP_US3    ||
        );                                                                                                           // | || [B.1] AP_US4    ||
    }                                                                                                                // | || [B.1] AP_USE    ||
    if let Some(open_line) = out.unclosed_open_line {                                                                // | || [B.1] AP_UO0    ||
        report.push_coded_error(                                                                                     // | || [B.1] AP_UO1    ||
            path, Some(open_line), DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                   // | || [B.1] AP_UO2    ||
            format!("Unclosed CMake parenthesis '(' opened at line {open_line}"),                                    // | || [B.1] AP_UO3    ||
        );                                                                                                           // | || [B.1] AP_UO4    ||
    }                                                                                                                // | || [B.1] AP_UOE    ||
}                                                                                                                    // | || [B.1] FN_APE    ||
/**
 * Verifies Option A framed CMake Block 5 scripts route closing state via live conditional logic
 * (`if`/`elseif`) rather than hardcoding `+1:PROCEED` blindly.
 *
 * # Arguments
 * - `path`: Target CMake file path for diagnostic attribution.
 * - `text`: UTF-8 CMake source text.
 * - `report`: Mutable [`CheckReport`] collecting coded Block 5 T4 routing errors.
 *
 * # Returns
 * `()` after checking live T4 branch presence via [`scan_cmake_t4_hardcoded_proceed`].
 *
 * # Panics & Invariants
 * Never panics; non-Option-A files pass cleanly without false errors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0503 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_FORBIDDEN_CALL`.
 */                                                                                                                  // | || [B.1] DOC_T4    ||
pub fn audit_cmake_t4_decisions(path: &Path, text: &str, report: &mut CheckReport) {                                 // | || [B.1] FN_T4     ||
    if scan_cmake_t4_hardcoded_proceed(text) {                                                                       // | || [B.1] T4_CHK    ||
        report.push_coded_error(                                                                                     // | || [B.1] T4_E0     ||
            path, None, DIAG_LANG_CMAKE_FORBIDDEN_CALL,                                                              // | || [B.1] T4_E1     ||
            "Option A CMake Block 5 hardcodes +1:PROCEED without live `if/elseif` T4 routing",                       // | || [B.1] T4_E2     ||
        );                                                                                                           // | || [B.1] T4_E3     ||
    }                                                                                                                // | || [B.1] T4_END    ||
}                                                                                                                    // | || [B.1] FN_T4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 8-Floor `cmake/registry.toml` DAG & Disk Parity Auditor | Z=0 REGISTRY ]--------------------+ || [B.2] REGISTRY  ||
// || | DOC: WHAT - Validates floor ranks, strict dependency monotonicity (`rank(dep) < rank(mod)`), disk & frame pair. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees the 8-Floor CMake House remains strictly acyclic and 1:1 synced with live disk modules.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Consumes `parse_cmake_registry` and `collect_direct_cmake_files`, emitting `E-LANG-0502`.           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Public `audit_cmake_registry_parity` Verifier ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] REG_FN  ||
// || | - - [ Group B.2.1.a: `audit_cmake_registry_parity` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Validates `omnicode/cmake/registry.toml` floor ranks, dependency DAG strict monotonicity
 * (`rank(dep) < rank(mod)`), live disk parity, and companion `registry.frame` alignment.
 *
 * # Arguments
 * - `shared_cmake_dir`: Path to `omnicode/cmake` containing `registry.toml`.
 * - `active_track_id`: Optional active track directory name (e.g., `"track_0"`).
 * - `report`: Mutable [`CheckReport`] collecting coded `DIAG_LANG_CMAKE_REGISTRY_PARITY` errors.
 *
 * # Returns
 * `()` after verifying every floor, module, dependency rank edge, disk file, and frame pair.
 *
 * # Panics & Invariants
 * Returns quietly if `registry.toml` is absent; never panics on missing directories.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_REGISTRY_PARITY`.
 */                                                                                                                  // | || [B.2] DOC_ARP   ||
pub fn audit_cmake_registry_parity(                                                                                  // | || [B.2] FN_ARP    ||
    shared_cmake_dir: &Path, active_track_id: &str, report: &mut CheckReport,                                        // | || [B.2] ARP_A1    ||
) {                                                                                                                  // | || [B.2] ARP_SIG   ||
    let reg_path = shared_cmake_dir.join("registry.toml");                                                           // | || [B.2] ARP_RP    ||
    if !reg_path.is_file() { return; }                                                                               // | || [B.2] ARP_EX    ||
    let Ok(text) = fs::read_to_string(&reg_path) else { return; };                                                   // | || [B.2] ARP_RD    ||
    let Some(ws_root) = shared_cmake_dir.parent() else { return; };                                                  // | || [B.2] ARP_WS    ||
    let (floors, modules) = parse_cmake_registry(&text);                                                             // | || [B.2] ARP_PR    ||
    if floors.is_empty() || modules.is_empty() {                                                                     // | || [B.2] ARP_EM0   ||
        report.push_coded_error(                                                                                     // | || [B.2] ARP_EM1   ||
            &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                        // | || [B.2] ARP_EM2   ||
            "CMake registry.toml must declare at least one `[[floors]]` and `[[modules]]`",                          // | || [B.2] ARP_EM3   ||
        );                                                                                                           // | || [B.2] ARP_EM4   ||
        return;                                                                                                      // | || [B.2] ARP_EM5   ||
    }                                                                                                                // | || [B.2] ARP_EME   ||
    let mut floor_ranks = BTreeMap::new();                                                                           // | || [B.2] ARP_FR    ||
    for f in &floors {                                                                                               // | || [B.2] ARP_FF    ||
        let Some(rk) = f.rank else {                                                                                 // | || [B.2] ARP_FK0   ||
            report.push_coded_error(                                                                                 // | || [B.2] ARP_FK1   ||
                &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                    // | || [B.2] ARP_FK2   ||
                format!("Floor '{}' missing integer rank", f.name),                                                  // | || [B.2] ARP_FK3   ||
            );                                                                                                       // | || [B.2] ARP_FK4   ||
            continue;                                                                                                // | || [B.2] ARP_FK5   ||
        };                                                                                                           // | || [B.2] ARP_FKE   ||
        floor_ranks.insert(f.name.clone(), rk);                                                                      // | || [B.2] ARP_FI    ||
    }                                                                                                                // | || [B.2] ARP_EFF   ||
    let mut mod_ranks = BTreeMap::new();                                                                             // | || [B.2] ARP_MR    ||
    let mut registered_cmake_paths = BTreeSet::new();                                                                // | || [B.2] ARP_RC    ||
    let active_track_prefix = format!("cmake/{active_track_id}/");                                                   // | || [B.2] ARP_TP    ||
    for m in &modules {                                                                                              // | || [B.2] ARP_MF    ||
        if m.path.is_empty() {                                                                                       // | || [B.2] ARP_MP0   ||
            report.push_coded_error(                                                                                 // | || [B.2] ARP_MP1   ||
                &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                    // | || [B.2] ARP_MP2   ||
                "CMake registry [[modules]] entry has empty path",                                                   // | || [B.2] ARP_MP3   ||
            );                                                                                                       // | || [B.2] ARP_MP4   ||
            continue;                                                                                                // | || [B.2] ARP_MP5   ||
        }                                                                                                            // | || [B.2] ARP_MPE   ||
        let Some(rk) = m.rank else {                                                                                 // | || [B.2] ARP_MK0   ||
            report.push_coded_error(                                                                                 // | || [B.2] ARP_MK1   ||
                &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                    // | || [B.2] ARP_MK2   ||
                format!("Module '{}' missing integer rank", m.path),                                                 // | || [B.2] ARP_MK3   ||
            );                                                                                                       // | || [B.2] ARP_MK4   ||
            continue;                                                                                                // | || [B.2] ARP_MK5   ||
        };                                                                                                           // | || [B.2] ARP_MKE   ||
        if let Some(&fl_rk) = floor_ranks.get(&m.floor) {                                                            // | || [B.2] ARP_FL0   ||
            if fl_rk != rk {                                                                                         // | || [B.2] ARP_FL1   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_FL2   ||
                    &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                // | || [B.2] ARP_FL3   ||
                    format!(                                                                                         // | || [B.2] ARP_FL4   ||
                        "Module '{}' rank {} disagrees with floor '{}' rank {}",                                     // | || [B.2] ARP_FL5   ||
                        m.path, rk, m.floor, fl_rk,                                                                  // | || [B.2] ARP_FL6   ||
                    ),                                                                                               // | || [B.2] ARP_FL7   ||
                );                                                                                                   // | || [B.2] ARP_FL8   ||
            }                                                                                                        // | || [B.2] ARP_FL1E  ||
        } else {                                                                                                     // | || [B.2] ARP_UF0   ||
            report.push_coded_error(                                                                                 // | || [B.2] ARP_UF1   ||
                &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                    // | || [B.2] ARP_UF2   ||
                format!("Module '{}' references unknown floor '{}'", m.path, m.floor),                               // | || [B.2] ARP_UF3   ||
            );                                                                                                       // | || [B.2] ARP_UF4   ||
        }                                                                                                            // | || [B.2] ARP_FLE   ||
        mod_ranks.insert(m.path.clone(), rk);                                                                        // | || [B.2] ARP_MI    ||
        let in_scope = m.path.starts_with("cmake/")                                                                  // | || [B.2] ARP_IS0   ||
            && (!m.path.starts_with("cmake/track_") || m.path.starts_with(&active_track_prefix));                    // | || [B.2] ARP_IS1   ||
        if in_scope {                                                                                                // | || [B.2] ARP_IS2   ||
            registered_cmake_paths.insert(m.path.clone());                                                           // | || [B.2] ARP_IS3   ||
            if !ws_root.join(&m.path).is_file() {                                                                    // | || [B.2] ARP_DS0   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_DS1   ||
                    &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                // | || [B.2] ARP_DS2   ||
                    format!("Registered CMake module '{}' missing on disk", m.path),                                 // | || [B.2] ARP_DS3   ||
                );                                                                                                   // | || [B.2] ARP_DS4   ||
            }                                                                                                        // | || [B.2] ARP_DSE   ||
        }                                                                                                            // | || [B.2] ARP_ISE   ||
    }                                                                                                                // | || [B.2] ARP_EMF   ||
    for f in &floors {                                                                                               // | || [B.2] ARP_FM0   ||
        for f_mod in &f.modules {                                                                                    // | || [B.2] ARP_FM1   ||
            if !mod_ranks.contains_key(f_mod) {                                                                      // | || [B.2] ARP_FM2   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_FM3   ||
                    &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                // | || [B.2] ARP_FM4   ||
                    format!("Floor '{}' lists module '{}' missing from [[modules]]", f.name, f_mod),                 // | || [B.2] ARP_FM5   ||
                );                                                                                                   // | || [B.2] ARP_FM6   ||
            }                                                                                                        // | || [B.2] ARP_FM2E  ||
        }                                                                                                            // | || [B.2] ARP_FM1E  ||
    }                                                                                                                // | || [B.2] ARP_FME   ||
    for m in &modules {                                                                                              // | || [B.2] ARP_DG0   ||
        let Some(&rk) = mod_ranks.get(&m.path) else { continue; };                                                   // | || [B.2] ARP_DG1   ||
        for dep in &m.depends_on {                                                                                   // | || [B.2] ARP_DG2   ||
            if let Some(&dep_rk) = mod_ranks.get(dep) {                                                              // | || [B.2] ARP_DG3   ||
                if dep_rk >= rk {                                                                                    // | || [B.2] ARP_DG4   ||
                    report.push_coded_error(                                                                         // | || [B.2] ARP_DG5   ||
                        &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                            // | || [B.2] ARP_DG6   ||
                        format!(                                                                                     // | || [B.2] ARP_DG7   ||
                            concat!(                                                                                 // | || [B.2] ARP_DG8A  ||
                                "CMake DAG rank inversion: '{}' (rank {}) depends on '{}' ",                         // | || [B.2] ARP_DG8B  ||
                                "(rank {}; expected strictly lower rank)",                                           // | || [B.2] ARP_DG8C  ||
                            ),                                                                                       // | || [B.2] ARP_DG8D  ||
                            m.path, rk, dep, dep_rk,                                                                 // | || [B.2] ARP_DG8E  ||
                        ),                                                                                           // | || [B.2] ARP_DG9   ||
                    );                                                                                               // | || [B.2] ARP_DGA   ||
                }                                                                                                    // | || [B.2] ARP_DG4E  ||
            } else {                                                                                                 // | || [B.2] ARP_UD0   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_UD1   ||
                    &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                // | || [B.2] ARP_UD2   ||
                    format!("Module '{}' depends on unregistered '{}'", m.path, dep),                                // | || [B.2] ARP_UD3   ||
                );                                                                                                   // | || [B.2] ARP_UD4   ||
            }                                                                                                        // | || [B.2] ARP_DG3E  ||
        }                                                                                                            // | || [B.2] ARP_DG2E  ||
    }                                                                                                                // | || [B.2] ARP_DGE   ||
    let mut disk_cmake_paths = BTreeSet::new();                                                                      // | || [B.2] ARP_DK0   ||
    collect_direct_cmake_files(shared_cmake_dir, ws_root, &mut disk_cmake_paths);                                    // | || [B.2] ARP_DK1   ||
    if !active_track_id.is_empty() {                                                                                 // | || [B.2] ARP_DK2   ||
        let trk_dir = shared_cmake_dir.join(active_track_id);                                                        // | || [B.2] ARP_DK3   ||
        collect_direct_cmake_files(&trk_dir, ws_root, &mut disk_cmake_paths);                                        // | || [B.2] ARP_DK4   ||
    }                                                                                                                // | || [B.2] ARP_DK2E  ||
    for live in disk_cmake_paths {                                                                                   // | || [B.2] ARP_LV0   ||
        if !registered_cmake_paths.contains(&live) {                                                                 // | || [B.2] ARP_LV1   ||
            report.push_coded_error(                                                                                 // | || [B.2] ARP_LV2   ||
                &reg_path, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                                    // | || [B.2] ARP_LV3   ||
                format!("Live CMake module '{live}' on disk is unregistered in registry.toml"),                      // | || [B.2] ARP_LV4   ||
            );                                                                                                       // | || [B.2] ARP_LV5   ||
        }                                                                                                            // | || [B.2] ARP_LV1E  ||
    }                                                                                                                // | || [B.2] ARP_LVE   ||
    let reg_frame = shared_cmake_dir.join("registry.frame");                                                         // | || [B.2] ARP_RF0   ||
    if reg_frame.is_file() && let Ok(ftext) = fs::read_to_string(&reg_frame) {                                       // | || [B.2] ARP_RF1   ||
        let mut frame_ok = true;                                                                                     // | || [B.2] ARP_RF2   ||
        for f in &floors {                                                                                           // | || [B.2] ARP_RF3   ||
            if !f.name.is_empty() && !ftext.contains(&f.name) {                                                      // | || [B.2] ARP_RF4   ||
                frame_ok = false;                                                                                    // | || [B.2] ARP_RF5   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_RF6   ||
                    &reg_frame, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                               // | || [B.2] ARP_RF7   ||
                    format!(                                                                                         // | || [B.2] ARP_RF8A  ||
                        "CMake registry.frame missing floor '{}' declared in registry.toml", f.name,                 // | || [B.2] ARP_RF8B  ||
                    ),                                                                                               // | || [B.2] ARP_RF8C  ||
                );                                                                                                   // | || [B.2] ARP_RF9   ||
            }                                                                                                        // | || [B.2] ARP_RF4E  ||
        }                                                                                                            // | || [B.2] ARP_RF3E  ||
        for m in &modules {                                                                                          // | || [B.2] ARP_RM0   ||
            if !m.path.is_empty() && !ftext.contains(&m.path) {                                                      // | || [B.2] ARP_RM1   ||
                frame_ok = false;                                                                                    // | || [B.2] ARP_RM2   ||
                report.push_coded_error(                                                                             // | || [B.2] ARP_RM3   ||
                    &reg_frame, None, DIAG_LANG_CMAKE_REGISTRY_PARITY,                                               // | || [B.2] ARP_RM4   ||
                    format!(                                                                                         // | || [B.2] ARP_RM5A  ||
                        "CMake registry.frame missing module '{}' declared in registry.toml",                        // | || [B.2] ARP_RM5B  ||
                        m.path,                                                                                      // | || [B.2] ARP_RM5C  ||
                    ),                                                                                               // | || [B.2] ARP_RM5D  ||
                );                                                                                                   // | || [B.2] ARP_RM6   ||
            }                                                                                                        // | || [B.2] ARP_RM1E  ||
        }                                                                                                            // | || [B.2] ARP_RM0E  ||
        if frame_ok {                                                                                                // | || [B.2] ARP_TR0   ||
            report.push_trace(                                                                                       // | || [B.2] ARP_TR1   ||
                "cmake-frame-pair", &reg_frame,                                                                      // | || [B.2] ARP_TR2   ||
                format!(                                                                                             // | || [B.2] ARP_TR3   ||
                    "registry.frame == registry.toml ({} floors, {} modules)",                                       // | || [B.2] ARP_TR4   ||
                    floors.len(), modules.len(),                                                                     // | || [B.2] ARP_TR5   ||
                ),                                                                                                   // | || [B.2] ARP_TR6   ||
            );                                                                                                       // | || [B.2] ARP_TR7   ||
        }                                                                                                            // | || [B.2] ARP_TRE   ||
    }                                                                                                                // | || [B.2] ARP_RFE   ||
}                                                                                                                    // | || [B.2] FN_ARPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Primary CMake Content Auditors & Leaf Status Gate | Z=0 PRIMARY ]-----------------------------+ || [B.3] PRIMARY   ||
// || | DOC: WHAT - Exposes `audit_cmake_content_scoped`, `audit_cmake_content_with_rules`, and `eval_cmake_verify_*`.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of public CMake audit entrypoints while emitting structured `DIAG_LANG_CMAKE_*`.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Runs common hygiene, Class A/B guards, paren/T4 gates, and Rung 6 5-Block framework auditors.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Scoped & Rule-Driven CMake Auditors + Pure Status Gate ([MIN/REQ]) ]------------------------------- | || [B.3.1] PRM_FNS ||
// || | - - [ Group B.3.1.a: `audit_cmake_content*` & `eval_cmake_verify_status` ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Audits `CMakeLists.txt` and `*.cmake` modules for 5-Block hygiene, Class A/B guards,
 * balanced parentheses, live Block 5 T4 routing, and Metadata..Closing integrity.
 *
 * # Arguments
 * - `path`: Target `CMakeLists.txt` or `*.cmake` file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing W^X shebang and 5-Block policy.
 * - `scope_mode`: Explicit [`ScopeMode`] (`Auto`, `Whole`, or `Block`).
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and `[cmake]` traces.
 *
 * # Returns
 * `()` after incrementing `report.items_checked` and emitting all applicable DAR tickets.
 *
 * # Panics & Invariants
 * Never panics on malformed UTF-8 or unbalanced CMake syntax.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: Shebang, Class A/B guard, or paren/quote fault.
 * - `[E-LANG-0503 | Tryte5 244/0xF4 Rollback]`: Hardcoded Block 5 `+1:PROCEED` without branch.
 */                                                                                                                  // | || [B.3] DOC_ACS   ||
pub fn audit_cmake_content_scoped(                                                                                   // | || [B.3] FN_ACS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.3] ACS_A1    ||
) {                                                                                                                  // | || [B.3] ACS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.3] ACS_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.3] ACS_RS    ||
    let scope = detect_audit_scope(path, raw_str, scope_mode);                                                       // | || [B.3] ACS_SC0   ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {                       // | || [B.3] ACS_HYG   ||
        return;                                                                                                      // | || [B.3] ACS_HYGR  ||
    };                                                                                                               // | || [B.3] ACS_HYGE  ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.3] ACS_SC1   ||
    if rules.forbid_shebang && text.starts_with("#!") {                                                              // | || [B.3] ACS_SH0   ||
        report.push_coded_error(                                                                                     // | || [B.3] ACS_SH1   ||
            path, Some(1), DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                           // | || [B.3] ACS_SH2   ||
            "CMakeLists.txt must remain W^X passive (`#!` shebang forbidden)",                                       // | || [B.3] ACS_SH3   ||
        );                                                                                                           // | || [B.3] ACS_SH4   ||
    }                                                                                                                // | || [B.3] ACS_SHE   ||
    if scope.has_block(2) {                                                                                          // | || [B.3] ACS_B2    ||
        if is_cmake_module_path(path) {                                                                              // | || [B.3] ACS_MD0   ||
            let mg = scan_cmake_module_guards(&text);                                                                // | || [B.3] ACS_MD1   ||
            if !mg.has_include_guard {                                                                               // | || [B.3] ACS_MD2   ||
                report.push_coded_error(                                                                             // | || [B.3] ACS_MD2A  ||
                    path, None, DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                      // | || [B.3] ACS_MD2B  ||
                    "CMake module (*.cmake) missing `include_guard(GLOBAL)`",                                        // | || [B.3] ACS_MD2C  ||
                );                                                                                                   // | || [B.3] ACS_MD2E  ||
            }                                                                                                        // | || [B.3] ACS_MD2X  ||
            if let Some(ln) = mg.active_project_line {                                                               // | || [B.3] ACS_MD3   ||
                report.push_coded_error(                                                                             // | || [B.3] ACS_MD3A  ||
                    path, Some(ln), DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                  // | || [B.3] ACS_MD3B  ||
                    concat!(                                                                                         // | || [B.3] ACS_MD3C  ||
                        "CMake module (*.cmake) must not declare `project(...)`; ",                                  // | || [B.3] ACS_MD3D  ||
                        "keep it in root CMakeLists.txt",                                                            // | || [B.3] ACS_MD3E  ||
                    ),                                                                                               // | || [B.3] ACS_MD3F  ||
                );                                                                                                   // | || [B.3] ACS_MD3G  ||
            }                                                                                                        // | || [B.3] ACS_MD3X  ||
        } else if !text.contains("cmake_minimum_required") || !text.contains("project(") {                           // | || [B.3] ACS_RT0   ||
            report.push_coded_error(                                                                                 // | || [B.3] ACS_RT1   ||
                path, None, DIAG_LANG_CMAKE_FLOOR_OR_GUARD,                                                          // | || [B.3] ACS_RT2   ||
                "CMakeLists.txt missing `cmake_minimum_required(...)` or `project(...)`",                            // | || [B.3] ACS_RT3   ||
            );                                                                                                       // | || [B.3] ACS_RT4   ||
        }                                                                                                            // | || [B.3] ACS_MDE   ||
    }                                                                                                                // | || [B.3] ACS_B2E   ||
    audit_cmake_parentheses(path, &text, report);                                                                    // | || [B.3] ACS_PAR   ||
    if scope.has_block(5) { audit_cmake_t4_decisions(path, &text, report); }                                         // | || [B.3] ACS_T4    ||
    if scope.has_block(1) {                                                                                          // | || [B.3] ACS_FW1   ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);                           // | || [B.3] ACS_FW1C  ||
    }                                                                                                                // | || [B.3] ACS_FW1E  ||
    if scope.has_block(2) {                                                                                          // | || [B.3] ACS_FW2   ||
        audit_opening_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);                            // | || [B.3] ACS_FW2C  ||
    }                                                                                                                // | || [B.3] ACS_FW2E  ||
    if scope.has_block(3) {                                                                                          // | || [B.3] ACS_FW3   ||
        audit_body_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);                               // | || [B.3] ACS_FW3C  ||
    }                                                                                                                // | || [B.3] ACS_FW3E  ||
    if scope.has_block(4) {                                                                                          // | || [B.3] ACS_FW4   ||
        audit_audit_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);                              // | || [B.3] ACS_FW4C  ||
    }                                                                                                                // | || [B.3] ACS_FW4E  ||
    if scope.has_block(5) {                                                                                          // | || [B.3] ACS_FW5   ||
        audit_closing_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);                            // | || [B.3] ACS_FW5C  ||
    }                                                                                                                // | || [B.3] ACS_FW5E  ||
    report.push_trace(                                                                                               // | || [B.3] ACS_TR0   ||
        "cmake", path,                                                                                               // | || [B.3] ACS_TR1   ||
        format!(                                                                                                     // | || [B.3] ACS_TR2   ||
            concat!(                                                                                                 // | || [B.3] ACS_TR3A  ||
                "{} lines; 5-Block + Sovereign meta, open, body, audit, closing & ",                                 // | || [B.3] ACS_TR3B  ||
                "CMake T4/parens (mask=0x{:02X})",                                                                   // | || [B.3] ACS_TR3C  ||
            ),                                                                                                       // | || [B.3] ACS_TR3D  ||
            text.lines().count(), scope.present_mask(),                                                              // | || [B.3] ACS_TR4   ||
        ),                                                                                                           // | || [B.3] ACS_TR5   ||
    );                                                                                                               // | || [B.3] ACS_TRE   ||
}                                                                                                                    // | || [B.3] FN_ACSE   ||
/**
 * Audits `CMakeLists.txt` and `*.cmake` modules using loaded `rules` and [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Target CMake file path.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing CMake policies.
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics and traces.
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_cmake_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics; auto-detects single-block template prefabs vs full 5-Block scripts.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501]` and `[E-LANG-0503]` emitted via [`audit_cmake_content_scoped`].
 */                                                                                                                  // | || [B.3] DOC_ACR   ||
pub fn audit_cmake_content_with_rules(                                                                               // | || [B.3] FN_ACR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.3] ACR_A1    ||
) {                                                                                                                  // | || [B.3] ACR_SIG   ||
    audit_cmake_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                           // | || [B.3] ACR_CL    ||
}                                                                                                                    // | || [B.3] FN_ACRE   ||
/**
 * Evaluates [`CmakeLeafStatus`] for `cmake::verify` from ABI revision and self-audit readiness.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when downward seals and `cmake_self_audit()` hold cleanly.
 *
 * # Returns
 * - [`CmakeLeafStatus::Halt`] (`-2`) if lower seals fail or `rev != 5`.
 * - [`CmakeLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`CmakeLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_cmake_verify_status(rev: u32, ready: bool) -> CmakeLeafStatus {                                    // | || [B.3] FN_EV     ||
    if CMAKE_TYPES_SEALED != 1 || CMAKE_SCAN_SEALED != 1 || rev != CMAKE_VERIFY_INTERFACE_REV {                      // | || [B.3] EV_H0     ||
        CmakeLeafStatus::Halt                                                                                        // | || [B.3] EV_H1     ||
    } else if !ready { CmakeLeafStatus::Rollback }                                                                   // | || [B.3] EV_R      ||
    else { CmakeLeafStatus::Proceed }                                                                              // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Verifies CMake build files and the 8-Floor registry DAG with clear actionable messages.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Routes paren checks, Block 5 live T4, 8-Floor DAG parity & Rung 6 5-Block checks : || [B.4] INTERMED  ||
// ||   :   onto structured `DIAG_LANG_CMAKE_*` DAR codes while preserving every legacy public entrypoint verbatim.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) downward-interlocked on                : || [B.4] ENGINE    ||
// ||   :   `CMAKE_TYPES_SEALED == 1 && CMAKE_SCAN_SEALED == 1` ahead of Block 4 self-audit and 16B Proof Sheet.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=false | no_leak=true | audience=tri              : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking `CMAKE_TYPES_SEALED`, `SCAN_SEALED` & PODs.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `cmake_self_audit()` verifying nominal module & unclosed paren catch.        | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `cmake_verify_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving parens, T4, DAG parity & `0x04` commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `cmake_verify_proof_sheet()` (1x eval -> `0x04` baton).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `CMAKE_TYPES_SEALED == 1`, `CMAKE_SCAN_SEALED == 1`, Rev 5, baton `0x04` & 12B/16B PODs.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any lower CMake seal, DAR code, or POD size drifts.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified at compile time.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Downward Seals, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time CMake Verify Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CMAKE_TYPES_SEALED == 1 && CMAKE_SCAN_SEALED == 1);                                          // ==| || [A.1] LOW_PIN   ||
const _: () = assert!(CMAKE_VERIFY_INTERFACE_REV == 5 && CMAKE_VERIFY_BATON_BIT == 0x04);                          // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!CMAKE_VERIFY_MODULE_ID.is_empty());                                                         // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_CMAKE_FLOOR_OR_GUARD.subcode == 501);                                              // ==| || [A.1] D501_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D502_0    ||
    DIAG_LANG_CMAKE_REGISTRY_PARITY.subcode == 502                                                                   // | || [A.1] D502_1    ||
        && DIAG_LANG_CMAKE_FORBIDDEN_CALL.subcode == 503                                                             // | || [A.1] D503_1    ||
        && super::types::DIAG_LANG_CMAKE_SELF_AUDIT_HALT.subcode == 504,                                             // | || [A.1] D504_1    ||
);                                                                                                                 // ==| || [A.1] D504_E    ||
const _: () = assert!(core::mem::size_of::<CmakeVerifyFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CmakeVerifyProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean Class B `*.cmake` approval and unclosed parenthesis rejection strictly in memory.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves canonical `cmake_self_audit()` exported verbatim by `cmake/mod.rs`.                       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `audit_cmake_content_with_rules` on nominal and broken paren fixtures without touching disk.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Public In-Memory `cmake_self_audit` Probe ([MIN/REQ]) ]-------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `cmake_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies CMake parenthesis checking, Class B module isolation, and live T4 routing enforcement
 * strictly in memory without touching disk.
 *
 * # Arguments
 * None (validates compiled CMake verifier rules against nominal and fault-injected fixtures).
 *
 * # Returns
 * `Ok(())` when a valid module passes with zero errors and an unclosed `(` triggers a finding.
 *
 * # Errors
 * Returns a static `[E-LANG-0504]` diagnostic description if nominal or fault checks fail.
 *
 * # Panics & Invariants
 * Pure in-memory self-audit with zero filesystem writes; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: Tested via unclosed parenthesis injection.
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Returned if self-audit invariants drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn cmake_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let ok_mod = concat!(                                                                                            // | || [A.2] SA_OK0    ||
        "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",                                                           // | || [A.2] SA_OK1    ||
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                      // | || [A.2] SA_OK2    ||
    );                                                                                                               // | || [A.2] SA_OKE    ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_ROK    ||
    audit_cmake_content_with_rules(                                                                                  // | || [A.2] SA_C1     ||
        Path::new("cmake/toolchain.cmake"), ok_mod.as_bytes(), &rules, &mut r_ok,                                    // | || [A.2] SA_C2     ||
    );                                                                                                               // | || [A.2] SA_C3     ||
    if r_ok.error_count() != 0 {                                                                                     // | || [A.2] SA_E10    ||
        return Err("[E-LANG-0504] cmake self-audit failed: valid module reported errors");                           // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let bad_paren = concat!(                                                                                         // | || [A.2] SA_BP0    ||
        "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL\n",                                                            // | || [A.2] SA_BP1    ||
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                      // | || [A.2] SA_BP2    ||
    );                                                                                                               // | || [A.2] SA_BPE    ||
    let mut r_bad = CheckReport::default();                                                                          // | || [A.2] SA_RBD    ||
    audit_cmake_content_with_rules(                                                                                  // | || [A.2] SA_C4     ||
        Path::new("cmake/toolchain.cmake"), bad_paren.as_bytes(), &rules, &mut r_bad,                                // | || [A.2] SA_C5     ||
    );                                                                                                               // | || [A.2] SA_C6     ||
    let caught = r_bad.issues.iter().any(|i| {                                                                       // | || [A.2] SA_CT0    ||
        i.diag_code == Some(DIAG_LANG_CMAKE_FLOOR_OR_GUARD)                                                          // | || [A.2] SA_CT1    ||
            && i.message.contains("Unclosed CMake parenthesis")                                                      // | || [A.2] SA_CT2    ||
    });                                                                                                              // | || [A.2] SA_CTE    ||
    if !caught {                                                                                                     // | || [A.2] SA_E20    ||
        return Err("[E-LANG-0504] cmake self-audit failed: unclosed parenthesis escaped check");                     // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `cmake_verify_triad_gate(rev)` and pins the 4-row `DIAG_LANG_CMAKE_*` DAR ledger.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `cmake_self_audit()` then `eval_cmake_verify_status(rev, true)`.                              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `cmake_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `cmake_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the Wing-7B `cmake::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`CmakeLeafStatus::Proceed`] when `cmake_self_audit()` passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn cmake_verify_triad_gate(rev: u32) -> CmakeLeafStatus {                                                        // | || [A.3] FN_TG     ||
    if cmake_self_audit().is_err() { return CmakeLeafStatus::Halt; }                                                 // | || [A.3] TG_SA     ||
    eval_cmake_verify_status(rev, true)                                                                            // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | DAR_LEDGER : E-LANG-0501 (Floor/Guard) | E-LANG-0502 (Registry DAG) | E-LANG-0503 (Static T4) | E-LANG-0504     | || [A.3] DAR_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs all migrated CMake tests (quote/gutter parens, T4, DAG rank inversion, 5-floor parity & 0x04). | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy CMake verification coverage plus coded `DIAG_LANG_CMAKE_*` assertions.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with automatic temp-dir cleanup and zero Block 3 leakage.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `cmake::verify` Unit Suite ([STD]) ]-------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying quote/gutter-safe parens and live T4.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `#` Option A gutters, quoted parens, and `if/elseif` T4 routing report 0 errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if any nominal CMake module triggers a false error.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` with zero `[E-LANG-0501]` or `[E-LANG-0503]` issues.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_cmake_sec1_always_pass_parens_ignore_quotes_and_option_a_gutters() {                                     // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let mod_src = concat!(                                                                                       // | || [A.4] T1_S0     ||
            "# +=\n# BLOCK 1:\n",                                                                                    // | || [A.4] T1_S1     ||
            "# || COMMENT WITH (UNCLOSED PAREN IN PROSE | || [O.1] DOC ||\n",                                        // | || [A.4] T1_S2     ||
            "# BLOCK 2:\ninclude_guard(GLOBAL) # | || [O.1] GUARD ||\n",                                             // | || [A.4] T1_S3     ||
            "set(MSG \"literal (paren)\")\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                    // | || [A.4] T1_S4     ||
            "if(OMNI_T4 STREQUAL \"+1:PROCEED\")\n",                                                                 // | || [A.4] T1_S5     ||
            "    set(OMNI_MOD_CLOSING_STATE \"+1:PROCEED\")\n",                                                      // | || [A.4] T1_S6     ||
            "elseif(OMNI_T4 STREQUAL \"0:AWAIT\")\n",                                                                // | || [A.4] T1_S7     ||
            "    set(OMNI_MOD_CLOSING_STATE \"0:AWAIT\")\nendif()\n",                                                // | || [A.4] T1_S8     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_RP     ||
        audit_cmake_content_with_rules(                                                                              // | || [A.4] T1_C1     ||
            Path::new("cmake/toolchain.cmake"), mod_src.as_bytes(), &rules, &mut r,                                  // | || [A.4] T1_C2     ||
        );                                                                                                           // | || [A.4] T1_C3     ||
        assert_eq!(r.error_count(), 0, "{:?}", r.issues);                                                            // | || [A.4] T1_A1     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test catching unbalanced parens and hardcoded Block 5 T4.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `E-LANG-0501` and `E-LANG-0503` are both emitted on the injected fault fixture.
     *
     * # Panics & Invariants
     * Panics via `assert!` if either unbalanced parens or static `+1:PROCEED` escapes.
     *
     * # Diagnostic & DAR Codes
     * Asserts `DIAG_LANG_CMAKE_FLOOR_OR_GUARD` (`0501`) and `DIAG_LANG_CMAKE_FORBIDDEN_CALL`
     * (`0503`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_cmake_sec2_never_fail_catches_unbalanced_parens_and_static_closing() {                                   // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let bad = concat!(                                                                                           // | || [A.4] T2_B0     ||
            "# +=\n# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",                                                 // | || [A.4] T2_B1     ||
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                  // | || [A.4] T2_B2     ||
            "set(OMNI_MOD_CLOSING_STATE \"+1:PROCEED\")\nset(BROKEN ))\n",                                           // | || [A.4] T2_B3     ||
        );                                                                                                           // | || [A.4] T2_BE     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2_RP     ||
        audit_cmake_content_with_rules(                                                                              // | || [A.4] T2_C1     ||
            Path::new("cmake/toolchain.cmake"), bad.as_bytes(), &rules, &mut r,                                      // | || [A.4] T2_C2     ||
        );                                                                                                           // | || [A.4] T2_C3     ||
        assert!(                                                                                                     // | || [A.4] T2_A1     ||
            r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_CMAKE_FLOOR_OR_GUARD)                              // | || [A.4] T2_A2     ||
                && i.message.contains("Unmatched closing CMake parenthesis")),                                       // | || [A.4] T2_A3     ||
            "{:?}", r.issues,                                                                                        // | || [A.4] T2_A4     ||
        );                                                                                                           // | || [A.4] T2_A5     ||
        assert!(                                                                                                     // | || [A.4] T2_A6     ||
            r.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_CMAKE_FORBIDDEN_CALL)                              // | || [A.4] T2_A7     ||
                && i.message.contains("hardcodes +1:PROCEED")),                                                      // | || [A.4] T2_A8     ||
            "{:?}", r.issues,                                                                                        // | || [A.4] T2_A9     ||
        );                                                                                                           // | || [A.4] T2_AA     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 2 (`Never Fail`) inline test rejecting same-rank DAG inversion in `registry.toml`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when same-rank dependency triggers `DIAG_LANG_CMAKE_REGISTRY_PARITY` (`0502`).
     *
     * # Panics & Invariants
     * Cleans up its PID-scoped temp directory on exit; panics via `assert!` on regression.
     *
     * # Diagnostic & DAR Codes
     * Asserts `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]` on rank inversion.
     */                                                                                                              // | || [A.4] DOC_T2B   ||
    #[test]                                                                                                          // | || [A.4] T2B_AT    ||
    fn test_cmake_sec2_never_fail_rejects_same_rank_dependency_in_registry() {                                       // | || [A.4] T2B_FN    ||
        let tmp = std::env::temp_dir().join(format!("omnicheck_reg_dag_{}", std::process::id()));                    // | || [A.4] T2B_TP    ||
        let cmake_dir = tmp.join("cmake");                                                                           // | || [A.4] T2B_CD    ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T2B_RM0   ||
        fs::create_dir_all(&cmake_dir).expect("create temp cmake dir");                                              // | || [A.4] T2B_MK    ||
        fs::write(cmake_dir.join("a.cmake"), "include_guard(GLOBAL)\n").expect("write a");                           // | || [A.4] T2B_WA    ||
        fs::write(cmake_dir.join("b.cmake"), "include_guard(GLOBAL)\n").expect("write b");                           // | || [A.4] T2B_WB    ||
        let reg = concat!(                                                                                           // | || [A.4] T2B_R0    ||
            "[[floors]]\nname = \"f0\"\nrank = 0\n",                                                                 // | || [A.4] T2B_R1    ||
            "modules = [\"cmake/a.cmake\", \"cmake/b.cmake\"]\n",                                                    // | || [A.4] T2B_R2    ||
            "[[modules]]\npath = \"cmake/a.cmake\"\nfloor = \"f0\"\nrank = 0\ndepends_on = []\n",                    // | || [A.4] T2B_R3    ||
            "[[modules]]\npath = \"cmake/b.cmake\"\nfloor = \"f0\"\nrank = 0\n",                                     // | || [A.4] T2B_R4    ||
            "depends_on = [\"cmake/a.cmake\"]\n",                                                                    // | || [A.4] T2B_R5    ||
        );                                                                                                           // | || [A.4] T2B_RE    ||
        fs::write(cmake_dir.join("registry.toml"), reg).expect("write registry");                                    // | || [A.4] T2B_WR    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2B_RP    ||
        audit_cmake_registry_parity(&cmake_dir, "", &mut rep);                                                       // | || [A.4] T2B_CL    ||
        assert!(                                                                                                     // | || [A.4] T2B_A1    ||
            rep.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_CMAKE_REGISTRY_PARITY)                           // | || [A.4] T2B_A2    ||
                && i.message.contains("rank inversion")),                                                            // | || [A.4] T2B_A3    ||
            "{:?}", rep.issues,                                                                                      // | || [A.4] T2B_A4    ||
        );                                                                                                           // | || [A.4] T2B_A5    ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T2B_RM1   ||
    }                                                                                                                // | || [A.4] T2B_END   ||
    /**
     * Section 3 (`Invariants`) inline test proving monotonic 3-floor + `track_0` registry parity.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when monotonic floor ranks and live disk `.cmake` files report zero errors.
     *
     * # Panics & Invariants
     * Cleans up its PID-scoped temp directory on exit; panics via `assert_eq!` on drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` registry parity without `[E-LANG-0502]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_cmake_sec3_invariants_registry_passes_monotonic_5_floor_parity() {                                       // | || [A.4] T3_FN     ||
        let tmp = std::env::temp_dir().join(format!("omnicheck_reg_ok_{}", std::process::id()));                     // | || [A.4] T3_TP     ||
        let cmake_dir = tmp.join("cmake");                                                                           // | || [A.4] T3_CD     ||
        let t0_dir = cmake_dir.join("track_0");                                                                      // | || [A.4] T3_T0     ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T3_RM0    ||
        fs::create_dir_all(&t0_dir).expect("create temp t0 cmake dir");                                              // | || [A.4] T3_MK     ||
        fs::write(cmake_dir.join("toolchain.cmake"), "include_guard(GLOBAL)\n").expect("tc");                        // | || [A.4] T3_W1     ||
        fs::write(cmake_dir.join("probe_factory.cmake"), "include_guard(GLOBAL)\n").expect("pf");                    // | || [A.4] T3_W2     ||
        fs::write(t0_dir.join("headers.cmake"), "include_guard(GLOBAL)\n").expect("hdr");                            // | || [A.4] T3_W3     ||
        let reg = concat!(                                                                                           // | || [A.4] T3_R0     ||
            "[[floors]]\nname = \"f0\"\nrank = 0\nmodules = [\"cmake/toolchain.cmake\"]\n",                          // | || [A.4] T3_R1     ||
            "[[floors]]\nname = \"f1\"\nrank = 1\nmodules = [\"cmake/probe_factory.cmake\"]\n",                      // | || [A.4] T3_R2     ||
            "[[floors]]\nname = \"f2\"\nrank = 2\nmodules = [\"cmake/track_0/headers.cmake\"]\n",                    // | || [A.4] T3_R3     ||
            "[[modules]]\npath = \"cmake/toolchain.cmake\"\nfloor = \"f0\"\nrank = 0\n",                             // | || [A.4] T3_R4     ||
            "depends_on = []\n",                                                                                     // | || [A.4] T3_R5     ||
            "[[modules]]\npath = \"cmake/probe_factory.cmake\"\nfloor = \"f1\"\nrank = 1\n",                         // | || [A.4] T3_R6     ||
            "depends_on = [\"cmake/toolchain.cmake\"]\n",                                                            // | || [A.4] T3_R7     ||
            "[[modules]]\npath = \"cmake/track_0/headers.cmake\"\nfloor = \"f2\"\nrank = 2\n",                       // | || [A.4] T3_R8     ||
            "depends_on = [\"cmake/toolchain.cmake\"]\n",                                                            // | || [A.4] T3_R9     ||
        );                                                                                                           // | || [A.4] T3_RE     ||
        fs::write(cmake_dir.join("registry.toml"), reg).expect("write reg");                                         // | || [A.4] T3_WR     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T3_RP     ||
        audit_cmake_registry_parity(&cmake_dir, "track_0", &mut rep);                                                // | || [A.4] T3_CL     ||
        assert_eq!(rep.error_count(), 0, "{:?}", rep.issues);                                                        // | || [A.4] T3_A1     ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T3_RM1    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying `cmake_self_audit`, 16B Proof Sheet & `0x04`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `cmake_verify_proof_sheet` packs `0x04` and `commit_cmake_verify_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_cmake_verify_sec4_emergence_proof_sheet_and_commit() {                                                   // | || [A.4] T4_FN     ||
        assert!(cmake_self_audit().is_ok());                                                                         // | || [A.4] T4_SA     ||
        assert_eq!(cmake_verify_triad_gate(5), CmakeLeafStatus::Proceed);                                            // | || [A.4] T4_TG     ||
        let ps = cmake_verify_proof_sheet();                                                                         // | || [A.4] T4_PS     ||
        let card = cmake_verify_flight_card();                                                                       // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_cmake_verify_ready());                                                                            // | || [A.4] T4_RD     ||
        assert_eq!(commit_cmake_verify_baton(&card), Ok(CMAKE_VERIFY_BATON_BIT));                                    // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CmakeVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `cmake/mod.rs` verify `cmake::verify` in O(1) without cascading re-evaluations.                | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `cmake_verify_flight_card` and `is_cmake_verify_ready`.                      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `cmake_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `cmake::verify` criteria once (`1x`) and synthesizes a 16-byte
 * [`CmakeVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates downward seals and [`cmake_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`CmakeVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 504` (`[E-LANG-0504 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn cmake_verify_proof_sheet() -> CmakeVerifyProofSheet {                                                         // | || [A.5] FN_PS     ||
    let s1: i8 = if CMAKE_TYPES_SEALED == 1 && CMAKE_SCAN_SEALED == 1                                                // | || [A.5] PS_S1A    ||
        && CMAKE_VERIFY_INTERFACE_REV == 5                                                                           // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if cmake_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_cmake_verify_status(CMAKE_VERIFY_INTERFACE_REV, true) as i8                                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && CMAKE_VERIFY_SEALED == 1 { s3 } else { -2 };                               // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 504 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (CMAKE_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                           // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    CmakeVerifyProofSheet {                                                                                          // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves every CMake paren, guard & 8-Floor registry check works honestly before launch. : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, `cmake_self_audit`, 5 inline tests & 16B Proof.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B CMake verify leaf (`0x04`) `rust_audit.lib` bench releasing     : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `cmake_verify_flight_card` & `is_cmake_verify_ready`.                      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_cmake_verify_rail` & `project_cmake_verify_tryte5`.               | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `CMAKE_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_cmake_verify` & `commit_cmake_verify_baton`.                   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `CmakeVerifyFlightCard` via 1x `cmake_verify_proof_sheet` & exposes leaf readiness. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `cmake_verify_flight_card` & `is_cmake_verify_ready` ([MIN/REQ]) ]--------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`CmakeVerifyFlightCard`] by evaluating [`cmake_verify_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `cmake_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`CmakeVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 504` (`[E-LANG-0504 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn cmake_verify_flight_card() -> CmakeVerifyFlightCard {                                                         // | || [C.1] FN_FC     ||
    let ps = cmake_verify_proof_sheet();                                                                             // | || [C.1] FC_PS     ||
    CmakeVerifyFlightCard {                                                                                          // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { CMAKE_VERIFY_BATON_BIT } else { 0 },                                   // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cmake::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `cmake_verify_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_cmake_verify_ready() -> bool { cmake_verify_proof_sheet().earned_baton != 0 }                            // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CmakeVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B CMake verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_cmake_verify_rail` & `project_cmake_verify_tryte5` ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`CmakeVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_cmake_verify_rail(card: &CmakeVerifyFlightCard) -> &'static str {                               // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`CmakeVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeVerifyFlightCard`].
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
pub const fn project_cmake_verify_tryte5(card: &CmakeVerifyFlightCard) -> u8 {                                       // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `CMAKE_VERIFY_SEALED = 1` consumed by `cmake/mod.rs`.           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `cmake/` without recursive runtime audits.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `cmake/mod.rs` `A.1`.                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `CMAKE_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `cmake::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify downward `CMAKE_TYPES_SEALED == 1`,
 * `CMAKE_SCAN_SEALED == 1`, and 12B/16B PODs; read by `cmake/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const CMAKE_VERIFY_SEALED: u32 = 1;                                                                            // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `CMAKE_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_cmake_verify` pure predicate gating `commit_cmake_verify_baton`.                        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_cmake_verify` & `commit_cmake_verify_baton` ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_cmake_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` in [`commit_cmake_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_cmake_verify(card: &CmakeVerifyFlightCard) -> bool {                                         // | || [C.4] FN_CAN    ||
    CMAKE_VERIFY_SEALED == 1 && card.baton_mask == CMAKE_VERIFY_BATON_BIT && card.dar_code == 0                      // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_cmake_verify`] before releasing `CMAKE_VERIFY_BATON_BIT`
 * (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(CMAKE_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0504")` whenever [`can_commit_cmake_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_CMAKE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_cmake_verify_baton(card: &CmakeVerifyFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if can_commit_cmake_verify(card) { Ok(CMAKE_VERIFY_BATON_BIT) } else { Err("E-LANG-0504") }                    // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes CMake build verification cleanly so the 8-Floor CMake House stays solid.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_cmake_*`, `cmake_self_audit` & `0x04` baton seal.                 : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B CMake verify (`0x04`) leaf closing with 12B/16B PODs & witness. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Parens, live T4 & 8-Floor registry DAG clear `0x04` baton cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby CMake verifier posture resting calmly at `0:AWAIT`.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Paren, guard, static T4, or rank inversion defect isolated cleanly.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Lower seal or self-audit trip stops fail-closed (`E-LANG-0504`).           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 14:42 (open:WEB) [C102.18[--+--]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Arise, let us be going. Behold, he who betrays me is at hand.""                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
