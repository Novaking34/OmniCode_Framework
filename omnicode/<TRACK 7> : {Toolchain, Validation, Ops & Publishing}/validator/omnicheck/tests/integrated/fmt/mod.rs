// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Integrated Fmt Hub (`0x0080`)   | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.mod_hub : Tier-3 multi-leaf Fmt integration hub over `TempDirGuard` (`0x0080`).         | || [M.0] MOD_HUB   ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/integrated/fmt/mod.rs                                                  | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Tier-3 Integrated Ontology ([STD]) ]-------------------------------------------- | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.tests.integrated.fmt                                         | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Verification Floor - Tier 3 Integrated Fmt Pipeline Hub (`0x0080`)                      | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Integration Ontology ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.b   ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      ACTIVE <test_hub> [ rust_mod_hub ] | Tier-3 Integrated `fmt/` (`0x0080`) | Option A 143+1 LF     | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Clean Water Filter Stage-3 (`integrated_tests::fmt`)                            | || [M.4] SYSTEM    ||
// || | @role          Wire All 6 Fmt Leaves on `TempDirGuard` & Live Templates, Releasing Stage-3 Receipt (`0x0080`)   | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Tier-3 Integrated Hub                      | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | TempDirGuard | 12B FlightCard | 16B ProofSheet (`0x0080`)       | || [M.5] CHASSIS   ||
// || | @scale         O(F + L) over ephemeral TempDirGuard fixtures & live `validator/templates/` disk parity          | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: omnicheck::fmt::* + crate::common | out: tests/integrated/main.rs                            | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; TempDirGuard cleanup; proves Check/Diff/Write, disk templates, `#!` & Tier-3 lock | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_test (Tier-3 integration over ephemeral TempDirGuard fixtures)                   | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-test-hub                                                              | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-integrated-hub                                                              | || [OPT/EXT] ENV   ||
// || | @tags          tier3, integrated, fmt, check-diff-write, disk-templates, shebang, omni, tape, 0x0080            | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Joshua 16:2                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And goeth out from Bethel to Luz, and passeth along unto the borders of Archi to Ataroth,"                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Joshua 16:5                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "The border of the children of Ephraim according to their families was [thus]: the border of their          : || [Z:-1] WEB_TXT  ||
// ||   :    inheritance eastward was Ataroth Addar, to Beth Horon the upper;"                                          : || [Z:-1] WEB_TXT2 ||
// ||   : @principle     Multi-leaf disk formatting pipelines keep Shell, Omni, Tape & Tier-3 seals safe on disk        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0f58da214642b248080d8015:e88f4a9c8540ede11855aa538cf5a5f76ed66f1f174ef276      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Tier-3 integrated Fmt hub proving all 6 `omnicheck::fmt` leaves cooperate across `FmtMode::{Check,Diff,Write}`| || [M.8] SUMMARY   ||
// || |   on `TempDirGuard`, live `FmtTemplateSet::load_from_dir`, Shell `#!`, `.omni`/`.tape` & Tier-3 locks (`0x80`). | || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Exercises full read-format-write loops on temp files so real files stay safe.          | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Verifies embedded-vs-disk template parity across all 24 families (`108` files).  | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter hub (`tier_rank = 3`, `0x0080`, `8` links)   | || [M.8] ENGINE    ||
// || |     bridging Wing-7A multi-leaf disk integration cleanly into `tests/integrated/main.rs`.                       | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | zero_deps=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=6 | groups=5             : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 Integrated Fmt Hub         | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Anchors | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-3 Fmt Integration Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.mod_hub : Tier-3 multi-leaf Fmt integration hub (`0x0080`, `8` coded links).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    Pipeline Imports : `format_option_a_file_with_templates`, `FmtTemplateSet`, `TempDirGuard`.          | || [O.0] ITEM_1    ||
// || | - [O.2]    Link Anchors     : Imports 8 core `DIAG_FMT_*` presets (`HUB` + disk/repair/engine pipeline codes).  | || [O.0] ITEM_2    ||
// || | - [O.3]    Revision & Masks : Locks Rev 5, `INT_FMT_FULL_MASK = 0x003F` & `INT_FMT_EXPECTED_LINKS = 8`.         | || [O.0] ITEM_3    ||
// || | - [O.4]    POD Telemetry    : `IntFmtStatus`, 12B `IntFmtFlightCard` & 16B `IntFmtProofSheet`.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate   : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.                | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Fmt Pipeline & Common Harness Imports | Z=0 IMPORTS ]--------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Imports `format_option_a_file_with_templates`, `FmtTemplateSet` & `tests/common` helpers.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Equips Block 3 `TempDirGuard` Check/Diff/Write roundtrips & disk template parity checks cleanly.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports cleanly bounded inside `O.1.1`.                                              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: `omnicheck::fmt` Pipeline & `tests::common` Imports ([MIN/REQ]) ]---------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Formatter Disk Driver, CheckReport & Clean Water Filter Harness ] - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-3 integrated hub for `omnicheck::fmt`, proving all six leaves cooperate across
 * `FmtMode::{Check, Diff, Write}` on `TempDirGuard`, live disk templates, Shell `#!`,
 * `.omni`/`.tape` fixtures, and Tier-3 lock aborts (`0x0080`).
 */                                                                                                                  // | || [O.1] DOC_END   ||
use crate::common::{                                                                                                 // | || [O.1] USE_CM0   ||
    CleanWaterFilterReceipt, FILTER_TIER_INTEGRATED, FILTER_TIER_SYSTEM, TempDirGuard,                               // | || [O.1] USE_CM1   ||
    assert_proof_released, assert_tryte5_polarity, can_advance_filter_stage, make_filter_receipt,                    // | || [O.1] USE_CM2   ||
};                                                                                                                   // | || [O.1] USE_CME   ||
use omnicheck::fmt::{                                                                                                // | || [O.1] USE_FM0   ||
    DEFAULT_FMT_TOLERANCE, FMT_CRATE_BATON_WING7A, FMT_FULL_MASK, FMT_SEALED, FmtMode,                               // | || [O.1] USE_FM1   ||
    FmtTemplateSet, TemplateFamily, TemplatePosture, discover_default_templates_dir,                                 // | || [O.1] USE_FM2   ||
    fmt_hub_proof_sheet, fmt_self_audit, format_option_a_file_with_templates, is_fmt_ready,                          // | || [O.1] USE_FM3   ||
};                                                                                                                   // | || [O.1] USE_FME   ||
use omnicheck::{CheckReport, T4Verdict};                                                                             // | || [O.1] USE_OMN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Eight-Code Integrated Fmt Diagnostic Anchor | Z=0 DIAGNOSTICS ]----------------------------------------+ || [O.2] DIAG_ANC  ||
// || | DOC: WHAT - Binds 4 `DIAG_FMT_HUB_*` and 4 pipeline leaf `DIAG_FMT_*` presets (`8` coded links).                | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every Stage-3 disk formatting integration check directly in Track 7 Tryte5 error codes.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `omnicheck::error` imports verified in Block 3 & Block 4 `A.4`.                            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Eight `DIAG_FMT_*` Preset Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] CODES   ||
// || | - - [ Group O.2.1.a: Hub (`0701..0704`) & Disk/Repair/Engine (`0303/0401/0601/0602`) Presets ] - - - - - - - -  | || [GRP] O.2.1.a   ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_FMT_ENGINE_DRIFT_PENDING, DIAG_FMT_ENGINE_TIER3_LOCKED, DIAG_FMT_HUB_EMPTY,                                 // | || [O.2] USE_ER1   ||
    DIAG_FMT_HUB_HALT, DIAG_FMT_HUB_PARTIAL, DIAG_FMT_HUB_REGISTRY, DIAG_FMT_PROF_DISK_READ_FAIL,                    // | || [O.2] USE_ER2   ||
    DIAG_FMT_REPAIR_ZONE3_OR_4_OVER, Tryte5Trunk,                                                                    // | || [O.2] USE_ER3   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Tier-3 Fmt Integration Revision, Mask & Link Pins | Z=0 PINS ]-----------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks `INT_FMT_REV == 5`, `INT_FMT_FULL_MASK == 0x003F` & `INT_FMT_EXPECTED_LINKS == 8`.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Fixes exact Stage-3 link and baton quota (`0x0080`, `8` links) for `tests/integrated/main.rs`.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Mask & Link Quota Constants ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Rev 5, 0x003F Mask & 8-Link Quota ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for Tier-3 `tests::integrated::fmt` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const INT_FMT_REV: u32 = 5;                                                                                    // ==| || [PIN] REV=5     ||
/**
 * Required 6-leaf Fmt mask converged in Stage-3 integration (`0x003F`).
 *
 * # Value & Invariants
 * Matches `FMT_FULL_MASK == 0x003F`.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const INT_FMT_FULL_MASK: u32 = 0x003F;                                                                         // ==| || [PIN] MASK=3F   ||
/**
 * Exact count of `DIAG_FMT_*` presets linked by Stage-3 `fmt/` integration (`8`).
 *
 * # Value & Invariants
 * Fixed at `8u16`; reported inside `int_fmt_filter_receipt().error_code_links`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const INT_FMT_EXPECTED_LINKS: u16 = 8;                                                                         // ==| || [PIN] LINKS=8   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status & 12B/16B C-ABI Proof PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntFmtStatus`, 12B `IntFmtFlightCard` & 16B `IntFmtProofSheet` PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies uniform stack C-ABI telemetry bridging Stage-3 Fmt integration to Stage-4 system tests.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum & C-ABI Telemetry Records ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `IntFmtStatus`, 12B FlightCard & 16B ProofSheet ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Tier-3 `tests::integrated::fmt` (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Disk pipeline integration & Stage-3 receipt clear cleanly (`0x0080`).
 * - `Await (0)`: Partial integration state resting calmly (`W-FMT-0703`).
 * - `Rollback (-1)`: Disk template parity or write roundtrip failure (`E-FMT-0702`).
 * - `Halt (-2)`: Self-audit or caliper tripwire fired (`E-FMT-0701`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntFmtStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** All Stage-3 Fmt integration checks passed cleanly (`+1:PROCEED`). */                                         // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial Stage-3 Fmt readiness resting calmly (`0:AWAIT`). */                                                 // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Disk formatting pipeline integration regressed (`-1:ROLLBACK`). */                                           // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fail-closed self-audit or caliper tripwire (`NULL:HALT`). */                                                 // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`12` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntFmtFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Observed active leaf bitmask (`0x003F`). */                                                                  // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected full 6-leaf bitmask (`0x003F`). */                                                                  // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1`, `0`, `-1`, `-2`). */                                                           // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of Fmt leaves integrated (`6`). */                                                                     // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /** Explicit zero alignment pad byte locking exact 12-byte ABI size (`0`). */                                    // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD releasing `0x0080`.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`16` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntFmtProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Stage-3 baton `(0x0080 << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else Fmt hub DAR subcode (`701..=704`). */                                                  // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 cascading self-audit verdict (`+1` or `-2`). */                                                    // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live Stage-3 receipt verdict (`+1`, `0`, `-1`, `-2`). */                                           // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Exercises full read, diff, and write passes on safe temp files & live templates.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Binds `format_option_a_file_with_templates`, `TempDirGuard` & 8 `DIAG_FMT_*`.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter hub (`0x0080`, `8` links) uniting all six    : || [O.5] ENGINE    ||
// ||   :   Wing-7A formatter leaves (`types..engine`) before feeding `tests/integrated/main.rs`.                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-3 Disk Fmt Pipelines & Receipt      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Status+Mask | [B.3] Stage-3 Receipt | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.mod_hub : TempDirGuard Fmt disk fixture builders & Stage-3 Fmt Filter receipt (`0x0080`).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Fixtures    : `seed_drifted_shell_fixture` & `seed_tier3_locked_fixture` on `TempDirGuard`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Status+Mask : `int_fmt_eval_status` & `int_fmt_active_mask` (`0x003F`).                      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Receipt     : `int_fmt_filter_receipt` emitting Tier-3 `0x0080` (`8` coded links).           | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY : Strict zero-`#[test]` Body boundary + `@body_contract`.                        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Ephemeral Disk Option A Shell & Tier-3 Fixture Builders | Z=0 FIXTURE ]-----------------------+ || [B.1] FIXTURE   ||
// || | DOC: WHAT - Builds drifted Shell `#!` and Tier-3 locked-seal files inside `TempDirGuard` from live templates.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Tests real multi-leaf `Check`/`Diff`/`Write` disk pipelines without ever touching tracked files.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Mutates 1 space on an interior row (Tier 1) or `@scripture_seal` (Tier 3) inside `TempDirGuard`.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `seed_drifted_shell_fixture` & `seed_tier3_locked_fixture` ([MIN/REQ]) ]--------------------------- | || [B.1.1] SEED_FN ||
// || | - - [ Group B.1.1.a: Controlled Tier-1 Drift & Tier-3 Lock Ephemeral Fixtures ] - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Writes an Option A Shell script (`scripts/sample.sh`) with bare Line-1 `#!/usr/bin/env bash`
 * and one deterministic Tier-1 spacing drift (`+1` space before the right pillar) inside `g`.
 *
 * # Arguments
 * - `g`: Ephemeral [`TempDirGuard`] hosting the temporary Shell fixture.
 *
 * # Returns
 * Path to the created drifted Shell file (`scripts/sample.sh`).
 */                                                                                                                  // | || [B.1] DOC_SH    ||
pub fn seed_drifted_shell_fixture(g: &TempDirGuard) -> std::path::PathBuf {                                          // | || [B.1] FN_SH     ||
    let dir = discover_default_templates_dir().expect("validator/templates/ must exist");                            // | || [B.1] SH_DIR    ||
    let raw = std::fs::read_to_string(dir.join("shell/metadata_block.sh"))                                           // | || [B.1] SH_RD0    ||
        .expect("shell/metadata_block.sh must be readable");                                                         // | || [B.1] SH_RD1    ||
    let drifted = raw.replacen("|| [M.0] OPEN", " || [M.0] OPEN", 1);                                                // | || [B.1] SH_DRF    ||
    g.write("scripts/sample.sh", drifted.as_bytes())                                                               // ==| || [B.1] SH_RET    ||
}                                                                                                                    // | || [B.1] FN_SHE    ||
/**
 * Writes an Option A Rust metadata file (`src/locked.rs`) with a 1-col drift on its Tier-3
 * `@scripture_seal` line so `FmtMode::Write` must refuse mutation untouched.
 *
 * # Arguments
 * - `g`: Ephemeral [`TempDirGuard`] hosting the temporary Tier-3 locked fixture.
 *
 * # Returns
 * Tuple `(file_path, exact_original_bytes)` for post-`Write` byte-identity verification.
 */                                                                                                                  // | || [B.1] DOC_LK    ||
pub fn seed_tier3_locked_fixture(g: &TempDirGuard) -> (std::path::PathBuf, Vec<u8>) {                                // | || [B.1] FN_LK     ||
    let dir = discover_default_templates_dir().expect("validator/templates/ must exist");                            // | || [B.1] LK_DIR    ||
    let raw = std::fs::read_to_string(dir.join("rust/metadata_block.rs"))                                            // | || [B.1] LK_RD0    ||
        .expect("rust/metadata_block.rs must be readable");                                                          // | || [B.1] LK_RD1    ||
    let locked = raw.replacen("@scripture_seal ", "@scripture_seal  ", 1);                                           // | || [B.1] LK_DRF    ||
    let bytes = locked.into_bytes();                                                                                 // | || [B.1] LK_BYT    ||
    let path = g.write("src/locked.rs", &bytes);                                                                     // | || [B.1] LK_WR     ||
    (path, bytes)                                                                                                  // ==| || [B.1] LK_RET    ||
}                                                                                                                    // | || [B.1] FN_LKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Status Selector & Six-Leaf Active Mask | Z=0 STATUS ]----------------------------------+ || [B.2] STATUS    ||
// || | DOC: WHAT - Implements `int_fmt_eval_status` & `int_fmt_active_mask` (`0x003F`).                                | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 status grading and leaf verification consistent with `src/fmt/`.                      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Const bitmask selector paired with `fmt_hub_proof_sheet()` check inside `B.2.1`.                    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `int_fmt_eval_status` & `int_fmt_active_mask` ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] EVAL_FN ||
// || | - - [ Group B.2.1.a: Quad-State Selector & 6-Leaf Mask Probe ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Classifies `(active_mask, expected_mask)` for `tests::integrated::fmt`.
 *
 * # Arguments
 * - `active_mask`: Observed 6-leaf integration mask from [`int_fmt_active_mask`].
 * - `expected_mask`: Required bitmask (normally `INT_FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * `Halt` if `expected_mask == 0`, `Proceed` if full, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn int_fmt_eval_status(active_mask: u32, expected_mask: u32) -> IntFmtStatus {                             // | || [B.2] FN_EV     ||
    if expected_mask == 0 {                                                                                          // | || [B.2] EV_H0     ||
        return IntFmtStatus::Halt;                                                                                   // | || [B.2] EV_H1     ||
    }                                                                                                                // | || [B.2] EV_HE     ||
    if (active_mask & expected_mask) == expected_mask {                                                              // | || [B.2] EV_P0     ||
        IntFmtStatus::Proceed                                                                                      // ==| || [B.2] EV_P1     ||
    } else if active_mask == 0 {                                                                                     // | || [B.2] EV_R0     ||
        IntFmtStatus::Rollback                                                                                       // | || [B.2] EV_R1     ||
    } else {                                                                                                         // | || [B.2] EV_A0     ||
        IntFmtStatus::Await                                                                                          // | || [B.2] EV_A1     ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
/**
 * Probes Wing-7A `fmt` hub readiness and returns `0x003F` when all 6 leaves stand sealed.
 *
 * # Returns
 * `INT_FMT_FULL_MASK` (`0x003F`) when `FMT_SEALED == 1`, `is_fmt_ready()`, and hub proof hold.
 */                                                                                                                  // | || [B.2] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.2] MU_AM     ||
pub fn int_fmt_active_mask() -> u32 {                                                                                // | || [B.2] FN_AM     ||
    let ps = fmt_hub_proof_sheet(FMT_FULL_MASK);                                                                     // | || [B.2] AM_PS     ||
    if FMT_SEALED == 1 && is_fmt_ready() && (ps.earned_baton >> 16) == FMT_CRATE_BATON_WING7A                        // | || [B.2] AM_CHK    ||
        && ps.t4_verdict == 1                                                                                        // | || [B.2] AM_CHK2   ||
    {                                                                                                                // | || [B.2] AM_OK0    ||
        INT_FMT_FULL_MASK                                                                                          // ==| || [B.2] AM_OK     ||
    } else {                                                                                                         // | || [B.2] AM_NO0    ||
        0                                                                                                            // | || [B.2] AM_NO1    ||
    }                                                                                                                // | || [B.2] AM_END    ||
}                                                                                                                    // | || [B.2] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-3 Fmt Integration Filter Receipt (`0x0080`, 8 Links) | Z=0 RECEIPT ]--------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Runs Check/Write/Check Shell roundtrip & Tier-3 lock guard to emit 16B `int_fmt_filter_receipt()`.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 6 `src/fmt/` leaves work together on disk before Stage-3 advances to Stage-4 system.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Loads live disk templates, runs `TempDirGuard` Write + Check, checks Tier-3 lock & 8 error codes.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `int_fmt_filter_receipt` Stage-3 Receipt Synthesizer ([MIN/REQ]) ]--------------------------------- | || [B.3.1] RCPT_FN ||
// || | - - [ Group B.3.1.a: Multi-Leaf Disk Pipeline Filter Receipt (`0x0080`, `8` Links) ] - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Synthesizes the Stage-3 [`CleanWaterFilterReceipt`] for `integrated::fmt`.
 *
 * # Returns
 * 16-byte receipt (`tier_rank = 3`, `domain_mask = 0x003F`, `error_code_links = 8`,
 * `earned_baton = FMT_CRATE_BATON_WING7A`) when disk templates, Shell write-repair, Tier-3 lock,
 * and 8 `DIAG_FMT_*` codes all hold cleanly.
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn int_fmt_filter_receipt() -> CleanWaterFilterReceipt {                                                         // | || [B.3] FN_FR     ||
    let Some(dir) = discover_default_templates_dir() else {                                                          // | || [B.3] FR_D0     ||
        return make_filter_receipt(                                                                                  // | || [B.3] FR_D1     ||
            FILTER_TIER_INTEGRATED, 0, 0, 0, -1, -1, -1, -1,                                                         // | || [B.3] FR_D2     ||
        );                                                                                                           // | || [B.3] FR_D3     ||
    };                                                                                                               // | || [B.3] FR_DE     ||
    let Ok(disk_set) = FmtTemplateSet::load_from_dir(&dir) else {                                                    // | || [B.3] FR_L0     ||
        return make_filter_receipt(                                                                                  // | || [B.3] FR_L1     ||
            FILTER_TIER_INTEGRATED, 0, 0, 0, -1, -1, -1, -1,                                                         // | || [B.3] FR_L2     ||
        );                                                                                                           // | || [B.3] FR_L3     ||
    };                                                                                                               // | || [B.3] FR_LE     ||
    let g_ok = TempDirGuard::new("int_fmt_rcpt_ok");                                                                 // | || [B.3] FR_G1     ||
    let sh_path = seed_drifted_shell_fixture(&g_ok);                                                                 // | || [B.3] FR_SH     ||
    let mut rep_w = CheckReport::default();                                                                          // | || [B.3] FR_RW     ||
    let mut sink: Vec<u8> = Vec::new();                                                                              // | || [B.3] FR_SK     ||
    let rw = format_option_a_file_with_templates(                                                                    // | || [B.3] FR_W0     ||
        &sh_path, FmtMode::Write, DEFAULT_FMT_TOLERANCE, &disk_set, &mut rep_w, &mut sink,                           // | || [B.3] FR_W1     ||
    );                                                                                                               // | || [B.3] FR_WE     ||
    let mut rep_c = CheckReport::default();                                                                          // | || [B.3] FR_RC     ||
    let rc = format_option_a_file_with_templates(                                                                    // | || [B.3] FR_C0     ||
        &sh_path, FmtMode::Check, DEFAULT_FMT_TOLERANCE, &disk_set, &mut rep_c, &mut sink,                           // | || [B.3] FR_C1     ||
    );                                                                                                               // | || [B.3] FR_CE     ||
    let s1 = if rw.changed && rep_c.verdict() == T4Verdict::Proceed                                                  // | || [B.3] FR_S1A    ||
        && rc.alignment.family == TemplateFamily::Shell                                                              // | || [B.3] FR_S1B    ||
        && rc.alignment.posture == TemplatePosture::OnTemplateFragment                                               // | || [B.3] FR_S1C    ||
    { 1 } else { -1 };                                                                                               // | || [B.3] FR_S1     ||
    let g_lk = TempDirGuard::new("int_fmt_rcpt_lk");                                                                 // | || [B.3] FR_G2     ||
    let (lk_path, orig) = seed_tier3_locked_fixture(&g_lk);                                                          // | || [B.3] FR_LK     ||
    let mut rep_lk = CheckReport::default();                                                                         // | || [B.3] FR_RL     ||
    let _ = format_option_a_file_with_templates(                                                                     // | || [B.3] FR_LK0    ||
        &lk_path, FmtMode::Write, DEFAULT_FMT_TOLERANCE, &disk_set, &mut rep_lk, &mut sink,                          // | || [B.3] FR_LK1    ||
    );                                                                                                               // | || [B.3] FR_LKE    ||
    let after = std::fs::read(&lk_path).unwrap_or_default();                                                         // | || [B.3] FR_AF     ||
    let s2 = if rep_lk.verdict() == T4Verdict::Rollback && after == orig { 1 } else { -1 };                          // | || [B.3] FR_S2     ||
    let codes_ok = DIAG_FMT_HUB_HALT.is_valid() && DIAG_FMT_HUB_EMPTY.is_valid()                                     // | || [B.3] FR_K1     ||
        && DIAG_FMT_HUB_PARTIAL.is_valid() && DIAG_FMT_HUB_REGISTRY.is_valid()                                       // | || [B.3] FR_K2     ||
        && DIAG_FMT_PROF_DISK_READ_FAIL.is_valid() && DIAG_FMT_REPAIR_ZONE3_OR_4_OVER.is_valid()                     // | || [B.3] FR_K3     ||
        && DIAG_FMT_ENGINE_TIER3_LOCKED.is_valid() && DIAG_FMT_ENGINE_DRIFT_PENDING.is_valid();                      // | || [B.3] FR_K4     ||
    let s3 = if codes_ok { 1 } else { -1 };                                                                          // | || [B.3] FR_S3     ||
    let s4 = if int_fmt_active_mask() == INT_FMT_FULL_MASK { 1 } else { -1 };                                        // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_INTEGRATED, INT_FMT_FULL_MASK as u16, INT_FMT_EXPECTED_LINKS,                                    // | || [B.3] FR_M1     ||
        FMT_CRATE_BATON_WING7A, s1, s2, s3, s4,                                                                      // | || [B.3] FR_M2     ||
    )                                                                                                              // ==| || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Seeds safe temp files to prove spacing fixes work while locked seals stay untouched.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes fixture seeders & `int_fmt_filter_receipt()` (`0x0080`, `8` links)     : || [B.4] INTERMED  ||
// ||   :   with zero `#[test]` attributes in Block 3 so Block 4 owns every test cleanly.                               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 `split_orchestrator` (`0x003F -> 0x0080`, `8` links) uniting    : || [B.4] ENGINE    ||
// ||   :   all six Wing-7A formatter leaves inside `tests/integrated/fmt/mod.rs`.                                      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-3 Int Fmt Hub      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-3 Integrated Fmt 4x4 Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Tier-3 Fmt multi-leaf disk integration QA, Signal Triad, 4 tests & ProofSheet.   | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x003F`, `0x0080`, `8` links & PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `int_fmt_self_audit` cascading `fmt_self_audit()` & Stage-3 receipt.         | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `int_fmt_triad_gate` Signal Triad + 4-Signal Quad & DAR map.                 | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Int Tests   : 4 `#[test]`s covering Disk parity, Diff/Write/Check, Tier-3 lock & `.omni`.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `int_fmt_proof_sheet` releasing `0x0080`.                      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Audit Gate  : Tri-Audience WHY + `@audit_contract` yielding cleanly to Block 5.            | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time Stage-3 Fmt Calipers | Z=0 STATIC ]----------------------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `0x003F` 6-leaf mask, `0x0080` baton, `8` coded links & 12B/16B C-ABI POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if Stage-3 Fmt link quotas or POD layouts ever drift.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six individual `const _: () = assert!(...);` calipers confined strictly to `A.1.1`.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Six Compile-Time Stage-3 Fmt Calipers ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Revision, Full 0x003F Mask, 8-Link Quota & POD Size Locks ] - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(INT_FMT_REV == 5);                                                                           // ==| || [A.1] SA_1      ||
const _: () = assert!(INT_FMT_FULL_MASK == 0x003F && INT_FMT_FULL_MASK == FMT_FULL_MASK);                          // ==| || [A.1] SA_2      ||
const _: () = assert!(FMT_CRATE_BATON_WING7A == 0x0080);                                                           // ==| || [A.1] SA_3      ||
const _: () = assert!(INT_FMT_EXPECTED_LINKS == 8);                                                                // ==| || [A.1] SA_4      ||
const _: () = assert!(std::mem::size_of::<IntFmtFlightCard>() == 12);                                              // ==| || [A.1] SA_5      ||
const _: () = assert!(std::mem::size_of::<IntFmtProofSheet>() == 16);                                              // ==| || [A.1] SA_6      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Stage-3 Fmt Self-Audit Gate | Z=0 SELF_AUDIT ]------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates hub constants, `fmt_self_audit()`, and verifies Stage-3 advancement to Tier 4.            | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-3 Fmt hub from issuing `0x0080` when multi-leaf disk formatting regresses.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `INT_FMT_SEALED == 1`, `fmt_self_audit()` & `can_advance_filter_stage(..., SYSTEM)`.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stage-3 Fmt Self-Audit Cascade ([MIN/REQ]) ]------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `int_fmt_self_audit` Cascading `fmt_self_audit` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Validates Tier-3 `integrated::fmt` invariants and cascades [`fmt_self_audit`].
 *
 * # Returns
 * `Ok(())` when sealed, `fmt_self_audit()` clears, and Stage-3 advances to Tier 4.
 *
 * # Errors
 * Returns `Err(&'static str)` if hub constants, `fmt_self_audit`, or receipt advancement fail.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn int_fmt_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    if INT_FMT_SEALED != 1 || INT_FMT_MODULE_ID.is_empty() {                                                         // | || [A.2] SA_CHK    ||
        return Err("integrated fmt hub seal or id drifted");                                                         // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END1   ||
    fmt_self_audit()?;                                                                                               // | || [A.2] SA_SRC    ||
    let rcpt = int_fmt_filter_receipt();                                                                             // | || [A.2] SA_RC     ||
    if !can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM) {                                                        // | || [A.2] SA_ADV    ||
        return Err("integrated fmt Stage-3 receipt withheld");                                                       // | || [A.2] SA_AERR   ||
    }                                                                                                                // | || [A.2] SA_AE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Signal Triad Gate & 4-Signal DAR Map | Z=0 TRIAD ]---------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Classifies hub status via `int_fmt_triad_gate` & pins 4-Signal DAR mapping (`0701..0704`).          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Tier-3 Fmt integration faults directly to `DIAG_FMT_HUB_0701..0704` for DAR triage.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Const helper mapping `IntFmtStatus` onto `(t4, Tryte5, escalation_code)` cleanly.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Localization Table ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `int_fmt_triad_gate` & Quad-State DAR Coordinates ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Signal Semantics (Catch/Throw/Tripwire)             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: +1:PROCEED -> 246/0xF6 (0) | 0:AWAIT -> 245/0xF5 (703) | -1:ROLLBACK -> 244 (702) | NULL -> 243 (701)  | || [A.3] DAR_MAP   ||
/**
 * Maps [`IntFmtStatus`] onto `(t4_weight, tryte5_octet, dar_subcode)`.
 *
 * # Arguments
 * - `st`: Observed Stage-3 hub status from [`int_fmt_eval_status`].
 *
 * # Returns
 * Tuple `(i8, u8, u16)` localizing Tryte5 sentinel (`243..=246`) and DAR subcode (`0/701..703`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn int_fmt_triad_gate(st: IntFmtStatus) -> (i8, u8, u16) {                                                 // | || [A.3] FN_TG     ||
    match st {                                                                                                       // | || [A.3] TG_M      ||
        IntFmtStatus::Proceed => (1, Tryte5Trunk::Proceed.as_u8(), 0),                                               // | || [A.3] TG_P      ||
        IntFmtStatus::Await => (0, Tryte5Trunk::Await.as_u8(), 703),                                                 // | || [A.3] TG_A      ||
        IntFmtStatus::Rollback => (-1, Tryte5Trunk::Rollback.as_u8(), 702),                                          // | || [A.3] TG_R      ||
        IntFmtStatus::Halt => (-2, Tryte5Trunk::Halt.as_u8(), 701),                                                  // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Four-Section Ontological Fmt Integration Tests | Z=0 TESTS ]----------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs Sec 1..Sec 4 multi-leaf Fmt integration `#[test]`s over `TempDirGuard` & live templates.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Exercises `types..engine` cooperating on disk across Check/Diff/Write, Shell `#!` & Tier-3 locks.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` cases covering Disk parity, Diff/Write/Check, Tier-3 lock, `.omni`/`.tape` & proof.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `#[test]` Suite (`Sec 1..Sec 4`) ([MIN/REQ]) ]---------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Multi-Leaf Fmt Disk Pipeline Integration Test Cases ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_int_fmt_sec1_always_pass_disk_parity_and_diff_write_check_roundtrip() {                                      // | || [A.4] T1_FN     ||
    let dir = discover_default_templates_dir().expect("templates dir must exist");                                   // | || [A.4] T1_DIR    ||
    let disk = FmtTemplateSet::load_from_dir(&dir).expect("disk templates must load");                               // | || [A.4] T1_DSK    ||
    let emb = FmtTemplateSet::load_embedded().expect("embedded templates must load");                                // | || [A.4] T1_EMB    ||
    let d_all = disk.all_profiles_with_exec();                                                                       // | || [A.4] T1_DA     ||
    let e_all = emb.all_profiles_with_exec();                                                                        // | || [A.4] T1_EA     ||
    for ((dp, _), (ep, _)) in d_all.iter().zip(e_all.iter()) {                                                       // | || [A.4] T1_LP     ||
        assert!(dp.same_target_shape(ep), "disk/embedded drift on {}", dp.family.as_str());                          // | || [A.4] T1_SHP    ||
    }                                                                                                                // | || [A.4] T1_LPE    ||
    let g = TempDirGuard::new("int_fmt_roundtrip");                                                                  // | || [A.4] T1_G      ||
    let sh = seed_drifted_shell_fixture(&g);                                                                         // | || [A.4] T1_SH     ||
    let mut rep_d = CheckReport::default();                                                                          // | || [A.4] T1_RD     ||
    let mut diff_buf: Vec<u8> = Vec::new();                                                                          // | || [A.4] T1_DB     ||
    let rd = format_option_a_file_with_templates(                                                                    // | || [A.4] T1_D0     ||
        &sh, FmtMode::Diff, DEFAULT_FMT_TOLERANCE, &disk, &mut rep_d, &mut diff_buf,                                 // | || [A.4] T1_D1     ||
    );                                                                                                               // | || [A.4] T1_DE     ||
    assert!(rd.changed && String::from_utf8_lossy(&diff_buf).contains("--- "));                                      // | || [A.4] T1_A1     ||
    let mut rep_w = CheckReport::default();                                                                          // | || [A.4] T1_RW     ||
    let rw = format_option_a_file_with_templates(                                                                    // | || [A.4] T1_W0     ||
        &sh, FmtMode::Write, DEFAULT_FMT_TOLERANCE, &disk, &mut rep_w, &mut diff_buf,                                // | || [A.4] T1_W1     ||
    );                                                                                                               // | || [A.4] T1_WE     ||
    assert_eq!(rw.lines_fixed, 1);                                                                                   // | || [A.4] T1_A2     ||
    let repaired = std::fs::read_to_string(&sh).expect("repaired shell readable");                                   // | || [A.4] T1_RP     ||
    assert!(repaired.starts_with("#!/usr/bin/env bash\n"));                                                          // | || [A.4] T1_A3     ||
    let mut rep_c = CheckReport::default();                                                                          // | || [A.4] T1_RC     ||
    let _ = format_option_a_file_with_templates(                                                                     // | || [A.4] T1_C0     ||
        &sh, FmtMode::Check, DEFAULT_FMT_TOLERANCE, &disk, &mut rep_c, &mut diff_buf,                                // | || [A.4] T1_C1     ||
    );                                                                                                               // | || [A.4] T1_CE     ||
    assert_eq!(rep_c.verdict(), T4Verdict::Proceed, "{:?}", rep_c.issues);                                           // | || [A.4] T1_A4     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_int_fmt_sec2_never_fail_tier3_lock_refuses_write_untouched() {                                               // | || [A.4] T2_FN     ||
    let disk = FmtTemplateSet::load_default().expect("templates must load");                                         // | || [A.4] T2_DSK    ||
    let g = TempDirGuard::new("int_fmt_tier3_lock");                                                                 // | || [A.4] T2_G      ||
    let (lk, orig) = seed_tier3_locked_fixture(&g);                                                                  // | || [A.4] T2_LK     ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T2_R      ||
    let mut sink: Vec<u8> = Vec::new();                                                                              // | || [A.4] T2_SK     ||
    let _ = format_option_a_file_with_templates(                                                                     // | || [A.4] T2_W0     ||
        &lk, FmtMode::Write, DEFAULT_FMT_TOLERANCE, &disk, &mut rep, &mut sink,                                      // | || [A.4] T2_W1     ||
    );                                                                                                               // | || [A.4] T2_WE     ||
    assert_eq!(rep.verdict(), T4Verdict::Rollback);                                                                  // | || [A.4] T2_A1     ||
    assert!(rep.issues.iter().any(|i| i.message.contains("Tier 3 immutable lock")));                                 // | || [A.4] T2_A2     ||
    assert_eq!(std::fs::read(&lk).unwrap_or_default(), orig);                                                        // | || [A.4] T2_A3     ||
    assert_eq!(int_fmt_eval_status(0, INT_FMT_FULL_MASK), IntFmtStatus::Rollback);                                   // | || [A.4] T2_A4     ||
    assert_eq!(int_fmt_eval_status(INT_FMT_FULL_MASK, 0), IntFmtStatus::Halt);                                       // | || [A.4] T2_A5     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_int_fmt_sec3_invariants_omni_tape_disk_check_and_eight_codes() {                                             // | || [A.4] T3_FN     ||
    let dir = discover_default_templates_dir().expect("templates dir must exist");                                   // | || [A.4] T3_DIR    ||
    let disk = FmtTemplateSet::load_from_dir(&dir).expect("disk templates must load");                               // | || [A.4] T3_DSK    ||
    let mut rep = CheckReport::default();                                                                            // | || [A.4] T3_R      ||
    let mut sink: Vec<u8> = Vec::new();                                                                              // | || [A.4] T3_SK     ||
    let r_om = format_option_a_file_with_templates(                                                                  // | || [A.4] T3_O0     ||
        &dir.join("omni/metadata_block.omni"), FmtMode::Check, DEFAULT_FMT_TOLERANCE, &disk,                         // | || [A.4] T3_O1     ||
        &mut rep, &mut sink,                                                                                         // | || [A.4] T3_O2     ||
    );                                                                                                               // | || [A.4] T3_OE     ||
    let r_tp = format_option_a_file_with_templates(                                                                  // | || [A.4] T3_T0     ||
        &dir.join("tape/metadata_block.tape"), FmtMode::Check, DEFAULT_FMT_TOLERANCE, &disk,                         // | || [A.4] T3_T1     ||
        &mut rep, &mut sink,                                                                                         // | || [A.4] T3_T2     ||
    );                                                                                                               // | || [A.4] T3_TE     ||
    assert_eq!(rep.verdict(), T4Verdict::Proceed, "{:?}", rep.issues);                                               // | || [A.4] T3_A1     ||
    assert_eq!(r_om.alignment.family, TemplateFamily::Omni);                                                         // | || [A.4] T3_A2     ||
    assert_eq!(r_tp.alignment.family, TemplateFamily::Tape);                                                         // | || [A.4] T3_A3     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_HALT, Tryte5Trunk::Halt, -2, "0701");                                        // | || [A.4] T3_P1     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_EMPTY, Tryte5Trunk::Rollback, -1, "0702");                                   // | || [A.4] T3_P2     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_PARTIAL, Tryte5Trunk::Await, 0, "0703");                                     // | || [A.4] T3_P3     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_REGISTRY, Tryte5Trunk::TrapParityCrc, -1, "0704");                           // | || [A.4] T3_P4     ||
    assert_tryte5_polarity(DIAG_FMT_PROF_DISK_READ_FAIL, Tryte5Trunk::TrapBus, -1, "0303");                          // | || [A.4] T3_P5     ||
    assert_tryte5_polarity(DIAG_FMT_REPAIR_ZONE3_OR_4_OVER, Tryte5Trunk::TrapBounds, -1, "0401");                    // | || [A.4] T3_P6     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_TIER3_LOCKED, Tryte5Trunk::Halt, -2, "0601");                             // | || [A.4] T3_P7     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_DRIFT_PENDING, Tryte5Trunk::TrapBounds, -1, "0602");                      // | || [A.4] T3_P8     ||
    assert_eq!(int_fmt_triad_gate(IntFmtStatus::Halt).2, 701);                                                       // | || [A.4] T3_P9     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_int_fmt_sec4_emergence_receipt_proof_and_commit() {                                                          // | || [A.4] T4_FN     ||
    let rcpt = int_fmt_filter_receipt();                                                                             // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_INTEGRATED);                                                              // | || [A.4] T4_A1     ||
    assert_eq!(rcpt.earned_baton, FMT_CRATE_BATON_WING7A);                                                           // | || [A.4] T4_A2     ||
    assert_eq!(rcpt.error_code_links, INT_FMT_EXPECTED_LINKS);                                                       // | || [A.4] T4_A3     ||
    assert!(can_advance_filter_stage(&rcpt, FILTER_TIER_SYSTEM));                                                    // | || [A.4] T4_A4     ||
    let ps = int_fmt_proof_sheet();                                                                                  // | || [A.4] T4_PS     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "int_fmt");                                   // | || [A.4] T4_A5     ||
    assert!(is_int_fmt_ready());                                                                                     // | || [A.4] T4_A6     ||
    let card = int_fmt_flight_card();                                                                                // | || [A.4] T4_FC     ||
    assert_eq!(commit_int_fmt_baton(&card), Ok(FMT_CRATE_BATON_WING7A));                                             // | || [A.4] T4_A7     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 1x 16-Byte Stage-3 Proof Sheet (`0x0080`) | Z=0 PROOF ]-----------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `IntFmtProofSheet` from `A.1..A.4` once (`1x`).                                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Separates Validity from Soundness cleanly before Block 5 releases Stage-3 baton `0x0080`.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `int_fmt_proof_sheet_for(expected)` and zero-arg `int_fmt_proof_sheet()`.                 | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Pass Stage-3 Proof Sheet Synthesizers ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `int_fmt_proof_sheet_for` & `int_fmt_proof_sheet` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes a 16-byte [`IntFmtProofSheet`] against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required 6-leaf bitmask (normally `INT_FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * 16B POD releasing `(0x0080 << 16) | (sound << 8) | 0x000F` strictly when valid.
 */                                                                                                                  // | || [A.5] DOC_PSF   ||
#[must_use]                                                                                                          // | || [A.5] MU_PSF    ||
pub fn int_fmt_proof_sheet_for(expected_mask: u32) -> IntFmtProofSheet {                                             // | || [A.5] FN_PSF    ||
    let sec1: i8 = if INT_FMT_REV == 5 && expected_mask != 0 { 1 } else { -2 };                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if int_fmt_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let active = int_fmt_active_mask();                                                                              // | || [A.5] PS_ACT    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        int_fmt_eval_status(active, expected_mask) as i8                                                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && INT_FMT_SEALED == 1 {                                     // | || [A.5] PS_S4A    ||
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
    let esc: u16 = if validity > 0 { 0 } else if sec1 <= 0 || sec2 <= 0 { 701 } else { 702 };                        // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_B0     ||
        (FMT_CRATE_BATON_WING7A << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // | || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    IntFmtProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSFE   ||
/**
 * Zero-argument Stage-3 Fmt Proof Sheet entrypoint releasing `0x0080`.
 *
 * # Returns
 * Fixed 16-byte [`IntFmtProofSheet`] evaluated against `INT_FMT_FULL_MASK`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn int_fmt_proof_sheet() -> IntFmtProofSheet {                                                                   // | || [A.5] FN_PS     ||
    int_fmt_proof_sheet_for(INT_FMT_FULL_MASK)                                                                     // ==| || [A.5] PS_CALL   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves full disk Diff/Write/Check passes repair drift while leaving seals untouched.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pins 6 calipers, 24-profile disk parity, 8 `DIAG_FMT_*` codes & Tier-4 advance.  : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 `rust_audit.mod_hub` uniting `types..engine` disk pipelines     : || [A.6] ENGINE    ||
// ||   :   (`0x0080`, `8` links) for `tests/integrated/main.rs`.                                                       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=tests | subsystems=3            : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : `int_fmt_flight_card`, `is_int_fmt_ready` & `int_fmt_status`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / missing-mask projectors + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `INT_FMT_MODULE_ID`, `INT_FMT_SEALED` & A.5 proof ref.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_int_fmt`, `commit_int_fmt_baton` & contract.          | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Stage-3 Fmt Flight Card & Readiness | Z=0 EXEC ]-------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `IntFmtFlightCard` & publishes `is_int_fmt_ready` & status port.                      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/integrated/main.rs` one O(1) readiness port for `fmt/` (`0x0080`, `8` links).          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `int_fmt_proof_sheet()` once (`1x`) cleanly over `TempDirGuard` fixtures.         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`IntFmtFlightCard`] from [`int_fmt_proof_sheet`] (`1x`).
 *
 * # Returns
 * Zero-padding 12B hub flight card summarizing all 6 integrated Fmt leaves (`0x003F`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn int_fmt_flight_card() -> IntFmtFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = int_fmt_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton != 0 && ps.t4_verdict == 1 { INT_FMT_FULL_MASK }                                 // | || [C.1] FC_ACTA   ||
        else { int_fmt_active_mask() };                                                                              // | || [C.1] FC_ACTB   ||
    IntFmtFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        active_mask: active, expected_mask: INT_FMT_FULL_MASK, macro_cpi: ps.sec2_validate,                          // | || [C.1] FC_F1     ||
        micro_si: ps.t4_verdict, child_count: 6, reserved: 0,                                                        // | || [C.1] FC_F2     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when Stage-3 `integrated::fmt` converges cleanly into `0x0080`.
 *
 * # Returns
 * `true` strictly when [`int_fmt_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_int_fmt_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    int_fmt_proof_sheet().earned_baton != 0                                                                          // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-3 integrated Fmt hub diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-3 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn int_fmt_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_int_fmt_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 Stage-3 proof onto 4 safe-stop exits and Macro CPI- <-> Micro -SI diagnostics.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping isolates disk formatting pipeline regressions before `integrated/main.rs` rolls up.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Fmt Pipeline` to exact missing bit.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Multi-leaf disk Check/Diff/Write & Tier-3 locks pass; 0x003F -> `0x0080` )          | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial Stage-3 Fmt readiness rests calmly at 0:AWAIT `W-FMT-0703` )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Pipeline failure -> reverse-walk Closing <-- Audit back to `E-FMT-0702` )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or failed `int_fmt_self_audit` -> `E-FMT-0701` )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`IntFmtFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`IntFmtFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_int_fmt_rail_label(card: &IntFmtFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (IntFmtStatus::Halt as i8) { "TRIP:HALT" }                            // | || [C.2] PRL_H     ||
    else if card.micro_si == (IntFmtStatus::Rollback as i8) { "THROW:ROLLBACK" }                                     // | || [C.2] PRL_R     ||
    else if card.micro_si == (IntFmtStatus::Await as i8) { "CLEAR:AWAIT" }                                           // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected integrated Fmt leaves missing from `card`.
 *
 * # Arguments
 * - `card`: 12-byte [`IntFmtFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Zero when all 6 leaves converge, else missing bitmask inside `0x003F`.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_int_fmt_missing_mask(card: &IntFmtFlightCard) -> u32 {                                          // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `INT_FMT_MODULE_ID` matching Block 1 `@id` & `INT_FMT_SEALED` (`1`).                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/integrated/main.rs` anchor Stage-3 Fmt convergence (`0x0080`).                          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identifier for Tier-3 `tests::integrated::fmt`.
 *
 * # Value & Invariants
 * Verified non-empty inside Block 4 `A.2` `int_fmt_self_audit()`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const INT_FMT_MODULE_ID: &str = concat!(                                                                         // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.",                                                                          // | || [C.3] SEAL_ID1  ||
    "tests.integrated.fmt",                                                                                          // | || [C.3] SEAL_ID2  ||
);                                                                                                                 // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Stage-3 integrated Fmt convergence (`1`).
 *
 * # Value & Invariants
 * Fixed at `1u32`; verified by `can_commit_int_fmt`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const INT_FMT_SEALED: u32 = 1;                                                                                 // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_int_fmt` & `commit_int_fmt_baton`).                  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Wing-7A baton `0x0080` ONLY when Stage-3 multi-leaf disk formatting passes cleanly.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_int_fmt` checks 12B POD pins; `commit_int_fmt_baton` returns `Ok(0x0080)`.              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Wing-7A Baton Releaser ([STD]) ]------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate checking whether `card` releases Wing-7A baton `0x0080`.
 *
 * # Arguments
 * - `card`: 12-byte [`IntFmtFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and all 6 integrated Fmt leaves converge cleanly.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_int_fmt(card: &IntFmtFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    INT_FMT_SEALED == 1 && !INT_FMT_MODULE_ID.is_empty()                                                             // | || [C.4] CAN_SLD   ||
        && card.expected_mask == INT_FMT_FULL_MASK                                                                   // | || [C.4] CAN_EXP   ||
        && project_int_fmt_missing_mask(card) == 0                                                                   // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0 && card.micro_si == (IntFmtStatus::Proceed as i8)                                      // | || [C.4] CAN_MC    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically checks [`can_commit_int_fmt`] before releasing Wing-7A baton (`0x0080`).
 *
 * # Arguments
 * - `card`: 12-byte [`IntFmtFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(FMT_CRATE_BATON_WING7A)` (`0x0080`) when Stage-3 multi-leaf formatting passes cleanly.
 *
 * # Errors
 * Returns `Err(IntFmtStatus::Halt)` or `Err(IntFmtStatus::Rollback)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_int_fmt_baton(card: &IntFmtFlightCard) -> Result<u32, IntFmtStatus> {                            // | || [C.4] FN_CMT    ||
    if !can_commit_int_fmt(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (IntFmtStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(IntFmtStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(IntFmtStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(FMT_CRATE_BATON_WING7A)                                                                                     // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Proves multi-leaf Check/Diff/Write passes repair safe drift while protecting seals.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `int_fmt_filter_receipt()` and `int_fmt_proof_sheet()` (`0x0080`).     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 `rust_closing.mod_hub` closing `tests/integrated/fmt/`          : || [C.5] ENGINE    ||
// ||   :   with ALGO-02 V2 3rd key witness ahead of `tests/integrated/main.rs` Stage-3 convergence (`0x07FE`).         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 6 integrated Fmt leaves pass cleanly (`0x003F -> 0x0080`).             : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial Fmt leaf mask rests calmly at Tryte5 245 (`W-FMT-0703`).           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Disk pipeline drift localizes cleanly via `project_*_missing_mask`.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit locks Stage-3 Fmt hub closed (`E-FMT-0701`).  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Chronicles 5:25 (open:WEB) [C43.6[---+-]]                                              : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
