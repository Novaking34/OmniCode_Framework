// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-3 Integrated Suite: Bedrock + 6 Omni + FaithNet 0xFF     | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/integrated/bedrock/bedrock.rs                | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.integrated.bedrock                                                         | || [M.2] IDENTITY  ||
// || | @group         track0.tests.integrated                                                                          | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 3 Cross-Module & FaithNet Integration                                     | || [M.2] LAYER     ||
// || | @archetype     verification | integrated_domain_suite                                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Bedrock Integrated Pipeline                                                     | || [M.4] SYSTEM    ||
// || | @role          Verify 4 Data Pairs, 6 Omni/Tape Envelopes, AlignedRegBank & FaithNet 0xFF Parity                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Cross-Module & Cross-Repo Pipeline Bench)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only                                                                   | || [M.5] CHASSIS   ||
// || | @scale         O(N) 4 schema triangles + 6 Option A 143-col omni specs + FaithNet/trit.go check                 | || [M.5] SCALE     ||
// || | @seams         in: data/{abi,profiles}/* + bedrock/omni/*.{omni,tape} + FaithNet/engine/trit.go                 | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol with cross-repo FaithNet 0xFF verification.                 | || [M.6] INVAR 2   ||
// || |                3. Proves 4 data pairs, AlignedRegBank 64B pointer alignment & 6 Option A omni envelopes.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Psalms 119:142                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Thy righteousness is an everlasting righteousness, and thy law is the truth."                              : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 119:151                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "You are near, Yahweh. All your commandments are truth."                                                    : || [Z:-1] LIGHT    ||
// ||   : @principle     Integrated bedrock pipeline proves four data pairs, six omni files, and FaithNet 0xFF          : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c34aec63ef0e9f3990f531d9:360025574ac03c39947cf34310a6ca69543a85c969c1f13b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Checks the whole Bedrock neighborhood together: all 4 data sheets, aligned banks,    : || [Z:-1] HUMAN    ||
// ||   :     all 6 Option A machine sheets, and FaithNet's radio sentinel agreement.                                   : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Joins scan, sentinels, registers, AlignedRegBank, all 6 .omni/.tape   : || [Z:-1] ENGINE   ||
// ||   :     files, and sibling FaithNet/engine/trit.go cleanly inside Tier 3 while keeping unit/ completely isolated. : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Harness & Cross-Module Imports                     || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Std | O.2 Cross-Module APIs | O.3 Readers | O.4 Suite Anchor | O.5 Model | O.6 Posture           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Hosted Filesystem Imports | Z=0 MACHINE SURFACE ]-------------------------------+ || [O.1] Z=0 BOX   ||
/*! Tier-3 integrated pipeline tests for Track 0 `bedrock` seams. */                                                 // | || [O.1] DOC_M1    ||
use std::fs;                                                                                                         // | || [O.1] USE_FS    ||
use crate::common;                                                                                                   // | || [O.1] USE_CMN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Cross-Module Facade, Aligned Bank & Sentinel Seam Imports | Z=0 FIREWALL ]-----------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::registers::AlignedRegBank;                                                                      // | || [O.2] USE_ABK   ||
use omnicode_track0::sentinels::{FAITHNET_NULL_BYTE, SentinelCode, T4State};                                         // | || [O.2] USE_SNT   ||
use omnicode_track0::{                                                                                               // | || [O.2] USE_HB1   ||
    BEDROCK_ACTIVE_MASK_RUST, RegBank, RegisterTable, SentinelTable, bedrock_mask_is_coherent,                       // | || [O.2] USE_HB2   ||
    bedrock_self_audit,                                                                                              // | || [O.2] USE_HB3   ||
};                                                                                                                   // | || [O.2] USE_HBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Dual-Reader & Schema Identity Decoder Imports | Z=0 BOUNDS ]-------------------------------------------+ || [O.3] Z=0 BOX   ||
use omnicode_track0::readers::registers::{parse_registers_tablet, parse_registers_toml};                             // | || [O.3] USE_RRD   ||
use omnicode_track0::scan::{ScanError, parse_tablet_identity, parse_toml_identity};                                  // | || [O.3] USE_SCN   ||
use omnicode_track0::readers::sentinels::{parse_sentinels_tablet, parse_sentinels_toml};                             // | || [O.3] USE_SRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Integrated Bedrock Suite Anchor | Z=0 SURFACE ]--------------------------------------------------------+ || [O.4] Z=0 BOX   ||
const INT_BEDROCK_ID: &str = "omnicode.track0.tests.integrated.bedrock";                                             // | || [O.4] SUITE_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [Z:-1] M_O5     ||
// ||   : For Everyday Builders: Combines all disk readers, banks, and FaithNet constants into one pipeline bench.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Wires scan, sentinels, registers & AlignedRegBank across all 4 schemas. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [Z:-1] M_O6     ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_heap=true                                                 : || [Z:-1] PROMISE  ||
// ||   : Cross-module readers, AlignedRegBank & FaithNet 0xFF imports locked cleanly; entering Block 3 counters.       : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Pure Integrated Pipeline Counts Helper                      || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Pure Schema Pair & Omni Envelope Count Check (`pipeline_counts_ok`)                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Integration Pipeline Helper | Z=0 NAVIGATION MAP ]--------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Pure Expected Pipeline Count Helper (`pipeline_counts_ok`)                                   | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure Pipeline Count Helper | Z=0 COGS ]-------------------------------------------------------+ || [B.1] Z=0 BOX   ||
const EXPECTED_SCHEMA_PAIRS: usize = 7;                                                                              // | || [B.1] CNT_SCH7  ||
const EXPECTED_OMNI_SPECS: usize = 6;                                                                                // | || [B.1] CNT_OMN6  ||
const fn pipeline_counts_ok() -> bool {                                                                              // | || [B.1] FN_CNT    ||
    EXPECTED_SCHEMA_PAIRS == common::TRACK0_DATA_SCHEMA_PAIRS.len()                                                  // | || [B.1] CNT_B1    ||
        && EXPECTED_OMNI_SPECS == common::TRACK0_BEDROCK_OMNI_FILES.len()                                            // | || [B.1] CNT_B2    ||
}                                                                                                                    // | || [B.1] FN_CNTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps pipeline size expectations clear and pure while Block 4 runs live file seams.    : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations in Block 3; disk & cross-repo I/O runs Block 4.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Static Pins, Self-Audit & 4-Section Integration Pipeline                        || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Integration Suite               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Checks all 4 schema files, cache-aligned register banks, 6 blueprints, and FaithNet 0xFF agree.   | || [A.0] HUMAN     ||
// || | WHY Systems: Locks 2 static pins; runs int_bedrock_self_audit() + 4 integration tests over real files & seams.  | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=0xFF parity | Throw=Halt/Bounds/Parity | Tripwire=len!=143/align!=64 (+1/0/-1/NULL T4)      | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Pipeline Count & FaithNet Null Byte Pins | Z=0 PINS ]-------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(pipeline_counts_ok());                                                                         // | || [A.1] PIN_CNT   ||
const _: () = assert!(FAITHNET_NULL_BYTE == 0xFF);                                                                   // | || [A.1] PIN_0XFF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Integrated Bedrock Suite Self-Audit Probe | Z=0 AUDIT ]------------------------------------------------+ || [A.2] Z=0 BOX   ||
fn int_bedrock_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    if INT_BEDROCK_ID != "omnicode.track0.tests.integrated.bedrock" {                                                // | || [A.2] SA_ID     ||
        return Err("integrated bedrock ID drifted");                                                                 // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_IDB    ||
    bedrock_self_audit()                                                                                             // | || [A.2] SA_CALL   ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Integrated Bedrock Tests | Z=0 SUITE ]----------------------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (Sentinels/Registers Triangles, 4 Schema Pairs & 64B AlignedRegBank)                       // | || [A.3] SEC1      ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_int_bedrock_sec1_always_pass_full_dual_triangle_and_regbank() {                                              // | || [A.3] T1_FN     ||
    let s_tab_raw = common::track0_file("data/abi/sentinels/sentinels.tablet");                                      // | || [A.3] T1_STABR  ||
    let s_tab = parse_sentinels_tablet(&s_tab_raw).unwrap();                                                         // | || [A.3] T1_STAB   ||
    let s_toml_raw = common::track0_file("data/abi/sentinels/sentinels.toml");                                       // | || [A.3] T1_STOMLR ||
    let s_toml = parse_sentinels_toml(&s_toml_raw).unwrap();                                                         // | || [A.3] T1_STOML  ||
    assert_eq!(s_tab, s_toml);                                                                                       // | || [A.3] T1_SEQ    ||
    assert_eq!(s_tab, SentinelTable::canonical());                                                                   // | || [A.3] T1_SCAN   ||
    let r_tab_raw = common::track0_file("data/abi/registers/registers.tablet");                                      // | || [A.3] T1_RTABR  ||
    let r_tab = parse_registers_tablet(&r_tab_raw).unwrap();                                                         // | || [A.3] T1_RTAB   ||
    let r_toml_raw = common::track0_file("data/abi/registers/registers.toml");                                       // | || [A.3] T1_RTOMLR ||
    let r_toml = parse_registers_toml(&r_toml_raw).unwrap();                                                         // | || [A.3] T1_RTOML  ||
    assert_eq!(r_tab, r_toml);                                                                                       // | || [A.3] T1_REQ    ||
    assert_eq!(r_tab, RegisterTable::canonical());                                                                   // | || [A.3] T1_RCAN   ||
    for (toml_rel, tablet_rel) in common::TRACK0_DATA_SCHEMA_PAIRS {                                                 // | || [A.3] T1_SCH_LP ||
        let tid = parse_toml_identity(&common::track0_file(toml_rel)).unwrap();                                      // | || [A.3] T1_SCH_TM ||
        let bid = parse_tablet_identity(&common::track0_file(tablet_rel)).unwrap();                                  // | || [A.3] T1_SCH_TB ||
        assert!(tid.same_contract(&bid), "schema drift {toml_rel} <-> {tablet_rel}");                                // | || [A.3] T1_SCH_OK ||
    }                                                                                                                // | || [A.3] T1_SCH_E  ||
    let mut bank = RegBank::zeroed();                                                                                // | || [A.3] T1_BK     ||
    let mut aligned = AlignedRegBank::zeroed();                                                                      // | || [A.3] T1_ABK    ||
    let ptr_addr = core::ptr::from_ref(&aligned) as usize;                                                           // | || [A.3] T1_PTR    ||
    assert_eq!(ptr_addr % 64, 0);                                                                                    // | || [A.3] T1_ALN64  ||
    for spec in r_tab.entries {                                                                                      // | || [A.3] T1_RLP    ||
        let v = 0xFACE_0000u64 + (spec.storage_offset_bytes.max(0) as u64);                                          // | || [A.3] T1_RV     ||
        bank.write(spec.index, v).unwrap();                                                                          // | || [A.3] T1_RW1    ||
        aligned.write(spec.index, v).unwrap();                                                                       // | || [A.3] T1_RW2    ||
    }                                                                                                                // | || [A.3] T1_RLPE   ||
    assert_eq!((bank.read(0), aligned.read(0)), (Ok(0), Ok(0)));                                                     // | || [A.3] T1_RZ0    ||
    assert_eq!(bank.read(1), Ok(0xFACE_0000));                                                                       // | || [A.3] T1_RZ1    ||
    assert_eq!(aligned.read(-13), Ok(0xFACE_0000 + 200));                                                            // | || [A.3] T1_RN13   ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (3-Path Traps: Shebang 0xF3, Wall Fracture 0xF9 & NonAscii 0xFB)                            // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_int_bedrock_sec2_never_fail_trap_escalation_pipeline() {                                                     // | || [A.3] T2_FN     ||
    let mut corrupted = b"#!/bin/sh\n".to_vec();                                                                     // | || [A.3] T2_VEC    ||
    let reg_raw = common::track0_file("data/abi/registers/registers.tablet");                                        // | || [A.3] T2_RAW    ||
    corrupted.extend_from_slice(&reg_raw);                                                                           // | || [A.3] T2_EXT    ||
    let err = parse_registers_tablet(&corrupted).unwrap_err();                                                       // | || [A.3] T2_ERR1   ||
    assert_eq!(err.trap_sentinel(), SentinelCode::Halt as u8);                                                       // | || [A.3] T2_TRP1   ||
    let short_wall = parse_sentinels_tablet(b"========\n").unwrap_err();                                             // | || [A.3] T2_ERR2   ||
    assert!(matches!(short_wall, ScanError::WallFracture(_)));                                                       // | || [A.3] T2_MT2    ||
    assert_eq!(short_wall.trap_sentinel(), SentinelCode::TrapBounds as u8);                                          // | || [A.3] T2_TRP2   ||
    let non_ascii = parse_toml_identity(&[0xFFu8]).unwrap_err();                                                     // | || [A.3] T2_ERR3   ||
    assert_eq!(non_ascii.trap_sentinel(), SentinelCode::TrapParityCrc as u8);                                        // | || [A.3] T2_TRP3   ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (FaithNet 0xFF TritNullSentinel Cross-Repo Parity & 0x3F Bedrock Closure)                   // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_int_bedrock_sec3_invariants_faithnet_trit_null_sentinel_parity() {                                           // | || [A.3] T3_FN     ||
    let big_house = common::track0_root()                                                                            // | || [A.3] T3_BH1    ||
        .parent()                                                                                                    // | || [A.3] T3_BH2    ||
        .and_then(|p| p.parent())                                                                                    // | || [A.3] T3_BH3    ||
        .expect("workspace root")                                                                                    // | || [A.3] T3_BH4    ||
        .to_path_buf();                                                                                              // | || [A.3] T3_BH5    ||
    let faithnet_trit = big_house.join("FaithNet/engine/trit.go");                                                   // | || [A.3] T3_FNT    ||
    if faithnet_trit.is_file() {                                                                                     // | || [A.3] T3_IF     ||
        let text = fs::read_to_string(&faithnet_trit).expect("read trit.go");                                        // | || [A.3] T3_RD     ||
        assert!(text.contains("TritNullSentinel byte = 0xFF"));                                                      // | || [A.3] T3_STR    ||
    }                                                                                                                // | || [A.3] T3_ENDI   ||
    let s_table = SentinelTable::canonical();                                                                        // | || [A.3] T3_ST     ||
    assert_eq!(s_table.entries[12].byte_dec, FAITHNET_NULL_BYTE);                                                    // | || [A.3] T3_FF     ||
    assert_eq!(s_table.entries[12].symbol.as_str(), "TRIT_NULL_SENTINEL");                                           // | || [A.3] T3_SYM    ||
    assert_eq!(SentinelCode::TritNullSentinel.t4_state(), T4State::Halt);                                            // | || [A.3] T3_T4H    ||
    assert_eq!(BEDROCK_ACTIVE_MASK_RUST, 0x3F);                                                                      // | || [A.3] T3_M3F    ||
    assert!(bedrock_mask_is_coherent(BEDROCK_ACTIVE_MASK_RUST));                                                     // | || [A.3] T3_MCOH   ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (All 6 Option A Omni/Tape Envelopes & Integrated Readiness Convergence)                      // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_int_bedrock_sec4_emergence_omni_tape_pair_and_readiness() {                                                  // | || [A.3] T4_FN     ||
    for rel in common::TRACK0_BEDROCK_OMNI_FILES {                                                                   // | || [A.3] T4_OLP    ||
        let raw = common::track0_file(rel);                                                                          // | || [A.3] T4_ORW    ||
        common::verify_five_block_code_envelope(&raw, rel);                                                          // | || [A.3] T4_O5B    ||
        common::verify_option_a_omni_envelope(&raw, rel);                                                            // | || [A.3] T4_OOA    ||
    }                                                                                                                // | || [A.3] T4_OLPE   ||
    let t_raw = common::track0_file("bedrock/omni/tablet_reader/tablet_reader.tape");                                // | || [A.3] T4_TRAW   ||
    let o_raw = common::track0_file("bedrock/omni/tablet_reader/tablet_reader.omni");                                // | || [A.3] T4_ORAW   ||
    let t_str = String::from_utf8(t_raw).unwrap();                                                                   // | || [A.3] T4_TSTR   ||
    let o_str = String::from_utf8(o_raw).unwrap();                                                                   // | || [A.3] T4_OSTR   ||
    assert!(t_str.contains("data/abi/sentinels/sentinels.tablet"));                                                  // | || [A.3] T4_DAT1   ||
    assert!(o_str.contains("data/abi/registers/registers.tablet"));                                                  // | || [A.3] T4_DAT2   ||
    assert!(t_str.contains("TRIT_NULL_SENTINEL") && o_str.contains("TRIT_NULL_SENTINEL"));                           // | || [A.3] T4_NULL   ||
    let b_raw = common::track0_file("bedrock/omni/bedrock/bedrock.omni");                                            // | || [A.3] T4_BRAW   ||
    let b_str = String::from_utf8(b_raw).unwrap();                                                                   // | || [A.3] T4_BSTR   ||
    assert!(b_str.contains("ChassisProbe") && b_str.contains("OMNI_BEDROCK_ACTIVE_MASK"));                           // | || [A.3] T4_BCHK   ||
    let s_str = String::from_utf8(common::track0_file("bedrock/omni/scan/scan.omni")).unwrap();                      // | || [A.3] T4_SSTR   ||
    assert!(s_str.contains("143+1 LF"));                                                                             // | || [A.3] T4_SCHK   ||
    assert!(int_bedrock_self_audit().is_ok());                                                                       // | || [A.3] T4_SA     ||
    assert!(is_int_bedrock_ready());                                                                                 // | || [A.3] T4_RDY    ||
    assert_eq!(int_bedrock_status(), "READY");                                                                       // | || [A.3] T4_STS    ||
    assert_eq!(INT_BEDROCK_BENCH_MODULE_ID, "omnicode.track0.tests.integrated.bedrock");                             // | || [A.3] T4_MID    ||
}                                                                                                                    // | || [A.3] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Integrated Pipeline Readiness Probe, 4 T4 Positions & Psalms 119:151 Seal                  || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 4 data sheets, 6 bedrock blueprints, and FaithNet 0xFF passed end-to-end.            | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_int_bedrock_ready(), int_bedrock_status(), INT_BEDROCK_BENCH_MODULE_ID & T4 switches.   | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins, self-audit, and 4 pipeline tests in Block 4.                | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_int_bedrock_ready() -> bool {                                                                                  // | || [C.1] FN_RDY1   ||
    int_bedrock_self_audit().is_ok()                                                                                 // | || [C.1] FN_RDY2   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
fn int_bedrock_status() -> &'static str {                                                                            // | || [C.1] FN_STS1   ||
    if is_int_bedrock_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 static pins + 4 pipeline tests green; 7 schemas, 6 omni specs & FaithNet 0xFF verified.        | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Integrated bedrock suite idle at equilibrium ready for Tier-4 polyglot system validation.        | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Schema drift, 64B alignment skew, or FaithNet 0xFF divergence fails Section 1..4 cleanly.        | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Static count/0xFF pin drift or bedrock_self_audit failure halts integration compilation.         | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Integrated Bedrock Bench Identity Seal | Z=0 SEAL ]------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for the Track 0 integrated bedrock suite. */                                  // | || [C.3] DOC_ID    ||
pub const INT_BEDROCK_BENCH_MODULE_ID: &str = "omnicode.track0.tests.integrated.bedrock";                            // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Psalms 119:151) | Z=-1 SANCTUARY ]------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | ALL YOUR COMMANDMENTS ARE TRUTH ] --------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Ezekiel 41:9 (open:WEB) [C88.156[0++0-]]                                                 : || [Z:-1] 3RD KEY  ||
// ||   :   "The thickness of the wall, which was for the side chambers, on the outside, was five cubits: and that      : || [Z:-1] VERSE    ||
// ||   :    which was left was the place of the side chambers that belonged to the house."                             : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
