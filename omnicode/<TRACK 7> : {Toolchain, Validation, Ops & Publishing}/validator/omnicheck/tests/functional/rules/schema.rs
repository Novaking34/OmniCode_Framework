// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: rules::schema Leaf   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-1 functional leaf chassis & seams.   | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/functional/rules/schema.rs                                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional.rules.schema                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Leaf (`src/rules/schema.rs`)                      | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Functional Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::rules::schema`)                                 | || [M.4] SYSTEM    ||
// || | @role          Screen `RuleSet`, `RuleSource`, 24-Tag Law, `DIAG_RULE_SCHEMA_*` & `schema_proof_sheet`          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) rules schema & ruler invariants feeding `tests/functional/rules/mod.rs` (`0x01`)            | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf 0x01) | IDEAL=4 (4 sections) | MAX=16B Filter Receipt               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests: src/rules/schema.rs | converges_in: tests/functional/rules/mod.rs | uses: common          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Links exact `E-RULE-0101..0104` & `Tryte5Trunk` polarities via `crate::common` assertions.    | || [M.6] INVAR 2   ||
// || |                3. Exports 16B `func_schema_filter_receipt()` (`tier_rank = 1`, leaf bit `0x01`) for rules hub.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 20:19                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "I am the LORD your God; walk in my statutes, and keep my judgments, and do them;"                          : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web John 21:24                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "This is the disciple who testifies about these things, and wrote these things. We know that his witness    : || [Z:-1] WEB_TXT  ||
// ||   :    is true."                                                                                                  : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C86.16[--0+0]] (Ezekiel 20:19) | [C110.200[+00-+]] (John 21:24) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Typed Rev-5 rule schemas and 24-tag metadata laws anchor every ruleset check truthfully        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:17a81fa47a953c0fcc8bc826:86d5ec87959f6df53741c3a04f8fab7ad7a18ba25cf8c53e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Screens the validator's RuleSet shape at Stage 1 so required metadata tags and       : || [M.8] HUMAN     ||
// ||   :     verdict strings stay intact before parsers run.                                                           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exercises `RuleSet`, `RuleSource::describe`, `all_standard_metadata_tags`,     : || [M.8] INTERMED  ||
// ||   :     `eval_schema_status`, `DIAG_RULE_SCHEMA_*`, and `schema_proof_sheet` into a 16B filter receipt.           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-1 functional leaf (`0x01`) converging into                      : || [M.8] ENGINE    ||
// ||   :     `tests/functional/rules/mod.rs` (`0x3F -> 0x0010`) under the Clean Water Filter progression.              : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Functional rules::schema          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Schema Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional suite leaf screening `omnicheck::rules::schema`.          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `crate::common`, `omnicheck::rules` & `Tryte5Trunk`.       | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x01`, diagnostic link target `4`.                 | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncSchemaStatus`, 12B FlightCard & 16B ProofSheet.                | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Stage-1 functional screening for `omnicheck::rules::schema` (`0x01`).                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Screens `RuleSet`, `RuleSource`, 24-tag law & `E-RULE-0101..0104` ahead of Tier-2 unit isolation.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Schema Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 functional Clean Water Filter leaf screening `omnicheck::rules::schema` (`0x01`).
 *
 * # Diagnostic Codes Screened
 * - `E-RULE-0101` (`249`), `E-RULE-0102` (`255`), `E-RULE-0103` (`251`), `E-RULE-0104` (`243`)
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Rules Schema Import Firewall | Z=0 FIREWALL ]-------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `crate::common` helpers, `omnicheck::rules` schema exports & `Tryte5Trunk`.                  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps functional tests strictly external to the crate with zero private crate access.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omnicheck::rules` Public Bindings ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Filter Receipts, Schema Primitives & Tryte5 Trunk ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, assert_proof_released, assert_proof_withheld,                   // | || [O.2] USE_C1    ||
    assert_tryte5_polarity, make_filter_receipt,                                                                     // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::error::Tryte5Trunk;                                                                                   // | || [O.2] USE_T5    ||
use omnicheck::rules::schema::{                                                                                      // | || [O.2] USE_S0    ||
    DIAG_RULE_SCHEMA_BAD_RULER, DIAG_RULE_SCHEMA_EMPTY_VERDICT, DIAG_RULE_SCHEMA_SELF_AUDIT,                         // | || [O.2] USE_S1    ||
    DIAG_RULE_SCHEMA_TAG_DRIFT, SCHEMA_EXPECTED_BLOCKS, SCHEMA_EXPECTED_META_TAGS, is_rev5_schema,                   // | || [O.2] USE_S2    ||
};                                                                                                                   // | || [O.2] USE_SE    ||
use omnicheck::rules::{                                                                                              // | || [O.2] USE_R0    ||
    RuleSet, RuleSource, SCHEMA_SEALED, eval_schema_status, is_schema_ready,                                         // | || [O.2] USE_R1    ||
    schema_proof_sheet, schema_self_audit,                                                                           // | || [O.2] USE_R2    ||
};                                                                                                                 // ==| || [O.2] USE_RE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Functional Leaf Pins & Bitmask | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x01`, and explicit diagnostic link count (`4` codes screened).              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `tests/functional/rules/schema.rs` 1:1 with `src/rules/schema.rs` (`0x01`).                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests execute.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Leaf Revision, Convergence Bit & Link Quota ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Functional Schema Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-1 functional `rules::schema` leaf ABI revision pin (`Rev 5`). */                                            // | || [O.3] DOC_REV   ||
pub const FUNC_SCHEMA_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/** Convergence bit owned by `tests::functional::rules::schema` (`0x01`). */                                         // | || [O.3] DOC_BIT   ||
pub const FUNC_SCHEMA_BIT: u16 = 0x0001;                                                                           // ==| || [PIN] BIT=01    ||
/** Count of distinct `OmniDiagCode` presets verified by this leaf (`4`). */                                         // | || [O.3] DOC_LNK   ||
pub const FUNC_SCHEMA_LINK_COUNT: u16 = 4;                                                                         // ==| || [PIN] LNK=4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Functional Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncSchemaStatus`, 12B `FuncSchemaFlightCard` & 16B `FuncSchemaProofSheet` PODs.           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry across every Stage-1 functional leaf.                      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Functional Status Enum & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncSchemaStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `tests::functional::rules::schema` screening (`+1/0/-1/-2`). */                        // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncSchemaStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** All 4 functional `rules::schema` checks cleared (`+1:PROCEED`). */                                           // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Functional check resting cleanly at standby (`0:AWAIT`). */                                                  // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Rules schema screening check failed (`-1:ROLLBACK`). */                                                      // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Functional Schema Flight Card POD. */                                    // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncSchemaFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Count of static assertions pinned in Block 4 (`5`). */                                                       // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of live `#[test]` cases hosted in Block 4 (`4`). */                                                    // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail leaf verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of canonical sections (`4`). */                                                                        // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Functional Schema Proof Sheet POD. */                                    // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncSchemaProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`101..=104`). */                                                          // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live receipt verdict (`+1`, `0`, `-1`, or `-2`). */                                                // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                          // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms core RuleSet fields & 24 required metadata tags stay coherent at Stage 1.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `FUNC_SCHEMA_BIT = 0x0001`, 4 schema codes, and 12B/16B PODs before Block 3 : || [O.5] INTERMED  ||
// ||   :   builds `func_schema_filter_receipt()` for `tests/functional/rules/mod.rs`.                                  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x01`) grounding             : || [O.5] ENGINE    ||
// ||   :   `src/rules/schema.rs` and `E-RULE-0101..0104` soundness ahead of Tier-2 unit isolation.                     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Functional rules::schema Filter Oracle    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Fault Probes | [B.3] Filter Receipt | [B.4] WHY/Gate        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-1 functional probes & Clean Water Filter receipt for `rules::schema`.     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Ruleset  : `sample_nominal_ruleset` clean Rev-5 `RuleSet` baseline constructor.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Rulesets   : `sample_bad_ruler_ruleset` & `sample_empty_verdict_ruleset` probes.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `func_schema_filter_receipt` & `eval_func_schema_status` (`0x01`).        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Nominal Rev-5 RuleSet Fixture | Z=0 FIXTURES ]------------------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Supplies a nominal Rev-5 `RuleSet` for Stage-1 schema screening.                                    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 schema verification self-contained without touching disk rule directories.            | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Constructs `RuleSet::builtin_rev5()` cleanly inside `B.1.1`.                                        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nominal RuleSet Constructor ([MIN/REQ]) ]---------------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Rev-5 Baseline RuleSet Fixture ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns the nominal Rev-5 [`RuleSet`] baseline for Stage-1 schema screening.
 */                                                                                                                  // | || [B.1] DOC_NR    ||
#[must_use]                                                                                                          // | || [B.1] MU_NR     ||
pub fn sample_nominal_ruleset() -> RuleSet {                                                                         // | || [B.1] FN_NR     ||
    RuleSet::builtin_rev5()                                                                                          // | || [B.1] NR_RET    ||
}                                                                                                                    // | || [B.1] FN_NRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Broken Ruler & Empty Verdict Fixtures | Z=0 FAULT_VECTORS ]---------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Synthesizes broken-ruler (`E-RULE-0101`) and empty-verdict (`E-RULE-0102`) `RuleSet` fixtures.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `eval_schema_status` and `schema_proof_sheet` reject invalid schemas fail-closed.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Mutates cloned Rev-5 defaults cleanly inside `B.2.1` without side effects.                          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Adversarial RuleSet Fault Constructors ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: Bad-Ruler & Empty-Verdict Fault Fixtures ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Returns a [`RuleSet`] with zero `banner_cols` triggering `E-RULE-0101`.
 */                                                                                                                  // | || [B.2] DOC_BR    ||
#[must_use]                                                                                                          // | || [B.2] MU_BR     ||
pub fn sample_bad_ruler_ruleset() -> RuleSet {                                                                       // | || [B.2] FN_BR     ||
    let mut r = RuleSet::builtin_rev5();                                                                             // | || [B.2] BR_0      ||
    r.banner_cols = 0;                                                                                               // | || [B.2] BR_1      ||
    r                                                                                                                // | || [B.2] BR_RET    ||
}                                                                                                                    // | || [B.2] FN_BRE    ||
/**
 * Returns a [`RuleSet`] with an empty `verdict_proceed` string triggering `E-RULE-0102`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub fn sample_empty_verdict_ruleset() -> RuleSet {                                                                   // | || [B.2] FN_EV     ||
    let mut r = RuleSet::builtin_rev5();                                                                             // | || [B.2] EV_0      ||
    r.verdict_proceed.clear();                                                                                       // | || [B.2] EV_1      ||
    r                                                                                                                // | || [B.2] EV_RET    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Clean Water Filter Receipt & Status Evaluator | Z=0 ORACLE ]--------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `func_schema_filter_receipt()` (`0x01`) & evaluates `FuncSchemaStatus`.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Hands `tests/functional/rules/mod.rs` a verified Stage-1 receipt for `src/rules/schema.rs`.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Screens nominal/bad RuleSets, 24-tag metadata law & `schema_proof_sheet` into a 16B receipt POD.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stage-1 Receipt Synthesizer & Status Selector ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Clean Water Filter Receipt (`0x01`) & T4 Evaluator ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Screens `omnicheck::rules::schema` and returns its Stage-1 16B [`CleanWaterFilterReceipt`].
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn func_schema_filter_receipt() -> CleanWaterFilterReceipt {                                                     // | || [B.3] FN_FR     ||
    let ok = sample_nominal_ruleset();                                                                               // | || [B.3] FR_OK     ||
    let src_desc = RuleSource::BuiltinRev5.describe();                                                               // | || [B.3] FR_SD     ||
    let s1 = if is_rev5_schema()                                                                                     // | || [B.3] FR_S1A    ||
        && eval_schema_status(&ok).1.is_none()                                                                       // | || [B.3] FR_S1B    ||
        && ok.all_standard_metadata_tags().len() == SCHEMA_EXPECTED_META_TAGS                                        // | || [B.3] FR_S1C    ||
        && ok.required_blocks.len() == SCHEMA_EXPECTED_BLOCKS                                                        // | || [B.3] FR_S1D    ||
        && !src_desc.is_empty()                                                                                      // | || [B.3] FR_S1E    ||
    {                                                                                                                // | || [B.3] FR_S1F    ||
        1                                                                                                            // | || [B.3] FR_S1G    ||
    } else {                                                                                                         // | || [B.3] FR_S1H    ||
        -1                                                                                                           // | || [B.3] FR_S1I    ||
    };                                                                                                               // | || [B.3] FR_S1J    ||
    let bad_r = sample_bad_ruler_ruleset();                                                                          // | || [B.3] FR_BR     ||
    let bad_v = sample_empty_verdict_ruleset();                                                                      // | || [B.3] FR_BV     ||
    let bad_ps = schema_proof_sheet(Some(&bad_r));                                                                   // | || [B.3] FR_BPS    ||
    let s2 = if eval_schema_status(&bad_r).1 == Some(DIAG_RULE_SCHEMA_BAD_RULER)                                     // | || [B.3] FR_S2A    ||
        && eval_schema_status(&bad_v).1 == Some(DIAG_RULE_SCHEMA_EMPTY_VERDICT)                                      // | || [B.3] FR_S2B    ||
        && bad_ps.earned_baton == 0                                                                                  // | || [B.3] FR_S2C    ||
    {                                                                                                                // | || [B.3] FR_S2D    ||
        1                                                                                                            // | || [B.3] FR_S2E    ||
    } else {                                                                                                         // | || [B.3] FR_S2F    ||
        -1                                                                                                           // | || [B.3] FR_S2G    ||
    };                                                                                                               // | || [B.3] FR_S2H    ||
    let s3 = if DIAG_RULE_SCHEMA_BAD_RULER.is_valid()                                                                // | || [B.3] FR_S3A    ||
        && DIAG_RULE_SCHEMA_EMPTY_VERDICT.is_valid()                                                                 // | || [B.3] FR_S3B    ||
        && DIAG_RULE_SCHEMA_TAG_DRIFT.is_valid()                                                                     // | || [B.3] FR_S3C    ||
        && DIAG_RULE_SCHEMA_SELF_AUDIT.is_valid()                                                                    // | || [B.3] FR_S3D    ||
    {                                                                                                                // | || [B.3] FR_S3E    ||
        1                                                                                                            // | || [B.3] FR_S3F    ||
    } else {                                                                                                         // | || [B.3] FR_S3G    ||
        -1                                                                                                           // | || [B.3] FR_S3H    ||
    };                                                                                                               // | || [B.3] FR_S3I    ||
    let ok_ps = schema_proof_sheet(Some(&ok));                                                                       // | || [B.3] FR_OPS    ||
    let s4 = if SCHEMA_SEALED == 1 && ok_ps.earned_baton != 0 && is_schema_ready() {                                 // | || [B.3] FR_S4A    ||
        1                                                                                                            // | || [B.3] FR_S4B    ||
    } else {                                                                                                         // | || [B.3] FR_S4C    ||
        -1                                                                                                           // | || [B.3] FR_S4D    ||
    };                                                                                                               // | || [B.3] FR_S4E    ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.3] FR_M1     ||
        FUNC_SCHEMA_BIT,                                                                                             // | || [B.3] FR_M2     ||
        FUNC_SCHEMA_LINK_COUNT,                                                                                      // | || [B.3] FR_M3     ||
        u32::from(FUNC_SCHEMA_BIT),                                                                                  // | || [B.3] FR_M4     ||
        s1,                                                                                                          // | || [B.3] FR_M5     ||
        s2,                                                                                                          // | || [B.3] FR_M6     ||
        s3,                                                                                                          // | || [B.3] FR_M7     ||
        s4,                                                                                                          // | || [B.3] FR_M8     ||
    )                                                                                                                // | || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a `func_schema_filter_receipt` into quad-state [`FuncSchemaStatus`].
 */                                                                                                                  // | || [B.3] DOC_ES    ||
#[must_use]                                                                                                          // | || [B.3] MU_ES     ||
pub const fn eval_func_schema_status(rcpt: &CleanWaterFilterReceipt) -> FuncSchemaStatus {                           // | || [B.3] FN_ES     ||
    if rcpt.reserved != 0 || rcpt.tier_rank != FILTER_TIER_FUNCTIONAL {                                              // | || [B.3] ES_H      ||
        return FuncSchemaStatus::Halt;                                                                               // | || [B.3] ES_HR     ||
    }                                                                                                                // | || [B.3] ES_HE     ||
    if rcpt.earned_baton != 0 && rcpt.t4_verdict == 1 {                                                              // | || [B.3] ES_P      ||
        FuncSchemaStatus::Proceed                                                                                  // ==| || [B.3] ES_PR     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] ES_A      ||
        FuncSchemaStatus::Await                                                                                      // | || [B.3] ES_AR     ||
    } else {                                                                                                         // | || [B.3] ES_R      ||
        FuncSchemaStatus::Rollback                                                                                   // | || [B.3] ES_RR     ||
    }                                                                                                                // | || [B.3] ES_E      ||
}                                                                                                                    // | || [B.3] FN_ESE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs nominal and broken RuleSet checks and packs one clear Stage-1 receipt.            : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps RuleSet fault fixtures and `func_schema_filter_receipt()` strictly in      : || [B.4] INTERMED  ||
// ||   :   Block 3 so Block 4 owns every `#[test]` attribute cleanly (`no_leak=true`).                                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter oracle (`0x01`) linking             : || [B.4] ENGINE    ||
// ||   :   `E-RULE-0101..0104` and `schema_proof_sheet` directly into `tests/functional/rules/mod.rs`.                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTRACT++||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Func rules::schema      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Functional Schema 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-1 functional bench, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, bit `0x01`, seal & 12B/16B PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `func_schema_self_audit` verifying `schema_self_audit` & Stage-1 receipt.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_schema_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.  | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Func Tests  : 4 live `#[test]` functions screening `omnicheck::rules::schema` (`0x01`).    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `func_schema_proof_sheet` (16B POD, 1x eval, baton `0x01`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_unit_suite`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (`E-RULE-0101`/`0103`) | NULL:HALT (`E-RULE-0102`/`0104`).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Calipers) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time assertions for Rev 5, bit `0x01`, `SCHEMA_SEALED` & 12B/16B POD sizes.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if `rules::schema` seal or Stage-1 leaf POD layout ever drifts.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` at zero runtime cost before any Stage-1 functional `#[test]` executes.         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seal, Bit & POD Layout Calipers ([MIN/REQ]) ]----------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Compile-Time Functional Schema Invariants ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_0     ||
    FUNC_SCHEMA_REV == 5 && FUNC_SCHEMA_BIT == 0x0001 && FUNC_SCHEMA_LINK_COUNT == 4                                 // | || [A.1] REV_1     ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(SCHEMA_SEALED == 1);                                                                         // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(core::mem::size_of::<FuncSchemaFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<FuncSchemaProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (FuncSchemaStatus::Proceed as i8) == 1 && (FuncSchemaStatus::Await as i8) == 0                                   // | || [A.1] T4_POS    ||
        && (FuncSchemaStatus::Rollback as i8) == -1 && (FuncSchemaStatus::Halt as i8) == -2                          // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Leaf Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `func_schema_self_audit` verifying `schema_self_audit` & `func_schema_filter_receipt()`.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against vacuous functional screens if RuleSet schema validators regress silently.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `func_schema_proof_sheet` and Block 4 `#[test]` cases.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Functional Leaf Self-Audit Probe ([MIN/REQ]) ]----------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Crate Self-Audit & Stage-1 Receipt Verification ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs non-destructive self-audit across `schema_self_audit()` and the Stage-1 receipt.
 *
 * # Errors
 * Returns `Err("[E-RULE-0104] ...")` if `schema_self_audit` fails or the receipt rejects.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn func_schema_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] SELF      ||
    if schema_self_audit().is_err() {                                                                                // | || [A.2] SA_UP     ||
        return Err("[E-RULE-0104] functional rules::schema self-audit failed");                                      // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    let rcpt = func_schema_filter_receipt();                                                                         // | || [A.2] SA_RC     ||
    if eval_func_schema_status(&rcpt) != FuncSchemaStatus::Proceed {                                                 // | || [A.2] SA_ST     ||
        return Err("[E-RULE-0101] functional rules::schema filter receipt not clear");                               // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_STE    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `func_schema_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit trips before passing Stage-1 `0x01` upward to `rules/mod.rs`. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `func_schema_self_audit()` then evaluates `func_schema_filter_receipt()` cleanly.             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Leaf Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-1 `rules::schema` Signal Triad gate returning [`FuncSchemaStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn func_schema_triad_gate() -> FuncSchemaStatus {                                                                // | || [A.3] TRIAD_FN  ||
    if func_schema_self_audit().is_err() {                                                                           // | || [A.3] GATE_WIRE ||
        return FuncSchemaStatus::Halt;                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let rcpt = func_schema_filter_receipt();                                                                         // | || [A.3] RC        ||
    eval_func_schema_status(&rcpt)                                                                                 // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Functional Leaf Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_bit01@R20 | A.2=schema_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section Functional Tests | Z=0 FUNC_TESTS ]-----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 canonical Stage-1 `#[test]` cases linked to `E-RULE-0101..0104` & Tryte5 polarity.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies surface contract viability of `src/rules/schema.rs` before Tier-2 unit isolation runs.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test functional_tests rules::schema::` with zero leak outside B4.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-1 Functional Test Cases ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_schema_sec1_always_pass_rev5_tags_and_source() {                                                        // | || [A.4] SEC1_PASS ||
    let ok = sample_nominal_ruleset();                                                                               // | || [A.4] T1_OK     ||
    assert!(is_rev5_schema());                                                                                       // | || [A.4] T1_R5     ||
    assert_eq!(ok.all_standard_metadata_tags().len(), SCHEMA_EXPECTED_META_TAGS);                                    // | || [A.4] T1_MT     ||
    assert_eq!(ok.required_blocks.len(), SCHEMA_EXPECTED_BLOCKS);                                                    // | || [A.4] T1_BK     ||
    assert!(eval_schema_status(&ok).1.is_none());                                                                    // | || [A.4] T1_ES     ||
    let rcpt = func_schema_filter_receipt();                                                                         // | || [A.4] T1_RC     ||
    assert_eq!(eval_func_schema_status(&rcpt), FuncSchemaStatus::Proceed);                                           // | || [A.4] T1_EV     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_schema_sec2_never_fail_rejects_bad_ruler_and_empty_verdict() {                                          // | || [A.4] SEC2_FAIL ||
    let bad_r = sample_bad_ruler_ruleset();                                                                          // | || [A.4] T2_BR     ||
    let bad_v = sample_empty_verdict_ruleset();                                                                      // | || [A.4] T2_BV     ||
    assert_eq!(eval_schema_status(&bad_r).1, Some(DIAG_RULE_SCHEMA_BAD_RULER));                                      // | || [A.4] T2_CR     ||
    assert_eq!(eval_schema_status(&bad_v).1, Some(DIAG_RULE_SCHEMA_EMPTY_VERDICT));                                  // | || [A.4] T2_CV     ||
    let ps_r = schema_proof_sheet(Some(&bad_r));                                                                     // | || [A.4] T2_PR     ||
    let ps_v = schema_proof_sheet(Some(&bad_v));                                                                     // | || [A.4] T2_PV     ||
    assert_proof_withheld(ps_r.earned_baton, ps_r.validity, "E-RULE-0101 bad ruler");                                // | || [A.4] T2_WR     ||
    assert_proof_withheld(ps_v.earned_baton, ps_v.validity, "E-RULE-0102 empty verdict");                            // | || [A.4] T2_WV     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_schema_sec3_invariants_diag_codes_and_id() {                                                            // | || [A.4] SEC3_INV  ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_BAD_RULER, Tryte5Trunk::TrapBounds, -1, "E-RULE-0101");                  // | || [A.4] T3_C1     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_EMPTY_VERDICT, Tryte5Trunk::NullSentinel, -2, "0102");                   // | || [A.4] T3_C2     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_TAG_DRIFT, Tryte5Trunk::TrapParityCrc, -1, "0103");                      // | || [A.4] T3_C3     ||
    assert_tryte5_polarity(DIAG_RULE_SCHEMA_SELF_AUDIT, Tryte5Trunk::Halt, -2, "E-RULE-0104");                       // | || [A.4] T3_C4     ||
    let expected = "omnicode.track7.validator.omnicheck.tests.functional.rules.schema";                              // | || [A.4] T3_ID0    ||
    assert_eq!(FUNC_SCHEMA_MODULE_ID, expected);                                                                     // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_schema_sec4_emergence_receipt_and_proof_sheet() {                                                       // | || [A.4] SEC4_EMER ||
    let rcpt = func_schema_filter_receipt();                                                                         // | || [A.4] T4_RC     ||
    let ps = func_schema_proof_sheet();                                                                              // | || [A.4] T4_PS     ||
    let card = func_schema_flight_card();                                                                            // | || [A.4] T4_FC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_FUNCTIONAL);                                                              // | || [A.4] T4_TR     ||
    assert_eq!(rcpt.domain_mask, FUNC_SCHEMA_BIT);                                                                   // | || [A.4] T4_DM     ||
    assert_eq!(rcpt.error_code_links, FUNC_SCHEMA_LINK_COUNT);                                                       // | || [A.4] T4_LK     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "func_schema_proof_sheet");                   // | || [A.4] T4_PR     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_eq!(func_schema_triad_gate(), FuncSchemaStatus::Proceed);                                                 // | || [A.4] T4_TG     ||
    assert_eq!(project_func_schema_double_rail(&card), "CLEAR:PROCEED");                                             // | || [A.4] T4_DR     ||
    assert_eq!(commit_func_schema_verdict(&card), Ok(u32::from(FUNC_SCHEMA_BIT)));                                   // | || [A.4] T4_CMT    ||
    assert!(is_func_schema_ready() && func_schema_status() == "READY");                                              // | || [A.4] T4_RDY    ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-1 Leaf Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncSchemaProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + `0x01` baton relay.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-1 POD without re-running schema checks per caller query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`func_schema_flight_card`) & `C.4` (`commit_func_schema_verdict`).    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Functional Schema Proof Sheet Synthesizer ([STD]) ]---------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `func_schema_proof_sheet` & Baton Interlock ] - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Stage-1 `rules::schema` criteria once (`1x`) into [`FuncSchemaProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_schema_proof_sheet() -> FuncSchemaProofSheet {                                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_SCHEMA_REV == 5 && SCHEMA_SEALED == 1 { 1 } else { -2 };                                  // | || [A.5] PS_S1     ||
    let sec2: i8 = if schema_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let rcpt = func_schema_filter_receipt();                                                                         // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_func_schema_status(&rcpt) as i8                                                                         // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        FuncSchemaStatus::Halt as i8                                                                                 // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_SCHEMA_SEALED == 1 {                                 // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else {                                                                                                         // | || [A.5] PS_S4C    ||
        sec3                                                                                                         // | || [A.5] PS_S4D    ||
    };                                                                                                               // | || [A.5] PS_S4E    ||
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
        104                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        101                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (u32::from(FUNC_SCHEMA_BIT) << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                           // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    FuncSchemaProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Checks core RuleSet fields and 24 metadata tags automatically at the front door.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 static calipers, `func_schema_self_audit`, Signal Triad, 4 `#[test]`      : || [A.6] INTERMED  ||
// ||   :   sections & executable `func_schema_proof_sheet` inside Block 4 with zero test leakage outside.              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 functional leaf (`0x01`) linked directly to `E-RULE-0101..0104` : || [A.6] ENGINE    ||
// ||   :   and `schema_proof_sheet` feeding `tests/functional/rules/mod.rs`.                                           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness  : `func_schema_flight_card`, `is_func_schema_ready` & status port.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal       : `FUNC_SCHEMA_MODULE_ID`, `FUNC_SCHEMA_SEALED` & Block 4 A.5 ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_schema`, `commit_func_schema_verdict` & contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncSchemaFlightCard` & publishes `is_func_schema_ready` & `func_schema_status`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 functional leaf telemetry O(1) while Cargo drives Block 4 `#[test]` execution.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_schema_proof_sheet()` once (`1x`) without repeating schema checks.          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncSchemaFlightCard`] from [`func_schema_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_schema_flight_card() -> FuncSchemaFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = func_schema_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    FuncSchemaFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        static_asserts: 5,                                                                                           // | || [C.1] FC_SA     ||
        unit_tests: 4,                                                                                               // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: 4,                                                                                                 // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Stage-1 leaf earns its `0x01` baton via [`func_schema_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_schema_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    func_schema_proof_sheet().earned_baton != 0                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 functional `rules::schema` diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_schema_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_func_schema_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncSchemaFlightCard` onto 4 safe-stop T4 exits, Double-Rail labels & Tryte5 octets.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 schema errors legible to DAR triage without weakening RuleSet invariants.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..246`. | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( RuleSet shape & 24-tag screens clear Stage-1 functional check (`0x01`) )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Functional leaf resting calmly at Tryte5 245 pending review )                       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Schema mismatch -> Closing <-- Audit localization via `E-RULE-0101`/`0103` )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Empty verdict or self-audit halts leaf closed via `E-RULE-0102`/`0104` )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncSchemaFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_schema_double_rail(card: &FuncSchemaFlightCard) -> &'static str {                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncSchemaStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (FuncSchemaStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (FuncSchemaStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FuncSchemaFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_schema_tryte5(card: &FuncSchemaFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncSchemaStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (FuncSchemaStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (FuncSchemaStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FUNC_SCHEMA_MODULE_ID` matching Block 1 `@id` and `FUNC_SCHEMA_SEALED` baton (`1`).      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/functional/rules/mod.rs` pin this leaf statically at compile time before aggregating.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Baton Pin ([MIN/REQ]) ]--------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identity matching Block 1 `@id` for `functional::rules::schema`. */                      // | || [C.3] DOC_ID    ||
pub const FUNC_SCHEMA_MODULE_ID: &str =                                                                              // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.functional.rules.schema";                                             // | || [C.3] SEAL_ID   ||
/** Earned compile-time verification baton certifying Stage-1 `schema` leaf closure (`1`). */                        // | || [C.3] DOC_SLD   ||
pub const FUNC_SCHEMA_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_schema` & `commit_func_schema_verdict`).        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases leaf bit `0x01` ONLY when all 4 functional sections clear with zero padding drift.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_schema` checks 12B POD pins; `commit_func_schema_verdict` emits `Ok(0x01)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Leaf Baton Emitter ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-1 Leaf Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_schema(card: &FuncSchemaFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    FUNC_SCHEMA_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !FUNC_SCHEMA_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.static_asserts == 5                                                                                  // | || [C.4] CAN_SA    ||
        && card.unit_tests == 4                                                                                      // | || [C.4] CAN_UT    ||
        && card.sections == 4                                                                                        // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (FuncSchemaStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_func_schema`] before releasing leaf baton `0x01`.
 *
 * # Errors
 * Returns `Err("E-RULE-0104")` on halt or `Err("E-RULE-0101")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_schema_verdict(                                                                             // | || [C.4] FN_CMT0   ||
    card: &FuncSchemaFlightCard,                                                                                     // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_func_schema(card) {                                                                               // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncSchemaStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err("E-RULE-0104");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("E-RULE-0101");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FUNC_SCHEMA_BIT as u32)                                                                                     // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Certifies RuleSet shape & 24-tag metadata law before `rules/mod.rs` converges.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `FuncSchemaFlightCard` from Block 4 `A.5` (`1x`), projects             : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & gates leaf bit `0x01` cleanly for Stage-1 convergence.                                 : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 functional Clean Water Filter leaf (`0x01`) closing              : || [C.5] ENGINE    ||
// ||   :   `src/rules/schema.rs` surface soundness with ALGO-02 V2 3rd key witness ahead of Tier-2 unit tests.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Schema shape & 24-tag checks clear; leaf baton `0x01` released.            : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Functional leaf pauses calmly at Tryte5 245 without mutating assertions.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Ruler or tag drift routes cleanly via `E-RULE-0101`/`0103`.                : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Empty verdict or self-audit halts closed via `E-RULE-0102`/`0104`.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 27:22 (open:WEB) [C99.102[0-+0-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Pilate said to them, "What then shall I do to Jesus, who is called Christ?" They all said to him, "Let     : || [C.5] 3RD_TXT   ||
// ||   :    him be crucified!""                                                                                        : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
