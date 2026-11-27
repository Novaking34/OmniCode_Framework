// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/registers/mod.rs`  | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/registers/mod.rs                | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.unit.bedrock.registers                                                     | || [M.2] IDENTITY  ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 2 Registers Unit Mesh                                                     | || [M.2] LAYER     ||
// || | @archetype     verification | unit_test_module                                                                  | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Signed Tribble Register ABI (`RegBank` 208B / `AlignedRegBank` 256B)                    | || [M.4] SYSTEM    ||
// || | @role          Mount `reader_unit` & Stress `bedrock/registers/mod.rs` Silicon Strides                          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Section Ontological Unit Mesh)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only Tier-2 test module                                                | || [M.5] CHASSIS   ||
// || | @scale         O(1) RegBank, AlignedRegBank, tribble symmetry & silicon stride invariants                       | || [M.5] SCALE     ||
// || | @seams         tests_unit_of: bedrock/registers/{mod.rs, reader.rs}                                             | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol & keeps #[test] strictly inside Block 4.                    | || [M.6] INVAR 2   ||
// || |                3. Verifies 208B/256B layout, 6T CMOS SRAM count (9984) & 13/13 tribble symmetry.                | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Job 31:6                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "Let me be weighed in an even balance that God may know mine integrity."                                    : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 36:9                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "The length of each curtain was twenty-eight cubits, and the breadth of each curtain four                   : || [Z:-1] LIGHT    ||
// ||   :    cubits. All the curtains had one measure."                                                                 : || [Z:-1] LIGHT2   ||
// ||   : @principle     Unit register bench proves 208B RegBank, 256B AlignedRegBank, and 13/13 tribble symmetry       : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:648baefb60dfd5a8cf13a669:4f55b434a5a225116cde5661a9cb1bdc89cff300beea60dd      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Gives the 27-slot register bank and its cache-aligned wrapper a dedicated unit room. : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Exercises RegBank, AlignedRegBank, cache strides, for_index & 6T.     : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Submodule Mount & ABI Imports                      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 ABI Imports | O.3 Bounds | O.4 Surface | O.5 Model | O.6 Intake Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Registers Reader Unit Mount | Z=0 MACHINE SURFACE ]-----------------------------+ || [O.1] Z=0 BOX   ||
/*! Dedicated Tier-2 unit suite mirroring `bedrock/registers/`. */                                                   // | || [O.1] DOC_M1    ||
mod reader_unit;                                                                                                     // | || [O.1] MOD_RU    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Track 0 Registers & Silicon Stride Imports | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] Z=0 BOX   ||
use core::mem::{align_of, size_of};                                                                                  // | || [O.2] USE_MEM   ||
use omnicode_track0::registers::{                                                                                    // | || [O.2] USE_RG1   ||
    AlignedRegBank, CSR_PLANE_OFFSET, CSR_PLANE_SIZE_BYTES, CSR_SLOT_COUNT, EXEC_PLANE_OFFSET,                       // | || [O.2] USE_RG2   ||
    EXEC_PLANE_SIZE_BYTES, EXEC_SLOT_COUNT, EXT_PLANE_OFFSET, EXT_PLANE_SIZE_BYTES, EXT_SLOT_COUNT,                  // | || [O.2] USE_RG3   ||
    NEG_PLANES_SIZE_BYTES, PLANE_COUNT, REGBANK_CACHELINES_IDEAL, REGBANK_CACHELINES_MAX,                            // | || [O.2] USE_RG4   ||
    REGBANK_CACHELINES_MIN, REGBANK_PAD_IDEAL_BYTES, REGBANK_SIZE_BYTES,                                             // | || [O.2] USE_RG5   ||
    REGBANK_SRAM_6T_TRANSISTORS, REGBANK_STRIDE_IDEAL_BYTES, REGBANK_STRIDE_MIN_BYTES,                               // | || [O.2] USE_RG6   ||
    REGISTER_ADDRESS_MAX, REGISTER_ADDRESS_MIN, REGISTER_SLOTS_TOTAL, REGISTERS_MODULE_ID,                           // | || [O.2] USE_RG7   ||
    REG_ADDR_PREFIX, REG_RETIRED_PREFIX, RegBank, RegError, RegisterPlane, RegisterTable,                            // | || [O.2] USE_RG8   ||
    STORED_SLOTS, ZERO_SINK_INDEX, canonical_slot, is_registers_ready, negate_tribble,                               // | || [O.2] USE_RG9   ||
    parse_tribble, registers_self_audit, registers_status,                                                           // | || [O.2] USE_RG10  ||
};                                                                                                                   // | || [O.2] USE_RG11  ||
use omnicode_track0::scan::ScanError;                                                                                // | || [O.2] USE_SE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Unit Suite Bounds & Stride Anchors | Z=0 BOUNDS ]------------------------------------------------------+ || [O.3] Z=0 BOX   ||
const UNIT_EXPECTED_SLOTS: usize = REGISTER_SLOTS_TOTAL;                                                             // | || [O.3] SLOTS     ||
const UNIT_IDEAL_STRIDE: usize = REGBANK_STRIDE_IDEAL_BYTES;                                                         // | || [O.3] STRIDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Silicon Cacheline Equilibrium Anchor | Z=0 SURFACE ]---------------------------------------------------+ || [O.4] Z=0 BOX   ||
const UNIT_CACHELINE_IDEAL: u16 = 64;                                                                                // | || [O.4] LINE_64   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Groups direct unit tests for all 27 register pockets and cache padding together.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Imports 208B/256B layout constants & silicon stride helpers for Block 4.: || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_heap=true                                                 : || [O.6] PROMISE   ||
// ||   : Register unit test imports and reader_unit sibling mounted cleanly; yielding to Block 3 ID anchor.            : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Suite Anchor & Pure ABI Helpers                             || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Registers Unit Test Suite Anchor & Helper Checkers                                     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Suite Anchor Cogs | Z=0 NAVIGATION MAP ]------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Suite Identity Anchor (`UNIT_REGISTERS_ID`)                                                  | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Suite Anchor & Helper Predicate | Z=0 COGS ]--------------------------------------------------+ || [B.1] Z=0 BOX   ||
const UNIT_REGISTERS_ID: &str = "omnicode.track0.tests.unit.bedrock.registers";                                      // | || [B.1] SUITE_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps test suite identity cleanly separated from Block 4 test cases.                   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations anywhere; isolates #[test] routines to Block 4.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Self-Audit, 208B/256B Layout Pins & 4-Section Tests                               || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] 4-Section Unit Suite                        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 27 pockets, AlignedRegBank, and tribble symmetry hold under direct stress.           | || [A.0] HUMAN     ||
// || | WHY Systems: Verification checks layout constants; Validation executes unit_registers_self_audit & 5 tests.     | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=Z0 drop | Throw=OutOfBounds/ParityMismatch | Tripwire=stride==0/const (+1/0/-1/NULL T4)     | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=2|self_audit=true|unit_tests=5|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Test Layout Parity Pins | Z=0 PINS ]------------------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(size_of::<AlignedRegBank>() == REGBANK_STRIDE_IDEAL_BYTES);                                    // | || [A.1] PIN_ASZ   ||
const _: () = assert!(align_of::<AlignedRegBank>() == 64);                                                           // | || [A.1] PIN_AAL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Unit Registers Self-Audit Probe | Z=0 AUDIT ]----------------------------------------------------------+ || [A.2] Z=0 BOX   ||
fn unit_registers_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if UNIT_REGISTERS_ID.is_empty() || REGISTERS_MODULE_ID != "omnicode.track0.bedrock.registers" {                  // | || [A.2] SA_CHK    ||
        return Err("registers unit ID drifted");                                                                     // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CHKE   ||
    registers_self_audit()                                                                                           // | || [A.2] SA_CALL   ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests & Epilogue Verification | Z=0 SUITE ]------------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (All 26 Mutable Slots, Z0 Sink & AlignedRegBank R/W)                                       // | || [A.3] SEC1      ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_unit_registers_sec1_always_pass_all_26_mutable_slots_and_zero_sink() {                                       // | || [A.3] T1_FN     ||
    let mut bank = RegBank::zeroed();                                                                                // | || [A.3] T1_BK     ||
    let mut aligned = AlignedRegBank::zeroed();                                                                      // | || [A.3] T1_ABK    ||
    bank.write(ZERO_SINK_INDEX, 0xAAAA_BBBB_CCCC_DDDD).unwrap();                                                     // | || [A.3] T1_WZ0    ||
    aligned.write(ZERO_SINK_INDEX, 0x1111_2222_3333_4444).unwrap();                                                  // | || [A.3] T1_WA0    ||
    assert_eq!((bank.read(0), aligned.read(0)), (Ok(0), Ok(0)));                                                     // | || [A.3] T1_RZ0    ||
    for idx in 1i8..=13 {                                                                                            // | || [A.3] T1_LP     ||
        let v = 0x1000u64 + (idx as u64);                                                                            // | || [A.3] T1_V      ||
        bank.write(idx, v).unwrap();                                                                                 // | || [A.3] T1_WP     ||
        aligned.write(idx, v).unwrap();                                                                              // | || [A.3] T1_WAP    ||
        assert_eq!((bank.read(idx), aligned.read(idx)), (Ok(v), Ok(v)));                                             // | || [A.3] T1_RP     ||
        bank.write(-idx, v * 2).unwrap();                                                                            // | || [A.3] T1_WN     ||
        aligned.write(-idx, v * 2).unwrap();                                                                         // | || [A.3] T1_WAN    ||
        assert_eq!((bank.read(-idx), aligned.read(-idx)), (Ok(v * 2), Ok(v * 2)));                                   // | || [A.3] T1_RN     ||
    }                                                                                                                // | || [A.3] T1_LPE    ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (Out-of-Bounds, Bad Tribble, Plane Skew & Empty ISA Rejection)                              // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_unit_registers_sec2_never_fail_rejects_bad_indices_and_tribbles() {                                          // | || [A.3] T2_FN     ||
    let mut bank = RegBank::zeroed();                                                                                // | || [A.3] T2_BK     ||
    assert_eq!(bank.read(-14), Err(RegError::OutOfBounds(-14)));                                                     // | || [A.3] T2_A1     ||
    assert_eq!(bank.write(14, 9), Err(RegError::OutOfBounds(14)));                                                   // | || [A.3] T2_A2     ||
    assert_eq!(AlignedRegBank::zeroed().read(14), Err(RegError::OutOfBounds(14)));                                   // | || [A.3] T2_A3     ||
    assert_eq!(parse_tribble("0+x"), None);                                                                          // | || [A.3] T2_A4     ||
    assert_eq!(parse_tribble("00"), None);                                                                           // | || [A.3] T2_A5     ||
    assert_eq!(RegisterPlane::from_id("missing_plane"), None);                                                       // | || [A.3] T2_A6     ||
    let mut bad_plane = RegisterTable::canonical();                                                                  // | || [A.3] T2_BP     ||
    bad_plane.entries[1].plane = RegisterPlane::CsrNegative;                                                         // | || [A.3] T2_BPM    ||
    assert_eq!(bad_plane.validate_invariants(), Err(ScanError::ParityMismatch));                                     // | || [A.3] T2_BPA    ||
    let mut bad_isa = RegisterTable::canonical();                                                                    // | || [A.3] T2_BI     ||
    bad_isa.entries[1].riscv64.len = 0;                                                                              // | || [A.3] T2_BIM    ||
    assert_eq!(bad_isa.validate_invariants(), Err(ScanError::ParityMismatch));                                       // | || [A.3] T2_BIA    ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (Planes, Header Parity, AlignedRegBank, Strides & 13/13 Symmetry)                           // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_unit_registers_sec3_invariants_planes_offsets_and_tribble_mirror() {                                         // | || [A.3] T3_FN     ||
    assert_eq!((REGISTER_ADDRESS_MIN, REGISTER_ADDRESS_MAX), (-13, 13));                                             // | || [A.3] T3_A1A    ||
    assert_eq!((UNIT_EXPECTED_SLOTS, STORED_SLOTS, PLANE_COUNT), (27, 26, 4));                                       // | || [A.3] T3_A1B    ||
    assert_eq!((EXEC_SLOT_COUNT, CSR_SLOT_COUNT, EXT_SLOT_COUNT), (13, 8, 5));                                       // | || [A.3] T3_A2     ||
    assert_eq!((EXEC_PLANE_OFFSET, CSR_PLANE_OFFSET, EXT_PLANE_OFFSET), (0, 104, 168));                              // | || [A.3] T3_A3     ||
    assert_eq!((EXEC_PLANE_SIZE_BYTES, CSR_PLANE_SIZE_BYTES, EXT_PLANE_SIZE_BYTES), (104, 64, 40));                  // | || [A.3] T3_A4     ||
    assert_eq!((NEG_PLANES_SIZE_BYTES, REGBANK_SIZE_BYTES), (104, 208));                                             // | || [A.3] T3_A5     ||
    assert_eq!((REG_ADDR_PREFIX, REG_RETIRED_PREFIX), ('@', '%'));                                                   // | || [A.3] T3_A6     ||
    assert_eq!(                                                                                                      // | || [A.3] T3_A7     ||
        (REGBANK_CACHELINES_MIN, REGBANK_CACHELINES_IDEAL, REGBANK_CACHELINES_MAX),                                  // | || [A.3] T3_A7B    ||
        (7, 4, 2),                                                                                                   // | || [A.3] T3_A7C    ||
    );                                                                                                               // | || [A.3] T3_A7E    ||
    assert_eq!(                                                                                                      // | || [A.3] T3_A8     ||
        (REGBANK_STRIDE_MIN_BYTES, UNIT_IDEAL_STRIDE, REGBANK_PAD_IDEAL_BYTES),                                      // | || [A.3] T3_A8B    ||
        (224, 256, 48),                                                                                              // | || [A.3] T3_A8C    ||
    );                                                                                                               // | || [A.3] T3_A8E    ||
    assert_eq!(REGBANK_SRAM_6T_TRANSISTORS, 9984);                                                                   // | || [A.3] T3_A9     ||
    assert_eq!((size_of::<RegBank>(), size_of::<AlignedRegBank>()), (208, 256));                                     // | || [A.3] T3_A10A   ||
    assert_eq!(align_of::<AlignedRegBank>(), UNIT_CACHELINE_IDEAL as usize);                                         // | || [A.3] T3_A10B   ||
    assert_eq!(                                                                                                      // | || [A.3] T3_A11    ||
        (                                                                                                            // | || [A.3] T3_A11A   ||
            RegBank::aligned_stride(32),                                                                             // | || [A.3] T3_A11B   ||
            RegBank::aligned_stride(UNIT_CACHELINE_IDEAL),                                                           // | || [A.3] T3_A11C   ||
            RegBank::aligned_stride(96),                                                                             // | || [A.3] T3_A11D   ||
        ),                                                                                                           // | || [A.3] T3_A11E   ||
        (224, 256, 0),                                                                                               // | || [A.3] T3_A11F   ||
    );                                                                                                               // | || [A.3] T3_A11G   ||
    assert_eq!(                                                                                                      // | || [A.3] T3_A12    ||
        (                                                                                                            // | || [A.3] T3_A12A   ||
            RegBank::cacheline_count(32),                                                                            // | || [A.3] T3_A12B   ||
            RegBank::cacheline_count(UNIT_CACHELINE_IDEAL),                                                          // | || [A.3] T3_A12C   ||
            RegBank::cacheline_count(128),                                                                           // | || [A.3] T3_A12D   ||
        ),                                                                                                           // | || [A.3] T3_A12E   ||
        (7, 4, 2),                                                                                                   // | || [A.3] T3_A12F   ||
    );                                                                                                               // | || [A.3] T3_A12G   ||
    assert_eq!(RegBank::cacheline_count(48), 0);                                                                     // | || [A.3] T3_A13    ||
    assert_eq!(RegisterPlane::for_index(0), Some(RegisterPlane::CenterEquilibrium));                                 // | || [A.3] T3_A14    ||
    assert_eq!(RegisterPlane::for_index(-9), Some(RegisterPlane::ExtReserved));                                      // | || [A.3] T3_A15    ||
    assert_eq!(RegBank::storage_offset_for_index(-13), Some(200));                                                   // | || [A.3] T3_A16    ||
    let table = RegisterTable::canonical();                                                                          // | || [A.3] T3_TBL    ||
    assert!(table.validate_invariants().is_ok());                                                                    // | || [A.3] T3_OK     ||
    for k in 1i8..=13 {                                                                                              // | || [A.3] T3_LP     ||
        let (p, n) = (canonical_slot(k).unwrap(), canonical_slot(-k).unwrap());                                      // | || [A.3] T3_IDX    ||
        assert_eq!(negate_tribble(table.entries[p].tribble), table.entries[n].tribble);                              // | || [A.3] T3_NEG    ||
    }                                                                                                                // | || [A.3] T3_LPE    ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (Cascading Self-Audit & Epilogue Flag Readiness)                                             // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_unit_registers_sec4_emergence_readiness() {                                                                  // | || [A.3] T4_FN     ||
    assert!(unit_registers_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
    assert!(is_registers_ready());                                                                                   // | || [A.3] T4_A2     ||
    assert_eq!(registers_status(), "READY");                                                                         // | || [A.3] T4_A3     ||
    assert!(is_unit_registers_ready());                                                                              // | || [A.3] T4_A4     ||
    assert_eq!(unit_registers_status(), "READY");                                                                    // | || [A.3] T4_A5     ||
    assert_eq!(UNIT_REGISTERS_MODULE_ID, "omnicode.track0.tests.unit.bedrock.registers");                            // | || [A.3] T4_A6     ||
}                                                                                                                    // | || [A.3] T4_END    ||
#[test]                                                                                                              // | || [A.3] TEP_ATT   ||
fn test_unit_registers_epilogue_flag() {                                                                             // | || [A.3] TEP_FN1   ||
    assert!(is_registers_ready() && is_unit_registers_ready());                                                      // | || [A.3] TEP_FN2   ||
}                                                                                                                    // | || [A.3] TEP_FNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Unit Registers Readiness Probe, 4 T4 Positions & Exodus 36:9 Seal                          || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms the dedicated register unit bench verified all 27 pockets and cache padding safely.      | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_unit_registers_ready(), unit_registers_status(), UNIT_REGISTERS_MODULE_ID & T4.         | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins, self_audit, and 5 unit tests in Block 4.                    | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_unit_registers_ready() -> bool { unit_registers_self_audit().is_ok() }                                         // | || [C.1] FN_RDY    ||
fn unit_registers_status() -> &'static str {                                                                         // | || [C.1] FN_STS1   ||
    if is_unit_registers_ready() { "READY" } else { "UNAVAILABLE" }                                                  // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 static pins + 5 unit tests green; 208B RegBank + 256B AlignedRegBank + 13/13 pairs verified.   | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Z0 sink dropped dirty writes at equilibrium; suite standing by for Tier-3 integration.           | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Bad index, bad tribble, plane skew, or ISA omission caught cleanly by Section 2.                 | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> AlignedRegBank size/align pin failure or stride drift locks unit suite immediately.              | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Registers Unit Suite Identity Seal | Z=0 SEAL ]----------------------------------------------+ || [C.3] Z=0 BOX   ||
pub const UNIT_REGISTERS_MODULE_ID: &str = "omnicode.track0.tests.unit.bedrock.registers";                           // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Exodus 36:9) | Z=-1 SANCTUARY ]---------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | ALL THE CURTAINS HAD ONE MEASURE ] -------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Leviticus 23:35 (open:WEB) [C14.35[-0-++]]                                               : || [Z:-1] 3RD KEY  ||
// ||   :   "On the first day shall be a holy convocation: you shall do no regular work."                               : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
