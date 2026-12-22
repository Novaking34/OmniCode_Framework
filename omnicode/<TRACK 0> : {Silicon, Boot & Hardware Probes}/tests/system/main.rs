// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-4 System Runner: C99..C++23 & Playtest Matrix            | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/system/main.rs                               | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.system                                                                     | || [M.2] IDENTITY  ||
// || | @group         track0.tests.system                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 4 System Hardware/Compiler Suite                                          | || [M.2] LAYER     ||
// || | @archetype     verification | system_test_runner                                                                | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 System Verification Floor                                                       | || [M.4] SYSTEM    ||
// || | @role          Drive 6-Standard C/C++ Parity, 9 Header Roots & Live Playtest Binary Gates                       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Tier Macro System Entrypoint)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only                                                                   | || [M.5] CHASSIS   ||
// || | @scale         O(6) compiler parity matrix + O(9) header root + O(1) playtest binary probe                      | || [M.5] SCALE     ||
// || | @seams         in: system/bedrock/* | out: cargo test --test system_tests                                       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol across compiler/binary automation seams.                    | || [M.6] INVAR 2   ||
// || |                3. Pins Tier-4 identity, 9 separated headers, and 0x3F active mask closure before suite exit.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Proverbs 25:4                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Take away the dross from the silver, and there shall come forth a vessel for the finer."                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Proverbs 17:3                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The refining pot is for silver, and the furnace for gold, but Yahweh tests the hearts."                    : || [Z:-1] LIGHT    ||
// ||   : @principle     System test runner automates polyglot C/C++ matrices, headers, and playtest witness            : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e0ec83585905de5eeeea294f:80a1bfee3e9529b1bde9a0854e6218748a864becf56dd5e0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Runs the real C/C++ compilers and live playtest tool automatically inside cargo test : || [Z:-1] HUMAN    ||
// ||   :     so header or polyglot regressions are impossible to overlook.                                             : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Combines include/bedrock/ layout verification, -I include polyglot    : || [Z:-1] ENGINE   ||
// ||   :     parity, and live playtest binary execution cleanly inside Tier-4 system verification.                     : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Harness & System Modules                           || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Common | O.2 System Benches | O.3 Tier IDs | O.4 Header & Mask Pins | O.5 Model | O.6 Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Shared Harness Path Mount | Z=0 MACHINE SURFACE ]-------------------------------+ || [O.1] Z=0 BOX   ||
/*! Track 0 Tier-4 System verification binary entrypoint. */                                                         // | || [O.1] DOC_M1    ||
#[path = "../common/mod.rs"]                                                                                         // | || [O.1] PTH_CMN   ||
mod common;                                                                                                          // | || [O.1] MOD_CMN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Tier-4 System Verification Submodules | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] Z=0 BOX   ||
#[path = "bedrock/bedrock.rs"]                                                                                       // | || [O.2] PTH_BDR   ||
mod bedrock;                                                                                                         // | || [O.2] MOD_BDR   ||
#[path = "bedrock/capabilities.rs"]                                                                                  // | || [O.2] PTH_CAP   ||
mod capabilities;                                                                                                    // | || [O.2] MOD_CAP   ||
#[path = "bedrock/chassis.rs"]                                                                                       // | || [O.2] PTH_CHS   ||
mod chassis;                                                                                                         // | || [O.2] MOD_CHS   ||
#[path = "bedrock/embodiment.rs"]                                                                                    // | || [O.2] PTH_EMB   ||
mod embodiment;                                                                                                      // | || [O.2] MOD_EMB   ||
#[path = "bedrock/fs.rs"]                                                                                            // | || [O.2] PTH_FS    ||
mod fs;                                                                                                              // | || [O.2] MOD_FS    ||
#[path = "bedrock/integrity.rs"]                                                                                     // | || [O.2] PTH_INT   ||
mod integrity;                                                                                                       // | || [O.2] MOD_INT   ||
#[path = "bedrock/isa.rs"]                                                                                           // | || [O.2] PTH_ISA   ||
mod isa;                                                                                                             // | || [O.2] MOD_ISA   ||
#[path = "bedrock/landmarks.rs"]                                                                                     // | || [O.2] PTH_LMK   ||
mod landmarks;                                                                                                       // | || [O.2] MOD_LMK   ||
#[path = "bedrock/quarantine.rs"]                                                                                    // | || [O.2] PTH_QRN   ||
mod quarantine;                                                                                                      // | || [O.2] MOD_QRN   ||
#[path = "bedrock/registers.rs"]                                                                                     // | || [O.2] PTH_REG   ||
mod registers;                                                                                                       // | || [O.2] MOD_REG   ||
#[path = "bedrock/sabbath.rs"]                                                                                       // | || [O.2] PTH_SAB   ||
mod sabbath;                                                                                                         // | || [O.2] MOD_SAB   ||
#[path = "bedrock/scan.rs"]                                                                                          // | || [O.2] PTH_SCN   ||
mod scan;                                                                                                            // | || [O.2] MOD_SCN   ||
#[path = "bedrock/sentinels.rs"]                                                                                     // | || [O.2] PTH_SNT   ||
mod sentinels;                                                                                                       // | || [O.2] MOD_SNT   ||
#[path = "bedrock/std.rs"]                                                                                           // | || [O.2] PTH_STD   ||
mod std_floor;                                                                                                       // | || [O.2] MOD_STD   ||
#[path = "bedrock/time.rs"]                                                                                          // | || [O.2] PTH_TIM   ||
mod time;                                                                                                            // | || [O.2] MOD_TIM   ||
#[path = "bedrock/trit.rs"]                                                                                          // | || [O.2] PTH_TRT   ||
mod trit;                                                                                                            // | || [O.2] MOD_TRT   ||
#[path = "bedrock/vault.rs"]                                                                                         // | || [O.2] PTH_VLT   ||
mod vault;                                                                                                           // | || [O.2] MOD_VLT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Tier-4 System Runner Identity Constants | Z=0 BOUNDS ]-------------------------------------------------+ || [O.3] Z=0 BOX   ||
const SYS_HARNESS_ID: &str = "omnicode.track0.tests.system";                                                         // | || [O.3] HARN_ID   ||
const SYS_TIER: u8 = 4;                                                                                              // | || [O.3] TIER_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Header Inventory & Active Mask Exports | Z=0 SURFACE ]-------------------------------------------------+ || [O.4] Z=0 BOX   ||
use omnicode_track0::{BEDROCK_ACTIVE_MASK_RUST, bedrock_mask_is_coherent};                                           // | || [O.4] USE_HB    ||
const EXPECTED_BEDROCK_HEADERS: [&str; 103] = [                                                                      // | || [O.4] HDR_ARR   ||
    "prelude/dialect.h", "prelude/attrs.h", "prelude/triad.h",                                                       // | || [O.4] HDR_0A    ||
    "prelude/width.h", "prelude/order.h", "prelude/bits.h",                                                          // | || [O.4] HDR_0B    ||
    "prelude/bytes.h", "prelude/trit_lift.h", "prelude.h",                                                           // | || [O.4] HDR_0C    ||
    "chassis/target.h", "chassis/view.h", "chassis/cells.h", "chassis/probe.h",                                      // | || [O.4] HDR_1A    ||
    "chassis/chassis.h",                                                                                             // | || [O.4] HDR_1B    ||
    "bedrock.h",                                                                                                     // | || [O.4] HDR_1     ||
    "scan/types.h", "scan/parse.h", "scan/vault.h", "scan/identity.h",                                               // | || [O.4] HDR_2B    ||
    "scan/path.h", "scan/scan.h",                                                                                    // | || [O.4] HDR_2B2   ||
    "trit/types.h", "trit/codec.h", "trit/arith.h", "trit/cube.h", "trit/trit.h",                                    // | || [O.4] HDR_2C    ||
    "integrity/fnv.h", "integrity/crc.h", "integrity/seal.h", "integrity/integrity.h",                               // | || [O.4] HDR_2D    ||
    "time/ticks.h", "time/calendar.h", "time/pacer.h", "time/time.h",                                                // | || [O.4] HDR_2E    ||
    "std/arena.h", "std/ring_bitset.h", "std/algo_fmt.h", "std/std.h",                                               // | || [O.4] HDR_2F    ||
    "vault/types.h", "vault/block.h", "vault/signet.h", "vault/covenant.h",                                          // | || [O.4] HDR_2G1   ||
    "vault/scripture.h", "vault/tablet_wire.h", "vault/vault.h",                                                     // | || [O.4] HDR_2G2   ||
    "sentinels/codes.h", "sentinels/dispatch.h", "sentinels/table.h",                                                // | || [O.4] HDR_2A    ||
    "sentinels/sentinels.h",                                                                                         // | || [O.4] HDR_2     ||
    "registers/types.h", "registers/bank.h", "registers/table.h",                                                    // | || [O.4] HDR_3L    ||
    "registers/registers.h",                                                                                         // | || [O.4] HDR_3     ||
    "isa/opcodes.h", "isa/syndrome.h", "isa/dar.h", "isa/frame.h", "isa/isa.h",                                      // | || [O.4] HDR_3B    ||
    "capabilities/types.h", "capabilities/envelope.h", "capabilities/bus.h",                                         // | || [O.4] HDR_4A1   ||
    "capabilities/probe.h", "capabilities/capabilities.h",                                                           // | || [O.4] HDR_4A2   ||
    "fs/types.h", "fs/sector.h", "fs/ofd.h", "fs/zone.h", "fs/fs.h",                                                 // | || [O.4] HDR_4B    ||
    "landmarks/types.h", "landmarks/addresses.h", "landmarks/firmware.h",                                            // | || [O.4] HDR_4C1   ||
    "landmarks/topology.h", "landmarks/modules.h", "landmarks/flight_recorder.h",                                    // | || [O.4] HDR_4C2   ||
    "landmarks/handoff.h", "landmarks/landmarks.h",                                                                  // | || [O.4] HDR_4C3   ||
    "embodiment/sense_bridge.h", "embodiment/presence.h", "embodiment/embodiment.h",                                 // | || [O.4] HDR_4D    ||
    "sabbath/lifecycle.h", "sabbath/quiesce.h", "sabbath/sabbath.h",                                                 // | || [O.4] HDR_4E    ||
    "quarantine/catch_all.h", "quarantine/choice.h", "quarantine/quarantine.h",                                      // | || [O.4] HDR_4F    ||
    "readers/tablet.h", "readers/sentinels.h", "readers/registers.h",                                                // | || [O.4] HDR_5A    ||
    "readers/trit.h", "readers/integrity.h", "readers/time.h", "readers/std.h",                                      // | || [O.4] HDR_5B    ||
    "readers/vault.h", "readers/isa.h", "readers/capabilities.h", "readers/fs.h",                                    // | || [O.4] HDR_5C    ||
    "readers/landmarks.h", "readers/embodiment.h", "readers/sabbath.h",                                              // | || [O.4] HDR_5D    ||
    "readers/quarantine.h", "readers/config.h", "readers/profiles.h",                                                // | || [O.4] HDR_5E    ||
    "readers/readers.h",                                                                                             // | || [O.4] HDR_5     ||
];                                                                                                                   // | || [O.4] HDR_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [Z:-1] M_O5     ||
// ||   : For Everyday Builders: Connects the C/C++ compiler matrix and playtester suites under one Tier-4 runner.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pins Tier-4 identity, 38 header expectations & 0x3F closure preflight.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [Z:-1] M_O6     ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_heap=true                                                 : || [Z:-1] PROMISE  ||
// ||   : Common harness, 5 system benches, and header/mask constants locked cleanly; entering Block 3 preflight.       : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Standalone Tier-4 Bounds Helper                             || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Pure Tier-4 Identity & Mask Coherence Helper (`sys_tier_bounds_ok`)                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & System Preflight Helper | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Pure Tier-4 Identity & Active Limb Mask Probe (`sys_tier_bounds_ok`)                         | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure Tier-4 Bounds Helper | Z=0 COGS ]--------------------------------------------------------+ || [B.1] Z=0 BOX   ||
const fn sys_tier_bounds_ok() -> bool {                                                                              // | || [B.1] FN_TB     ||
    SYS_TIER == 4 && bedrock_mask_is_coherent(BEDROCK_ACTIVE_MASK_RUST)                                              // | || [B.1] TB_BODY   ||
}                                                                                                                    // | || [B.1] FN_TBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms the system test runner itself starts healthy before compiler jobs launch.     : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure const zero-heap predicate; Block 4 runs all 4 system runner tests. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Static Pins, Self-Audit & 4-Section System Runner                               || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] 4-Section System Suite                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms Tier-4 identity, 38 header relpaths, and system readiness pass cleanly before exit.      | || [A.0] HUMAN     ||
// || | WHY Systems: Locks 2 static pins; executes sys_harness_self_audit() and 4 ontological runner test sections.     | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=0x3F mask | Throw=Result/Err on skew | Tripwire=tier!=4/hdr!=38 (+1/0/-1/NULL T4)           | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Tier-4 Identity & 103-Header List Inventory Pins | Z=0 PINS ]-----------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(SYS_TIER == 4);                                                                                // | || [A.1] PIN_T4    ||
const _: () = assert!(EXPECTED_BEDROCK_HEADERS.len() == 103);                                                        // | || [A.1] PIN_HD103 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: System Runner Self-Audit Probe | Z=0 AUDIT ]-----------------------------------------------------------+ || [A.2] Z=0 BOX   ||
fn sys_harness_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    if !sys_tier_bounds_ok() || SYS_HARNESS_ID != "omnicode.track0.tests.system" {                                   // | || [A.2] SA_ID     ||
        return Err("Track 0 system harness ID or DAG bounds drifted");                                               // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_IDB    ||
    if !omnicode_track0::is_bedrock_ready() {                                                                        // | || [A.2] SA_BDR    ||
        return Err("Track 0 bedrock substrate not ready");                                                           // | || [A.2] SA_BDRE   ||
    }                                                                                                                // | || [A.2] SA_BDRB   ||
    common::common_self_audit()                                                                                      // | || [A.2] SA_CMN    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological System Runner Tests | Z=0 SUITE ]---------------------------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (Tier-4 Identity & Separated `include/bedrock/` Root)                                      // | || [A.3] SEC1      ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_sys_harness_sec1_always_pass_tier_and_include_dir() {                                                        // | || [A.3] T1_FN     ||
    assert_eq!(SYS_TIER, 4);                                                                                         // | || [A.3] T1_TIER   ||
    let inc = common::track0_include_dir().join("bedrock");                                                          // | || [A.3] T1_INC    ||
    assert!(inc.join("readers/readers.h").is_file());                                                                // | || [A.3] T1_TRH    ||
    assert!(inc.join("readers/tablet.h").is_file());                                                                 // | || [A.3] T1_TBH    ||
    assert!(inc.join("bedrock.h").is_file());                                                                        // | || [A.3] T1_BRH    ||
    for rel in EXPECTED_BEDROCK_HEADERS {                                                                            // | || [A.3] T1_LP     ||
        assert!(inc.join(rel).is_file(), "missing include/bedrock/{rel}");                                           // | || [A.3] T1_ISF    ||
    }                                                                                                                // | || [A.3] T1_LPE    ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (System Tier Distinction Boundaries)                                                        // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_sys_harness_sec2_never_fail_tier_bounds() {                                                                  // | || [A.3] T2_FN     ||
    assert_ne!(SYS_TIER, 1);                                                                                         // | || [A.3] T2_NE1    ||
    assert_ne!(SYS_TIER, 2);                                                                                         // | || [A.3] T2_NE2    ||
    assert_ne!(SYS_TIER, 3);                                                                                         // | || [A.3] T2_NE3    ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (Runner Identity, 103-Header List & 0x3F Active Mask Closure)                               // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_sys_harness_sec3_invariants_id() {                                                                           // | || [A.3] T3_FN     ||
    assert_eq!(SYS_HARNESS_ID, "omnicode.track0.tests.system");                                                      // | || [A.3] T3_ID     ||
    assert_eq!(EXPECTED_BEDROCK_HEADERS.len(), 103);                                                                 // | || [A.3] T3_HD103  ||
    assert_eq!(BEDROCK_ACTIVE_MASK_RUST, 0x3F);                                                                      // | || [A.3] T3_M3F    ||
    assert!(sys_tier_bounds_ok());                                                                                   // | || [A.3] T3_BND    ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (Self-Audit & System Runner Readiness Convergence)                                           // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_sys_harness_sec4_emergence_readiness() {                                                                     // | || [A.3] T4_FN     ||
    assert!(sys_harness_self_audit().is_ok());                                                                       // | || [A.3] T4_SA     ||
    assert!(is_sys_harness_ready());                                                                                 // | || [A.3] T4_RDY    ||
    assert_eq!(sys_harness_status(), "READY");                                                                       // | || [A.3] T4_STS    ||
    assert_eq!(SYS_HARNESS_MODULE_ID, "omnicode.track0.tests.system");                                               // | || [A.3] T4_MID    ||
}                                                                                                                    // | || [A.3] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Tier-4 Readiness Probe, 4 T4 Switch Positions & Proverbs 17:3 Seal                         || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms C/C++ compiler automation, 38 headers, and playtester suites reported READY.             | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_sys_harness_ready(), sys_harness_status(), SYS_HARNESS_MODULE_ID & T4 switch table.     | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins, self-audit, and 4 system runner tests in Block 4.           | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_sys_harness_ready() -> bool {                                                                                  // | || [C.1] FN_RDY1   ||
    sys_harness_self_audit().is_ok()                                                                                 // | || [C.1] FN_RDY2   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
fn sys_harness_status() -> &'static str {                                                                            // | || [C.1] FN_STS1   ||
    if is_sys_harness_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 static pins + 4 runner tests green; Tier-4 identity, 9 headers & 0x3F mask verified.           | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Tier-4 system runner idle at equilibrium awaiting polyglot compiler matrix jobs.                 | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Missing header root, incoherent limb mask, or drifted ID triggers self-audit Err cleanly.        | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Static Tier-4 identity or 9-header pin drift halts test binary compilation immediately.          | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical System Harness Identity Seal | Z=0 SEAL ]----------------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for the Track 0 Tier-4 system runner. */                                      // | || [C.3] DOC_ID    ||
pub const SYS_HARNESS_MODULE_ID: &str = "omnicode.track0.tests.system";                                              // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Proverbs 17:3) | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | YAHWEH TESTS THE HEARTS ] ----------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key 1 Samuel 20:1 (open:WEB) [C31.199[+00-0]]                                                : || [Z:-1] 3RD KEY  ||
// ||   :   "David fled from Naioth in Ramah, and came and said before Jonathan, "What have I done? What is my          : || [Z:-1] VERSE    ||
// ||   :    iniquity?" and "What is my sin before your father, that he seeks my life?""                                : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
