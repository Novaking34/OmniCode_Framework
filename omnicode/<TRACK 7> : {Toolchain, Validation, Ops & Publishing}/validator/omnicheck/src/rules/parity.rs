// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4F Rules Disk Parity Leaf  | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/parity.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.parity                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4F - Disk Rule Capsule Discovery, Pre-Audit Callback & 1:1 Parity Loader            | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-25                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Resolve 7 Rule Capsules, Inject Pre-Audit Callbacks & Prove 1:1 .toml == .tablet Parity          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4F Parity Leaf)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) bytes across 7 paired .toml/.tablet capsules per directory hydration                        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=2 pairs | IDEAL=7 pairs | MAX=14 files                                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error, common, core, schema..track_policy | out: lib & cli         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG: breaks Surface 1 upward cycle via `RuleFilePreAuditor` callback fn.      | || [M.6] INVAR 2   ||
// || |                3. Every IO, parse, or parity fault emits `E-RULE-0601..0604` + DarRepairTicket cleanly.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Nehemiah 9:13                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Thou camest down also upon mount Sinai, and spakest with them from heaven, and gavest them right           : || [Z:-1] KJV_TXT  ||
// ||   :    judgments, and true laws, good statutes and commandments:"                                                 : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Hebrews 10:28                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "A man who disregards Moses' law dies without compassion on the word of two or three witnesses."            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C51.131[00+0+]] (Nehemiah 9:13) | [C124.40[-0000]] (Hebrews 10:28) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Two independent disk witnesses prove every loaded rule set exact without upward cycles         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:506e07c0a3abf39877414b50:9d9c06229b4e3455a44d867c38837788936e334a280ed135      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Locates the 7 rule capsule folders on disk, checks every `.toml` and `.tablet` file  : || [M.8] HUMAN     ||
// ||   :     before parsing, and confirms both formats agree word for word with zero guesswork.                        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Extracts `resolve_rule_file`, `has_all_rule_files`, `discover_default_rules`,  : || [M.8] INTERMED  ||
// ||   :     `diff_ruleset_parity`, `RuleFilePreAuditor`, and `load_ruleset_from_dir_with` cleanly out of `rules/mod`. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-4F (`0x20`) leaf breaking Surface 1 upward coupling via a pure   : || [M.8] ENGINE    ||
// ||   :     function pointer callback while attaching `E-RULE-0601..0604` Tryte5 codes and `DarRepairTicket`s.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Disk Parity & Pre-Audit Ontology  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4F Parity Leaf Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4F disk rule capsule resolution, pre-audit & parity ontology.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0601..0604` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std::fs/path`, `error`, `common`, `core` & 4A..4E leaves. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Parity Pins & Codes  : Rev 5, baton `0x20`, 7 capsule stems & `DIAG_RULE_PARITY_*`.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Callback & Proof PODs: `RuleFilePreAuditor`, `ParityStatus`, 20B Card & 16B ProofSheet.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4F Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents disk capsule discovery, `RuleFilePreAuditor` inversion, and `E-RULE-0601..0604` codes.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps filesystem hydration out of `rules/mod.rs` so the hub remains zero-heap and strictly acyclic. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4F Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4F` (`0x20`) disk rule capsule discovery, pre-audit callback & 1:1 parity leaf.
 *
 * ### For Everyday Builders & Non-Programmers
 * Finds the 7 paired `.toml` and `.tablet` rule capsules on disk, inspects each file before
 * parsing, and proves both representations agree exactly before `omnicheck` audits anything.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4F` (`0x20`) strictly above `error` (`0x0002`), `common` (`0x0004`), `core`
 * (`0x0008`), and sibling Rung `4A..4E` leaves (`0x01..0x10`). Breaks Surface 1 upward coupling
 * cleanly via [`RuleFilePreAuditor`], letting upper callers inject full format pre-auditors.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus       | -1:ROLLBACK]`: Missing or unreadable rule file.
 * - `[E-RULE-0602 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: TOML or `.tablet` parse error.
 * - `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.toml != .tablet` mismatch.
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Revision pin or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::fs/path`, `error`, `common`, `core`, and sibling Rung 4A..4E leaves.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero upward dependencies across `src/rules/` by inverting format pre-audits via fn ptr.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Bindings ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Standard FS/Path, Rung 1..3 Seals & Rung 4A..4E Parsers ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use std::sync::{Mutex, OnceLock};                                                                                    // | || [O.2] USE_SYNC  ||
use std::time::UNIX_EPOCH;                                                                                           // | || [O.2] USE_TIME  ||
use super::builtin::BUILTIN_SEALED;                                                                                  // | || [O.2] USE_BLT   ||
use super::schema::{RuleSet, RuleSource, SCHEMA_SEALED};                                                             // | || [O.2] USE_SCH   ||
use super::tablet_loader::{                                                                                          // | || [O.2] USE_TB0   ||
    TABLET_LOADER_SEALED, parse_audit_standard_tablet, parse_body_standard_tablet,                                   // | || [O.2] USE_TB1   ||
    parse_closing_standard_tablet, parse_language_policies_tablet, parse_metadata_standard_tablet,                   // | || [O.2] USE_TB2   ||
    parse_opening_standard_tablet, parse_structural_rulers_tablet,                                                   // | || [O.2] USE_TB3   ||
};                                                                                                                   // | || [O.2] USE_TBE   ||
use super::toml_loader::{                                                                                            // | || [O.2] USE_TM0   ||
    TOML_LOADER_SEALED, parse_audit_standard_toml, parse_body_standard_toml,                                         // | || [O.2] USE_TM1   ||
    parse_closing_standard_toml, parse_language_policies_toml, parse_metadata_standard_toml,                         // | || [O.2] USE_TM2   ||
    parse_opening_standard_toml, parse_structural_rulers_toml,                                                       // | || [O.2] USE_TM3   ||
};                                                                                                                   // | || [O.2] USE_TME   ||
use super::track_policy::TRACK_POLICY_SEALED;                                                                        // | || [O.2] USE_TP    ||
use crate::common::COMMON_SEALED;                                                                                    // | || [O.2] USE_CMN   ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    CORE_SEALED, CheckReport, Severity, audit_common_hygiene_with_rules,                                             // | || [O.2] USE_CR1   ||
};                                                                                                                   // | || [O.2] USE_CORE  ||
use crate::error::{                                                                                                  // | || [O.2] USE_ER0   ||
    DarRepairTicket, DarRepairTier, DiagCoord, ERROR_SEALED, OmniDiagCode, Tryte5Trunk,                              // | || [O.2] USE_ER1   ||
};                                                                                                                 // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Parity Revision, Baton Bit, Capsule Roster & Codes | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x20`, canonical 7 `RULE_CAPSULE_STEMS` & `DIAG_RULE_PARITY_*` (`0601..0604`).  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Single-source roster and Tryte5 codes prevent silent capsule omissions or untagged parity errors.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside all 8 downward sealed rung/leaf flags.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit, 7 Capsule Stems & Diagnostic Codes ([MIN/REQ]) ]------------------------------ | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x20, Capsule Stems & E-RULE-0601..0604 ] - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Rules disk parity leaf interface revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and runtime in commit gates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: revision mismatch halts Rung 4F.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const PARITY_REV: u32 = 5;                                                                                     // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit for Rung-4F `rules::parity` (`0x20`).
 *
 * # Value & Invariants
 * - Fixed at `0x20` (`u32`), bitwise-disjoint from sibling Rung-4 leaves (`0x01..0x10`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on preflight fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const PARITY_BATON_BIT: u32 = 0x20;                                                                            // ==| || [PIN] BATON=20  ||
/**
 * Canonical 7 paired rule capsule stems resolved under `validator/rules/`.
 *
 * # Value & Invariants
 * - Exact 7-entry roster covering structural rulers, language policies, and all 5 Block
 *   standards (`structural_rulers`..`closing_standard`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: missing capsule `.toml`/`.tablet`.
 */                                                                                                                  // | || [O.3] DOC_STM   ||
pub const RULE_CAPSULE_STEMS: [&str; 7] = [                                                                          // | || [O.3] STM_0     ||
    "structural_rulers",                                                                                             // | || [O.3] STM_1     ||
    "language_policies",                                                                                             // | || [O.3] STM_2     ||
    "metadata_standard",                                                                                             // | || [O.3] STM_3     ||
    "opening_standard",                                                                                              // | || [O.3] STM_4     ||
    "body_standard",                                                                                                 // | || [O.3] STM_5     ||
    "audit_standard",                                                                                                // | || [O.3] STM_6     ||
    "closing_standard",                                                                                              // | || [O.3] STM_7     ||
];                                                                                                                 // ==| || [PIN] STEMS=7   ||
/**
 * Re-exports the 4 canonical Rung-4F `rules::parity` diagnostic codes from `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_RULE_PARITY_IO_MISSING`: `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
 * - `DIAG_RULE_PARITY_PARSE_FAIL`: `[E-RULE-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`
 * - `DIAG_RULE_PARITY_MISMATCH`: `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`
 * - `DIAG_RULE_PARITY_SELF_AUDIT`: `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub use crate::error::{                                                                                              // | || [O.3] D1_DEF    ||
    DIAG_RULE_PARITY_IO_MISSING, DIAG_RULE_PARITY_MISMATCH, DIAG_RULE_PARITY_PARSE_FAIL,                             // | || [O.3] D2_DEF    ||
    DIAG_RULE_PARITY_SELF_AUDIT,                                                                                     // | || [O.3] D3_DEF    ||
};                                                                                                                 // ==| || [PIN] E_0604    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Pre-Audit Callback Type, ParityStatus, 20B Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]--------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `RuleFilePreAuditor`, `ParityStatus`, 20B `ParityFlightCard` & 16B `ParityProofSheet`.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Callback inversion breaks Surface 1 cleanly while PODs lock exact C-ABI sizes before Block 3 runs.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Pre-Audit Function Pointer, Status Enum & Proof PODs ([STD]) ]------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: RuleFilePreAuditor, ParityStatus, 20B Flight Card & 16B Proof Sheet ] - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Function pointer injected into [`load_ruleset_from_dir_with`] to pre-audit raw rule bytes.
 *
 * Parameters are `(path, raw_bytes, is_tablet, bootstrap_rules, report)`. Using a callback keeps
 * `src/rules/` completely independent of upper format auditors while allowing `lib.rs` and CLI
 * dispatchers to supply full `.toml` / `.tablet` pre-audits.
 */                                                                                                                  // | || [O.4] DOC_CB    ||
pub type RuleFilePreAuditor = fn(&Path, &[u8], bool, &RuleSet, &mut CheckReport);                                    // | || [O.4] TYPE_CB   ||
/**
 * Quad-state T4 outcome for Rung-4F `rules::parity` verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: both `.toml` and `.tablet` witnesses agree 1:1 with builtin Rev 5.
 * - `Await (0)`: custom matched `.toml == .tablet` override or builtin standby.
 * - `Rollback (-1)`: IO read failure, parse failure, or parity mismatch.
 * - `Halt (-2)`: revision pin or self-audit invariant tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Discriminants are pinned compile-time in Block 4 `A.1` static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0603 | Tryte5 244/248/251]` (`Rollback`), `[E-RULE-0604 | Tryte5 243]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ParityStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /**
     * Both `.toml` and `.tablet` witnesses agree 1:1 (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Custom matched `.toml == .tablet` override or builtin standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * IO read failure, parse failure, or parity mismatch (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Revision pin or self-audit invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Block 5 Flight Card POD for `rules::parity`.
 *
 * # Fields
 * - `interface_rev`, `baton_bit`: ABI rev (`5`) and earned Rung-4F baton (`0x20` or `0`).
 * - `capsule_count`, `matched_pairs`: registered capsule count (`7`) and matched pair count.
 * - `macro_cpi`, `micro_si`, `tryte5_trunk`, `reserved`: dual-rail T4, sentinel byte, zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero hidden padding (`4*4 + 4*1 = 20B`).
 *
 * # Invariants
 * - `baton_bit == PARITY_BATON_BIT` iff preflight passed; `reserved == 0` unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0604 | Tryte5 243..251]`: mapped via [`project_parity_diag_tag`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ParityFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Interface revision tag (`PARITY_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned child baton bit (`PARITY_BATON_BIT == 0x20` when ready, else `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Count of registered rule capsule stems (`7`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub capsule_count: u32,                                                                                          // | || [POD] CAPSULES  ||
    /**
     * Count of matched pairs observed during evaluation (`0..=7`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub matched_pairs: u32,                                                                                          // | || [POD] MATCHED   ||
    /**
     * Macro CPI- rail ground clarity (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail parity disposition (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Track 0 aligned Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in Block 4.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: baton word, 4-bit mask, DAR subcode.
 * - `sec1_verify..sec4_emerge`: individual Block 4 section verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: monotone summary and zero alignment pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding (`4 + 2 + 2 + 8*1 = 16B`).
 *
 * # Invariants
 * - `earned_baton == 0` whenever `validity <= 0` or `t4_verdict < 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0604 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ParityProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`601..=604`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live parity verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent readiness invariant (`+1`, `0`, `-1`, or `-2`).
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
// ||   : For Everyday Builders: Keeps disk rule file lookup and 1:1 matching rules in one clean module with clear      : || [O.5] HUMAN     ||
// ||   :   error messages when a rule file is missing, unreadable, or out of sync with its stone twin.                 : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Defines `RuleFilePreAuditor`, `RULE_CAPSULE_STEMS`, `ParityFlightCard` (20B),    : || [O.5] INTERMED  ||
// ||   :   and `ParityProofSheet` (16B) inside Block 2 before Block 3 implements disk hydration and diffing.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4F (`0x20`) downward-DAG leaf breaking Surface 1 upward coupling   : || [O.5] ENGINE    ||
// ||   :   strictly via function-pointer injection and structured `E-RULE-0601..0604` Tryte5 DAR tickets.              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Capsule Discovery, Callback & Parity      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Discovery | [B.2] Pre-Audit & Diff | [B.3] Loader | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Capsule Lookup   : `resolve_rule_file`, `has_all_rule_files` & auto-discovery.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Pre-Audit & Diff : Default hygiene callback, `diff_ruleset_parity` & status eval.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Parity Loader    : `load_ruleset_from_dir_with` & `load_ruleset_from_dir`.         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Y-Space boundary free of tests, CLI & upward format imports.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Capsule Path Resolution & Default Discovery | Z=0 DISCOVERY ]---------------------------------+ || [B.1] DISCOVERY ||
// || | DOC: WHAT - Resolves nested or flat rule files, verifies full 7-capsule presence & locates `validator/rules`.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Uniform capsule lookup lets CLI, `lib.rs`, and tests discover rules without hardcoded paths.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Prefers `<stem>/<stem>.<ext>`, falls back to flat `<stem>.<ext>`, and checks `RULE_CAPSULE_STEMS`.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nested/Flat Path Resolver & Auto-Discovery ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] RES_FNS ||
// || | - - [ Group B.1.1.a: Capsule Path Resolution, Completeness Check & Repo Auto-Discovery ] - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Resolves a rule contract path inside `rules_dir`, preferring `<stem>/<stem>.<ext>` capsules.
 *
 * # Arguments
 * - `rules_dir`: Root directory containing nested capsule subdirectories or flat rule files.
 * - `stem`: Canonical rule capsule stem (`"structural_rulers"`, etc.).
 * - `ext`: File extension without leading dot (`"toml"` or `"tablet"`).
 *
 * # Returns
 * Resolved [`PathBuf`], falling back to flat `<stem>.<ext>` when nested file/dir is absent.
 *
 * # Panics & Invariants
 * - Never panics; performs read-only filesystem metadata checks only.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; missing paths surface `[E-RULE-0601]` on subsequent read.
 */                                                                                                                  // | || [B.1] DOC_RRF   ||
#[must_use]                                                                                                          // | || [B.1] MU_RRF    ||
pub fn resolve_rule_file(rules_dir: &Path, stem: &str, ext: &str) -> PathBuf {                                       // | || [B.1] FN_RRF    ||
    let nested = rules_dir.join(stem).join(format!("{stem}.{ext}"));                                                 // | || [B.1] RRF_NST   ||
    if nested.is_file() {                                                                                            // | || [B.1] RRF_NC    ||
        return nested;                                                                                               // | || [B.1] RRF_NR    ||
    }                                                                                                                // | || [B.1] RRF_NE    ||
    let flat = rules_dir.join(format!("{stem}.{ext}"));                                                              // | || [B.1] RRF_FLT   ||
    if flat.is_file() || !rules_dir.join(stem).is_dir() {                                                            // | || [B.1] RRF_FC    ||
        return flat;                                                                                                 // | || [B.1] RRF_FR    ||
    }                                                                                                                // | || [B.1] RRF_FE    ||
    nested                                                                                                           // | || [B.1] RRF_RET   ||
}                                                                                                                    // | || [B.1] FN_RRFE   ||
/**
 * Returns `true` when all 7 canonical rule stems have both `.toml` and `.tablet` files on disk.
 *
 * # Arguments
 * - `rules_dir`: Candidate rules directory to inspect across `RULE_CAPSULE_STEMS`.
 *
 * # Returns
 * `true` iff all 14 paired `.toml` and `.tablet` rule files exist as regular files.
 *
 * # Panics & Invariants
 * - Never panics; strictly read-only metadata probe across all 7 stems.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; caller may surface `[E-RULE-0601]` when `false`.
 */                                                                                                                  // | || [B.1] DOC_HAR   ||
#[must_use]                                                                                                          // | || [B.1] MU_HAR    ||
pub fn has_all_rule_files(rules_dir: &Path) -> bool {                                                                // | || [B.1] FN_HAR    ||
    RULE_CAPSULE_STEMS.iter().all(|stem| {                                                                           // | || [B.1] HAR_ALL   ||
        resolve_rule_file(rules_dir, stem, "toml").is_file()                                                         // | || [B.1] HAR_TM    ||
            && resolve_rule_file(rules_dir, stem, "tablet").is_file()                                                // | || [B.1] HAR_TB    ||
    })                                                                                                               // | || [B.1] HAR_END   ||
}                                                                                                                    // | || [B.1] FN_HARE   ||
/**
 * Discovers `<TRACK 7>/validator/rules` automatically from `CARGO_MANIFEST_DIR` or workspace cwd.
 *
 * # Arguments
 * - None; resolves relative to compile-time `CARGO_MANIFEST_DIR` and current working directory.
 *
 * # Returns
 * `Some(PathBuf)` pointing at the located rules directory, or `None` when running offline.
 *
 * # Panics & Invariants
 * - Never panics; gracefully falls back to uncanonicalized path if `fs::canonicalize` fails.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; `None` lets callers fall back cleanly to `RuleSource::BuiltinRev5`.
 */                                                                                                                  // | || [B.1] DOC_DDR   ||
#[must_use]                                                                                                          // | || [B.1] MU_DDR    ||
pub fn discover_default_rules_dir() -> Option<PathBuf> {                                                             // | || [B.1] FN_DDR    ||
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");                                       // | || [B.1] DDR_MNF   ||
    if resolve_rule_file(&manifest_rel, "structural_rulers", "toml").is_file() {                                     // | || [B.1] DDR_MC    ||
        return Some(fs::canonicalize(&manifest_rel).unwrap_or(manifest_rel));                                        // | || [B.1] DDR_MR    ||
    }                                                                                                                // | || [B.1] DDR_ME    ||
    let cwd_rel = Path::new(                                                                                         // | || [B.1] DDR_C0    ||
        "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/rules",                                     // | || [B.1] DDR_C1    ||
    );                                                                                                               // | || [B.1] DDR_C2    ||
    if resolve_rule_file(cwd_rel, "structural_rulers", "toml").is_file() {                                           // | || [B.1] DDR_CC    ||
        return Some(cwd_rel.to_path_buf());                                                                          // | || [B.1] DDR_CR    ||
    }                                                                                                                // | || [B.1] DDR_CE    ||
    None                                                                                                             // | || [B.1] DDR_NO    ||
}                                                                                                                    // | || [B.1] FN_DDRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Default Hygiene Pre-Audit, Parity Diff & Status Classifier | Z=0 PREAUDIT ]-----------------+ || [B.2] PREAUDIT  ||
// || | DOC: WHAT - Provides downward hygiene pre-audit callback, `diff_ruleset_parity` & `eval_parity_status`.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/rules/` self-sufficient using Rung-3 `core` hygiene while letting callers inject richer. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `default_hygiene_rule_preaudit` satisfies `RuleFilePreAuditor`; `eval_parity_status` is `const fn`. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pre-Audit Callback, Structural Diff & T4 Status Selector ([MIN/REQ]) ]----------------------------- | || [B.2.1] PA_FNS  ||
// || | - - [ Group B.2.1.a: Default Hygiene Callback, Parity Diff & Quad-State Classifier ] - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Default [`RuleFilePreAuditor`] running Rung-3 universal hygiene against `bootstrap` rulers.
 *
 * # Arguments
 * - `path`: Rule file path recorded on any hygiene finding.
 * - `bytes`: Raw rule file bytes inspected for ASCII, UTF-8, and 5-Block hygiene.
 * - `_is_tablet`: Unused tablet indicator (reserved for richer caller-injected pre-auditors).
 * - `bootstrap`: Compiled Rev-5 [`RuleSet`] governing baseline hygiene rulers.
 * - `report`: Mutable [`CheckReport`] accumulating findings and `items_checked` count.
 *
 * # Returns
 * `()` after running downward `audit_common_hygiene_with_rules` and incrementing `items_checked`.
 *
 * # Panics & Invariants
 * - Never panics; strictly downward-DAG with zero upward imports into format auditors.
 *
 * # Diagnostic & DAR Codes
 * - Delegates universal hygiene findings (`[E-CORE-1001..1009]`) to Rung 3 `core`.
 */                                                                                                                  // | || [B.2] DOC_DHP   ||
pub fn default_hygiene_rule_preaudit(                                                                                // | || [B.2] FN_DHP1   ||
    path: &Path,                                                                                                     // | || [B.2] FN_DHP2   ||
    bytes: &[u8],                                                                                                    // | || [B.2] FN_DHP3   ||
    _is_tablet: bool,                                                                                                // | || [B.2] FN_DHP4   ||
    bootstrap: &RuleSet,                                                                                             // | || [B.2] FN_DHP5   ||
    report: &mut CheckReport,                                                                                        // | || [B.2] FN_DHP6   ||
) {                                                                                                                  // | || [B.2] FN_DHP7   ||
    let _ = audit_common_hygiene_with_rules(path, bytes, false, bootstrap, report);                                  // | || [B.2] DHP_HYG   ||
    report.items_checked += 1;                                                                                       // | || [B.2] DHP_CNT   ||
}                                                                                                                    // | || [B.2] FN_DHPE   ||
/**
 * Compares independent `.toml` and `.tablet` [`RuleSet`] parses for exact 1:1 structural parity.
 *
 * # Arguments
 * - `from_toml`: [`RuleSet`] hydrated from disk `.toml` rule contracts.
 * - `from_tablet`: [`RuleSet`] hydrated independently from paired `.tablet` twin stones.
 *
 * # Returns
 * `Ok(())` when `from_toml == from_tablet` across all 227 schema fields.
 *
 * # Errors
 * Returns `Err(&'static str)` describing the divergence whenever the two rule sets differ.
 *
 * # Panics & Invariants
 * - Never panics; pure structural equality comparison with zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: witness mismatch error.
 */                                                                                                                  // | || [B.2] DOC_DRP   ||
pub fn diff_ruleset_parity(from_toml: &RuleSet, from_tablet: &RuleSet) -> Result<(), &'static str> {                 // | || [B.2] FN_DRP    ||
    if from_toml == from_tablet {                                                                                    // | || [B.2] DRP_EQ    ||
        Ok(())                                                                                                     // ==| || [B.2] DRP_OK    ||
    } else {                                                                                                         // | || [B.2] DRP_EL    ||
        Err("Rule parity mismatch: parsed .toml rule set diverges from .tablet twin")                                // | || [B.2] DRP_ERR   ||
    }                                                                                                                // | || [B.2] DRP_EE    ||
}                                                                                                                    // | || [B.2] FN_DRPE   ||
/**
 * Classifies observed capsule parity metrics into quad-state [`ParityStatus`].
 *
 * # Arguments
 * - `matched_pairs`: Count of matched `.toml` / `.tablet` capsule pairs (`7` full, `2..=6` min).
 * - `io_or_parse_err`: `true` if any rule file failed disk I/O or syntax parsing.
 * - `parity_mismatch`: `true` if independent `.toml` and `.tablet` parses diverged.
 * - `rev_ok`: `true` when `PARITY_REV == 5` and static downward seals hold.
 *
 * # Returns
 * Quad-state [`ParityStatus`] (`Halt`, `Rollback`, `Await`, or `Proceed`).
 *
 * # Panics & Invariants
 * - Pure `const fn`; never panics; checks fail-closed `rev_ok` halt before rollback or await.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `!rev_ok` -> `ParityStatus::Halt`.
 * - `[E-RULE-0601..0603 | Tryte5 244..251]`: I/O, parse, parity, or `< 2` pairs -> `Rollback`.
 */                                                                                                                  // | || [B.2] DOC_EPS   ||
#[must_use]                                                                                                          // | || [B.2] MU_EPS    ||
pub const fn eval_parity_status(                                                                                     // | || [B.2] FN_EPS1   ||
    matched_pairs: u32,                                                                                              // | || [B.2] FN_EPS2   ||
    io_or_parse_err: bool,                                                                                           // | || [B.2] FN_EPS3   ||
    parity_mismatch: bool,                                                                                           // | || [B.2] FN_EPS4   ||
    rev_ok: bool,                                                                                                    // | || [B.2] FN_EPS5   ||
) -> ParityStatus {                                                                                                  // | || [B.2] FN_EPS6   ||
    if !rev_ok {                                                                                                     // | || [B.2] EPS_HV    ||
        return ParityStatus::Halt;                                                                                   // | || [B.2] EPS_HR    ||
    }                                                                                                                // | || [B.2] EPS_HE    ||
    if io_or_parse_err || parity_mismatch || matched_pairs < 2 {                                                     // | || [B.2] EPS_RV    ||
        return ParityStatus::Rollback;                                                                               // | || [B.2] EPS_RR    ||
    }                                                                                                                // | || [B.2] EPS_RE    ||
    if matched_pairs >= 7 {                                                                                          // | || [B.2] EPS_PV    ||
        ParityStatus::Proceed                                                                                      // ==| || [B.2] EPS_PR    ||
    } else {                                                                                                         // | || [B.2] EPS_AE    ||
        ParityStatus::Await                                                                                        // ==| || [B.2] EPS_AR    ||
    }                                                                                                                // | || [B.2] EPS_PE    ||
}                                                                                                                    // | || [B.2] FN_EPSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Callback-Injected Dual-Witness Parity Loader | Z=0 LOADER ]-----------------------------------+ || [B.3] LOADER    ||
// || | DOC: WHAT - Reads paired `.toml`/`.tablet` rule capsules, runs `pre_audit` & proves `from_toml == from_tablet`. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates Surface 1 upward coupling while attaching `E-RULE-0601..0603` DAR tickets to every fault.| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `load_ruleset_from_dir_with` accepts any `RuleFilePreAuditor`; `load_ruleset_from_dir` uses default.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Coded Dual-Witness Loader & Default Wrapper ([STD]) ]---------------------------------------------- | || [B.3.1] LDR_FNS ||
// || | - - [ Group B.3.1.a: DAR Ticket Helper, Callback Loader & Default Loader ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Constructs a Block-3 `Tier2Semantic` [`DarRepairTicket`] anchored at room `B.3.1`.
 *
 * # Arguments
 * - `code`: Structured [`OmniDiagCode`] (`E-RULE-0601..0603`) identifying the parity fault.
 * - `action_hint`: Static DAR remediation tag (`"RULES_IO_READ"`, `"RULES_PAIR_SYNC"`, etc.).
 *
 * # Returns
 * Populated [`DarRepairTicket`] ready for `CheckReport::push_dar_issue`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation inside ticket construction.
 *
 * # Diagnostic & DAR Codes
 * - Wraps `[E-RULE-0601..0603 | Tryte5 244..251]` passed in via `code`.
 */                                                                                                                  // | || [B.3] DOC_TKT   ||
fn make_parity_ticket(code: OmniDiagCode, action_hint: &'static str) -> DarRepairTicket {                            // | || [B.3] FN_TKT    ||
    let coord = DiagCoord::in_block_room(3, "B.3.1", None, Some(0));                                                 // | || [B.3] TKT_CRD   ||
    DarRepairTicket::new(code, coord, DarRepairTier::Tier2Semantic, action_hint, None)                               // | || [B.3] TKT_NEW   ||
}                                                                                                                    // | || [B.3] FN_TKTE   ||
/**
 * Reads a rule capsule file from disk and runs `pre_audit`, emitting `E-RULE-0601` on I/O error.
 *
 * # Arguments
 * - `path`: Rule file path to read from disk.
 * - `is_tablet`: `true` when reading a `.tablet` stone, `false` for `.toml`.
 * - `bootstrap`: Compiled Rev-5 [`RuleSet`] forwarded into `pre_audit`.
 * - `pre_audit`: Caller-supplied [`RuleFilePreAuditor`] callback executed on raw bytes.
 * - `report`: Mutable [`CheckReport`] recording pre-audit or I/O findings.
 *
 * # Returns
 * `Some(Vec<u8>)` with the file bytes on success, or `None` after pushing an `E-RULE-0601` issue.
 *
 * # Panics & Invariants
 * - Never panics; handles missing or unreadable files cleanly without aborting parity discovery.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: pushed when `fs::read` fails.
 */                                                                                                                  // | || [B.3] DOC_RCR   ||
fn read_checked_rule_file(                                                                                           // | || [B.3] FN_RCR1   ||
    path: &Path,                                                                                                     // | || [B.3] FN_RCR2   ||
    is_tablet: bool,                                                                                                 // | || [B.3] FN_RCR3   ||
    bootstrap: &RuleSet,                                                                                             // | || [B.3] FN_RCR4   ||
    pre_audit: RuleFilePreAuditor,                                                                                   // | || [B.3] FN_RCR5   ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FN_RCR6   ||
) -> Option<Vec<u8>> {                                                                                               // | || [B.3] FN_RCR7   ||
    match fs::read(path) {                                                                                           // | || [B.3] RCR_RD    ||
        Ok(bytes) => {                                                                                               // | || [B.3] RCR_OK    ||
            pre_audit(path, &bytes, is_tablet, bootstrap, report);                                                   // | || [B.3] RCR_PA    ||
            Some(bytes)                                                                                              // | || [B.3] RCR_SM    ||
        }                                                                                                            // | || [B.3] RCR_OKE   ||
        Err(err) => {                                                                                                // | || [B.3] RCR_ER    ||
            let tkt = make_parity_ticket(DIAG_RULE_PARITY_IO_MISSING, "RULES_IO_READ");                              // | || [B.3] RCR_TK    ||
            let msg = format!("Failed to read rule contract: {err}");                                                // | || [B.3] RCR_MS    ||
            report.push_dar_issue(path, None, Severity::Error, tkt, msg);                                            // | || [B.3] RCR_PS    ||
            None                                                                                                     // | || [B.3] RCR_NO    ||
        }                                                                                                            // | || [B.3] RCR_ERE   ||
    }                                                                                                                // | || [B.3] RCR_ME    ||
}                                                                                                                    // | || [B.3] FN_RCRE   ||
/**
 * Invokes `parser` on optional rule capsule bytes when present, returning `Ok(())` when `None`.
 *
 * # Type Parameters
 * - `F`: Parser closure or function pointer `FnOnce(&[u8], &mut RuleSet) -> Result<(), String>`.
 *
 * # Arguments
 * - `bytes`: Optional raw bytes of an optional 5-Block rule capsule.
 * - `out`: Mutable [`RuleSet`] updated in place when `bytes` is `Some`.
 * - `parser`: Capsule parser invoked on `raw` when present.
 *
 * # Returns
 * `Ok(())` if `bytes` is `None` or `parser` succeeds.
 *
 * # Errors
 * Propagates `Err(String)` verbatim when `parser` fails.
 *
 * # Panics & Invariants
 * - Never panics; invokes `parser` at most once.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: propagated to caller on `Err`.
 */                                                                                                                  // | || [B.3] DOC_POP   ||
fn parse_optional_pair<F>(                                                                                           // | || [B.3] FN_POP1   ||
    bytes: Option<&[u8]>,                                                                                            // | || [B.3] FN_POP2   ||
    out: &mut RuleSet,                                                                                               // | || [B.3] FN_POP3   ||
    parser: F,                                                                                                       // | || [B.3] FN_POP4   ||
) -> Result<(), String>                                                                                              // | || [B.3] FN_POP5   ||
where                                                                                                                // | || [B.3] FN_POP6   ||
    F: FnOnce(&[u8], &mut RuleSet) -> Result<(), String>,                                                            // | || [B.3] FN_POP7   ||
{                                                                                                                    // | || [B.3] FN_POP8   ||
    if let Some(raw) = bytes { parser(raw, out) } else { Ok(()) }                                                    // | || [B.3] POP_BD    ||
}                                                                                                                    // | || [B.3] FN_POPE   ||
/**
 * Snapshot of clean `CheckReport` counters, notes, and traces captured from one cached rule load.
 */                                                                                                                  // | || [B.3] DOC_CRD   ||
#[derive(Clone)]                                                                                                     // | || [B.3] CRD_DRV   ||
struct CachedRuleDelta {                                                                                             // | || [B.3] CRD_DEF   ||
    items_checked: usize,                                                                                            // | || [B.3] CRD_IC    ||
    meta: [usize; 4],                                                                                                // | || [B.3] CRD_MT    ||
    opening: [usize; 4],                                                                                             // | || [B.3] CRD_OP    ||
    body: [usize; 4],                                                                                                // | || [B.3] CRD_BD    ||
    audit: [usize; 4],                                                                                               // | || [B.3] CRD_AU    ||
    closing: [usize; 4],                                                                                             // | || [B.3] CRD_CL    ||
    notes: Vec<String>,                                                                                              // | || [B.3] CRD_NT    ||
    traces: Vec<String>,                                                                                             // | || [B.3] CRD_TR    ||
}                                                                                                                    // | || [B.3] CRD_END   ||
/**
 * Captures all counters, notes, and traces from a freshly probed clean `CheckReport`.
 */                                                                                                                  // | || [B.3] DOC_CAP   ||
fn capture_rule_delta(r: &CheckReport) -> CachedRuleDelta {                                                          // | || [B.3] FN_CAP    ||
    CachedRuleDelta {                                                                                                // | || [B.3] CAP_0     ||
        items_checked: r.items_checked,                                                                              // | || [B.3] CAP_IC    ||
        meta: [r.metadata_standard, r.metadata_minimal, r.metadata_outdated, r.metadata_misaligned],                 // | || [B.3] CAP_MT    ||
        opening: [r.opening_standard, r.opening_minimal, r.opening_outdated, r.opening_misaligned],                  // | || [B.3] CAP_OP    ||
        body: [r.body_standard, r.body_minimal, r.body_outdated, r.body_misaligned],                                 // | || [B.3] CAP_BD    ||
        audit: [r.audit_standard, r.audit_minimal, r.audit_outdated, r.audit_misaligned],                            // | || [B.3] CAP_AU    ||
        closing: [r.closing_standard, r.closing_minimal, r.closing_outdated, r.closing_misaligned],                  // | || [B.3] CAP_CL    ||
        notes: r.notes.clone(),                                                                                      // | || [B.3] CAP_NT    ||
        traces: r.traces.clone(),                                                                                    // | || [B.3] CAP_TR    ||
    }                                                                                                                // | || [B.3] CAP_E     ||
}                                                                                                                    // | || [B.3] FN_CAPE   ||
/**
 * Replays a cached clean `CachedRuleDelta` onto the caller's `CheckReport` in `O(1)`.
 */                                                                                                                  // | || [B.3] DOC_APP   ||
fn apply_rule_delta(d: &CachedRuleDelta, out: &mut CheckReport) {                                                    // | || [B.3] FN_APP    ||
    out.items_checked += d.items_checked;                                                                            // | || [B.3] APP_IC    ||
    out.metadata_standard += d.meta[0];                                                                              // | || [B.3] APP_M0    ||
    out.metadata_minimal += d.meta[1];                                                                               // | || [B.3] APP_M1    ||
    out.metadata_outdated += d.meta[2];                                                                              // | || [B.3] APP_M2    ||
    out.metadata_misaligned += d.meta[3];                                                                            // | || [B.3] APP_M3    ||
    out.opening_standard += d.opening[0];                                                                            // | || [B.3] APP_O0    ||
    out.opening_minimal += d.opening[1];                                                                             // | || [B.3] APP_O1    ||
    out.opening_outdated += d.opening[2];                                                                            // | || [B.3] APP_O2    ||
    out.opening_misaligned += d.opening[3];                                                                          // | || [B.3] APP_O3    ||
    out.body_standard += d.body[0];                                                                                  // | || [B.3] APP_B0    ||
    out.body_minimal += d.body[1];                                                                                   // | || [B.3] APP_B1    ||
    out.body_outdated += d.body[2];                                                                                  // | || [B.3] APP_B2    ||
    out.body_misaligned += d.body[3];                                                                                // | || [B.3] APP_B3    ||
    out.audit_standard += d.audit[0];                                                                                // | || [B.3] APP_A0    ||
    out.audit_minimal += d.audit[1];                                                                                 // | || [B.3] APP_A1    ||
    out.audit_outdated += d.audit[2];                                                                                // | || [B.3] APP_A2    ||
    out.audit_misaligned += d.audit[3];                                                                              // | || [B.3] APP_A3    ||
    out.closing_standard += d.closing[0];                                                                            // | || [B.3] APP_C0    ||
    out.closing_minimal += d.closing[1];                                                                             // | || [B.3] APP_C1    ||
    out.closing_outdated += d.closing[2];                                                                            // | || [B.3] APP_C2    ||
    out.closing_misaligned += d.closing[3];                                                                          // | || [B.3] APP_C3    ||
    out.notes.extend(d.notes.iter().cloned());                                                                       // | || [B.3] APP_NT    ||
    out.traces.extend(d.traces.iter().cloned());                                                                     // | || [B.3] APP_TR    ||
}                                                                                                                    // | || [B.3] FN_APPE   ||
/**
 * Reads `(byte_len, mtime_nanos)` for a single rule file, returning `None` when absent.
 */                                                                                                                  // | || [B.3] DOC_RFS   ||
fn rule_file_stamp(p: &Path) -> Option<(u64, u128)> {                                                                // | || [B.3] FN_RFS    ||
    let meta = fs::metadata(p).ok()?;                                                                                // | || [B.3] RFS_MT    ||
    let ns = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();                                      // | || [B.3] RFS_NS    ||
    Some((meta.len(), ns))                                                                                           // | || [B.3] RFS_RET   ||
}                                                                                                                    // | || [B.3] FN_RFSE   ||
/**
 * Audits and loads paired `.toml`/`.tablet` rule contracts using an injected `pre_audit` callback.
 *
 * Clean (`0`-issue) `DiskParity` loads are memoized in-process keyed by canonical directory,
 * callback pointer identity, and `(len, mtime_nanos)` stamps across all 14 rule files, replaying
 * exact `CheckReport` counters, notes, and traces on hit while invalidating immediately on edit.
 *
 * # Arguments
 * - `rules_dir`: Directory holding the `2` mandatory + `5` optional rule capsule pairs.
 * - `pre_audit`: Caller-supplied [`RuleFilePreAuditor`] invoked on every read rule file.
 * - `report`: Mutable [`CheckReport`] recording pre-audit issues, DAR tickets, and trace lines.
 *
 * # Returns
 * Tuple `(RuleSet, RuleSource)` yielding `DiskParity` on success or `BuiltinRev5` on fallback.
 *
 * # Panics & Invariants
 * - Never panics; falls back safely to `RuleSet::builtin_rev5()` if any read or parse fails.
 * - Proves `from_toml == from_tablet` before reporting clean disk parity.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: missing or unreadable capsule file.
 * - `[E-RULE-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: TOML or `.tablet` parse error.
 * - `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `.toml`/`.tablet` mismatch.
 */                                                                                                                  // | || [B.3] DOC_LRW   ||
pub fn load_ruleset_from_dir_with(                                                                                   // | || [B.3] FN_LRW1   ||
    rules_dir: &Path,                                                                                                // | || [B.3] FN_LRW2   ||
    pre_audit: RuleFilePreAuditor,                                                                                   // | || [B.3] FN_LRW3   ||
    report: &mut CheckReport,                                                                                        // | || [B.3] FN_LRW4   ||
) -> (RuleSet, RuleSource) {                                                                                         // | || [B.3] FN_LRW5   ||
    type RuleCacheKey = (PathBuf, usize, [Option<(u64, u128)>; 14]);                                                 // | || [B.3] LRW_CKT   ||
    type RuleCacheVal = (RuleSet, CachedRuleDelta);                                                                  // | || [B.3] LRW_CVT   ||
    static RULESET_DISK_CACHE: OnceLock<Mutex<BTreeMap<RuleCacheKey, RuleCacheVal>>> =                               // | || [B.3] LRW_CS0   ||
        OnceLock::new();                                                                                             // | || [B.3] LRW_CS1   ||
    let bootstrap = RuleSet::builtin_rev5();                                                                         // | || [B.3] LRW_BS    ||
    let rulers_tm_p = resolve_rule_file(rules_dir, "structural_rulers", "toml");                                     // | || [B.3] LRW_P0    ||
    let rulers_tb_p = resolve_rule_file(rules_dir, "structural_rulers", "tablet");                                   // | || [B.3] LRW_P1    ||
    let pol_tm_p = resolve_rule_file(rules_dir, "language_policies", "toml");                                        // | || [B.3] LRW_P2    ||
    let pol_tb_p = resolve_rule_file(rules_dir, "language_policies", "tablet");                                      // | || [B.3] LRW_P3    ||
    let meta_tm_p = resolve_rule_file(rules_dir, "metadata_standard", "toml");                                       // | || [B.3] LRW_P4    ||
    let meta_tb_p = resolve_rule_file(rules_dir, "metadata_standard", "tablet");                                     // | || [B.3] LRW_P5    ||
    let has_meta = meta_tm_p.is_file() || meta_tb_p.is_file();                                                       // | || [B.3] LRW_HM    ||
    let open_tm_p = resolve_rule_file(rules_dir, "opening_standard", "toml");                                        // | || [B.3] LRW_P6    ||
    let open_tb_p = resolve_rule_file(rules_dir, "opening_standard", "tablet");                                      // | || [B.3] LRW_P7    ||
    let has_open = open_tm_p.is_file() || open_tb_p.is_file();                                                       // | || [B.3] LRW_HO    ||
    let body_tm_p = resolve_rule_file(rules_dir, "body_standard", "toml");                                           // | || [B.3] LRW_P8    ||
    let body_tb_p = resolve_rule_file(rules_dir, "body_standard", "tablet");                                         // | || [B.3] LRW_P9    ||
    let has_body = body_tm_p.is_file() || body_tb_p.is_file();                                                       // | || [B.3] LRW_HB    ||
    let audit_tm_p = resolve_rule_file(rules_dir, "audit_standard", "toml");                                         // | || [B.3] LRW_P10   ||
    let audit_tb_p = resolve_rule_file(rules_dir, "audit_standard", "tablet");                                       // | || [B.3] LRW_P11   ||
    let has_audit = audit_tm_p.is_file() || audit_tb_p.is_file();                                                    // | || [B.3] LRW_HA    ||
    let close_tm_p = resolve_rule_file(rules_dir, "closing_standard", "toml");                                       // | || [B.3] LRW_P12   ||
    let close_tb_p = resolve_rule_file(rules_dir, "closing_standard", "tablet");                                     // | || [B.3] LRW_P13   ||
    let has_close = close_tm_p.is_file() || close_tb_p.is_file();                                                    // | || [B.3] LRW_HC    ||
    let stamps: [Option<(u64, u128)>; 14] = [                                                                        // | || [B.3] LRW_ST0   ||
        rule_file_stamp(&rulers_tm_p), rule_file_stamp(&rulers_tb_p),                                                // | || [B.3] LRW_ST1   ||
        rule_file_stamp(&pol_tm_p), rule_file_stamp(&pol_tb_p),                                                      // | || [B.3] LRW_ST2   ||
        rule_file_stamp(&meta_tm_p), rule_file_stamp(&meta_tb_p),                                                    // | || [B.3] LRW_ST3   ||
        rule_file_stamp(&open_tm_p), rule_file_stamp(&open_tb_p),                                                    // | || [B.3] LRW_ST4   ||
        rule_file_stamp(&body_tm_p), rule_file_stamp(&body_tb_p),                                                    // | || [B.3] LRW_ST5   ||
        rule_file_stamp(&audit_tm_p), rule_file_stamp(&audit_tb_p),                                                  // | || [B.3] LRW_ST6   ||
        rule_file_stamp(&close_tm_p), rule_file_stamp(&close_tb_p),                                                  // | || [B.3] LRW_ST7   ||
    ];                                                                                                               // | || [B.3] LRW_STE   ||
    let cache_key = if stamps[0].is_some() && stamps[1].is_some()                                                    // | || [B.3] LRW_CK0   ||
        && stamps[2].is_some() && stamps[3].is_some()                                                                // | || [B.3] LRW_CK1   ||
    {                                                                                                                // | || [B.3] LRW_CKB   ||
        let canon = fs::canonicalize(rules_dir).unwrap_or_else(|_| rules_dir.to_path_buf());                         // | || [B.3] LRW_CK2   ||
        Some((canon, pre_audit as usize, stamps))                                                                    // | || [B.3] LRW_CK3   ||
    } else {                                                                                                         // | || [B.3] LRW_CKN0  ||
        None                                                                                                         // | || [B.3] LRW_CKN1  ||
    };                                                                                                               // | || [B.3] LRW_CKE   ||
    if let Some(ref key) = cache_key {                                                                               // | || [B.3] LRW_CH0   ||
        let lock = RULESET_DISK_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));                                   // | || [B.3] LRW_CH1   ||
        if let Ok(guard) = lock.lock() && let Some((rs, delta)) = guard.get(key) {                                   // | || [B.3] LRW_CH2   ||
            apply_rule_delta(delta, report);                                                                         // | || [B.3] LRW_CH3   ||
            return (rs.clone(), RuleSource::DiskParity(rules_dir.to_path_buf()));                                    // | || [B.3] LRW_CH4   ||
        }                                                                                                            // | || [B.3] LRW_CH5   ||
    }                                                                                                                // | || [B.3] LRW_CHE   ||
    let mut probe = CheckReport::default();                                                                          // | || [B.3] LRW_PRB   ||
    let rt = read_checked_rule_file(&rulers_tm_p, false, &bootstrap, pre_audit, &mut probe);                         // | || [B.3] LRW_R0    ||
    let rtab = read_checked_rule_file(&rulers_tb_p, true, &bootstrap, pre_audit, &mut probe);                        // | || [B.3] LRW_R1    ||
    let pt = read_checked_rule_file(&pol_tm_p, false, &bootstrap, pre_audit, &mut probe);                            // | || [B.3] LRW_R2    ||
    let ptab = read_checked_rule_file(&pol_tb_p, true, &bootstrap, pre_audit, &mut probe);                           // | || [B.3] LRW_R3    ||
    let mt = has_meta                                                                                                // | || [B.3] LRW_R4A   ||
        .then(|| read_checked_rule_file(&meta_tm_p, false, &bootstrap, pre_audit, &mut probe))                       // | || [B.3] LRW_R4B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R4    ||
    let mtab = has_meta                                                                                              // | || [B.3] LRW_R5A   ||
        .then(|| read_checked_rule_file(&meta_tb_p, true, &bootstrap, pre_audit, &mut probe))                        // | || [B.3] LRW_R5B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R5    ||
    let ot = has_open                                                                                                // | || [B.3] LRW_R6A   ||
        .then(|| read_checked_rule_file(&open_tm_p, false, &bootstrap, pre_audit, &mut probe))                       // | || [B.3] LRW_R6B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R6    ||
    let otab = has_open                                                                                              // | || [B.3] LRW_R7A   ||
        .then(|| read_checked_rule_file(&open_tb_p, true, &bootstrap, pre_audit, &mut probe))                        // | || [B.3] LRW_R7B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R7    ||
    let bt = has_body                                                                                                // | || [B.3] LRW_R8A   ||
        .then(|| read_checked_rule_file(&body_tm_p, false, &bootstrap, pre_audit, &mut probe))                       // | || [B.3] LRW_R8B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R8    ||
    let btab = has_body                                                                                              // | || [B.3] LRW_R9A   ||
        .then(|| read_checked_rule_file(&body_tb_p, true, &bootstrap, pre_audit, &mut probe))                        // | || [B.3] LRW_R9B   ||
        .flatten();                                                                                                  // | || [B.3] LRW_R9    ||
    let qt = has_audit                                                                                               // | || [B.3] LRW_R10A  ||
        .then(|| read_checked_rule_file(&audit_tm_p, false, &bootstrap, pre_audit, &mut probe))                      // | || [B.3] LRW_R10B  ||
        .flatten();                                                                                                  // | || [B.3] LRW_R10   ||
    let qtab = has_audit                                                                                             // | || [B.3] LRW_R11A  ||
        .then(|| read_checked_rule_file(&audit_tb_p, true, &bootstrap, pre_audit, &mut probe))                       // | || [B.3] LRW_R11B  ||
        .flatten();                                                                                                  // | || [B.3] LRW_R11   ||
    let clt = has_close                                                                                              // | || [B.3] LRW_R12A  ||
        .then(|| read_checked_rule_file(&close_tm_p, false, &bootstrap, pre_audit, &mut probe))                      // | || [B.3] LRW_R12B  ||
        .flatten();                                                                                                  // | || [B.3] LRW_R12   ||
    let cltab = has_close                                                                                            // | || [B.3] LRW_R13A  ||
        .then(|| read_checked_rule_file(&close_tb_p, true, &bootstrap, pre_audit, &mut probe))                       // | || [B.3] LRW_R13B  ||
        .flatten();                                                                                                  // | || [B.3] LRW_R13   ||
    let flush_probe = |prb: CheckReport, dst: &mut CheckReport| {                                                    // | || [B.3] LRW_FL0   ||
        let d = capture_rule_delta(&prb);                                                                            // | || [B.3] LRW_FL1   ||
        apply_rule_delta(&d, dst);                                                                                   // | || [B.3] LRW_FL2   ||
        dst.issues.extend(prb.issues);                                                                               // | || [B.3] LRW_FL3   ||
    };                                                                                                               // | || [B.3] LRW_FLE   ||
    let (Some(rt), Some(rtab), Some(pt), Some(ptab)) = (rt, rtab, pt, ptab) else {                                   // | || [B.3] LRW_REQ   ||
        flush_probe(probe, report);                                                                                  // | || [B.3] LRW_FB1A  ||
        return (bootstrap, RuleSource::BuiltinRev5);                                                                 // | || [B.3] LRW_FB1   ||
    };                                                                                                               // | || [B.3] LRW_RQE   ||
    if (has_meta && (mt.is_none() || mtab.is_none()))                                                                // | || [B.3] LRW_O1    ||
        || (has_open && (ot.is_none() || otab.is_none()))                                                            // | || [B.3] LRW_O2    ||
        || (has_body && (bt.is_none() || btab.is_none()))                                                            // | || [B.3] LRW_O3    ||
        || (has_audit && (qt.is_none() || qtab.is_none()))                                                           // | || [B.3] LRW_O4    ||
        || (has_close && (clt.is_none() || cltab.is_none()))                                                         // | || [B.3] LRW_O5    ||
    {                                                                                                                // | || [B.3] LRW_OC    ||
        flush_probe(probe, report);                                                                                  // | || [B.3] LRW_FB2A  ||
        return (bootstrap, RuleSource::BuiltinRev5);                                                                 // | || [B.3] LRW_FB2   ||
    }                                                                                                                // | || [B.3] LRW_OE    ||
    let mut from_toml = RuleSet::builtin_rev5();                                                                     // | || [B.3] LRW_FT    ||
    let mut from_tablet = RuleSet::builtin_rev5();                                                                   // | || [B.3] LRW_FB    ||
    let toml_res = parse_structural_rulers_toml(&rt, &mut from_toml)                                                 // | || [B.3] LRW_T0    ||
        .and_then(|()| parse_language_policies_toml(&pt, &mut from_toml))                                            // | || [B.3] LRW_T1    ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_T2A   ||
            parse_optional_pair(mt.as_deref(), &mut from_toml, parse_metadata_standard_toml)                         // | || [B.3] LRW_T2    ||
        })                                                                                                           // | || [B.3] LRW_T2E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_T3A   ||
            parse_optional_pair(ot.as_deref(), &mut from_toml, parse_opening_standard_toml)                          // | || [B.3] LRW_T3    ||
        })                                                                                                           // | || [B.3] LRW_T3E   ||
        .and_then(|()| parse_optional_pair(bt.as_deref(), &mut from_toml, parse_body_standard_toml))                 // | || [B.3] LRW_T4    ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_T5A   ||
            parse_optional_pair(qt.as_deref(), &mut from_toml, parse_audit_standard_toml)                            // | || [B.3] LRW_T5    ||
        })                                                                                                           // | || [B.3] LRW_T5E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_T6A   ||
            parse_optional_pair(clt.as_deref(), &mut from_toml, parse_closing_standard_toml)                         // | || [B.3] LRW_T6    ||
        });                                                                                                          // | || [B.3] LRW_T6E   ||
    if let Err(err) = toml_res {                                                                                     // | || [B.3] LRW_TE    ||
        let tkt = make_parity_ticket(DIAG_RULE_PARITY_PARSE_FAIL, "RULES_TOML_PARSE");                               // | || [B.3] LRW_TTK   ||
        let msg = format!("TOML rule parse error: {err}");                                                           // | || [B.3] LRW_TMS   ||
        probe.push_dar_issue(&rulers_tm_p, None, Severity::Error, tkt, msg);                                         // | || [B.3] LRW_TPS   ||
        flush_probe(probe, report);                                                                                  // | || [B.3] LRW_TFBA  ||
        return (bootstrap, RuleSource::BuiltinRev5);                                                                 // | || [B.3] LRW_TFB   ||
    }                                                                                                                // | || [B.3] LRW_TEE   ||
    let tab_res = parse_structural_rulers_tablet(&rtab, &mut from_tablet)                                            // | || [B.3] LRW_B0    ||
        .and_then(|()| parse_language_policies_tablet(&ptab, &mut from_tablet))                                      // | || [B.3] LRW_B1    ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_B2A   ||
            parse_optional_pair(mtab.as_deref(), &mut from_tablet, parse_metadata_standard_tablet)                   // | || [B.3] LRW_B2    ||
        })                                                                                                           // | || [B.3] LRW_B2E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_B3A   ||
            parse_optional_pair(otab.as_deref(), &mut from_tablet, parse_opening_standard_tablet)                    // | || [B.3] LRW_B3    ||
        })                                                                                                           // | || [B.3] LRW_B3E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_B4A   ||
            parse_optional_pair(btab.as_deref(), &mut from_tablet, parse_body_standard_tablet)                       // | || [B.3] LRW_B4    ||
        })                                                                                                           // | || [B.3] LRW_B4E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_B5A   ||
            parse_optional_pair(qtab.as_deref(), &mut from_tablet, parse_audit_standard_tablet)                      // | || [B.3] LRW_B5    ||
        })                                                                                                           // | || [B.3] LRW_B5E   ||
        .and_then(|()| {                                                                                             // | || [B.3] LRW_B6A   ||
            parse_optional_pair(cltab.as_deref(), &mut from_tablet, parse_closing_standard_tablet)                   // | || [B.3] LRW_B6    ||
        });                                                                                                          // | || [B.3] LRW_B6E   ||
    if let Err(err) = tab_res {                                                                                      // | || [B.3] LRW_BE    ||
        let tkt = make_parity_ticket(DIAG_RULE_PARITY_PARSE_FAIL, "RULES_TABLET_PARSE");                             // | || [B.3] LRW_BTK   ||
        let msg = format!(".tablet rule parse error: {err}");                                                        // | || [B.3] LRW_BMS   ||
        probe.push_dar_issue(&rulers_tb_p, None, Severity::Error, tkt, msg);                                         // | || [B.3] LRW_BPS   ||
        flush_probe(probe, report);                                                                                  // | || [B.3] LRW_BFBA  ||
        return (bootstrap, RuleSource::BuiltinRev5);                                                                 // | || [B.3] LRW_BFB   ||
    }                                                                                                                // | || [B.3] LRW_BEE   ||
    if let Err(msg) = diff_ruleset_parity(&from_toml, &from_tablet) {                                                // | || [B.3] LRW_DF    ||
        let tkt = make_parity_ticket(DIAG_RULE_PARITY_MISMATCH, "RULES_PAIR_SYNC");                                  // | || [B.3] LRW_DTK   ||
        probe.push_dar_issue(rules_dir, None, Severity::Error, tkt, msg);                                            // | || [B.3] LRW_DPS   ||
    }                                                                                                                // | || [B.3] LRW_DFE   ||
    if from_toml != bootstrap {                                                                                      // | || [B.3] LRW_TR    ||
        probe.push_trace(                                                                                            // | || [B.3] LRW_T1A   ||
            "rules",                                                                                                 // | || [B.3] LRW_T1B   ||
            rules_dir,                                                                                               // | || [B.3] LRW_T1C   ||
            "loaded custom .toml == .tablet parity ruleset (diverges from builtin-rev5)",                            // | || [B.3] LRW_T1D   ||
        );                                                                                                           // | || [B.3] LRW_T1E   ||
    } else {                                                                                                         // | || [B.3] LRW_TEL   ||
        probe.push_trace(                                                                                            // | || [B.3] LRW_T2A   ||
            "rules",                                                                                                 // | || [B.3] LRW_T2B   ||
            rules_dir,                                                                                               // | || [B.3] LRW_T2C   ||
            "loaded .toml == .tablet == builtin-rev5 parity=exact",                                                  // | || [B.3] LRW_T2D   ||
        );                                                                                                           // | || [B.3] LRW_T2E   ||
    }                                                                                                                // | || [B.3] LRW_TRE   ||
    let clean_delta = probe.issues.is_empty().then(|| capture_rule_delta(&probe));                                   // | || [B.3] LRW_CLD   ||
    flush_probe(probe, report);                                                                                      // | || [B.3] LRW_FLF   ||
    if let (Some(key), Some(delta)) = (cache_key, clean_delta) {                                                     // | || [B.3] LRW_SV0   ||
        let lock = RULESET_DISK_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));                                   // | || [B.3] LRW_SV1   ||
        if let Ok(mut guard) = lock.lock() {                                                                         // | || [B.3] LRW_SV2   ||
            if guard.len() >= 32 { guard.clear(); }                                                                  // | || [B.3] LRW_SV3   ||
            guard.insert(key, (from_toml.clone(), delta));                                                           // | || [B.3] LRW_SV4   ||
        }                                                                                                            // | || [B.3] LRW_SV5   ||
    }                                                                                                                // | || [B.3] LRW_SVE   ||
    (from_toml, RuleSource::DiskParity(rules_dir.to_path_buf()))                                                     // | || [B.3] LRW_RET   ||
}                                                                                                                    // | || [B.3] FN_LRWE   ||
/**
 * Loads and audits paired rule contracts using downward [`default_hygiene_rule_preaudit`].
 *
 * # Arguments
 * - `rules_dir`: Directory holding the paired `.toml` and `.tablet` rule contracts.
 * - `report`: Mutable [`CheckReport`] recording hygiene findings, DAR tickets, and traces.
 *
 * # Returns
 * Tuple `(RuleSet, RuleSource)` yielding `DiskParity` on success or `BuiltinRev5` on fallback.
 *
 * # Panics & Invariants
 * - Never panics; delegates directly to [`load_ruleset_from_dir_with`] with zero upward coupling.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0603 | Tryte5 244..251]`: emitted via `load_ruleset_from_dir_with`.
 */                                                                                                                  // | || [B.3] DOC_LRD   ||
pub fn load_ruleset_from_dir(rules_dir: &Path, report: &mut CheckReport) -> (RuleSet, RuleSource) {                  // | || [B.3] FN_LRD    ||
    load_ruleset_from_dir_with(rules_dir, default_hygiene_rule_preaudit, report)                                     // | || [B.3] LRD_RET   ||
}                                                                                                                    // | || [B.3] FN_LRDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Finds all 7 rule files, checks both `.toml` and `.tablet` copies, and reports clear    : || [B.4] HUMAN     ||
// ||   :   error codes whenever a rule file is missing, unreadable, or out of sync.                                    : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Inverts format pre-audits via `RuleFilePreAuditor` and attaches `E-RULE-0601..3` : || [B.4] INTERMED  ||
// ||   :   `DarRepairTicket`s cleanly inside `load_ruleset_from_dir_with` without altering `rules/mod.rs` callers.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4F (`0x20`) Y-Space parity leaf breaking Surface 1 upward : || [B.4] ENGINE    ||
// ||   :   coupling cleanly while staying free of tests, CLI formatting, and upward crate imports.                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Parity 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-4F disk rule parity 4x4 proof bench, Signal Triad, DAR map & Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rev 5, `0x20`, downward seals & POD sizes.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `parity_self_audit` exercising 1:1 parity match, mismatch & status states.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `parity_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite (disk parity, missing dir, callback, proof).  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `parity_proof_sheet` (16B POD, 1x eval, earned `0x20` baton).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (7/7) | 0:AWAIT (2..6) | -1:ROLLBACK (0601..0603) | NULL:HALT (0604).                  | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Compile-Time Parity Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 7 compile-time assertions for Rev 5, baton `0x20`, 7 stems, downward seals & 20B/16B PODs.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers catch capsule count, seal, or POD layout drift before runtime.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven `const _: () = assert!(...)` assertions verified before Block 5 can link or release `0x20`.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Baton, Downward Seal & Layout Calipers ([MIN/REQ]) ]------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Parity Calipers ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(PARITY_REV == 5);                                                                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(PARITY_BATON_BIT == 0x20);                                                                   // ==| || [A.1] BTN_PIN   ||
const _: () = assert!(RULE_CAPSULE_STEMS.len() == 7);                                                              // ==| || [A.1] STM_PIN   ||
const _: () = assert!(ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1);                                // ==| || [A.1] R13_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] L4_OPEN   ||
    SCHEMA_SEALED == 1                                                                                               // | || [A.1] L4_SCH    ||
        && BUILTIN_SEALED == 1                                                                                       // | || [A.1] L4_BLT    ||
        && TOML_LOADER_SEALED == 1                                                                                   // | || [A.1] L4_TOML   ||
        && TABLET_LOADER_SEALED == 1                                                                                 // | || [A.1] L4_TAB    ||
        && TRACK_POLICY_SEALED == 1                                                                                  // | || [A.1] L4_TP     ||
);                                                                                                                 // ==| || [A.1] L4_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] POD_OPEN  ||
    core::mem::size_of::<ParityFlightCard>() == 20 && core::mem::size_of::<ParityProofSheet>() == 16                 // | || [A.1] POD_SZ    ||
);                                                                                                                 // ==| || [A.1] POD_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (ParityStatus::Proceed as i8) == 1 && (ParityStatus::Await as i8) == 0                                           // | || [A.1] T4_POS    ||
        && (ParityStatus::Rollback as i8) == -1 && (ParityStatus::Halt as i8) == -2                                  // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Parity Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies `diff_ruleset_parity` match/divergence and all 4 `eval_parity_status` T4 classifications.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms parity detection fails closed on divergence without touching the filesystem during audit.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check shared by `parity_triad_gate`, `parity_proof_sheet` & `rules/mod.rs`.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Parity Self-Audit ([MIN/REQ]) ]-----------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Structural Diff & Quad-State Status Verification ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive in-memory self-audit across parity diffing and T4 status evaluation.
 *
 * # Arguments
 * - None; tests equal/diverged `RuleSet` pairs and all 5 quad-state `eval_parity_status` paths.
 *
 * # Returns
 * `Ok(())` when all Rung-4F parity invariants hold cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-RULE-0604` if revision, stems, diff, or status drifts.
 *
 * # Panics & Invariants
 * - Never panics; purely in-memory with zero filesystem I/O or global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit probe failure.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn parity_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    let base = RuleSet::builtin_rev5();                                                                              // | || [A.2] SA_BASE   ||
    let mut diverged = RuleSet::builtin_rev5();                                                                      // | || [A.2] SA_DIV0   ||
    diverged.banner_cols = 0;                                                                                        // | || [A.2] SA_DIV1   ||
    if PARITY_REV != 5                                                                                               // | || [A.2] SA_C0     ||
        || RULE_CAPSULE_STEMS.len() != 7                                                                             // | || [A.2] SA_C1     ||
        || diff_ruleset_parity(&base, &base).is_err()                                                                // | || [A.2] SA_C2     ||
        || diff_ruleset_parity(&base, &diverged).is_ok()                                                             // | || [A.2] SA_C3     ||
        || eval_parity_status(7, false, false, true) != ParityStatus::Proceed                                        // | || [A.2] SA_C4     ||
        || eval_parity_status(2, false, false, true) != ParityStatus::Await                                          // | || [A.2] SA_C5     ||
        || eval_parity_status(0, true, false, true) != ParityStatus::Rollback                                        // | || [A.2] SA_C6     ||
        || eval_parity_status(7, false, true, true) != ParityStatus::Rollback                                        // | || [A.2] SA_C7     ||
        || eval_parity_status(7, false, false, false) != ParityStatus::Halt                                          // | || [A.2] SA_C8     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::parity self-audit failed: diff or status mapping drifted (E-RULE-0604)");                 // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `parity_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks before Block 5 releases earned `0x20` parity baton.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `parity_self_audit()` then routes metrics cleanly through `eval_parity_status`.               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::parity` Signal Triad gate returning [`ParityStatus`].
 *
 * # Arguments
 * - `matched_pairs`: Count of matched `.toml` / `.tablet` rule capsule pairs (`0..=7`).
 * - `io_or_parse_err`: `true` if any rule file failed disk read or syntax parsing.
 * - `parity_mismatch`: `true` if independent `.toml` and `.tablet` parses diverged.
 *
 * # Returns
 * Quad-state [`ParityStatus`] (`Halt`, `Rollback`, `Await`, or `Proceed`).
 *
 * # Panics & Invariants
 * - Never panics; fails closed to `Halt` when `parity_self_audit` fails.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0603 | Tryte5 244..251]`: IO, parse, or mismatch yields `Rollback`.
 * - `[E-RULE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit failure yields `Halt`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn parity_triad_gate(                                                                                            // | || [A.3] FN_TG1    ||
    matched_pairs: u32,                                                                                              // | || [A.3] FN_TG2    ||
    io_or_parse_err: bool,                                                                                           // | || [A.3] FN_TG3    ||
    parity_mismatch: bool,                                                                                           // | || [A.3] FN_TG4    ||
) -> ParityStatus {                                                                                                  // | || [A.3] FN_TG5    ||
    if parity_self_audit().is_err() {                                                                                // | || [A.3] GATE_WIRE ||
        return ParityStatus::Halt;                                                                                   // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_parity_status(matched_pairs, io_or_parse_err, parity_mismatch, PARITY_REV == 5)                           // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Parity Signal Semantics                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_stems_20B@R20 | A.2=diff_parity@R10 | A.3=triad_gate@R15 | A.4=parity_tests@R5               | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (live disk parity, missing dir, callback injection & proof).     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms live `validator/rules/` 7-pair parity and exact `E-RULE-0601..0604` codes inside the leaf. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    use crate::core::T4Verdict;                                                                                      // | || [A.4] USE_T4    ||
    /**
     * Test-only [`RuleFilePreAuditor`] stub counting invoked rule files without running checks.
     *
     * # Arguments
     * - `_path`, `_bytes`, `_is_tablet`, `_bootstrap`: Ignored callback arguments.
     * - `report`: Mutable [`CheckReport`] whose `items_checked` counter is incremented by `1`.
     *
     * # Returns
     * `()` after incrementing `report.items_checked`.
     *
     * # Panics & Invariants
     * - Never panics; isolates callback injection tests from hygiene check output.
     *
     * # Diagnostic & DAR Codes
     * - None emitted directly; validates callback dispatch inside `test_parity_sec3_*`.
     */                                                                                                              // | || [A.4] CB_DOC    ||
    fn noop_counting_preaudit(                                                                                       // | || [A.4] CB_FN1    ||
        _path: &Path,                                                                                                // | || [A.4] CB_FN2    ||
        _bytes: &[u8],                                                                                               // | || [A.4] CB_FN3    ||
        _is_tablet: bool,                                                                                            // | || [A.4] CB_FN4    ||
        _bootstrap: &RuleSet,                                                                                        // | || [A.4] CB_FN5    ||
        report: &mut CheckReport,                                                                                    // | || [A.4] CB_FN6    ||
    ) {                                                                                                              // | || [A.4] CB_FN7    ||
        report.items_checked += 1;                                                                                   // | || [A.4] CB_INC    ||
    }                                                                                                                // | || [A.4] CB_FNE    ||
    /**
     * Sec 1 Always Pass (`B.1`..`B.3`): proves live `validator/rules/` 7-pair disk parity.
     *
     * # Arguments
     * - None; discovers `validator/rules/` and loads all 14 paired `.toml`/`.tablet` files.
     *
     * # Returns
     * `()` when loaded rules equal `RuleSet::builtin_rev5()` with `14` items checked cleanly.
     *
     * # Panics & Invariants
     * - Panics via `expect`/`assert!` only if disk rule capsules drift from `builtin_rev5()`.
     *
     * # Diagnostic & DAR Codes
     * - Verifies `+1:PROCEED` (`0` issues across `[E-RULE-0601..0604]`).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_parity_sec1_always_pass_default_disk_rules() {                                                           // | || [A.4] SEC1_PASS ||
        let dir = discover_default_rules_dir().expect("default validator/rules dir must exist");                     // | || [A.4] T1_DIR    ||
        assert!(has_all_rule_files(&dir));                                                                           // | || [A.4] T1_ALL    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_REP    ||
        let (loaded, source) = load_ruleset_from_dir(&dir, &mut r);                                                  // | || [A.4] T1_LOAD   ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);                                       // | || [A.4] T1_VERD   ||
        assert_eq!(loaded, RuleSet::builtin_rev5());                                                                 // | || [A.4] T1_EQ     ||
        assert!(matches!(source, RuleSource::DiskParity(_)));                                                        // | || [A.4] T1_SRC    ||
        assert_eq!(r.items_checked, 14);                                                                             // | || [A.4] T1_CNT    ||
        assert!(!r.traces.is_empty());                                                                               // | || [A.4] T1_TR     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail (`B.3`): verifies missing rules directory falls back with `E-RULE-0601`.
     *
     * # Arguments
     * - None; loads `/nonexistent/rules` and inspects fallback source and DAR issue codes.
     *
     * # Returns
     * `()` when `BuiltinRev5` fallback and 4 `DIAG_RULE_PARITY_IO_MISSING` errors are recorded.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if missing rule files fail to emit `E-RULE-0601` cleanly.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-RULE-0601 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]` directly.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_parity_sec2_never_fail_missing_dir_emits_e_rule_0601() {                                                 // | || [A.4] SEC2_FAIL ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2_REP    ||
        let (loaded, source) = load_ruleset_from_dir(Path::new("/nonexistent/rules"), &mut r);                       // | || [A.4] T2_LOAD   ||
        assert_eq!(source, RuleSource::BuiltinRev5);                                                                 // | || [A.4] T2_SRC    ||
        assert_eq!(loaded, RuleSet::builtin_rev5());                                                                 // | || [A.4] T2_EQ     ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T2_VERD   ||
        assert_eq!(r.error_count(), 4);                                                                              // | || [A.4] T2_CNT    ||
        assert!(r.issues.iter().all(|iss| iss.diag_code == Some(DIAG_RULE_PARITY_IO_MISSING)));                      // | || [A.4] T2_CODE   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants (Block 3 B.2/B.3 & triad gate): verifies diffing, callback & `Await`.
     *
     * # Arguments
     * - None; checks `diff_ruleset_parity`, `noop_counting_preaudit`, and 2-pair `Await` gate.
     *
     * # Returns
     * `()` when parity divergence errors, custom callback runs 14x, and 2-pair yields `Await`.
     *
     * # Panics & Invariants
     * - Panics via `expect`/`assert!` only if diffing or callback injection regresses.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-RULE-0603 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]` diff path.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_parity_sec3_invariants_diff_and_custom_callback() {                                                      // | || [A.4] SEC3_INV  ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T3_BASE   ||
        let mut drifted = RuleSet::builtin_rev5();                                                                   // | || [A.4] T3_DR0    ||
        drifted.max_line_cols = 88;                                                                                  // | || [A.4] T3_DR1    ||
        assert!(diff_ruleset_parity(&base, &base).is_ok());                                                          // | || [A.4] T3_OK     ||
        assert!(diff_ruleset_parity(&base, &drifted).is_err());                                                      // | || [A.4] T3_ERR    ||
        let dir = discover_default_rules_dir().expect("default validator/rules dir must exist");                     // | || [A.4] T3_DIR    ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T3_REP    ||
        let (_loaded, src) = load_ruleset_from_dir_with(&dir, noop_counting_preaudit, &mut r);                       // | || [A.4] T3_CB     ||
        assert!(matches!(src, RuleSource::DiskParity(_)));                                                           // | || [A.4] T3_SRC    ||
        assert_eq!(r.items_checked, 14);                                                                             // | || [A.4] T3_CNT    ||
        assert_eq!(parity_triad_gate(2, false, false), ParityStatus::Await);                                         // | || [A.4] T3_AW     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence (`A.5`/`C.1`..`C.4`): verifies 16B Proof Sheet, 20B card, and `0x20` commit.
     *
     * # Arguments
     * - None; probes nominal (`7` pairs) and mismatch Proof Sheets plus flight card commit gate.
     *
     * # Returns
     * `()` when nominal earns `0x20` and mismatch withholds baton with `escalation_code == 603`.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if Proof Sheet, rail label, or commit gate invariants break.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0` escalations on nominal and `[E-RULE-0603]` (`603`) on mismatch.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_parity_sec4_emergence_proof_sheet_and_commit_gate() {                                                    // | || [A.4] SEC4_EMER ||
        let ps_ok = parity_proof_sheet(7, false, false);                                                             // | || [A.4] T4_PSOK   ||
        let ps_bad = parity_proof_sheet(7, false, true);                                                             // | || [A.4] T4_PSB    ||
        let card = parity_flight_card(7, false, false);                                                              // | || [A.4] T4_CARD   ||
        assert!(parity_self_audit().is_ok());                                                                        // | || [A.4] T4_SELF   ||
        assert!(is_parity_ready());                                                                                  // | || [A.4] T4_READY  ||
        assert_eq!(parity_status(), "READY");                                                                        // | || [A.4] T4_STATUS ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PV     ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PM     ||
        assert_eq!(ps_ok.earned_baton >> 16, PARITY_BATON_BIT);                                                      // | || [A.4] T4_PB     ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.escalation_code, 603);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(project_parity_rail_label(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_RL     ||
        assert!(can_commit_parity_card(&card));                                                                      // | || [A.4] T4_CM     ||
        assert_eq!(commit_parity_baton(&card), Ok(PARITY_BATON_BIT));                                                // | || [A.4] T4_COK    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & 0x20 Baton Relay) | Z=0 PROOF SYNTHESIS ]--------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ParityProofSheet` evaluating Sec 1..Sec 4 once (`1x`) and releasing `0x20`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `parity_self_audit()` re-runs in Block 5 and withholds baton on any fault.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`parity_flight_card`) and `rules/mod.rs` `rules_proof_sheet`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `parity_proof_sheet` & Baton Interlock ] - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`ParityProofSheet`].
 *
 * # Arguments
 * - `matched_pairs`: Count of matched `.toml` / `.tablet` rule capsule pairs (`0..=7`).
 * - `io_or_parse_err`: `true` if any rule capsule failed disk read or parsing.
 * - `parity_mismatch`: `true` if `.toml` and `.tablet` rule parses diverged.
 *
 * # Returns
 * 16-byte [`ParityProofSheet`] carrying `PARITY_BATON_BIT` (`0x20`) when `validity > 0` and
 * `t4_verdict >= 0`, or `earned_baton = 0` with `escalation_code` (`601`, `603`, `604`) on fault.
 *
 * # Panics & Invariants
 * - Never panics; interlocks on all downward Rung 1..3 and Rung 4A..4E `*_SEALED == 1` flags.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0601..0604 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn parity_proof_sheet(                                                                                           // | || [A.5] FN_PS1    ||
    matched_pairs: u32,                                                                                              // | || [A.5] FN_PS2    ||
    io_or_parse_err: bool,                                                                                           // | || [A.5] FN_PS3    ||
    parity_mismatch: bool,                                                                                           // | || [A.5] FN_PS4    ||
) -> ParityProofSheet {                                                                                              // | || [A.5] FN_PS5    ||
    let sec1: i8 = if PARITY_REV == 5                                                                                // | || [A.5] PS_S1A    ||
        && RULE_CAPSULE_STEMS.len() == 7                                                                             // | || [A.5] PS_S1B    ||
        && ERROR_SEALED == 1                                                                                         // | || [A.5] PS_S1C    ||
        && COMMON_SEALED == 1                                                                                        // | || [A.5] PS_S1D    ||
        && CORE_SEALED == 1                                                                                          // | || [A.5] PS_S1E    ||
        && SCHEMA_SEALED == 1                                                                                        // | || [A.5] PS_S1F    ||
        && BUILTIN_SEALED == 1                                                                                       // | || [A.5] PS_S1G    ||
        && TOML_LOADER_SEALED == 1                                                                                   // | || [A.5] PS_S1H    ||
        && TABLET_LOADER_SEALED == 1                                                                                 // | || [A.5] PS_S1I    ||
        && TRACK_POLICY_SEALED == 1                                                                                  // | || [A.5] PS_S1J    ||
    {                                                                                                                // | || [A.5] PS_S1K    ||
        1                                                                                                            // | || [A.5] PS_S1L    ||
    } else {                                                                                                         // | || [A.5] PS_S1M    ||
        -2                                                                                                           // | || [A.5] PS_S1N    ||
    };                                                                                                               // | || [A.5] PS_S1E2   ||
    let sec2: i8 = if parity_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_parity_status(matched_pairs, io_or_parse_err, parity_mismatch, true) as i8                              // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        ParityStatus::Halt as i8                                                                                     // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 {                                                                // | || [A.5] PS_V1     ||
        1                                                                                                            // | || [A.5] PS_V2     ||
    } else if mask == 0x000F {                                                                                       // | || [A.5] PS_V3     ||
        -2                                                                                                           // | || [A.5] PS_V4     ||
    } else {                                                                                                         // | || [A.5] PS_V5     ||
        -1                                                                                                           // | || [A.5] PS_V6     ||
    };                                                                                                               // | || [A.5] PS_VE     ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_NE     ||
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        604                                                                                                          // | || [A.5] PS_E3     ||
    } else if parity_mismatch {                                                                                      // | || [A.5] PS_E4     ||
        603                                                                                                          // | || [A.5] PS_E5     ||
    } else {                                                                                                         // | || [A.5] PS_E6     ||
        601                                                                                                          // | || [A.5] PS_E7     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (PARITY_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    ParityProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton,                                                                                                // | || [A.5] PS_LB     ||
        criteria_mask: mask,                                                                                         // | || [A.5] PS_LM     ||
        escalation_code,                                                                                             // | || [A.5] PS_LE     ||
        sec1_verify: sec1,                                                                                           // | || [A.5] PS_L1     ||
        sec2_validate: sec2,                                                                                         // | || [A.5] PS_L2     ||
        sec3_triad: sec3,                                                                                            // | || [A.5] PS_L3     ||
        sec4_emerge: sec4,                                                                                           // | || [A.5] PS_L4     ||
        validity,                                                                                                    // | || [A.5] PS_LV     ||
        soundness,                                                                                                   // | || [A.5] PS_LS     ||
        t4_verdict: t4,                                                                                              // | || [A.5] PS_LT     ||
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests live rule-file loading, missing folders, and mismatch traps before trusting them.: || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, in-memory `parity_self_audit`, Signal Triad,      : || [A.6] INTERMED  ||
// ||   :   `DAR_MAP`, 4-section tests, and 1x 16B `parity_proof_sheet` with zero test leakage outside Block 4.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4F DAR airlock certifying `0x20` earned parity baton      : || [A.6] ENGINE    ||
// ||   :   strictly downward over Rung 1..3 and Rung 4A..4E seals ahead of Block 5 Sandwich-Effect closing ports.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=rules | subsystems=3                    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `parity_flight_card`, `is_parity_ready` & `parity_status`.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `PARITY_MODULE_ID`, `PARITY_SEALED` & Block 4 A.5 proof ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_parity_card`, `commit_parity_baton` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `parity_proof_sheet` once (`1x`), builds a 20B `ParityFlightCard` & readiness ports.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees baton `0x20` commits strictly after Block 4 clears `>= 0:AWAIT` cleanly. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `parity_flight_card`, `is_parity_ready` & `parity_status` delegate 1x to Block 4 Proof Sheet.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Status Handshake ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`ParityFlightCard`] from Block 4 [`parity_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `matched_pairs`: Count of `.toml`/`.tablet` rule pairs that agreed 1:1 (`7` nominal).
 * - `io_or_parse_err`: `true` if any disk read or parser failure occurred while loading pairs.
 * - `parity_mismatch`: `true` if any `.toml` record diverged from its `.tablet` twin.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`ParityFlightCard`] carrying Rev 5, `PARITY_BATON_BIT` (`0x20`)
 * strictly when `ps.earned_baton != 0`, capsule counts, rails, and Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`parity_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: All 7 pairs agree 1:1 with `0x20` earned.
 * - `[I-RULE-0000 | Tryte5 Await (245)]`: Minimal 2..6 pair custom ruleset held calmly at rest.
 * - `[E-RULE-0601 | Tryte5 TrapBus (248)]`: Disk read or parse rollback (`io_or_parse_err`).
 * - `[E-RULE-0603 | Tryte5 TrapParityCrc (251)]`: `.toml != .tablet` divergence caught.
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: Self-audit trip or broken Rev 5 pin locks fail-closed.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn parity_flight_card(                                                                                           // | || [C.1] FN_FC1    ||
    matched_pairs: u32,                                                                                              // | || [C.1] FN_FC2    ||
    io_or_parse_err: bool,                                                                                           // | || [C.1] FN_FC3    ||
    parity_mismatch: bool,                                                                                           // | || [C.1] FN_FC4    ||
) -> ParityFlightCard {                                                                                              // | || [C.1] FN_FC5    ||
    let ps = parity_proof_sheet(matched_pairs, io_or_parse_err, parity_mismatch);                                    // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let trunk: u8 = if ps.sec2_validate <= 0 || ps.t4_verdict <= (ParityStatus::Halt as i8) {                        // | || [C.1] FC_T0     ||
        Tryte5Trunk::Halt as u8                                                                                      // | || [C.1] FC_T1     ||
    } else if parity_mismatch {                                                                                      // | || [C.1] FC_T2     ||
        Tryte5Trunk::TrapParityCrc as u8                                                                             // | || [C.1] FC_T3     ||
    } else if ps.t4_verdict == (ParityStatus::Rollback as i8) {                                                      // | || [C.1] FC_T4     ||
        Tryte5Trunk::TrapBus as u8                                                                                   // | || [C.1] FC_T5     ||
    } else if ps.t4_verdict == (ParityStatus::Await as i8) {                                                         // | || [C.1] FC_T6     ||
        Tryte5Trunk::Await as u8                                                                                     // | || [C.1] FC_T7     ||
    } else {                                                                                                         // | || [C.1] FC_T8     ||
        Tryte5Trunk::Proceed as u8                                                                                   // | || [C.1] FC_T9     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    ParityFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        interface_rev: PARITY_REV,                                                                                   // | || [C.1] FC_RV     ||
        baton_bit: if ready { PARITY_BATON_BIT } else { 0 },                                                         // | || [C.1] FC_BT     ||
        capsule_count: 7,                                                                                            // | || [C.1] FC_CC     ||
        matched_pairs,                                                                                               // | || [C.1] FC_MP     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TR     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PD     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether Rung-4F `rules::parity` earns a non-zero baton via [`parity_proof_sheet`].
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `parity_proof_sheet(7, false, false).earned_baton != 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Never panics. Runs a zero-I/O in-memory Proof Sheet check over the nominal 7-pair baseline.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `true` when Rung-4F parity leaf is ready.
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: `false` when self-audit or downward seal checks fail.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_parity_ready() -> bool {                                                                                   // | || [C.1] FN_RDY    ||
    parity_proof_sheet(7, false, false).earned_baton != 0                                                            // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4F parity leaf health checks.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_parity_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4F parity leaf is operational.
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when parity self-audit trips closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn parity_status() -> &'static str {                                                                             // | || [C.1] FN_STS    ||
    if is_parity_ready() { "READY" } else { "UNAVAILABLE" }                                                          // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ParityFlightCard` onto 4 safe-stop T4 positions, Double-Rail posture, Tryte5 & DiagTag.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures callers observe exact `E-RULE-0601..0604` faults without silent fallback.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to exact capsule fault.    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------  | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Const Projectors ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 7 paired .toml/.tablet capsules agree 1:1 & 20B ParityFlightCard green )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Minimal 2..6 pair custom ruleset matched cleanly holding at rest )                  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( IO read, parse, or .toml!=.tablet divergence caught -> Closing <-- Audit )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken Rev 5 pin or failed parity self-audit locks execution closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`ParityFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`ParityFlightCard`] synthesized by [`parity_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Checks fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when all 7 pairs agree 1:1.
 * - `[I-RULE-0000 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` on minimal 2..6 pair custom rulesets.
 * - `[E-RULE-0601..0603 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on I/O, parse, or mismatch.
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: `"TRIP:HALT"` on broken Rev 5 pin or self-audit trip.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_parity_rail_label(card: &ParityFlightCard) -> &'static str {                                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (ParityStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (ParityStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (ParityStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`ParityFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`ParityFlightCard`] produced by Rung-4F closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `246` on 7/7 1:1 parity closure.
 * - `[I-RULE-0000 | Tryte5 Await (245)]`: `245` on partial valid custom rulesets.
 * - `[E-RULE-0601..0604 | Tryte5 243..=251]`: Fault trunk (`TrapBus`, `TrapParityCrc`, or `Halt`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_parity_tryte5(card: &ParityFlightCard) -> u8 {                                                  // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`ParityFlightCard`] onto its canonical diagnostic code tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`ParityFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0604"`, `"E-RULE-0603"`, `"E-RULE-0601"`, `"I-RULE-0000"`,
 * or `"T-RULE-0000"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0604`) before parity/IO.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: Returned when macro rail `<= 0` or micro rail `<= Halt`.
 * - `[E-RULE-0603 | Tryte5 TrapParityCrc (251)]`: Returned when `.toml != .tablet` divergence hits.
 * - `[E-RULE-0601 | Tryte5 TrapBus (248)]`: Returned on I/O or parse rollback.
 * - `[I-RULE-0000 | Tryte5 Await (245)]`: Returned on calm `0:AWAIT` partial rulesets.
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: Returned when all 7 pairs clear 1:1.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_parity_diag_tag(card: &ParityFlightCard) -> &'static str {                                      // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (ParityStatus::Halt as i8) {                                          // | || [C.2] PDT_H     ||
        "E-RULE-0604"                                                                                                // | || [C.2] PDT_HR    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_M     ||
        "E-RULE-0603"                                                                                                // | || [C.2] PDT_MR    ||
    } else if card.micro_si == (ParityStatus::Rollback as i8) {                                                      // | || [C.2] PDT_R     ||
        "E-RULE-0601"                                                                                                // | || [C.2] PDT_RR    ||
    } else if card.micro_si == (ParityStatus::Await as i8) {                                                         // | || [C.2] PDT_A     ||
        "I-RULE-0000"                                                                                                // | || [C.2] PDT_AR    ||
    } else {                                                                                                         // | || [C.2] PDT_P     ||
        "T-RULE-0000"                                                                                              // ==| || [C.2] PDT_PR    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `PARITY_MODULE_ID` matching Block 1 `@id` and `PARITY_SEALED` earned joint baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `rules/mod.rs` an O(1) compile-time baton and unique telemetry identity string.               | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.parity"`. Never empty; checked at compile
 * time by [`can_commit_parity_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4F parity logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const PARITY_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.parity";                             // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Rung-4F parity leaf closure cleanly (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` verified by `rules/mod.rs` and [`can_commit_parity_card`] to lock
 * Rung-4F closure in O(1) without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `1` certifies Rung-4F `0x20` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const PARITY_SEALED: u32 = 1;                                                                                  // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_parity_card` & `commit_parity_baton`).          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Rung-4F baton `0x20` commits ONLY on verified `+1:PROCEED` or `0:AWAIT` cleanly.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_parity_card` checks POD pins in `const fn`; `commit_parity_baton` returns `Result`.     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit Rung-4F baton `0x20`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`ParityFlightCard`] under atomic commit verification.
 *
 * # Returns
 * `true` strictly when `PARITY_SEALED == 1`, `PARITY_MODULE_ID` is non-empty, `interface_rev == 5`,
 * `baton_bit == PARITY_BATON_BIT`, `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses `-1:ROLLBACK`, `NULL:HALT`, and non-zero padding cards.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `true` on clean `+1:PROCEED` parity cards.
 * - `[I-RULE-0000 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` partial ruleset cards.
 * - `[E-RULE-0601..0604 | Tryte5 243..=251]`: `false` on any rollback, mismatch, or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_parity_card(card: &ParityFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    PARITY_SEALED == 1                                                                                               // | || [C.4] CAN_SLD   ||
        && !PARITY_MODULE_ID.is_empty()                                                                              // | || [C.4] CAN_ID    ||
        && card.interface_rev == PARITY_REV                                                                          // | || [C.4] CAN_REV   ||
        && card.baton_bit == PARITY_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (ParityStatus::Await as i8)                                                              // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_parity_card`] before releasing Rung-4F baton bit (`0x20`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`ParityFlightCard`] requesting Rung-4F baton release.
 *
 * # Returns
 * `Ok(PARITY_BATON_BIT)` (`0x20`) when [`can_commit_parity_card`] clears cleanly.
 *
 * # Errors
 * - Returns `Err(ParityStatus::Halt)` when `macro_cpi <= 0` or `micro_si <= ParityStatus::Halt`.
 * - Returns `Err(ParityStatus::Rollback)` for all other non-committable fault or mismatch cards.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Enforces fail-closed halt before rollback.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0000 | Tryte5 Proceed (246)]`: `Ok(0x20)` on verified 7/7 parity closure.
 * - `[E-RULE-0601..0603 | Tryte5 Rollback (244)]`: `Err(ParityStatus::Rollback)` on IO/mismatch.
 * - `[E-RULE-0604 | Tryte5 Halt (243)]`: `Err(ParityStatus::Halt)` on self-audit or pin trip.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_parity_baton(card: &ParityFlightCard) -> Result<u32, ParityStatus> {                             // | || [C.4] FN_CMT    ||
    if !can_commit_parity_card(card) {                                                                               // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (ParityStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(ParityStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(ParityStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(PARITY_BATON_BIT)                                                                                           // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every `.toml` and `.tablet` rule file agrees before letting audits proceed.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `parity_flight_card`, `is_parity_ready`, `PARITY_MODULE_ID` & `0x20`   : || [C.5] INTERMED  ||
// ||   :   commit gate while breaking Surface 1 upward coupling strictly through `RuleFilePreAuditor` callbacks.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4F closing port sealing `PARITY_SEALED == 1` over Rung    : || [C.5] ENGINE    ||
// ||   :   1..3 and Rung 4A..4E seals with exact `E-RULE-0601..0604` Tryte5 DAR attribution and ALGO-02 V2 3rd key.    : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 7 .toml/.tablet pairs agree 1:1; 20B card commits baton 0x20 live.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Minimal 2..6 pair custom ruleset holds calmly at rest without drift.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates E-RULE-0601..0603 IO/parity fault. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Rev 5 pin or self-audit E-RULE-0604 locks parity leaf closed.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 119:59 (open:WEB) [C65.166[+--00]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "I considered my ways, and turned my steps to your statutes."                                               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+