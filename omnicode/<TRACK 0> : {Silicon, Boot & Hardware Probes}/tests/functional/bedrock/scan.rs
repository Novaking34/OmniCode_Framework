// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-1 Functional Suite: Floor 2B `scan` Hub & Leaves         | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/functional/bedrock/scan.rs                   | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.functional.scan                                                            | || [M.2] IDENTITY  ||
// || | @group         track0.tests.functional                                                                          | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 1 Floor 2B Scanner Functional Surface                                     | || [M.2] LAYER     ||
// || | @archetype     verification | functional_domain_suite                                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2B Zero-Heap ASCII & Vault Scanner                                        | || [M.4] SYSTEM    ||
// || | @role          Verify Coarse `scan::{types,parse,vault,mod}` Public Surfaces, 0x00..0x07 Masks & Traps          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Section Tier-1 Functional Suite)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only Tier-1 integration surface                                        | || [M.5] CHASSIS   ||
// || | @scale         O(1) leaf/hub calls + O(8) mask DAG sweep + 143/140/100 vault frame checks                       | || [M.5] SCALE     ||
// || | @seams         tests: omnicode_track0::scan::{types,parse,vault,self} public API surfaces                       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol & exercises only public crate APIs.                         | || [M.6] INVAR 2   ||
// || |                3. Verifies 3-leaf bitmask 4-of-8 law, checked dec/hex/bool parse, W^X halt & trap codes.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Psalms 19:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Their line is gone out through all the earth, and their words to the end of the world. In them hath he"    : || [Z:-1] ANCHOR   ||
// ||   :   "set a tabernacle for the sun," [C58.78[-+++-]]                                                             : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Matthew 14:33                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Those who were in the boat came and worshiped him, saying, \"You are truly the Son of God!\""              : || [Z:-1] LIGHT    ||
// ||   :   [C97.59[-+-0+]]                                                                                             : || [Z:-1] LIGHT2   ||
// ||   : @principle     Functional scan suite verifies Floor 2B leaf surfaces, 0x00..0x07 coherence, and trap mappings : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7cc073dae6b3bfdbfecdee58:299b5847d5eb51a17b1b0bcadab508008fff2eabbf73eabb      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Exercises public bounds, text parsers, and vault checks from outside the crate.      : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Verifies Floor 2B 3-leaf coherence, fixed capacities & Tryte5 traps.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Public Scan API Imports                            || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Imports | O.3 Bounds | O.4 Surface | O.5 Dual Model | O.6 Intake Gate                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation | Z=0 MACHINE SURFACE ]-----------------------------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Tier-1 functional tests for Track 0 Floor 2B `scan::{types,parse,vault,self}` public APIs. */                    // | || [O.1] DOC_M1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Scanner Public Hub & Three-Leaf API Surface Imports | Z=0 FIREWALL ]-----------------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::scan::parse::{                                                                                  // | || [O.2] USE_PR1   ||
    SCAN_ASCII_MAX, SCAN_ASCII_MIN, SCAN_PARSE_MODULE_ID, is_scan_parse_ready, parse_bool_ascii,                     // | || [O.2] USE_PR2   ||
    parse_u8_range, scan_parse_self_audit, scan_parse_status,                                                        // | || [O.2] USE_PR3   ||
};                                                                                                                   // | || [O.2] USE_PRE   ||
use omnicode_track0::scan::types::{                                                                                  // | || [O.2] USE_TP1   ||
    SCAN_TYPES_MODULE_ID, is_scan_types_ready, scan_types_self_audit, scan_types_status,                             // | || [O.2] USE_TP2   ||
};                                                                                                                   // | || [O.2] USE_TPE   ||
use omnicode_track0::scan::vault::{                                                                                  // | || [O.2] USE_VL1   ||
    SCAN_VAULT_MAX_BLOCK, SCAN_VAULT_MODULE_ID, is_scan_vault_ready, scan_vault_self_audit,                          // | || [O.2] USE_VL2   ||
    scan_vault_status,                                                                                               // | || [O.2] USE_VL3   ||
};                                                                                                                   // | || [O.2] USE_VLE   ||
use omnicode_track0::scan::{                                                                                         // | || [O.2] USE_HB1   ||
    DataIdentity, FixedStr, SCAN_BIT_PARSE, SCAN_BIT_TYPES, SCAN_BIT_VAULT, SCAN_INTERFACE_REV,                      // | || [O.2] USE_HB2   ||
    SCAN_MASK_ALL, SCAN_MASK_NONE, SCAN_MASK_PARSE, SCAN_MASK_TYPES, SCAN_MODULE_ID,                                 // | || [O.2] USE_HB3   ||
    SCAN_SUBMODULE_COUNT, SCHEMA_RANK_UNSET, ScanError, SourceFormat, SourceOrigin,                                  // | || [O.2] USE_HB4   ||
    TABLET_LEGACY_COLS, TABLET_TRANSITIONAL_COLS, TABLET_VAULT_COLS, clamp_u16, hex_nibble,                          // | || [O.2] USE_HB5   ||
    is_scan_ready, parse_block_marker, parse_i16_dec, parse_room_marker, parse_u16_hex,                              // | || [O.2] USE_HB6   ||
    parse_u64_dec, room_matches_block, scan_all_leaves_ready, scan_mask_is_coherent,                                 // | || [O.2] USE_HB7   ||
    scan_self_audit, scan_status, strip_toml_comment, unquote_toml_str, validate_ascii,                              // | || [O.2] USE_HB8   ||
    validate_tablet_line,                                                                                            // | || [O.2] USE_HB9   ||
};                                                                                                                   // | || [O.2] USE_HBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Functional Floor 2B Scan Surface Bounds | Z=0 BOUNDS ]-------------------------------------------------+ || [O.3] Z=0 BOX   ||
const FUNC_SCAN_LEAF_BITS: u8 = SCAN_BIT_TYPES | SCAN_BIT_PARSE | SCAN_BIT_VAULT;                                    // | || [O.3] BITS_07   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Functional Empty DataIdentity Baseline Constructor | Z=0 SURFACE ]-------------------------------------+ || [O.4] Z=0 BOX   ||
const fn func_empty_identity() -> DataIdentity { DataIdentity::empty() }                                             // | || [O.4] FN_EMPTY  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms coarse public bounds, number decoders & frame checks work from outside.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Exercises all 3 Floor 2B leaves, 0x00..0x07 DAG & trap byte mappings.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_heap=true                                                 : || [O.6] PROMISE   ||
// ||   : Public Floor 2B hub and 3-leaf surfaces imported cleanly; yielding to Block 3 suite anchor.                   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Suite Identity Anchor                                      || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Functional Scan Suite Anchor (`FUNC_SCAN_ID`)                                          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Suite Anchor Cogs | Z=0 NAVIGATION MAP ]------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Suite Identity Anchor (`FUNC_SCAN_ID`)                                                       | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Suite Identity Anchor | Z=0 COGS ]------------------------------------------------------------+ || [B.1] Z=0 BOX   ||
const FUNC_SCAN_ID: &str = "omnicode.track0.tests.functional.scan";                                                  // | || [B.1] SUITE_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps suite naming cleanly separated from Block 4 functional checks.                   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations in Block 3; all tests live in Block 4.            : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Self-Audit, 2 Static Pins & 4-Section Functional Scan Tests                       || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Functional Suite                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] Leaf/Mask Pins | [A.2] [VALIDATE] func_scan_self_audit | [A.3] 4 DAR Functional Tests    :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Confirms Floor 2B scanner helpers & bounds work cleanly through public imports.           :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Verification locks 2 pins; Validation executes 3-leaf self-audit & 4 DAR functional tests. :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=checked Ok | Throw=ScanError | Tripwire=0x07/W^X/OVF (+1/0/-1/NULL T4)              :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Floor 2B Leaf Count & Coherence Bitmask Pins | Z=0 PINS ]------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(SCAN_SUBMODULE_COUNT == 3 && SCAN_INTERFACE_REV == 5);                                         // | || [A.1] PIN_CNT   ||
const _: () = assert!(FUNC_SCAN_LEAF_BITS == SCAN_MASK_ALL && SCAN_MASK_ALL == 0x07);                                // | || [A.1] PIN_MSK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Functional Scan Self-Audit Probe | Z=0 AUDIT ]----------------------------------------------+ || [A.2] Z=0 BOX   ||
fn func_scan_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    if FUNC_SCAN_ID.is_empty() { return Err("scan functional ID empty"); }                                           // | || [A.2] SA_CHK    ||
    scan_types_self_audit()?;                                                                                        // | || [A.2] SA_TP     ||
    scan_parse_self_audit()?;                                                                                        // | || [A.2] SA_PR     ||
    scan_vault_self_audit()?;                                                                                        // | || [A.2] SA_VL     ||
    scan_self_audit()                                                                                                // | || [A.2] SA_HB     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Functional Scan Tests | Z=0 SUITE ]-------------------------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (Leaf Decoders, TOML Strip & FixedStr Baseline)                                            // | || [A.3] SEC1      ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_func_scan_sec1_always_pass_leaves_and_decoders() {                                                           // | || [A.3] T1_FN     ||
    let empty = func_empty_identity();                                                                               // | || [A.3] T1_EMP    ||
    assert_eq!((empty.rank, empty.origin.format), (SCHEMA_RANK_UNSET, SourceFormat::Compiled));                      // | || [A.3] T1_A1     ||
    assert_eq!(parse_u64_dec("42", 1), Ok(42));                                                                      // | || [A.3] T1_A2     ||
    assert_eq!(parse_i16_dec("-13", 1), Ok(-13));                                                                    // | || [A.3] T1_A3     ||
    assert_eq!(parse_u16_hex("0x00F3", 1), Ok(0xF3));                                                                // | || [A.3] T1_A4     ||
    assert_eq!(parse_bool_ascii("true", 1), Ok(true));                                                               // | || [A.3] T1_A5     ||
    assert_eq!(parse_u8_range("100..143", 1), Ok((100, 143)));                                                       // | || [A.3] T1_A6     ||
    assert_eq!(unquote_toml_str("\"OMNI\""), Some("OMNI"));                                                          // | || [A.3] T1_A7     ||
    assert_eq!(strip_toml_comment("x = 1 # note"), "x = 1 ");                                                        // | || [A.3] T1_A8     ||
    assert_eq!(FixedStr::<4>::from_str_trunc("SCAN").as_str(), "SCAN");                                              // | || [A.3] T1_A9     ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (Non-ASCII, W^X Shebang, Overflow & Invalid Masks)                                          // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_func_scan_sec2_never_fail_rejects_bad_inputs_and_masks() {                                                   // | || [A.3] T2_FN     ||
    assert_eq!(validate_ascii(&[0x7F]), Err(ScanError::NonAscii(1)));                                                // | || [A.3] T2_A1     ||
    let mut sb = [b' '; 100];                                                                                        // | || [A.3] T2_SB1    ||
    sb[..9].copy_from_slice(b"#!/bin/sh");                                                                           // | || [A.3] T2_SB2    ||
    let sb_str = core::str::from_utf8(&sb).unwrap();                                                                 // | || [A.3] T2_SB3    ||
    assert_eq!(validate_tablet_line(sb_str, 1), Err(ScanError::ExecutableViolation(1)));                             // | || [A.3] T2_A2     ||
    assert_eq!(parse_u16_hex("0x10000", 2), Err(ScanError::InvalidHex(2)));                                          // | || [A.3] T2_A3     ||
    assert_eq!(parse_u8_range("99", 4), Err(ScanError::InvalidField(4)));                                            // | || [A.3] T2_A4     ||
    assert_eq!(hex_nibble(b'G'), None);                                                                              // | || [A.3] T2_A5     ||
    assert_eq!(clamp_u16(usize::MAX), u16::MAX);                                                                     // | || [A.3] T2_A6     ||
    for bad in [0x02u8, 0x04, 0x05, 0x06] { assert!(!scan_mask_is_coherent(bad)); }                                  // | || [A.3] T2_A7     ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (Exhaustive 4-of-8 Bitmasks, Vault Widths & Markers)                                        // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_func_scan_sec3_invariants_masks_geometry_and_markers() {                                                     // | || [A.3] T3_FN     ||
    let valid_masks = [SCAN_MASK_NONE, SCAN_MASK_TYPES, SCAN_MASK_PARSE, SCAN_MASK_ALL];                             // | || [A.3] T3_VM     ||
    let coh_count = (0u8..=SCAN_MASK_ALL).filter(|&m| scan_mask_is_coherent(m)).count();                             // | || [A.3] T3_CC     ||
    assert_eq!(coh_count, 4);                                                                                        // | || [A.3] T3_A1     ||
    for m in valid_masks { assert!(scan_mask_is_coherent(m)); }                                                      // | || [A.3] T3_A2     ||
    assert_eq!((SCAN_ASCII_MIN, SCAN_ASCII_MAX, SCAN_VAULT_MAX_BLOCK), (0x20, 0x7E, 5));                             // | || [A.3] T3_A3     ||
    assert_eq!((TABLET_LEGACY_COLS, TABLET_TRANSITIONAL_COLS, TABLET_VAULT_COLS), (100, 140, 143));                  // | || [A.3] T3_A4     ||
    assert_eq!(parse_block_marker(" BLOCK 5: CLOSING "), Some(5));                                                   // | || [A.3] T3_A5     ||
    assert_eq!(parse_room_marker("| ROOM 4.2: TEST"), Some((4, 2)));                                                 // | || [A.3] T3_A6     ||
    assert!(room_matches_block(4, 4) && !room_matches_block(4, 5));                                                  // | || [A.3] T3_A7     ||
    assert_eq!(SourceOrigin::compiled().format, SourceFormat::Compiled);                                             // | || [A.3] T3_A8     ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (Cascading 3-Leaf & Facade Readiness)                                                        // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_func_scan_sec4_emergence_readiness() {                                                                       // | || [A.3] T4_FN     ||
    assert!(func_scan_self_audit().is_ok());                                                                         // | || [A.3] T4_A1     ||
    assert!(scan_all_leaves_ready());                                                                                // | || [A.3] T4_A2     ||
    assert!(is_scan_types_ready() && is_scan_parse_ready() && is_scan_vault_ready());                                // | || [A.3] T4_A3     ||
    assert_eq!(scan_types_status(), "READY");                                                                        // | || [A.3] T4_A4     ||
    assert_eq!(scan_parse_status(), "READY");                                                                        // | || [A.3] T4_A5     ||
    assert_eq!(scan_vault_status(), "READY");                                                                        // | || [A.3] T4_A6     ||
    assert!(is_scan_ready() && scan_status() == "READY");                                                            // | || [A.3] T4_A7     ||
    assert!(is_func_scan_ready() && func_scan_status() == "READY");                                                  // | || [A.3] T4_A8     ||
    assert_eq!(SCAN_TYPES_MODULE_ID, "omnicode.track0.bedrock.scan.types");                                          // | || [A.3] T4_ID1    ||
    assert_eq!(SCAN_PARSE_MODULE_ID, "omnicode.track0.bedrock.scan.parse");                                          // | || [A.3] T4_ID2    ||
    assert_eq!(SCAN_VAULT_MODULE_ID, "omnicode.track0.bedrock.scan.vault");                                          // | || [A.3] T4_ID3    ||
    assert_eq!(SCAN_MODULE_ID, "omnicode.track0.bedrock.scan");                                                      // | || [A.3] T4_ID4    ||
    assert_eq!(FUNC_SCAN_MODULE_ID, "omnicode.track0.tests.functional.scan");                                        // | || [A.3] T4_ID5    ||
}                                                                                                                    // | || [A.3] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Functional Scan Readiness Probe, 4 T4 Positions & Matthew 14:33 Seal                       || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms the public Floor 2B scanner hub and 3 leaf APIs passed functional tests cleanly.         | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_func_scan_ready(), func_scan_status(), FUNC_SCAN_MODULE_ID & T4 positions.              | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins, func_scan_self_audit, and 4 DAR functional tests.           | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_func_scan_ready() -> bool { func_scan_self_audit().is_ok() }                                                   // | || [C.1] FN_RDY    ||
fn func_scan_status() -> &'static str {                                                                              // | || [C.1] FN_STS1   ||
    if is_func_scan_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 static pins + 4 functional tests green; 3 Floor 2B leaves & 0x07 coherence verified.           | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Functional scan gate idle awaiting downstream Track 1 reader and gate consumers.                 | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Bad ASCII, W^X shebang acceptance, incoherent mask, or range bypass snaps test back.             | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Submodule count or 0x07 mask pin failure or self-audit error halts functional gate.              | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Functional Scan Suite Identity Seal | Z=0 SEAL ]---------------------------------------------+ || [C.3] Z=0 BOX   ||
pub const FUNC_SCAN_MODULE_ID: &str = "omnicode.track0.tests.functional.scan";                                       // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Matthew 14:33) | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | WARMING BY THE FIRE ] --------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key John 18:18 (open:WEB) [C110.81[0----]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "Now the servants and the officers were standing there, having made a fire of coals, for it was cold."      : || [Z:-1] VERSE    ||
// ||   :   "They were warming themselves. Peter was with them, standing and warming himself."                          : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
