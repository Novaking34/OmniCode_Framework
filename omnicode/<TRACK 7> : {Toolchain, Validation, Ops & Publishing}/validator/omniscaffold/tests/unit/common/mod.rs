// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-2 Unit: common/ (`0x02`)           | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-2 common unit probe & laws.          | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/unit/common/mod.rs                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.unit.common                                         | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated Unit Probe (`src/common/`, `0x02`)                  | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Probe Seams ([MIN/REQ]) ]----------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold::common` Tier-2 Unit Suite)                   | || [M.4] SYSTEM    ||
// || | @role          Verify Adversarial Path Quarantine, 143-Col Repadding, Vault & Contract Bridges (`0x02`)         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Probe)                                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) boundary matrix over `.env*`, `cipher.rs`, `_INCOMING`, non-ASCII, CRLF & closed 143 cols   | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf) | IDEAL=4 (common leaves) | MAX=0x02 Stage-2 Bit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/unit/main.rs | tests: src/common/{paths,text,vault,contracts,mod}.rs               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Proves sovereign secret quarantine fails closed (`exit 2`) on every sensitive path variant.   | || [M.6] INVAR 2   ||
// || |                3. Emits `ScaffoldFilterReceipt` (`earned_baton = 0x02`) cleanly into `unit/main.rs`.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Leviticus 11:12                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "Whatsoever hath no fins nor scales in the waters, that shall be an abomination unto you."                  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Deuteronomy 14:9                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "These you may eat of all that are in the waters: whatever has fins and scales may you eat;"                : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C12.93[0-00-]] (Leviticus 11:12) | [C21.196[+0-+0]] (Deuteronomy 14:9) dual-witness coords    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean path and text filters admit valid ASCII workspace files while refusing quarantined ones  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:74883e8a29d5c040cbbc4c02:e7430c07d583f8e8372487a7b687a389b72326c05e203d74      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees `.env`, `cipher.rs`, `_INCOMING`, and `..` paths can never be written.    : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Exercises isolated boundary cases across `common::{paths,text,vault,contracts}`: || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-2 Clean Water Filter unit probe verifying `0x0F -> 0x0004`       : || [M.8] ENGINE    ||
// ||   :     common hub rollup and `omnicheck::common` vault/contracts parity.                                         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Common Unit Fixtures       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Unit Common Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-2 isolated unit suite over `omniscaffold::common` (`0x02`).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc        : Closed `/*! ... */` docs tying probes to `common/` leaves.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Targeted Imports     : `tests/common` + `omniscaffold::common` APIs only.                  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Domain Pins          : Rev 5, Stage-2 bit `0x02`, O(1) `UNIT_COMMON_SEALED`.               | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `UnitCommonStatus`, 12B FlightCard & 16B ProofSheet.                | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc | Z=0 THRESHOLD ]-------------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 unit suite exercising `common::{paths, text, vault, contracts}`.               | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves secret quarantine, 143-col repadding, vault geometry & pipe-KV contracts under edge cases.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block inside O.1.1.                                                    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-2 Common Unit Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 isolated unit suite for `omniscaffold::common` (`paths`, `text`, `vault`, `contracts`).
 *
 * Emits Stage-2 domain baton `0x02` into `tests/unit/main.rs` strictly when adversarial secret
 * paths fail closed (`exit 2`), CRLF/non-ASCII inputs fail cleanly, and 4-leaf rollup hits `0x0F`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Targeted Common Unit Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports shared workbench helpers and `omniscaffold::common` public symbols only.                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier-2 common testing isolated to Rung-2 contracts and `omnicheck::common` bridges.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `common` Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Tier-2 Common Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use crate::common::{FILTER_TIER_UNIT, ScaffoldFilterReceipt, make_filter_receipt};                                   // | || [O.2] USE_CM    ||
use omniscaffold::common::{                                                                                          // | || [O.2] USE_C0    ||
    CLOSED_VAULT_COLS, COMMON_FULL_LEAF_MASK, COMMON_SEALED,                                                         // | || [O.2] USE_C1    ||
    common_active_leaf_mask, ensure_ascii_lf, inspect_vault_geometry,                                                // | || [O.2] USE_C1B   ||
    is_quarantined_path, parse_pipe_kv_map, repad_closed_143, validate_output_path,                                  // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Domain Pins & Stage-2 Baton | Z=0 PINS ]-----------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-2 domain bit `0x02` & O(1) `UNIT_COMMON_SEALED`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/unit/main.rs` 6-domain convergence (`0x3F`).                                           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1`.                                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Domain Revision & Stage-2 Bit ([MIN/REQ]) ]-------------------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-2 Common Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-2 common unit suite ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const UNIT_COMMON_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/** Disjoint Stage-2 baton bit for `common/` (`0x02`). */                                                            // | || [O.3] DOC_BIT   ||
pub const UNIT_COMMON_BIT: u32 = 0x02;                                                                             // ==| || [PIN] BIT=0x02  ||
/** Compile-time O(1) seal flag inherited from `COMMON_SEALED` (`1`). */                                             // | || [O.3] DOC_SL    ||
pub const UNIT_COMMON_SEALED: u32 = if COMMON_SEALED == 1 { 1 } else { 0 };                                        // ==| || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Unit Common Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitCommonStatus`, 12B `UnitCommonFlightCard` & 16B `UnitCommonProofSheet`.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Uniform C-ABI telemetry for Tier-2 common verification.                                             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact 12B and 16B `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum & Proof PODs ([STD]) ]----------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: UnitCommonStatus, Flight Card & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Tier-2 `unit/common` (`+1/0/-1/-2`). */                                                // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitCommonStatus { Proceed = 1, Await = 0, Rollback = -1, Halt = -2 }                                       // | || [O.4] ST_DEF    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for Tier-2 `unit/common`. */                                              // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitCommonFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for Tier-2 `unit/common`. */                                              // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitCommonProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Stage-2 bit (`0x02` or `0`). */ pub earned_baton: u32,                                                // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms `.env*`, `cipher.rs` & `_INCOMING` can never be written by `omniscaffold`.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Tests `paths`, `text`, `vault` & `contracts` boundaries in isolation.            : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-2 `rust_opening.unit_test` releasing Stage-2 bit `0x02`.           : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-2 Common Quarantine & Geometry Probes| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sec 1..2 Probes | [B.2] Sec 3..4 Probes | [B.3] Receipt+Status | [B.4] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..2 Probes  : `probe_unit_common_sec1` (repad/kv) & `sec2` (quarantine).      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 3..4 Probes  : `probe_unit_common_sec3` (CRLF/UTF-8) & `sec4` (`0x0F` rollup). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Receipt & Status : `unit_common_receipt` (`0x02`) & `eval_unit_common_status`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-2 isolated `common/` verification + `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sec 1 143-Col Repadding/Contracts & Sec 2 Adversarial Quarantine | Z=0 PROBES_12 ]------------+ || [B.1] PROBES_12 ||
// || | DOC: WHAT - Checks 143-col closed-wall repadding, pipe-KV parsing, and all sovereign secret path variants.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `.env*`, `cipher.rs`, `_INCOMING`, `_PHONE_REVIEW`, `keys.env` & `..` ALWAYS fail closed.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `probe_unit_common_sec1` & `probe_unit_common_sec2` inside B.1.1.                                   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `probe_unit_common_sec1` & `probe_unit_common_sec2` ([MIN/REQ]) ]---------------------------------- | || [B.1.1] S1_S2   ||
// || | - - [ Group B.1.1.a: 143-Col Geometry & Sovereign Secret Quarantine Probes ] - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/** Sec 1 probe: verifies `repad_closed_143`, `inspect_vault_geometry` & `parse_pipe_kv_map`. */                     // | || [B.1] DOC_S1    ||
#[must_use]                                                                                                          // | || [B.1] MU_S1     ||
pub fn probe_unit_common_sec1() -> i8 {                                                                              // | || [B.1] FN_S1     ||
    let line = "// || | @file demo.rs | || [M.1] FILE ||";                                                           // | || [B.1] S1_LN     ||
    let repadded = repad_closed_143(line, CLOSED_VAULT_COLS);                                                        // | || [B.1] S1_RP     ||
    let vg = inspect_vault_geometry(&repadded);                                                                      // | || [B.1] S1_VG     ||
    let kv = parse_pipe_kv_map("class=rust_body.lib | zero_deps=true | audience=tri");                               // | || [B.1] S1_KV     ||
    let ok = repadded.len() == CLOSED_VAULT_COLS && vg.exact_143_lines == 1                                          // | || [B.1] S1_C1     ||
        && kv.get("zero_deps").map(String::as_str) == Some("true");                                                  // | || [B.1] S1_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.1] S1_RET    ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
/** Sec 2 unit probe: confirms every sovereign secret & traversal path fails closed (`exit 2`). */                   // | || [B.1] DOC_S2    ||
#[must_use]                                                                                                          // | || [B.1] MU_S2     ||
pub fn probe_unit_common_sec2() -> i8 {                                                                              // | || [B.1] FN_S2     ||
    let blocked = [                                                                                                  // | || [B.1] S2_ARR    ||
        ".env", ".env.local", "a/b/.env.prod", "src/scripture/cipher.rs",                                            // | || [B.1] S2_A1     ||
        "_INCOMING/x.txt", "_PHONE_REVIEW/y.rs", "keys.env", "a/../b.rs", "",                                        // | || [B.1] S2_A2     ||
    ];                                                                                                               // | || [B.1] S2_AE     ||
    for raw in blocked {                                                                                             // | || [B.1] S2_LP     ||
        let p = Path::new(raw);                                                                                      // | || [B.1] S2_P      ||
        if validate_output_path(p).is_ok() { return -1; }                                                            // | || [B.1] S2_V      ||
    }                                                                                                                // | || [B.1] S2_LE     ||
    let ok = is_quarantined_path(Path::new(".env.local"))                                                            // | || [B.1] S2_Q1     ||
        && !is_quarantined_path(Path::new("src/ok.rs"));                                                             // | || [B.1] S2_Q2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.1] S2_RET    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sec 3 CRLF/Non-ASCII Guards & Sec 4 4-Leaf Rollup | Z=0 PROBES_34 ]-------------------------+ || [B.2] PROBES_34 ||
// || | DOC: WHAT - Verifies `ensure_ascii_lf` rejects CRLF & non-ASCII bytes and `common_active_leaf_mask == 0x0F`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Track 7 output 100% pure 7-bit ASCII LF and verifies all 4 Rung-2 leaves converge.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `probe_unit_common_sec3` + `probe_unit_common_sec4` inside B.2.1.                                   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `probe_unit_common_sec3` & `probe_unit_common_sec4` ([MIN/REQ]) ]---------------------------------- | || [B.2.1] S3_S4   ||
// || | - - [ Group B.2.1.a: ASCII/LF Boundary & 4-Leaf Rollup Probes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Sec 3 probe: confirms `ensure_ascii_lf` rejects CRLF (`\r\n`) & non-ASCII UTF-8 cleanly. */                      // | || [B.2] DOC_S3    ||
#[must_use]                                                                                                          // | || [B.2] MU_S3     ||
pub fn probe_unit_common_sec3() -> i8 {                                                                              // | || [B.2] FN_S3     ||
    let crlf_err = ensure_ascii_lf("line1\r\nline2\n").is_err();                                                     // | || [B.2] S3_CR     ||
    let utf8_err = ensure_ascii_lf("caf\u{00E9}\n").is_err();                                                        // | || [B.2] S3_U8     ||
    if crlf_err && utf8_err && ensure_ascii_lf("pure ascii\n").is_ok() { 1 } else { -1 }                           // ==| || [B.2] S3_RET    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
/** Sec 4 unit probe: verifies `common_active_leaf_mask() == COMMON_FULL_LEAF_MASK` (`0x0F`). */                     // | || [B.2] DOC_S4    ||
#[must_use]                                                                                                          // | || [B.2] MU_S4     ||
pub fn probe_unit_common_sec4() -> i8 {                                                                              // | || [B.2] FN_S4     ||
    if UNIT_COMMON_SEALED == 1                                                                                       // | || [B.2] S4_RET0   ||
        && common_active_leaf_mask() == COMMON_FULL_LEAF_MASK { 1 } else { -1 }                                    // ==| || [B.2] S4_RET    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-2 Common Receipt & Quad-State Classifier | Z=0 RECEIPT ]--------------------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes Stage-2 `unit_common_receipt` (`0x02`) and `eval_unit_common_status`.                   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/unit/main.rs` 6-domain convergence cleanly.                                            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls Sec 1..4 probes once and emits 16B `ScaffoldFilterReceipt`.                                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `unit_common_receipt` & `eval_unit_common_status` ([MIN/REQ]) ]------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Stage-2 Common Receipt Builder ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Emits Stage-2 `unit/common` 16B [`ScaffoldFilterReceipt`] (`earned_baton == 0x02`). */                           // | || [B.3] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.3] MU_RC     ||
pub fn unit_common_receipt() -> ScaffoldFilterReceipt {                                                              // | || [B.3] FN_RC     ||
    make_filter_receipt(                                                                                             // | || [B.3] RC_0      ||
        FILTER_TIER_UNIT, UNIT_COMMON_BIT, 0x0002, 4,                                                                // | || [B.3] RC_1      ||
        probe_unit_common_sec1(), probe_unit_common_sec2(),                                                          // | || [B.3] RC_2A     ||
        probe_unit_common_sec3(), probe_unit_common_sec4(),                                                          // | || [B.3] RC_2      ||
    )                                                                                                              // ==| || [B.3] RC_RET    ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
/** Classifies Stage-2 `unit/common` T4 verdict into [`UnitCommonStatus`]. */                                        // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_unit_common_status(t4: i8) -> UnitCommonStatus {                                                   // | || [B.3] FN_EV     ||
    if UNIT_COMMON_SEALED != 1 || t4 <= -2 { UnitCommonStatus::Halt }                                                // | || [B.3] EV_H      ||
    else if t4 > 0 { UnitCommonStatus::Proceed }                                                                     // | || [B.3] EV_P      ||
    else if t4 == 0 { UnitCommonStatus::Await }                                                                      // | || [B.3] EV_A      ||
    else { UnitCommonStatus::Rollback }                                                                            // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Guarantees `.env`, `cipher.rs`, CRLF & non-ASCII inputs are blocked cleanly.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers 143-col repad, quarantine matrix, ASCII/LF & 4-leaf `0x0F` rollup.        : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-2 `rust_body.unit_test` releasing Stage-2 domain bit `0x02`.       : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-2 Common Unit QA    | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), `unit_common_self_audit` & triad gate.                                | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` boundary probes, 16B `unit_common_proof_sheet` (`0x02`) & `@audit_contract`.      | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, Stage-2 bit `0x02`, `COMMON_FULL_LEAF_MASK == 0x0F` & 12B/16B POD layouts.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift between `src/common/` and Tier-2 `unit/common/`.                        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Unit-Common Calipers ([MIN/REQ]) ]----------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `unit_common_static_proof` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(UNIT_COMMON_REV == 5 && UNIT_COMMON_SEALED == 1);                                              // | || [A.1] CAL_REV   ||
const _: () = assert!(UNIT_COMMON_BIT == 0x02);                                                                      // | || [A.1] CAL_BIT   ||
const _: () = assert!(COMMON_FULL_LEAF_MASK == 0x0F);                                                                // | || [A.1] CAL_MSK   ||
const _: () = assert!(std::mem::size_of::<UnitCommonFlightCard>() == 12);                                            // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<UnitCommonProofSheet>() == 16);                                            // | || [A.1] CAL_PS    ||
/** Certifies Tier-2 `unit/common` compile-time invariants cleanly. */                                               // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn unit_common_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    UNIT_COMMON_REV == 5 && UNIT_COMMON_SEALED == 1                                                                  // | || [A.1] SP_RET0   ||
        && UNIT_COMMON_BIT == 0x02 && COMMON_FULL_LEAF_MASK == 0x0F                                                // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `unit_common_receipt()` earns exact `0x02` baton cleanly.                                  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 4 common boundary probes pass before releasing Stage-2 bit `0x02`.                     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `unit_common_self_audit` evaluates `unit_common_receipt()`.                                         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Unit-Common Self-Audit ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `unit_common_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs Tier-2 `unit/common` self-audit confirming receipt earns `0x02`. */                                         // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn unit_common_self_audit() -> bool {                                                                            // | || [A.2] FN_SA     ||
    let r = unit_common_receipt();                                                                                   // | || [A.2] SA_R      ||
    unit_common_static_proof() && r.earned_baton == UNIT_COMMON_BIT && r.t4_verdict == 1                           // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades `unit/common` verdict into quad-state T4 weight (`+1/0/-1/-2`).                              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `unit_common_proof_sheet` cleanly.                                              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn unit_common_triad_gate`.                                                                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `unit_common_triad_gate` ([MIN/REQ]) ]------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `unit_common_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Tier-2 `unit/common` T4 verdict (`+1/0/-1/-2`). */                                                        // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn unit_common_triad_gate(t4: i8) -> i8 { eval_unit_common_status(t4) as i8 }                            // ==| || [A.3] FN_TG     ||
// || | Signal Quad: +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE                                                      | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: [E-SCAF-0202/0203] -> Tier3CovenantLocked | [E-SCAF-0210/0211] -> Tier1Mechanical                      | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes verifying Sec 1..4 of `omniscaffold::common`.                      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Isolates 143-col repad, full quarantine matrix, CRLF/UTF-8 & 4-leaf rollup under `cargo test`.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Sec 1..4 + `unit_common_proof_sheet`.                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Unit-Common Tests ([STD]) ]----------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Unit-Common `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_repad_143_and_pipe_kv() { assert_eq!(probe_unit_common_sec1(), 1); }                             // | || [A.4] T1_FN     ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_all_secret_quarantine_variants() { assert_eq!(probe_unit_common_sec2(), 1); }                     // | || [A.4] T2_FN     ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_crlf_and_non_ascii_rejected() { assert_eq!(probe_unit_common_sec3(), 1); }                            // | || [A.4] T3_FN     ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_common_four_leaf_rollup_and_proof_sheet() {                                                           // | || [A.4] T4_FN     ||
    assert_eq!(probe_unit_common_sec4(), 1);                                                                         // | || [A.4] T4_A1     ||
    let sheet = unit_common_proof_sheet();                                                                           // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, UNIT_COMMON_BIT);                                                                 // | || [A.4] T4_A2     ||
    assert!(unit_common_self_audit());                                                                               // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Unit-Common Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `UnitCommonProofSheet` certifying Tier-2 `unit/common` (`0x02`).                | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 Flight Card & commit gate cleanly.                                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `unit_common_receipt()` once and packs 16B POD.                                           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `unit_common_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------ | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `unit_common_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`UnitCommonProofSheet`] certifying `unit/common` (`0x02`). */                                       // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_common_proof_sheet() -> UnitCommonProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1 = if unit_common_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let r = unit_common_receipt();                                                                                   // | || [A.5] PS_R      ||
    let s2 = r.sec2_validate;                                                                                        // | || [A.5] PS_S2     ||
    let s3 = unit_common_triad_gate(r.t4_verdict);                                                                   // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    UnitCommonProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton: if ok { UNIT_COMMON_BIT } else { 0 },                                                          // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 221 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms secret quarantine, 143-col widths & ASCII/LF hygiene hold under edge cases.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `UnitCommonProofSheet` releasing Stage-2 bit `0x02`.             : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_audit.unit_test` over `src/common/`.              : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTR_2   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `unit_common_flight_card`, `is_unit_common_ready` & status.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_unit_common_rail_label`, `project_unit_common_tryte5`.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_COMMON_MODULE_ID`, `UNIT_COMMON_CLOSING_SEALED`.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_common`, `commit_unit_common_baton`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `UnitCommonFlightCard` from Block 4 `unit_common_proof_sheet` once (`1x`).          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-2 `unit/common` (`0x02`) cleanly for `tests/unit/main.rs`.                          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `unit_common_flight_card`, `is_unit_common_ready` & `unit_common_status`.                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-2 Common Flight Card & Readiness ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `unit_common_flight_card`, `is_unit_common_ready` & `unit_common_status` ] - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte [`UnitCommonFlightCard`] from `unit_common_proof_sheet` (`1x`). */                           // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_common_flight_card() -> UnitCommonFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = unit_common_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    UnitCommonFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Stage-2 `unit/common` earns `0x02` cleanly. */                                               // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_common_ready() -> bool { unit_common_proof_sheet().earned_baton == UNIT_COMMON_BIT }                // ==| || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-2 common diagnostics. */                                          // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_common_status() -> &'static str {                                                                        // | || [C.1] FN_STS0   ||
    if is_unit_common_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitCommonFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                 | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps quarantine bypasses or CRLF leaks out of Stage 2.                   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_unit_common_rail_label` & `project_unit_common_tryte5`.              | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_unit_common_rail_label` & `project_unit_common_tryte5` ] - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All secret paths, 143-col repad, ASCII/LF & 4-leaf `0x0F` verified; `0x02` earned ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Unit common suite resting cleanly at standby )                                      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: quarantine, 143-col, or ASCII/LF boundary failed )      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or Rung-2 seal mismatch tripped )                                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`UnitCommonFlightCard`] onto its Double-Rail posture label. */                                         // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_common_rail_label(card: &UnitCommonFlightCard) -> &'static str {                           // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`UnitCommonFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                 // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_common_tryte5(card: &UnitCommonFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/unit/common/mod.rs`.                   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-2 common domain identity cleanly.                                                     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and `UNIT_COMMON_SEALED`.                                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `UNIT_COMMON_MODULE_ID` & `UNIT_COMMON_CLOSING_SEALED` ] - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/unit/common/mod.rs`. */                                          // | || [C.3] DOC_ID    ||
pub const UNIT_COMMON_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.unit.common";                  // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const UNIT_COMMON_CLOSING_SEALED: u32 = UNIT_COMMON_SEALED;                                                    // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-2 bit `0x02` commit and pins `@closing_contract`.                            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-2 common bit release unless all 4 boundary probes pass cleanly.                      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_unit_common` + `commit_unit_common_baton`.                                     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_unit_common` & `commit_unit_common_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`UnitCommonFlightCard`] clears (`+1:PROCEED`). */                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_common(card: &UnitCommonFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    UNIT_COMMON_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                     // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x02)` on clean Stage-2 common proof, else `Err(micro_si)`. */                                       // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_common_baton(card: &UnitCommonFlightCard) -> Result<u32, i8> {                              // | || [C.4] FN_CMT    ||
    if can_commit_unit_common(card) { Ok(UNIT_COMMON_BIT) } else { Err(card.micro_si) }                            // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms secret quarantine, 143-col repadding & ASCII/LF hygiene hold under edges.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Releases Stage-2 bit `0x02` cleanly into `tests/unit/main.rs`.                   : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-2 `unit/common` reconciled on Leviticus 11:12 / Deuteronomy 14:9.  : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - Stage-2 common boundaries & 4-leaf `0x0F` verified (`0x02`).              : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-2 unit common probe resting cleanly at standby.                     : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Quarantine bypass, 143-col drift, or CRLF/UTF-8 check failed.           : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or Rung-2 seal mismatch halted fail-closed.            : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key 2 Samuel 23:38 (open:WEB) [C35.187[+-++0]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Ira the Ithrite, Gareb the Ithrite,"                                                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+