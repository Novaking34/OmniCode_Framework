// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: fmt::profiles        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/tests/functional/fmt/profiles.rs                                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional.fmt.profiles                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Leaf (`src/fmt/profiles.rs`, `0x04`)              | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Functional Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::fmt::profiles`)                                 | || [M.4] SYSTEM    ||
// || | @role          Screen 24 Embedded Profiles, 108 Templates & 4 `DIAG_FMT_PROFILES_*` Codes (`0x04`)              | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(24) embedded profile screen feeding `tests/functional/fmt/mod.rs` (`0x04`, 4 links)            | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf 0x04) | IDEAL=4 (4 sections) | MAX=16B Filter Receipt               | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests: src/fmt/profiles.rs | converges_in: functional/fmt/mod.rs                                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Screens 4 `DIAG_FMT_PROFILES_*` presets (`0301..0304`), `load_embedded` & `for_path_and_text`.| || [M.6] INVAR 2   ||
// || |                3. Exports 16B `func_fmt_profiles_filter_receipt()` (`tier_rank = 1`, bit `0x04`, 4 links).      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 48:5                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And by the border of Manasseh, from the east side unto the west side, a portion for Ephraim."              : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 48:7                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "By the border of Reuben, from the east side to the west side, Judah, one [portion]."                       : || [Z:-1] WEB_TXT  ||
// ||   : @principle     Each of the 24 template families holds its measured portion across embedded and disk sets      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1dc7add334a182ac867fffd8:decaa9d00cd48188b12a1ee884e84aede0c2c2638f772c56      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms all 24 formatter blueprints load cleanly offline (`Shell`, `Omni`, `Tape`,  : || [M.8] HUMAN     ||
// ||   :     `Rust`, `C`, `Go`, `TOML`, `CMake`, `Make`, `Frame`, `Slate`, `Tablet`) with exact 143-col geometry.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/fmt/profiles.rs` 1:1, screening `FmtTemplateSet::load_embedded`,  : || [M.8] INTERMED  ||
// ||   :     `for_path_and_text` & `DIAG_FMT_PROFILES_0301..0304` into leaf bit `0x04`.                                : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter leaf (`0x04`, 4 links) converging into     : || [M.8] ENGINE    ||
// ||   :     `tests/functional/fmt/mod.rs` (`0x003F -> 0x0080`) ahead of Tier-2 unit isolation.                        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 placeholder locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Functional fmt::profiles          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Fmt Profiles Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional leaf screening `omnicheck::fmt::profiles`.                | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc & Allow: Closed `/*! ... */` docs + `#![allow(dead_code)]`.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Dep Firewall    : Strictly `crate::common`, `fmt::profiles` & `DIAG_FMT_PROF_*`.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins & Bit      : Rev 5, leaf bit `0x04`, diagnostic link target `4`.                 | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncFmtProfilesStatus`, 12B FlightCard & 16B ProofSheet.           | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Leaf Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents Stage-1 functional screening for `omnicheck::fmt::profiles` (`0x04`).                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Screens 24 embedded profiles, `for_path_and_text` & `DIAG_FMT_PROF_0301..0304` first.               | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation & Allow Latch ([MIN/REQ]) ]---------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Fmt Profiles Leaf Header & Covered Diagnostic Codes ] - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 functional Clean Water Filter leaf screening `omnicheck::fmt::profiles` (`0x04`).
 *
 * # Diagnostic Codes Screened (`4`)
 * - `[E-FMT-0301]` (`DIAG_FMT_PROF_MISSING_CAP_OR_BLK`), `[E-FMT-0302]`
 *   (`DIAG_FMT_PROF_GEOM_OR_DOC_ERR`), `[E-FMT-0303]` (`DIAG_FMT_PROF_DISK_READ_FAIL`), and
 *   `[E-FMT-0304]` (`DIAG_FMT_PROF_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Workbench & Fmt Profiles Import Firewall | Z=0 FIREWALL ]-------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `crate::common`, `omnicheck::fmt::profiles` & `DIAG_FMT_PROF_*` / `Tryte5Trunk`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps functional tests strictly external to the crate with zero private crate access.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `fmt::profiles` Public Bindings ([MIN/REQ]) ]------------------------------------------ | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Filter Receipts, Fmt Profiles Primitives & Diagnostic Presets ] - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_P     ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, assert_proof_released, assert_tryte5_polarity,                  // | || [O.2] USE_C1    ||
    make_filter_receipt,                                                                                             // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_E0    ||
    DIAG_FMT_PROF_DISK_READ_FAIL, DIAG_FMT_PROF_GEOM_OR_DOC_ERR, DIAG_FMT_PROF_MISSING_CAP_OR_BLK,                   // | || [O.2] USE_E1    ||
    DIAG_FMT_PROF_SELF_AUDIT_HALT, Tryte5Trunk,                                                                      // | || [O.2] USE_E2    ||
};                                                                                                                   // | || [O.2] USE_EE    ||
use omnicheck::fmt::profiles::{                                                                                      // | || [O.2] USE_F0    ||
    FMT_PROFILES_BIT, FMT_PROFILES_SEALED, FmtProfilesStatus, FmtTemplateSet, TemplateFamily,                        // | || [O.2] USE_F1    ||
    fmt_profiles_eval_status, fmt_profiles_proof_sheet, is_fmt_profiles_ready, profiles_self_audit,                  // | || [O.2] USE_F2    ||
};                                                                                                                 // ==| || [O.2] USE_FE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Functional Leaf Pins & Bitmask | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x04`, and explicit diagnostic link count (`4` codes screened).              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Aligns `tests/functional/fmt/profiles.rs` 1:1 with `src/fmt/profiles.rs` (`0x04`).                  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests execute.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Leaf Revision, Convergence Bit & Link Quota ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Functional Fmt Profiles Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Tier-1 functional `fmt::profiles` leaf ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; asserted at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FUNC_FMT_PROFILES_REV: u32 = 5;                                                                          // ==| || [PIN] REV=5     ||
/**
 * Convergence bit owned by `tests::functional::fmt::profiles` (`0x04`).
 *
 * # Value & Invariants
 * Mirrors `FMT_PROFILES_BIT` (`0x04`) inside `tests/functional/fmt/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const FUNC_FMT_PROFILES_BIT: u16 = 0x0004;                                                                     // ==| || [PIN] BIT=04    ||
/**
 * Count of distinct `DIAG_FMT_PROF_*` presets verified by this functional leaf (`4`).
 *
 * # Value & Invariants
 * Fixed at `4u16` (`0301..=0304`), summed into `tests/functional/fmt/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const FUNC_FMT_PROFILES_LINK_COUNT: u16 = 4;                                                                   // ==| || [PIN] LNK=4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Functional Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncFmtProfilesStatus`, 12B FlightCard & 16B ProofSheet PODs.                              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform C-ABI proof telemetry across every Stage-1 Fmt functional leaf.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Functional Status Enum & Proof PODs ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncFmtProfilesStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `tests::functional::fmt::profiles` (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`, `Await (0)`, `Rollback (-1)`, and `Halt (-2)`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncFmtProfilesStatus {                                                                                     // | || [O.4] ST_DEF    ||
    /** All 4 functional `fmt::profiles` screens cleared (`+1:PROCEED`). */                                          // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Functional check resting cleanly at standby (`0:AWAIT`). */                                                  // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Embedded profile hydration or lookup check failed (`-1:ROLLBACK`). */                                        // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Self-audit or compile-time seal invariant tripped (`NULL:HALT`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Functional Fmt Profiles Flight Card POD.
 *
 * # Fields
 * - `static_asserts`, `unit_tests`, `macro_cpi`, `micro_si`, `sections`, `reserved`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncFmtProfilesFlightCard {                                                                               // | || [O.4] FC_DEF    ||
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
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Functional Fmt Profiles Proof Sheet POD.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code` (`301..=304`), `sec1..sec4`, `validity`,
 *   `soundness`, `t4_verdict`, and `reserved` (`0`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncFmtProfilesProofSheet {                                                                               // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`301` or `304`). */                                                       // | || [O.4] PS_F3     ||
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
// ||   : For Everyday Builders: Confirms all 24 formatter profiles load cleanly offline at exact 143-col geometry.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `FUNC_FMT_PROFILES_BIT = 0x0004`, 4 `DIAG_FMT_PROF_*` presets & PODs ahead  : || [O.5] INTERMED  ||
// ||   :   of Block 3 `func_fmt_profiles_filter_receipt()` for `tests/functional/fmt/mod.rs`.                          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x04`) grounding             : || [O.5] ENGINE    ||
// ||   :   `src/fmt/profiles.rs` soundness ahead of Tier-2 unit isolation (`0x003F -> 0x0080`).                        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Functional fmt::profiles Oracle           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Nominal Probes | [B.2] Fault Probes | [B.3] Filter Receipt | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Stage-1 functional probes & Filter receipt for `omnicheck::fmt::profiles`.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Nominal Probes   : `sample_clean_fmt_profiles_probes` checking 24 embedded profiles.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fault Vectors    : `sample_fault_fmt_profiles_probes` checking missing disk dir & 4 codes.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Filter Receipt   : `func_fmt_profiles_filter_receipt` & `eval_func_fmt_profiles_status`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] 24-Profile Embedded Hydration & Lookup Nominal Probes | Z=0 FIXTURES ]------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Verifies `FmtTemplateSet::load_embedded`, 24-entry table, ShellRunner promotion & `Omni`/`Tape`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7A leaf `0x04` hydrates all 24 offline profiles cleanly before formatting runs.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory checks inside `sample_clean_fmt_profiles_probes` returning `bool`.                   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Clean Fmt Profiles Surface Probe ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: 24-Profile Hydration & Path/Text Subclass Promotion ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Screens nominal `omnicheck::fmt::profiles` embedded hydration and path/text lookup.
 *
 * # Returns
 * `true` when `FmtTemplateSet::load_embedded()` hydrates all `24` profiles (`143`-col caps),
 * routes `Shell`/`ShellRunner`/`Omni`/`Tape`, and promotes runner text cleanly.
 *
 * # Diagnostic & DAR Codes
 * - Screens `[E-FMT-0301]` (`DIAG_FMT_PROF_MISSING_CAP_OR_BLK`) & `[E-FMT-0302]`.
 */                                                                                                                  // | || [B.1] DOC_CLN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLN    ||
pub fn sample_clean_fmt_profiles_probes() -> bool {                                                                  // | || [B.1] FN_CLN    ||
    let Ok(set) = FmtTemplateSet::load_embedded() else { return false; };                                            // | || [B.1] CLN_LD    ||
    let all = set.all_profiles_with_exec();                                                                          // | || [B.1] CLN_ALL   ||
    let shape_ok = all.len() == 28                                                                                   // | || [B.1] CLN_S1    ||
        && all.iter().all(|(p, ex)| p.target_cols == 143 && p.expects_exec_port == *ex);                             // | || [B.1] CLN_S2    ||
    let lookup_ok = set.profile_for_path(Path::new("scripts/a.sh")).family == TemplateFamily::Shell                  // | || [B.1] CLN_L1    ||
        && set.profile_for_path(Path::new("ir/a.omni")).family == TemplateFamily::Omni                               // | || [B.1] CLN_L2    ||
        && set.profile_for_path(Path::new("ir/a.tape")).family == TemplateFamily::Tape                               // | || [B.1] CLN_L3    ||
        && set.profile_for_path(Path::new("boot/a.asm")).family == TemplateFamily::Asm                               // | || [B.1] CLN_L3B   ||
        && set.profile_for_path(Path::new("boot/a.S")).family == TemplateFamily::AsmGas                              // | || [B.1] CLN_L3C   ||
        && set.profile_for_path(Path::new("link/k.ld")).family == TemplateFamily::Ld                                 // | || [B.1] CLN_L3D   ||
        && set.profile_for_path(Path::new("svc/a.service")).family == TemplateFamily::Systemd                        // | || [B.1] CLN_L3E   ||
        && set.profile_for_path_and_text(Path::new("x.sh"), "shell_opening.runner").family                           // | || [B.1] CLN_L4A   ||
            == TemplateFamily::ShellRunner                                                                           // | || [B.1] CLN_L4    ||
        && fmt_profiles_eval_status(28, 28) == FmtProfilesStatus::Proceed;                                           // | || [B.1] CLN_L5    ||
    shape_ok && lookup_ok                                                                                          // ==| || [B.1] CLN_RET   ||
}                                                                                                                    // | || [B.1] FN_CLNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Fmt Profiles Negative Boundary & Polarity Guard Probes | Z=0 FAULTS ]-----------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Verifies missing template directories return `Err` & all 4 `DIAG_FMT_PROF_*` presets are valid.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms leaf `0x04` fails cleanly on missing disk dirs and zero/partial counts before unit runs.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates missing-dir read, status faults & `DIAG_FMT_PROF_0301..0304` inside `B.2.1`.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Negative Disk-Load & Diagnostic Validity Probe ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] FLT_FNS ||
// || | - - [ Group B.2.1.a: Missing Dir Guard & 4 `DIAG_FMT_PROF_*` Polarity Checks ] - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Screens negative disk-loader boundaries and all 4 `DIAG_FMT_PROF_*` diagnostic presets.
 *
 * # Returns
 * `true` when `load_from_dir` rejects missing paths, status faults classify cleanly, and all 4
 * `DIAG_FMT_PROF_0301..0304` codes carry valid Tryte5 polarities.
 *
 * # Diagnostic & DAR Codes
 * - Screens `[E-FMT-0301..0304]` (`DIAG_FMT_PROF_*`).
 */                                                                                                                  // | || [B.2] DOC_FLT   ||
#[must_use]                                                                                                          // | || [B.2] MU_FLT    ||
pub fn sample_fault_fmt_profiles_probes() -> bool {                                                                  // | || [B.2] FN_FLT    ||
    let missing = Path::new("/nonexistent/omnicode/templates");                                                      // | || [B.2] FLT_P     ||
    let neg_ok = FmtTemplateSet::load_from_dir(missing).is_err()                                                     // | || [B.2] FLT_N1    ||
        && fmt_profiles_eval_status(0, 28) == FmtProfilesStatus::Rollback                                            // | || [B.2] FLT_N2    ||
        && fmt_profiles_eval_status(12, 28) == FmtProfilesStatus::Await                                              // | || [B.2] FLT_N3    ||
        && fmt_profiles_eval_status(28, 0) == FmtProfilesStatus::Halt;                                               // | || [B.2] FLT_N4    ||
    let codes_ok = DIAG_FMT_PROF_MISSING_CAP_OR_BLK.is_valid()                                                       // | || [B.2] FLT_C1    ||
        && DIAG_FMT_PROF_GEOM_OR_DOC_ERR.is_valid()                                                                  // | || [B.2] FLT_C2    ||
        && DIAG_FMT_PROF_DISK_READ_FAIL.is_valid()                                                                   // | || [B.2] FLT_C3    ||
        && DIAG_FMT_PROF_SELF_AUDIT_HALT.is_valid();                                                                 // | || [B.2] FLT_C4    ||
    neg_ok && codes_ok                                                                                             // ==| || [B.2] FLT_RET   ||
}                                                                                                                    // | || [B.2] FN_FLTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 Filter Receipt Synthesizer & Status Evaluator | Z=0 ORACLE ]--------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Synthesizes 16B `func_fmt_profiles_filter_receipt()` (`0x04`, 4 links) & grades status.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/functional/fmt/mod.rs` (`0x3F -> 0x0080`) without duplicating leaf probes.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Combines `B.1`/`B.2` screens with `fmt_profiles_proof_sheet()` into `make_filter_receipt`.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Clean Water Filter Stage-1 Receipt & Status Selector ([MIN/REQ]) ]--------------------------------- | || [B.3.1] ORC_FNS ||
// || | - - [ Group B.3.1.a: Leaf `0x04` Receipt Emitter & Pure T4 Status Selector ] - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Synthesizes the Stage-1 [`CleanWaterFilterReceipt`] for `omnicheck::fmt::profiles` (`0x04`).
 *
 * # Returns
 * 16-byte receipt (`tier_rank = 1`, `domain_mask = 0x04`, `error_code_links = 4`,
 * `earned_baton = FMT_PROFILES_BIT`) when all 4 sections hold cleanly.
 *
 * # Diagnostic & DAR Codes
 * - Links `[E-FMT-0301..0304]` (`4` presets).
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn func_fmt_profiles_filter_receipt() -> CleanWaterFilterReceipt {                                               // | || [B.3] FN_FR     ||
    let ps = fmt_profiles_proof_sheet();                                                                             // | || [B.3] FR_PS     ||
    let s1 = if sample_clean_fmt_profiles_probes() { 1 } else { -1 };                                                // | || [B.3] FR_S1     ||
    let s2 = if sample_fault_fmt_profiles_probes() { 1 } else { -1 };                                                // | || [B.3] FR_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.3] FR_S3     ||
    let s4 = if FMT_PROFILES_SEALED == 1 && ps.earned_baton != 0 && is_fmt_profiles_ready() {                        // | || [B.3] FR_S4A    ||
        1                                                                                                            // | || [B.3] FR_S4B    ||
    } else {                                                                                                         // | || [B.3] FR_S4C    ||
        -1                                                                                                           // | || [B.3] FR_S4D    ||
    };                                                                                                               // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_FUNCTIONAL, FUNC_FMT_PROFILES_BIT, FUNC_FMT_PROFILES_LINK_COUNT,                                 // | || [B.3] FR_M1     ||
        FMT_PROFILES_BIT, s1, s2, s3, s4,                                                                            // | || [B.3] FR_M2     ||
    )                                                                                                              // ==| || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
/**
 * Classifies a Stage-1 `fmt::profiles` [`CleanWaterFilterReceipt`] into [`FuncFmtProfilesStatus`].
 *
 * # Arguments
 * - `rcpt`: 16-byte [`CleanWaterFilterReceipt`] produced by [`func_fmt_profiles_filter_receipt`].
 *
 * # Returns
 * `Halt` if reserved/tier drifted, `Proceed` on clean baton, `Await` at `0`, else `Rollback`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_fmt_profiles_status(                                                                          // | || [B.3] FN_EV0    ||
    rcpt: &CleanWaterFilterReceipt,                                                                                  // | || [B.3] FN_EV1    ||
) -> FuncFmtProfilesStatus {                                                                                         // | || [B.3] FN_EV     ||
    if rcpt.tier_rank != FILTER_TIER_FUNCTIONAL || rcpt.reserved != 0 {                                              // | || [B.3] EV_H0     ||
        return FuncFmtProfilesStatus::Halt;                                                                          // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if rcpt.t4_verdict == 1 && rcpt.earned_baton != 0 {                                                              // | || [B.3] EV_P0     ||
        FuncFmtProfilesStatus::Proceed                                                                             // ==| || [B.3] EV_P1     ||
    } else if rcpt.t4_verdict == 0 {                                                                                 // | || [B.3] EV_A0     ||
        FuncFmtProfilesStatus::Await                                                                                 // | || [B.3] EV_A1     ||
    } else {                                                                                                         // | || [B.3] EV_R0     ||
        FuncFmtProfilesStatus::Rollback                                                                              // | || [B.3] EV_R1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms all 24 language templates hydrate offline cleanly with exact 143-col walls.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes clean/fault probes and `func_fmt_profiles_filter_receipt()` (`0x04`, `4`): || [B.4] INTERMED  ||
// ||   :   with zero `#[test]` attributes in Block 3 so Block 4 owns verification cleanly.                             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 functional oracle (`0x04`, 4 links) feeding                     : || [B.4] ENGINE    ||
// ||   :   `tests/functional/fmt/mod.rs` (`0x003F -> 0x0080`).                                                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Func fmt::profiles      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Fmt Profiles Functional 4x4 Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : Stage-1 functional QA for `omnicheck::fmt::profiles` (`0x04`, 4 links).        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x04`, 4 links & POD sizes.          | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `func_fmt_profiles_self_audit` cascading `profiles_self_audit()`.            | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_fmt_profiles_triad_gate` Signal Triad + 4-Signal Quad & DAR map.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Leaf Tests  : 4 `#[test]`s proving 24 profiles, missing dir, 4 `DIAG_FMT_PROF_*` & proof.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `func_fmt_profiles_proof_sheet` (16B POD -> `0x04`).           | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Audit Gate  : Tri-Audience WHY + `@audit_contract` yielding cleanly to Block 5.            | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI & Leaf Calipers | Z=0 STATIC ]-----------------------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, leaf bit `0x04`, 4 diagnostic links, 12B FlightCard & 16B ProofSheet sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if leaf identity or C-ABI POD layout ever drifts.                     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Anonymous `const _: ()` static assertions confined strictly to `A.1.1`.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Compile-Time Calipers ([MIN/REQ]) ]----------------------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Revision, Bitmask, Link Count & C-ABI POD Size Locks ] - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FUNC_FMT_PROFILES_REV == 5);                                                                 // ==| || [A.1] SA_1      ||
const _: () = assert!(FUNC_FMT_PROFILES_BIT == 0x0004 && FMT_PROFILES_BIT == 0x04);                                // ==| || [A.1] SA_2      ||
const _: () = assert!(FUNC_FMT_PROFILES_LINK_COUNT == 4);                                                          // ==| || [A.1] SA_3      ||
const _: () = assert!(std::mem::size_of::<FuncFmtProfilesFlightCard>() == 12);                                     // ==| || [A.1] SA_4      ||
const _: () = assert!(std::mem::size_of::<FuncFmtProfilesProofSheet>() == 16);                                     // ==| || [A.1] SA_5      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Leaf Self-Audit Gate | Z=0 SELF_AUDIT ]-------------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates leaf constants, seal flag, and cascades `profiles_self_audit()`.                          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-1 functional leaf from issuing a baton when `src/fmt/profiles.rs` drifts.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `FUNC_FMT_PROFILES_SEALED == 1`, `FUNC_FMT_PROFILES_MODULE_ID` & `profiles_self_audit()`.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Leaf Self-Audit Cascade ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `func_fmt_profiles_self_audit` Cascading `profiles_self_audit` ] - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Validates Stage-1 `fmt::profiles` leaf invariants and cascades [`profiles_self_audit`].
 *
 * # Returns
 * `Ok(())` when sealed, non-empty, and `profiles_self_audit()` succeeds cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` if leaf invariants or underlying `profiles_self_audit()` fail.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn func_fmt_profiles_self_audit() -> Result<(), &'static str> {                                                  // | || [A.2] FN_SA     ||
    if FUNC_FMT_PROFILES_SEALED != 1 || FUNC_FMT_PROFILES_MODULE_ID.is_empty() {                                     // | || [A.2] SA_CHK    ||
        return Err("func fmt::profiles leaf seal or id drifted");                                                    // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END1   ||
    profiles_self_audit()                                                                                          // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Signal Triad Gate & 4-Signal DAR Map | Z=0 TRIAD ]---------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Classifies live filter receipt via `func_fmt_profiles_triad_gate` & pins 4-Signal DAR mapping.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes `fmt::profiles` regressions directly to `[E-FMT-0301..0304]` for DAR triage.              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Const helper mapping `FuncFmtProfilesStatus` onto `(t4, Tryte5, escalation_code)` cleanly.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Localization Table ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `func_fmt_profiles_triad_gate` & Quad-State DAR Coordinates ] - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Signal Semantics (Catch/Throw/Tripwire)             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: +1:PROCEED -> 246/0xF6 (0) | 0:AWAIT -> 245/0xF5 (303) | -1:ROLLBACK -> 244 (301) | NULL -> 243 (304)  | || [A.3] DAR_MAP   ||
/**
 * Maps [`FuncFmtProfilesStatus`] onto `(t4_weight, tryte5_octet, dar_subcode)`.
 *
 * # Arguments
 * - `st`: Observed Stage-1 leaf status from [`eval_func_fmt_profiles_status`].
 *
 * # Returns
 * Tuple `(i8, u8, u16)` localizing Tryte5 sentinel (`243..=246`) and DAR subcode (`0/301..304`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn func_fmt_profiles_triad_gate(st: FuncFmtProfilesStatus) -> (i8, u8, u16) {                              // | || [A.3] FN_TG     ||
    match st {                                                                                                       // | || [A.3] TG_M      ||
        FuncFmtProfilesStatus::Proceed => (1, Tryte5Trunk::Proceed.as_u8(), 0),                                      // | || [A.3] TG_P      ||
        FuncFmtProfilesStatus::Await => (0, Tryte5Trunk::Await.as_u8(), 303),                                        // | || [A.3] TG_A      ||
        FuncFmtProfilesStatus::Rollback => (-1, Tryte5Trunk::Rollback.as_u8(), 301),                                 // | || [A.3] TG_R      ||
        FuncFmtProfilesStatus::Halt => (-2, Tryte5Trunk::Halt.as_u8(), 304),                                         // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Functional Tests | Z=0 TESTS ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs Sec 1 Always Pass, Sec 2 Never Fail, Sec 3 Live Polarity & Sec 4 Emergence `#[test]`s.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Exercises `src/fmt/profiles.rs` 1:1 inside Cargo's `functional_tests` binary.                       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four thin `#[test]` functions invoking Block 3 probes and Block 4/5 Proof Sheet & Flight Card.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `#[test]` Suite (`Sec 1..Sec 4`) ([MIN/REQ]) ]---------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `fmt::profiles` Stage-1 Functional Test Cases ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_fmt_profiles_sec1_always_pass_embedded_hydration() {                                                    // | || [A.4] T1_FN     ||
    assert!(sample_clean_fmt_profiles_probes());                                                                     // | || [A.4] T1_A1     ||
    let rcpt = func_fmt_profiles_filter_receipt();                                                                   // | || [A.4] T1_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_FUNCTIONAL);                                                              // | || [A.4] T1_A2     ||
    assert_eq!(rcpt.earned_baton, FMT_PROFILES_BIT);                                                                 // | || [A.4] T1_A3     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_fmt_profiles_sec2_never_fail_rejects_missing_dir() {                                                    // | || [A.4] T2_FN     ||
    assert!(sample_fault_fmt_profiles_probes());                                                                     // | || [A.4] T2_A1     ||
    assert_eq!(func_fmt_profiles_triad_gate(FuncFmtProfilesStatus::Rollback).2, 301);                                // | || [A.4] T2_A2     ||
    assert_eq!(func_fmt_profiles_triad_gate(FuncFmtProfilesStatus::Halt).2, 304);                                    // | || [A.4] T2_A3     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_fmt_profiles_sec3_invariants_four_diag_fmt_prof_polarities() {                                          // | || [A.4] T3_FN     ||
    assert_tryte5_polarity(DIAG_FMT_PROF_MISSING_CAP_OR_BLK, Tryte5Trunk::TrapBounds, -1, "0301");                   // | || [A.4] T3_A1     ||
    assert_tryte5_polarity(DIAG_FMT_PROF_GEOM_OR_DOC_ERR, Tryte5Trunk::TrapParityCrc, -1, "0302");                   // | || [A.4] T3_A2     ||
    assert_tryte5_polarity(DIAG_FMT_PROF_DISK_READ_FAIL, Tryte5Trunk::TrapBus, -1, "0303");                          // | || [A.4] T3_A3     ||
    assert_tryte5_polarity(DIAG_FMT_PROF_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0304");                            // | || [A.4] T3_A4     ||
    assert_eq!(func_fmt_profiles_filter_receipt().error_code_links, FUNC_FMT_PROFILES_LINK_COUNT);                   // | || [A.4] T3_A5     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_fmt_profiles_sec4_emergence_proof_sheet_and_commit() {                                                  // | || [A.4] T4_FN     ||
    let ps = func_fmt_profiles_proof_sheet();                                                                        // | || [A.4] T4_PS     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "func_fmt_profiles");                         // | || [A.4] T4_A1     ||
    assert!(is_func_fmt_profiles_ready());                                                                           // | || [A.4] T4_A2     ||
    let card = func_fmt_profiles_flight_card();                                                                      // | || [A.4] T4_FC     ||
    assert_eq!(commit_func_fmt_profiles_verdict(&card), Ok(FUNC_FMT_PROFILES_BIT as u32));                           // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 1x 16-Byte Proof Sheet Synthesizer | Z=0 PROOF ]------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncFmtProfilesProofSheet` from `A.1..A.4` once (`1x`).                            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Separates Validity from Soundness cleanly before Block 5 releases leaf bit `0x04`.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Monotone meet (`min`) across `sec1..sec4` with fail-closed `earned_baton = 0` on error.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Pass Proof Sheet Synthesizer ([STD]) ]------------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `func_fmt_profiles_proof_sheet` 16B POD Emitter ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes the 16-byte [`FuncFmtProfilesProofSheet`] for `functional::fmt::profiles`.
 *
 * # Returns
 * 16B `#[repr(C)]` POD releasing `(0x0004 << 16) | (sound << 8) | 0x000F` strictly when valid.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_fmt_profiles_proof_sheet() -> FuncFmtProfilesProofSheet {                                                // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_FMT_PROFILES_REV == 5 && FUNC_FMT_PROFILES_BIT == 0x0004 {                                // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S1     ||
    let sec2: i8 = if func_fmt_profiles_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let rcpt = func_fmt_profiles_filter_receipt();                                                                   // | || [A.5] PS_RC     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_func_fmt_profiles_status(&rcpt) as i8                                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_FMT_PROFILES_SEALED == 1 {                           // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else { sec3 };                                                                                                 // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let t4 = sec1.min(sec2).min(sec3).min(sec4);                                                                     // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 } else if validity == 1 { 0 } else { -1 };                   // | || [A.5] PS_SND    ||
    let esc: u16 = if validity > 0 { 0 } else if sec1 <= 0 || sec2 <= 0 { 304 } else { 301 };                        // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (u32::from(FUNC_FMT_PROFILES_BIT) << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                       // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    FuncFmtProfilesProofSheet {                                                                                      // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves all 24 template families load cleanly offline with exact 143-col geometry.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 5 calipers, `func_fmt_profiles_self_audit`, Signal Triad, 4 `#[test]`s &    : || [A.6] INTERMED  ||
// ||   :   16B `func_fmt_profiles_proof_sheet` certifying all 4 `DIAG_FMT_PROF_*` polarities inside Block 4.           : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter leaf (`0x04`) anchoring             : || [A.6] ENGINE    ||
// ||   :   `src/fmt/profiles.rs` soundness ahead of Tier-2 unit isolation (`0x003F -> 0x0080`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Leaf Readiness : `func_fmt_profiles_flight_card`, `is_func_fmt_profiles_ready`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors : Live Double-Rail & Tryte5 projectors + 4 safe-stop exits.          | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Leaf Seal      : `FUNC_FMT_PROFILES_MODULE_ID`, `FUNC_FMT_PROFILES_SEALED`.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate    : `can_commit_func_fmt_profiles`, `commit_func_fmt_profiles_verdict`.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Leaf Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncFmtProfilesFlightCard` & publishes `is_func_fmt_profiles_ready` & status port.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 `fmt::profiles` readiness telemetry O(1) while Cargo runs Block 4 `#[test]`s.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_fmt_profiles_proof_sheet()` once (`1x`) strictly on stack.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Leaf Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncFmtProfilesFlightCard`] from
 * [`func_fmt_profiles_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B flight card summarizing `fmt::profiles` Stage-1 calipers and tests.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_fmt_profiles_flight_card() -> FuncFmtProfilesFlightCard {                                                // | || [C.1] FN_FC     ||
    let ps = func_fmt_profiles_proof_sheet();                                                                        // | || [C.1] FC_PS     ||
    FuncFmtProfilesFlightCard {                                                                                      // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_F1     ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_F2     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the Stage-1 `fmt::profiles` leaf earns its `0x04` baton.
 *
 * # Returns
 * `true` strictly when [`func_fmt_profiles_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_fmt_profiles_ready() -> bool {                                                                        // | || [C.1] FN_RDY    ||
    func_fmt_profiles_proof_sheet().earned_baton != 0                                                                // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 `fmt::profiles` telemetry.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-1 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_fmt_profiles_status() -> &'static str {                                                                  // | || [C.1] FN_STS    ||
    if is_func_fmt_profiles_ready() { "READY" } else { "UNAVAILABLE" }                                               // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop exits and Macro CPI- <-> Micro -SI diagnostics.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping localizes `fmt::profiles` regressions cleanly before `functional/fmt/mod.rs` rolls.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- src/fmt/profiles.rs` via `0301..0304`.   | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 `fmt::profiles` screens pass; leaf bit `0x04`, 4 coded links )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Functional leaf rests cleanly at 0:AWAIT `E-FMT-0303` )                             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Profile/template drift -> reverse-walk Closing <-- Audit back to `E-FMT-0301` )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or failed `profiles_self_audit` -> `E-FMT-0304` )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncFmtProfilesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncFmtProfilesFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_fmt_profiles_rail_label(                                                                   // | || [C.2] FN_PRL0   ||
    card: &FuncFmtProfilesFlightCard,                                                                                // | || [C.2] FN_PRL1   ||
) -> &'static str {                                                                                                  // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncFmtProfilesStatus::Halt as i8) { "TRIP:HALT" }                   // | || [C.2] PRL_H     ||
    else if card.micro_si == (FuncFmtProfilesStatus::Rollback as i8) { "THROW:ROLLBACK" }                            // | || [C.2] PRL_R     ||
    else if card.micro_si == (FuncFmtProfilesStatus::Await as i8) { "CLEAR:AWAIT" }                                  // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`FuncFmtProfilesFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: 12-byte [`FuncFmtProfilesFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Tryte5 sentinel octet matching `Tryte5Trunk::{Halt, Rollback, Await, Proceed}`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_fmt_profiles_tryte5(card: &FuncFmtProfilesFlightCard) -> u8 {                              // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncFmtProfilesStatus::Halt as i8) {                                 // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (FuncFmtProfilesStatus::Rollback as i8) {                                             // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (FuncFmtProfilesStatus::Await as i8) {                                                // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity Seal & Earned Baton | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FUNC_FMT_PROFILES_MODULE_ID` matching Block 1 `@id` & `FUNC_FMT_PROFILES_SEALED` (`1`).  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `tests/functional/fmt/mod.rs` to pin leaf closure at compile time (`0x04`).                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Leaf Identity Constant & Seal Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Leaf ID & Seal Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identity matching Block 1 `@id` for `functional.fmt.profiles`.
 *
 * # Value & Invariants
 * Verified non-empty inside Block 4 `A.2` `func_fmt_profiles_self_audit()`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const FUNC_FMT_PROFILES_MODULE_ID: &str =                                                                        // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.tests.functional.fmt.profiles";                                             // | || [C.3] SEAL_ID   ||
/**
 * Compile-time verification baton certifying Stage-1 `fmt::profiles` leaf closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1u32`; checked by `can_commit_func_fmt_profiles`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const FUNC_FMT_PROFILES_SEALED: u32 = 1;                                                                       // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf Commit Gate & @closing_contract | Z=0 COMMIT ]------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_fmt_profiles` & `commit_*_verdict`).            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases child leaf bit `0x04` ONLY when all 4 functional sections clear with zero padding drift.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_fmt_profiles` checks 12B POD pins; `commit_*_verdict` returns `Ok(0x04)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Child Leaf Bit Emitter ([STD]) ]-------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Stage-1 Leaf Gate ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf bit `0x04`.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncFmtProfilesFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and all 4 functional sections hold.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_fmt_profiles(card: &FuncFmtProfilesFlightCard) -> bool {                                // | || [C.4] FN_CAN    ||
    FUNC_FMT_PROFILES_SEALED == 1 && !FUNC_FMT_PROFILES_MODULE_ID.is_empty()                                         // | || [C.4] CAN_SLD   ||
        && card.static_asserts == 5 && card.unit_tests == 4 && card.sections == 4                                    // | || [C.4] CAN_CNT   ||
        && card.macro_cpi > 0 && card.micro_si >= (FuncFmtProfilesStatus::Await as i8)                               // | || [C.4] CAN_MC    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_func_fmt_profiles`] before releasing leaf bit `0x04`.
 *
 * # Arguments
 * - `card`: 12-byte [`FuncFmtProfilesFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(0x04)` when `card` clears Commit Law.
 *
 * # Errors
 * Returns `Err("0304")` on halt or `Err("0301")` on rollback.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_fmt_profiles_verdict(                                                                       // | || [C.4] FN_CMT0   ||
    card: &FuncFmtProfilesFlightCard,                                                                                // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if !can_commit_func_fmt_profiles(card) {                                                                         // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncFmtProfilesStatus::Halt as i8) {                             // | || [C.4] CMT_H     ||
            return Err("0304");                                                                                      // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err("0301");                                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FUNC_FMT_PROFILES_BIT as u32)                                                                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to DAR triage.         | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 24 formatter profiles load cleanly offline before unit tests run.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Feeds 12B `FuncFmtProfilesFlightCard` from Block 4 `A.5` (`1x`), projects        : || [C.5] INTERMED  ||
// ||   :   Double-Rail/Tryte5 & releases leaf bit `0x04` (`4` coded links) into `functional/fmt/mod.rs`.               : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter leaf closing `src/fmt/profiles.rs`           : || [C.5] ENGINE    ||
// ||   :   surface verification with ALGO-02 V2 3rd key witness ahead of Tier-2 unit mirrors (`0x003F -> 0x0080`).     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Stage-1 `fmt::profiles` clears all 4 `DIAG_FMT_PROF_*` codes (`0x04`).     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Functional `fmt::profiles` leaf rests calmly at Tryte5 245 without loss.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Profile drift localizes cleanly back to `fmt::profiles` via `0301`.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit halts leaf closed via `0304`.                 : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 31:37 (open:WEB) [C56.20[--+-+]]                                                     : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
