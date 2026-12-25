// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional Hub: core/ (`0x01`)   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-heap functional hub chassis & seams. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Mod-Hub Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/functional/core/mod.rs                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.functional.core                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Convergence Hub (`src/core.rs`, `0x01 -> 0x0008`) | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Hub Seams ([MIN/REQ]) ]------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omnicheck::core` Tier-1 Convergence Hub)                   | || [M.4] SYSTEM    ||
// || | @role          Converge `core_kernel` Functional Receipt (`0x01`) Into Rung-3 Stage-1 Baton `0x0008`            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Zero-Heap Tier-1 Functional Hub)                  | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | zero-heap | Rust 2024 | zero_unsafe | repr_c                                         | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only Clean Water Filter rollup (`0x01 -> CORE_BATON_RUNG3 0x0008`)                    | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (core_kernel) | IDEAL=0x01 (1 leaf) | MAX=16B Filter Receipt           | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.mod_hub schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         children: core_kernel | parent: tests/functional/main.rs | common/                               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly zero heap allocation inside `mod.rs`; converges 16B `CleanWaterFilterReceipt` PODs.  | || [M.6] INVAR 2   ||
// || |                3. Releases Rung-3 Stage-1 baton `CORE_BATON_RUNG3` (`0x0008`) only when `0x01` clears.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 18:9                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Hath walked in my statutes, and hath kept my judgments, to deal truly; he is just, he shall surely live,   : || [Z:-1] KJV_TXT  ||
// ||   :    saith the Lord GOD."                                                                                       : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Mark 14:59                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Even so, their testimony did not agree."                                                                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C85.203[+000+]] (Ezekiel 18:9) | [C102.35[-0-++]] (Mark 14:59) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Core kernel functional screening converges on stack into the Rung-3 Stage-1 baton              : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fa9616811792a228e10868ac:3185e6e401cf96428fc31c6ae9978a61f890a82b3d644828      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gathers the Stage-1 checks for `src/core.rs` into one clean pass/fail gate so        : || [M.8] HUMAN     ||
// ||   :     Tier-2 unit tests never run over broken core hygiene primitives.                                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `core_kernel` and converges `0x01` + `core_proof_sheet(true)` into      : || [M.8] INTERMED  ||
// ||   :     `func_core_filter_receipt()` releasing `CORE_BATON_RUNG3` (`0x0008`).                                     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-heap `rust_mod_hub` implementing Clean Water Filter Stage-1      : || [M.8] ENGINE    ||
// ||   :     folder convergence (`E-CORE-1001..1009`, `tier_rank = 1`) feeding `tests/functional/main.rs`.             : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded mod-hub ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-1 Core Hub DAG & Masks       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 Child Mods | O.3 Bitmasks | O.4 Hub Card | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional Core Hub Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.mod_hub : Zero-heap Tier-1 functional hub converging `core_kernel` (`0x01`).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Hub Rustdoc & Allow  : Closed `/*! ... */` hub doc + `#![allow(dead_code)]`.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Child Mods  : Mounts `core_kernel` cleanly on stack (`zero_heap=true`).           | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Baton Bitmask Pins   : Rev 5, leaf bit `0x01` & full `0x01` convergence mask.              | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Hub Card & Proof     : `FuncCoreStatus`, 12B FlightCard & 16B ProofSheet PODs.             | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hub Multi-Line Rustdoc & Dead-Code Allowance | Z=0 THRESHOLD ]-----------------------------------------+ || [O.1] HUB_DOC   ||
// || | DOC: WHAT - Documents the zero-heap Tier-1 functional convergence hub for `omnicheck::core`.                    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Converges `core_kernel` (`0x01`) + `core_proof_sheet(true)` into Stage-1 Rung-3 baton (`0x0008`).   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` multi-line docs + `#![allow(dead_code)]` cleanly inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Hub Documentation & Allow Latch ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Functional Core Hub Header & Clean Water Filter Role ] - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Zero-heap Tier-1 functional convergence hub for `omnicheck::core` (`0x01 -> 0x0008`).
 *
 * # Clean Water Filter Convergence
 * Collects the 16B [`CleanWaterFilterReceipt`] POD from `core_kernel` (`0x01`) and crate
 * `core_proof_sheet(true)` into [`func_core_filter_receipt`].
 */                                                                                                                  // | || [O.1] HUB_DOC7  ||
#![allow(dead_code)]                                                                                               // ==| || [PIN] ALLOW_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Child Functional Module Firewall | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `core_kernel` downward + zero-heap stack imports from `crate::common` & `omnicheck::core`.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tests/functional/core/mod.rs` purely stack-allocated (`zero_heap=true`) with zero cycles.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Single `pub mod core_kernel` mount paired with stack-only POD helpers inside `O.2.1`.               | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Mounted Functional Leaf & Zero-Heap Imports ([MIN/REQ]) ]------------------------------------------ | || [O.2.1] MOD_LIST||
// || | - - [ Group O.2.1.a: Ordered Functional Leaf (`core_kernel`) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    CleanWaterFilterReceipt, FILTER_TIER_FUNCTIONAL, FILTER_TIER_UNIT, can_advance_filter_stage,                     // | || [O.2] USE_C1    ||
    make_filter_receipt,                                                                                             // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::core::{                                                                                               // | || [O.2] USE_K0    ||
    CORE_BATON_RUNG3, CORE_SEALED, core_proof_sheet, core_self_audit, is_core_ready,                                 // | || [O.2] USE_K1    ||
};                                                                                                                   // | || [O.2] USE_KE    ||
/** Functional Clean Water Filter leaf screening `src/core.rs` (`0x01`). */                                          // | || [O.2] DOC_CK    ||
pub mod core_kernel;                                                                                               // ==| || [O.2] MOD_CK    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Hub Revision & Baton Bitmask Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks hub Rev 5, child bit `0x01` & full `0x01` functional core convergence mask.                   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves `src/core.rs` holds a verified Stage-1 leaf before releasing Rung-3 baton `0x0008`.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions before runtime tests run.                      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hub ABI & Cumulative Functional Core Masks ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] MASKS   ||
// || | - - [ Group O.3.1.a: Core Kernel Leaf Bit & Complete 0x01 Mask ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Functional core hub interface ABI revision pin (`Rev 5`). */                                                     // | || [O.3] DOC_REV   ||
pub const FUNC_CORE_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Earned child bit assigned to `core_kernel` (`0x01`). */                                                          // | || [O.3] DOC_B1    ||
pub const FUNC_CORE_BIT_KERNEL: u32 = core_kernel::FUNC_CORE_KERNEL_BIT as u32;                                      // | || [PIN] BIT_01    ||
/** Complete cumulative functional core mask certifying `core_kernel` (`0x01`). */                                   // | || [O.3] DOC_FULL  ||
pub const FUNC_CORE_FULL_MASK: u32 = FUNC_CORE_BIT_KERNEL;                                                         // ==| || [PIN] MASK=0x01 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hub Quad-State Status, 12B Rollup Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncCoreStatus`, 12B `FuncCoreFlightCard` & 16B `FuncCoreProofSheet` PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact missing functional core leaf bits to `tests/functional/main.rs` on stack.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layouts pinned strictly to `12` and `16` bytes in Block 4 `A.1` static calipers.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Hub T4 Enum, 12B Flight Card & 16B Proof Sheet Records ([STD]) ]----------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: FuncCoreStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Tier-1 functional `core/` baton convergence (`+1/0/-1/-2`). */                         // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncCoreStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** Functional `core_kernel` leaf passed and converged (`0x01 -> 0x0008`). */                                    // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial functional core readiness resting calmly (`0:AWAIT`). */                                             // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Zero active core functional leaves passed (`-1:ROLLBACK`). */                                                // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Expected mask zero or hub self-audit invariant tripped (`NULL:HALT`). */                                     // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` zero-padding Functional Core Hub Flight Card POD. */                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncCoreFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Observed bitmask of passing core functional leaves (`0x00..=0x01`). */                                       // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected full bitmask required for `+1:PROCEED` (`0x01`). */                                                 // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail hub verdict (`+1`, `0`, `-1`, `-2`). */                                                       // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of mounted child functional leaves (`1`). */                                                           // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size. */                                          // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` zero-padding Functional Core Hub Proof Sheet POD. */                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncCoreProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Rung-3 Stage-1 baton (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else hub DAR subcode (`1` or `2`). */                                                       // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static child seals and masks verdict (`+1` or `-2`). */                                            // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 leaf convergence + Rung-3 proof verdict (`+1` or `-2`). */                                         // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 active vs expected mask verdict (`+1`, `0`, `-1`, or `-2`). */                                     // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness invariant verdict (`+1`, `0`, `-1`, or `-2`). */                                // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Gathers core engine checks into one clear Stage-1 pass/fail doorway.                   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `core_kernel` and pins `0x01` masks before Block 3 converges into         : || [O.5] INTERMED  ||
// ||   :   `func_core_filter_receipt()` releasing `CORE_BATON_RUNG3` (`0x0008`).                                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap downward-DAG `rust_mod_hub` implementing Stage-1 Clean Water  : || [O.5] ENGINE    ||
// ||   :   Filter convergence (`0x01 -> CORE_BATON_RUNG3`) with exact 12B/16B `#[repr(C)]` PODs.                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_heap=true | repr_c=true | zero_unsafe=true : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Core Functional Re-Exports & Rollup       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Re-Exports | [B.2] Convergence | [B.3] Hub Status | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.mod_hub | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Curated Facade    : Explicit named `pub use` leaf receipt export (`0x01`).         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Filter Convergence: `func_core_active_mask` & `func_core_filter_receipt`.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Hub Status Eval   : `func_core_eval_status` translating masks into T4 verdicts.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Zero-heap split-orchestrator boundary + `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Curated Child Functional Receipt Re-Export | Z=0 FACADE ]-------------------------------------+ || [B.1] REEXPORTS ||
// || | DOC: WHAT - Publishes explicit leaf filter-receipt function from `core_kernel`.                                 | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/functional/main.rs` inspect both leaf and folder convergence cleanly.                   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` re-export with zero glob imports and zero heap allocation.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Named Leaf Receipt Re-Export Surface ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] PUB_USE ||
// || | - - [ Group B.1.1.a: Curated Per-File Core Functional Export ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
pub use self::core_kernel::func_core_kernel_filter_receipt;                                                        // ==| || [B.1] EXP_CK    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass Stage-1 Core Folder Convergence | Z=0 BATON_ROLLUP ]----------------------------+ || [B.2] MASK_ROLL ||
// || | DOC: WHAT - Rolls `core_kernel` leaf receipt into `0x01` and `func_core_filter_receipt()`.                      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Realizes Clean Water Filter Stage-1 convergence inside `core/mod.rs` with zero heap allocation.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `core_kernel` receipt + `core_proof_sheet(true)` and releases `CORE_BATON_RUNG3`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Leaf Mask Aggregator & Stage-1 Convergence Receipt ([MIN/REQ]) ]----------------------------------- | || [B.2.1] AGG_FN  ||
// || | - - [ Group B.2.1.a: Single-Pass Convergence Into Rung-3 Baton 0x0008 ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Aggregates passing Stage-1 core functional leaves once (`1x`) into `0x00..=0x01`.
 */                                                                                                                  // | || [B.2] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.2] MSK_MU    ||
pub fn func_core_active_mask() -> u32 {                                                                              // | || [B.2] FN_MSK    ||
    let mut mask: u32 = 0;                                                                                           // | || [B.2] MSK_INIT  ||
    let r_k = core_kernel::func_core_kernel_filter_receipt();                                                        // | || [B.2] R_K       ||
    if r_k.earned_baton != 0 && r_k.t4_verdict >= 0 { mask |= FUNC_CORE_BIT_KERNEL; }                                // | || [B.2] SET_K     ||
    mask                                                                                                           // ==| || [B.2] RET_MSK   ||
}                                                                                                                    // | || [B.2] FN_MSKE   ||
/**
 * Converges `core_kernel` receipt + `core_proof_sheet(true)` into [`CleanWaterFilterReceipt`].
 *
 * Releases `CORE_BATON_RUNG3` (`0x0008`) strictly when leaf `0x01` and Rung 3 hold cleanly.
 */                                                                                                                  // | || [B.2] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.2] MU_FR     ||
pub fn func_core_filter_receipt() -> CleanWaterFilterReceipt {                                                       // | || [B.2] FN_FR     ||
    let r_k = core_kernel::func_core_kernel_filter_receipt();                                                        // | || [B.2] FR_K      ||
    let ps = core_proof_sheet(true);                                                                                 // | || [B.2] FR_PS     ||
    let dom: u16 = if r_k.earned_baton != 0 { r_k.domain_mask } else { 0 };                                          // | || [B.2] FR_DK     ||
    let s1 = if dom == FUNC_CORE_FULL_MASK as u16 { 1 } else { -1 };                                                 // | || [B.2] FR_S1     ||
    let s2 = if r_k.sec2_fail_guard > 0 { 1 } else { -1 };                                                           // | || [B.2] FR_S2     ||
    let s3 = if ps.validity == 1 && ps.criteria_mask == 0x000F { 1 } else { -1 };                                    // | || [B.2] FR_S3     ||
    let s4 = if CORE_SEALED == 1 && ps.earned_baton != 0 && is_core_ready() {                                        // | || [B.2] FR_S4A    ||
        1                                                                                                            // | || [B.2] FR_S4B    ||
    } else {                                                                                                         // | || [B.2] FR_S4C    ||
        -1                                                                                                           // | || [B.2] FR_S4D    ||
    };                                                                                                               // | || [B.2] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.2] FR_M0     ||
        FILTER_TIER_FUNCTIONAL,                                                                                      // | || [B.2] FR_M1     ||
        dom,                                                                                                         // | || [B.2] FR_M2     ||
        r_k.error_code_links,                                                                                        // | || [B.2] FR_M3     ||
        CORE_BATON_RUNG3,                                                                                            // | || [B.2] FR_M4     ||
        s1,                                                                                                          // | || [B.2] FR_M5     ||
        s2,                                                                                                          // | || [B.2] FR_M6     ||
        s3,                                                                                                          // | || [B.2] FR_M7     ||
        s4,                                                                                                          // | || [B.2] FR_M8     ||
    )                                                                                                                // | || [B.2] FR_ME     ||
}                                                                                                                    // | || [B.2] FN_FRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Hub Readiness Verdict Selector | Z=0 SELECTOR ]------------------------------------------+ || [B.3] SELECTOR  ||
// || | DOC: WHAT - Maps observed core functional leaf mask against `expected_mask` into `FuncCoreStatus`.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure mask evaluation separate from Block 4 self-audit and Block 5 Flight Card output.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` returning `Halt` (`expected==0`), `Proceed`, `Rollback`, or `Await`.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Mask-to-T4 Verdict Translator ([STD]) ]------------------------------------------------------------ | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Pure Bitmask Classification ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies an observed functional core leaf mask against `expected` into [`FuncCoreStatus`].
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] EV_MU     ||
pub const fn func_core_eval_status(active: u32, expected: u32) -> FuncCoreStatus {                                   // | || [B.3] FN_EV     ||
    if expected == 0 {                                                                                               // | || [B.3] EXP_ZERO  ||
        return FuncCoreStatus::Halt;                                                                                 // | || [B.3] RET_HALT  ||
    }                                                                                                                // | || [B.3] EXP_END   ||
    if (active & expected) == expected {                                                                             // | || [B.3] FULL_CHK  ||
        FuncCoreStatus::Proceed                                                                                    // ==| || [B.3] RET_PRO   ||
    } else if active == 0 {                                                                                          // | || [B.3] NONE_CHK  ||
        FuncCoreStatus::Rollback                                                                                     // | || [B.3] RET_RB    ||
    } else {                                                                                                         // | || [B.3] PART_ELS  ||
        FuncCoreStatus::Await                                                                                      // ==| || [B.3] RET_AW    ||
    }                                                                                                                // | || [B.3] FULL_END  ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns the core functional check into one clean pass/fail filter receipt.               : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `func_core_kernel_filter_receipt` and converges `0x01` into           : || [B.4] INTERMED  ||
// ||   :   `CORE_BATON_RUNG3` (`0x0008`) strictly on stack (`zero_heap=true`) for `tests/functional/main.rs`.          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap downward-DAG `split_orchestrator` realizing Clean Water       : || [B.4] ENGINE    ||
// ||   :   Filter Stage-1 convergence over `src/core.rs` with exact 16B receipt PODs.                                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | zero_unsafe=true | no_leak=true | audience=tri                               : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Func core/ Hub Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Functional Core Hub 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Zero-heap Stage-1 hub QA, Signal Triad, 4 `#[test]`s & 16B Proof Sheet.          | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning `0x01` bit, child seal & 12B/16B PODs.       | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `func_core_self_audit` cascading `core_kernel` & Rung-3 `core_self_audit`.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `func_core_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Hub Tests   : 4 zero-heap `#[test]` functions converging `0x01 -> 0x0008` cleanly.         | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `func_core_proof_sheet` (16B POD, `0x0008` baton relay).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_mod_hub_qa`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x01 -> 0x0008`) | 0:AWAIT | -1:ROLLBACK | NULL:HALT (`expected == 0` / audit).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Hub Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, `0x01` mask, child seal & 12B/16B POD sizes.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if leaf bit or Rung-3 baton/POD sizes ever drift.                     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost compile-time calipers verified by `rustc` before any Stage-1 functional test runs.        | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Bitmask, Child Seal & POD Calipers ([MIN/REQ]) ]-------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Functional Core Hub Invariants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FUNC_CORE_REV == 5 && FUNC_CORE_FULL_MASK == 0x01);                                          // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DISJ_0    ||
    FUNC_CORE_BIT_KERNEL.count_ones() == 1 && FUNC_CORE_FULL_MASK.count_ones() == 1                                  // | || [A.1] DISJ_1    ||
);                                                                                                                 // ==| || [A.1] DISJ_PIN  ||
const _: () = assert!(CORE_SEALED == 1 && core_kernel::FUNC_CORE_KERNEL_SEALED == 1);                              // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(core::mem::size_of::<FuncCoreFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<FuncCoreProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (FuncCoreStatus::Proceed as i8) == 1 && (FuncCoreStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (FuncCoreStatus::Rollback as i8) == -1 && (FuncCoreStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Zero-Heap Cascading Hub Self-Audit) | Z=0 RUNTIME PROBE ]-----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Cascades `core_kernel` leaf self-audit and crate `core_self_audit()` cleanly on stack.              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Stage-1 hub convergence can never hide a broken core leaf or invalid mask classification.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Short-circuits on first child failure with zero heap allocation inside `tests/functional/core/`.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Cascading Leaf Self-Audit Probe ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Crate & Leaf Self-Audit Cascade + Mask Mapping ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Cascades non-destructive self-audits across `core_self_audit()` and `core_kernel`.
 *
 * # Errors
 * Returns the first static diagnostic error if the leaf or mask check fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn func_core_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    if core_self_audit().is_err() {                                                                                  // | || [A.2] SA_CR     ||
        return Err("[E-CORE-1009] src/core.rs self-audit failed");                                                   // | || [A.2] SA_CRE    ||
    }                                                                                                                // | || [A.2] SA_CREE   ||
    core_kernel::func_core_kernel_self_audit()?;                                                                     // | || [A.2] SA_CK     ||
    let fm = FUNC_CORE_FULL_MASK;                                                                                    // | || [A.2] SA_FM     ||
    if func_core_eval_status(fm, fm) != FuncCoreStatus::Proceed                                                      // | || [A.2] SA_M0     ||
        || func_core_eval_status(fm, 0x03) != FuncCoreStatus::Await                                                  // | || [A.2] SA_M1     ||
        || func_core_eval_status(0, fm) != FuncCoreStatus::Rollback                                                  // | || [A.2] SA_M2     ||
        || func_core_eval_status(fm, 0) != FuncCoreStatus::Halt                                                      // | || [A.2] SA_M3     ||
    {                                                                                                                // | || [A.2] SA_MB     ||
        return Err("[E-CORE-1009] functional core hub mask mapping drifted");                                        // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_ME     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `func_core_triad_gate` over `expected_mask` and pins 4-Signal Quad + O(1) `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when hub self-audit trips before passing `0x0008` upward to `main.rs`.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `func_core_self_audit()` then evaluates live `func_core_active_mask()` cleanly on stack.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Hub Signal Triad Gate & DAR Coordinates ([STD]) ]-------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Stage-1 functional `core/` hub Signal Triad gate against `expected_mask`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn func_core_triad_gate(expected_mask: u32) -> FuncCoreStatus {                                                  // | || [A.3] TRIAD_FN  ||
    if func_core_self_audit().is_err() {                                                                             // | || [A.3] GATE_WIRE ||
        return FuncCoreStatus::Halt;                                                                                 // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    func_core_eval_status(func_core_active_mask(), expected_mask)                                                  // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Functional Core Hub Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_masks@R20 | A.2=core_kernel@R10 | A.3=triad_gate@R15 | A.4=hub_convergence@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four Zero-Heap Functional Convergence Tests | Z=0 HUB_TESTS ]---------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes 4 zero-heap `#[test]` functions proving `0x01 -> 0x0008` convergence and Tier-2 handoff.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies that `core/mod.rs` unites `core_kernel` into one valid Clean Water Filter baton.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed via `cargo test --test functional_tests core::` strictly on stack (`zero_heap=true`).      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Stage-1 Hub Convergence Tests ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_func_core_hub_sec1_always_pass_convergence() {                                                               // | || [A.4] SEC1_PASS ||
    let rcpt = func_core_filter_receipt();                                                                           // | || [A.4] T1_RC     ||
    assert_eq!(func_core_active_mask(), FUNC_CORE_FULL_MASK);                                                        // | || [A.4] T1_MSK    ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_FUNCTIONAL);                                                              // | || [A.4] T1_TR     ||
    assert_eq!(rcpt.domain_mask, FUNC_CORE_FULL_MASK as u16);                                                        // | || [A.4] T1_DM     ||
    assert_eq!(rcpt.earned_baton, CORE_BATON_RUNG3);                                                                 // | || [A.4] T1_BT     ||
    assert_eq!(rcpt.t4_verdict, 1);                                                                                  // | || [A.4] T1_T4     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_UNIT));                                                      // | || [A.4] T1_ADV    ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_func_core_hub_sec2_never_fail_withholds_on_zero_or_partial() {                                               // | || [A.4] SEC2_FAIL ||
    let fm = FUNC_CORE_FULL_MASK;                                                                                    // | || [A.4] T2_FM     ||
    assert_eq!(func_core_eval_status(0, fm), FuncCoreStatus::Rollback);                                              // | || [A.4] T2_RB     ||
    assert_eq!(func_core_eval_status(fm, 0x03), FuncCoreStatus::Await);                                              // | || [A.4] T2_AW     ||
    assert_eq!(func_core_eval_status(fm, 0), FuncCoreStatus::Halt);                                                  // | || [A.4] T2_HT     ||
    let bad_ps = func_core_proof_sheet(0);                                                                           // | || [A.4] T2_PS     ||
    assert_eq!(bad_ps.earned_baton, 0);                                                                              // | || [A.4] T2_PB     ||
    assert_eq!(bad_ps.escalation_code, 2);                                                                           // | || [A.4] T2_PE     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_func_core_hub_sec3_invariants_masks_links_and_id() {                                                         // | || [A.4] SEC3_INV  ||
    let rcpt = func_core_filter_receipt();                                                                           // | || [A.4] T3_RC     ||
    assert_eq!(rcpt.error_code_links, 9);                                                                            // | || [A.4] T3_LK     ||
    assert_eq!(rcpt.reserved, 0);                                                                                    // | || [A.4] T3_PD     ||
    assert_eq!(FUNC_CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.functional.core");                    // | || [A.4] T3_ID     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_func_core_hub_sec4_emergence_proof_and_commit() {                                                            // | || [A.4] SEC4_EMER ||
    let ps = func_core_proof_sheet(FUNC_CORE_FULL_MASK);                                                             // | || [A.4] T4_PS     ||
    let card = func_core_flight_card();                                                                              // | || [A.4] T4_FC     ||
    assert_eq!(ps.validity, 1);                                                                                      // | || [A.4] T4_VL     ||
    assert_eq!(ps.criteria_mask, 0x000F);                                                                            // | || [A.4] T4_CM     ||
    assert_ne!(ps.earned_baton, 0);                                                                                  // | || [A.4] T4_EB     ||
    assert_eq!(func_core_triad_gate(FUNC_CORE_FULL_MASK), FuncCoreStatus::Proceed);                                  // | || [A.4] T4_TG     ||
    assert_eq!(project_func_core_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T4_RL     ||
    assert_eq!(project_func_core_missing_mask(&card), 0);                                                            // | || [A.4] T4_MM     ||
    assert_eq!(commit_func_core_baton(&card), Ok(CORE_BATON_RUNG3));                                                 // | || [A.4] T4_CB     ||
    assert!(is_func_core_ready() && func_core_status() == "READY");                                                  // | || [A.4] T4_RD     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Zero-Heap Stage-1 Hub Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncCoreProofSheet` evaluating `core_kernel` & Rung-3 proof once (`1x`).           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Hands Block 5 one verified Stage-1 POD without re-running hygiene scans per caller query.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`func_core_flight_card`) & `C.4` (`commit_func_core_baton`).          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Functional Core Hub Proof Sheet Synthesizer ([STD]) ]-------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `func_core_proof_sheet` & Baton Interlock ] - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `core_kernel` and `core_proof_sheet(true)` once (`1x`) into [`FuncCoreProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_core_proof_sheet(expected_mask: u32) -> FuncCoreProofSheet {                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if FUNC_CORE_REV == 5                                                                             // | || [A.5] PS_S1A    ||
        && CORE_SEALED == 1                                                                                          // | || [A.5] PS_S1B    ||
        && core_kernel::FUNC_CORE_KERNEL_SEALED == 1                                                                 // | || [A.5] PS_S1C    ||
    {                                                                                                                // | || [A.5] PS_S1D    ||
        1                                                                                                            // | || [A.5] PS_S1E    ||
    } else {                                                                                                         // | || [A.5] PS_S1F    ||
        -2                                                                                                           // | || [A.5] PS_S1G    ||
    };                                                                                                               // | || [A.5] PS_S1H    ||
    let k_ps = core_kernel::func_core_kernel_proof_sheet();                                                          // | || [A.5] PS_KP     ||
    let c_ps = core_proof_sheet(true);                                                                               // | || [A.5] PS_CP     ||
    let active: u32 = if k_ps.earned_baton != 0 { FUNC_CORE_BIT_KERNEL } else { 0 };                                 // | || [A.5] PS_ACT    ||
    let sec2: i8 = if active == FUNC_CORE_FULL_MASK && c_ps.earned_baton != 0 { 1 } else { -2 };                     // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        func_core_eval_status(active, expected_mask) as i8                                                           // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        FuncCoreStatus::Halt as i8                                                                                   // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && FUNC_CORE_SEALED == 1 {                                   // | || [A.5] PS_S4A    ||
        1                                                                                                            // | || [A.5] PS_S4B    ||
    } else {                                                                                                         // | || [A.5] PS_S4C    ||
        sec3                                                                                                         // | || [A.5] PS_S4D    ||
    };                                                                                                               // | || [A.5] PS_S4     ||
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
    };                                                                                                               // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_SND    ||
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 || expected_mask == 0 {                                                         // | || [A.5] PS_E2     ||
        2                                                                                                            // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        1                                                                                                            // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CORE_BATON_RUNG3 << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    FuncCoreProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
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
        reserved: 0,                                                                                                 // | || [A.5] PS_LPD    ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the core kernel functional screen passed cleanly before unit tests begin.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks `0x01` mask, cascades `core_kernel` self-audit, runs 4 stack-only          : || [A.6] INTERMED  ||
// ||   :   `#[test]` convergence checks & synthesizes `func_core_proof_sheet` (`0x0008`).                              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap `rust_mod_hub_qa` bench (`0x01 -> 0x0008`) verifying Stage-1  : || [A.6] ENGINE    ||
// ||   :   Clean Water Filter convergence and monotone Tier-2 advancement (`can_advance_filter_stage`).                : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=tests | subsystems=3            : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : `func_core_flight_card`, `is_func_core_ready` & status port.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / missing-mask projectors + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `FUNC_CORE_MODULE_ID`, `FUNC_CORE_SEALED` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_core`, `commit_func_core_baton` & contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Functional Core Hub Flight Card & Readiness | Z=0 EXEC ]-----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `FuncCoreFlightCard` & publishes `is_func_core_ready` & `func_core_status`.           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/functional/main.rs` one O(1) zero-heap readiness port for `src/core.rs` (`0x0008`).    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `func_core_proof_sheet(FUNC_CORE_FULL_MASK)` once (`1x`) cleanly on stack.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`FuncCoreFlightCard`] from [`func_core_proof_sheet`] (`1x`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_core_flight_card() -> FuncCoreFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = func_core_proof_sheet(FUNC_CORE_FULL_MASK);                                                             // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton != 0 && ps.t4_verdict == 1 {                                                     // | || [C.1] FC_ACTA   ||
        FUNC_CORE_FULL_MASK                                                                                          // | || [C.1] FC_ACTB   ||
    } else {                                                                                                         // | || [C.1] FC_ACTC   ||
        func_core_active_mask()                                                                                      // | || [C.1] FC_ACTD   ||
    };                                                                                                               // | || [C.1] FC_ACTE   ||
    FuncCoreFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        active_mask: active,                                                                                         // | || [C.1] FC_AM     ||
        expected_mask: FUNC_CORE_FULL_MASK,                                                                          // | || [C.1] FC_EM     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        child_count: 1,                                                                                              // | || [C.1] FC_CNT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `core_kernel` converges into `CORE_BATON_RUNG3` (`0x0008`).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_core_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    func_core_proof_sheet(FUNC_CORE_FULL_MASK).earned_baton != 0                                                     // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 functional core hub diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_core_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_func_core_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 hub proof onto 4 safe-stop exits and Macro CPI- <-> Micro -SI diagnostics.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping isolates any broken core surface before Tier-2 unit tests run over Rung 3.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Child Leaf` to exact missing bit.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( `core_kernel` passes; active_mask == 0x01 -> CORE_BATON_RUNG3 0x0008 )              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial leaf readiness rests calmly at 0:AWAIT without faking folder closure )      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active leaves -> Closing <-- Audit localization back to `core_kernel` )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken mask or failed `func_core_self_audit` locks functional hub closed )          | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`FuncCoreFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_core_rail_label(card: &FuncCoreFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (FuncCoreStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (FuncCoreStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (FuncCoreStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected core functional leaves missing from `card`.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_func_core_missing_mask(card: &FuncCoreFlightCard) -> u32 {                                      // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FUNC_CORE_MODULE_ID` matching Block 1 `@id` & `FUNC_CORE_SEALED` joint baton (`1`).      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/functional/main.rs` anchor Rung-3 Stage-1 convergence at compile time (`0x0008`).       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated identifier for the Stage-1 functional `core/` hub. */                                    // | || [C.3] DOC_ID    ||
pub const FUNC_CORE_MODULE_ID: &str =                                                                                // | || [C.3] ID_0      ||
    "omnicode.track7.validator.omnicheck.tests.functional.core";                                                     // | || [C.3] SEAL_ID   ||
/** Earned compile-time joint baton certifying Stage-1 core convergence (`1`). */                                    // | || [C.3] DOC_SLD   ||
pub const FUNC_CORE_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_func_core` & `commit_func_core_baton`).              | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-3 Stage-1 baton `0x0008` ONLY when `core_kernel` converges cleanly on stack.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_func_core` checks 12B POD pins; `commit_func_core_baton` returns `Ok(0x0008)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Rung-3 Baton Releaser ([STD]) ]-------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-3 `0x0008`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_core(card: &FuncCoreFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    FUNC_CORE_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !FUNC_CORE_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.expected_mask == FUNC_CORE_FULL_MASK                                                                 // | || [C.4] CAN_EXP   ||
        && project_func_core_missing_mask(card) == 0                                                                 // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (FuncCoreStatus::Proceed as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically checks [`can_commit_func_core`] before releasing Rung-3 baton (`0x0008`).
 *
 * # Errors
 * Returns `Err(FuncCoreStatus::Halt)` or `Err(FuncCoreStatus::Rollback)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_func_core_baton(                                                                                 // | || [C.4] FN_CMT0   ||
    card: &FuncCoreFlightCard,                                                                                       // | || [C.4] FN_CMT1   ||
) -> Result<u32, FuncCoreStatus> {                                                                                   // | || [C.4] FN_CMT    ||
    if !can_commit_func_core(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (FuncCoreStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err(FuncCoreStatus::Halt);                                                                        // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(FuncCoreStatus::Rollback);                                                                        // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CORE_BATON_RUNG3)                                                                                           // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Wraps the Stage-1 core kernel check behind one simple pass/fail filter gate.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `func_core_filter_receipt()`, `func_core_flight_card()`, and           : || [C.5] INTERMED  ||
// ||   :   `commit_func_core_baton()` strictly on stack (`zero_heap=true`) for `tests/functional/main.rs`.             : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Stage-1 Clean Water Filter hub (`0x01 -> 0x0008`)             : || [C.5] ENGINE    ||
// ||   :   certifying `src/core.rs` before Tier-2 unit tests deepen isolated probes.                                   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `core_kernel` passes; active_mask == 0x01 & Rung-3 baton `0x08` earned.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial leaf readiness rests calmly without faking folder closure.         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk isolates missing core leaf bit cleanly back to failing file.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken mask or failed `func_core_self_audit` locks hub closed.             : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Kings 2:5 (open:WEB) [C39.80[-++++]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "The sons of the prophets who were at Jericho came near to Elisha, and said to him, "Do you know that       : || [C.5] 3RD_TXT   ||
// ||   :    Yahweh will take away your master from your head today?" He answered, "Yes, I know it. Hold your           : || [C.5] 3RD_TXT+  ||
// ||   :    peace.""                                                                                                   : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
