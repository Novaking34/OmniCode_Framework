// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6 Framework Capstone Hub           | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/framework/mod.rs                                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework                                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6 Capstone - Universal 5-Block Structural Auditors Hub (`0x1F -> 0x0040 / 0x007F`)  | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | std_only | zero_deps | zero_unsafe | tier_1_working          | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                                | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-26                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Rung 6 Capstone)                              | || [M.4] SYSTEM    ||
// || | @role          Orchestrate All 5 Universal Block Capsules (`metadata..closing` -> Rung-6 Baton `0x0040`)        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6 Capstone Hub)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) 5-capsule baton rollup (`0x01|0x02|0x04|0x08|0x10 = 0x1F -> 0x0040 / 0x007F`) + 5-Block API | || [M.5] SCALE     ||
// || | @format        rust_mod_hub                                                                                     | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=All 16 File Kinds & 4 Grains            | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: auditors/mod.rs | below: Rungs 1..5 (`0x003F`) | children: metadata..closing (5 hubs)    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..5 (`0x003F`) -> Rung 6 (`0x0040`, cumulative `0x007F`).     | || [M.6] INVAR 2   ||
// || |                3. Exposes unified 5-Block `FrameworkEvaluation` & `audit_framework_file_with_rules` cleanly.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Matthew 16:18                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And I say also unto thee, That thou art Peter, and upon this rock I will build my church; and the gates    : || [Z:-1] KJV_TXT  ||
// ||   :    of hell shall not prevail against it."                                                                     : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Chronicles 22:15                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "There are also workmen with you in abundance, cutters and workers of stone and timber, and all kinds of    : || [Z:-1] WEB_TXT  ||
// ||   :    men who are skillful in every kind of work:"                                                               : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C97.119[000-+]] (Matthew 16:18) | [C45.44[-00++]] (1 Chronicles 22:15) dual-witness anchor    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Bedrock foundation plus five skilled block capsules build an unshakeable 5-Block house 0x007F  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:aa0d809914b279e9f4cb54a8:0001fb5a22696c9b9986a38901d1c271450a2daf022d585b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps all five universal file inspectors (Metadata, Opening, Body, Audit, Closing)   : || [M.8] HUMAN     ||
// ||   :     under one roof so even plain non-templated files get an honest, clear 5-Block health check.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides unified `FrameworkEvaluation`, `evaluate_framework_content_with_rules`: || [M.8] INTERMED  ||
// ||   :     and `audit_framework_file_with_rules` across all 16 file kinds (`Shell`, `Json`, `Jsonc`, `Generic`...).  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6 capstone `rust_mod_hub` interlocking downward on Rungs 1..5    : || [M.8] ENGINE    ||
// ||   :     (`0x003F`) and synthesizing `0x1F` (5 capsules) into Rung-6 Baton `0x0040` (`0x007F` cumulative mask).    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-6 capstone contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-6 Framework Capstone Hub     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Rustdoc | O.2 Imports/Mods | O.3 Pins | O.4 Hub/Eval PODs | O.5 Model | O.6 Gt  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.mod_hub | role=mod_orchestrator | OPENING --> BODY) | Z=0 INDEX ]----+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.mod_hub : Rung-6 capstone hub uniting all 5 Universal 5-Block structural capsules.      | || [O.0] CLASS     ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc     : Tri-audience `/*! ... */` overview of 5-Block capstone & 4 grains.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Capsules & Seals   : Mounts `metadata..closing` + downward seals from Rungs `1..5`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Capstone Pins      : Rev 5, baton `0x0040`, capsule mask `0x1F`, cumulative `0x007F`.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Eval & Proof PODs  : `FrameworkEvaluation`, `FrameworkHubStatus`, 12B & 16B C-ABI PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5]    [STD]     Mental Model       : Tri-audience map of universal 5-Block evaluation & non-templated floor| || [O.0] ITEM_5    ||
// || | - [O.6]    [STD]     Intake Posture     : `@intake_posture class=rust_opening.mod_hub | role=mod_orchestrator`. | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Inner Module Rustdoc & Downward Architecture | Z=0 RUSTDOC ]-------------------------------------------+ || [O.1] RUSTDOC   ||
// || | DOC: WHAT - Introduces `auditors::framework` as the single capstone hub for all 5 Universal Block capsules.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors `0x1F -> 0x0040 / 0x007F` baton convergence and unified 5-Block evaluation cleanly.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` inner module docstring (`<= 96` interior cols).             | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Tri-Audience Inner Module Rustdoc ([MIN/REQ]) ]---------------------------------------------------- | || [O.1.1] MOD_DOC ||
// || | - - [ Group O.1.1.a: `auditors::framework` Capstone Overview ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Track 7 Rung 6 Capstone -- Universal 5-Block Structural Auditors (`metadata`, `opening`,
 * `body`, `audit`, `closing`) unifying `0x1F -> 0x0040` (`0x007F` cumulative foundation mask).
 *
 * # For Everyday Builders & Non-Programmers
 * Keeps all five universal file checks under one roof so code, scripts, JSON configs, docs, and
 * even plain non-templated files (like `.gitignore`) receive one clear, fair 5-Block grade.
 *
 * # For Intermediate Developers
 * Mounts the 5 modular capsule hubs (`metadata`, `opening`, `body`, `audit`, `closing`),
 * re-exports `DIAG_FRWK_HUB_0701..0704`, and provides [`FrameworkEvaluation`],
 * [`detect_framework_file_kind`], [`evaluate_framework_content_with_rules`], and
 * [`audit_framework_file_with_rules`] across all 16 file kinds and 4 structural grains.
 *
 * # For Senior Engineers & CPI-SI Agents
 * Enforces strict downward DAG order above Rungs `1..5` (`0x003F`) with zero upward cycles into
 * `fmt`, `languages`, `track`, or `cli`, rolling 5 capsule Proof Sheets (`0x1F`) once (`1x`)
 * into Rung-6 Baton `0x0040` (`FRAMEWORK_CUMULATIVE_MASK = 0x007F`).
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Five Capsule Declarations & Lower-Rung Seal Interlocks | Z=0 FIREWALL ]--------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `metadata..closing`, imports Rungs `1..5` seals & re-exports `DIAG_FRWK_HUB_0701..0704`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`Rungs 1..5 0x003F -> metadata..closing -> framework`) cleanly.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit child `pub mod` mounts plus downward std/core/common/error/rules/scripture imports.        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Five Block Capsules & Sealed Lower-Rung Interlocks ([MIN/REQ]) ]----------------------------------- | || [O.2.1] MODS    ||
// || | - - [ Group O.2.1.a: `metadata`, `opening`, `body`, `audit`, `closing` & Rungs 1..5 Seals ] - - - - - - - - -   | || [GRP] O.2.1.a   ||
/**
 * Rung-6A capsule (`0x01`): Block 1 Metadata Vault (`M.0..M.9`, tags, dates, V2 seals &
 * 4 structural grains).
 *
 * # Role & Downward Seams
 * First Universal 5-Block capsule downward over Rungs `1..5`; earns bit `0x01` in `0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-META-0101..0106]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [O.2] DOC_MT    ||
pub mod metadata;                                                                                                    // | || [O.2] MOD_MT    ||
/**
 * Rung-6B capsule (`0x02`): Block 2 Opening Block (`O.0..O.6`, axioms, firewall &
 * `@intake_posture`).
 *
 * # Role & Downward Seams
 * Second Universal 5-Block capsule downward over `metadata`; earns bit `0x02` in `0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-OPEN-0201..0206]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [O.2] DOC_OP    ||
pub mod opening;                                                                                                     // | || [O.2] MOD_OP    ||
/**
 * Rung-6C capsule (`0x04`): Block 3 Body Block (`B.0..B.N`, co-located DOC, DAG &
 * `@body_contract`).
 *
 * # Role & Downward Seams
 * Third Universal 5-Block capsule downward over `metadata..opening`; earns bit `0x04` in `0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-BODY-0301..0306]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [O.2] DOC_BD    ||
pub mod body;                                                                                                        // | || [O.2] MOD_BD    ||
/**
 * Rung-6D capsule (`0x08`): Block 4 Audit Block (`A.0..A.6`, 4x4 proofs, Proof Sheet & DAR map).
 *
 * # Role & Downward Seams
 * Fourth Universal 5-Block capsule downward over `metadata..body`; earns bit `0x08` in `0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-AUDT-0401..0406]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [O.2] DOC_AD    ||
pub mod audit;                                                                                                       // | || [O.2] MOD_AD    ||
/**
 * Rung-6E capsule (`0x10`): Block 5 Closing Block (`C.0..C.5`, T4 exits, Commit Law & 3rd key).
 *
 * # Role & Downward Seams
 * Fifth Universal 5-Block capsule downward over `metadata..audit`; earns bit `0x10` in `0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-CLOS-0501..0506]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [O.2] DOC_CL    ||
pub mod closing;                                                                                                     // | || [O.2] MOD_CL    ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::common::COMMON_SEALED;                                                                                    // | || [O.2] USE_CMN   ||
use crate::core::{CORE_SEALED, CheckReport};                                                                         // | || [O.2] USE_CR    ||
use crate::error::ERROR_SEALED;                                                                                      // | || [O.2] USE_ERS   ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_FRWK_HUB_EMPTY, DIAG_FRWK_HUB_HALT, DIAG_FRWK_HUB_PARTIAL, DIAG_FRWK_HUB_REGISTRY,                          // | || [O.2] USE_ER1   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::rules::{RULES_SEALED, RuleSet};                                                                           // | || [O.2] USE_RL    ||
use crate::scripture::SCRIPTURE_SEALED;                                                                            // ==| || [O.2] USE_SC    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Capstone Revision, Rung-6 Baton & 5-Capsule Registry Pins | Z=0 PINS ]-----------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0040`, capsule mask `0x1F`, cumulative `0x007F` & `FRAMEWORK_AUDITORS`.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors O(1) Rung-6 completeness in Block 4 `A.1`/`A.5` and downstream `build.rs` (`0x007F`).       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Public immutable scalars and 5-element arrays verified statically in Block 4 `A.1`.                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Rung-6 Baton, Capsule Bitmask & Five-Auditor Roster ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: `FRAMEWORK_HUB_REV`, `0x0040`, `0x1F`, `0x007F` & 5-Capsule Registries ] - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for the Rung-6 Framework capstone hub (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed scalar `5`, locked statically in Block 4 `A.1` calipers alongside `FRAMEWORK_BATON_BIT`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift fails `framework_hub_static_proof` under `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FRAMEWORK_HUB_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Crate-level Rung-6 baton bit contributed by `auditors::framework` (`0x0040`).
 *
 * # Value & Invariants
 * Disjoint Rung-6 bit `0x0040` extending Rungs `1..5` (`0x003F`) to cumulative `0x007F`.
 *
 * # Diagnostic & DAR Codes
 * Released strictly by `commit_framework_rung_baton`; refused under `[E-FRWK-0701..0703]`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const FRAMEWORK_BATON_BIT: u32 = 0x0040;                                                                       // ==| || [PIN] BIT=0040  ||
/**
 * Capsule bit contributed by Block 1 `metadata` (`0x01`).
 *
 * # Value & Invariants
 * Mirrors `metadata::METADATA_BATON_BIT` (`0x01`) inside `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * Cleared bit in `framework_active_mask()` triggers `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_B1    ||
pub const FRAMEWORK_BIT_METADATA: u32 = metadata::METADATA_BATON_BIT;                                              // ==| || [PIN] B1=0x01   ||
/**
 * Capsule bit contributed by Block 2 `opening` (`0x02`).
 *
 * # Value & Invariants
 * Mirrors `opening::OPENING_BATON_BIT` (`0x02`) inside `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * Cleared bit in `framework_active_mask()` triggers `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_B2    ||
pub const FRAMEWORK_BIT_OPENING: u32 = opening::OPENING_BATON_BIT;                                                 // ==| || [PIN] B2=0x02   ||
/**
 * Capsule bit contributed by Block 3 `body` (`0x04`).
 *
 * # Value & Invariants
 * Mirrors `body::BODY_BATON_BIT` (`0x04`) inside `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * Cleared bit in `framework_active_mask()` triggers `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_B3    ||
pub const FRAMEWORK_BIT_BODY: u32 = body::BODY_BATON_BIT;                                                          // ==| || [PIN] B3=0x04   ||
/**
 * Capsule bit contributed by Block 4 `audit` (`0x08`).
 *
 * # Value & Invariants
 * Mirrors `audit::AUDIT_BATON_BIT` (`0x08`) inside `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * Cleared bit in `framework_active_mask()` triggers `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_B4    ||
pub const FRAMEWORK_BIT_AUDIT: u32 = audit::AUDIT_BATON_BIT;                                                       // ==| || [PIN] B4=0x08   ||
/**
 * Capsule bit contributed by Block 5 `closing` (`0x10`).
 *
 * # Value & Invariants
 * Mirrors `closing::CLOSING_BATON_BIT` (`0x10`) inside `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * Cleared bit in `framework_active_mask()` triggers `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_B5    ||
pub const FRAMEWORK_BIT_CLOSING: u32 = closing::CLOSING_BATON_BIT;                                                 // ==| || [PIN] B5=0x10   ||
/**
 * Complete 5-capsule bitmask when Blocks `1..5` all certify cleanly (`0x1F`).
 *
 * # Value & Invariants
 * Bitwise OR `0x01 | 0x02 | 0x04 | 0x08 | 0x10 == 0x1F`, pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Missing bits in `project_framework_missing_mask` trip `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_FMK   ||
pub const FRAMEWORK_FULL_MASK: u32 = FRAMEWORK_BIT_METADATA | FRAMEWORK_BIT_OPENING                                  // | || [O.3] FMK_0     ||
    | FRAMEWORK_BIT_BODY                                                                                             // | || [O.3] FMK_0B    ||
    | FRAMEWORK_BIT_AUDIT | FRAMEWORK_BIT_CLOSING;                                                                 // ==| || [PIN] FULL=0x1F ||
/**
 * Cumulative foundation baton through Rung 6 (`0x003F | 0x0040 == 0x007F`).
 *
 * # Value & Invariants
 * Combines Rungs `0..5` (`0x003F`) with Rung-6 `FRAMEWORK_BATON_BIT` (`0x0040`), pinned in `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Drift fails `framework_hub_static_proof` under `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_CUM   ||
pub const FRAMEWORK_CUMULATIVE_MASK: u32 = 0x003F | FRAMEWORK_BATON_BIT;                                           // ==| || [PIN] CUM=007F  ||
/**
 * Count of canonical `DIAG_FRWK_HUB_0701..0704` hub diagnostic presets (`4`).
 *
 * # Value & Invariants
 * Fixed scalar `4`, verified statically alongside `DIAG_FRWK_HUB_*` subcodes in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Pins `[E-FRWK-0701..0704]` registry integrity (`[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`).
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const FRAMEWORK_HUB_DIAG_COUNT: u8 = 4;                                                                        // ==| || [PIN] DIAGS=4   ||
/**
 * Ordered list of all 5 Universal 5-Block framework auditor identifiers.
 *
 * # Value & Invariants
 * Fixed 5-element array matching `metadata..closing` auditor IDs; verified non-empty and
 * pairwise unique inside `framework_self_audit`.
 *
 * # Diagnostic & DAR Codes
 * Empty or duplicate entry trips `[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [O.3] DOC_AUD   ||
pub const FRAMEWORK_AUDITORS: [&str; 5] = [                                                                          // | || [O.3] AUD_0     ||
    metadata::METADATA_AUDITOR_ID,                                                                                   // | || [O.3] AUD_1     ||
    opening::OPENING_AUDITOR_ID,                                                                                     // | || [O.3] AUD_2     ||
    body::BODY_AUDITOR_ID,                                                                                           // | || [O.3] AUD_3     ||
    audit::AUDIT_AUDITOR_ID,                                                                                         // | || [O.3] AUD_4     ||
    closing::CLOSING_AUDITOR_ID,                                                                                     // | || [O.3] AUD_5     ||
];                                                                                                                 // ==| || [PIN] AUDS=5    ||
/**
 * Ordered public submodule registry for Rung 6 (`metadata`, `opening`, `body`, `audit`, `closing`).
 *
 * # Value & Invariants
 * Fixed 5-element array in Block `1..5` downward DAG order (`len == 5`, pinned in `A.1`).
 *
 * # Diagnostic & DAR Codes
 * Drives `FrameworkHubFlightCard::capsule_count`; drift trips `[E-FRWK-0701]`.
 */                                                                                                                  // | || [O.3] DOC_SUB   ||
pub const FRAMEWORK_PUBLIC_SUBMODULES: [&str; 5] = [                                                                 // | || [PIN] SUBS_0    ||
    "metadata", "opening", "body", "audit", "closing",                                                               // | || [PIN] SUBS_1    ||
];                                                                                                                 // ==| || [PIN] SUBS=5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Unified 5-Block Evaluation, Hub Status & 12B/16B Proof PODs | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FrameworkEvaluation`, `FrameworkHubStatus`, 12B FlightCard & 16B ProofSheet PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Unifies 5-Block grading (`metadata..closing`) with zero-heap C-ABI Rung-6 readiness telemetry.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain owned evaluation struct plus fixed `#[repr(C)]` 12B/16B PODs pinned in Block 4 `A.1`.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `FrameworkEvaluation`, `FrameworkHubStatus` & Proof PODs ([MIN/REQ]) ]----------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Unified 5-Block Result & Capstone C-ABI Telemetry PODs ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Complete 5-Block structural assessment across `metadata`, `opening`, `body`, `audit`, and
 * `closing` for a single file of detected [`metadata::MetadataFileKind`].
 *
 * # Fields
 * - `kind`: detected [`metadata::MetadataFileKind`] governing all 5 Block auditors.
 * - `metadata`: Block 1 Metadata Vault assessment.
 * - `opening`: Block 2 Opening Block assessment.
 * - `body`: Block 3 Body Block assessment.
 * - `audit`: Block 4 Audit Block assessment.
 * - `closing`: Block 5 Closing Block assessment.
 *
 * # Invariants
 * `is_passing()` requires zero `Misaligned` tiers across Blocks `1..5`; `is_all_standard()`
 * requires `+1:STANDARD` with zero gaps on every Block.
 *
 * # Four-Grain Evaluation
 * Enables uniform grading across Option A closed-wall code/Shell, pure commentless RFC-8259
 * JSON, inside-root `100`-col open-border JSONC/Markdown/AsciiDoc, and non-templated `Generic`
 * files (e.g. `.gitignore`).
 *
 * # Diagnostic & DAR Codes
 * Each failing Block appends its own `[E-META-0101..E-CLOS-0505]` DAR tickets to `CheckReport`.
 */                                                                                                                  // | || [O.4] DOC_EVL   ||
#[derive(Debug, Clone)]                                                                                              // | || [O.4] EVL_DRV   ||
pub struct FrameworkEvaluation {                                                                                     // | || [O.4] EVL_DEF   ||
    /**
     * Detected or explicit file format kind driving all 5 Block auditors.
     */                                                                                                              // | || [O.4] EVL_D0    ||
    pub kind: metadata::MetadataFileKind,                                                                            // | || [O.4] EVL_F0    ||
    /**
     * Block 1 Metadata Vault assessment (`M.0..M.9`, tags, dates, ALGO-02 V2 seal).
     */                                                                                                              // | || [O.4] EVL_D1    ||
    pub metadata: metadata::MetadataAssessment,                                                                      // | || [O.4] EVL_F1    ||
    /**
     * Block 2 Opening Block assessment (`O.0..O.6`, axioms, firewall & `@intake_posture`).
     */                                                                                                              // | || [O.4] EVL_D2    ||
    pub opening: opening::OpeningAssessment,                                                                         // | || [O.4] EVL_F2    ||
    /**
     * Block 3 Body Block assessment (`B.0..B.N`, DOC triad, DAG & `@body_contract`).
     */                                                                                                              // | || [O.4] EVL_D3    ||
    pub body: body::BodyAssessment,                                                                                  // | || [O.4] EVL_F3    ||
    /**
     * Block 4 Audit Block assessment (`A.0..A.6`, 4x4 proofs, Proof Sheet & DAR map).
     */                                                                                                              // | || [O.4] EVL_D4    ||
    pub audit: audit::AuditAssessment,                                                                               // | || [O.4] EVL_F4    ||
    /**
     * Block 5 Closing Block assessment (`C.0..C.5`, T4 switches, Commit Law & 3rd key).
     */                                                                                                              // | || [O.4] EVL_D5    ||
    pub closing: closing::ClosingAssessment,                                                                         // | || [O.4] EVL_F5    ||
}                                                                                                                    // | || [O.4] EVL_END   ||
/**
 * Quad-state T4 outcome for the Rung-6 Framework capstone hub (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: all 5 capsules (`0x1F`) certified -> Rung-6 baton `0x0040` released.
 * - `Await (0)`: partial capsule mask resting calmly.
 * - `Rollback (-1)`: zero active capsules caught.
 * - `Halt (-2)`: broken lower seal, zero expected mask, or self-audit/registry halt.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte scalar matching Track 0 T4 ordering (`1, 0, -1, -2`).
 *
 * # Invariants
 * Only `Proceed (+1)` satisfies `can_commit_framework_hub` for `0x1F -> 0x0040` release.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)` -> `[Tryte5 246/0xF6 Proceed]` (`CLEAR`).
 * - `Await (0)` -> `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 * - `Rollback (-1)` -> `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`.
 * - `Halt (-2)` -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]` /
 *   `[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FrameworkHubStatus {                                                                                        // | || [O.4] ST_DEF    ||
    /**
     * All 5 Block capsules certified cleanly (`0x1F -> 0x0040`, `+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Partial capsule rollup resting cleanly (`0:AWAIT`, `E-FRWK-0703`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Zero active Block capsules caught (`-1:ROLLBACK`, `E-FRWK-0702`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Zero expected mask, lower seal break, or registry/audit halt (`NULL:HALT`, `E-FRWK-0701`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Rung-6 Framework Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `active_mask`: active 5-capsule bitmask earned across `metadata..closing` (`0x00..=0x1F`).
 * - `expected_mask`: expected full 5-capsule bitmask (`FRAMEWORK_FULL_MASK = 0x1F`).
 * - `macro_cpi`: Macro CPI- ground clarity (`+1` clear, `-2` trip).
 * - `micro_si`: Micro -SI capstone verdict (`+1/0/-1/-2`).
 * - `capsule_count`: registered 5-Block capsule count (`5`).
 * - `reserved`: explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * `can_commit_framework_hub` requires `expected_mask == 0x1F`, zero missing bits,
 * `macro_cpi > 0`, `micro_si == +1`, and `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_framework_diag_tag` onto `"E-FRWK-0701"`, `"E-FRWK-0702"`,
 * `"E-FRWK-0703"`, or `"CLEAR"`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FrameworkHubFlightCard {                                                                                  // | || [O.4] FC_DEF    ||
    /**
     * Active 5-capsule bitmask earned across `metadata..closing` (`0x00..=0x1F`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /**
     * Expected full 5-capsule bitmask (`FRAMEWORK_FULL_MASK = 0x1F`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Count of registered 5-Block capsules (`5`).
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub capsule_count: u8,                                                                                           // | || [POD] CAPS      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-6 Framework Proof Sheet POD synthesized in `A.5`.
 *
 * # Fields
 * - `earned_baton`: packs `FRAMEWORK_BATON_BIT` (`0x0040`) in high 16 bits when valid, else `0`.
 * - `criteria_mask`: 4-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass).
 * - `escalation_code`: DAR subcode (`0` clear, `701` halt, `702` empty, `703` partial, `704` reg).
 * - `sec1_verify..sec4_emerge`: per-section T4 verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`: monotone meet-semilattice rollups.
 * - `reserved`: explicit zero tail byte (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * Evaluates all 5 capsule Proof Sheets once (`1x`); `earned_baton` is non-zero strictly when
 * `validity > 0` and `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 701`: `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 * - `escalation_code == 702`: `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`.
 * - `escalation_code == 703`: `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 * - `escalation_code == 704`: `[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FrameworkHubProofSheet {                                                                                  // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`FRAMEWORK_BATON_BIT = 0x0040` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `701` halt, `702` empty, `703` partial, `704` reg).
     */                                                                                                              // | || [O.4] PS_D3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers & downward seal verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 five-capsule Proof Sheet 1x rollup verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 mask evaluator verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_D8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_D9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_D10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_D11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Brings all 5 Block inspectors into one friendly entrance for every workspace file.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Evaluates any file's 5 Blocks in one call (`evaluate_framework_content_*` /      : || [O.5] INTERMED  ||
// ||   :   `audit_framework_file_with_rules`), routing `.sh`, `.json`, `.jsonc` & non-templated `Generic` cleanly.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6 capstone `rust_mod_hub` interlocking downward on Rungs `1..5`    : || [O.5] ENGINE    ||
// ||   :   (`0x003F`) and synthesizing `0x1F` (5 capsules) into Rung-6 Baton `0x0040` (`0x007F` cumulative mask).      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | role=mod_orchestrator | zero_deps=true | zero_unsafe=true        : || [O.6] POSTURE   ||
// ||   : @intake_posture+ zero_heap=false | repr_c=true | no_leak=true | audience=tri | schema_tier=standard           : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ subsections=4 | groups=4                                                                     : || [O.6] POST_3    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Unified 5-Block Evaluator & Mask Rollup   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] 5-Block Eval API | [B.2] Mask Rollup | [B.3] Status & Gate | [B.4] WHY/Contr.   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Capstone Map (class=rust_body.mod_hub | B.1..B.3 -> B.4 | BODY --> AUDIT) ]-----------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Unified 5-Block API: `FrameworkEvaluation`, kind detector, content & file 5-Block audit.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Active Mask Rollup : `framework_active_mask` probing 5 capsule readiness gates (`0x1F`).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status & Triad Gate: `framework_eval_status` & `framework_triad_gate` (`0x1F -> 0x0040`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Unified Four-Grain 5-Block Evaluation Surface | Z=0 EVAL ]------------------------------------+ || [B.1] EVAL_API  ||
// || | DOC: WHAT - Classifies paths into 16 `MetadataFileKind`s and evaluates Blocks `1..5` in one unified pass.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers and non-templated `Generic` files one clean 5-Block health check across all 4 grains. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `detect_framework_file_kind`, `evaluate_framework_content_with_rules` & `audit_framework_file_*`.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `FrameworkEvaluation` Predicates, Kind Detector & Unified Evaluators ([MIN/REQ]) ]----------------- | || [B.1.1] UNIFIED ||
// || | - - [ Group B.1.1.a: `is_passing`, `is_all_standard`, `detect_framework_file_kind` & 5-Block Auditors ] - - -   | || [GRP] B.1.1.a   ||
impl FrameworkEvaluation {                                                                                           // | || [B.1] IMP_FE    ||
    /**
     * Returns `true` when all five Block assessments (`metadata..closing`) passed with zero hard
     * errors (`Standard`, `Minimal`, or `AlignedOutdated`).
     *
     * # Arguments
     * - `&self`: Reference to the unified [`FrameworkEvaluation`].
     *
     * # Returns
     * `true` iff every Block `1..5` assessment is in a passing non-`Misaligned` tier.
     *
     * # Panics & Invariants
     * Never panics (`const fn`, zero heap); pure conjunction over all five Block tiers.
     *
     * # Diagnostic & DAR Codes
     * - `true` -> `[Tryte5 246/0xF6 Proceed]` or `[Tryte5 245/0xF5 Await]`.
     * - `false` -> one or more Block `1..5` `DIAG_*` hard errors emitted (`NULL:ERROR`).
     */                                                                                                              // | || [B.1] DOC_PS    ||
    #[must_use]                                                                                                      // | || [B.1] MU_PS     ||
    pub const fn is_passing(&self) -> bool {                                                                         // | || [B.1] FN_PS     ||
        self.metadata.is_passing_tier()                                                                              // | || [B.1] PS_1      ||
            && self.opening.is_passing_tier()                                                                        // | || [B.1] PS_2      ||
            && self.body.is_passing_tier()                                                                           // | || [B.1] PS_3      ||
            && self.audit.is_passing_tier()                                                                          // | || [B.1] PS_4      ||
            && self.closing.is_passing_tier()                                                                      // ==| || [B.1] PS_5      ||
    }                                                                                                                // | || [B.1] FN_PSE    ||
    /**
     * Returns `true` strictly when every Block (`1..5`) reached `+1:STANDARD` with zero upgrade
     * debt gaps.
     *
     * # Arguments
     * - `&self`: Reference to the unified [`FrameworkEvaluation`].
     *
     * # Returns
     * `true` iff all five Block assessments (`metadata..closing`) achieved `+1:STANDARD`.
     *
     * # Panics & Invariants
     * Never panics; zero heap allocation; stricter than [`FrameworkEvaluation::is_passing`].
     *
     * # Diagnostic & DAR Codes
     * - `true` -> full `5/5 +1:STANDARD` closure (`[Tryte5 246/0xF6 Proceed]`).
     * - `false` -> upgrade debt (`[Tryte5 245/0xF5 Await]`) or hard error (`NULL:ERROR`).
     */                                                                                                              // | || [B.1] DOC_AS    ||
    #[must_use]                                                                                                      // | || [B.1] MU_AS     ||
    pub fn is_all_standard(&self) -> bool {                                                                          // | || [B.1] FN_AS     ||
        self.metadata.is_standard()                                                                                  // | || [B.1] AS_1      ||
            && self.opening.is_standard()                                                                            // | || [B.1] AS_2      ||
            && self.body.is_standard()                                                                               // | || [B.1] AS_3      ||
            && self.audit.is_standard()                                                                              // | || [B.1] AS_4      ||
            && self.closing.is_standard()                                                                          // ==| || [B.1] AS_5      ||
    }                                                                                                                // | || [B.1] FN_ASE    ||
}                                                                                                                    // | || [B.1] IMP_FEE   ||
/**
 * Classifies any filesystem path into its canonical [`metadata::MetadataFileKind`] across all
 * 16 supported file kinds (`Adoc..Generic`), routing unknown/non-templated files (such as
 * `.gitignore`) cleanly to [`metadata::MetadataFileKind::Generic`].
 *
 * # Arguments
 * - `path`: Filesystem path whose filename and extension determine the file kind.
 *
 * # Returns
 * The resolved [`metadata::MetadataFileKind`] variant (always total; falls back to `Generic`).
 *
 * # Panics & Invariants
 * Never panics; performs pure path-name inspection with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * Non-emitting classifier feeding Blocks `1..5` (`[Tryte5 246/0xF6 Proceed]`).
 */                                                                                                                  // | || [B.1] DOC_DK    ||
#[must_use]                                                                                                          // | || [B.1] MU_DK     ||
pub fn detect_framework_file_kind(path: &Path) -> metadata::MetadataFileKind {                                       // | || [B.1] FN_DK     ||
    metadata::MetadataFileKind::from_path(path)                                                                    // ==| || [B.1] DK_RET    ||
}                                                                                                                    // | || [B.1] FN_DKE    ||
/**
 * Evaluates all five Universal 5-Block capsules (`metadata`, `opening`, `body`, `audit`,
 * `closing`) sequentially over in-memory `text`, appending localized `[B<n>:<room>]` DAR tickets
 * and tier summaries cleanly onto `report`.
 *
 * # Arguments
 * - `path`: Target file path used for kind-aware checks and diagnostic attribution.
 * - `text`: Full UTF-8 source or document text to evaluate across Blocks `1..5`.
 * - `kind`: Pre-classified [`metadata::MetadataFileKind`] governing four-grain rules.
 * - `rules`: Active [`RuleSet`] configuration governing all five capsules.
 * - `report`: Mutable [`CheckReport`] collecting DAR issues and Block `1..5` tier tallies.
 *
 * # Returns
 * A [`FrameworkEvaluation`] bundling `kind` and all five per-Block assessments.
 *
 * # Panics & Invariants
 * Never panics; evaluates Blocks strictly in `1 -> 2 -> 3 -> 4 -> 5` order without mutation of
 * `text` or disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - Block 1: `DIAG_META_0101..0105` | Block 2: `DIAG_OPEN_0201..0205`.
 * - Block 3: `DIAG_BODY_0301..0305` | Block 4: `DIAG_AUDT_0401..0405`.
 * - Block 5: `DIAG_CLOS_0501..0505`.
 */                                                                                                                  // | || [B.1] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.1] MU_EV     ||
pub fn evaluate_framework_content_with_rules(                                                                        // | || [B.1] FN_EV0    ||
    path: &Path, text: &str, kind: metadata::MetadataFileKind,                                                       // | || [B.1] FN_EV1    ||
    rules: &RuleSet, report: &mut CheckReport,                                                                       // | || [B.1] FN_EV1B   ||
) -> FrameworkEvaluation {                                                                                           // | || [B.1] FN_EV2    ||
    let meta = metadata::audit_metadata_with_rules(path, text, kind, rules, report);                                 // | || [B.1] EV_B1     ||
    let open = opening::audit_opening_with_rules(path, text, kind, rules, report);                                   // | || [B.1] EV_B2     ||
    let bdy = body::audit_body_with_rules(path, text, kind, rules, report);                                          // | || [B.1] EV_B3     ||
    let aud = audit::audit_audit_with_rules(path, text, kind, rules, report);                                        // | || [B.1] EV_B4     ||
    let cls = closing::audit_closing_with_rules(path, text, kind, rules, report);                                    // | || [B.1] EV_B5     ||
    FrameworkEvaluation { kind, metadata: meta, opening: open, body: bdy, audit: aud, closing: cls }               // ==| || [B.1] EV_RET    ||
}                                                                                                                    // | || [B.1] FN_EVE    ||
/**
 * Reads `path` from disk, classifies its [`metadata::MetadataFileKind`] via
 * [`detect_framework_file_kind`], and evaluates all five Universal 5-Block capsules cleanly.
 *
 * # Arguments
 * - `path`: Filesystem path of the target file to read and evaluate.
 * - `rules`: Active [`RuleSet`] governing all five Block capsules.
 * - `report`: Mutable [`CheckReport`] collecting DAR tickets and per-Block tier counts.
 *
 * # Returns
 * `Ok(FrameworkEvaluation)` after evaluating Blocks `1..5` over the file contents.
 *
 * # Errors
 * Propagates any [`std::io::Error`] encountered while reading `path` as UTF-8 text.
 *
 * # Panics & Invariants
 * Never panics; read-only filesystem operation that never mutates `path`.
 *
 * # Diagnostic & DAR Codes
 * On `Ok`, delegates localized `[B<n>:<room>]` emission across `DIAG_META_0101..DIAG_CLOS_0505`.
 */                                                                                                                  // | || [B.1] DOC_AF    ||
pub fn audit_framework_file_with_rules(                                                                              // | || [B.1] FN_AF0    ||
    path: &Path, rules: &RuleSet, report: &mut CheckReport,                                                          // | || [B.1] FN_AF1    ||
) -> std::io::Result<FrameworkEvaluation> {                                                                          // | || [B.1] FN_AF2    ||
    let text = std::fs::read_to_string(path)?;                                                                       // | || [B.1] AF_RD     ||
    let kind = detect_framework_file_kind(path);                                                                     // | || [B.1] AF_KD     ||
    Ok(evaluate_framework_content_with_rules(path, &text, kind, rules, report))                                    // ==| || [B.1] AF_RET    ||
}                                                                                                                    // | || [B.1] FN_AFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Five-Capsule Readiness Mask Rollup | Z=0 ROLLUP ]-------------------------------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Probes all 5 capsule readiness gates (`metadata..closing`) into a 5-bit mask (`0x00..=0x1F`).       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints which exact Block capsule failed readiness in O(1) without redundant full sweeps.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Bitwise OR over `0x01 | 0x02 | 0x04 | 0x08 | 0x10 == 0x1F`.                                         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Five-Capsule Readiness Mask Aggregator ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] MASK    ||
// || | - - [ Group B.2.1.a: `framework_active_mask` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Computes the live 5-bit readiness mask (`0x00..=0x1F`) across `metadata..closing`.
 *
 * # Arguments
 * Takes no arguments; probes each of the five Block capsule readiness functions once.
 *
 * # Returns
 * Bitmask (`0x00..=0x1F`) setting `0x01` (`metadata`), `0x02` (`opening`), `0x04` (`body`),
 * `0x08` (`audit`), and `0x10` (`closing`) for each capsule passing self-audit.
 *
 * # Panics & Invariants
 * Never panics; strictly bounded to `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Diagnostic & DAR Codes
 * - `0x1F` -> all five capsules ready (`[Tryte5 246/0xF6 Proceed]`).
 * - Any cleared bit (`FRAMEWORK_FULL_MASK & !mask`) maps cleanly to its failing Block capsule
 *   under `[E-FRWK-0703 | Tryte5 245/0xF5 Await]` (`0x00` ->
 *   `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`).
 */                                                                                                                  // | || [B.2] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.2] MU_AM     ||
pub fn framework_active_mask() -> u32 {                                                                              // | || [B.2] FN_AM     ||
    let mut mask: u32 = 0;                                                                                           // | || [B.2] AM_0      ||
    if metadata::is_metadata_auditor_ready() { mask |= FRAMEWORK_BIT_METADATA; }                                     // | || [B.2] AM_1      ||
    if opening::is_opening_auditor_ready() { mask |= FRAMEWORK_BIT_OPENING; }                                        // | || [B.2] AM_2      ||
    if body::is_body_auditor_ready() { mask |= FRAMEWORK_BIT_BODY; }                                                 // | || [B.2] AM_3      ||
    if audit::is_audit_auditor_ready() { mask |= FRAMEWORK_BIT_AUDIT; }                                              // | || [B.2] AM_4      ||
    if closing::is_closing_auditor_ready() { mask |= FRAMEWORK_BIT_CLOSING; }                                        // | || [B.2] AM_5      ||
    mask                                                                                                           // ==| || [B.2] AM_RET    ||
}                                                                                                                    // | || [B.2] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Hub Status Evaluator & Triad Gate | Z=0 GATE ]--------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates `(active_mask, expected_mask)` into `FrameworkHubStatus` (`const fn`) and guards seals.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `framework_proof_sheet` and Block 5 `can_commit_framework_hub` T4 determinism.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `expected == 0` -> `Halt`, `active == 0` -> `Rollback`, complete -> `Proceed`, partial -> `Await`.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `framework_eval_status` & `framework_triad_gate` ([MIN/REQ]) ]------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Capstone Status & Downward Rungs 1..5 + 5-Capsule Triad Interlock ] - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates a live 5-capsule bitmask against `expected_mask` into [`FrameworkHubStatus`].
 *
 * # Arguments
 * - `active_mask`: Live 5-bit readiness bitmask from [`framework_active_mask`].
 * - `expected_mask`: Required non-zero bitmask (normally `FRAMEWORK_FULL_MASK = 0x1F`).
 *
 * # Returns
 * [`FrameworkHubStatus::Halt`], [`FrameworkHubStatus::Rollback`], [`FrameworkHubStatus::Proceed`],
 * or [`FrameworkHubStatus::Await`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks `expected_mask == 0` Halt trap first.
 *
 * # Diagnostic & DAR Codes
 * - `expected_mask == 0` -> `Halt` (`[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`).
 * - `active_mask == 0` -> `Rollback` (`[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`).
 * - `(active_mask & expected_mask) == expected_mask` -> `Proceed` (`[Tryte5 246/0xF6 Proceed]`).
 * - Partial non-zero subset -> `Await` (`[E-FRWK-0703 | Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.3] DOC_ES    ||
#[must_use]                                                                                                          // | || [B.3] MU_ES     ||
pub const fn framework_eval_status(active_mask: u32, expected_mask: u32) -> FrameworkHubStatus {                     // | || [B.3] FN_ES     ||
    if expected_mask == 0 { return FrameworkHubStatus::Halt; }                                                       // | || [B.3] ES_H      ||
    if active_mask == 0 { return FrameworkHubStatus::Rollback; }                                                     // | || [B.3] ES_R      ||
    if (active_mask & expected_mask) == expected_mask { FrameworkHubStatus::Proceed }                                // | || [B.3] ES_PA0    ||
    else { FrameworkHubStatus::Await }                                                                             // ==| || [B.3] ES_PA1    ||
}                                                                                                                    // | || [B.3] FN_ESE    ||
/**
 * Capstone triad gate verifying all Rungs `1..5` (`0x003F`) and 5-capsule seals plus
 * [`framework_active_mask`].
 *
 * # Arguments
 * - `expected_mask`: Required 5-capsule bitmask (normally `FRAMEWORK_FULL_MASK = 0x1F`).
 *
 * # Returns
 * [`FrameworkHubStatus::Halt`] if any downward seal (`ERROR_SEALED..CLOSING_SEALED`) is not `1`
 * or `expected_mask == 0`; otherwise the [`framework_eval_status`] projection of
 * [`framework_active_mask`].
 *
 * # Panics & Invariants
 * Never panics; guards all ten downward Rung `1..6E` joint baton pins before evaluating capsules.
 *
 * # Diagnostic & DAR Codes
 * - Broken seal or zero mask -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 * - Zero active capsules -> `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`.
 * - Partial active capsules -> `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 * - Full `0x1F` closure -> `[Tryte5 246/0xF6 Proceed]`.
 */                                                                                                                  // | || [B.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [B.3] MU_TG     ||
pub fn framework_triad_gate(expected_mask: u32) -> FrameworkHubStatus {                                              // | || [B.3] FN_TG     ||
    if ERROR_SEALED != 1 || COMMON_SEALED != 1 || CORE_SEALED != 1                                                   // | || [B.3] TG_0      ||
        || RULES_SEALED != 1 || SCRIPTURE_SEALED != 1                                                                // | || [B.3] TG_0B     ||
        || metadata::METADATA_SEALED != 1 || opening::OPENING_SEALED != 1 || body::BODY_SEALED != 1                  // | || [B.3] TG_1      ||
        || audit::AUDIT_SEALED != 1 || closing::CLOSING_SEALED != 1                                                  // | || [B.3] TG_2      ||
    { return FrameworkHubStatus::Halt; }                                                                             // | || [B.3] TG_H      ||
    framework_eval_status(framework_active_mask(), expected_mask)                                                  // ==| || [B.3] TG_RET    ||
}                                                                                                                    // | || [B.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Evaluates any workspace file across all 5 Blocks with one honest, easy-to-read pass.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `detect_framework_file_kind`, `evaluate_framework_content_with_rules` &  : || [B.4] INTERMED  ||
// ||   :   `audit_framework_file_with_rules` alongside O(1) `framework_active_mask` (`0x1F`) & `framework_eval_status`.: || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6 capstone `rust_body.mod_hub` (`role=mod_orchestrator`,           : || [B.4] ENGINE    ||
// ||   :   `no_leak=true`) strictly downward over Rungs `1..5` (`0x003F`) and all 5 Block capsules (`0x1F -> 0x0040`). : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | role=mod_orchestrator | subsystems=3  : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_deps=true | zero_unsafe=true | zero_heap=false | no_leak=true | audience=tri             : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Framework Capstone Proof & Audit    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.mod_hub | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]----------------+ || [A.0] INDEX     ||
// || | - [class] rust_audit.mod_hub : Rung-6 capstone calipers, 5-capsule rollup & 16B Proof Sheet (`0x0040`).         | || [A.0] CLASS     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, `0x1F`, `0x0040`, `0x007F` & Rungs `1..6E` seals. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [STD]     Self-Audit Probe : `framework_self_audit` cascading `metadata..closing` + unique.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     DAR Table & Laws : Quad-state `framework_triad_gate` mapping (`+1/0/-1/NULL`).     | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` tests for `0x1F -> 0x0040` & 5-Block eval.       | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `framework_proof_sheet` rolling 5 capsules 1x (`0x0040`).       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time Capstone ABI & Five-Capsule Calipers | Z=0 STATIC ]------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, `0x1F`, `0x0040`, `0x007F`, 4 `DIAG_FRWK_HUB_*` & all lower-rung seals.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Rung-6 capstone cannot compile if any Rung `1..5` or Block `1..5` capsule regresses.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` plus `pub const fn framework_hub_static_proof() -> bool`.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Size, Mask, Diagnostic & Seal Calipers ([MIN/REQ]) ]---------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: POD Size, `0x1F -> 0x0040 / 0x007F` & Rungs 1..6E Interlocks ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<FrameworkHubFlightCard>() == 12);                                         // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<FrameworkHubFlightCard>() == 4);                                         // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<FrameworkHubProofSheet>() == 16);                                         // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<FrameworkHubProofSheet>() == 4);                                         // | || [A.1] AL_PS     ||
const _: () = assert!(FRAMEWORK_HUB_REV == 5 && FRAMEWORK_BATON_BIT == 0x0040);                                      // | || [A.1] PIN_BTN   ||
const _: () = assert!(FRAMEWORK_FULL_MASK == 0x1F && FRAMEWORK_CUMULATIVE_MASK == 0x007F);                           // | || [A.1] PIN_MSK   ||
const _: () = assert!(ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1);                                  // | || [A.1] PIN_R13   ||
const _: () = assert!(RULES_SEALED == 1 && SCRIPTURE_SEALED == 1);                                                   // | || [A.1] PIN_R45   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_B13A  ||
    metadata::METADATA_SEALED == 1 && opening::OPENING_SEALED == 1 && body::BODY_SEALED == 1                         // | || [A.1] PIN_B13   ||
);                                                                                                                   // | || [A.1] PIN_B13B  ||
const _: () = assert!(audit::AUDIT_SEALED == 1 && closing::CLOSING_SEALED == 1);                                     // | || [A.1] PIN_B45   ||
const _: () = assert!(FRAMEWORK_AUDITORS.len() == 5 && FRAMEWORK_PUBLIC_SUBMODULES.len() == 5);                      // | || [A.1] PIN_SUB   ||
const _: () = assert!(DIAG_FRWK_HUB_HALT.subcode == 701 && DIAG_FRWK_HUB_EMPTY.subcode == 702);                      // | || [A.1] PIN_D12   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D34A  ||
    DIAG_FRWK_HUB_PARTIAL.subcode == 703 && DIAG_FRWK_HUB_REGISTRY.subcode == 704                                    // | || [A.1] PIN_D34   ||
);                                                                                                                   // | || [A.1] PIN_D34B  ||
/**
 * Compile-time `const` proof certifying Rung-6 capstone ABI sizes, `0x1F -> 0x0040 / 0x007F`
 * baton masks, all 4 `DIAG_FRWK_HUB_0701..0704` codes, and Rungs `1..6E` downward seals.
 *
 * # Arguments
 * Takes no arguments; evaluates compile-time POD, mask, diagnostic, and seal constants only.
 *
 * # Returns
 * `true` when `FrameworkHubFlightCard` (`12` B), `FrameworkHubProofSheet` (`16` B),
 * `FRAMEWORK_HUB_REV` (`5`), `0x0040`/`0x1F`/`0x007F`, `FRAMEWORK_HUB_DIAG_COUNT == 4`, and all
 * ten downward seals (`ERROR_SEALED..CLOSING_SEALED`) hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap). Any mismatch trips Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - All pins verified -> `[Tryte5 246/0xF6 Proceed]`.
 * - Any pin broken -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn framework_hub_static_proof() -> bool {                                                                  // | || [A.1] FN_SP     ||
    core::mem::size_of::<FrameworkHubFlightCard>() == 12                                                             // | || [A.1] SP_FC     ||
        && core::mem::size_of::<FrameworkHubProofSheet>() == 16                                                      // | || [A.1] SP_PS     ||
        && FRAMEWORK_HUB_REV == 5                                                                                    // | || [A.1] SP_REV    ||
        && FRAMEWORK_BATON_BIT == 0x0040                                                                             // | || [A.1] SP_BTN    ||
        && FRAMEWORK_FULL_MASK == 0x1F                                                                               // | || [A.1] SP_MSK    ||
        && FRAMEWORK_CUMULATIVE_MASK == 0x007F                                                                       // | || [A.1] SP_CUM    ||
        && FRAMEWORK_HUB_DIAG_COUNT == 4                                                                             // | || [A.1] SP_CNT    ||
        && ERROR_SEALED == 1 && COMMON_SEALED == 1 && CORE_SEALED == 1 && RULES_SEALED == 1                          // | || [A.1] SP_R14    ||
        && SCRIPTURE_SEALED == 1 && metadata::METADATA_SEALED == 1 && opening::OPENING_SEALED == 1                   // | || [A.1] SP_R5B2   ||
        && body::BODY_SEALED == 1 && audit::AUDIT_SEALED == 1 && closing::CLOSING_SEALED == 1                      // ==| || [A.1] SP_B35    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Five-Capsule Capstone Self-Audit | Z=0 VALIDATE ]---------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies unique 5-auditor roster and cascades self-audits across `metadata..closing`.               | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves public `framework_self_audit()` entrypoint while delegating live checks downward cleanly. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-I/O fail-fast cascade checking calipers, ID uniqueness, and all 5 capsule self-audits.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Five-Capsule Cascading Self-Audit (`framework_self_audit`) ([MIN/REQ]) ]--------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `framework_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Cascades self-audit checks across static calipers, [`FRAMEWORK_AUDITORS`] uniqueness, and all
 * five Universal 5-Block capsule hubs (`metadata`, `opening`, `body`, `audit`, `closing`).
 *
 * # Arguments
 * Takes no arguments; runs deterministic zero-I/O checks across all five capsules in `1..5` order.
 *
 * # Returns
 * `Ok(())` when static calipers, roster uniqueness, and all five capsule self-audits pass.
 *
 * # Errors
 * Returns `Err("E-FRWK-0701")` on caliper failure, `Err("E-FRWK-0704")` on empty or duplicate
 * auditor roster IDs, or the first failing capsule's error tag (`E-META-0106..E-CLOS-0506`).
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O and non-destructive across all five downward hubs.
 *
 * # Diagnostic & DAR Codes
 * - Full cascade green -> `[Tryte5 246/0xF6 Proceed]`.
 * - Caliper failure -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 * - Roster drift -> `[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn framework_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if !framework_hub_static_proof() { return Err("E-FRWK-0701"); }                                                  // | || [A.2] SA_SP     ||
    for (i, a) in FRAMEWORK_AUDITORS.iter().enumerate() {                                                            // | || [A.2] SA_L0     ||
        if a.is_empty() { return Err("E-FRWK-0704"); }                                                               // | || [A.2] SA_EMP    ||
        for b in FRAMEWORK_AUDITORS.iter().skip(i + 1) {                                                             // | || [A.2] SA_L1     ||
            if a == b { return Err("E-FRWK-0704"); }                                                                 // | || [A.2] SA_DUP    ||
        }                                                                                                            // | || [A.2] SA_L1E    ||
    }                                                                                                                // | || [A.2] SA_L0E    ||
    metadata::metadata_self_audit()?;                                                                                // | || [A.2] SA_B1     ||
    opening::opening_self_audit()?;                                                                                  // | || [A.2] SA_B2     ||
    body::body_self_audit()?;                                                                                        // | || [A.2] SA_B3     ||
    audit::audit_self_audit()?;                                                                                      // | || [A.2] SA_B4     ||
    closing::closing_self_audit()                                                                                  // ==| || [A.2] SA_B5     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Capstone Triad Laws & DAR Fault Routing Table | Z=0 ASSERT ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `FrameworkHubStatus` states cleanly onto Track 0 Tryte5 sentinels & `DIAG_FRWK_HUB_*` tags.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `auditors/mod.rs` and `cli/` O(1) diagnostic triage across all 5 Block capsules.              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Static 4-row DAR table paired with `framework_triad_gate` (`B.3`) & `framework_proof_sheet` below.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Capstone Quad-State DAR Routing Table ([STD]) ]---------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: Four-Row Capstone Hub DAR Matrix ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_ROW_1 | +1:PROCEED  | Tryte5 246 (0xF6) | CLEAR       | All 5 Block capsules earn 0x1F -> Rung 6 0x0040.    | || [A.3] DAR_1     ||
// || | DAR_ROW_2 |  0:AWAIT    | Tryte5 245 (0xF5) | E-FRWK-0703 | Partial capsule mask (< 0x1F) rests calmly Await.   | || [A.3] DAR_2     ||
// || | DAR_ROW_3 | -1:ROLLBACK | Tryte5 244 (0xF4) | E-FRWK-0702 | Zero active Block capsules isolated via rollback.   | || [A.3] DAR_3     ||
// || | DAR_ROW_4 | NULL:HALT   | Tryte5 243 (0xF3) | E-FRWK-0701 | Broken seal, zero mask, or registry halts Rung 6.   | || [A.3] DAR_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline 4-Section Capstone Unit Tests | Z=0 EMERGE ]-------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs 4 inline tests certifying 5-capsule `0x1F -> 0x0040` rollup, path detection & 5-Block eval.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms end-to-end 5-Block evaluation works across Shell, JSON, JSONC & non-templated Generic.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test leakage into Block 3.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Capstone Unit Tests ([STD]) ]--------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`always_pass`): confirms all five Block capsules (`0x1F`) commit Rung-6 baton
     * `0x0040` and unified 5-Block evaluation passes on non-templated `.gitignore` (`Generic`).
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if `0x1F -> 0x0040` rollup or Generic evaluation drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[Tryte5 246/0xF6 Proceed]` baton `0x0040` commit and zero-error `Generic` pass.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_framework_hub_sec1_always_pass_five_capsules_and_generic_eval() {                                        // | || [A.4] SEC1_PASS ||
        let card = framework_flight_card();                                                                          // | || [A.4] T1_CARD   ||
        assert_eq!(framework_active_mask(), FRAMEWORK_FULL_MASK);                                                    // | || [A.4] T1_MASK   ||
        assert_eq!(project_framework_hub_rail(&card), "CLEAR:PROCEED");                                              // | || [A.4] T1_RAIL   ||
        assert_eq!(project_framework_missing_mask(&card), 0);                                                        // | || [A.4] T1_MISS   ||
        assert_eq!(commit_framework_rung_baton(&card), Ok(FRAMEWORK_BATON_BIT));                                     // | || [A.4] T1_CMT    ||
        let gtx = concat!("# BLOCK 1: META\n# BLOCK 2: OPEN\n# BLOCK 3: BODY\n",                                     // | || [A.4] T1_GENA   ||
            "target/\n# BLOCK 4: AUDIT\n# BLOCK 5: CLOSE\n");                                                        // | || [A.4] T1_GENB   ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T1_RP     ||
        let ev = evaluate_framework_content_with_rules(                                                              // | || [A.4] T1_EV0    ||
            Path::new(".gitignore"), gtx, detect_framework_file_kind(Path::new(".gitignore")),                       // | || [A.4] T1_EV1    ||
            &RuleSet::default(), &mut rep,                                                                           // | || [A.4] T1_EV2    ||
        );                                                                                                           // | || [A.4] T1_EV3    ||
        assert_eq!(ev.kind, metadata::MetadataFileKind::Generic);                                                    // | || [A.4] T1_KD     ||
        assert!(ev.is_passing() && rep.error_count() == 0);                                                          // | || [A.4] T1_OK     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`never_fail`): verifies zero active capsules route to `Rollback`, zero expected mask
     * routes to `Halt`, and partial `0x03` cards compute missing `0x1C` and refuse commit.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if Halt, Rollback, missing-mask `0x1C`, or `E-FRWK-0703` drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`, `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`,
     * and `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_framework_hub_sec2_never_fail_guards_and_fault_cards() {                                                 // | || [A.4] SEC2_FAIL ||
        assert_eq!(framework_eval_status(0, FRAMEWORK_FULL_MASK), FrameworkHubStatus::Rollback);                     // | || [A.4] T2_RB     ||
        assert_eq!(framework_triad_gate(0), FrameworkHubStatus::Halt);                                               // | || [A.4] T2_HALT   ||
        let bad = FrameworkHubFlightCard {                                                                           // | || [A.4] T2_BAD0   ||
            active_mask: FRAMEWORK_BIT_METADATA | FRAMEWORK_BIT_OPENING,                                             // | || [A.4] T2_BAD1   ||
            expected_mask: FRAMEWORK_FULL_MASK,                                                                      // | || [A.4] T2_BAD1B  ||
            macro_cpi: 1, micro_si: FrameworkHubStatus::Await as i8, capsule_count: 5, reserved: 0,                  // | || [A.4] T2_BAD2   ||
        };                                                                                                           // | || [A.4] T2_BADE   ||
        assert_eq!(project_framework_missing_mask(&bad), 0x1C);                                                      // | || [A.4] T2_MSE    ||
        assert_eq!(commit_framework_rung_baton(&bad), Err("E-FRWK-0703"));                                           // | || [A.4] T2_NCMT   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`invariants`): certifies [`detect_framework_file_kind`] across Shell, JSON, JSONC,
     * and `.gitignore` (`Generic`), plus `FRAMEWORK_AUDITORS.len() == 5` and `0x007F` cumulative.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if path classification, roster count, or `0x007F` mask regresses.
     *
     * # Diagnostic & DAR Codes
     * Guards against roster/mask drift (`[E-FRWK-0704 | Tryte5 251/0xFB TrapParityCrc]`).
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_framework_hub_sec3_invariants_file_kind_routing_and_ids() {                                              // | || [A.4] SEC3_INV  ||
        use metadata::MetadataFileKind as K;                                                                         // | || [A.4] T3_USE    ||
        assert_eq!(detect_framework_file_kind(Path::new("run.sh")), K::Shell);                                       // | || [A.4] T3_SH     ||
        assert_eq!(detect_framework_file_kind(Path::new("cfg.json")), K::Json);                                      // | || [A.4] T3_JS     ||
        assert_eq!(                                                                                                  // | || [A.4] T3_JCA    ||
            detect_framework_file_kind(Path::new(".devcontainer/devcontainer.json")), K::Jsonc                       // | || [A.4] T3_JC     ||
        );                                                                                                           // | || [A.4] T3_JCB    ||
        assert_eq!(detect_framework_file_kind(Path::new(".gitignore")), K::Generic);                                 // | || [A.4] T3_GN     ||
        assert_eq!(FRAMEWORK_AUDITORS.len(), 5);                                                                     // | || [A.4] T3_LEN    ||
        assert_eq!(FRAMEWORK_CUMULATIVE_MASK, 0x007F);                                                               // | || [A.4] T3_CUM    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`emerge`): verifies [`framework_proof_sheet`], [`framework_self_audit`],
     * [`is_framework_auditor_ready`], and [`FRAMEWORK_MODULE_ID`] for valid (`0x1F`) and zero (`0`)
     * masks.
     *
     * # Arguments
     * Takes no arguments (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` on assertion success.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if 16B Proof Sheet validity, `0x0040` baton, zero-mask
     * refusal, or canonical `FRAMEWORK_MODULE_ID` drifts.
     *
     * # Diagnostic & DAR Codes
     * Verifies `1x` baton `0x0040` synthesis (`[Tryte5 246/0xF6 Proceed]`) and zero-mask halt
     * (`[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_framework_hub_sec4_emergence_readiness_and_proof_sheet() {                                               // | || [A.4] SEC4_EMER ||
        let ps_ok = framework_proof_sheet(FRAMEWORK_FULL_MASK);                                                      // | || [A.4] T4_PSOK   ||
        let ps_zero = framework_proof_sheet(0);                                                                      // | || [A.4] T4_PSZ    ||
        assert!(framework_self_audit().is_ok());                                                                     // | || [A.4] T4_SELF   ||
        assert!(is_framework_auditor_ready());                                                                       // | || [A.4] T4_READY  ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.soundness, 1);                                                                              // | || [A.4] T4_PSS    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.earned_baton >> 16, FRAMEWORK_BATON_BIT);                                                   // | || [A.4] T4_PSB    ||
        assert_eq!(ps_zero.earned_baton, 0);                                                                         // | || [A.4] T4_PZB    ||
        assert_eq!(FRAMEWORK_MODULE_ID, "omnicode.track7.validator.omnicheck.auditors.framework");                   // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Capstone Proof Sheet Synthesizer (1x Five-Capsule Relay) | Z=0 PROOF ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FrameworkHubProofSheet` from 5 capsule Proof Sheets once (`1x`) -> `0x0040`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Demonstrates O(1) upward earned-baton relay across Blocks `1..5` (`0x1F`) into Rung 6 (`0x0040`).   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`framework_flight_card`) & `C.4` (`can_commit_framework_hub`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Capstone Proof Sheet Synthesizer ([STD]) ]------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `framework_proof_sheet` & Rung-6 Baton `0x0040` ] - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 5 Universal Block capsule Proof Sheets once (`1x`) and synthesizes a 16B
 * [`FrameworkHubProofSheet`] releasing Rung-6 Baton `0x0040` (`0x007F` cumulative).
 *
 * # Arguments
 * - `expected_mask`: Required 5-capsule bitmask (normally `FRAMEWORK_FULL_MASK = 0x1F`).
 *
 * # Returns
 * A 16-byte [`FrameworkHubProofSheet`] carrying section verdicts, `criteria_mask`,
 * `escalation_code` (`0`, `701`, `702`, or `703`), and `earned_baton` (`0x0040 << 16` when valid
 * and `t4_verdict >= 0`).
 *
 * # Panics & Invariants
 * Never panics; invokes each downward Block capsule Proof Sheet exactly once (`1x`) with
 * `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - All 4 sections hold (`0x1F`) -> `escalation_code = 0` (`[Tryte5 246/0xF6 Proceed]`).
 * - Partial capsule rollup -> `escalation_code = 703` (`[E-FRWK-0703 | Tryte5 245/0xF5 Await]`).
 * - Zero active capsules -> `escalation_code = 702` (`[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Caliper or zero-mask halt -> `escalation_code = 701` (`[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn framework_proof_sheet(expected_mask: u32) -> FrameworkHubProofSheet {                                         // | || [A.5] FN_PS     ||
    let sec1: i8 = if framework_hub_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let m_ps = metadata::metadata_proof_sheet(metadata::METADATA_FULL_MASK);                                         // | || [A.5] PS_B1     ||
    let o_ps = opening::opening_proof_sheet(opening::OPENING_FULL_MASK);                                             // | || [A.5] PS_B2     ||
    let b_ps = body::body_proof_sheet(body::BODY_FULL_MASK);                                                         // | || [A.5] PS_B3     ||
    let a_ps = audit::audit_proof_sheet(audit::AUDIT_FULL_MASK);                                                     // | || [A.5] PS_B4     ||
    let c_ps = closing::closing_proof_sheet(closing::CLOSING_FULL_MASK);                                             // | || [A.5] PS_B5     ||
    let mut active: u32 = 0;                                                                                         // | || [A.5] PS_ACT0   ||
    if m_ps.earned_baton != 0 { active |= FRAMEWORK_BIT_METADATA; }                                                  // | || [A.5] PS_ACT1   ||
    if o_ps.earned_baton != 0 { active |= FRAMEWORK_BIT_OPENING; }                                                   // | || [A.5] PS_ACT2   ||
    if b_ps.earned_baton != 0 { active |= FRAMEWORK_BIT_BODY; }                                                      // | || [A.5] PS_ACT3   ||
    if a_ps.earned_baton != 0 { active |= FRAMEWORK_BIT_AUDIT; }                                                     // | || [A.5] PS_ACT4   ||
    if c_ps.earned_baton != 0 { active |= FRAMEWORK_BIT_CLOSING; }                                                   // | || [A.5] PS_ACT5   ||
    let sec2: i8 = if active == FRAMEWORK_FULL_MASK { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3     ||
        framework_eval_status(active, expected_mask) as i8                                                           // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3C    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 }                                                            // | || [A.5] PS_SND    ||
        else if validity == 1 && t4 == 0 { 0 } else { -1 };                                                          // | || [A.5] PS_SNDB   ||
    let esc: u16 = if validity > 0 && t4 == 1 { 0 }                                                                  // | || [A.5] PS_ESC    ||
        else if t4 == 0 { 703 } else if t4 == -1 { 702 } else { 701 };                                               // | || [A.5] PS_ESCB   ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_BT0    ||
        (FRAMEWORK_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                    // | || [A.5] PS_BT1    ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BTE    ||
    FrameworkHubProofSheet {                                                                                         // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2,                                                                      // | || [A.5] PS_L1B    ||
        sec3_triad: sec3, sec4_emerge: sec4, validity, soundness, t4_verdict: t4, reserved: 0,                       // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms all 5 universal block checks agree cleanly before Rung 6 seals its baton.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Cascades self-audits and 1x Proof Sheets across `metadata..closing` into Rung 6  : || [A.6] INTERMED  ||
// ||   :   baton `0x0040` while certifying unified 5-Block evaluation over Shell, JSON, JSONC & non-templated Generic. : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6 capstone `rust_audit.mod_hub` 4x4 DAR bench downward over Rungs  : || [A.6] ENGINE    ||
// ||   :   `1..5` (`0x003F`) synthesizing `0x1F -> 0x0040` (`0x007F` cumulative) for `auditors/mod.rs` & `build.rs`.   : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=toolchain | verify=true         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=true | t4_tripwires=true | four_sections=true | live_assertions=true                : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ proof_sheet=true | dar_table=true | non_destructive=true | zero_heap=false | no_leak=true    : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [PROTO] SYNTYNE | AUDIT --> CLOSING | Framework Capstone Hub Port         | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 INDEX ]---+ || [C.0] INDEX     ||
// || | - [class] rust_closing.mod_hub : Rung-6 capstone closing port bridging `0x1F -> 0x0040 / 0x007F` (PLAY..WIT).   | || [C.0] CLASS     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight & Ready : `framework_flight_card`, `is_framework_auditor_ready` & status.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [STD]     Missing & Rail Proj: Rail label, missing bitmask, diag tag & Tryte5 projectors.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [MIN/REQ] Hub ID & Seal      : `FRAMEWORK_MODULE_ID` & compile-time `FRAMEWORK_SEALED = 1`.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Atomic Rung-6 Gate : `can_commit_framework_hub` & `commit_framework_rung_baton`.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd Key : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Zero-Heap Capstone Flight Card & Readiness Probes | Z=0 EXEC ]---------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `FrameworkHubFlightCard` from `framework_proof_sheet` once (`1x`) & reports status. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `auditors/mod.rs` & `cli/` one zero-heap Rung-6 readiness summary (`0x1F -> 0x0040`).         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `framework_proof_sheet(FRAMEWORK_FULL_MASK)` once and maps its T4 verdict into 12B POD.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Capstone Flight Card & Readiness Probes ([MIN/REQ]) ]----------------------------------------- | || [C.1.1] PLAY_FN ||
// || | - - [ Group C.1.1.a: `framework_flight_card`, `is_framework_auditor_ready` & `framework_hub_status` ] - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte [`FrameworkHubFlightCard`] from [`framework_proof_sheet`] in one pass.
 *
 * # Arguments
 * Takes no arguments; evaluates [`framework_proof_sheet`] against `FRAMEWORK_FULL_MASK` (`0x1F`).
 *
 * # Returns
 * A fixed 12-byte [`FrameworkHubFlightCard`] packing `active_mask`, `expected_mask = 0x1F`,
 * `macro_cpi`, `micro_si`, `capsule_count = 5`, and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; invokes [`framework_proof_sheet`] once (`1x`) and falls back to
 * [`framework_active_mask`] only when Section 2 detects missing capsule bits.
 *
 * # Diagnostic & DAR Codes
 * - All 5 capsules (`0x1F`) ready -> `macro_cpi = +1`, `micro_si = +1`
 *   (`[Tryte5 246/0xF6 Proceed]`).
 * - Partial capsule rollup -> `micro_si = 0` (`[E-FRWK-0703 | Tryte5 245/0xF5 Await]`).
 * - Zero capsules ready -> `micro_si = -1` (`[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`).
 * - Self-audit or registry failure -> `macro_cpi = -2`, `micro_si = -2`
 *   (`[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn framework_flight_card() -> FrameworkHubFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = framework_proof_sheet(FRAMEWORK_FULL_MASK);                                                             // | || [C.1] FC_PS     ||
    let active_mask = if ps.sec2_validate > 0 {                                                                      // | || [C.1] FC_ACT    ||
        FRAMEWORK_FULL_MASK                                                                                          // | || [C.1] FC_ACT1   ||
    } else {                                                                                                         // | || [C.1] FC_ACT2   ||
        framework_active_mask()                                                                                      // | || [C.1] FC_ACT3   ||
    };                                                                                                               // | || [C.1] FC_ACTE   ||
    FrameworkHubFlightCard {                                                                                         // | || [C.1] FC_LIT    ||
        active_mask,                                                                                                 // | || [C.1] FC_L1     ||
        expected_mask: FRAMEWORK_FULL_MASK,                                                                          // | || [C.1] FC_L2     ||
        macro_cpi: if ps.sec1_verify > 0 && ps.sec2_validate > 0 { 1 } else { -2 },                                  // | || [C.1] FC_L3     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_L4     ||
        capsule_count: FRAMEWORK_PUBLIC_SUBMODULES.len() as u8,                                                      // | || [C.1] FC_L5     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_L6     ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when all 5 Universal Block capsules (`metadata..closing`) pass self-audit.
 *
 * # Arguments
 * Takes no arguments; delegates directly to [`framework_self_audit`].
 *
 * # Returns
 * `true` when [`framework_self_audit`] yields `Ok(())`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `false` -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_framework_auditor_ready() -> bool { framework_self_audit().is_ok() }                                     // ==| || [C.1] FN_RDY    ||
/**
 * Returns concise capstone readiness label (`"READY"` or `"UNAVAILABLE"`) for Rung-6 telemetry.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_framework_auditor_ready`].
 *
 * # Returns
 * Static ASCII status label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation for the returned string slice.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"UNAVAILABLE"` -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn framework_hub_status() -> &'static str {                                                                      // | || [C.1] FN_STS    ||
    if is_framework_auditor_ready() { "READY" } else { "UNAVAILABLE" }                                             // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Rail, Missing-Mask, Diag Tag & Tryte5 Projectors | Z=0 PROJECT ]-------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FrameworkHubFlightCard` onto Double-Rail label, missing mask, DAR tag & Tryte5 byte.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints any missing Block capsule bit (`0x01..0x10`) in O(1) without heap allocation.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, missing bits & Tryte5 bytes.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Capstone Projectors ([MIN/REQ]) ]-------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Zero-Heap Projectors ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 5 Block capsules earn 0x1F; Rung-6 baton 0x0040 / cumulative 0x007F released )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial capsule rollup holds calmly at Tryte5 245 E-FRWK-0703 )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active capsules isolated E-FRWK-0702 -> Closing <-- Audit )                    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken mask/registry E-FRWK-0701 locks Rung-6 capstone closed )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects [`FrameworkHubFlightCard`] onto its CPI-SI Double-Rail closing label.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence before Rollback, Await, Proceed.
 *
 * # Diagnostic & DAR Codes
 * - `"CLEAR:PROCEED"` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `"CLEAR:AWAIT"` -> `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 * - `"THROW:ROLLBACK"` -> `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`.
 * - `"TRIP:HALT"` -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_framework_hub_rail(card: &FrameworkHubFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] PRL_H     ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Computes the exact missing 5-Block capsule bitmask (`expected_mask & !active_mask`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * Bitmask of missing capsule bits (`0x01` B1, `0x02` B2, `0x04` B3, `0x08` B4, `0x10` B5; `0`
 * when complete).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); pure bitwise mask operation.
 *
 * # Diagnostic & DAR Codes
 * - `0` -> full `0x1F` closure (`[Tryte5 246/0xF6 Proceed]`).
 * - Non-zero -> pinpoints missing capsule bits under `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_MIS   ||
#[must_use]                                                                                                          // | || [C.2] MU_MIS    ||
pub const fn project_framework_missing_mask(card: &FrameworkHubFlightCard) -> u32 {                                  // | || [C.2] FN_MIS    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] MIS_RET   ||
}                                                                                                                    // | || [C.2] FN_MISE   ||
/**
 * Maps [`FrameworkHubFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * Static DAR tag: `"E-FRWK-0701"`, `"E-FRWK-0702"`, `"E-FRWK-0703"`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); evaluates safe-stop Halt and zero-mask precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"E-FRWK-0701"` (`[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`): capstone halt or zero mask.
 * - `"E-FRWK-0702"` (`[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`): zero active Block capsules.
 * - `"E-FRWK-0703"` (`[E-FRWK-0703 | Tryte5 245/0xF5 Await]`): partial missing capsule bits.
 * - `"CLEAR"` (`[Tryte5 246/0xF6 Proceed]`): full `0x1F` 5-capsule closure verified cleanly.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_framework_diag_tag(card: &FrameworkHubFlightCard) -> &'static str {                             // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.expected_mask == 0 || card.micro_si <= -2 { "E-FRWK-0701" }                       // | || [C.2] TAG_1     ||
    else if card.micro_si == -1 { "E-FRWK-0702" }                                                                    // | || [C.2] TAG_2     ||
    else if card.micro_si == 0 || project_framework_missing_mask(card) != 0 { "E-FRWK-0703" }                        // | || [C.2] TAG_3     ||
    else { "CLEAR" }                                                                                               // ==| || [C.2] TAG_OK    ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`FrameworkHubFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * Raw Track 0 Tryte5 byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`
 * (`Proceed`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); return value is strictly bounded in `243..=246`.
 *
 * # Diagnostic & DAR Codes
 * - `246` (`0xF6`) -> `Proceed` | `245` (`0xF5`) -> `Await` (`E-FRWK-0703`).
 * - `244` (`0xF4`) -> `Rollback` (`E-FRWK-0702`) | `243` (`0xF3`) -> `Halt` (`E-FRWK-0701`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_framework_hub_tryte5(card: &FrameworkHubFlightCard) -> u8 {                                     // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] PT5_H     ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] PT5_A     ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Capstone Identity & Compile-Time Joint Baton | Z=0 RECORD ]---------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals canonical dot-separated hub ID and `FRAMEWORK_SEALED = 1` joint baton pin (`0x0040`).         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `auditors/mod.rs`, `languages/`, `fmt/` & `build.rs` O(1) compile-time Rung-6 proof.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exports `FRAMEWORK_MODULE_ID` matching Block 1 `@id` alongside `FRAMEWORK_SEALED = 1`.              | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Capstone Identity Constant & Joint Seal ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] REC_PIN ||
// || | - - [ Group C.3.1.a: Authoritative Capstone ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `auditors::framework` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.auditors.framework"`; guaranteed non-empty and checked
 * by [`can_commit_framework_hub`] and Block 4 inline tests.
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const FRAMEWORK_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.framework";                    // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Rung-6 Framework capstone closure (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1`; asserted at compile time by `auditors/mod.rs` and Rung `7+` consumers
 * before upper-rung modules compile over Rung 6 (`0x0040`, `0x007F` cumulative).
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const FRAMEWORK_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Rung-6 Baton Commit Gate & @closing_contract | Z=0 COMMIT ]----------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_framework_hub` & `commit_framework_rung_baton`).     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-6 baton `0x0040` ONLY when all 5 capsules earn `FRAMEWORK_FULL_MASK` (`0x1F`).        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_framework_hub` checks POD pins in `const fn`; commit function returns typed `Result`.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Rung-6 Baton Releaser ([STD]) ]-------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Rung-6 Baton Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-6 baton `0x0040`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * `true` strictly when `FRAMEWORK_SEALED == 1`, `expected_mask == FRAMEWORK_FULL_MASK`,
 * `project_framework_missing_mask(card) == 0`, `macro_cpi > 0`, `micro_si == Proceed`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses partial, rollback, or halted capstone cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> Rung-6 baton `0x0040` eligible under `[Tryte5 246/0xF6 Proceed]`.
 * - `false` -> rejected under `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`,
 *   `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`, or `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_framework_hub(card: &FrameworkHubFlightCard) -> bool {                                       // | || [C.4] FN_CAN    ||
    FRAMEWORK_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !FRAMEWORK_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.expected_mask == FRAMEWORK_FULL_MASK                                                                 // | || [C.4] CAN_EXP   ||
        && project_framework_missing_mask(card) == 0                                                                 // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (FrameworkHubStatus::Proceed as i8)                                                      // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_framework_hub`] before releasing Rung-6 baton `0x0040`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`FrameworkHubFlightCard`].
 *
 * # Returns
 * `Ok(FRAMEWORK_BATON_BIT)` (`0x0040`) when [`can_commit_framework_hub`] holds.
 *
 * # Errors
 * Returns `Err("E-FRWK-0701")`, `Err("E-FRWK-0702")`, or `Err("E-FRWK-0703")` from
 * [`project_framework_diag_tag`] when Commit Law refuses baton release.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject gate with no partial release.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x0040)` -> `[Tryte5 246/0xF6 Proceed]`.
 * - `Err("E-FRWK-0703")` -> `[E-FRWK-0703 | Tryte5 245/0xF5 Await]`.
 * - `Err("E-FRWK-0702")` -> `[E-FRWK-0702 | Tryte5 244/0xF4 Rollback]`.
 * - `Err("E-FRWK-0701")` -> `[E-FRWK-0701 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_framework_rung_baton(                                                                            // | || [C.4] FN_CMT0   ||
    card: &FrameworkHubFlightCard,                                                                                   // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if !can_commit_framework_hub(card) { return Err(project_framework_diag_tag(card)); }                             // | || [C.4] CMT_CHK   ||
    Ok(FRAMEWORK_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 5 Universal Block checks stand ready for every file across the workspace. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `framework_flight_card`, `is_framework_auditor_ready`,                 : || [C.5] INTERMED  ||
// ||   :   `FRAMEWORK_SEALED = 1` & `0x0040` commit gate over `metadata..closing` + unified 5-Block evaluation API.    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6 capstone closing port bridging `0x1F` capsule batons into        : || [C.5] ENGINE    ||
// ||   :   Rung-6 Baton `0x0040` (`0x007F` cumulative) with O(1) `FRAMEWORK_SEALED == 1` & ALGO-02 V2 3rd key witness. : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 5 Block capsules pass; 0x1F -> 12B card commits Rung-6 baton 0x0040.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial 5-Block capsule rollout rests calmly at 0:AWAIT (E-FRWK-0703).     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates zero active capsules (E-FRWK-0702).: || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken mask, registry, or self-audit E-FRWK-0701 locks Rung 6 closed.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Jeremiah 23:11 (open:WEB) [C80.59[-+-0+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "for both prophet and priest are profane; yes, in my house have I found their wickedness, says Yahweh."     : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+