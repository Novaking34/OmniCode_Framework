// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 System Fmt Hub (`0x0080`)       | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.mod_hub : Tier-4 system Fmt hub with fast in-memory receipt & live CLI `#[test]`s.      | || [M.0] MOD_HUB   ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/system/fmt/mod.rs                                                      | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Tier-4 System Ontology ([STD]) ]------------------------------------------------ | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.tests.system.fmt                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Verification Floor - Tier 4 System Fmt CLI Hub (`0x0080`)                               | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable System Ontology ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      ACTIVE <test_hub> [ rust_mod_hub ] | Tier-4 System `fmt/` (`0x0080`) | Option A 143+1 LF = 144   | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 7 Clean Water Filter Stage-4 (`system_tests::fmt`)                                | || [M.4] SYSTEM    ||
// || | @role          Emit Fast In-Memory Stage-4 Receipt (`0x0080`) & Verify Live `omnicheck --no-tools fmt -v`       | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Tier-4 System Hub                          | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | 0-subproc fast receipt | live CLI `#[test]`s in Block 4 `A.4`   | || [M.5] CHASSIS   ||
// || | @scale         O(1) in-memory Stage-4 receipt; O(Templates) live CLI verification strictly inside Block 4 tests | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: omnicheck::fmt::* + crate::common | out: tests/system/main.rs                                | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; `sys_fmt_filter_receipt()` spawns 0 subprocesses (`infra/omni` fast-path law)     | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_test (Tier-4 system hub; live CLI spawns strictly inside Block 4 `#[test]`s)     | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-test-hub                                                              | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-system-hub                                                                  | || [OPT/EXT] ENV   ||
// || | @tags          tier4, system, fmt, live-cli, fast-receipt, no-tools, shell, omni, tape, 0x0080                  | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Ezekiel 48:26                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And by the border of Issachar, from the east side unto the west side, Zebulun a portion."                  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 48:27                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "By the border of Zebulun, from the east side to the west side, Gad, one [portion]."                        : || [Z:-1] WEB_TXT  ||
// ||   : @principle     Fast Stage-4 receipts pair with live omnicheck fmt runs over Shell, Omni & Tape templates      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:72f54a6e445898975313e878:3458ccfb28a674979d7d4da6924cdb3f1d6655e7e227b041      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Tier-4 system hub for `omnicheck::fmt`, keeping `sys_fmt_filter_receipt()` (`0x0080`, `8` links) strictly     | || [M.8] SUMMARY   ||
// || |   in-memory (`0` subprocs) while running live `omnicheck --no-tools fmt -v` binary tests inside Block 4 `A.4`.  | || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Runs the real compiled `omnicheck fmt` tool over Shell, Omni & Tape templates.         | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Separates fast in-memory receipt synthesis from live CLI binary tests cleanly.   | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter hub (`tier_rank = 4`, `0x0080`, `8` links)   | || [M.8] ENGINE    ||
// || |     honoring sub-second Stage-4 runner timing while proving live `fmt --check/--diff/--write` CLI soundness.    | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | zero_deps=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=6 | groups=5             : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 System Fmt Hub             | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Anchors | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-4 System Fmt Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.mod_hub : Tier-4 system Fmt hub (`0x0080`, `8` links, 0-subproc fast receipt).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    System Imports   : `omnicheck::fmt::*` & `crate::common` CLI/receipt/TempDirGuard harness helpers.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Link Anchors     : Binds 8 `DIAG_FMT_*` presets certifying Fmt hub + live CLI engine fault codes.    | || [O.0] ITEM_2    ||
// || | - [O.3]    Revision & Masks : Locks Rev 5, `SYS_FMT_FULL_MASK = 0x003F` & `SYS_FMT_EXPECTED_LINKS = 8`.         | || [O.0] ITEM_3    ||
// || | - [O.4]    POD Telemetry    : `SysFmtStatus`, 12B `SysFmtFlightCard` & 16B `SysFmtProofSheet`.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate   : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.                | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Fmt System & Common Harness Imports | Z=0 IMPORTS ]----------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Imports `omnicheck::fmt::*` and `crate::common` receipt/binary/tempdir helpers cleanly.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps fast in-memory receipt synthesis separated cleanly from live `common::run_bin` tests.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports cleanly bounded inside `O.1.1`.                                              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: `omnicheck::fmt` & `tests::common` Imports ([MIN/REQ]) ]------------------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Formatter Orchestrator Seals & Tier-4 Filter Harness ] - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-4 system hub for `omnicheck::fmt`, keeping `sys_fmt_filter_receipt()` (`0x0080`, `8`
 * links) strictly in-memory (`0` subprocs) while running live `omnicheck --no-tools fmt -v`
 * tests inside Block 4 `A.4`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use crate::common::{                                                                                                 // | || [O.1] USE_CM0   ||
    self, CleanWaterFilterReceipt, FILTER_TIER_SYSTEM, TempDirGuard, assert_proof_released,                          // | || [O.1] USE_CM1   ||
    assert_tryte5_polarity, make_filter_receipt,                                                                     // | || [O.1] USE_CM2   ||
};                                                                                                                   // | || [O.1] USE_CME   ||
use omnicheck::fmt::{                                                                                                // | || [O.1] USE_FM0   ||
    FMT_CRATE_BATON_WING7A, FMT_FULL_MASK, FMT_SEALED, discover_default_templates_dir,                               // | || [O.1] USE_FM1   ||
    fmt_hub_proof_sheet, fmt_self_audit, is_fmt_ready,                                                               // | || [O.1] USE_FM2   ||
};                                                                                                                   // | || [O.1] USE_FME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Eight-Code System Fmt Diagnostic Anchor | Z=0 DIAGNOSTICS ]--------------------------------------------+ || [O.2] DIAG_ANC  ||
// || | DOC: WHAT - Binds 4 `DIAG_FMT_HUB_*` & 4 `DIAG_FMT_ENGINE_*` presets (`8` coded links).                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every Stage-4 live CLI `fmt` check directly in Tryte5 hub & engine diagnostics.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit `omnicheck::error` imports verified in Block 3 & Block 4 `A.4`.                            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Eight `DIAG_FMT_*` Preset Imports ([MIN/REQ]) ]---------------------------------------------------- | || [O.2.1] CODES   ||
// || | - - [ Group O.2.1.a: Hub (`0701..0704`) & Engine (`0601..0604`) Presets ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use omnicheck::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_FMT_ENGINE_DRIFT_PENDING, DIAG_FMT_ENGINE_IO_READ_WRITE, DIAG_FMT_ENGINE_SELF_AUDIT_HALT,                   // | || [O.2] USE_ER1   ||
    DIAG_FMT_ENGINE_TIER3_LOCKED, DIAG_FMT_HUB_EMPTY, DIAG_FMT_HUB_HALT, DIAG_FMT_HUB_PARTIAL,                       // | || [O.2] USE_ER2   ||
    DIAG_FMT_HUB_REGISTRY, Tryte5Trunk,                                                                              // | || [O.2] USE_ER3   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Tier-4 System Fmt Revision, Mask & Link Pins | Z=0 PINS ]----------------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks `SYS_FMT_REV == 5`, `SYS_FMT_FULL_MASK == 0x003F` & `SYS_FMT_EXPECTED_LINKS == 8`.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Fixes exact Stage-4 link and baton quota (`0x0080`, `8` links) for `tests/system/main.rs`.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Mask & Link Quota Constants ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Rev 5, 0x003F Mask & 8-Link Quota ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for Tier-4 `tests::system::fmt` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const SYS_FMT_REV: u32 = 5;                                                                                    // ==| || [PIN] REV=5     ||
/**
 * Required 6-leaf Fmt mask certified in Stage-4 system tests (`0x003F`).
 *
 * # Value & Invariants
 * Matches `FMT_FULL_MASK == 0x003F`.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const SYS_FMT_FULL_MASK: u32 = 0x003F;                                                                         // ==| || [PIN] MASK=3F   ||
/**
 * Exact count of `DIAG_FMT_*` presets linked by Stage-4 `fmt/` system checks (`8`).
 *
 * # Value & Invariants
 * Fixed at `8u16`; reported inside `sys_fmt_filter_receipt().error_code_links`.
 */                                                                                                                  // | || [O.3] DOC_LNK   ||
pub const SYS_FMT_EXPECTED_LINKS: u16 = 8;                                                                         // ==| || [PIN] LINKS=8   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status & 12B/16B C-ABI Proof PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysFmtStatus`, 12B `SysFmtFlightCard` & 16B `SysFmtProofSheet` PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies uniform zero-padding C-ABI telemetry for sub-second Stage-4 runner rollups.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum & C-ABI Telemetry Records ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `SysFmtStatus`, 12B FlightCard & 16B ProofSheet ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Tier-4 `tests::system::fmt` (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Fast Stage-4 Fmt receipt clears cleanly (`0x0080`).
 * - `Await (0)`: Partial Stage-4 readiness resting calmly (`W-FMT-0703`).
 * - `Rollback (-1)`: Fmt engine or hub check regressed (`E-FMT-0702`).
 * - `Halt (-2)`: Self-audit or caliper tripwire fired (`E-FMT-0701`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysFmtStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** Fast Stage-4 Fmt checks cleared cleanly (`+1:PROCEED`). */                                                   // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial Stage-4 readiness resting calmly (`0:AWAIT`). */                                                     // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Stage-4 receipt or hub invariant drifted (`-1:ROLLBACK`). */                                                 // | || [O.4] ST_D3     ||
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
pub struct SysFmtFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Observed active leaf bitmask (`0x003F`). */                                                                  // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected full 6-leaf bitmask (`0x003F`). */                                                                  // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict (`+1`, `0`, `-1`, `-2`). */                                                           // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of Fmt leaves covered (`6`). */                                                                        // | || [O.4] FC_F5     ||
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
pub struct SysFmtProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 baton `(0x0080 << 16) | (sound << 8) | mask`, or `0` on failure. */                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else Fmt hub DAR subcode (`701..=704`). */                                                  // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 cascading self-audit verdict (`+1` or `-2`). */                                                    // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live fast receipt verdict (`+1`, `0`, `-1`, `-2`). */                                              // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Prepares live CLI `fmt` checks over Shell, Omni & Tape templates with instant receipts.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `sys_fmt_filter_receipt()` strictly in-memory (`0` subprocs) on stack.     : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter hub (`0x0080`, `8` links) feeding            : || [O.5] ENGINE    ||
// ||   :   `tests/system/main.rs` while keeping live binary invocations strictly inside Block 4 `A.4` `#[test]`s.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-4 Fast In-Memory Fmt Receipt        | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Status Gate | [B.2] 6-Leaf Mask | [B.3] Fast Receipt | [B.4] WHY & Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.mod_hub : Zero-subprocess fast in-memory Stage-4 Fmt receipt (`0x0080`, `8` links).         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Status Gate  : `sys_fmt_eval_status` pure const T4 selector over `0x003F`.                   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 6-Leaf Mask  : `sys_fmt_active_mask` fast in-memory 6-leaf readiness probe (`0x003F`).       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Fast Receipt : `sys_fmt_filter_receipt` (`0` subprocs, `tier_rank = 4`, `0x0080`, 8 links).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY  : Strict zero-`#[test]` Body boundary + `@body_contract`.                       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Quad-State System Fmt Status Selector | Z=0 STATUS ]-------------------------------------+ || [B.1] STATUS    ||
// || | DOC: WHAT - Evaluates `(active_mask, expected_mask)` into [`SysFmtStatus`].                                     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 status grading pure and identical across all Clean Water Filter tiers.                | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` bitwise check executing with zero heap or subprocesses.                             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `sys_fmt_eval_status` Pure Status Selector ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] EVAL_FN ||
// || | - - [ Group B.1.1.a: Quad-State Bitmask Evaluator ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Classifies `(active_mask, expected_mask)` for `tests::system::fmt`.
 *
 * # Arguments
 * - `active_mask`: Observed 6-leaf readiness mask from [`sys_fmt_active_mask`].
 * - `expected_mask`: Required bitmask (normally `SYS_FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * `Halt` if `expected_mask == 0`, `Proceed` if full, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.1] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.1] MU_EV     ||
pub const fn sys_fmt_eval_status(active_mask: u32, expected_mask: u32) -> SysFmtStatus {                             // | || [B.1] FN_EV     ||
    if expected_mask == 0 {                                                                                          // | || [B.1] EV_H0     ||
        return SysFmtStatus::Halt;                                                                                   // | || [B.1] EV_H1     ||
    }                                                                                                                // | || [B.1] EV_HE     ||
    if (active_mask & expected_mask) == expected_mask {                                                              // | || [B.1] EV_P0     ||
        SysFmtStatus::Proceed                                                                                      // ==| || [B.1] EV_P1     ||
    } else if active_mask == 0 {                                                                                     // | || [B.1] EV_R0     ||
        SysFmtStatus::Rollback                                                                                       // | || [B.1] EV_R1     ||
    } else {                                                                                                         // | || [B.1] EV_A0     ||
        SysFmtStatus::Await                                                                                          // | || [B.1] EV_A1     ||
    }                                                                                                                // | || [B.1] EV_END    ||
}                                                                                                                    // | || [B.1] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Fast In-Memory Fmt Readiness Mask | Z=0 FAST_MASK ]-----------------------------------------+ || [B.2] FAST_MASK ||
// || | DOC: WHAT - Verifies `FMT_SEALED == 1`, `is_fmt_ready()` & `fmt_hub_proof_sheet()` strictly in RAM.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves sub-second `tests/system/main.rs` execution (`0` subprocess spawns inside receipt path).  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Stack-only Proof Sheet check returning `0x003F` or `0` cleanly inside `B.2.1`.                      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `sys_fmt_active_mask` Fast In-Memory Probe ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] MASK_FN ||
// || | - - [ Group B.2.1.a: Zero-Subprocess Six-Leaf Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Returns `SYS_FMT_FULL_MASK` (`0x003F`) strictly in memory (`0` subprocess spawns).
 *
 * # Returns
 * `0x003F` when `FMT_SEALED == 1`, `is_fmt_ready()`, and the Wing-7A hub proof sheet hold.
 */                                                                                                                  // | || [B.2] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.2] MU_AM     ||
pub fn sys_fmt_active_mask() -> u32 {                                                                                // | || [B.2] FN_AM     ||
    let ps = fmt_hub_proof_sheet(FMT_FULL_MASK);                                                                     // | || [B.2] AM_PS     ||
    if FMT_SEALED == 1 && is_fmt_ready() && (ps.earned_baton >> 16) == FMT_CRATE_BATON_WING7A                        // | || [B.2] AM_CHK    ||
        && ps.t4_verdict == 1                                                                                        // | || [B.2] AM_CHK2   ||
    {                                                                                                                // | || [B.2] AM_OK0    ||
        SYS_FMT_FULL_MASK                                                                                          // ==| || [B.2] AM_OK     ||
    } else {                                                                                                         // | || [B.2] AM_NO0    ||
        0                                                                                                            // | || [B.2] AM_NO1    ||
    }                                                                                                                // | || [B.2] AM_END    ||
}                                                                                                                    // | || [B.2] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Fast In-Memory Stage-4 Fmt Filter Receipt (`0x0080`, 8 Links) | Z=0 RECEIPT ]-----------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes 16B `sys_fmt_filter_receipt()` (`0` subprocs, `tier_rank = 4`, `0x0080`, `8` links).    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `tests/system/main.rs` sub-second while proving live workspace templates & hub health.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Validates `discover_default_templates_dir()`, `fmt_self_audit()` & 8 `DIAG_FMT_*` presets.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `sys_fmt_filter_receipt` Fast Stage-4 Receipt ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] RCPT_FN ||
// || | - - [ Group B.3.1.a: Zero-Subprocess Stage-4 Filter Receipt (`0x0080`, `8` Links) ] - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Synthesizes the fast in-memory Stage-4 [`CleanWaterFilterReceipt`] for `system::fmt`.
 *
 * # Returns
 * 16-byte receipt (`tier_rank = 4`, `domain_mask = 0x003F`, `error_code_links = 8`,
 * `earned_baton = FMT_CRATE_BATON_WING7A`) with **zero subprocess spawns**.
 */                                                                                                                  // | || [B.3] DOC_FR    ||
#[must_use]                                                                                                          // | || [B.3] MU_FR     ||
pub fn sys_fmt_filter_receipt() -> CleanWaterFilterReceipt {                                                         // | || [B.3] FN_FR     ||
    let s1 = if discover_default_templates_dir().is_some() { 1 } else { -1 };                                        // | || [B.3] FR_S1     ||
    let s2 = if fmt_self_audit().is_ok() { 1 } else { -1 };                                                          // | || [B.3] FR_S2     ||
    let codes_ok = DIAG_FMT_HUB_HALT.is_valid() && DIAG_FMT_HUB_EMPTY.is_valid()                                     // | || [B.3] FR_C1     ||
        && DIAG_FMT_HUB_PARTIAL.is_valid() && DIAG_FMT_HUB_REGISTRY.is_valid()                                       // | || [B.3] FR_C2     ||
        && DIAG_FMT_ENGINE_TIER3_LOCKED.is_valid() && DIAG_FMT_ENGINE_DRIFT_PENDING.is_valid()                       // | || [B.3] FR_C3     ||
        && DIAG_FMT_ENGINE_IO_READ_WRITE.is_valid() && DIAG_FMT_ENGINE_SELF_AUDIT_HALT.is_valid();                   // | || [B.3] FR_C4     ||
    let s3 = if codes_ok { 1 } else { -1 };                                                                          // | || [B.3] FR_S3     ||
    let s4 = if sys_fmt_active_mask() == SYS_FMT_FULL_MASK { 1 } else { -1 };                                        // | || [B.3] FR_S4     ||
    make_filter_receipt(                                                                                             // | || [B.3] FR_M0     ||
        FILTER_TIER_SYSTEM, SYS_FMT_FULL_MASK as u16, SYS_FMT_EXPECTED_LINKS,                                        // | || [B.3] FR_M1     ||
        FMT_CRATE_BATON_WING7A, s1, s2, s3, s4,                                                                      // | || [B.3] FR_M2     ||
    )                                                                                                              // ==| || [B.3] FR_ME     ||
}                                                                                                                    // | || [B.3] FN_FRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Confirms live workspace templates stand ready in memory before CLI `fmt` tests run.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes zero-subprocess `sys_fmt_filter_receipt()` (`0x0080`, `8` links)       : || [B.4] INTERMED  ||
// ||   :   while keeping live `omnicheck --no-tools fmt -v` spawns strictly inside Block 4 `A.4` `#[test]`s.           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 `split_orchestrator` (`0x003F -> 0x0080`, `8` links) honoring   : || [B.4] ENGINE    ||
// ||   :   sub-second `tests/system/main.rs` timing budgets cleanly.                                                   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-4 Sys Fmt Hub      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-4 System Fmt 4x4 Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Tier-4 Fmt system QA, live CLI `fmt -v` `#[test]`s & fast 16B ProofSheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x003F`, `0x0080`, `8` links & PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `sys_fmt_self_audit` cascading `fmt_self_audit()` & fast receipt.            | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `sys_fmt_triad_gate` Signal Triad + 4-Signal Quad & DAR map.                 | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Sys Tests   : 4 `#[test]`s sweeping live Shell/Omni/Tape CLI, diff/write & fast `0x0080`.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 1x `sys_fmt_proof_sheet` (`0` subprocs, releasing `0x0080`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Audit Gate  : Tri-Audience WHY + `@audit_contract` yielding cleanly to Block 5.            | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time Stage-4 Fmt Calipers | Z=0 STATIC ]----------------------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `0x003F` 6-leaf mask, `0x0080` baton, `8` coded links & 12B/16B C-ABI POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if Stage-4 Fmt link quotas or POD layouts ever drift.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six individual `const _: () = assert!(...);` calipers confined strictly to `A.1.1`.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Six Compile-Time Stage-4 Fmt Calipers ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Revision, Full 0x003F Mask, 8-Link Quota & POD Size Locks ] - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(SYS_FMT_REV == 5);                                                                           // ==| || [A.1] SA_1      ||
const _: () = assert!(SYS_FMT_FULL_MASK == 0x003F && SYS_FMT_FULL_MASK == FMT_FULL_MASK);                          // ==| || [A.1] SA_2      ||
const _: () = assert!(FMT_CRATE_BATON_WING7A == 0x0080);                                                           // ==| || [A.1] SA_3      ||
const _: () = assert!(SYS_FMT_EXPECTED_LINKS == 8);                                                                // ==| || [A.1] SA_4      ||
const _: () = assert!(std::mem::size_of::<SysFmtFlightCard>() == 12);                                              // ==| || [A.1] SA_5      ||
const _: () = assert!(std::mem::size_of::<SysFmtProofSheet>() == 16);                                              // ==| || [A.1] SA_6      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Stage-4 Fmt Self-Audit Gate | Z=0 SELF_AUDIT ]------------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates hub constants, `fmt_self_audit()`, and fast in-memory `sys_fmt_filter_receipt()`.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps self-audit strictly in-memory (`0` subprocs) while guaranteeing Stage-4 Fmt readiness.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `SYS_FMT_SEALED == 1`, `fmt_self_audit()` & `rcpt.t4_verdict == 1`.                          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stage-4 Fmt Fast Self-Audit Cascade ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `sys_fmt_self_audit` Cascading `fmt_self_audit` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Validates Tier-4 `system::fmt` invariants strictly in memory (`0` subprocs).
 *
 * # Returns
 * `Ok(())` when sealed, `fmt_self_audit()` clears, and fast Stage-4 receipt passes.
 *
 * # Errors
 * Returns `Err(&'static str)` if hub constants, `fmt_self_audit`, or receipt check fail.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn sys_fmt_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    if SYS_FMT_SEALED != 1 || SYS_FMT_MODULE_ID.is_empty() {                                                         // | || [A.2] SA_CHK    ||
        return Err("system fmt hub seal or id drifted");                                                             // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END1   ||
    fmt_self_audit()?;                                                                                               // | || [A.2] SA_SRC    ||
    let rcpt = sys_fmt_filter_receipt();                                                                             // | || [A.2] SA_RC     ||
    if rcpt.tier_rank != FILTER_TIER_SYSTEM || rcpt.t4_verdict != 1 {                                                // | || [A.2] SA_ADV    ||
        return Err("system fmt Stage-4 receipt withheld");                                                           // | || [A.2] SA_AERR   ||
    }                                                                                                                // | || [A.2] SA_AE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Signal Triad Gate & 4-Signal DAR Map | Z=0 TRIAD ]---------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Classifies hub status via `sys_fmt_triad_gate` & pins 4-Signal DAR mapping (`0701..0704`).          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Stage-4 Fmt system faults directly to `DIAG_FMT_HUB_0701..0704` for DAR triage.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Const helper mapping `SysFmtStatus` onto `(t4, Tryte5, escalation_code)` cleanly.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Localization Table ([STD]) ]----------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `sys_fmt_triad_gate` & Quad-State DAR Coordinates ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Signal Semantics (Catch/Throw/Tripwire)             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: +1:PROCEED -> 246/0xF6 (0) | 0:AWAIT -> 245/0xF5 (703) | -1:ROLLBACK -> 244 (702) | NULL -> 243 (701)  | || [A.3] DAR_MAP   ||
/**
 * Maps [`SysFmtStatus`] onto `(t4_weight, tryte5_octet, dar_subcode)`.
 *
 * # Arguments
 * - `st`: Observed Stage-4 hub status from [`sys_fmt_eval_status`].
 *
 * # Returns
 * Tuple `(i8, u8, u16)` localizing Tryte5 sentinel (`243..=246`) and DAR subcode (`0/701..703`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn sys_fmt_triad_gate(st: SysFmtStatus) -> (i8, u8, u16) {                                                 // | || [A.3] FN_TG     ||
    match st {                                                                                                       // | || [A.3] TG_M      ||
        SysFmtStatus::Proceed => (1, Tryte5Trunk::Proceed.as_u8(), 0),                                               // | || [A.3] TG_P      ||
        SysFmtStatus::Await => (0, Tryte5Trunk::Await.as_u8(), 703),                                                 // | || [A.3] TG_A      ||
        SysFmtStatus::Rollback => (-1, Tryte5Trunk::Rollback.as_u8(), 702),                                          // | || [A.3] TG_R      ||
        SysFmtStatus::Halt => (-2, Tryte5Trunk::Halt.as_u8(), 701),                                                  // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Four-Section Live Fmt CLI System Tests | Z=0 TESTS ]------------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Spawns live `omnicheck --no-tools fmt -v` over Shell/Omni/Tape templates & temp diff/write tests.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves the compiled binary formats and checks real templates cleanly under process isolation.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Live subprocess checks strictly confined to Block 4 `#[test]` functions inside `A.4.1`.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Live CLI `#[test]` Suite (`Sec 1..Sec 4`) ([MIN/REQ]) ]------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Live Shell/Omni/Tape CLI, Diff/Write & Fast Receipt Verification ] - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_sys_fmt_sec1_always_pass_live_shell_omni_tape_cli() {                                                        // | || [A.4] T1_FN     ||
    let dir = discover_default_templates_dir().expect("templates dir must exist");                                   // | || [A.4] T1_DIR    ||
    let sh_m = dir.join("shell/metadata_block.sh").display().to_string();                                            // | || [A.4] T1_SH     ||
    let sh_r = dir.join("shell/opening_block_runner.sh").display().to_string();                                      // | || [A.4] T1_SR     ||
    let om_m = dir.join("omni/metadata_block.omni").display().to_string();                                           // | || [A.4] T1_OM     ||
    let tp_m = dir.join("tape/metadata_block.tape").display().to_string();                                           // | || [A.4] T1_TP     ||
    let (code, out, _) = common::run_bin(                                                                            // | || [A.4] T1_R0     ||
        "omnicheck", &["--no-tools", "fmt", "-v", "--check", &sh_m, &sh_r, &om_m, &tp_m],                            // | || [A.4] T1_R1     ||
    );                                                                                                               // | || [A.4] T1_RE     ||
    assert_eq!(code, 0, "live fmt CLI check failed:\n{out}");                                                        // | || [A.4] T1_A1     ||
    assert!(out.contains("VERDICT: +1:PROCEED"));                                                                    // | || [A.4] T1_A2     ||
    assert!(out.contains("template=shell") && out.contains("template=omni"));                                        // | || [A.4] T1_A3     ||
    assert!(out.contains("template=tape"));                                                                          // | || [A.4] T1_A4     ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_sys_fmt_sec2_never_fail_live_cli_diff_write_and_missing_file() {                                             // | || [A.4] T2_FN     ||
    let dir = discover_default_templates_dir().expect("templates dir must exist");                                   // | || [A.4] T2_DIR    ||
    let raw = std::fs::read_to_string(dir.join("shell/metadata_block.sh")).expect("shell meta");                     // | || [A.4] T2_RD     ||
    let g = TempDirGuard::new("sys_fmt_cli_rw");                                                                     // | || [A.4] T2_G      ||
    let drifted = raw.replacen("|| [M.0] OPEN", " || [M.0] OPEN", 1);                                                // | || [A.4] T2_DR     ||
    let p = g.write("scripts/live.sh", drifted.as_bytes());                                                          // | || [A.4] T2_WR     ||
    let ps = p.display().to_string();                                                                                // | || [A.4] T2_PS     ||
    let (c_d, o_d, _) = common::run_bin("omnicheck", &["--no-tools", "fmt", "--diff", &ps]);                         // | || [A.4] T2_DF     ||
    assert_eq!(c_d, 1);                                                                                              // | || [A.4] T2_A1     ||
    assert!(o_d.contains("--- ") && o_d.contains("VERDICT: -1:ROLLBACK"));                                           // | || [A.4] T2_A2     ||
    let (c_w, o_w, _) = common::run_bin("omnicheck", &["--no-tools", "fmt", "--write", &ps]);                        // | || [A.4] T2_WT     ||
    assert_eq!(c_w, 0, "live fmt --write failed:\n{o_w}");                                                           // | || [A.4] T2_A3     ||
    let (c_c, o_c, _) = common::run_bin("omnicheck", &["--no-tools", "fmt", "--check", &ps]);                        // | || [A.4] T2_CK     ||
    assert_eq!(c_c, 0, "post-write check failed:\n{o_c}");                                                           // | || [A.4] T2_A4     ||
    let (c_m, o_m, _) = common::run_bin("omnicheck", &["fmt", "/nonexistent/omnicode/missing.rs"]);                  // | || [A.4] T2_MS     ||
    assert_eq!(c_m, 1);                                                                                              // | || [A.4] T2_A5     ||
    assert!(o_m.contains("VERDICT: -1:ROLLBACK"));                                                                   // | || [A.4] T2_A6     ||
    assert_eq!(sys_fmt_eval_status(0, SYS_FMT_FULL_MASK), SysFmtStatus::Rollback);                                   // | || [A.4] T2_A7     ||
    assert_eq!(sys_fmt_eval_status(SYS_FMT_FULL_MASK, 0), SysFmtStatus::Halt);                                       // | || [A.4] T2_A8     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_sys_fmt_sec3_invariants_eight_diag_fmt_polarities() {                                                        // | || [A.4] T3_FN     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_HALT, Tryte5Trunk::Halt, -2, "0701");                                        // | || [A.4] T3_P1     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_EMPTY, Tryte5Trunk::Rollback, -1, "0702");                                   // | || [A.4] T3_P2     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_PARTIAL, Tryte5Trunk::Await, 0, "0703");                                     // | || [A.4] T3_P3     ||
    assert_tryte5_polarity(DIAG_FMT_HUB_REGISTRY, Tryte5Trunk::TrapParityCrc, -1, "0704");                           // | || [A.4] T3_P4     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_TIER3_LOCKED, Tryte5Trunk::Halt, -2, "0601");                             // | || [A.4] T3_P5     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_DRIFT_PENDING, Tryte5Trunk::TrapBounds, -1, "0602");                      // | || [A.4] T3_P6     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_IO_READ_WRITE, Tryte5Trunk::TrapBus, -1, "0603");                         // | || [A.4] T3_P7     ||
    assert_tryte5_polarity(DIAG_FMT_ENGINE_SELF_AUDIT_HALT, Tryte5Trunk::Halt, -2, "0604");                          // | || [A.4] T3_P8     ||
    assert_eq!(sys_fmt_triad_gate(SysFmtStatus::Halt).2, 701);                                                       // | || [A.4] T3_P9     ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_sys_fmt_sec4_emergence_fast_receipt_proof_and_commit() {                                                     // | || [A.4] T4_FN     ||
    let rcpt = sys_fmt_filter_receipt();                                                                             // | || [A.4] T4_RC     ||
    assert_eq!(rcpt.tier_rank, FILTER_TIER_SYSTEM);                                                                  // | || [A.4] T4_A1     ||
    assert_eq!(rcpt.earned_baton, FMT_CRATE_BATON_WING7A);                                                           // | || [A.4] T4_A2     ||
    assert_eq!(rcpt.error_code_links, SYS_FMT_EXPECTED_LINKS);                                                       // | || [A.4] T4_A3     ||
    let ps = sys_fmt_proof_sheet();                                                                                  // | || [A.4] T4_PS     ||
    assert_proof_released(ps.earned_baton, ps.validity, ps.t4_verdict, "sys_fmt");                                   // | || [A.4] T4_A4     ||
    assert!(is_sys_fmt_ready());                                                                                     // | || [A.4] T4_A5     ||
    let card = sys_fmt_flight_card();                                                                                // | || [A.4] T4_FC     ||
    assert_eq!(commit_sys_fmt_baton(&card), Ok(FMT_CRATE_BATON_WING7A));                                             // | || [A.4] T4_A6     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 1x 16-Byte Fast System Proof Sheet (`0x0080`) | Z=0 PROOF ]-------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SysFmtProofSheet` strictly in memory (`0` subprocs) once (`1x`).                   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 runner rollups sub-second while enforcing Validity & Soundness before `0x0080`.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `sys_fmt_proof_sheet_for(expected)` and zero-arg `sys_fmt_proof_sheet()`.                 | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Pass Stage-4 Proof Sheet Synthesizers ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `sys_fmt_proof_sheet_for` & `sys_fmt_proof_sheet` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes a 16-byte [`SysFmtProofSheet`] strictly in memory against `expected_mask`.
 *
 * # Arguments
 * - `expected_mask`: Required 6-leaf bitmask (normally `SYS_FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * 16B POD releasing `(0x0080 << 16) | (sound << 8) | 0x000F` strictly when valid.
 */                                                                                                                  // | || [A.5] DOC_PSF   ||
#[must_use]                                                                                                          // | || [A.5] MU_PSF    ||
pub fn sys_fmt_proof_sheet_for(expected_mask: u32) -> SysFmtProofSheet {                                             // | || [A.5] FN_PSF    ||
    let sec1: i8 = if SYS_FMT_REV == 5 && expected_mask != 0 { 1 } else { -2 };                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if sys_fmt_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let active = sys_fmt_active_mask();                                                                              // | || [A.5] PS_ACT    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        sys_fmt_eval_status(active, expected_mask) as i8                                                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3     ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 && SYS_FMT_SEALED == 1 {                                     // | || [A.5] PS_S4A    ||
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
    SysFmtProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_L1A    ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L1B    ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L2     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSFE   ||
/**
 * Zero-argument fast Stage-4 Fmt Proof Sheet entrypoint releasing `0x0080`.
 *
 * # Returns
 * Fixed 16-byte [`SysFmtProofSheet`] evaluated against `SYS_FMT_FULL_MASK`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_fmt_proof_sheet() -> SysFmtProofSheet {                                                                   // | || [A.5] FN_PS     ||
    sys_fmt_proof_sheet_for(SYS_FMT_FULL_MASK)                                                                     // ==| || [A.5] PS_CALL   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs the live compiled `omnicheck fmt` tool over Shell, Omni & Tape templates.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Keeps fast receipt checks in-memory while hosting live CLI tests in Block 4 A.4. : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 `rust_audit.mod_hub` (`0x0080`, `8` links) feeding              : || [A.6] ENGINE    ||
// ||   :   `tests/system/main.rs` cleanly.                                                                             : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : `sys_fmt_flight_card`, `is_sys_fmt_ready` & `sys_fmt_status`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail / missing-mask projectors + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `SYS_FMT_MODULE_ID`, `SYS_FMT_SEALED` & A.5 proof ref.            | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_fmt`, `commit_sys_fmt_baton` & contract.          | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Stage-4 Fmt Flight Card & Readiness | Z=0 EXEC ]-------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Populates 12B `SysFmtFlightCard` & publishes `is_sys_fmt_ready` & status port (`0` subprocs).       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `tests/system/main.rs` one O(1) sub-second readiness port for `fmt/` (`0x0080`, `8` links).   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Block 4 `sys_fmt_proof_sheet()` once (`1x`) strictly in memory.                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`SysFmtFlightCard`] from [`sys_fmt_proof_sheet`] (`1x`, `0` subprocs).
 *
 * # Returns
 * Zero-padding 12B hub flight card summarizing Stage-4 Fmt system readiness (`0x003F`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_fmt_flight_card() -> SysFmtFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = sys_fmt_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton != 0 && ps.t4_verdict == 1 { SYS_FMT_FULL_MASK }                                 // | || [C.1] FC_ACTA   ||
        else { sys_fmt_active_mask() };                                                                              // | || [C.1] FC_ACTB   ||
    SysFmtFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        active_mask: active, expected_mask: SYS_FMT_FULL_MASK, macro_cpi: ps.sec2_validate,                          // | || [C.1] FC_F1     ||
        micro_si: ps.t4_verdict, child_count: 6, reserved: 0,                                                        // | || [C.1] FC_F2     ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when fast Stage-4 `system::fmt` converges cleanly into `0x0080`.
 *
 * # Returns
 * `true` strictly when [`sys_fmt_proof_sheet`] emits a non-zero baton.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sys_fmt_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    sys_fmt_proof_sheet().earned_baton != 0                                                                          // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Stage-4 system Fmt hub diagnostics.
 *
 * # Returns
 * Static readiness label suitable for Clean Water Filter Stage-4 reports.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sys_fmt_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_sys_fmt_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 Stage-4 proof onto 4 safe-stop exits and Macro CPI- <-> Micro -SI diagnostics.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping isolates live CLI `fmt` regressions cleanly before `tests/system/main.rs` rolls up.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Fmt System` to exact missing bit.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Fast Stage-4 Fmt receipt & live CLI suites clear; 0x003F -> `0x0080` )              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial Stage-4 Fmt readiness rests calmly at 0:AWAIT `W-FMT-0703` )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( System check drift -> reverse-walk Closing <-- Audit back to `E-FMT-0702` )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or failed `sys_fmt_self_audit` -> `E-FMT-0701` )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`SysFmtFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: 12-byte [`SysFmtFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_fmt_rail_label(card: &SysFmtFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SysFmtStatus::Halt as i8) { "TRIP:HALT" }                            // | || [C.2] PRL_H     ||
    else if card.micro_si == (SysFmtStatus::Rollback as i8) { "THROW:ROLLBACK" }                                     // | || [C.2] PRL_R     ||
    else if card.micro_si == (SysFmtStatus::Await as i8) { "CLEAR:AWAIT" }                                           // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected system Fmt leaves missing from `card`.
 *
 * # Arguments
 * - `card`: 12-byte [`SysFmtFlightCard`] populated from Block 4 `A.5`.
 *
 * # Returns
 * Zero when all 6 leaves converge, else missing bitmask inside `0x003F`.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_sys_fmt_missing_mask(card: &SysFmtFlightCard) -> u32 {                                          // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SYS_FMT_MODULE_ID` matching Block 1 `@id` & `SYS_FMT_SEALED` (`1`).                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `tests/system/main.rs` anchor Stage-4 Fmt convergence (`0x0080`).                              | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated identifier for Tier-4 `tests::system::fmt`.
 *
 * # Value & Invariants
 * Verified non-empty inside Block 4 `A.2` `sys_fmt_self_audit()`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const SYS_FMT_MODULE_ID: &str = concat!(                                                                         // | || [C.3] SEAL_ID0  ||
    "omnicode.track7.validator.omnicheck.",                                                                          // | || [C.3] SEAL_ID1  ||
    "tests.system.fmt",                                                                                              // | || [C.3] SEAL_ID2  ||
);                                                                                                                 // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Stage-4 system Fmt convergence (`1`).
 *
 * # Value & Invariants
 * Fixed at `1u32`; verified by `can_commit_sys_fmt`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const SYS_FMT_SEALED: u32 = 1;                                                                                 // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in `const fn` (`can_commit_sys_fmt` & `commit_sys_fmt_baton`).                  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Wing-7A baton `0x0080` ONLY when Stage-4 fast Fmt system checks hold cleanly.              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_sys_fmt` checks 12B POD pins; `commit_sys_fmt_baton` returns `Ok(0x0080)`.              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Wing-7A Baton Releaser ([STD]) ]------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate checking whether `card` releases Wing-7A baton `0x0080`.
 *
 * # Arguments
 * - `card`: 12-byte [`SysFmtFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `true` strictly when sealed, unpadded, and all 6 system Fmt leaves converge cleanly.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_fmt(card: &SysFmtFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    SYS_FMT_SEALED == 1 && !SYS_FMT_MODULE_ID.is_empty()                                                             // | || [C.4] CAN_SLD   ||
        && card.expected_mask == SYS_FMT_FULL_MASK                                                                   // | || [C.4] CAN_EXP   ||
        && project_sys_fmt_missing_mask(card) == 0                                                                   // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0 && card.micro_si == (SysFmtStatus::Proceed as i8)                                      // | || [C.4] CAN_MC    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically checks [`can_commit_sys_fmt`] before releasing Wing-7A baton (`0x0080`).
 *
 * # Arguments
 * - `card`: 12-byte [`SysFmtFlightCard`] evaluated from Block 4 `A.5`.
 *
 * # Returns
 * `Ok(FMT_CRATE_BATON_WING7A)` (`0x0080`) when fast Stage-4 Fmt checks clear cleanly.
 *
 * # Errors
 * Returns `Err(SysFmtStatus::Halt)` or `Err(SysFmtStatus::Rollback)`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_fmt_baton(card: &SysFmtFlightCard) -> Result<u32, SysFmtStatus> {                            // | || [C.4] FN_CMT    ||
    if !can_commit_sys_fmt(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (SysFmtStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(SysFmtStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(SysFmtStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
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
// ||   : For Everyday Builders: Runs live `omnicheck fmt` CLI checks over Shell, Omni & Tape templates cleanly.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes fast in-memory `sys_fmt_filter_receipt()` & `0x0080` ProofSheet.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 `rust_closing.mod_hub` closing `tests/system/fmt/`              : || [C.5] ENGINE    ||
// ||   :   with ALGO-02 V2 3rd key witness ahead of `tests/system/main.rs` Stage-4 capstone (`0x07FE`).                : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Fast Stage-4 Fmt receipt & live CLI suites clear (`0x003F -> 0x0080`).     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial Fmt leaf mask rests calmly at Tryte5 245 (`W-FMT-0703`).           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : System Fmt drift localizes cleanly via `project_*_missing_mask`.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit locks Stage-4 Fmt hub closed (`E-FMT-0701`).  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Corinthians 11:1 (open:WEB) [C119.82[0---0]]                                           : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
